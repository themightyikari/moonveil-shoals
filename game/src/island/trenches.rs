//! Offshore connections. Each link has an open water shaft at each end,
//! an incised floor, and a second layer of solid stone above the swim.
//! Render detail, collision and the chart all use this immutable survey.
use super::{terrain, world, Mesh};
use crate::util::{lerp, smoothstep as ramp, Rng, TAU};
use glam::{vec2, vec3, Vec2, Vec3, Vec3Swizzles};
use std::{
    cell::RefCell,
    sync::{Arc, Mutex, OnceLock},
};
mod stone;
mod survey;
#[cfg(test)]
mod tests;

const MOUTH: f32 = 16.;
const WIDTH: usize = 16;
const PAD: f32 = 23.;
const N: usize = 64;
const MIN: f32 = 270.;
const MAX: f32 = 986.;
type Key = (u64, u32, u32);

#[derive(Clone, Copy)]
struct Profile {
    center: Vec3,
    width: f32,
    rise: f32,
    edge: f32,
}

struct Link {
    key: u64,
    a: Vec3,
    b: Vec3,
    length: f32,
    axis: Vec3,
    side: Vec3,
    phase: f32,
    bow: f32,
    sag: f32,
    width: f32,
    span: f32,
    runs: Vec<Run>,
}

// The cross section is piecewise linear across each arch. Each pair is
// (underside, outside) at the same horizontal coordinate.
struct Ring {
    profile: Profile,
    y: [Vec2; WIDTH + 1],
}
struct Run {
    start: f32,
    end: f32,
    step: f32,
    rings: Vec<Ring>,
}

impl Link {
    fn new(a: Vec3, b: Vec3, key: u64) -> Self {
        let mut g = Rng::new(key);
        let flat = (b - a).with_y(0.);
        let length = flat.length();
        let axis = flat / length;
        Self {
            key,
            a,
            b,
            length,
            axis,
            side: axis.cross(Vec3::Y),
            phase: g.range(0., TAU),
            bow: g.sym() * length * 0.057,
            sag: g.range(2.1, 6.9),
            width: g.range(5.8, 7.7),
            span: g.range(7.4, 13.1),
            runs: Vec::new(),
        }
    }
    fn point(&self, d: f32) -> Vec3 {
        if d <= 0. {
            return self.a;
        }
        if d >= self.length {
            return self.b;
        }
        let t = (d / self.length).clamp(0., 1.);
        let blend = t * t * (3. - 2. * t);
        let weight = 4. * t * (1. - t);
        let bend = weight * (self.bow + 1.36 * (t * TAU * 1.21 + self.phase).sin());
        let drop = weight * (self.sag + 1.19 * (t * TAU * 1.42 + self.phase).cos());
        let y = lerp(self.a.y, self.b.y, 0.61 * t + 0.39 * blend) - drop;
        (self.a + self.axis * (t * self.length) + self.side * bend).with_y(y)
    }
    fn profile(&self, d: f32) -> Profile {
        let center = self.point(d);
        let edge = d.min(self.length - d);
        let inlet = 1. - ramp(14., 27., edge);
        let wave = (d * 0.178 + self.phase).cos();
        let width = self.width + inlet * 1.21 + 0.84 * wave + 0.28 * (d * 0.58 - self.phase).sin();
        let rise = lerp(6.6, self.span, ramp(14., 31., edge)) + 0.85 * wave;
        Profile {
            center,
            width,
            rise,
            edge,
        }
    }
    fn carve(&self, p: Vec3, base: f32) -> f32 {
        let d = (p - self.a).dot(self.axis);
        if d < -13. || d > self.length + 13. || (p - self.a).dot(self.side).abs() > PAD {
            return base;
        }
        let f = self.profile(d);
        let diff = p - f.center;
        let r = diff.xz().length();
        let core = (d.min(self.length - d) / 13.).clamp(0., 1.);
        let reach = lerp(12., f.width * 1.93, core);
        if r >= reach {
            return base;
        }
        let q = r / f.width;
        let rugged = (0.63 * d + self.phase + 0.87 * diff.dot(self.side)).sin();
        let apron = ramp(6., 15., f.edge);
        let silt = 0.19 * rugged
            + 0.29 * (d * 0.29 - self.phase).cos()
            + 0.11 * (p.x * 1.47 + p.z * 0.93).sin();
        let channel = f.center.y - 3.56 + silt;
        let rib = ramp(0.42, 1.13, q + 0.025 * rugged);
        let shoulder = f.center.y + 4.8 + 0.45 * f.rise + 0.72 * rugged;
        let bed = lerp(channel, shoulder, apron * rib);
        // Blending at open junctions must not raise a crossing lane.
        let weight = 1. - ramp(lerp(4.1, 1.17 * f.width, apron), reach, r);
        lerp(base, lerp(base.min(bed), bed, apron), weight)
    }
    fn build_runs(&mut self) {
        let mut rng = Rng::new(self.key ^ 0xbace);
        let end = self.length - MOUTH;
        if self.length > 94. && rng.chance(0.61) {
            let sky = self.length * rng.range(0.43, 0.57);
            let half = rng.range(3.8, 6.1);
            self.roof(MOUTH, sky - half);
            self.roof(sky + half, end);
        } else {
            self.roof(MOUTH, end);
        }
    }
    fn roof(&mut self, start: f32, end: f32) {
        let count = ((end - start) / 1.36).ceil() as usize;
        let step = (end - start) / count as f32;
        let mut rings = Vec::with_capacity(count + 1);
        for k in 0..=count {
            let d = start + k as f32 * step;
            let profile = self.profile(d);
            let y = std::array::from_fn(|i| {
                let x = 2. * i as f32 / WIDTH as f32 - 1.;
                let strata = (d * 0.493 + 2.72 * x + self.phase).sin();
                let tooth = (d * 1.57 - 8.24 * x + strata).cos() * (x * 13.3 + d * 0.25).sin();
                let arch = 4.62 + 0.79 * (d * 0.174 + self.phase + 1.03 * x).cos();
                let lower = arch * (1. - x * x) - 1.6 * x.powi(4) + 0.44 * strata + 0.31 * tooth;
                let cap = 1. - ramp(0., 6., (d - start).min(end - d));
                let upper =
                    lerp(3.95, profile.rise + 2.7, 1. - x * x) + 0.61 * strata + 0.34 * tooth
                        - 1.06 * cap;
                vec2(lower, upper.max(lower + 1.95)) + profile.center.y
            });
            rings.push(Ring { profile, y });
        }
        self.runs.push(Run {
            start,
            end,
            step,
            rings,
        });
    }
    fn route(&self) -> Vec<Vec3> {
        let n = (self.length / 1.6).ceil() as usize;
        (0..=n)
            .map(|i| self.point(i as f32 / n as f32 * self.length))
            .collect()
    }
}

