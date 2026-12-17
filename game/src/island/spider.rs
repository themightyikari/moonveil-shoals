//! Venomfang ambushes at woodland edges and dry limestone galleries.
//! An occupied nest belongs to the seed and terrain address. A carcass is
//! separate from the nest, so leaving it alone never blocks a later hatch.
use super::{
    atoll, caverns, clearance, construction, foragers, terrain, upland, walking, world, Camera,
    Mesh,
};
use glam::{vec3, Mat3, Vec3};
use serde_json::{json, Value};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    f32::consts::{PI, TAU},
};

mod art;
mod tactics;
use tactics::{Attack, Pursuit};
mod den;
mod review;
pub(super) use review::review;

const Y: Vec3 = Vec3::Y;
const EYE: f32 = walking::EYE;
const ID: u64 = 0x37a1_0000_0000_0000;
const MASK: u64 = 0xffff_0000_0000_0000;
const HP: u32 = 6;
const MAX_STEP: f32 = 1. / 60.;
const REACH: f32 = 3.48;

fn unit(k: u64) -> f32 {
    (world::mix(k) >> 40) as f32 / 16777216.
}
fn flat(p: Vec3) -> Vec3 {
    p.with_y(0.)
}
fn heading(a: f32) -> Vec3 {
    vec3(a.sin(), 0., a.cos())
}
fn ease(x: f32) -> f32 {
    let q = x.clamp(0., 1.);
    q * q * (3. - 2. * q)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Roam,
    Listen,
    Stalk,
    Flank,
    Search,
    Rear,
    Pounce,
    Breathe,
    Stagger,
    BackOff,
    Fold,
}
#[derive(Clone, Copy)]
struct Hunter {
    id: u64,
    home: Vec3,
    p: Vec3,
    up: Vec3,
    cave: bool,
    hp: u32,
    yaw: f32,
    gait: f32,
    speed: f32,
    age: f32,
    mode: Mode,
    left: f32,
    sight: f32,
    seen: bool,
    last: Vec3,
    hurt: f32,
    spent: bool,
    distance: f32,
    scale: f32,
    awareness: f32,
    plan: Pursuit,
}
#[derive(Default)]
struct Web {
    nests: Vec<den::Nest>,
    hunters: Vec<Hunter>,
    visited: Option<(u64, i32, i32, Option<u64>)>,
    vacant: BTreeMap<u64, f32>,
    injured: BTreeMap<u64, (u32, f32)>,
    drops: BTreeMap<u64, Vec3>,
    rest: f32,
    cooldown: f32,
    warning: Option<&'static str>,
    source: Option<Vec3>,
    sample: Option<Vec3>,
}
thread_local! {static WEB:RefCell<Web>=RefCell::new(Web::default());}

