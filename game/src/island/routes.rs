//! Stone courses, workshop fittings and cave routes all share the same datum.
//! A site stores the bottom centre. A tread, ray hit, join and cast shadow
//! consequently agree even on a stair placed beneath another path.
use super::{
    atoll, caverns, clearance, construction, logging, terrain, walking, world, Camera, Mesh,
};
use construction::cultivation::stonework::{draw as model, pile, size};
use glam::{vec3, Vec3};
use serde_json::{json, Value};
use std::sync::{RwLock, RwLockReadGuard};
mod placement;
mod review;
#[cfg(test)]
mod tests;
pub(super) use placement::{place, plan, remove};
pub(super) use review::{cave_test, crossing};

const LIMIT: usize = 384;
const REACH: f32 = 8.0;
const SIDES: [Vec3; 4] = [Vec3::Z, Vec3::X, Vec3::NEG_Z, Vec3::NEG_X];
const UP: Vec3 = Vec3::Y;
const SOLE: f32 = 0.025;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Site {
    pub k: usize,
    pub p: Vec3,
    pub rot: u8,
    pub open: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct Entry {
    site: Site,
    // Positive feet transfer the load to the ground. A zero value is a
    // suspended corner without a pile. Filled on confirmation and load.
    feet: [f32; 4],
    grounded: bool,
}
static WORKS: RwLock<Vec<Entry>> = RwLock::new(Vec::new());
fn read() -> RwLockReadGuard<'static, Vec<Entry>> {
    WORKS.read().unwrap_or_else(|e| e.into_inner())
}
fn write() -> std::sync::RwLockWriteGuard<'static, Vec<Entry>> {
    WORKS.write().unwrap_or_else(|e| e.into_inner())
}
impl Site {
    pub fn side(self) -> Vec3 {
        SIDES[self.rot as usize % 4]
    }
    fn right(self) -> Vec3 {
        UP.cross(self.side())
    }
    fn local(self, world: Vec3) -> Vec3 {
        let d = world - self.p;
        vec3(d.dot(self.right()), d.y, d.dot(self.side()))
    }
    fn half(self) -> Vec3 {
        let e = size(self.k);
        self.right().abs() * e.x + self.side().abs() * e.z
    }
    fn ramp(self) -> bool {
        matches!(self.k, 249 | 252)
    }
    fn deck(self) -> bool {
        matches!(self.k, 248 | 250 | 251)
    }
    fn walkway(self) -> bool {
        self.deck() || self.ramp()
    }
    fn base(self) -> bool {
        matches!(self.k, 205..=207 | 215 | 216)
    }
    fn top(self) -> f32 {
        self.p.y + size(self.k).y
    }
    // Tread tops, including the first riser. Positive Z is always uphill.
    fn rise(self, z: f32) -> f32 {
        let e = size(self.k);
        if !self.ramp() {
            return e.y;
        }
        let n = if self.k == 249 { 16. } else { 10. };
        let step = (((z / e.z + 1.) * 0.5) * n).floor().clamp(0., n - 1.);
        e.y * (step + 1.) / n
    }
    fn surface(self, p: Vec3, margin: f32) -> Option<f32> {
        let e = size(self.k);
        let d = self.local(p);
        (d.x.abs() <= e.x + margin && d.z.abs() <= e.z + margin).then(|| self.p.y + self.rise(d.z))
    }
    // Collision and aiming both use the actual central passage of an
    // open arch. A disused open door may still be operated via its frame.
    fn aperture(self) -> Option<(f32, f32)> {
        match self.k {
            219 | 242 => Some((1.075, 2.32)),
            240 if self.open => Some((1.075, 2.32)),
            253 => Some((1.0, 2.10)),
            _ => None,
        }
    }
    fn blocks(self, eye: Vec3, body: f32) -> bool {
        let q = self.local(eye);
        let e = size(self.k);
        let top = q.y + 0.16;
        let sole = q.y - body;
        if top <= 0. || sole >= e.y - 0.012 {
            return false;
        }
        let pad = if self.walkway() || self.base() {
            0.
        } else {
            0.19
        };
        if q.x.abs() > e.x + pad || q.z.abs() > e.z + pad {
            return false;
        }
        if let Some((w, h)) = self.aperture() {
            if q.x.abs() < w - pad && top < h && (self.k != 253 || q.z > -e.z + 0.37) {
                return false;
            }
        }
        if self.ramp() {
            let tread = self.rise(q.z);
            // The ladder is open beneath its rungs. The stone stair has a
            // solid stepped body. Keep both walkable from either end.
            return sole < tread - 0.012 && (self.k != 249 || top > tread - 0.23);
        }
        true
    }
    fn posts(self) -> [Vec3; 4] {
        let e = size(self.k);
        [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)].map(|(x, z)| {
            self.p
                + self.right() * x * (e.x - 0.17).max(0.01)
                + self.side() * z * (e.z - 0.17).max(0.01)
        })
    }
    fn trace(self, eye: Vec3, dir: Vec3) -> Option<f32> {
        let e = size(self.k);
        let q = self.local(eye);
        let d = vec3(dir.dot(self.right()), dir.y, dir.dot(self.side()));
        let cast = |center: Vec3, half: Vec3| -> Option<f32> {
            let a = q - center;
            let mut lo = 0.0f32;
            let mut hi = REACH;
            for i in 0..3 {
                if d[i].abs() < 0.00001 {
                    if a[i].abs() > half[i] {
                        return None;
                    }
                } else {
                    let u = (-half[i] - a[i]) / d[i];
                    let v = (half[i] - a[i]) / d[i];
                    lo = lo.max(u.min(v));
                    hi = hi.min(u.max(v));
                    if hi < lo {
                        return None;
                    }
                }
            }
            Some(lo)
        };
        if self.ramp() {
            let n = if self.k == 249 { 16 } else { 10 };
            let span = 2. * e.z / n as f32;
            return (0..n)
                .filter_map(|i| {
                    let z = span * (i as f32 + 0.5) - e.z;
                    let height = self.rise(z);
                    let h = if self.k == 249 { 0.115 } else { height * 0.5 };
                    cast(vec3(0., height - h, z), vec3(e.x, h, span * 0.5))
                })
                .min_by(f32::total_cmp);
        }
        if let Some((w, h)) = self.aperture() {
            let side = (e.x - w) * 0.5;
            let mut hits = [-1., 1.]
                .map(|x| cast(vec3(x * (w + side), h * 0.5, 0.), vec3(side, h * 0.5, e.z)));
            if self.k == 253 {
                hits[0] = hits[0]
                    .into_iter()
                    .chain(cast(
                        vec3(0., e.y * 0.5, 0.11 - e.z),
                        vec3(e.x, e.y * 0.5, 0.11),
                    ))
                    .min_by(f32::total_cmp);
            }
            return hits
                .into_iter()
                .flatten()
                .chain(cast(
                    UP * ((h + e.y) * 0.5),
                    vec3(e.x, (e.y - h) * 0.5, e.z),
                ))
                .min_by(f32::total_cmp);
        }
        cast(UP * (e.y * 0.5), e.with_y(e.y * 0.5))
    }
    pub fn draw(self, m: &mut Mesh) {
        model(m, self.k, self.p, self.side(), self.open)
    }
    pub fn lamp(self) -> Option<Vec3> {
        match self.k {
            245 if !self.open => Some(self.p + UP * 1.29 + self.side() * 0.17),
            222 => Some(self.p + UP * 0.50 + self.side() * 0.62),
            _ => None,
        }
    }
}
impl Entry {
    fn blocks(self, eye: Vec3, body: f32) -> bool {
        if (eye - self.site.p).with_y(0.).abs().max_element() > 2.0 {
            return false;
        }
        if self.site.blocks(eye, body) {
            return true;
        }
        if eye.y - body >= self.site.p.y || !self.site.walkway() {
            return false;
        }
        self.site
            .posts()
            .into_iter()
            .zip(self.feet)
            .any(|(q, len)| {
                len > 0.
                    && eye.y + 0.16 > q.y - len
                    && (q - eye).with_y(0.).length_squared() < 0.30 * 0.30
            })
    }
}
// The shovel and pick check protected contacts before a brush stroke.
// Re-sample feet on a terrain revision too. Even a neighbouring cut can
// change a triangle between the modified vertex and its unmodified edge.
pub(super) fn recheck() -> bool {
    let mut list = write();
    let mut changed = false;
    for i in 0..list.len() {
        let b = placement::contacts(list[i].site, &list[..i]);
        changed |= list[i] != b;
        list[i] = b;
    }
    changed
}
pub(super) fn draw(m: &mut Mesh) {
    for b in read().iter() {
        b.site.draw(m);
        for (q, len) in b.site.posts().into_iter().zip(b.feet) {
            if len > 0.06 {
                pile(m, q, q - UP * len);
            }
        }
    }
}
pub(super) fn lights(mut f: impl FnMut(Vec3, bool)) {
    for b in read().iter() {
        if let Some(p) = b.site.lamp() {
            f(p, b.site.k == 245);
        }
    }
}
pub(super) fn room(eye: Vec3, body: f32) -> bool {
    !read().iter().any(|b| b.blocks(eye, body))
}
fn standing(site: &[Entry], eye: Vec3, mut bed: f32) -> f32 {
    let foot = eye.y - walking::EYE;
    for b in site {
        let v = b.site;
        if v.p.y > foot + 0.34
            || v.top() <= bed
            || (v.p - eye).with_y(0.).abs().max_element() > 1.64
        {
            continue;
        }
        if v.aperture().is_some() && foot < v.top() - 0.34 {
            continue;
        }
        if let Some(y) = v.surface(eye, 0.002) {
            if y <= foot + 0.34 {
                bed = bed.max(y);
            }
        }
    }
    bed
}
pub(super) fn support(eye: Vec3, bed: f32) -> f32 {
    standing(&read(), eye, bed)
}
pub(super) fn on_ladder(eye: Vec3) -> bool {
    read().iter().any(|b| {
        b.site.k == 249
            && b.site
                .surface(eye, 0.06)
                .is_some_and(|y| (y + walking::EYE - eye.y).abs() < 0.23)
    })
}
pub(super) fn board(eye: Vec3, jump: bool) -> Option<f32> {
    read()
        .iter()
        .filter(|b| b.site.walkway() || b.site.base())
        .filter_map(|b| b.site.surface(eye, 0.02))
        .filter(|&y| y >= -1.17 && y - eye.y <= if jump { 1.25 } else { 0.40 } && y - eye.y > -1.85)
        .max_by(f32::total_cmp)
}
// Supply the same temporary root masks as other full bays. Removing a
// deck restores its undergrowth from the original GPU vertex spans.
pub(super) fn extend_tiles(tiles: &mut Vec<Vec3>) {
    tiles.extend(
        read()
            .iter()
            .filter(|b| matches!(b.site.k, 248 | 250 | 252))
            .map(|b| b.site.p),
    );
}
pub(super) fn protects(p: Vec3, r: f32) -> bool {
    read().iter().any(|b| {
        let s = b.site;
        let e = size(s.k);
        let q = s.local(p);
        q.x.abs() < r + e.x
            && q.z.abs() < r + e.z
            && q.y < e.y + 1.8
            && q.y > -1.8 - b.feet.into_iter().fold(0f32, f32::max)
    })
}
pub(super) fn all() -> Vec<Site> {
    read().iter().map(|b| b.site).collect()
}

