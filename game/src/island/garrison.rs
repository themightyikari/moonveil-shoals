//! Local stronghold simulation. Patrols see movement, communicate a last known
//! position and take turns pressing the player. Misses, guards, projectiles and
//! recovery all run on the same clocks that drive the visible poses.
use super::{clearance, construction, foragers, terrain, walking, world, Camera, Mesh};
use glam::{vec3, Vec3};
use serde_json::{json, Value};
use std::{cell::RefCell, collections::BTreeMap, f32::consts::TAU};
mod art;
pub(super) use art::weapon;
mod combat;
mod effects;
pub(super) use effects::gem as mineral;
mod review;
pub(super) mod sites;
pub(super) mod stride;
use combat::{Attack, Kind, Shot};
pub(super) use review::{review, stage};
const Y: Vec3 = Vec3::Y;
const NAMES: [&str; 8] = [
    "Tide raider",
    "Dune sting",
    "Sabertooth",
    "Mossback",
    "Bone reaver",
    "Grave lich",
    "Cinder giant",
    "Timber wolf",
];
const HP: [u32; 8] = [8, 6, 8, 15, 10, 7, 16, 6];
const RADIUS: [f32; 8] = [0.36, 0.63, 0.56, 0.76, 0.42, 0.38, 0.75, 0.43];
const HEIGHT: [f32; 8] = [1.90, 1.30, 1.40, 2.65, 2.15, 2.20, 2.55, 1.23];
const CHEST: [f32; 8] = [1.18, 0.54, 0.84, 1.38, 1.2, 1.3, 1.4, 0.66];
const SPEED: [f32; 8] = [3.1, 2.75, 4.3, 2.35, 3.55, 2.15, 2.4, 4.25];
#[derive(Clone, Copy, Debug)]
pub(super) struct Post {
    pub style: u8,
    pub id: u64,
    pub group: u64,
    pub kind: usize,
    pub p: Vec3,
}
#[derive(Default)]
pub(super) struct Contact {
    pub damage: u32,
    pub call: u32,
}
#[derive(Clone, Copy, Default)]
struct Pose {
    style: u8,
    pub kind: usize,
    pub p: Vec3,
    pub yaw: f32,
    pub gait: f32,
    pub speed: f32,
    pub travel: Vec3,
    pub turn_rate: f32,
    pub ground: Option<fn(Vec3) -> f32>,
    pub age: f32,
    pub wind: f32,
    pub swing: f32,
    pub recovery: f32,
    pub release: f32,
    pub attack: usize,
    pub contact: f32,
    pub impulse: Vec3,
    pub stagger: f32,
    pub hurt: f32,
    pub dead: f32,
    pub guard: f32,
}
fn flat(d: Vec3) -> Vec3 {
    d.with_y(0.)
}
fn heading(yaw: f32) -> Vec3 {
    vec3(yaw.sin(), 0., yaw.cos())
}
fn unit(id: u64) -> f32 {
    (world::mix(id) >> 40) as f32 / 16777216.
}
fn feet(c: Camera) -> Vec3 {
    c.eye - Y * walking::EYE
}
#[derive(Copy, Clone, PartialEq, Debug)]
enum Mode {
    Patrol,
    Notice,
    Chase,
    Search,
    Guard,
    Wind,
    Swing,
    Recover,
    Flinch,
    Reposition,
    Dead,
}
use Mode::*;
#[derive(Clone)]
struct Enemy {
    post: Post,
    p: Vec3,
    yaw: f32,
    gait: f32,
    speed: f32,
    travel: Vec3,
    turn_rate: f32,
    age: f32,
    state: Mode,
    interrupted: Option<(Mode, f32, f32)>,
    left: f32,
    duration: f32,
    hp: u32,
    hurt: f32,
    impulse: Vec3,
    poise: f32,
    guard_lock: f32,
    strain:f32,
    side: f32,
    sight: f32,
    sees: bool,
    last: Vec3,
    alert: f32,
    velocity: Vec3,
    blocked: f32,
    move_id: usize,
    turn: u64,
    aim: Vec3,
    spent: bool,
    wait: f32,
    passed: f32,
    guard: f32,
}
#[derive(Clone, Copy)]
struct Drop {
    p: Vec3,
    kind: usize,
}
#[derive(Default)]
struct Band {
    toxins:Vec<(u64,f32,u8)>,
    members: Vec<Enemy>,
    posts: Vec<Post>,
    rounds: Vec<Shot>,
    vacant: BTreeMap<u64, f32>,
    injured: BTreeMap<u64, (u32, f32)>,
    drops: BTreeMap<u64, Drop>,
    sampled: Option<Vec3>,
    daytime:bool,
    previous: Option<Vec3>,
    warning: Option<&'static str>,
    source: Option<Vec3>,
    hush: f32,
    blade: f32,
    formation: Vec<(u64, Vec3, f32)>,
}
thread_local! {static BAND:RefCell<Band>=RefCell::new(Band::default());}

