//! The hull owns its hold. The pilot keeps only a stable handle to that hull.
//! Horizontal positions are in world space; heave, heel, wake and line sag
//! are derived from local weather, load and helm input on each frame.
use super::*;
use serde_json::{json, Value};
use std::f32::consts::{PI, TAU};

mod art;
mod helm;
#[cfg(test)]
mod tests;
use helm::navigable;
pub(super) use helm::landing_clear;
pub(super) mod review;

const Y: Vec3 = Vec3::Y;
const LIMIT: usize = 24;
const ANCHOR: f32 = -5.;
const SHALLOW: &str = "Shoal ahead. Reverse or turn toward deep water.";

#[derive(Clone, Copy)]
struct Rig {
    length: f32,
    beam: f32,
    light: f32,
    sink: f32,
    capacity: u32,
    cruise: f32,
    turn: f32,
    mast: f32,
}
fn rig(k: usize) -> Rig {
    let (length, beam, light, sink, capacity, cruise, turn, mast) = match k {
        261 => (4.65, 1.06, 0.19, 0.19, 18, 6.8, 1.64, 0.),
        262 => (4.20, 1.62, 0.23, 0.21, 36, 5.8, 1.48, 0.),
        263 => (5.45, 1.89, 0.28, 0.26, 48, 9.2, 1.19, 4.22),
        264 => (7.80, 2.86, 0.43, 0.39, 144, 8.6, 0.82, 5.36),
        _ => (7.15, 2.39, 0.35, 0.32, 74, 12.8, 1.04, 5.94),
    };
    Rig {
        length,
        beam,
        light,
        sink,
        capacity,
        cruise,
        turn,
        mast,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Boat {
    pub id: u64,
    pub k: usize,
    pub p: Vec3,
    pub yaw: f32,
    pub speed: f32,
    pub cargo: [u32; 12],
    pub tool: Option<usize>,
    pub moor: Option<Vec3>,
    rudder: f32,
    stroke: f32,
    wake: f32,
}

impl Boat {
    pub fn new(k: usize, p: Vec3, yaw: f32) -> Self {
        Self {
            id: 0,
            k,
            p: p.with_y(0.),
            yaw,
            speed: 0.,
            cargo: [0; 12],
            tool: None,
            moor: None,
            rudder: 0.,
            stroke: 0.,
            wake: 0.,
        }
    }
    pub fn load(&self) -> u32 {
        self.cargo
            .into_iter()
            .fold(u32::from(self.tool.is_some()), u32::saturating_add)
    }
    pub fn length(&self) -> f32 {
        rig(self.k).length
    }
    fn wake_length(&self) -> f32 {
        self.length() * (1.23 + 1.12 * (self.speed.abs() / 9.).min(1.))
    }
    pub fn capacity(&self) -> u32 {
        rig(self.k).capacity
    }
    pub fn draft(&self) -> f32 {
        self.draft_at(self.load())
    }
    fn draft_at(&self, load: u32) -> f32 {
        let r = rig(self.k);
        r.light + r.sink * load as f32 / r.capacity as f32
    }
    pub fn forward(&self) -> Vec3 {
        dir(self.yaw)
    }
    pub fn right(&self) -> Vec3 {
        self.forward().cross(Y)
    }
    fn socket_end(&self, to: Vec3) -> f32 {
        if (to - self.p).dot(self.forward()) >= 0. {
            1.
        } else {
            -1.
        }
    }
    pub fn anchored(&self) -> bool {
        self.moor.is_some_and(|p| p.y == ANCHOR)
    }
    fn hull_distance(&self, p: Vec3) -> f32 {
        let s = (p - self.p)
            .dot(self.forward())
            .clamp(-0.45 * self.length(), 0.45 * self.length());
        (p - self.p - self.forward() * s).length() - rig(self.k).beam * 0.46
    }
    fn valid(&self) -> bool {
        (261..=265).contains(&self.k)
            && self.p.is_finite()
            && self.yaw.is_finite()
            && self.p.abs().max_element() < 999.
            && self.load() <= self.capacity()
            && matches!(self.tool, None | Some(0 | 1 | 34 | 35 | 36 | 41))
            && self
                .moor
                .is_none_or(|q| q.is_finite() && q.distance(self.p) < self.length() * 0.5 + 7.)
    }
    pub fn draw(&self, m: &mut Mesh, c: Camera) {
        art::paint(*self, m, c, false);
    }
}

#[derive(Default)]
pub(super) struct Fleet {
    pub boats: Vec<Boat>,
    pub helm: Option<u64>,
    next: u64,
    orbit: f32,
    elevation: f32,
    spring: f32,
    aground: f32,
}

fn dir(yaw: f32) -> Vec3 {
    let (s, c) = yaw.sin_cos();
    vec3(s, 0., -c)
}
fn yaw(n: Vec3) -> f32 {
    n.x.atan2(-n.z)
}
fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}
pub(super) fn wind(c: Camera) -> Vec3 {
    let [x, z, _, _] = c.sky.uniform()[0];
    vec3(x, 0., z)
}
pub(super) fn tide(c: Camera) -> f32 {
    let hour = if c.sky.active() {
        c.sky.hour
    } else {
        c.t / 50.
    };
    0.112 * (TAU * hour / 12.).sin()
}
pub(super) fn level(p: Vec3, c: Camera) -> f32 {
    tide(c) + wave(p.x, p.z, c.t, c.rain)
}
pub(super) fn depth(p: Vec3, c: Camera) -> f32 {
    tide(c) - terrain::height(p.x, p.z)
}
pub(super) fn pose(b: Boat, c: Camera) -> Vec3 {
    let f = b.forward() * b.length() * 0.33;
    let y = level(b.p, c) * 0.48 + (level(b.p + f, c) + level(b.p - f, c)) * 0.26;
    b.p.with_y(y - (b.draft() - rig(b.k).light) * 0.64)
}

impl Fleet {
    pub fn save(&self) -> Value {
        let hulls:Vec<_>=self.boats.iter().map(|b|json!({
            "id":b.id,"hull":b.k,"at":[b.p.x.to_bits(),b.p.z.to_bits(),b.yaw.to_bits()],
            "cargo":b.cargo,"tool":b.tool,"socket":b.moor.map(|p|p.to_array().map(f32::to_bits))
        })).collect();
        json!({"next":self.next,"helm":self.helm,"hulls":hulls})
    }
    pub fn load(v: &Value) -> Self {
        fn decode(row: &Value) -> Option<Boat> {
            let id = row["id"].as_u64()?;
            let [x, z, a] = serde_json::from_value::<[u32; 3]>(row["at"].clone())
                .ok()?
                .map(f32::from_bits);
            let mut b = Boat::new(
                usize::try_from(row["hull"].as_u64()?).ok()?,
                vec3(x, 0., z),
                a,
            );
            b.id = id;
            b.cargo = serde_json::from_value(row["cargo"].clone()).ok()?;
            b.tool = serde_json::from_value(row["tool"].clone()).ok()?;
            b.moor = serde_json::from_value::<Option<[u32; 3]>>(row["socket"].clone())
                .ok()?
                .map(|f| Vec3::from_array(f.map(f32::from_bits)));
            (b.valid() && id > 0).then_some(b)
        }
        let mut f = Self::default();
        f.next = v["next"].as_u64().unwrap_or(0);
        for b in v["hulls"]
            .as_array()
            .into_iter()
            .flatten()
            .take(LIMIT)
            .filter_map(decode)
        {
            if f.get(b.id).is_none() {
                f.next = f.next.max(b.id);
                f.boats.push(b);
            }
        }
        f.helm = v["helm"].as_u64().filter(|id| f.get(*id).is_some());
        f
    }
    pub fn get(&self, id: u64) -> Option<&Boat> {
        self.boats.iter().find(|b| b.id == id)
    }
    pub fn get_mut(&mut self, id: u64) -> Option<&mut Boat> {
        self.boats.iter_mut().find(|b| b.id == id)
    }
    pub fn nearest(&self, eye: Vec3) -> Option<u64> {
        self.boats
            .iter()
            .filter(|b| b.hull_distance(eye) < 3.5)
            .min_by(|a, b| a.hull_distance(eye).total_cmp(&b.hull_distance(eye)))
            .map(|b| b.id)
    }
    pub fn can_add(&self, id: u64, amount: u32, c: Camera) -> Result<(), &'static str> {
        let b = *self.get(id).ok_or("Select a boat")?;
        let load = b.load().saturating_add(amount);
        if load > b.capacity() {
            return Err("The hold is full");
        }
        if !navigable(b, b.draft_at(load), tide(c)) {
            return Err("Move into deeper water before loading");
        }
        Ok(())
    }
    fn check(&self, b: Boat, c: Camera) -> Result<(), &'static str> {
        if self.boats.len() >= LIMIT {
            return Err("The fleet is full");
        }
        if !b.valid() {
            return Err("Check the hull and launch area");
        }
        if !navigable(b, b.draft(), tide(c).min(-0.03)) {
            return Err("Aim beyond the shallows at clear water");
        }
        if !self.clear_of_boats(b) {
            return Err("Leave room beside the other boat");
        }
        Ok(())
    }
    pub fn preview(&self, c: Camera, k: usize, rot: u8) -> (Boat, Result<(), &'static str>) {
        let aim = c.dir().with_y(0.).try_normalize().unwrap_or(dir(c.yaw));
        let mut range = if c.dir().y < -0.01 {
            (c.eye.y / (-c.dir().y) * c.dir().with_y(0.).length()).clamp(2.4, 9.6)
        } else {
            5.
        };
        range = range.max(rig(k).length * 0.5 + 1.);
        let launch = Boat::new(k, c.eye + aim * range, c.yaw + PI * 0.5 * (rot % 4) as f32);
        if c.eye.y < -0.65 || c.eye.y > 6.0 {
            return (launch, Err("Launch from a beach, pier or the surface"));
        }
        // Keep aiming predictable. Only move the ghost out along the sight line
        // when the near end of a hull would still rest on sand.
        for i in 0..=10 {
            let mut b = launch;
            b.p += aim * (i as f32 * 0.54);
            if b.p.distance(c.eye) > 14.9 {
                break;
            }
            if self.check(b, c).is_ok() {
                return (b, Ok(()));
            }
        }
        (launch, self.check(launch, c))
    }
    pub fn launch(&mut self, mut b: Boat, c: Camera) -> Result<u64, &'static str> {
        self.check(b, c)?;
        let mut id = self.next.wrapping_add(1).max(1);
        while self.get(id).is_some() {
            id = id.wrapping_add(1).max(1)
        }
        self.next = id;
        b.id = id;
        self.boats.push(b);
        Ok(id)
    }
    pub fn starter(&self, c: Camera, k: usize) -> Option<Boat> {
        let mut sites = littoral::stops();
        sites.sort_by(|a, b| {
            a.1.distance_squared(c.eye)
                .total_cmp(&b.1.distance_squared(c.eye))
        });
        for (_, p) in sites {
            let angle = yaw(littoral::toward_water(p));
            for sweep in [0., 0.32, -0.32, 0.74, -0.74] {
                let a = angle + sweep;
                let d = dir(a);
                for i in [4., 6., 8., 10., 13., 17., 22., 28.] {
                    let b = Boat::new(k, p + d * i, a);
                    if self.check(b, c).is_ok()
                        && [2., 5., 8.].into_iter().all(|off| {
                            navigable(
                                Boat {
                                    p: b.p + d * off,
                                    ..b
                                },
                                b.draft(),
                                -0.13,
                            )
                        })
                    {
                        return Some(b);
                    }
                }
            }
        }
        None
    }
    pub fn draw(&self, m: &mut Mesh, c: Camera) {
        for b in &self.boats {
            if b.p.distance_squared(c.eye) < 145. * 145. || self.helm == Some(b.id) {
                art::paint(*b, m, c, self.helm == Some(b.id))
            }
        }
    }
}