impl Ring {
    fn at(&self, side: Vec3, k: usize, upper: usize) -> Vec3 {
        let x = 2. * k as f32 / WIDTH as f32 - 1.;
        (self.profile.center + side * (self.profile.width * x)).with_y(self.y[k][upper])
    }
}

struct Network {
    links: Vec<Link>,
    bins: Vec<Vec<usize>>,
}
fn cell(x: f32) -> usize {
    ((x + 1024.) / 32.).clamp(0., (N - 1) as f32) as usize
}
impl Network {
    fn new(key: Key) -> Self {
        let links = survey::choose(key);
        let mut bins = vec![Vec::new(); N * N];
        for (i, link) in links.iter().enumerate() {
            let lo = link.a.min(link.b) - PAD - 6.;
            let hi = link.a.max(link.b) + PAD + 6.;
            for z in cell(lo.z)..=cell(hi.z) {
                for x in cell(lo.x)..=cell(hi.x) {
                    bins[x + N * z].push(i);
                }
            }
        }
        Self { links, bins }
    }
    fn nearby(&self, p: Vec3) -> impl Iterator<Item = &Link> {
        self.bins[cell(p.x) + cell(p.z) * N]
            .iter()
            .map(|&i| &self.links[i])
    }
    fn any(&self, p: Vec3, r: f32, test: impl Fn(&Link) -> bool) -> bool {
        if r <= 6. {
            self.nearby(p).any(test)
        } else {
            self.links.iter().any(test)
        }
    }
}

// Keep the complete survey off the terrain cache lock. Warm threads read
// their own Arc. A preview of another seed cannot replace the active survey.
type Plan = Arc<OnceLock<Network>>;
static CACHE: Mutex<Vec<(Key, Plan)>> = Mutex::new(Vec::new());
thread_local! {
    static LOCAL:RefCell<Option<(Key, Plan)>>=const { RefCell::new(None) };
}
fn shared(key: Key) -> Plan {
    let mut entries = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, slot)) = entries.iter().find(|(id, _)| *id == key) {
        return slot.clone();
    }
    if entries.len() >= 4 {
        entries.remove(0);
    }
    let plan = Arc::new(OnceLock::new());
    entries.push((key, plan.clone()));
    plan
}
fn with_plan<T>(key: Key, f: impl FnOnce(&Network) -> T) -> T {
    LOCAL.with(|cell| {
        if cell.borrow().as_ref().is_none_or(|(id, _)| *id != key) {
            cell.replace(Some((key, shared(key))));
        }
        let slot = cell.borrow();
        let plan = &slot.as_ref().unwrap().1;
        f(plan.get_or_init(|| Network::new(key)))
    })
}
fn current() -> Key {
    let s = world::active();
    (s.seed, s.generator, s.relief)
}
fn zone(p: Vec3, r: f32) -> bool {
    let a = p.x.abs().max(p.z.abs());
    a + r >= MIN && a - r <= MAX && p.y - r <= -8.
}

pub(super) fn elevation(seed: u64, generator: u32, relief: u32, x: f32, z: f32, base: f32) -> f32 {
    if generator < 11 || x.abs().max(z.abs()) < MIN || base > -4. {
        return base;
    }
    let p = vec3(x, base, z);
    with_plan((seed, generator, relief), |world| {
        world.nearby(p).fold(base, |y, b| b.carve(p, y))
    })
}