impl Enemy {
    fn new(post: Post) -> Self {
        let k = post.id;
        Self {
            post,
            p: post.p,
            yaw: unit(k ^ 2) * TAU,
            gait: unit(k ^ 3) * TAU,
            speed: 0.,
            travel: Vec3::ZERO,
            turn_rate: 0.,
            age: unit(k) * 24.,
            state: Patrol,
            interrupted: None,
            left: 0.,
            duration: 1.,
            hp: post.max_hp(),
            hurt: 0.,
            impulse: Vec3::ZERO,
            poise: 0.,
            guard_lock: 0.,
            strain:0.,
            side: if unit(k ^ 17) < 0.5 { -1. } else { 1. },
            sight: 0.,
            sees: false,
            last: post.p,
            alert: 0.,
            velocity: Vec3::ZERO,
            blocked: 0.,
            move_id: 0,
            turn: 0,
            aim: post.p,
            spent: false,
            wait: 0.,
            passed: 0.,
            guard: 0.,
        }
    }
    fn kind(&self) -> usize {
        self.post.kind
    }
    fn id(&self) -> u64 {
        self.post.id
    }
    fn center(&self) -> Vec3 {
        self.p + Y * CHEST[self.kind()]
    }
    fn forward(&self) -> Vec3 {
        heading(self.yaw)
    }
    fn face(&mut self, at: Vec3, angle: f32) {
        if flat(at).length_squared() < 0.0001 {
            return;
        }
        let d = at.x.atan2(at.z) - self.yaw;
        self.yaw += d.sin().atan2(d.cos()).clamp(-angle, angle);
    }
    fn in_attack(&self) -> bool {
        matches!(self.state, Wind | Swing)
    }
    fn action(&self) -> Attack {
        let mut a=combat::kit(self.kind())[self.move_id];
        let enraged=self.hp<self.post.max_hp()/2;
        match self.post.style{
          8..=10=>{
            a.reach+=if self.move_id==1{5.}else{1.57};
            a.wind*=if enraged{0.76}else{1.12};a.recovery*=if enraged{0.72}else{1.};
            a.damage+=if enraged{9}else{6};
            a.hint=match self.move_id{0=>"Wing sweep   /   Roll through",1=>"Dragon fire   /   Break sight",_=>"Earthsplitter   /   Retreat"};
            if self.move_id==1 {a.kind=if self.post.style==10{Kind::Flame}else if self.post.style==9{Kind::Spit}else{Kind::Bolt};a.hint=match self.post.style{8=>"Rime lance   /   Sidestep",9=>"Venom   /   Move sideways",_=>a.hint}}
          }
          12 if self.move_id==1=>{a.kind=Kind::Spit;a.hint="Mire spit   /   Dodge";}
          11 if self.move_id==1=>{a.wind=0.54;a.hint="Soul dart   /   Break sight";}
          13=>{a.wind*=1.36;a.damage+=5;if self.move_id==1{a.travel*=1.56;a.hint="Dead rush   /   Dodge"}}
          14|15|16|17=>{a.damage+=5;if self.move_id==1{a.reach+=0.52;}}
          _=>{}
        }
        if self.post.style==2 && self.move_id==1 {
            a.kind=Kind::Flame; a.name="Fireball"; a.hint="Fireball   /   Break sight"; a.wind=0.85;a.damage=26;
        }
        if self.post.style==4 && self.move_id==1 {a.name="Night lance";a.wind=0.49;}
        if matches!(self.post.style,1|3|5) { a.damage+=4; a.wind+=0.075; a.reach+=0.15; }
        a
    }
    fn set(&mut self, state: Mode, seconds: f32) {
        // An interruption stops damage immediately. Release the captured
        // limb pose over the first few frames of the recoil or fall.
        if matches!(state, Flinch | Dead) {
            if matches!(self.state, Wind | Swing | Recover) {
                self.interrupted = Some((self.state, self.phase(), self.age));
            }
        } else {
            self.interrupted = None;
        }
        self.state = state;
        self.left = seconds;
        self.duration = seconds.max(0.001);
    }
    fn phase(&self) -> f32 {
        (1. - self.left / self.duration).clamp(0., 1.)
    }
    fn pose(&self) -> Pose {
        let t = self.phase();
        let (mode, action, release) = self.interrupted.map_or((self.state, t, 0.),
            |(mode, phase, age)| (mode, phase, (self.age - age) / 0.18));
        Pose {
            kind: self.kind(),
            style:self.post.style,
            p: self.p,
            yaw: self.yaw,
            gait: self.gait,
            speed: self.speed,
            travel: self.travel,
            turn_rate: self.turn_rate,
            ground: Some(terrain::footing),
            age: self.age,
            wind: if mode == Wind { action } else { 0. },
            swing: if mode == Swing {
                action.max(0.001)
            } else {
                0.
            },
            recovery: if mode == Recover {
                action.max(0.001)
            } else {
                0.
            },
            release,
            attack: self.move_id,
            contact: self.action().step(),
            impulse: self.impulse,
            stagger: if self.state == Flinch {
                (t * 4.).min(1.) * ((1. - t) * 3.).min(1.) * self.duration.min(1.)
            } else { 0. },
            hurt: (self.hurt / 0.28).clamp(0., 1.),
            dead: if self.state == Dead { t.max(0.001) } else { 0. },
            guard: self.guard,
        }
    }
    fn move_to(&mut self, delta: Vec3) -> bool {
        let q = self.p + flat(delta);
        if q.x.abs().max(q.z.abs()) >= world::bound() - 0.3 {
            return false;
        }
        let p = q.with_y(terrain::footing(q + Y * 0.38));
        if !p.is_finite() || p.y < 0.02 || (p.y - self.p.y).abs() > delta.length() * 0.92 + 0.085 {
            return false;
        }
        let h = HEIGHT[self.kind()];
        let r = RADIUS[self.kind()].min(0.48);
        let core = p + Y * (0.48 * h);
        if !terrain::safe(core)
            || !terrain::safe(p + Y * (h - 0.14))
            || !clearance::swimmable(core, r)
            || (sites::blocked(p, r * 0.83) && !sites::blocked(self.p, r * 0.83))
            || !construction::room(p + Y * walking::EYE)
        {
            return false;
        }
        self.p = p;
        true
    }
    fn drive(&mut self, vel: Vec3, dt: f32, player: Vec3, others: &[(u64, Vec3, f32)]) {
        if vel.length_squared() < 0.0001 {
            return;
        }
        let mut dp = vel * dt;
        // Slide around companions instead of allowing a dogpile directly
        // inside the camera. Movement can escape pre-existing overlap.
        let mut avoid = |p: Vec3, r: f32| {
            let d = self.p - p;
            if d.y.abs() > 1.28 {
                return;
            }
            let a = flat(d);
            if (a + dp).length_squared() < r * r && a.dot(dp) < 0. {
                let side = Y.cross(a.normalize_or_zero());
                dp = side
                    * (dp.dot(side)
                        + if self.in_attack() {
                            0.
                        } else {
                            self.side * dt * 0.85
                        });
            }
        };
        let radius = RADIUS[self.kind()];
        avoid(player, radius + 0.34);
        for &(id, p, r) in others {
            if id != self.id() {
                avoid(p, r + radius + 0.12)
            }
        }
        if !self.move_to(dp) && !self.in_attack() {
            let tangent = Y.cross(dp) * self.side;
            if !self.move_to(tangent + dp * 0.26) {
                self.blocked += dt;
                if self.blocked > 0.32 {
                    self.side = -self.side;
                    self.blocked = 0.
                }
            }
        } else {
            self.blocked = 0.
        }
    }
    fn sense(&mut self, dt: f32, c: Camera, torch: bool, playing: bool) {
        self.age += dt;
        self.guard += ((self.state == Guard) as u8 as f32 - self.guard) * (1. - (-14. * dt).exp());
        self.strain=(self.strain-dt*0.38).max(0.);
        self.sight -= dt;
        for v in [
            &mut self.hurt,
            &mut self.poise,
            &mut self.left,
            &mut self.alert,
            &mut self.guard_lock,
            &mut self.passed,
        ] {
            *v = (*v - dt).max(0.);
        }
        if self.hp == 0 {
            return;
        }
        if !playing || !c.motion.foot || self.p.distance_squared(c.eye) > 30. * 30. {
            self.sees = false;
            self.sight = 0.;
            if self.in_attack() {
                self.set(Recover, 0.6)
            }
            return;
        }
        let d = feet(c) - self.p;
        if self.sight <= 0. {
            let high = self.kind() == 5;
            let r = if self.alert > 0. {
                21.
            } else if torch || high {
                15.5
            } else {
                11.5
            };
            let facing = self.forward().dot(flat(d).normalize_or_zero());
            self.sees = d.length_squared() < r * r
                && d.y.abs() < if high { 8. } else { 4.2 }
                && (facing > -0.37 || d.length_squared() < 6.8 * 6.8 || self.alert > 0. || torch)
                && self.post.p.distance_squared(feet(c)) < 24. * 24.
                && foragers::visible(self.center(), c.eye);
            self.sight = if d.length_squared() < 36. {
                0.068
            } else {
                0.19 + 0.1 * unit(self.id())
            };
        }
        if self.sees {
            if self.alert > 0. && dt > 0. {
                let v = flat(feet(c) - self.last) / dt;
                self.velocity = self
                    .velocity
                    .lerp(v.clamp_length_max(5.), 1. - (-7. * dt).exp());
            } else {
                self.velocity = Vec3::ZERO
            }
            self.last = feet(c);
            self.alert = 4.5;
        }
    }
}

