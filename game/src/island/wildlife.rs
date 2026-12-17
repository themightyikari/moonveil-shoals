//! Land animal simulation. Species share a patch of real terrain, not an
//! animation rail. Decisions read the same previous tick; actors turn,
//! accelerate, negotiate slopes and yield independently.
use super::*;
use crate::util::Rng;
use std::f32::consts::TAU;
pub(super) mod colonies;
pub(super) mod lod;
pub(super) mod memory;
mod models;
use Species::*;
pub(super) const MAX: usize = 48 * atoll::MAX_ISLANDS;
const DT: f32 = 1. / 25.;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub(super) enum Species {
    Stag,
    Doe,
    Fawn,
    Fox,
    Hare,
    Ibex,
    Tortoise,
    Pheasant,
}
pub(super) const KINDS: [Species; 8] = [Stag, Doe, Fawn, Fox, Hare, Ibex, Tortoise, Pheasant];
pub(super) fn model(k: Species, tier: usize) -> Mesh {
    models::build(k, tier)
}
impl Species {
    pub fn name(self) -> &'static str {
        [
            "Stag", "Doe", "Fawn", "Fox", "Hare", "Ibex", "Tortoise", "Pheasant",
        ][self as usize]
    }
    pub fn note(self) -> &'static str {
        match self {
            Stag => "Scans for danger while the herd browses",
            Doe => "Waits for her fawn when it falls behind",
            Fawn => "Follows its mother and startles at alarm calls",
            Fox => "Stalks hares and pheasants, then sprints",
            Hare => "Bounds away from a fox and doubles back",
            Ibex => "Picks a path along the ridge with the herd",
            Tortoise => "Grazes in low cover and freezes when approached",
            Pheasant => "Forages in pairs and warns its neighbors",
        }
    }
    fn size(self) -> f32 {
        [1.04, 0.96, 0.63, 0.86, 0.33, 0.94, 0.49, 0.73][self as usize]
    }
    fn eye(self) -> f32 {
        [1.52, 1.37, 0.9, 0.51, 0.31, 1.11, 0.23, 0.46][self as usize]
    }
    fn speed(self) -> f32 {
        [4.65, 4.73, 4.21, 4.42, 4.81, 3.64, 0.195, 3.44][self as usize]
    }
    fn deer(self) -> bool {
        matches!(self, Stag | Doe | Fawn)
    }
    fn prey(self) -> bool {
        matches!(self, Hare | Pheasant)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Browse,
    Roam,
    Watch,
    Follow,
    Stalk,
    Chase,
    Flee,
    Guard,
    Freeze,
    Return,
    Nuzzle,
    Crouch,
    Flush,
}
impl Mode {
    fn text(self) -> &'static str {
        match self {
            Self::Browse => "Foraging",
            Self::Roam => "Exploring",
            Self::Watch => "Listening",
            Self::Follow => "Following",
            Self::Stalk => "Stalking",
            Self::Chase => "Pursuing",
            Self::Flee => "Fleeing",
            Self::Guard => "Standing guard",
            Self::Freeze => "Hiding",
            Self::Return => "Returning home",
            Self::Nuzzle => "Nuzzling",
            Self::Crouch => "Crouching in cover",
            Self::Flush => "Flushing from cover",
        }
    }
}
#[derive(Clone, Copy)]
struct Animal {
    key: u64,
    learned: memory::Experience,
    k: Species,
    island: usize,
    family: usize,
    home: Vec3,
    p: Vec3,
    old: Vec3,
    f: Vec3,
    before: Vec3,
    seed: f32,
    size: f32,
    tint: f32,
    pitch: f32,
    roll: f32,
    phase: f32,
    old_phase: f32,
    speed: f32,
    head: f32,
    posture: f32,
    flight: f32,
    mode: Mode,
    hunger: f32,
    alert: f32,
    scare: f32,
    away: Vec3,
    cooldown: f32,
    hunting: f32,
    blocked: f32,
    side: f32,
    goal: Vec3,
    rethink: f32,
}
fn flat(v: Vec3) -> Vec3 {
    v.with_y(0.)
}
fn unit(v: Vec3) -> Vec3 {
    flat(v).normalize_or_zero()
}
fn dir(a: f32) -> Vec3 {
    vec3(a.cos(), 0., a.sin())
}
fn yaw(v: Vec3, a: f32) -> Vec3 {
    let (s, c) = a.sin_cos();
    vec3(v.x * c - v.z * s, 0., v.x * s + v.z * c)
}
fn turn(f: Vec3, to: Vec3) -> f32 {
    (f.x * to.z - f.z * to.x).atan2(f.dot(to))
}
fn walking_ground(p: Vec3, k: Species, sz: f32) -> Option<Vec3> {
    let ground = terrain::floor(p.x, p.z);
    if ground < 0.65 || !ground.is_finite() {
        return None;
    }
    let q = p.with_y(ground);
    let radius = (k.size() * sz * 0.39).clamp(0.15, 0.41);
    // Avoid man-made stones, bridges, skylights and woody stems. Low
    // foliage is flexible, exactly as for a player walking the path.
    if terrain::rock_top(q.x, q.z) > ground + 0.16
        || !clearance::swimmable(q + Vec3::Y * (radius + 0.14), radius)
        || k.eye() > 0.8 && !clearance::swimmable(q + Vec3::Y * (k.eye() * sz), radius * 0.85)
    {
        return None;
    }
    Some(q)
}
fn support(p: Vec3, f: Vec3, k: Species, size: f32) -> Option<(Vec3, f32, f32)> {
    let q = walking_ground(p, k, size)?;
    let body = k.size() * size;
    let reach = body
        * match k {
            Fox | Pheasant => 0.44,
            Tortoise => 0.54,
            _ => 0.52,
        };
    let fore = walking_ground(p + f * reach, k, size)?;
    let aft = walking_ground(p - f * reach, k, size)?;
    let slope = (fore.y - aft.y) / (reach * 2.);
    let toe = match k {
        Ibex => 0.74,
        Tortoise => 0.26,
        Fox | Hare | Pheasant => 0.39,
        _ => 0.47,
    };
    if slope.abs() > toe {
        return None;
    }
    let width = body * if k == Tortoise { 0.47 } else { 0.24 };
    let side = vec3(-f.z, 0., f.x);
    let height = |pt: Vec3| terrain::floor(pt.x, pt.z);
    let a = height(p + side * width);
    let b = height(p - side * width);
    let lateral = (a - b) / (width * 2.);
    let side_limit = match k {
        Ibex => 0.38,
        Tortoise => 0.16,
        _ => 0.245,
    };
    let center = 0.25 * (a + b + fore.y + aft.y);
    let tolerance = 0.013 + body * 0.081;
    if (q.y - center).abs() > tolerance || lateral.abs() > side_limit {
        return None;
    }
    // Reject a crest or a ledge under a single hoof, even if the other
    // three happen to average out to a plausible plane.
    for foot in [fore, aft] {
        if (height(foot + side * width) - foot.y - lateral * width).abs() > tolerance
            || (height(foot - side * width) - foot.y + lateral * width).abs() > tolerance
        {
            return None;
        }
    }
    let snout = p + f * body * 0.91;
    if height(snout) > q.y + 0.91 * body * slope + 0.12 * body {
        return None;
    }
    Some((
        q.with_y(center.max(q.y - 0.023)),
        slope.atan(),
        (lateral * slope.atan().cos()).atan(),
    ))
}
impl Animal {
    fn activity(self) -> &'static str {
        let h = self.learned;
        match self.mode {
            Mode::Roam if self.k == Fox && h.lead > 0. && self.goal == h.trail => {
                "Tracking a scent"
            }
            Mode::Roam if h.reward > 0. && self.goal == h.patch => "Revisiting food",
            Mode::Follow if h.affinity > 0.52 => "Following kin",
            Mode::Nuzzle if self.k == Doe => "Grooming her fawn",
            Mode::Nuzzle => "Greeting its mother",
            Mode::Browse if self.k == Fox => "Searching for scent",
            Mode::Guard if self.k == Doe => "Watching for her fawn",
            Mode::Browse if h.visitor < -0.42 => "At ease nearby",
            Mode::Watch if h.visitor > 0.27 => "Wary of you",
            Mode::Watch if h.risk > 0.3 => "Checking danger",
            _ => self.mode.text(),
        }
    }
    fn history(&self) -> Option<&'static str> {
        let h = self.learned;
        if h.visitor > 0.28 && self.mode != Mode::Watch {
            Some("Wary of you")
        } else if h.visitor < -0.38 && self.mode != Mode::Browse {
            Some("Used to your presence")
        } else if self.k == Fox && h.lead > 0.26 {
            Some("Knows a hunting spot")
        } else if h.risk > 0.42 && self.mode != Mode::Watch {
            Some("Remembers danger")
        } else if h.affinity > 0.52 && self.mode != Mode::Follow {
            Some(match self.k {
                Doe => "Recognizes her fawn",
                Fawn => "Recognizes its mother",
                _ => "Recognizes a companion",
            })
        } else if h.reward > 0.42 && self.goal != h.patch {
            Some("Knows a feeding spot")
        } else {
            None
        }
    }
    fn span(&self) -> f32 {
        self.k.size() * self.size
    }
    fn init(
        k: Species,
        m: atoll::Island,
        family: usize,
        home: Vec3,
        p: Vec3,
        f: Vec3,
        pitch: f32,
        g: &mut Rng,
    ) -> Self {
        let seed = g.f32() * TAU;
        Self {
            key: 0,
            learned: Default::default(),
            k,
            island: m.id,
            family,
            home,
            p,
            old: p,
            f,
            before: f,
            seed,
            size: 1.,
            tint: g.f32(),
            pitch,
            roll: 0.,
            phase: seed,
            old_phase: seed,
            speed: 0.,
            head: 0.,
            posture: 0.,
            flight: 0.,
            mode: Mode::Browse,
            hunger: if k == Fox || k == Stag || k == Tortoise {
                0.06
            } else if seed > 4.2 {
                0.83
            } else {
                0.12
            },
            alert: 0.,
            scare: 0.,
            away: f,
            cooldown: 0.,
            hunting: 0.,
            blocked: 0.,
            side: if g.chance(0.5) { 1. } else { -1. },
            goal: p,
            rethink: g.range(0., 1.2),
        }
    }
    // The two packed pairs hold a residual per paw, in local metres.
    // The support plane alone can leave one foot in the air on a ridge.
    fn pads(self, world: Vec3, f: Vec3) -> [f32; 2] {
        let (aft, fore, width) = match self.k {
            Stag => (-0.403, 0.356, 0.137),
            Doe => (-0.367, 0.324, 0.126),
            Fawn => (-0.230, 0.203, 0.084),
            Ibex => (-0.330, 0.287, 0.122),
            Fox => (-0.223, 0.207, 0.074),
            Hare => (-0.099, 0.084, 0.061),
            Tortoise => (-0.234, 0.216, 0.179),
            Pheasant => (-0.014, -0.014, 0.05),
        };
        let side = vec3(-f.z, 0., f.x);
        let (s, c) = self.pitch.sin_cos();
        let (sr, cr) = self.roll.sin_cos();
        [aft, fore].map(|x| {
            let offset = |z: f32| {
                let q = world
                    + self.size
                        * (f * (x * c - z * sr * s)
                            + side * z * cr
                            + Vec3::Y * (x * s + z * sr * c));
                let dy = (terrain::floor(q.x, q.z) - q.y) * c * cr / self.size;
                ((dy.clamp(-0.126, 0.126) * 4000.).round() + 512.).clamp(0., 1023.)
            };
            offset(-width) + offset(width) * 1024.
        })
    }
    fn pose(mut self, previous: Option<&Self>, t: f32) -> [[f32; 4]; 5] {
        // The simulation runs at 25 Hz. Blend all stance channels, including
        // the landing and takeoff of a bird and pitch changes on a slope.
        if let Some(prev) = previous {
            let blend = |a: f32, b: f32| a + (b - a) * t;
            self.pitch = blend(prev.pitch, self.pitch);
            self.roll = blend(prev.roll, self.roll);
            self.speed = blend(prev.speed, self.speed);
            self.flight = blend(prev.flight, self.flight);
            self.posture = blend(prev.posture, self.posture);
            self.hunger = blend(prev.hunger, self.hunger);
            self.alert = blend(prev.alert, self.alert);
            self.head = blend(prev.head, self.head);
        }
        let world = self.old.lerp(self.p, t);
        let f = self.before.lerp(self.f, t).normalize_or_zero();
        let pace = (self.speed / self.k.speed()).min(1.);
        let phase = self.old_phase + (self.phase - self.old_phase) * t;
        let hop = match self.k {
            Hare => 0.194,
            Fawn => 0.094,
            Fox => 0.053,
            Ibex => 0.115,
            Doe | Stag => 0.098,
            _ => 0.,
        } * (0.5 + 0.5 * phase.cos()).powi(3)
            * pace
            * self.size
            + self.flight;
        let [aft, fore] = self.pads(world, f);
        [
            [world.x, world.y, world.z, self.size],
            [f.x, f.z, self.pitch, self.k as u32 as f32],
            [phase, pace, self.hunger, self.alert],
            [self.seed, hop, self.head, self.tint],
            [self.roll, self.posture, aft, fore],
        ]
    }
}
#[derive(Default)]
pub(super) struct Population {
    epoch: u64,
    spec: Option<world::Spec>,
    actors: Vec<Animal>,
    snapshot: Vec<Animal>,
    elapsed: f32,
    clock: Option<f32>,
    fraction: f32,
    choices: [[usize; 8]; atoll::MAX_ISLANDS],
}
impl Population {
    fn territory(&mut self, m: atoll::Island, family: usize, center: Vec3, species: &[Species]) {
        let mut rng = Rng::new(world::key(
            m.seed,
            0x484552443230,
            m.id as i32,
            family as i32,
            0,
        ));
        let q = m.point(center.x, center.z, 0.);
        let f = dir(rng.f32() * TAU);
        let mut nest = None;
        for (n, &k) in species.iter().enumerate() {
            if self.actors.len() == MAX {
                return;
            }
            let size = rng.range(0.88, 1.08);
            for attempt in 0..104 {
                let origin = nest.unwrap_or(q);
                let radius = if attempt < 38 {
                    if n == 0 {
                        2.8
                    } else {
                        5.5
                    }
                } else {
                    10.5
                };
                let mut test = origin + dir(rng.f32() * TAU) * rng.f32().sqrt() * radius;
                if k == Fox && attempt < 28 {
                    test = origin
                        + dir(rng.f32() * TAU)
                            * if m.modern {
                                rng.range(3.95, 6.1)
                            } else {
                                rng.range(5.5, 8.8)
                            }
                }
                let facing = if k == Fox {
                    unit(origin - test)
                } else {
                    yaw(f, rng.sym() * 1.26)
                };
                let Some((p, pitch, roll)) = support(test, facing, k, size) else {
                    continue;
                };
                if attempt < 45 && (pitch.abs() > 0.27 || roll.abs() > 0.18) {
                    continue;
                }
                if (0..6)
                    .any(|j| flat(p - upland::standing(m, upland::anchor(m, j))).length() < 1.78)
                {
                    continue;
                }
                if nest.is_some() && (p.y - origin.y).abs() > 2.6
                    || self.actors.iter().any(|a| {
                        a.p.distance_squared(p) < (a.span() + size * k.size() + 0.42).powi(2)
                    })
                {
                    continue;
                }
                if m.modern && attempt < 78 {
                    // A valid resting stance can still be a cul-de-sac.
                    // Prefer a step forward plus a viable quarter turn.
                    let reach = (k.size() * size * 0.54).max(0.37);
                    if [reach * 0.45, reach]
                        .into_iter()
                        .any(|d| support(p + facing * d, facing, k, size).is_none())
                        || [-0.68, 0.68]
                            .into_iter()
                            .all(|a| support(p, yaw(facing, a), k, size).is_none())
                    {
                        continue;
                    }
                    if k == Fox
                        && attempt < 46
                        && (1..6).any(|j| {
                            let r = p.lerp(origin, j as f32 / 6.) + Vec3::Y * 0.33;
                            terrain::rock_top(r.x, r.z) > r.y || !clearance::swimmable(r, 0.08)
                        })
                    {
                        continue;
                    }
                }
                let home = *nest.get_or_insert(p);
                let mut a = Animal::init(k, m, family, home, p, facing, pitch, &mut rng);
                a.key = world::key(
                    m.seed,
                    0x4c414e444c494645,
                    m.id as i32,
                    family as i32,
                    (n as u64) << 8 | k as u64,
                );
                a.size = size;
                a.roll = roll;
                self.actors.push(a);
                break;
            }
        }
    }
    fn spawn(&mut self, spec: world::Spec) {
        *self = Self {
            spec: Some(spec),
            ..Default::default()
        };
        if spec.generator < 8 {
            return;
        }
        for m in atoll::islands_for(spec.seed, spec.generator) {
            let groups: [(Vec3, &[Species]); 10] = [
                (upland::anchor(m, 1), &[Doe, Fawn, Stag, Doe, Hare]),
                (upland::anchor(m, 0), &[Doe, Fawn, Pheasant, Pheasant]),
                (upland::anchor(m, 2), &[Ibex, Ibex, Ibex]),
                (upland::anchor(m, 3), &[Ibex, Ibex]),
                (upland::anchor(m, 4), &[Hare, Hare, Fox]),
                (upland::anchor(m, 5), &[Pheasant, Pheasant, Hare, Fox]),
                (upland::trail(m, 0)[3], &[Stag, Doe, Fawn, Pheasant]),
                (upland::trail(m, 1)[5], &[Hare, Hare, Fox]),
                (upland::trail(m, 2)[1], &[Tortoise, Tortoise, Pheasant]),
                (upland::trail(m, 4)[3], &[Tortoise, Hare, Pheasant]),
            ];
            for (id, (q, animals)) in groups.iter().enumerate() {
                self.territory(m, id, *q, animals);
            }
            if spec.generator>=11 {
                use upland::Province;
                for (index,province) in Province::ALL.into_iter().enumerate() {
                    let Some(center)=upland::province_anchor(m,province) else {continue};
                    let (u,v)=m.local(center);
                    let family:&[Species] = match province {
                        Province::Swamp=>&[Tortoise,Tortoise],
                        Province::Coast=>&[Tortoise],
                        Province::DarkForest=>&[Stag,Doe,Fawn],
                        Province::Snow=>&[Ibex,Ibex],
                        Province::Meadow=>&[Hare,Hare,Pheasant],
                        Province::Plains=>&[Pheasant,Fox],
                        Province::Grassland=>&[Doe,Hare],
                    };
                    self.territory(m,64+index,vec3(u,0.,v),family);
                }
            }
            let mut g = Rng::new(world::key(spec.seed, 0x726f616d, m.id as i32, 0, 0));
            for j in 0..if spec.generator>=11{0}else{3} {
                let path = upland::trail(m, [0, 1, 6, 8][g.below(4)]);
                let patch = path[g.below(8)];
                let kinds: &[Species] = match g.below(4) {
                    0 => &[Hare, Hare],
                    1 => &[Tortoise],
                    2 => &[Pheasant, Pheasant],
                    _ => &[Doe, Fawn],
                };
                self.territory(m, j + 10, patch, kinds);
            }
            // Some cliff islands lose a whole territory to exposed stone. Try
            // other suitable pockets before leaving a species off the map.
            if spec.generator >= 10 {
                for k in KINDS {
                    for (retry, j) in [1, 4, 5, 0, 3, 2].into_iter().enumerate() {
                        if self.actors.iter().any(|a| a.k == k && a.island == m.id) {
                            break;
                        }
                        self.territory(m, 13 + k as usize * 6 + retry, upland::anchor(m, j), &[k]);
                    }
                }
            }
        }
    }
    pub(super) fn advance(&mut self, cam: Camera) {
        quarry::begin_land();
        let spec = world::active();
        memory::resume(self, spec);
        let dt = (cam.t - self.clock.replace(cam.t).unwrap_or(cam.t)).clamp(0., 0.2);
        if spec.generator < 8 || dt <= 0. {
            return;
        }
        self.fraction += dt;
        if self.fraction < DT {
            return;
        }
        while self.fraction >= DT {
            self.fraction -= DT;
            self.tick(cam.eye);
        }
        memory::publish(self);
    }
    fn tick(&mut self, eye: Vec3) {
        self.elapsed += DT;
        self.snapshot.clone_from(&self.actors);
        // Every territory on one island occupies a contiguous run. A larger
        // archipelago should not raise the cost of each animal's senses.
        let spec = self.spec.unwrap();
        let islands = atoll::islands_for(spec.seed, spec.generator);
        let mut start = 0;
        for residents in self.actors.chunk_by_mut(|a, b| a.island == b.island) {
            let end = start + residents.len();
            let m = islands[residents[0].island];
            if eye.distance_squared(m.o) < (m.extent() + 84.).powi(2) {
                for (i, actor) in residents.iter_mut().enumerate() {
                    actor.step(i, &self.snapshot[start..end], self.elapsed, eye);
                }
            }
            start = end;
        }
    }
    pub(super) fn visible(
        &self,
        cam: Camera,
        can_see: impl Fn(Vec3) -> bool,
        mut emit: impl FnMut(usize, u64, f32, [[f32; 4]; 5]),
    ) {
        for (index, &a) in self.actors.iter().enumerate() {
            let d2 = cam.eye.distance_squared(a.p);
            if d2 >= 105. * 105. {
                continue;
            }
            let alive = if d2 < 36. * 36. {
                let center = a.p + Vec3::Y * a.k.eye() * a.size * 0.64;
                quarry::land(
                    a.key,
                    center,
                    (a.k.size() * 0.48).clamp(0.17, 0.85),
                    a.k.name(),
                )
            } else {
                quarry::land_alive(a.key)
            };
            if alive && can_see(a.p) {
                let span = a.k.size() * 1.85;
                emit(
                    a.k as usize,
                    a.key,
                    span,
                    a.pose(self.snapshot.get(index), self.fraction / DT),
                );
            }
        }
    }
    pub(super) fn observe(&self, c: Camera) -> Option<(&'static str, &'static str)> {
        if !memory::is_current(self) {
            return None;
        }
        let mut best = 0.954;
        let mut visible = None;
        for a in &self.actors {
            if !quarry::land_alive(a.key) {
                continue;
            }
            let at = a.p + Vec3::Y * a.k.eye() * a.size * 0.64;
            let line = at - c.eye;
            if line.length_squared() > 16. * 16. {
                continue;
            }
            let score = line.normalize_or_zero().dot(c.dir()) - 0.0015 * line.length();
            if score <= best {
                continue;
            }
            if (1..10).any(|i| {
                let p = c.eye + line * (i as f32 * 0.1);
                terrain::rock_top(p.x, p.z) > p.y || !clearance::swimmable(p, 0.08)
            }) {
                continue;
            }
            best = score;
            visible = Some((a.k.name(), a.activity()));
        }
        visible
    }
    pub(super) fn approach(
        &mut self,
        mut c: Camera,
        kind: usize,
        isle: usize,
    ) -> Option<(Camera, String)> {
        memory::resume(self, world::active());
        let k = KINDS[kind];
        let mut list: Vec<_> = self
            .actors
            .iter()
            .filter(|a| a.island == isle && a.k == k && quarry::land_alive(a.key))
            .collect();
        if list.is_empty() {
            return None;
        }
        let start = self.choices[isle][kind] % list.len();
        list.rotate_left(start);
        let mut choice = None;
        let mut rating_best = f32::NEG_INFINITY;
        for (index, &a) in list.iter().take(7).enumerate() {
            let at = a.p + Vec3::Y * a.k.eye() * a.size * 0.64;
            let mut best = None;
            let mut score = f32::NEG_INFINITY;
            for j in 0..40 {
                let side = if j % 2 == 0 { 1. } else { -1. };
                let delta = side
                    * (if j < 30 {
                        0.60 + 0.055 * (j / 2) as f32
                    } else {
                        1.55 + 0.14 * ((j - 30) / 2) as f32
                    });
                let range = if k.eye() < 0.6 { 3.28 } else { 4.92 } + 0.245 * (j % 5) as f32;
                let pos = at + yaw(a.f, delta) * range;
                let floor = terrain::floor(pos.x, pos.z);
                if floor < 0.18 || (a.p.y - floor).abs() > 2.75 {
                    continue;
                }
                let p = pos.with_y(floor + walking::EYE);
                c.look(p, at);
                c.float = false;
                c.eye = p;
                c.motion = Default::default();
                c.motion.foot = true;
                c.fov = if k == Hare || k == Tortoise {
                    29.
                } else if k.eye() < 0.6 {
                    34.
                } else {
                    43.
                };
                if !walking::valid(c)
                    || self
                        .actors
                        .iter()
                        .any(|b| flat(p - b.p).length() < b.span() + 0.51)
                {
                    continue;
                }
                let mut openness = 0.;
                // Penalize a second animal crossing the line of sight, even if
                // the near plane itself is clear.
                let obscured = self.actors.iter().any(|other| {
                    if std::ptr::eq(a, other) || other.island != isle {
                        return false;
                    }
                    let body = other.p + Vec3::Y * other.k.eye() * other.size * 0.62;
                    let s = (body - p).dot(at - p) / (at - p).length_squared();
                    s > 0.
                        && s < 1.
                        && body.distance_squared(p.lerp(at, s))
                            < (other.span() * 0.55 + 0.17).powi(2)
                });
                for l in 1..=18 {
                    let q = p.lerp(at, l as f32 / 19.);
                    if terrain::rock_top(q.x, q.z) > q.y - 0.08 || !clearance::swimmable(q, 0.12) {
                        openness = -999.;
                        break;
                    }
                    if clearance::clear(q, 0.12) {
                        openness += 0.43;
                    } else if l > 13 || l < 5 {
                        openness -= 0.38;
                    }
                    if l % 3 == 0 {
                        let side = vec3(-c.yaw.cos(), 0., -c.yaw.sin()) * (a.span() * 0.36);
                        for s in [-1., 1.] {
                            if !clearance::clear(q + side * s, 0.08) {
                                openness -= 0.26;
                            }
                        }
                    }
                }
                let rating = openness
                    - if obscured { 5.6 } else { 0. }
                    - 0.81 * (floor - a.p.y - 0.22).abs()
                    - 0.12 * (j % 5) as f32
                    - 1.15 * (delta.abs() - 1.04).abs()
                    - if j >= 30 { 3. } else { 0. };
                if rating > score && rating > -99. {
                    best = Some(c);
                    score = rating;
                }
            }
            if let Some(view) = best {
                let preference = score - 0.26 * index as f32;
                if preference > rating_best {
                    choice = Some((view, a.activity(), index));
                    rating_best = preference;
                }
                if score >= 6.45 {
                    break;
                }
            }
        }
        let (view, mode, offset) = choice?;
        // The per-species ordinal is in territory order. A returning player
        // sees the same number even after the resident changes its position.
        let number = (start + offset) % list.len() + 1;
        self.choices[isle][kind] = number % list.len();
        let learned = list[offset]
            .history()
            .map(|s| format!("    ·    {s}"))
            .unwrap_or_default();
        Some((
            view,
            format!(
                "{} {number}    ·    {mode}{learned}    ·    Island {}",
                k.name(),
                isle + 1
            ),
        ))
    }
}
impl Animal {
    fn step(&mut self, id: usize, others: &[Animal], time: f32, eye: Vec3) {
        self.old = self.p;
        self.before = self.f;
        self.old_phase = self.phase;
        let k = self.k;
        let mut hunt = None;
        let mut companion = None;
        let mut threat = Vec3::ZERO;
        let mut avoid = Vec3::ZERO;
        let mut nearest = 9.75;
        let mut prey_score = 9.75;
        let mut near_kin = 18.;
        let mut pair_score = 18.;
        self.learned.fade();
        let mut alarm = false;
        let mut watch = None;
        let mut stalked = false;
        // Hide threats behind spurs and trees. Birds can warn their brood
        // through cover, but a fox should never hunt through a limestone wall.
        let sightline = |b: &Animal| {
            let p = self.p + Vec3::Y * (k.eye() * self.size);
            let q = b.p + Vec3::Y * (b.k.eye() * b.size);
            (1..6).all(|i| {
                let point = p.lerp(q, i as f32 / 6.);
                terrain::rock_top(point.x, point.z) < point.y && clearance::swimmable(point, 0.045)
            })
        };
        let mut someone_close = false;
        let player = eye - self.p;
        let visitor = flat(player).length();
        let aware = visitor < 9.
            && player.y.abs() < 3.5
            && (1..5).all(|i| {
                let p = (self.p + Vec3::Y * (self.k.eye() * self.size)).lerp(eye, i as f32 * 0.2);
                terrain::rock_top(p.x, p.z) < p.y && clearance::swimmable(p, 0.045)
            });
        if aware && self.learned.encounter(eye, k, visitor) {
            threat -= unit(player) * 1.6;
        }
        let mut count = 0.;
        let mut kin = Vec3::ZERO;
        for (j, b) in others.iter().enumerate() {
            if j == id || b.island != self.island {
                continue;
            }
            let offset = b.p - self.p;
            if offset.length_squared() > 18. * 18. || offset.y.abs() > 4.8 {
                continue;
            }
            let d = offset.length().max(0.01);
            let to = offset / d;
            let elbow = (self.span() + b.span()) * 0.84 + 0.72;
            if d < elbow {
                avoid -= to * (1. - d / elbow) * 2.95;
                someone_close |= d < elbow * 0.56;
            }
            if k == Fox
                && b.k.prey()
                && d < 9.75
                && self.cooldown <= 0.
                && (offset.y.abs() < 1.41 || d > 5.)
            {
                // Keep tracking the same quarry rather than oscillating
                // between two targets as they cross each other's paths.
                let score = d - if b.key == self.learned.quarry {
                    self.learned.lead * 1.75
                } else {
                    0.
                };
                if score < prey_score && sightline(b) {
                    hunt = Some(b);
                    nearest = d;
                    prey_score = score;
                }
            }
            if k.prey() && b.k == Fox && d < 8.4 && sightline(b) {
                let rush = b.mode == Mode::Chase || b.speed > 2.3;
                if !rush && d > if k == Hare { 3.65 } else { 4.15 } {
                    // Freeze when the hunter is still searching, then burst
                    // from cover as the predator commits to the chase.
                    if d < 6.75 && b.cooldown < 1. {
                        stalked = true;
                        watch = Some(offset);
                    }
                    continue;
                }
                self.learned.risk = 1.;
                self.learned.danger = b.p;
                threat -= unit(to) * (1. + (6. - d) * 0.12);
            }
            // The first bird or hare to bolt alerts the edge of its patch.
            // A second-hand alarm can't start an infinite relay.
            if matches!(b.mode, Mode::Flee | Mode::Flush) && b.scare > 0.88 && d < 5.6 && k != Fox {
                alarm = true;
                if k.prey() || k == Fawn {
                    self.away = b.away;
                    self.scare = self.scare.max(0.64);
                }
            }
            if k.deer() && b.k == Fox && d < 5.3 && sightline(b) {
                alarm = true;
                watch = Some(offset);
            }
            if b.family == self.family && (k == b.k || k.deer() && b.k.deer()) {
                kin += b.p;
                count += 1.;
                let match_pair = match k {
                    Fawn => b.k == Doe,
                    Doe => b.k == Fawn,
                    Stag => b.k == Doe,
                    _ => true,
                };
                let score = d - if self.learned.companion == b.key {
                    self.learned.affinity * 3.1
                } else {
                    0.
                };
                if match_pair && score < pair_score {
                    companion = Some(b);
                    near_kin = d;
                    pair_score = score;
                }
            }
        }
        self.scare = (self.scare - DT * 0.56).max(0.);
        self.cooldown = (self.cooldown - DT).max(0.);
        self.blocked = (self.blocked - DT).max(0.);
        self.rethink -= DT;
        if self.rethink <= 0. {
            let choice = world::mix((self.seed.to_bits() as u64) << 32 ^ (time * 25.) as u64);
            let mut rng = Rng::new(choice);
            self.rethink = rng.range(2.4, 6.1);
            // Keep each individual's ordinary wandering sequence stable
            // until a remembered location is worth revisiting.
            let recall_roll = (world::mix(choice) >> 40) as f32 / 16777216.;
            self.goal = if let Some(point) = self.learned.revisit(k, self.p, recall_roll) {
                point
            } else if rng.chance(if k == Stag { 0.31 } else { 0.45 }) {
                self.p
            } else {
                self.home
                    + dir(rng.f32() * TAU) * rng.range(1.7, if k == Tortoise { 4.2 } else { 8.6 })
            };
        }
        if threat.length_squared() > 0.01 {
            self.scare = 1.;
            self.away = unit(threat);
        }
        let mut direction = self.goal - self.p;
        let mut speed = 0.18;
        let mut mode = Mode::Roam;
        let mut focus = direction;
        let scan = time * (0.77 + self.seed * 0.1) + self.seed * 3.;
        if flat(direction).length() < 0.78 {
            speed = 0.;
            mode = if scan.sin() > if k == Stag { -0.36 } else { 0.65 } {
                Mode::Watch
            } else {
                Mode::Browse
            };
        }
        let danger = flat(self.p - self.learned.danger);
        if mode == Mode::Roam && self.learned.risk > 0.18 && danger.length_squared() < 49. {
            // Give the danger site a berth once the immediate alarm subsides.
            let weight = (1. - danger.length() / 7.) * self.learned.risk;
            direction = unit(direction)
                + (unit(danger) + yaw(unit(danger), self.side * 1.57) * 0.74) * weight * 1.75;
        }
        if count > 0. {
            let cohesion = kin / count - self.p;
            if flat(cohesion).length() > 5.8 {
                direction = cohesion;
                speed = 0.28;
                mode = Mode::Follow;
            }
        }
        if let Some(b) = companion {
            let family = b.p - self.p;
            if near_kin < 4.5 && self.scare <= 0. {
                self.learned.familiar(b.key);
            }
            let bond = (k == Fawn && b.k == Doe || k == Doe && b.k == Fawn)
                && self.learned.affinity > 0.28
                && b.speed < 0.55
                && b.scare == 0.;
            let greet = bond
                && near_kin < 2.75
                && (time * 0.56 + self.family as f32).cos() > 0.23
                && !alarm
                && !someone_close;
            if greet {
                let target = b.p + b.f * b.span() * 0.55;
                direction = target - self.p;
                focus = direction;
                mode = Mode::Nuzzle;
                // Leave space for the two faces and turn slightly off-axis
                // so the calf can tuck under the doe's cheek.
                speed = if near_kin > (self.span() + b.span()) * 1.01 {
                    0.107
                } else {
                    0.
                };
            } else if (k == Fawn && near_kin > 2.4)
                || ((k == Ibex || k == Pheasant) && near_kin > 4.75)
            {
                direction =
                    family + b.f * (0.42 + 0.41 * b.speed) + yaw(b.f, self.side * 1.57) * 0.83;
                mode = Mode::Follow;
                speed = (near_kin * 0.095).min(0.81);
            } else if k == Doe && near_kin > 4.8 {
                focus = family;
                direction = family;
                mode = Mode::Guard;
                speed = if near_kin > 6.4 { 0.28 } else { 0. };
            } else if k == Stag && b.scare > 0.27 {
                alarm = true;
            }
        }
        if flat(self.home - self.p).length() > 12.7 {
            direction = self.home - self.p;
            speed = 0.45;
            mode = Mode::Return;
        }
        if let Some(target) = hunt {
            if self.scare <= 0. {
                self.learned.trail = target.p;
                self.learned.quarry = target.key;
                self.learned.lead = 1.;
            }
            self.hunting += DT;
            direction = target.p + target.f * target.speed * (nearest * 0.047).min(0.35) - self.p;
            focus = direction;
            if nearest < 1.15 || self.hunting > 6.7 || flat(self.p - self.home).length() > 14. {
                self.cooldown = 8. + self.seed;
                self.hunting = 0.;
                speed = 0.;
                mode = Mode::Watch;
                self.rethink = 0.;
            } else if nearest < 5.6 || self.hunting > 2.2 {
                mode = Mode::Chase;
                speed = 0.94;
            } else {
                mode = Mode::Stalk;
                speed = 0.24;
            }
        } else {
            self.hunting = 0.;
        }
        if alarm && self.scare <= 0. && !k.prey() && !someone_close {
            mode = Mode::Guard;
            speed = 0.;
        }
        if self.scare <= 0. && stalked && !someone_close && self.cooldown <= 0. {
            mode = Mode::Crouch;
            speed = 0.;
            focus = watch.unwrap_or(self.f);
        }
        if self.scare > 0. {
            if k == Tortoise {
                mode = Mode::Freeze;
                speed = 0.;
            } else {
                mode = if k == Pheasant
                    && (self.cooldown == 0. || self.mode == Mode::Flush && self.cooldown > 3.88)
                    && self.scare > 0.42
                    && clearance::swimmable(self.p + Vec3::Y * 0.84, 0.29)
                    && clearance::swimmable(self.p + self.f * 0.38 + Vec3::Y * 0.84, 0.29)
                {
                    Mode::Flush
                } else {
                    Mode::Flee
                };
                speed = 0.48 + 0.52 * self.scare;
                direction = yaw(
                    self.away,
                    (scan * 3.7).sin() * if k.prey() { 0.57 } else { 0.14 },
                );
                if k == Fox {
                    self.cooldown = 3.6;
                }
            }
        } else if someone_close && speed == 0. && k != Tortoise {
            speed = 0.14;
            direction = avoid;
        }
        if mode == Mode::Browse
            && k != Fox
            && !alarm
            && self.speed < 0.4
            && self.learned.risk < 0.84
        {
            self.learned.graze(self.p);
        }
        // A flush is a short escape flight. Even a bird pinned by a
        // persistent threat must land and run before it can launch again.
        if self.mode != Mode::Flush && mode == Mode::Flush {
            self.cooldown = 4.94;
        }
        if self.mode == Mode::Flush && mode != Mode::Flush {
            self.cooldown = 3.86;
        }
        self.mode = mode;
        let altitude = if mode == Mode::Flush { 0.55 } else { 0. };
        self.flight += (altitude - self.flight).clamp(-0.091, 0.068);
        let pose = match mode {
            Mode::Stalk => -0.83,
            Mode::Crouch => -1.,
            Mode::Nuzzle => 1.,
            _ => 0.,
        };
        self.posture += (pose - self.posture) * 0.17;
        let high = matches!(
            mode,
            Mode::Guard
                | Mode::Watch
                | Mode::Flee
                | Mode::Chase
                | Mode::Freeze
                | Mode::Flush
                | Mode::Crouch
        );
        let feeding = matches!(mode, Mode::Browse) || mode == Mode::Roam && scan.cos() > 0.54;
        self.alert += ((high as i32 as f32) - self.alert) * 0.15;
        self.hunger += ((feeding as i32 as f32) - self.hunger) * if high { 0.27 } else { 0.088 };
        let gaze = if matches!(
            mode,
            Mode::Guard | Mode::Stalk | Mode::Chase | Mode::Crouch | Mode::Nuzzle
        ) {
            turn(self.f, unit(watch.unwrap_or(focus))).clamp(-0.68, 0.68)
        } else if aware && mode == Mode::Watch {
            turn(self.f, unit(player)).clamp(-0.69, 0.69)
        } else {
            0.29 * scan.sin() + 0.13 * (scan * 2.96).cos()
        };
        self.head += (gaze - self.head) * 0.124;
        let mut steering =
            unit(unit(direction) + avoid * if mode == Mode::Nuzzle { 0.18 } else { 1. });
        if self.blocked > 0. {
            steering = yaw(steering, self.side * 1.51);
        }
        if steering == Vec3::ZERO {
            steering = self.f;
        }
        let swivel = turn(self.f, steering);
        let angle = DT
            * if k.prey() {
                6.1
            } else if k == Tortoise {
                1.04
            } else {
                3.1 + speed
            };
        let next = yaw(self.f, swivel.clamp(-angle, angle)).normalize_or_zero();
        let target_speed = k.speed() * speed * swivel.cos().clamp(0.06, 1.);
        self.speed += (target_speed - self.speed)
            * if target_speed > self.speed {
                0.19
            } else {
                0.32
            };
        if self.speed < 0.006 && target_speed == 0. {
            self.speed = 0.;
            if mode != Mode::Nuzzle || swivel.abs() < 0.08 {
                return;
            }
        }
        let candidate = self.p + next * DT * self.speed;
        let mut pass = None;
        if !others.iter().enumerate().any(|(i, a)| {
            i != id
                && a.island == self.island
                && a.p.distance_squared(candidate) < ((a.span() + self.span()) * 0.64).powi(2)
                && a.p.distance_squared(candidate) < a.p.distance_squared(self.p)
        }) {
            pass = support(candidate, next, k, self.size);
        }
        if let Some((p, pitch, roll)) =
            pass.filter(|(p, _, _)| (p.y - self.p.y).abs() < 0.17 + DT * self.speed * 0.4)
        {
            // A measured step length locks feet to the ground through the
            // support portion of the gait. Keep in sync with models.wgsl.
            let (walk, run) = match k {
                Stag => (0.87, 2.14),
                Doe => (0.78, 1.92),
                Fawn => (0.52, 1.49),
                Ibex => (0.64, 1.68),
                Fox => (0.36, 1.24),
                Hare => (0.36, 1.26),
                Tortoise => (0.155, 0.295),
                Pheasant => (0.21, 0.66),
            };
            let pace = (self.speed / k.speed()).min(1.);
            let stride = self.size * (walk + (run - walk) * pace);
            self.phase += self.speed * DT * TAU / stride;
            self.p = p;
            self.f = next;
            self.pitch += (pitch - self.pitch) * 0.56;
            self.roll += (roll - self.roll) * 0.56;
        } else {
            self.speed *= 0.48;
            if self.blocked <= 0. {
                self.side = if swivel < 0. { -1. } else { 1. };
                self.blocked = 0.88;
            }
            let f = yaw(self.f, self.side * angle);
            if let Some((p, pitch, roll)) = support(self.p, f, k, self.size) {
                self.f = f;
                self.p = p;
                self.pitch = pitch;
                self.roll = roll;
            } else {
                // Reposition a forefoot before trying the turn again. On
                // broken rock neither pivot can be possible from this pose.
                let retreat = self.p - self.f * (k.speed() * DT * 0.17);
                if !others.iter().enumerate().any(|(i, b)| {
                    i != id
                        && b.p.distance_squared(retreat) < ((self.span() + b.span()) * 0.68).powi(2)
                }) {
                    if let Some((p, pitch, roll)) = support(retreat, self.f, k, self.size)
                        .filter(|(p, _, _)| (p.y - self.p.y).abs() < 0.074)
                    {
                        self.p = p;
                        self.pitch = pitch;
                        self.roll = roll;
                    }
                }
                self.side *= -1.;
            }
            if self.hunting > 0.3 {
                self.cooldown = 3.;
            }
            self.rethink = self.rethink.min(0.34);
        }
    }
}