pub(super) struct Addition(Vec<Entry>);
impl Addition {
    pub fn prepare(incoming: &[Site], eye: Vec3) -> Result<Self, &'static str> {
        let mut staged = read().clone();
        let old = staged.len();
        for &s in incoming {
            let b = placement::check(s, &staged)?;
            if b.blocks(eye, 1.62) {
                return Err("Step outside the stonework");
            }
            staged.push(b);
        }
        Ok(Self(staged.split_off(old)))
    }
    pub fn commit(self) {
        write().extend(self.0)
    }
}
pub(super) fn hit(c: Camera, range: f32) -> Option<Site> {
    read()
        .iter()
        .map(|b| b.site)
        .filter_map(|s| {
            let d = s.trace(c.eye, c.dir())?;
            if d > range || !placement::line_clear(c.eye, c.dir(), d) {
                return None;
            }
            Some((s, d))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|a| a.0)
}
pub(super) fn nearest_light(p: Vec3) -> Option<Vec3> {
    read()
        .iter()
        .filter(|b| b.site.k == 245)
        .filter_map(|b| b.site.lamp())
        .min_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p)))
}
pub(super) fn nearest(p: Vec3, k: usize, range: f32) -> Option<Site> {
    read()
        .iter()
        .map(|b| b.site)
        .filter(|b| b.k == k && p.distance_squared(b.p) <= range * range)
        .min_by(|a, b| a.p.distance_squared(p).total_cmp(&b.p.distance_squared(p)))
}
pub(super) fn toggle(site: Site, eye: Vec3) -> Result<bool, &'static str> {
    let mut list = write();
    let b = list
        .iter_mut()
        .find(|a| a.site == site)
        .ok_or("Aim at a fitted door or lamp")?;
    if !matches!(site.k, 240 | 245) {
        return Err("Choose a counterweight door or glowpot");
    }
    let mut next = site;
    next.open = !site.open;
    if site.k == 240 && !next.open && next.blocks(eye, walking::EYE) {
        return Err("Step out of the doorway");
    }
    b.site = next;
    Ok(next.open)
}
pub(super) fn save() -> Value {
    Value::Array(
        read()
            .iter()
            .map(|b| {
                let s = b.site;
                json!([s.k, s.p.to_array().map(f32::to_bits), s.rot, s.open])
            })
            .collect(),
    )
}
pub(super) fn load(v: &Value) {
    let mut list = Vec::new();
    for row in v.as_array().into_iter().flatten().take(LIMIT) {
        let Ok((k, bits, rot, open)) =
            serde_json::from_value::<(usize, [u32; 3], u8, bool)>(row.clone())
        else {
            continue;
        };
        let s = Site {
            k,
            p: Vec3::from_array(bits.map(f32::from_bits)),
            rot,
            open,
        };
        if s.valid() && !list.iter().any(|b: &Entry| s.overlaps(b.site)) {
            list.push(placement::contacts(s, &list))
        }
    }
    *write() = list;
}
