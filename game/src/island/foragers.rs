//! Shore boars root in dry clearings. A cell identifies the individual even
//! after its grass changes or the player revisits the island. Only collected
//! and uncollected spoils, health and inventory need to survive a world reload.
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

pub(super) struct Herd {
    pub hp: u32,
    pub meat: u32,
    pub hide: u32,
    // None marks a collected parcel. Keep the key to prevent duplicate drops.
    spoils: BTreeMap<u64, Option<Vec3>>,
    live: Vec<Boar>,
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
            live: Vec::new(),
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
    Retreat,
}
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
    hits: u8,
    pace: f32,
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
        && !construction::protects(q, 0.58)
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
            hits: 0,
            pace: 0.,
        }
    }
    fn enter(&mut self, state: Mood, left: f32) {
        self.state = state;
        self.left = left;
    }
    fn contact(&mut self) -> bool {
        self.hits += 1;
        self.enter(Mood::Stumble, 0.24);
        self.hits >= 3
    }
    fn face(&mut self, v: Vec3, step: f32) {
        let d = v.z.atan2(v.x) - self.yaw;
        self.yaw += d.sin().atan2(d.cos()).clamp(-step, step);
    }
    fn move_one(&mut self, dt: f32, feet: Vec3, peace: bool) -> bool {
        self.age += dt;
        self.left -= dt;
        let to = flat(feet - self.p);
        let near = to.length();
        let can_reach = !peace && (feet.y - self.p.y).abs() < 1.25;
        let home = flat(self.home - self.p);
        let wants_space = can_reach && near < 2.5;
        if (!can_reach || near > 9.) && matches!(self.state, Mood::Stumble | Mood::Paw | Mood::Dash)
        {
            self.enter(Mood::Retreat, 2.3);
        }
        let mut pace = 0.;
        let mut bump = false;
        match self.state {
            Mood::Root => {
                if wants_space && self.left <= 0. {
                    self.enter(Mood::Watch, 0.72);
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
                    self.enter(Mood::Retreat, 1.65);
                }
            }
            Mood::Stumble => {
                self.face(to, dt * 9.);
                pace = -1.18;
                if self.left <= 0. {
                    self.enter(Mood::Paw, 0.74);
                }
            }
            Mood::Paw => {
                self.face(to, dt * 6.5);
                if self.left <= 0. {
                    self.enter(Mood::Dash, 0.88);
                }
            }
            Mood::Dash => {
                // Heading is locked once the run begins. Sidestepping works.
                if near < 1.23
                    && heading(self.yaw).dot(to) > -0.2
                    && visible(self.p + Y * 0.55, feet + Y * 0.82)
                {
                    bump = true;
                    self.enter(Mood::Retreat, 2.9);
                } else if self.left <= 0. {
                    self.enter(Mood::Retreat, 2.35);
                } else {
                    pace = 4.4;
                }
            }
            Mood::Retreat => {
                self.face(if home.length() > 6. { home } else { -to }, dt * 6.7);
                if self.left <= 0. {
                    self.enter(Mood::Root, 3.2);
                } else if heading(self.yaw).dot(to) < 0. || near > 2. {
                    pace = 1.88;
                }
            }
        }
        self.pace = 0.;
        if pace != 0. {
            let travel = pace * dt;
            let step = self.p + heading(self.yaw) * travel;
            if let Some((p, n)) =
                ground(step).filter(|(p, _)| (p.y - self.p.y).abs() < 0.14 + travel.abs() * 0.74)
            {
                self.p = p;
                self.up = self.up.lerp(n, dt * 6.).normalize_or_zero();
                self.gait += travel * 7.5;
                self.pace = pace.abs();
            } else {
                if self.state == Mood::Dash {
                    self.enter(Mood::Retreat, 2.);
                }
                self.yaw += dt * 8.;
            }
        }
        bump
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
    fn stream(&mut self, eye: Vec3) {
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
                if self.spoils.contains_key(&id) || self.live.iter().any(|b| b.id == id) {
                    continue;
                }
                for k in 0..7u64 {
                    let x = (i as f32 + 0.13 + noise(id ^ (k * 2 + 16)) * 0.74) * CELL;
                    let z = (j as f32 + 0.13 + noise(id ^ (k * 2 + 17)) * 0.74) * CELL;
                    if x.abs().max(z.abs()) >= world::bound() || terrain::height(x, z) < 0.26 {
                        continue;
                    }
                    if let Some((p, up)) = ground(vec3(x, 0., z)) {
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
        if !(dt > 0.) {
            return;
        }
        let dt = dt.min(0.10);
        self.cooldown = (self.cooldown - dt).max(0.);
        if resting {
            self.recover(dt);
        }
        if c.eye.y < -6. {
            self.live.clear();
            self.region = None;
            return;
        }
        self.adjust_ground();
        self.stream(c.eye);
        let feet = c.eye - Y * EYE;
        for b in &mut self.live {
            if b.p.distance_squared(feet) > 54. * 54. {
                continue;
            }
            if b.move_one(dt, feet, resting || !c.motion.foot || self.hp == 0) {
                self.hp = self.hp.saturating_sub(14);
            }
        }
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
        self.cooldown = 0.52;
        if self.live[i].contact() {
            let b = self.live.swap_remove(i);
            self.spoils.insert(b.id, Some(b.p));
            Some("Boar · Pick up meat and hide".into())
        } else {
            Some("Boar · Step aside!".into())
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
        json!({"hp":self.hp,"meat":self.meat,"hide":self.hide,"marks":marks})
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
        herd
    }

    pub fn draw(&self, m: &mut Mesh, c: Camera) {
        let dir = c.dir();
        for boar in &self.live {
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
        let run = self.pace.min(2.) * 0.5;
        let breathe = (self.age * 3.2).sin();
        let bounce = (self.gait * 2.).cos() * -0.033 * run;
        let arch = match self.state {
            Mood::Stumble => 0.12,
            Mood::Paw => -0.08,
            Mood::Dash => -0.05,
            _ => 0.015 * breathe,
        };
        let side = heading(self.yaw).cross(self.up).normalize();
        let fwd = self.up.cross(side).normalize();
        let pose = Pose {
            root: self.p,
            frame: Mat3::from_cols(fwd, self.up, side),
            scale: 0.86 + noise(self.id ^ 27) * 0.30,
        };
        let body = pose.hinge(vec3(0., 0.58 + bounce, 0.), arch);
        let rust = vec3(0.24, 0.088, 0.038).lerp(vec3(0.54, 0.28, 0.113), noise(self.id ^ 37));
        let flank = rust.lerp(vec3(0.18, 0.14, 0.114), noise(self.id ^ 29) * 0.65);
        let soot = vec3(0.047, 0.029, 0.022);
        let dark = flank * 0.48;
        let tip = vec3(0.061, 0.039, 0.032);
        let mane = flank * 0.33;
        let body_res = if detail { 20 } else { 10 };
        let mid = if detail { 12 } else { 6 };
        let small = if detail { 8 } else { 6 };
        body.oval(
            m,
            Vec3::ZERO,
            vec3(0.704, 0.343 + 0.011 * breathe, 0.31),
            flank,
            body_res,
        );
        body.oval(
            m,
            vec3(0.24, 0.071, 0.),
            vec3(0.416, 0.358, 0.302),
            flank * 0.9,
            body_res,
        );
        body.oval(
            m,
            vec3(0.102, 0.325, 0.),
            vec3(0.445, 0.116, 0.175),
            mane,
            mid,
        );
        if detail {
            for k in 0..12u64 {
                let u = k as f32 / 11.;
                let r = 0.064 + 0.033 * noise(self.id ^ k);
                let at = vec3(
                    -0.342 + 0.85 * u,
                    0.29 + 0.125 * (PI * u).sin(),
                    0.05 * (k as f32 * 5.).sin(),
                );
                body.hinge(at, 0.46).oval(
                    m,
                    Vec3::ZERO,
                    vec3(0.057, r, 0.066),
                    mane * (0.90 + 0.32 * u),
                    6,
                );
            }
        }
        let tilt = match self.state {
            Mood::Root if self.pace < 0.1 => -0.70 + 0.11 * (self.age * 5.).sin(),
            Mood::Watch => 0.14,
            Mood::Paw => -0.44,
            Mood::Stumble => 0.22,
            _ => -0.20 + 0.07 * (self.gait + 0.45).sin(),
        };
        let head = body.hinge(vec3(0.46, 0.051, 0.), tilt);
        head.oval(
            m,
            vec3(0.139, -0.006, 0.),
            vec3(0.334, 0.264, 0.253),
            flank * 0.97,
            body_res,
        );
        head.oval(
            m,
            vec3(0.367, -0.077, 0.),
            vec3(0.226, 0.149, 0.17),
            dark,
            mid,
        );
        head.oval(
            m,
            vec3(0.551, -0.095, 0.),
            vec3(0.078, 0.106, 0.14),
            vec3(0.222, 0.105, 0.077),
            mid,
        );
        for sign in [-1., 1.] {
            let z = sign * 0.163;
            let perk = if self.state == Mood::Watch { 0.047 } else { 0. };
            let ear = head.hinge(
                vec3(0.079, 0.188 + perk, z),
                0.20 + 0.08 * (self.age * 6.1).sin(),
            );
            ear.oval(
                m,
                vec3(0., 0.044, sign * 0.035),
                vec3(0.066, 0.135, 0.087),
                dark,
                mid,
            );
            if detail {
                ear.oval(
                    m,
                    vec3(0.026, 0.058, sign * 0.058),
                    vec3(0.052, 0.091, 0.062),
                    rust * 1.26,
                    small,
                );
                head.oval(
                    m,
                    vec3(0.620, -0.092, sign * 0.059),
                    vec3(0.018, 0.037, 0.028),
                    soot,
                    small,
                );
                head.oval(
                    m,
                    vec3(0.32, 0.101, sign * 0.18),
                    vec3(0.078, 0.033, 0.051),
                    flank * 1.3,
                    small,
                );
                head.oval(
                    m,
                    vec3(0.326, 0.055, sign * 0.189),
                    vec3(0.041, 0.040, 0.035),
                    soot,
                    mid,
                );
                head.oval(
                    m,
                    vec3(0.345, 0.059, sign * 0.21),
                    vec3(0.023, 0.024, 0.019),
                    vec3(0.51, 0.238, 0.034),
                    small,
                );
                head.oval(
                    m,
                    vec3(0.357, 0.059, sign * 0.218),
                    vec3(0.013, 0.019, 0.019),
                    vec3(0.009, 0.006, 0.005),
                    small,
                );
                head.oval(
                    m,
                    vec3(0.362, 0.07, sign * 0.232),
                    Vec3::splat(0.007),
                    Vec3::splat(1.65),
                    6,
                );
            }
            for end in [-1., 1.] {
                let beat = self.gait + if end == sign { 0. } else { PI };
                let paw = if self.state == Mood::Paw && end > 0. && sign > 0. {
                    (self.age * 13.).sin() * 0.32
                } else {
                    0.
                };
                let angle = beat.sin() * 0.53 * run + paw;
                let leg = pose.hinge(vec3(end * 0.373, 0.468 + bounce, sign * 0.157), angle);
                let lift = 0.069 * beat.cos().max(0.) * run + paw.abs() * 0.20;
                leg.oval(
                    m,
                    vec3(0., -0.017, 0.),
                    vec3(0.163, 0.212, 0.115),
                    flank * 0.76,
                    mid,
                );
                leg.oval(
                    m,
                    vec3(-0.026, -0.253 + lift, 0.),
                    vec3(0.076, 0.179, 0.070),
                    dark,
                    small,
                );
                leg.oval(
                    m,
                    vec3(-0.009, -0.409 + lift, 0.),
                    vec3(0.105, 0.077, 0.083),
                    tip,
                    small,
                );
            }
        }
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
        h.stream(p);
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
    fn parcels_survive_saving_exactly_once() {
        let id = u64::MAX;
        let mut h = Herd {
            hp: 84,
            ..Herd::default()
        };
        h.spoils.insert(id, Some(vec3(21., 1.25, -78.)));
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
}