// Exercise the live steering code using the actual collision grid. A review
// uses its own population, leaving the player's sighting locations alone.
pub(super) fn audit(spec: world::Spec) -> Result<(), String> {
    let mut group = Population::default();
    group.spawn(spec);
    let islands = atoll::islands_for(spec.seed, spec.generator);
    let mut counts = vec![[0usize; 8]; islands.len()];
    for a in &group.actors {
        counts[a.island][a.k as usize] += 1;
    }
    eprintln!("Fauna census {counts:?}");
    if counts.iter().flatten().any(|&n| n == 0) {
        return Err("Missing species".into());
    }
    for island in 0..islands.len() {
        let mut chases = 0;
        let mut warning = 0;
        let mut pursuit = 0.;
        let mut follow = 0;
        let mut forage = 0;
        let mut moved = vec![0.; group.actors.len()];
        let m = islands[island];
        let mut camera = m.o.with_y(65.);
        let mut closest = f32::MAX;
        for step in 0..500 {
            if step == 240 {
                camera = group
                    .actors
                    .iter()
                    .find(|a| a.island == island && a.k == Doe)
                    .unwrap()
                    .p
                    + Vec3::Y * 1.52;
            }
            if step == 260 {
                camera = m.o.with_y(65.);
            }
            group.tick(camera);
            for (i, a) in group
                .actors
                .iter()
                .enumerate()
                .filter(|(_, a)| a.island == island)
            {
                if !a.p.is_finite()
                    || (a.p.y - terrain::floor(a.p.x, a.p.z)).abs() > 0.28
                    || a.p.distance(a.old) > 0.46
                    || a.p.y < 0.5
                {
                    return Err(format!(
                        "Wildlife footing failed {:?} at {:?} tick {step}",
                        a.k, a.p
                    ));
                }
                moved[i] += a.p.distance(a.old);
                if a.mode == Mode::Chase {
                    chases += 1;
                    pursuit += a.p.distance(a.old);
                }
                if matches!(a.mode, Mode::Flee | Mode::Flush) && a.k.prey() {
                    warning += 1;
                }
                if a.mode == Mode::Follow && a.k == Fawn {
                    follow += 1;
                }
                if a.mode == Mode::Browse {
                    forage += 1;
                }
                for b in group.actors.iter().take(i).filter(|b| b.island == island) {
                    closest = closest.min(a.p.distance(b.p) / (a.span() + b.span()));
                }
            }
        }
        let active = moved.iter().filter(|&&x| x > 0.36).count();
        let n = counts[island].iter().sum::<usize>();
        eprintln!("Fauna {island} moving={active}/{n} chase={chases} distance={pursuit:.1} flee={warning} follow={follow} browse={forage} nearest={closest:.2}");
        if chases == 0
            || warning == 0
            || follow == 0
            || forage == 0
            || active * 4 < n * 3
            || closest < 0.33
        {
            return Err(format!("Island {island} missed behavior coverage"));
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn land_animals_blend_posture_between_steps() {
        let spec = world::active();
        if spec.generator < 8 {
            return;
        }
        let mut group = Population::default();
        group.spawn(spec);
        let mut bird = *group.actors.iter().find(|a| a.k == Pheasant).unwrap();
        let old = bird;
        bird.flight = 0.54;
        bird.posture = -0.8;
        bird.roll = 0.12;
        let sample = bird.pose(Some(&old), 0.5);
        assert_eq!(sample[3][1], 0.27);
        assert_eq!(sample[4][1], -0.4);
        assert!((sample[4][0] - 0.5 * (old.roll + 0.12)).abs() < 1e-5);
        assert!(sample.iter().flatten().all(|x| x.is_finite()));
        for n in [sample[4][2], sample[4][3]] {
            assert!(n.fract() == 0. && (0. ..1_048_576.).contains(&n));
        }
    }
    #[test]
    fn resident_species_and_predator_response() {
        let spec = world::active();
        if spec.generator >= 8 {
            audit(spec).unwrap();
        }
    }
}
