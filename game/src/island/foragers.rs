//! Shore boars root in dry clearings. A cell identifies the individual even
//! after its grass changes or the player revisits the island. Vacant dens
//! recover on the world's clock independently of any meat left on the shore.
use super::{clearance, construction, terrain, world, Camera, Mesh};
use glam::{vec3, Vec3};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::f32::consts::{PI, TAU};

const CELL: f32 = 32.;
const Y: Vec3 = Vec3::Y;
const EYE: f32 = 1.62;
// Avoid the shader's fish and vent tags, including interpolation roundoff.
const COAT: f32 = 20.25;

mod coat;
mod orchard;
mod returns;

pub(super) struct Herd {
    pub hp: u32,
    pub meat: u32,
    pub hide: u32,
    // Parcel keys are independent of den occupancy after the first hunt.
    spoils: BTreeMap<u64, Option<Vec3>>,
    dens: returns::Dens,
    orchard: orchard::Visits,
    alert: Option<(&'static str, f32)>,
    calling: bool,
    live: Vec<Boar>,
    fallen_bodies: Vec<Boar>,
    source: Option<Vec3>,
    safety: f32,
    region: Option<(u64, i32, i32)>,
    ground_revision: Option<u64>,
    recovery: f32,
    cooldown: f32,
}
impl Default for Herd {
    fn default() -> Self {
        Self {
            hp: 100,
            meat: 0,
            hide: 0,
            spoils: BTreeMap::new(),
            dens: Default::default(),
            orchard: Default::default(),
            alert: None,
            calling: false,
            live: Vec::new(),
            fallen_bodies: Vec::new(),
            source: None,
            safety: 0.,
            region: None,
            ground_revision: None,
            recovery: 0.,
            cooldown: 0.,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mood {
    Root,
    Watch,
    Stumble,
    Paw,
    Dash,
    Catch,
    Retreat,
    Fallen,
}

// A charge preserves its heading. The tusk swing stays close to the body
// and follows the head instead of using the forward charge volume.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Assault {
    Charge,
    Hook,
}
impl Assault {
    fn warning(self) -> &'static str {
        match self {
            Self::Charge => "Boar charge   /   Sidestep",
            Self::Hook => "Tusk swing   /   Roll back",
        }
    }
    fn damage(self, running: f32) -> u32 {
        match self {
            Self::Charge => 23 + (running.min(6.5) * 0.97) as u32,
            Self::Hook => 19,
        }
    }
}
const HOOK_TIME: f32 = 0.37;

struct Boar {
    id: u64,
    home: Vec3,
    p: Vec3,
    up: Vec3,
    yaw: f32,
    gait: f32,
    age: f32,
    state: Mood,
    left: f32,
    elapsed: f32,
    flinch: f32,
    eating: bool,
    hits: u8,
    pace: f32,
    tactic: Assault,
    side: f32,
    grit: f32,
    last_feet: Option<Vec3>,
    player_v: Vec3,
    pressure: f32,
    escape: bool,
}
fn noise(k: u64) -> f32 {
    (world::mix(k) >> 40) as f32 / 16777216.
}
fn flat(v: Vec3) -> Vec3 {
    v.with_y(0.)
}
fn heading(a: f32) -> Vec3 {
    vec3(a.cos(), 0., a.sin())
}
fn ground(p: Vec3) -> Option<(Vec3, Vec3)> {
    let (q, n) = terrain::bed_contact(p.x, p.z);
    (q.y > 0.33
        && n.y > 0.78
        && [Vec3::X, Vec3::Z, -Vec3::X, -Vec3::Z].into_iter().all(|d| {
            let t = q + d * 0.65;
            (terrain::rock_top(t.x, t.z) - q.y).abs() < 0.62
        })
        && !construction::supports_at(q, 0.58)
        && clearance::swimmable(q + Y * 0.62, 0.38)
        && construction::room(q + Y * EYE))
    .then_some((q, n))
}
pub(super) fn visible(a: Vec3, b: Vec3) -> bool {
    let steps = (a.distance(b) * 3.5).ceil().clamp(7., 80.) as usize;
    (1..steps).all(|i| {
        let p = a.lerp(b, i as f32 / steps as f32);
        construction::swimmable(p) && terrain::safe(p) && clearance::swimmable(p, 0.065)
    })
}

impl Boar {
    fn new(id: u64, p: Vec3, up: Vec3) -> Self {
        Self {
            id,
            home: p,
            p,
            up,
            yaw: noise(id ^ 3) * TAU,
            gait: 0.,
            age: noise(id ^ 4) * 21.,
            state: Mood::Root,
            left: 0.,
            elapsed: 0.,
            flinch: 0.,
            eating: false,
            hits: 0,
            pace: 0.,
            tactic: Assault::Charge,
            side: if id & 1 == 0 { 1. } else { -1. },
            grit: 0.,
            last_feet: None,
            player_v: Vec3::ZERO,
            pressure: 0.,
            escape: false,
        }
    }
    fn enter(&mut self, state: Mood, left: f32) {
        self.state = state;
        self.left = left;
        self.elapsed = 0.;
        self.eating = false;
    }
    #[cfg(test)]
    fn contact(&mut self) -> bool {
        self.contact_with(0)
    }
    fn contact_with(&mut self, combo: usize) -> bool {
        let punish = self.state == Mood::Catch;
        self.hits += if combo >= 2 && punish { 2 } else { 1 };
        self.pressure = 6.;
        self.flinch = 1.;
        let braced = self.state == Mood::Dash || self.state == Mood::Paw && self.left <= 0.26;
        if combo >= 2 || punish || !braced && self.grit <= 0. {
            self.grit = 1.15;
            self.enter(
                Mood::Stumble,
                if combo >= 2 || punish { 0.43 } else { 0.21 },
            );
        }
        self.hits >= 3
    }
    fn windup(&mut self, near: f32, direction: Vec3, wary: f32) {
        // Keep the large forward commitment for a fleeing player. Switch
        // to the tusks for someone staying inside the turning radius.
        let dir = direction.normalize_or_zero();
        let across = self.player_v.dot(Y.cross(dir));
        if across.abs() > 0.48 {
            self.side = across.signum()
        }
        self.tactic =
            if near < 1.89 && self.player_v.dot(dir) < 0.86 && self.tactic != Assault::Hook {
                Assault::Hook
            } else {
                Assault::Charge
            };
        let delay = match self.tactic {
            Assault::Charge => 0.55 + 0.21 * wary,
            Assault::Hook => 0.43 + 0.08 * wary,
        };
        self.enter(Mood::Paw, delay);
    }
    fn hook_angle(&self) -> f32 {
        let phase = (self.elapsed / HOOK_TIME).clamp(0., 1.);
        self.side * (phase * PI).cos() * 0.99
    }
    fn in_hook(&self, to: Vec3) -> bool {
        if !(0.07..=0.30).contains(&self.elapsed) {
            return false;
        }
        let d = heading(self.yaw - self.hook_angle());
        let horn = d * d.dot(to).clamp(0.55, 1.3);
        horn.distance_squared(to) < 0.54 * 0.54
    }
    fn observe(&mut self, dt: f32, feet: Vec3, visible: bool) {
        if let Some(last) = self.last_feet.filter(|_| visible) {
            let v = flat(feet - last) / dt;
            self.player_v = if v.length_squared() <= 144. {
                self.player_v
                    .lerp(v.clamp_length_max(4.8), 1. - (-dt * 10.).exp())
            } else {
                Vec3::ZERO
            }
        } else {
            self.player_v = Vec3::ZERO
        }
        self.last_feet = visible.then_some(feet);
    }
    fn face(&mut self, v: Vec3, step: f32) {
        let d = v.z.atan2(v.x) - self.yaw;
        self.yaw += d.sin().atan2(d.cos()).clamp(-step, step);
    }
    fn anim(&mut self, dt: f32) {
        self.age += dt;
        self.left -= dt;
        self.grit = (self.grit - dt).max(0.);
        self.pressure = (self.pressure - dt).max(0.);
        self.elapsed += dt;
        self.flinch = (self.flinch - 3.7 * dt).max(0.);
    }
    fn scale(&self) -> f32 {
        0.86 + noise(self.id ^ 27) * 0.30
    }
    fn stride(&self) -> f32 {
        0.69 + 0.17 * self.pace.min(6.8)
    }
    fn walk(&mut self, pace: f32, dt: f32, fences: &[(Vec3, Vec3)]) -> bool {
        let travel = pace * dt;
        let step = self.p + heading(self.yaw) * travel;
        if !orchard::clear(self.p, step, fences, 0.39) {
            return false;
        }
        if let Some((p, n)) =
            ground(step).filter(|(p, _)| (p.y - self.p.y).abs() < 0.14 + travel.abs() * 0.74)
        {
            self.p = p;
            self.up = self.up.lerp(n, dt * 6.).normalize_or_zero();
            self.pace = pace.abs();
            self.gait = (self.gait + TAU * travel / (self.scale() * self.stride())).rem_euclid(TAU);
            true
        } else {
            false
        }
    }
    #[cfg(test)]
    fn move_one(&mut self, dt: f32, feet: Vec3, peace: bool) -> bool {
        self.free(dt, feet, peace, &[])
    }
    fn free(&mut self, dt: f32, feet: Vec3, peace: bool, fences: &[(Vec3, Vec3)]) -> bool {
        self.anim(dt);
        self.eating = false;
        let to = flat(feet - self.p);
        let near = to.length();
        let can_reach = !peace && (feet.y - self.p.y).abs() < 1.25;
        let home = flat(self.home - self.p);
        let wary = noise(self.id ^ 913);
        let unblocked = can_reach && near < 9. && orchard::clear(self.p, feet, fences, 0.16);
        let active = unblocked && visible(self.p + Y * 0.62, feet + Y * 0.84);
        self.observe(dt, feet, active);
        let wants_space = unblocked
            && near
                < if self.pressure > 0. {
                    7.9
                } else {
                    3.35 + wary * 1.92
                };
        if (!can_reach || near > 9.) && matches!(self.state, Mood::Stumble | Mood::Paw | Mood::Dash)
        {
            self.enter(Mood::Retreat, 2.3);
        }
        let mut pace = 0.;
        let mut bump = false;
        match self.state {
            Mood::Root => {
                if wants_space && self.left <= 0. {
                    self.enter(
                        Mood::Watch,
                        if self.pressure > 0. {
                            0.22
                        } else {
                            0.49 + 0.15 * wary
                        },
                    );
                } else if home.length() > 4.8 || (self.age * 0.89).sin() > 0.08 {
                    let direction = if home.length() > 4.8 {
                        home
                    } else {
                        heading(
                            noise(self.id ^ 8) * TAU
                                + 1.8 * (self.age * 0.38).sin()
                                + self.age * 0.22,
                        )
                    };
                    self.face(direction, dt * 1.6);
                    pace = 0.62;
                }
            }
            Mood::Watch => {
                self.face(to, dt * 4.);
                if self.left <= 0. {
                    if active && (self.hits > 0 || near < 2.35 || (wary > 0.53 && near < 4.1)) {
                        self.windup(near, to, wary);
                    } else {
                        self.enter(Mood::Retreat, 1.65);
                    }
                }
            }
            Mood::Stumble => {
                self.face(to, dt * 8.);
                pace = -2.29 * (1. - (self.elapsed * 4.).min(1.));
                if self.left <= 0. {
                    if active {
                        self.windup(near, to, wary)
                    } else {
                        self.enter(Mood::Retreat, 0.95)
                    }
                }
            }
            Mood::Paw => {
                // Anticipate movement, then hold the bearing through release.
                let hook = self.tactic == Assault::Hook;
                if self.left > if hook { 0.27 } else { 0.33 } {
                    self.face(
                        to + if hook {
                            Vec3::ZERO
                        } else {
                            self.player_v * 0.29
                        },
                        dt * 6.7,
                    );
                }
                if !hook && self.left > 0.28 && near < 2.1 {
                    pace = -0.58
                }
                if !unblocked {
                    self.enter(Mood::Retreat, 1.45);
                } else if self.left <= 0. {
                    self.enter(
                        Mood::Dash,
                        if hook { HOOK_TIME } else { 0.87 + 0.22 * wary },
                    );
                }
            }
            Mood::Dash => {
                let hook = self.tactic == Assault::Hook;
                if active
                    && (if hook {
                        self.in_hook(to)
                    } else {
                        self.in_charge_lane(to)
                    })
                {
                    bump = true;
                    self.escape = false;
                    self.enter(Mood::Catch, if hook { 0.39 } else { 0.59 });
                } else if self.left <= 0. {
                    self.escape = true;
                    self.enter(Mood::Catch, if hook { 0.72 } else { 0.94 });
                } else if hook {
                    pace = 0.85 * (PI * self.elapsed / HOOK_TIME).sin().max(0.);
                } else {
                    let launch = (self.elapsed * 5.8).min(1.);
                    pace = 2.8 + launch * (3.95 + 1.37 * wary);
                }
            }
            Mood::Catch => {
                // Plant the forefeet and recover. A successful sidestep
                // gives a longer counterattack than taking the charge.
                if self.left < 0.24 {
                    self.face(to, dt * 2.7)
                }
                if self.left <= 0. {
                    self.side = -self.side;
                    if self.pressure > 0. && active && near < 5.5 && home.length() < 9. {
                        self.enter(Mood::Watch, if self.escape { 0.33 } else { 0.19 });
                    } else {
                        self.enter(Mood::Retreat, 1.25);
                    }
                }
            }
            Mood::Fallen => return false,
            Mood::Retreat => {
                let flank = Y.cross(to) * self.side * 0.91;
                self.face(
                    if home.length() > 6. {
                        home
                    } else if self.left < 0.61 && active && self.hits > 0 {
                        to + flank * 0.45
                    } else {
                        -to + flank
                    },
                    dt * 6.7,
                );
                if self.left <= 0. {
                    if self.hits > 0 && near < 5.8 && active {
                        self.enter(Mood::Watch, 0.35 + wary * 0.5)
                    } else {
                        self.enter(Mood::Root, 3.2)
                    }
                } else if heading(self.yaw).dot(to) < 0. || near > 2. {
                    pace = 1.88;
                }
            }
        }
        self.pace = 0.;
        if pace != 0. && !self.walk(pace, dt, fences) {
            if self.state == Mood::Dash {
                self.escape = true;
                self.enter(Mood::Catch, 1.03);
            } else {
                self.yaw += dt * 8.;
            }
        }
        bump
    }
    fn in_charge_lane(&self, to: Vec3) -> bool {
        let forward = heading(self.yaw);
        let ahead = forward.dot(to);
        (-0.13..1.36).contains(&ahead) && Y.cross(forward).dot(to).abs() < 0.66
    }
}

impl Herd {
    fn adjust_ground(&mut self) {
        let revision = terrain::digging::mask().map(|m| m.revision());
        if self.ground_revision == revision {
            return;
        }
        self.ground_revision = revision;
        // Never leave a parcel hovering after the player excavates the bank.
        for p in self.spoils.values_mut().flatten() {
            p.y = terrain::bed_contact(p.x, p.z).0.y;
        }
        self.live.retain_mut(|b| {
            let (p, n) = terrain::bed_contact(b.p.x, b.p.z);
            if (b.p.y - p.y).abs() < 0.05 {
                return true;
            }
            if p.y > 0.33 && n.y > 0.78 {
                b.p = p;
                b.up = n;
                return true;
            }
            if let Some((p, n)) = ground(b.home) {
                b.p = p;
                b.up = n;
                b.enter(Mood::Root, 2.);
                return true;
            }
            false
        });
    }
    fn stream(&mut self, eye: Vec3, dir: Vec3, fences: &[(Vec3, Vec3)]) {
        let seed = world::active().seed;
        let x = (eye.x / CELL).floor() as i32;
        let z = (eye.z / CELL).floor() as i32;
        if self.region == Some((seed, x, z)) {
            return;
        }
        self.region = Some((seed, x, z));
        self.live
            .retain(|b| flat(b.home - eye).length_squared() < 116. * 116.);
        for i in x - 2..=x + 2 {
            for j in z - 2..=z + 2 {
                let id = world::key(seed, 0x626f6172, i, j, 0);
                if self.dens.waiting(id) || self.live.iter().any(|b| b.id == id) {
                    continue;
                }
                for k in 0..7u64 {
                    let x = (i as f32 + 0.13 + noise(id ^ (k * 2 + 16)) * 0.74) * CELL;
                    let z = (j as f32 + 0.13 + noise(id ^ (k * 2 + 17)) * 0.74) * CELL;
                    if x.abs().max(z.abs()) >= world::bound() || terrain::height(x, z) < 0.26 {
                        continue;
                    }
                    if let Some((p, up)) = ground(vec3(x, 0., z)) {
                        if construction::protects(p, 0.42) {
                            continue;
                        }
                        // Avoid spawning on narrow headlands with no escape route.
                        if (0..8)
                            .filter(|s| {
                                let q = p + heading(*s as f32 * TAU / 8.) * 1.58;
                                (terrain::rock_top(q.x, q.z) - p.y).abs() < 0.95
                            })
                            .count()
                            < 6
                        {
                            continue;
                        }
                        if self.dens.occupied_site(id, p, eye, dir) || orchard::enclosed(p, fences)
                        {
                            continue;
                        }
                        self.dens.settle(id, &mut self.spoils);
                        self.live.push(Boar::new(id, p, up));
                        break;
                    }
                }
            }
        }
    }
    fn recover(&mut self, dt: f32) {
        self.recovery += dt * 5.;
        self.hp = self
            .hp
            .saturating_add(self.recovery.floor() as u32)
            .min(100);
        self.recovery = self.recovery.fract();
    }
    pub fn tick(&mut self, dt: f32, c: Camera, resting: bool) {
        let _ = self.garden_tick(dt, c, resting, &[], &[]);
    }
    pub fn warning_call(&mut self) -> bool {
        std::mem::take(&mut self.calling)
    }
    pub fn threat(&self, c: Camera) -> Option<Vec3> {
        self.source
            .filter(|p| c.motion.foot && p.distance_squared(c.eye) < 25.)
    }
    pub fn warning(&self) -> Option<&'static str> {
        self.alert.map(|a| a.0)
    }
    pub fn garden_tick(
        &mut self,
        dt: f32,
        c: Camera,
        resting: bool,
        crops: &[(u64, Vec3)],
        fences: &[(Vec3, Vec3)],
    ) -> Option<u64> {
        if !dt.is_finite() || dt <= 0. {
            return None;
        }
        if self.dens.advance(dt) {
            self.region = None;
        }
        if let Some((msg, seconds)) = self.alert {
            self.alert = (seconds > dt).then_some((msg, seconds - dt));
        }
        let dt = dt.min(0.10);
        self.cooldown = (self.cooldown - dt).max(0.);
        self.source = None;
        self.safety = (self.safety - dt).max(0.);
        self.fallen_bodies.retain_mut(|b| {
            b.anim(dt);
            b.left > 0.
        });
        if resting {
            self.recover(dt);
        }
        if c.eye.y < -6. {
            self.live.clear();
            self.alert = None;
            self.calling = false;
            self.orchard.reset();
            self.region = None;
            return None;
        }
        self.adjust_ground();
        self.stream(c.eye, c.dir(), fences);
        let feet = c.eye - Y * EYE;
        let peace = resting || !c.motion.foot || self.hp == 0;
        let event = self
            .orchard
            .advance(dt, c, peace, &mut self.live, crops, fences);
        if let Some(call) = event.call {
            self.calling = true;
            self.alert = Some((call, 3.4));
        }
        for b in &mut self.live {
            if event.boar == Some(b.id) || b.p.distance_squared(feet) > 54. * 54. {
                continue;
            }
            let prev = b.state;
            let pace = b.pace;
            if b.free(dt, feet, peace || self.hp == 0, fences) && self.safety <= 0. {
                self.hp = self.hp.saturating_sub(b.tactic.damage(pace));
                self.source = Some(b.p + Y * 0.59);
                self.safety = 0.75;
            }
            if b.state == Mood::Paw && prev != Mood::Paw {
                self.alert = Some((b.tactic.warning(), b.left + 0.38));
                self.calling = true;
            }
        }
        event.eaten
    }
    pub fn lock_candidates(&self, mut emit: impl FnMut(u64,Vec3)) {
        for b in &self.live { emit(b.id,b.p + Y * 0.59); }
    }
    pub fn acquire(&self, c: Camera) -> Option<u64> {
        self.live
            .iter()
            .filter_map(|b| {
                let p = b.p + Y * 0.59;
                let ray = p - c.eye;
                let a = ray.normalize_or_zero().dot(c.dir());
                (a > 0.46 && ray.length() < 18. && visible(c.eye, p))
                    .then_some((b.id, ray.length() + 12. * (1. - a)))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|v| v.0)
    }
    pub fn near_pass(&self, id: u64, c: Camera) -> bool {
        self.live.iter().any(|b| {
            let delta = c.eye - Y * EYE - b.p;
            let d = heading(b.yaw);
            b.id == id
                && b.state == Mood::Dash
                && delta.y.abs() < 1.18
                && (-0.24..1.38).contains(&delta.dot(d))
                && delta.dot(Y.cross(d)).abs() < 1.52
        })
    }
    pub fn separate(&self, c: &mut Camera) {
        if !c.motion.foot {
            return;
        }
        for b in &self.live {
            let delta = c.eye - Y * EYE - b.p;
            let flat = delta.with_y(0.);
            if delta.y.abs() > 1.16 || flat.length_squared() >= 0.94 * 0.94 {
                continue;
            }
            let mut next = *c;
            next.eye += flat.normalize_or(-heading(b.yaw)) * (0.94 - flat.length()).min(0.18);
            if super::walking::valid(next) && visible(c.eye, b.p + Y * 0.59) {
                c.eye = next.eye;
            }
        }
    }
    pub fn tracked(&self, id: u64, c: Camera) -> Option<(Vec3, f32, bool)> {
        self.live.iter().find(|b| b.id == id).and_then(|b| {
            let p = b.p + Y * 0.59;
            (c.motion.foot && p.distance(c.eye) < 22. && visible(c.eye, p)).then_some((
                p,
                (3 - b.hits) as f32 / 3.,
                matches!(b.state, Mood::Paw | Mood::Dash),
            ))
        })
    }
    fn target(&self, c: Camera) -> Option<usize> {
        self.in_reach(c, None)
    }
    fn in_reach(&self, c: Camera, lock: Option<u64>) -> Option<usize> {
        self.live
            .iter()
            .enumerate()
            .filter_map(|(i, b)| {
                let p = b.p + Y * 0.59;
                if lock.is_some_and(|id| id != b.id) {
                    return None;
                }
                let d = p - c.eye;
                let alignment = d.normalize_or_zero().dot(c.dir());
                if d.length_squared() > 3.55 * 3.55 || alignment < 0.72 || !visible(c.eye, p) {
                    return None;
                }
                Some((i, d.length_squared() * (1.1 - alignment)))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|r| r.0)
    }
    pub fn strike(&mut self, c: Camera, lock: Option<u64>) -> Option<String> {
        self.strike_with(c, lock, 0)
    }
    pub fn strike_with(&mut self, c: Camera, lock: Option<u64>, combo: usize) -> Option<String> {
        if !c.motion.foot {
            return None;
        }
        let i = self.in_reach(c, lock)?;
        if self.hp == 0 {
            return Some("Exhausted · Sit by a campfire".into());
        }
        if self.cooldown > 0. {
            return Some("Boar · Keep clear".into());
        }
        self.cooldown = 0.39;
        if self.live[i].contact_with(combo) {
            let mut b = self.live.swap_remove(i);
            self.fallen(b.id, b.p);
            b.enter(Mood::Fallen, 1.33);
            b.pace = 0.;
            self.fallen_bodies.push(b);
            self.alert = None;
            Some("Boar · Pick up meat and hide".into())
        } else {
            Some(
                if self.live[i].state == Mood::Stumble {
                    "Boar staggered"
                } else {
                    "Boar braced   /   Dodge"
                }
                .into(),
            )
        }
    }
    fn closest(&self, feet: Vec3) -> Option<(u64, Vec3)> {
        self.spoils
            .iter()
            .filter_map(|(&id, &p)| p.map(|v| (id, v)))
            .filter(|&(_, p)| feet.distance_squared(p) < 2.55 * 2.55)
            .min_by(|a, b| {
                a.1.distance_squared(feet)
                    .total_cmp(&b.1.distance_squared(feet))
            })
    }
    fn collect(&mut self, id: u64) -> Option<String> {
        self.spoils.get_mut(&id)?.take()?;
        self.picked_up(id);
        let amount = 2 + (id % 2) as u32;
        self.meat = self.meat.saturating_add(amount);
        self.hide = self.hide.saturating_add(1);
        Some(format!("+{amount} meat   +1 hide"))
    }
    pub fn take(&mut self, c: Camera) -> Option<String> {
        let (id, p) = self.closest(c.eye - Y * EYE)?;
        if !visible(c.eye, p + Y * 0.25) {
            return None;
        }
        self.collect(id)
    }
    pub fn prompt(&self, c: Camera) -> Option<String> {
        if let Some((_, p)) = self.closest(c.eye - Y * EYE) {
            if visible(c.eye, p + Y * 0.25) {
                return Some("Collect meat and hide".into());
            }
        }
        if !c.motion.foot {
            return None;
        }
        if self
            .live
            .iter()
            .any(|b| matches!(b.state, Mood::Paw | Mood::Dash) && b.p.distance_squared(c.eye) < 49.)
        {
            return Some("Boar · Step aside!".into());
        }
        let b = &self.live[self.target(c)?];
        Some(format!("Shore boar · {}/3", 3 - b.hits))
    }
    pub fn save(&self) -> Value {
        let marks: Vec<_> = self
            .spoils
            .iter()
            .map(|(&k, p)| (k, p.map(|v| v.to_array())))
            .collect();
        json!({"hp":self.hp,"meat":self.meat,"hide":self.hide,"marks":marks,
            "dens":self.dens.save(),"forage":self.orchard.save()})
    }
    pub fn load(v: &Value) -> Self {
        let count = |name: &str, default: u32| {
            v.get(name)
                .and_then(Value::as_u64)
                .and_then(|n| u32::try_from(n).ok())
                .unwrap_or(default)
        };
        let mut herd = Self {
            hp: count("hp", 100).min(100),
            meat: count("meat", 0),
            hide: count("hide", 0),
            ..Self::default()
        };
        if let Some(marks) = v["marks"].as_array() {
            for e in marks.iter().take(16384) {
                let Ok((id, pos)) = serde_json::from_value::<(u64, Option<[f32; 3]>)>(e.clone())
                else {
                    continue;
                };
                let p = pos
                    .map(Vec3::from)
                    .filter(|v| v.is_finite() && v.abs().max_element() < 4096.);
                herd.spoils.entry(id).or_insert(p);
            }
        }
        herd.dens = returns::Dens::load(&v["dens"], &herd.spoils);
        herd.orchard = orchard::Visits::load(&v["forage"]);
        herd
    }

    pub fn draw(&self, m: &mut Mesh, c: Camera) {
        let dir = c.dir();
        for boar in self.live.iter().chain(&self.fallen_bodies) {
            let d = boar.p - c.eye;
            if d.dot(dir) < -2. || d.length_squared() > 49. * 49. {
                continue;
            }
            boar.draw(m, d.length_squared() < 15. * 15.);
        }
        for (&id, &p) in &self.spoils {
            let Some(p) = p else { continue };
            if p.distance_squared(c.eye) > 34. * 34. {
                continue;
            }
            parcel(m, p, c.t + noise(id) * 7.);
        }
    }
}

// Fur, feet and wrapped parcels are authored in a local frame so animals
// pitch with the slope while a rooting muzzle can move independently.
use glam::Mat3;
#[derive(Clone, Copy)]
struct Pose {
    root: Vec3,
    frame: Mat3,
    scale: f32,
}
impl Pose {
    fn at(&self, v: Vec3) -> Vec3 {
        self.root + self.frame * v * self.scale
    }
    fn hinge(self, at: Vec3, angle: f32) -> Self {
        Self {
            root: self.at(at),
            frame: self.frame * Mat3::from_rotation_z(angle),
            ..self
        }
    }
    fn oval(&self, m: &mut Mesh, p: Vec3, r: Vec3, col: Vec3, res: u32) {
        let base = m.vtx.len() as u32;
        let rings = res / 2;
        let origin = self.at(p);
        // One vertex at each pole. Never emit collapsed cap triangles.
        for sign in [-1., 1.] {
            let n = self.frame.x_axis * sign;
            m.v(origin + n * r.x * self.scale, n, col, COAT, 1.);
        }
        for i in 1..rings {
            let (x, rho) = (PI * (i as f32 / rings as f32 - 0.5)).sin_cos();
            for j in 0..res {
                let (s, c) = (TAU * j as f32 / res as f32).sin_cos();
                let u = vec3(x, rho * c, rho * s);
                let normal = self.frame * (u / r).normalize();
                let coat =
                    col * (0.86 + 0.18 * u.y + 0.046 * (j as f32 * 7. + i as f32 * 23.).sin());
                m.v(
                    origin + self.frame * (r * u) * self.scale,
                    normal,
                    coat,
                    COAT,
                    1.,
                );
            }
            let start = base + 2 + (i - 1) * res;
            for j in 0..res {
                let a = start + j;
                let b = start + (j + 1) % res;
                if i == 1 {
                    m.tri(base, b, a)
                }
                if i + 1 == rings {
                    m.tri(a, b, base + 1)
                } else {
                    m.quad(a, b, b + res, a + res)
                }
            }
        }
    }
}
impl Boar {
    fn draw(&self, m: &mut Mesh, detail: bool) {
        let start = m.vtx.len();
        let run = self.pace.min(2.) * 0.5;
        let breathe = (self.age * 3.2).sin()
            * if self.state == Mood::Fallen { 0. } else { 1. };
        let gallop = ((self.pace - 2.) * 0.54).clamp(0., 1.);
        let brace = match self.state {
            Mood::Paw => (self.elapsed * 5.).min(1.) * 0.048,
            Mood::Catch => (1. - self.elapsed * 3.6).max(0.) * 0.087,
            _ => self.flinch * 0.035,
        };
        let bounce = (self.gait * 2.).cos() * -0.025 * run + breathe * 0.008
            + 0.047 * gallop * (self.gait - 1.2).cos() - brace;
        let arch = match self.state {
            Mood::Stumble => 0.045 + 0.103 * self.flinch,
            Mood::Paw => -0.075 + 0.028 * (self.elapsed * 15.).sin(),
            Mood::Dash => -0.07 + gallop * 0.094 * self.gait.sin(),
            Mood::Catch => -0.16 * (1. - (self.elapsed * 2.6).min(1.)),
            _ => 0.015 * breathe,
        };
        let side = heading(self.yaw).cross(self.up).normalize();
        let fwd = self.up.cross(side).normalize();
        let fall = if self.state == Mood::Fallen {
            let p = (self.elapsed * 2.9).clamp(0., 1.);
            p * p * (3. - 2. * p)
        } else {
            0.
        };
        let sink = if self.state == Mood::Fallen {
            (1. - self.left * 1.48).max(0.)
        } else {
            0.
        };
        let roll = Mat3::from_rotation_x(self.side * fall * 1.45);
        let scale = self.scale();
        let frame = Mat3::from_cols(fwd, self.up, side);
        let pose = Pose {
            root: self.p
                + frame
                    * ((Y * 0.53 - roll * Y * 0.53) * scale
                        + vec3(-0.21 * fall, -0.17 * fall, 0.)),
            frame: frame * roll,
            scale,
        };
        let mut body = pose.hinge(vec3(-0.08 * self.flinch, 0.58 + bounce, 0.), arch);
        body.frame *= Mat3::from_rotation_x(0.058 * run * self.gait.sin()
            + self.side * (0.15 * self.flinch - 0.28 * brace));
        let rust = vec3(0.24, 0.088, 0.038).lerp(vec3(0.54, 0.28, 0.113), noise(self.id ^ 37));
        let flank = rust.lerp(vec3(0.18, 0.14, 0.114), noise(self.id ^ 29) * 0.65)
            + vec3(0.29, 0.124, 0.037) * self.flinch.powi(2);
        let soot = vec3(0.047, 0.029, 0.022);
        let dark = flank * 0.48;
        let mane = flank * 0.33;
        let mid = if detail { 12 } else { 6 };
        let small = if detail { 8 } else { 6 };
        body.hide(m, self, flank, detail, breathe);
        let tilt = match self.state {
            Mood::Root if self.eating => -0.77 + 0.063 * (self.elapsed * 11.).cos(),
            Mood::Root if self.pace < 0.1 => -0.74 + 0.09 * (self.age * 5.).sin(),
            Mood::Watch => 0.08 + 0.04 * breathe,
            Mood::Paw => -0.38 + 0.05 * (self.elapsed * 12.).sin(),
            Mood::Stumble => 0.218 * self.flinch,
            Mood::Catch => -0.21 + 0.10 * (self.elapsed * 7.).cos(),
            _ => -0.23 + 0.058 * (self.gait + 0.45).sin(),
        };
        let mut head = body.hinge(vec3(0.44, 0.061, 0.), tilt);
        let sweep = if self.state == Mood::Root && self.pace < 0.2 {
            0.31 * (self.age * 2.4).sin()
        } else if self.tactic == Assault::Hook {
            match self.state {
                Mood::Paw => self.side * 0.99 * (self.elapsed * 5.).min(1.),
                Mood::Dash => {
                    head.frame *= Mat3::from_rotation_z((self.elapsed * 7.).sin() * 0.34);
                    self.hook_angle()
                }
                Mood::Catch => -self.side * 0.63 * (1. - self.elapsed * 3.6).max(0.),
                _ => 0.,
            }
        } else {
            0.
        };
        head.frame *= Mat3::from_rotation_y(sweep + self.flinch * 0.22);
        head.snout(m, self, flank, detail);
        for sign in [-1., 1.] {
            head.ear(m, self, flank, sign, detail);
            if detail {
                let brow = head.hinge(vec3(0.280, 0.098, sign * 0.183), -0.23);
                brow.oval(
                    m,
                    Vec3::ZERO,
                    vec3(0.096, 0.028, 0.044),
                    flank * 0.91,
                    small,
                );
                head.oval(
                    m,
                    vec3(0.313, 0.053, sign * 0.197),
                    vec3(0.045, 0.035, 0.035),
                    soot,
                    mid,
                );
                head.oval(
                    m,
                    vec3(0.327, 0.057, sign * 0.219),
                    vec3(0.025, 0.023, 0.018),
                    vec3(0.57, 0.244, 0.036),
                    small,
                );
                head.oval(
                    m,
                    vec3(0.334, 0.058, sign * 0.226),
                    vec3(0.015, 0.018, 0.014),
                    vec3(0.009, 0.006, 0.005),
                    small,
                );
                head.oval(
                    m,
                    vec3(0.34, 0.066, sign * 0.237),
                    Vec3::splat(0.007),
                    Vec3::splat(1.65),
                    6,
                );
            }
        }
        pose.hooves(m, self, flank, detail, bounce);
        let tail = body.hinge(vec3(-0.64, 0.084, 0.), 0.42 + 0.2 * breathe);
        tail.oval(
            m,
            vec3(-0.064, -0.084, 0.),
            vec3(0.031, 0.132, 0.034),
            dark,
            small,
        );
        tail.oval(
            m,
            vec3(-0.076, -0.217, 0.),
            vec3(0.053, 0.075, 0.044),
            mane,
            small,
        );
        if self.state == Mood::Fallen {
            let body = &mut m.vtx[start..];
            let low = body.iter().map(|v| (Vec3::from(v.p) - self.p).dot(self.up))
                .fold(f32::INFINITY, f32::min);
            for v in body {
                v.p = (Vec3::from(v.p) - self.up * (low + 1.25 * sink)).to_array();
            }
        }
    }
}
fn parcel(m: &mut Mesh, p: Vec3, t: f32) {
    let pack = Pose {
        root: p + Y * (0.217 + 0.034 * (t * 3.).sin()),
        frame: Mat3::from_rotation_y(0.64),
        scale: 1.,
    };
    let tie = vec3(0.944, 0.631, 0.23);
    let hide = vec3(0.41, 0.158, 0.061);
    pack.oval(m, Vec3::ZERO, vec3(0.335, 0.167, 0.196), hide, 14);
    pack.oval(
        m,
        vec3(0., 0.102, 0.),
        vec3(0.293, 0.145, 0.14),
        hide * 1.41,
        12,
    );
    for x in [-0.128, 0.128] {
        pack.oval(m, vec3(x, 0.039, 0.), vec3(0.035, 0.213, 0.193), tie, 12);
    }
    let marker = Pose {
        frame: Mat3::from_rotation_y(t * 2.2),
        ..pack
    };
    marker.oval(m, Y * 0.414, vec3(0.078, 0.135, 0.078), tie * 2.4, 4);
}

// Use the actual active terrain with an independent local simulation.
// No inventory, world saves or camera settings from a play session are touched.
#[allow(dead_code)]
pub(super) fn review_target() -> Result<(Herd, Camera, u64), String> {
    let mut h = Herd::default();
    let mut camera = Camera::new();
    let mut target = None;
    for (_, p) in super::littoral::stops() {
        h.stream(p, Vec3::ZERO, &[]);
        for b in &h.live {
            for i in 0..8 {
                let offset = heading(TAU * i as f32 / 8.) * 1.54;
                let Some((feet, _)) = ground(b.p + offset) else {
                    continue;
                };
                if (feet.y - b.p.y).abs() > 0.40 {
                    continue;
                }
                // Camera::look would float this walking eye down to sea level.
                camera.eye = feet + Y * EYE;
                let d = (b.p + Y * 0.59 - camera.eye).normalize();
                camera.yaw = d.x.atan2(-d.z);
                camera.pitch = d.y.asin();
                camera.float = false;
                camera.motion.foot = true;
                if h.target(camera).is_some_and(|i| h.live[i].id == b.id)
                    && visible(camera.eye, b.p + Y * 0.25)
                {
                    target = Some(b.id);
                    break;
                }
            }
            if target.is_some() {
                break;
            }
        }
        if target.is_some() {
            break;
        }
    }
    let id = target.ok_or("No accessible shore boar found")?;
    h.live.retain(|b| b.id == id);
    Ok((h, camera, id))
}
pub(super) fn review_cycle() -> Result<(), String> {
    let (mut h, camera, id) = review_target()?;
    if h.acquire(camera) != Some(id) || h.tracked(id, camera).is_none() {
        return Err("Cannot lock onto visible boar".into());
    }
    let mut m = Mesh::default();
    h.draw(&mut m, camera);
    if m.idx.len() < 256 || h.prompt(camera).is_none() {
        return Err("Boar missing from view".into());
    }
    for _ in 0..3 {
        h.strike(camera, Some(id)).ok_or("Boar not reachable")?;
        for _ in 0..6 {
            h.tick(0.094, camera, false);
        }
    }
    if h.tracked(id, camera).is_some() || h.acquire(camera).is_some() {
        return Err("Target lock persisted after encounter".into());
    }
    if !h.spoils.contains_key(&id) {
        return Err("Missing boar parcel".into());
    }
    let mut h = Herd::load(&h.save());
    h.take(camera)
        .ok_or("Parcel cannot be collected after reload")?;
    let mut h = Herd::load(&h.save());
    h.tick(0.02, camera, false);
    if h.take(camera).is_some()
        || h.hide != 1
        || !(2..=3).contains(&h.meat)
        || h.live.iter().any(|b| b.id == id)
    {
        return Err("Boar or parcel was duplicated".into());
    }
    // Advance through a sleep, then stream the original den from a distance.
    // The new boar must never bring a second copy of the collected parcel.
    let mut observer = camera;
    observer.eye += Vec3::X * 41.;
    observer.yaw = PI * 0.5;
    h.rest(421., observer);
    let mut h = Herd::load(&h.save());
    h.tick(0.02, observer, false);
    if h.live.iter().filter(|b| b.id == id).count() != 1 || h.take(camera).is_some() {
        return Err("Vacant den failed to refill cleanly after sleep".into());
    }
    orchard::review(&mut h, id, camera)?;
    eprintln!("DEN PASS   sleep, reload, warning call, wattle, one harvest lost");
    eprintln!(
        "FORAGERS PASS  seed {}   boar at {:?}   {} meat + 1 hide",
        world::active().seed,
        camera.eye,
        h.meat
    );
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resting_recovers_and_prior_saves_start_healthy() {
        let mut h = Herd::load(&Value::Null);
        assert_eq!(h.hp, 100);
        h.hp = 71;
        h.recover(0.125);
        assert_eq!(h.hp, 71);
        h.recover(0.125);
        assert_eq!(h.hp, 72);
        h.recover(300.);
        assert_eq!(h.hp, 100);
    }
    #[test]
    fn provocation_has_a_warning_and_rest_cancels_the_run() {
        let mut b = Boar::new(12, Vec3::ZERO, Y);
        let foot = Vec3::X;
        assert!(!b.move_one(0.02, foot, false));
        assert!(b.state == Mood::Watch);
        assert!(!b.contact());
        assert!(b.state == Mood::Stumble);
        b.enter(Mood::Paw, 0.01);
        assert!(!b.move_one(0.02, foot, false));
        assert!(b.state == Mood::Dash);
        b.yaw = 0.;
        assert!(!b.move_one(0.02, foot, true));
        assert!(b.state == Mood::Retreat);
        assert!(!b.contact());
        assert!(b.contact());
    }
    #[test]
    fn a_hunter_staying_close_draws_the_hook_while_a_retreat_invites_the_charge() {
        let mut b = Boar::new(23, Vec3::ZERO, Y);
        b.yaw = 0.;
        b.windup(1.49, Vec3::X, 0.4);
        assert_eq!(b.tactic, Assault::Hook);
        b.enter(Mood::Dash, HOOK_TIME);
        assert!(!b.in_hook(Vec3::X));
        b.elapsed = HOOK_TIME * 0.5;
        assert!(b.in_hook(Vec3::X));
        assert!(!b.in_hook(Vec3::X * 2.));
        assert!(!b.in_hook(-Vec3::X));
        b.tactic = Assault::Charge;
        for i in 0..16 {
            b.observe(0.016, Vec3::X * i as f32 * 0.05, true)
        }
        b.windup(1.49, Vec3::X, 0.4);
        assert_eq!(b.tactic, Assault::Charge);
        b.observe(0.016, Vec3::ZERO, false);
        assert_eq!(b.player_v, Vec3::ZERO);
    }
    #[test]
    fn the_tusk_windup_can_be_interrupted_before_the_commit() {
        let mut b = Boar::new(23, Vec3::ZERO, Y);
        b.enter(Mood::Paw, 0.46);
        assert!(!b.contact());
        assert!(b.state == Mood::Stumble);
        b.enter(Mood::Dash, 0.46);
        assert!(!b.contact());
        assert!(b.state == Mood::Dash);
        let mut heavy = Boar::new(24, Vec3::ZERO, Y);
        heavy.enter(Mood::Dash, 0.46);
        assert!(!heavy.contact_with(2));
        assert!(heavy.state == Mood::Stumble);
    }
    #[test]
    fn parcels_survive_saving_exactly_once() {
        let id = u64::MAX;
        let mut h = Herd {
            hp: 84,
            ..Herd::default()
        };
        h.fallen(id, vec3(21., 1.25, -78.));
        let mut h = Herd::load(&h.save());
        assert_eq!(h.hp, 84);
        assert_eq!(h.closest(vec3(21., 1., -77.)).unwrap().0, id);
        assert!(h.collect(id).is_some());
        let mut h = Herd::load(&h.save());
        assert!(h.spoils.contains_key(&id));
        assert!(h.collect(id).is_none());
        assert_eq!((h.meat, h.hide), (3, 1));
    }
    #[test]
    fn fallen_boars_settle_against_the_bank_at_both_levels() {
        let up = vec3(0., 0.8, 0.6);
        let mut b = Boar::new(17, Vec3::ZERO, up);
        b.enter(Mood::Fallen, 1.33);
        b.anim(0.52);
        for detail in [false, true] {
            let mut m = Mesh::default();
            b.draw(&mut m, detail);
            let low = m.vtx.iter().map(|v| Vec3::from(v.p).dot(up))
                .fold(f32::INFINITY, f32::min);
            assert!(low.abs() < 0.001);
        }
    }
    #[test]
    fn both_model_levels_have_finite_vertices_and_outward_normals() {
        let b = Boar::new(17, vec3(2., 1., -58.), vec3(0., 0.8, 0.6));
        for detail in [false, true] {
            let mut m = Mesh::default();
            b.draw(&mut m, detail);
            parcel(&mut m, b.p, 0.);
            assert!(!m.idx.is_empty());
            for tri in m.idx.chunks_exact(3) {
                let v = |i: usize| m.vtx[tri[i] as usize];
                let pt = |i: usize| Vec3::from(v(i).p);
                let n = Vec3::from(v(0).n) + Vec3::from(v(1).n) + Vec3::from(v(2).n);
                assert!((pt(1) - pt(0)).cross(pt(2) - pt(0)).dot(n) > 0.);
            }
        }
    }
    #[test]
    fn a_sidestep_leaves_the_charge_lane_and_a_fence_interrupts_a_windup() {
        let mut b = Boar::new(1, Vec3::ZERO, Y);
        b.yaw = 0.;
        assert!(b.in_charge_lane(Vec3::X));
        assert!(!b.in_charge_lane(vec3(0.6, 0., 0.92)));
        assert!(!b.in_charge_lane(-Vec3::X));
        b.enter(Mood::Paw, 0.04);
        let fence = [(vec3(0.7, 0., -2.), vec3(0.7, 0., 2.))];
        assert!(!b.free(0.06, Vec3::X * 1.6, false, &fence));
        assert!(b.state == Mood::Retreat);
    }
}