#[derive(Default)]
pub(super) struct Contact {
    pub damage: u32,
    pub call: u32,
}
impl Hunter {
    fn new(id: u64, p: Vec3, up: Vec3, cave: bool) -> Self {
        let age = unit(id ^ 3) * 12.;
        Self {
            id,
            home: p,
            p,
            up,
            cave,
            hp: HP,
            yaw: unit(id ^ 9) * TAU,
            gait: age,
            speed: 0.,
            age,
            mode: Mode::Roam,
            left: 0.,
            sight: 0.,
            seen: false,
            last: p,
            hurt: 0.,
            spent: false,
            distance: 0.,
            scale: if cave {
                0.88 + unit(id) * 0.13
            } else {
                0.8 + unit(id) * 0.16
            },
            awareness: 0.,
            plan: Pursuit::new(id),
        }
    }
    fn center(&self) -> Vec3 {
        self.p + self.up * 0.88 * self.scale
    }
    fn enter(&mut self, mode: Mode, time: f32) {
        self.mode = mode;
        self.left = time;
    }
    fn face(&mut self, dir: Vec3, amount: f32) {
        if dir.length_squared() < 1e-5 {
            return;
        }
        let delta = dir.x.atan2(dir.z) - self.yaw;
        self.yaw += delta.sin().atan2(delta.cos()).clamp(-amount, amount);
    }
    fn in_lane(&self, point: Vec3) -> bool {
        let delta = point - self.p;
        let forward = heading(self.yaw);
        delta.y.abs() < 1.24
            && (-0.22..1.35).contains(&delta.dot(forward))
            && delta.dot(Y.cross(forward)).abs() < 0.61
    }
    fn walk(&mut self, dir: Vec3, dt: f32) -> bool {
        let span = dir.length() * dt;
        if span < 0.0001 {
            return true;
        }
        let n = (span / 0.20).ceil().max(1.) as usize;
        let hop = dir * (dt / n as f32);
        let mut done = false;
        for _ in 0..n {
            let Some((p, up)) = den::footing(self.p + hop, self.cave, false) else {
                break;
            };
            if (self.p.y - p.y).abs() > hop.length() * 0.95 + 0.065 {
                break;
            }
            self.p = p;
            self.up = self
                .up
                .lerp(up, 1. - (-17. * dt / n as f32).exp())
                .normalize_or_zero();
            done = true;
        }
        done
    }
    fn step(
        &mut self,
        dt: f32,
        c: Camera,
        torch: bool,
        playing: bool,
        ready: bool,
        out: &mut Contact,
    ) {
        let feet = c.eye - Y * EYE;
        let delta = feet - self.p;
        let range = flat(delta).length();
        let forward = heading(self.yaw);
        let target = flat(delta).normalize_or_zero();
        self.age += dt;
        let previous_left = self.left;
        self.left = (self.left - dt).max(0.);
        self.hurt = (self.hurt - dt).max(0.);
        if self.mode == Mode::Fold {
            return;
        }
        if delta.length_squared() > 25. * 25. {
            self.enter(Mode::Roam, 0.);
            self.seen = false;
            self.speed = 0.;
            return;
        }
        self.sight -= dt;
        if self.sight <= 0. {
            let sensing = if self.cave || c.day < 0.5 { 12. } else { 9.5 };
            self.seen = playing
                && c.motion.foot
                && range < sensing + if self.awareness > 0. { 3. } else { 0. }
                && delta.y.abs() < 3.7
                && foragers::visible(self.center(), c.eye);
            self.sight = if range < 5. {
                0.08
            } else {
                0.23 + 0.16 * unit(self.id)
            };
        }
        let aware = self.seen && playing && c.motion.foot;
        if aware {
            self.last = feet;
            self.awareness = 1.8;
        } else {
            self.awareness = (self.awareness - dt).max(0.);
        }
        self.plan.sense(feet, dt, aware);
        let chasing = flat(self.last - self.p).normalize_or_zero();
        let home = flat(self.home - self.p);
        let mut movement = Vec3::ZERO;
        let mut lunge = false;
        match self.mode {
            Mode::Roam => {
                if aware {
                    self.enter(Mode::Listen, 0.39);
                } else if self.left <= 0. {
                    let t = self.age * 0.42;
                    let to = home + heading(t.sin() * 2.3 + t * 0.65) * 1.7;
                    self.face(to, 1.62 * dt);
                    if to.length() > 0.32 {
                        movement = forward * 0.47;
                    }
                    if (t * 1.5).cos() > 0.76 {
                        self.left = 0.76;
                    }
                }
            }
            Mode::Listen => {
                self.face(chasing, 6.7 * dt);
                if self.left <= 0. {
                    self.enter(Mode::Stalk, 0.)
                }
            }
            Mode::Stalk | Mode::Flank => {
                self.face(chasing, 6.4 * dt);
                let d = heading(self.yaw);
                let side = Y.cross(d) * self.plan.side;
                let away = self.plan.velocity.dot(target);
                let approach = if away > 0.8 && range > 2.2 {
                    4.95
                } else if self.hp <= HP / 2 {
                    3.85
                } else {
                    3.2
                };
                if !playing || home.length() > 18. {
                    self.enter(Mode::BackOff, 1.3)
                } else if !aware {
                    self.enter(Mode::Search, self.awareness);
                } else if torch && range < 4.8 && self.hurt == 0. && self.plan.guard <= 0. {
                    // A flame buys room. An alerted hunter can work around it.
                    self.plan.guard = 4.4;
                    self.enter(Mode::BackOff, 1.05);
                } else if !ready {
                    // Don't stack pounces. Occupy the other side of the
                    // player while the first hunter is committed.
                    movement = side * 1.57 + d * ((range - 3.8) * 1.9).clamp(-1.95, 2.47);
                } else if self.mode == Mode::Flank && self.left > 0. && range > 2.35 && away < 1.25
                {
                    movement = side * 2.53 + d * ((range - 2.05) * 1.33).clamp(-1.6, 2.6);
                } else if self.plan.flank_delay <= 0. && (3.9..7.6).contains(&range) && away < 0.8 {
                    let drift = self.plan.velocity.dot(Y.cross(d));
                    if drift.abs() > 0.55 {
                        self.plan.side = drift.signum()
                    }
                    self.plan.flank_delay = 3.8;
                    self.enter(Mode::Flank, 0.50 + 0.33 * unit(self.id ^ 23));
                } else if let Some(attack) = self
                    .plan
                    .choose(range, target)
                    .filter(|_| delta.y.abs() < 1.15 && d.dot(target) > 0.89)
                {
                    self.begin(attack, delta);
                    out.call = 10;
                } else {
                    let lateral = self.plan.velocity.dot(Y.cross(d)).clamp(-2., 2.);
                    let velocity = if d.dot(target) > 0.61 && range > 1.6 {
                        approach
                    } else {
                        0.
                    };
                    movement = d * velocity + Y.cross(d) * lateral * 0.55;
                }
            }
            Mode::Search => {
                let gap = flat(self.last - self.p).length();
                if aware {
                    self.enter(Mode::Stalk, 0.);
                } else if self.left <= 0. || home.length() > 17. || !playing {
                    self.enter(Mode::BackOff, 1.9);
                } else if gap > 0.8 {
                    self.face(chasing, dt * 4.);
                    movement = heading(self.yaw) * 1.73;
                } else {
                    self.yaw += dt * (self.left * 4.).sin() * 2.25 * self.plan.side;
                }
            }
            Mode::Rear => {
                if !playing || !c.motion.foot {
                    self.enter(Mode::BackOff, 0.86)
                } else {
                    if aware {
                        self.aim(delta, dt)
                    }
                    if self.left <= 0. {
                        self.enter(Mode::Pounce, self.plan.attack.duration())
                    }
                }
            }
            Mode::Pounce => {
                movement = forward * (self.advance_attack(previous_left) / dt);
                lunge = true;
            }
            Mode::Breathe => {
                if self.left <= 0. {
                    self.plan.side = -self.plan.side;
                    if aware && (range < 2.4 || self.plan.velocity.dot(target) > 0.65) {
                        self.enter(Mode::Stalk, 0.)
                    } else {
                        self.enter(Mode::BackOff, 0.34);
                    }
                }
            }
            Mode::Stagger => {
                let v = self.plan.recoil;
                self.plan.recoil *= (-11. * dt).exp();
                movement = (v - self.plan.recoil) / (11. * dt);
                if self.left <= 0. {
                    self.enter(Mode::Stalk, 0.)
                }
            }
            Mode::BackOff => {
                if self.left <= 0. {
                    self.enter(
                        if aware && home.length() < 15. {
                            Mode::Stalk
                        } else {
                            Mode::Roam
                        },
                        0.,
                    );
                } else if aware && home.length() < 15. {
                    self.face(target, 4.9 * dt);
                    movement = target * (-1.58) + Y.cross(target) * self.plan.side * 1.45;
                } else if home.length() > 0.4 {
                    self.face(home, dt * 4.);
                    movement = heading(self.yaw) * 1.84;
                }
            }
            Mode::Fold => {}
        }
        let previous = self.p;
        let walked = self.walk(movement, dt);
        if !lunge && !walked && movement.length_squared() > 0.04 && self.mode != Mode::Stagger {
            let detour = Y.cross(movement) * self.plan.side * 0.72;
            if !self.walk(detour, dt) {
                self.plan.side = -self.plan.side;
                self.walk(-detour, dt);
            } else if self.mode == Mode::Flank {
                self.plan.side = -self.plan.side;
            }
        }
        let actual = flat(self.p - previous) / dt;
        let speed = if lunge { 0. } else { actual.length() };
        self.speed += (speed - self.speed) * (1. - (-dt * 17.).exp());
        if !lunge && speed > 0. {
            let facing = heading(self.yaw);
            self.plan.stride = vec3(Y.cross(facing).dot(actual), 0., facing.dot(actual)) / speed;
            let length = self.scale * self.stride_length();
            self.gait = (self.gait + TAU * speed * dt / length).rem_euclid(TAU);
        }
        if lunge {
            if !walked {
                self.plan.obstructed = true
            }
            if playing
                && c.motion.foot
                && !self.spent
                && self.contact_shape(feet)
                && foragers::visible(c.eye, self.center())
            {
                self.spent = true;
                out.damage = self.plan.attack.damage(self.cave);
                out.call = 11;
            }
            if self.left <= 0. {
                self.plan.misses = if self.spent {
                    0
                } else {
                    self.plan.misses.saturating_add(1)
                };
                self.enter(Mode::Breathe, self.plan.attack.recovery(self.spent));
            }
        }
    }
}