impl Enemy {
    // Formation orders can name a last observed spot only. A unit behind cover
    // may investigate a call but cannot start a windup on that information.
    fn think(
        &mut self,
        dt: f32,
        player: Vec3,
        others: &[(u64, Vec3, f32)],
        occupied: bool,
        torch: bool,
    ) {
        if self.hp == 0 || self.in_attack() {
            return;
        }
        let to = self.last - self.p;
        let f = flat(to).normalize_or(self.forward());
        let right = Y.cross(f) * self.side;
        let range = flat(to).length();
        let k = self.kind();
        let speed = SPEED[k];
        let mut velocity = Vec3::ZERO;
        let mut turn = f;
        match self.state {
            Dead | Wind | Swing => return,
            Patrol => {
                if self.alert > 0. {
                    self.set(Notice, 0.24 + unit(self.id() ^ 19) * 0.23);
                } else {
                    let a = self.age * 0.49 + unit(self.id()) * 3.;
                    let lane = heading(unit(self.id() ^ 22) * TAU);
                    let p = self.post.p + lane * (a.sin() * if k == 5 { 0.42 } else { 1.45 });
                    turn = flat(p - self.p).normalize_or(self.forward());
                    if self.p.distance_squared(p) > 0.21 {
                        velocity = turn * 0.61
                    }
                }
            }
            Notice => {
                if self.left <= 0. {
                    self.set(Chase, 0.)
                }
            }
            Guard => {
                if self.left <= 0. {
                    self.set(Chase, 0.)
                } else if !self.sees || range > 3.4 {
                    self.set(Reposition, 0.23)
                } else {
                    velocity = right * 0.44 - f * 0.28;
                }
            }
            Flinch => {
                if self.left <= 0. {
                    self.set(Chase, 0.)
                }
            }
            Recover => {
                if self.left <= 0. {
                    self.set(
                        Reposition,
                        match k {
                            2 | 7 => 0.71,
                            3 | 6 => 0.31,
                            5 => 0.76,
                            _ => 0.38,
                        },
                    )
                }
            }
            Reposition => {
                if self.left <= 0. {
                    self.set(Chase, 0.)
                } else if range < 5. {
                    velocity =
                        (right * 0.62 - f * if range < 2.7 { 0.77 } else { 0.14 }) * speed * 0.65;
                }
            }
            Chase | Search => {
                if !self.sees {
                    if self.alert <= 0. {
                        self.set(Patrol, 0.);
                        self.wait = 0.;
                    } else {
                        if self.state != Search {
                            self.set(Search, 0.65)
                        }
                        if range > 0.83 {
                            velocity = f * speed * 0.64;
                        } else {
                            turn = heading(self.age * 2.6);
                        }
                    }
                } else {
                    self.state = Chase;
                    self.wait = (self.wait + dt).min(4.);
                    let can_guard = matches!(k, 0 | 4)
                        && self.guard_lock <= 0.
                        && range < 2.56
                        && (occupied || self.turn % 3 == 2)
                        && to.y.abs() < 1.22;
                    if can_guard {
                        self.guard_lock = 3.6;
                        self.set(Guard, 0.79)
                    } else {
                        // Hunters cut the outside lane while a packmate is
                        // attacking. Casters keep their firing lane open.
                        let reserve = match k {
                            5 => 6.1,
                            3 | 6 => 2.37,
                            2 | 7 if torch && self.turn == 0 => 2.5,
                            _ => 1.44,
                        };
                        let orbit = if occupied {
                            match k {
                                2 | 7 => 3.3,
                                5 => 6.9,
                                _ => 2.7,
                            }
                        } else {
                            reserve
                        };
                        let close = ((range - orbit) * 0.9).clamp(-0.62, 1.);
                        let flank = if range > 8. {
                            0.06
                        } else if occupied {
                            0.69
                        } else if matches!(k, 2 | 7) {
                            0.36
                        } else {
                            0.13
                        };
                        velocity = (f * close + right * flank).clamp_length_max(1.) * speed;
                    }
                }
            }
        }
        if self.state != Flinch && self.state != Recover {
            self.face(turn, dt * if self.state == Patrol { 1.55 } else { 5.6 });
        }
        self.drive(velocity, dt, player, others);
    }
}
impl Post {
    fn max_hp(self)->u32 {HP[self.kind]+match self.style {1=>4,3=>6,2|4=>3,5=>5,6|7=>2,8..=10=>84,11|12|14|15=>6,13=>4,16|17=>12,_=>0}}
    fn label(self)->&'static str {match self.style {1=>"Breakwater orc",2=>"Sun shaman",3=>"Vault knight",4=>"Night cantor",5=>"Pack elder",6=>"Dawn sabre",7=>"Mist wolf",8=>"Rimescale",9=>"Emerald wyrm",10=>"Sunfire",11=>"Veiled specter",12=>"Fen witch",13=>"Drowned dead",14=>"Rime soldier",15=>"Briar satyr",16=>"Red marshal",17=>"Tusk reaver",_=>NAMES[self.kind]}}
}
impl Band {
    fn age(&mut self, dt: f32) {
        let dead_count = self.vacant.len();
        self.vacant.retain(|_, t| {
            *t -= dt;
            *t > 0.
        });
        if dead_count != self.vacant.len() {
            self.sampled = None;
        }
        self.injured.retain(|_, state| {
            state.1 -= dt;
            state.1 > 0.
        });
        self.hush = (self.hush - dt).max(0.);
        self.blade = (self.blade - dt).max(0.);
    }
    fn stream(&mut self, c: Camera) {
        let day = (6.0..18.).contains(&c.sky.hour);
        if self.daytime!=day {self.daytime=day; self.sampled=None;self.rounds.clear();self.warning=None;}
        if self
            .sampled
            .is_some_and(|p| p.distance_squared(c.eye) < 49.)
        {
            return;
        }
        self.sampled = Some(c.eye);
        let posts = sites::nearby(c);
        self.sync(posts);
    }
    fn sync(&mut self, posts: Vec<Post>) {
        self.posts = posts;
        self.members
            .retain(|e| self.posts.iter().any(|p| p.id == e.id()));
        for &post in &self.posts {
            if post.kind >= 8
                || self.vacant.contains_key(&post.id)
                || self.members.iter().any(|e| e.id() == post.id)
            {
                continue;
            }
            let mut e = Enemy::new(post);
            if let Some(&(hp, _)) = self.injured.get(&post.id) {
                e.hp = hp.min(post.max_hp()).max(1)
            }
            self.members.push(e);
        }
    }
    fn hit(&mut self, value: u32, p: Vec3, out: &mut Contact) {
        if value > 0 && self.hush <= 0. {
            self.source = Some(p);
            out.damage = value;
            out.call = 11;
            self.hush = 0.88;
        }
    }
    fn step(&mut self, dt: f32, c: Camera, torch: bool, play: bool, out: &mut Contact) {
        let player = feet(c);
        self.formation.clear();
        for e in &mut self.members {
            if e.hp > 0 && e.hp < e.post.max_hp() && !self.injured.contains_key(&e.id()) {
                e.hp = e.post.max_hp();
            }
            e.sense(dt, c, torch, play);
            if e.hp > 0 && e.p.distance_squared(player) < 28. * 28. {
                self.formation.push((e.id(), e.p, RADIUS[e.kind()]))
            }
        }
        self.members.retain(|e| e.hp > 0 || e.left > 0.);
        // Allow one committed melee and one ranged attack. After each
        // recovery the waiting attackers get priority over another combo.
        let mut lanes = [false, !self.rounds.is_empty()];
        for e in &self.members {
            if e.in_attack() {
                lanes[e.action().ranged() as usize] = true
            }
        }
        let mut chosen = [None, None];
        let mut score = [f32::NEG_INFINITY; 2];
        for (i, e) in self.members.iter().enumerate() {
            if let Some(a) = e.opening() {
                let lane = combat::kit(e.kind())[a].ranged() as usize;
                if lanes[lane] {
                    continue;
                }
                let value = e.wait * 2.8 - e.p.distance(player) * 0.34 + unit(e.id()) * 0.31;
                if value > score[lane] {
                    score[lane] = value;
                    chosen[lane] = Some((i, a));
                }
            }
        }
        // Stagger the opening volley. If there is a melee attacker in
        // striking distance, the ranged unit waits for its ally to commit.
        if chosen[0].is_some() {
            chosen[1] = None;
        }
        if self.members.iter().any(|e| e.state == Wind) {
            chosen = [None, None];
        }
        for (i, a) in chosen.into_iter().flatten() {
            self.members[i].begin(a);
            lanes[self.members[i].action().ranged() as usize] = true;
            out.call = 10;
        }
        let mut impact = None;
        let mut message = None;
        for i in 0..self.members.len() {
            let e = &self.members[i];
            if e.hp == 0 || e.p.distance_squared(player) > 28. * 28. {
                let (p, yaw) = (e.p, e.yaw);
                self.members[i].animate_stride(dt, p, yaw);
                continue;
            }
            let call = if !e.sees && play && c.motion.foot {
                self.members
                    .iter()
                    .find(|mate| {
                        mate.sees
                            && mate.hp > 0
                            && mate.post.group == e.post.group
                            && mate.p.distance_squared(e.p) < 12. * 12.
                    })
                    .map(|mate| mate.last)
            } else {
                None
            };
            let e = &mut self.members[i];
            let (p, yaw) = (e.p, e.yaw);
            if let Some(at) = call {
                e.last = at;
                e.alert = 2.1;
            }
            if e.in_attack() {
                let hit = e.walk_combat(dt, c, &self.formation, &mut self.rounds);
                if hit > 0 {
                    impact = Some((hit, e.center()));
                }
                if e.in_attack() {
                    let a = e.action();
                    if e.state == Swing
                        && !a.ranged()
                        && hit == 0
                        && !e.spent
                        && e.phase() > 0.2
                        && e.p.distance_squared(player) < (a.reach + 1.25).powi(2)
                    {
                        e.passed = 0.16;
                    }
                    if message.is_none() || !a.ranged() {
                        message = Some(a.hint)
                    }
                }
            } else {
                e.think(dt, player, &self.formation, lanes[0], torch);
            }
            e.animate_stride(dt, p, yaw);
        }
        self.warning = message;
        if play && c.motion.foot {
            for b in &mut self.rounds {
                if b.step(dt, c) {
                    impact = Some((if sites::ward(){b.damage.saturating_mul(3).div_ceil(4)}else{b.damage}, b.origin));
                }
            }
            self.rounds.retain(|b| b.ttl > 0.);
            if let Some((value, p)) = impact {
                self.hit(value, p, out);
            }
        } else {
            self.rounds.clear();
        }
    }
    fn evolve(&mut self, dt: f32, c: Camera, torch: bool, play: bool) -> Contact {
        self.age(dt);
        self.stream(c);
        self.source = None;
        let start = self
            .previous
            .replace(c.eye)
            .filter(|p| p.distance_squared(c.eye) < 4.)
            .unwrap_or(c.eye);
        let steps = if self.rounds.is_empty()
            && !self
                .members
                .iter()
                .any(|e| e.p.distance_squared(c.eye) < 18. * 18.)
        {
            1
        } else {
            (dt * 90.).ceil().clamp(1., 18.) as usize
        };
        let mut result = Contact::default();
        for t in 1..=steps {
            let mut camera = c;
            camera.eye = start.lerp(c.eye, t as f32 / steps as f32);
            self.step(dt / steps as f32, camera, torch, play, &mut result);
        }
        result
    }
}
pub(super) fn tick(dt: f32, c: Camera, torch: bool, playing: bool) -> Contact {
    if !(dt > 0.) {
        return Contact::default();
    }
    if playing{poison_tick(c,dt);}
    BAND.with_borrow_mut(|s| s.evolve(dt.min(0.16), c, torch, playing))
}
pub(super) fn rest(seconds: f32) {
    BAND.with_borrow_mut(|s| {
        if seconds > 0. {
            s.age(seconds)
        }
        s.members.clear();
        s.rounds.clear();
        s.posts.clear();
        s.sampled = None;
        s.previous = None;
        s.warning = None;
        s.source = None;
    })
}
pub(super) fn parry(c:Camera)->bool{
    BAND.with_borrow_mut(|s|{
        let Some(p)=s.source else{return false};
        let facing=flat(c.dir()).normalize_or_zero();
        if flat(p-c.eye).normalize_or_zero().dot(facing)<0.34{return false}
        let Some(e)=s.members.iter_mut().find(|e|e.hp>0&&e.center().distance_squared(p)<0.01&&
            !e.action().ranged()&&!matches!(e.kind(),3|6)&&matches!(e.state,Swing|Recover))else{return false};
        e.set(Flinch,1.08);e.poise=0.;e.strain=0.;e.hurt=0.28;e.spent=true;
        e.impulse = vec3(0.35, 0., -1.);
        s.warning=None;true
    })
}
pub(super) fn threat(_c: Camera) -> Option<Vec3> {
    BAND.with_borrow(|s| s.source)
}
pub(super) fn warning() -> Option<&'static str> {
    BAND.with_borrow(|s| s.warning)
}
pub(super) fn lock_candidates(mut emit: impl FnMut(u64,Vec3)) {
    BAND.with_borrow(|s| {
        for e in &s.members {
            if e.hp > 0 { emit(e.id(),e.center()); }
        }
    });
}
pub(super) fn acquire(c: Camera) -> Option<u64> {
    BAND.with_borrow(|s| {
        s.members
            .iter()
            .filter(|e| e.hp > 0)
            .filter_map(|e| {
                let d = e.center() - c.eye;
                let a = d.normalize_or_zero().dot(c.dir());
                (a > 0.34 && d.length_squared() <= 49. && foragers::visible(c.eye, e.center()))
                    .then_some((
                        e.id(),
                        d.length() - a * 9. - if e.in_attack() { 1.75 } else { 0. },
                    ))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|v| v.0)
    })
}
pub(super) fn tracked(id: u64, c: Camera) -> Option<(Vec3, f32, bool)> {
    BAND.with_borrow(|s| {
        let e = s.members.iter().find(|e| e.id() == id && e.hp > 0)?;
        let p = e.center();
        (p.distance_squared(c.eye) <= 11. * 11. && foragers::visible(c.eye, p)).then_some((
            p,
            e.hp as f32 / e.post.max_hp() as f32,
            e.in_attack(),
        ))
    })
}
pub(super) fn alert(id: u64) -> &'static str {
    BAND.with_borrow(|s| {
        s.members
            .iter()
            .find(|h| h.id() == id)
            .map_or("", |e| e.action().name)
    })
}
pub(super) fn name(id: u64) -> &'static str {
    BAND.with_borrow(|s| {
        s.members
            .iter()
            .find(|h| h.id() == id)
            .map_or("Guard", |e| e.post.label())
    })
}
pub(super) fn near_pass(id: u64, c: Camera) -> bool {
    BAND.with_borrow(|s| {
        s.members
            .iter()
            .any(|h| h.id() == id && h.hp > 0 && h.passed > 0.)
            || s.rounds
                .iter()
                .any(|b| b.id == id && b.p.distance_squared(c.eye - Y * 0.7) < 1.25 * 1.25)
    })
}
pub(super) fn closest(c: Camera) -> Option<(u64, Vec3, usize)> {
    BAND.with_borrow(|s| {
        s.members
            .iter()
            .filter(|e| e.hp > 0)
            .min_by(|a, b| {
                a.p.distance_squared(c.eye)
                    .total_cmp(&b.p.distance_squared(c.eye))
            })
            .map(|e| (e.id(), e.p, e.kind()))
    })
}
pub(super) fn cleared(group: u64) -> bool {
    BAND.with_borrow(|s| {
        s.posts.iter().any(|p| p.group == group)
            && s.posts
                .iter()
                .filter(|p| p.group == group)
                .all(|p| s.vacant.contains_key(&p.id))
    })
}
pub(super) fn alive(group: u64) -> usize {
    BAND.with_borrow(|s| {
        s.members
            .iter()
            .filter(|e| e.hp > 0 && e.post.group == group)
            .count()
    })
}