pub(super) fn routes() -> Vec<Vec<Vec3>> {
    let key = current();
    if key.1 < 11 {
        return vec![];
    }
    with_plan(key, |n| n.links.iter().map(Link::route).collect())
}

pub(super) fn reserved(p: Vec3, r: f32) -> bool {
    if !zone(p, r) {
        return false;
    }
    let key = current();
    if key.1 < 11 {
        return false;
    }
    with_plan(key, |world| {
        world.any(p, r, |b| {
            let d = (p - b.a).dot(b.axis);
            if d < -r - 8. || d > b.length + r + 8. || (p - b.a).dot(b.side).abs() > PAD + r {
                return false;
            }
            let f = b.profile(d);
            let diff = p - f.center;
            let width = lerp(7.1, f.width * 1.19, ramp(7., 16., f.edge));
            diff.y > -6. - r
                && diff.y < f.rise + 4. + r
                && diff.xz().length_squared() < (width + r).powi(2)
        })
    })
}

pub(super) fn dress(m: &mut Mesh, i: i32, j: i32) -> Vec<(Vec3, f32)> {
    mesh(m, i, j, false)
}
pub(super) fn horizon(m: &mut Mesh, i: i32, j: i32) {
    mesh(m, i, j, true);
}
fn mesh(m: &mut Mesh, i: i32, j: i32, coarse: bool) -> Vec<(Vec3, f32)> {
    let key = current();
    if key.1 < 11 || (-4..4).contains(&i) && (-4..4).contains(&j) {
        return Vec::new();
    }
    // Habitat and colony generation can query bathymetry again. Keep the
    // shared handle instead of a thread-local borrow across nested queries.
    let plan = shared(key);
    stone::draw(m, plan.get_or_init(|| Network::new(key)), i, j, coarse)
}

impl Run {
    // Triangle pair A-B-D and A-D-C in the actual rendered trapezoid.
    // The side width changes independently from ring to ring. Interpolating
    // the heights bilinearly instead would let the camera enter a ridge.
    fn contact(&self, link: &Link, p: Vec3, d: f32, r: f32, open: bool) -> Option<(f32, Vec3)> {
        let front = self.start - d;
        let back = d - self.end;
        if front.max(back) > r {
            return None;
        }
        let u = ((d - self.start) / self.step).clamp(0., (self.rings.len() - 1) as f32);
        let station = (u as usize).min(self.rings.len() - 2);
        let t = u - station as f32;
        let a = &self.rings[station];
        let b = &self.rings[station + 1];
        let w = lerp(a.profile.width, b.profile.width, t);
        let lateral = (p - a.profile.center.lerp(b.profile.center, t)).dot(link.side);
        let side = lateral.abs() - w;
        if side > r {
            return None;
        }
        let col = ((lateral / w + 1.) * (WIDTH as f32 * 0.5)).clamp(0., WIDTH as f32);
        let k = (col as usize).min(WIDTH - 1);
        let upper_half = (col - k as f32) * w <= t * b.profile.width;
        let hit = |upper: usize| {
            let left = a.at(link.side, k, upper);
            let right = b.at(link.side, k + 1, upper);
            let corner = if upper_half {
                b.at(link.side, k, upper)
            } else {
                a.at(link.side, k + 1, upper)
            };
            let mut n = (right - left).cross(corner - left).normalize_or_zero();
            if (n.y > 0.) != (upper == 1) {
                n = -n;
            }
            ((p - left).dot(n), n)
        };
        let top = hit(1);
        let bottom = hit(0);
        if open && side <= 0. && front.max(back) <= 0. && top.0 < r {
            return Some(top);
        }
        let mut best = if top.0 > bottom.0 { top } else { bottom };
        for (dist, n) in [
            (front, -link.axis),
            (back, link.axis),
            (side, lateral.signum() * link.side),
        ] {
            if dist > best.0 {
                best = (dist, n);
            }
        }
        (best.0 < r).then_some(best)
    }
}

fn contacts(link: &Link, p: Vec3, r: f32, open: bool) -> Option<(f32, Vec3)> {
    let along = (p - link.a).dot(link.axis);
    if along < MOUTH - r
        || along > link.length - MOUTH + r
        || (p - link.a).dot(link.side).abs() > PAD + r
    {
        return None;
    }
    link.runs
        .iter()
        .find_map(|run| run.contact(link, p, along, r, open))
}

pub(super) fn clear(p: Vec3, r: f32, open: bool) -> bool {
    if !zone(p, r) {
        return true;
    }
    let key = current();
    if key.1 < 11 {
        return true;
    }
    with_plan(key, |n| !n.any(p, r, |b| contacts(b, p, r, open).is_some()))
}

pub(super) fn resolve(mut p: Vec3, r: f32) -> Vec3 {
    if !zone(p, r) {
        return p;
    }
    let key = current();
    if key.1 < 11 {
        return p;
    }
    with_plan(key, |n| {
        for _ in 0..5 {
            let Some((gap, normal)) = n.nearby(p).find_map(|b| contacts(b, p, r, false)) else {
                break;
            };
            p += normal * (r - gap + 0.001);
        }
        p
    })
}