impl Web {
    fn age(&mut self, dt: f32) {
        let count = self.vacant.len();
        self.vacant.retain(|_, t| {
            *t -= dt;
            *t > 0.
        });
        if count != self.vacant.len() {
            self.visited = None;
        }
        self.injured.retain(|_, t| {
            t.1 -= dt;
            t.1 > 0.
        });
        self.rest = (self.rest - dt).max(0.);
        self.cooldown = (self.cooldown - dt).max(0.);
    }
    fn evolve(&mut self, dt: f32, c: Camera, torch: bool, playing: bool) -> Contact {
        self.age(dt);
        self.warning = None;
        self.source = None;
        let origin = self
            .sample
            .replace(c.eye)
            .filter(|p| p.distance_squared(c.eye) < 4.)
            .unwrap_or(c.eye);
        self.stream(c.eye);
        if playing && c.motion.foot {self.alert_nests(c.eye)}
        self.hunters.retain(|b| b.mode != Mode::Fold || b.left > 0.);
        let mut all = Contact::default();
        let mut ready = !self
            .hunters
            .iter()
            .any(|h| matches!(h.mode, Mode::Rear | Mode::Pounce));
        for h in &mut self.hunters {
            if h.hp < HP && h.hp > 0 && !self.injured.contains_key(&h.id) {
                h.hp = HP;
            }
            let mut hit = Contact::default();
            let steps = if h.p.distance_squared(c.eye) < 121. {
                (dt / MAX_STEP).ceil().clamp(1., 10.) as i32
            } else {
                1
            };
            for step in 1..=steps {
                let mut observation = c;
                observation.eye = origin.lerp(c.eye, step as f32 / steps as f32);
                h.step(
                    dt / steps as f32,
                    observation,
                    torch,
                    playing,
                    ready,
                    &mut hit,
                );
            }
            ready &= !matches!(h.mode, Mode::Rear | Mode::Pounce);
            if hit.damage > 0 && self.rest <= 0. {
                all.damage = hit.damage;
                self.source = Some(h.center());
                self.rest = 1.05;
            }
            if hit.call > 0 {
                all.call = hit.call;
            }
            if h.p.distance_squared(c.eye) < 7.5 * 7.5 {
                if h.mode == Mode::Rear || h.mode == Mode::Pounce {
                    self.warning = Some(h.plan.attack.warning())
                } else if self.warning.is_none()
                    && (h.mode == Mode::Breathe || h.mode == Mode::Stagger)
                {
                    self.warning = Some("Venomfang   /   Counter now")
                }
            }
        }
        all
    }
}
pub(super) fn tick(dt: f32, c: Camera, torch: bool, playing: bool) -> Contact {
    if !(dt > 0.) {
        return Contact::default();
    }
    WEB.with_borrow_mut(|s| s.evolve(dt.min(0.15), c, torch, playing))
}
pub(super) fn rest(seconds: f32) {
    WEB.with_borrow_mut(|s| {
        if seconds > 0. {
            s.age(seconds);
        }
        s.hunters.clear();
        s.nests.clear();
        s.visited = None;
        s.warning = None;
    })
}
pub(super) fn threat(c: Camera) -> Option<Vec3> {
    WEB.with_borrow(|s| {
        s.source
            .filter(|p| c.motion.foot && p.distance_squared(c.eye) < 25.)
    })
}
pub(super) fn warning() -> Option<&'static str> {
    WEB.with_borrow(|s| s.warning)
}
pub(super) fn lock_candidates(mut emit: impl FnMut(u64,Vec3)) {
    WEB.with_borrow(|s| {
        for h in &s.hunters {
            if h.hp > 0 { emit(h.id,h.center()); }
        }
    });
}
pub(super) fn acquire(c: Camera) -> Option<u64> {
    WEB.with_borrow(|s| {
        s.hunters
            .iter()
            .filter(|h| h.hp > 0)
            .filter_map(|h| {
                let ray = h.center() - c.eye;
                let a = ray.normalize_or_zero().dot(c.dir());
                (a > 0.34
                    && ray.length_squared() < 19. * 19.
                    && foragers::visible(c.eye, h.center()))
                .then_some((h.id, ray.length() + 10. * (1. - a)))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|v| v.0)
    })
}
pub(super) fn alert(id:u64)->&'static str {
    WEB.with_borrow(|s| match s.hunters.iter().find(|h|h.id==id).map(|h|h.plan.attack){
        Some(Attack::Sweep)=>"Sweep!",
        Some(Attack::Bite)=>"Bite!",
        Some(Attack::Bound)=>"Leap!",
        None=>""
    })
}
pub(super) fn tracked(id: u64, c: Camera) -> Option<(Vec3, f32, bool)> {
    WEB.with_borrow(|s| {
        s.hunters
            .iter()
            .find(|h| h.id == id && h.hp > 0)
            .and_then(|h| {
                let p = h.center();
                (p.distance_squared(c.eye) < 24. * 24. && foragers::visible(c.eye, p)).then_some((
                    p,
                    h.hp as f32 / HP as f32,
                    matches!(h.mode, Mode::Rear | Mode::Pounce),
                ))
            })
    })
}
pub(super) fn near_pass(id: u64, c: Camera) -> bool {
    WEB.with_borrow(|s| {
        s.hunters.iter().any(|h| {
            h.id == id
                && matches!(h.mode, Mode::Rear | Mode::Pounce)
                && (h.mode == Mode::Pounce || h.left < 0.18)
                && flat(h.p - c.eye).length() < 3.6
        })
    })
}
pub(super) fn strike(c: Camera, lock: Option<u64>, combo: usize) -> Option<String> {
    WEB.with_borrow_mut(|s| {
        let h = s
            .hunters
            .iter_mut()
            .filter(|h| h.hp > 0 && lock.is_none_or(|id| id == h.id))
            .filter(|h| {
                let ray = h.center() - c.eye;
                ray.length_squared() < REACH * REACH
                    && ray.normalize_or_zero().dot(c.dir())
                        > if lock.is_some() { 0.27 } else { 0.61 }
                    && foragers::visible(c.eye, h.center())
            })
            .min_by(|a, b| {
                a.p.distance_squared(c.eye)
                    .total_cmp(&b.p.distance_squared(c.eye))
            })?;
        if s.cooldown > 0. {
            return None;
        }
        s.cooldown = 0.24;
        let punish = h.mode == Mode::Breathe;
        h.hp =
            h.hp.saturating_sub(if combo >= 2 || punish { 3 } else { 2 });
        h.hurt = 0.28;
        h.last = c.eye - Y * EYE;
        h.awareness = 2.;
        if h.hp == 0 {
            h.enter(Mode::Fold, 1.5);
            s.injured.remove(&h.id);
            super::pilot::defeated(h.id);
            s.vacant.insert(h.id, 245. + unit(h.id ^ 42) * 95.);
            let mut drop_key = h.id;
            while s.drops.contains_key(&drop_key) {
                drop_key = ID | (drop_key.wrapping_add(1) & !MASK);
            }
            s.drops.insert(drop_key, h.p);
            s.warning = None;
            Some("Venomfang fell    /    Collect chitin and silk".into())
        } else {
            s.injured.insert(h.id, (h.hp, 120.));
            let note = if h.recoil(c.eye, combo >= 2, punish) {
                "Stagger"
            } else {
                "Brace"
            };
            Some(format!(
                "Venomfang   /   {note}   /   {} of {} health",
                h.hp, HP
            ))
        }
    })
}
fn closest(s: &Web, c: Camera, auto: bool) -> Option<u64> {
    let feet = c.eye - Y * EYE;
    let r = if auto { 1.45 } else { 2.65 };
    s.drops
        .iter()
        .filter(|(_, p)| {
            p.distance_squared(feet) < r * r && foragers::visible(c.eye, **p + Y * 0.38)
        })
        .min_by(|a, b| {
            a.1.distance_squared(feet)
                .total_cmp(&b.1.distance_squared(feet))
        })
        .map(|(&id, _)| id)
}
pub(super) fn prompt(c: Camera) -> Option<String> {
    WEB.with_borrow(|s| closest(s, c, false).map(|_| "Collect chitin and silk".to_owned()))
}
pub(super) fn take(c: Camera, auto: bool) -> Option<(u32, u32)> {
    WEB.with_borrow_mut(|s| {
        let id = closest(s, c, auto)?;
        s.drops.remove(&id);
        Some((1, 2))
    })
}
pub(super) fn draw(m: &mut Mesh, c: Camera) {
    WEB.with_borrow(|s| art::draw(s, m, c))
}
pub(super) fn separate(c: &mut Camera) {
    den::separate(c)
}
pub(super) fn cave_visit(c:Camera)->Option<Camera>{den::cave_visit(c)}
pub(super) fn focus(c: Camera) -> Option<Camera> {
    den::focus(c)
}
pub(super) fn save() -> Value {
    den::save()
}
pub(super) fn load(v: &Value) {
    den::load(v)
}