// Projectiles use swept movement from the armory and the guard's physical volume.
// Secondary effects pass through the same injury, death and loot path as a blade.
pub(super) fn missile(c:Camera,p:Vec3,kind:u8,power:u32)->Option<String>{
    let (id,center)=BAND.with_borrow(|s|s.members.iter().filter(|e|e.hp>0).filter_map(|e|{
        let d=p-e.center();let boss=(8..=10).contains(&e.post.style);
        let radius=if boss{1.48}else{RADIUS[e.kind()]+0.14};
        (flat(d).length()<radius&&d.y.abs()<if boss{1.82}else{HEIGHT[e.kind()]*0.45}).then_some((e.id(),e.center()))
    }).next())?;
    let result=strike_with(c,Some(id),2,power.saturating_sub(2),46.,true)?;
    let chain=BAND.with_borrow_mut(|s|{
        if kind==1{s.toxins.push((id,0.79,4));}
        if kind==3{if let Some(e)=s.members.iter_mut().find(|e|e.id()==id&&e.hp>0){e.set(Flinch,if (8..=10).contains(&e.post.style){0.41}else{1.37});}}
        if kind==4{s.members.iter().filter(|e|e.id()!=id&&e.hp>0&&e.center().distance(center)<5.4&&foragers::visible(center,e.center())).map(|e|e.id()).take(3).collect::<Vec<_>>()}else{vec![]}
    });
    for victim in chain{let _=strike_with(c,Some(victim),2,power/2,46.,true);}
    Some(result)
}
fn poison_tick(c:Camera,dt:f32){
    let pulses=BAND.with_borrow_mut(|b|{
        let mut ids=vec![];
        b.toxins.retain_mut(|(id,left,count)|{
            *left-=dt;if *left<=0.{*left+=0.8;*count-=1;ids.push(*id)} *count>0
        });ids
    });
    for id in pulses {let _=strike_with(c,Some(id),0,0,46.,true);}
}
pub(super) fn strike(c: Camera, lock: Option<u64>, combo: usize) -> Option<String> {
    strike_blade(c,lock,combo,false)
}
pub(super) fn strike_blade(c:Camera,lock:Option<u64>,combo:usize,silver:bool)->Option<String>{
    strike_with(c,lock,combo,if silver{2}else{0},0.,false)
}
pub(super) fn strike_with(c:Camera,lock:Option<u64>,combo:usize,bonus:u32,reach:f32,missile:bool)->Option<String>{
    let bonus=bonus+sites::relic_active() as u32;
    BAND.with_borrow_mut(|s| {
        if !missile && s.blade > 0. {
            return None;
        }
        let e = s
            .members
            .iter_mut()
            .filter(|e| e.hp > 0 && lock.is_none_or(|id| id == e.id()))
            .filter(|e| {
                let ray = e.center() - c.eye;
                let range = 2.73 + RADIUS[e.kind()]+reach;
                ray.length_squared() <= range * range
                    && ray.normalize_or_zero().dot(c.dir())
                        > if missile{-1.1}else if lock.is_some() { 0.23 } else { 0.58 }
                    && foragers::visible(c.eye, e.center())
            })
            .min_by(|a, b| {
                a.p.distance_squared(c.eye)
                    .total_cmp(&b.p.distance_squared(c.eye))
            })?;
        if !missile{s.blade = 0.232;}
        let msg = e.struck(c, combo, bonus);
        if e.hp == 0 {
            super::pilot::defeated(e.id());
            s.vacant.insert(e.id(), 440. + unit(e.id()) * 110.);
            s.injured.remove(&e.id());
            let mut key = e.id();
            while s.drops.contains_key(&key) {
                key = 0x39b1_0000_0000_0000 | (key.wrapping_add(1) & 0xffff_ffff_ffff)
            }
            s.drops.insert(
                key,
                Drop {
                    p: e.p,
                    kind: e.kind(),
                },
            );
            s.warning = None;
            let group=e.post.group;
            if s.posts.iter().filter(|p|p.group==group).all(|p|s.vacant.contains_key(&p.id)) && sites::unseal(group){
                return Some(if e.kind()==4||e.kind()==5{"Guard down   /   Temple chest unsealed".into()}else{"Camp cleared   /   Chest unsealed".into()});
            }
        } else {
            s.injured.insert(e.id(), (e.hp, 180.));
        }
        Some(msg)
    })
}
fn nearby_drop(s: &Band, c: Camera, auto: bool) -> Option<u64> {
    let q = feet(c);
    let reach = if auto { 1.48 } else { 2.91 };
    s.drops
        .iter()
        .filter(|(_, b)| {
            b.p.distance_squared(q) < reach * reach && foragers::visible(c.eye, b.p + Y * 0.43)
        })
        .min_by(|a, b| {
            a.1.p
                .distance_squared(q)
                .total_cmp(&b.1.p.distance_squared(q))
        })
        .map(|(&id, _)| id)
}
pub(super) fn prompt(c: Camera) -> Option<String> {
    BAND.with_borrow(|s| {
        nearby_drop(s, c, false).map(|id| format!("Collect {} spoils", NAMES[s.drops[&id].kind]))
    })
}
pub(super) fn take(c: Camera, auto: bool) -> Option<(u32, u32, u32)> {
    BAND.with_borrow_mut(|s| {
        let id = nearby_drop(s, c, auto)?;
        let drop = s.drops.remove(&id)?;
        Some(match drop.kind {
            0 => (1, 0, 3),
            1 => (1, 0, 2),
            2 => (3, 0, 1),
            3 => (0, 2, 0),
            4 => (0, 1, 1),
            5 => (0, 1, 3),
            6 => (0, 3, 0),
            _ => (2, 0, 0),
        })
    })
}
pub(super) fn separate(c: &mut Camera) {
    if !c.motion.foot {
        return;
    }
    BAND.with_borrow_mut(|s| {
        for e in &mut s.members {
            if e.hp == 0 {
                continue;
            }
            let delta = feet(*c) - e.p;
            let radius = if (8..=10).contains(&e.post.style){1.36}else{RADIUS[e.kind()] + 0.32};
            if delta.y.abs() > 1.16 || flat(delta).length_squared() >= radius * radius {
                continue;
            }
            let n = flat(delta).normalize_or(e.forward());
            let push = n * (radius - flat(delta).length()).min(0.31);
            let mut shifted = *c;
            shifted.eye += push;
            let rise = terrain::footing(shifted.eye) + walking::EYE - c.eye.y;
            if rise.abs() < 0.31 && c.motion.fall == 0. {
                shifted.eye.y += rise
            }
            if rise.abs() < 0.38 && walking::valid(shifted) {
                c.eye = shifted.eye
            } else {
                e.move_to(-push);
            }
        }
    })
}
pub(super) fn draw(m: &mut Mesh, c: Camera) {
    BAND.with_borrow(|s| {
        let forward = c.dir();
        for e in &s.members {
            let d = e.center() - c.eye;
            if d.dot(forward) < -2.8 || d.length_squared() > 43. * 43. {
                continue;
            }
            art::draw(m, c, e.pose());
            if d.length_squared() < 18. * 18. {
                effects::tell(m, e);
            }
        }
        for b in &s.rounds {
            effects::projectile(m, b, c.t);
        }
        for d in s.drops.values() {
            if d.p.distance_squared(c.eye) < 20. * 20. && (d.p - c.eye).dot(forward) > -0.7 {
                effects::prize(m, *d, c.t);
            }
        }
    })
}
pub(super) fn save() -> Value {
    BAND.with_borrow(|s| {
        json!({
            "vacant":s.vacant.iter().map(|(&k,&v)|(k,v)).collect::<Vec<_>>(),
            "injured":s.injured.iter().map(|(&k,&v)|(k,v)).collect::<Vec<_>>(),
            "spoils":s.drops.iter().map(|(&id,d)|(id,d.kind,d.p.to_array())).collect::<Vec<_>>()
        })
    })
}
pub(super) fn load(v: &Value) {
    let mut s = Band::default();
    let valid = |id: u64| id >> 48 == 0x39b1;
    for (id, t) in serde_json::from_value::<Vec<(u64, f32)>>(v["vacant"].clone())
        .unwrap_or_default()
        .into_iter()
        .take(2048)
    {
        if valid(id) && t > 0. && t <= 551. {
            s.vacant.insert(id, t);
        }
    }
    for (id, (hp, t)) in serde_json::from_value::<Vec<(u64, (u32, f32))>>(v["injured"].clone())
        .unwrap_or_default()
        .into_iter()
        .take(2048)
    {
        if valid(id) && !s.vacant.contains_key(&id) && hp > 0 && hp < 17 && t > 0. && t <= 181. {
            s.injured.insert(id, (hp, t));
        }
    }
    for (id, kind, p) in serde_json::from_value::<Vec<(u64, usize, [f32; 3])>>(v["spoils"].clone())
        .unwrap_or_default()
        .into_iter()
        .take(2048)
    {
        let p = Vec3::from_array(p);
        if valid(id) && kind < 8 && p.is_finite() && p.abs().max_element() < 2200. {
            s.drops.insert(id, Drop { p, kind });
        }
    }
    BAND.with(|b| b.replace(s));
}
