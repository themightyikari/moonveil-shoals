//! Sculpt the island shelf and mine individual shore outcrops. The baked triangle order
//! and horizontal collision bins stay fixed, even on a tile seam. All height
//! readers use the same signed millimetre deltas. The render thread writes
//! only changed vertex runs and their one-ring normal neighbours.
use super::*;
use crate::island::Vertex;
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{
        atomic::{AtomicBool, AtomicI32, AtomicU64, AtomicU8, Ordering::Relaxed},
        Mutex,
    },
};

pub const RADIUS: f32 = 1.85;
pub const REACH: f32 = 8.;
const MAX_FILL: i32 = 2100;
const MAX_CUT: i32 = 8000;
pub(in crate::island) const CUT_METRES: f32 = MAX_CUT as f32 * 0.001;
pub(in crate::island) const FILL_METRES: f32 = MAX_FILL as f32 * 0.001;
const FLOOR: f32 = -7.5;
const PER_STONE: u64 = 495000; // cubic centimetres per unit
const INNER: f32 = 0.60;
const CHANGE: f32 = 0.21;
const LIMIT: f32 = 252.;
#[derive(Clone, Copy, Debug)]
pub enum Tool {
    Dig,
    Pick,
    Raise,
    Level(f32),
}

// Coastal shingle and cliff talus consist of individually closed meshes.
// Reduce their height without moving their horizontal projection out of
// its collision bins. The last strike empties the range in CPU and GPU.
pub(super) struct Block {
    pub(super) first_face: u32,
    pub(super) last_face: u32,
    vertices: std::ops::Range<u32>,
    foot: f32,
    hits: u8,
}
impl Block {
    fn position(&self, p: Vec3, hits: u8) -> Vec3 {
        if hits >= self.hits {
            return Vec3::new(0., -1500., 0.);
        }
        p.with_y(lerp(p.y, self.foot, 0.62 * hits as f32 / self.hits as f32))
    }
}
impl Field {
    pub(super) fn quarry_block(&mut self, first: u32, center: Vec3, radii: Vec3) {
        if center.x.abs().max(center.z.abs()) >= LIMIT - 2.
            || center.y > 104.
            || self
                .necropolis
                .iter()
                .any(|site| site.guard_radius(center, radii.max_element() * 1.6))
        {
            return;
        }
        let count = self
            .t
            .iter()
            .rev()
            .take_while(|v| v.iter().all(|&i| i >= first))
            .count();
        if count == 0 {
            return;
        }
        let last = self.t.len() as u32;
        self.quarry.push(Block {
            first_face: last - count as u32,
            last_face: last,
            vertices: first..self.v.len() as u32,
            foot: center.y - radii.y * 0.59,
            hits: ((radii.x * radii.y * radii.z).cbrt() * 4.3)
                .ceil()
                .clamp(2., 7.) as u8,
        });
    }
    fn block_at(&self, face: u32) -> Option<usize> {
        let index = self.quarry.partition_point(|q| q.last_face <= face);
        self.quarry
            .get(index)
            .filter(|v| face >= v.first_face)
            .map(|_| index)
    }
    fn tapped_block(&self, p: Vec3) -> Option<usize> {
        for j in bin(p.z - 0.002)..=bin(p.z + 0.002) {
            for i in bin(p.x - 0.002)..=bin(p.x + 0.002) {
                for &face in &self.bins[j * N + i] {
                    if face < self.rock_start {
                        continue;
                    }
                    let Some(index) = self.block_at(face) else {
                        continue;
                    };
                    let [a, b, c] = self.xyz(face);
                    if p.distance_squared(super::nearest(p, a, b, c)) < 0.002 * 0.002 {
                        return Some(index);
                    }
                }
            }
        }
        None
    }
}
struct Wash {
    hit: Vec3,
    angle: f32,
    birth: Option<f32>,
}
// Surface disturbance follows the descent into the adjacent pit. Time is
// measured in game seconds so pausing also suspends the plume.
pub fn wash(t: f32) -> [f32; 4] {
    let Some(Mask(s)) = mask() else {
        return [0.; 4];
    };
    let mut j = s.live().journal.lock().unwrap_or_else(|e| e.into_inner());
    let Some(w) = &mut j.wash else { return [0.; 4] };
    let age = t - *w.birth.get_or_insert(t);
    if !(0.0..2.6).contains(&age) {
        j.wash = None;
        return [0.; 4];
    }
    [w.hit.x, w.hit.z, w.angle, age + 0.001]
}
fn flood(s: &Field, p: Vec3) -> Wash {
    let mut from = Vec3::ZERO;
    for k in 0..12 {
        let a = TAU * (k as f32) / 12.;
        let n = vec3(a.cos(), 0., a.sin());
        let q = p + n * 1.82;
        let h = s.sample(q.x, q.z, s.ground_end);
        from += n * (0.15 - h).clamp(0., 1.6);
    }
    let angle = if from.length_squared() > 0.16 {
        (-from.z).atan2(-from.x)
    } else {
        0.
    };
    Wash {
        hit: p,
        angle,
        birth: None,
    }
}
#[derive(Default)]
struct Journal {
    wash: Option<Wash>,
    mining: BTreeMap<usize, u8>,
    dirty_blocks: BTreeSet<usize>,
    quarried: BTreeMap<u32, i32>,
    residue: u64,
    changes: BTreeMap<u32, i32>,
    dirty: BTreeSet<u32>,
}
// A shelf of about 600k vertices needs under 2.5 MiB and no allocation on
// the original unedited generation path. Never block geometry workers on
// the journal while querying terrain, even if a save is underway.
pub(super) struct Live {
    hits: Box<[AtomicU8]>,
    any_mining: AtomicBool,
    delta: Box<[AtomicI32]>,
    touched: Box<[AtomicBool]>,
    journal: Mutex<Journal>,
    revision: AtomicU64,
}
impl Live {
    pub(super) fn mined(&self, s: &Field, face: u32, ids: [u32; 3]) -> Option<[Vec3; 3]> {
        if !self.any_mining.load(Relaxed) {
            return None;
        }
        let ix = s.block_at(face)?;
        let hits = self.hits[ix].load(Relaxed);
        if hits == 0 {
            return None;
        }
        Some(ids.map(|v| s.quarry[ix].position(s.v[v as usize].p, hits)))
    }
    fn mine(&self, j: &mut Journal, index: usize, hits: u8) {
        if self.hits[index].swap(hits, Relaxed) == hits {
            return;
        }
        if hits > 0 {
            j.mining.insert(index, hits);
            self.any_mining.store(true, Relaxed);
        } else {
            j.mining.remove(&index);
        }
        j.dirty_blocks.insert(index);
        self.revision.fetch_add(1, Relaxed);
    }

    pub(super) fn point(&self, s: &Field, id: u32) -> Vec3 {
        let mut p = s.v[id as usize].p;
        p.y += self.delta[id as usize].load(Relaxed) as f32 * 0.001;
        p
    }
    fn commit(&self, s: &Field, j: &mut Journal, id: u32, mm: i32) {
        if self.delta[id as usize].swap(mm, Relaxed) == mm {
            return;
        }
        self.revision.fetch_add(1, Relaxed);
        if mm == 0 {
            j.changes.remove(&id);
        } else {
            j.changes.insert(id, mm);
        }
        let p = s.v[id as usize].p;
        let k = bin(p.z) * N + bin(p.x);
        for &i in &s.bins[k] {
            if i >= s.ground_end {
                break;
            }
            let face = s.t[i as usize];
            if !face.contains(&id) {
                continue;
            }
            j.dirty.extend(face);
            // Include bins beyond the vertex's own cell whenever a triangle
            // spans one. Top bounds are conservative after restoring a cut.
            let [a, b, c] = face.map(|ix| s.v[ix as usize].p);
            let lo = a.min(b).min(c);
            let hi = a.max(b).max(c);
            for z in bin(lo.z)..=bin(hi.z) {
                for x in bin(lo.x)..=bin(hi.x) {
                    self.touched[z * N + x].store(true, Relaxed);
                }
            }
        }
    }
}
impl Field {
    fn live(&self) -> &Live {
        self.edits.get_or_init(|| {
            // Save validation identifies a generated world by its original
            // terrain digest. Player changes must never change that identity.
            self.digest.get_or_init(|| self.digest());
            Live {
                hits: (0..self.quarry.len()).map(|_| AtomicU8::new(0)).collect(),
                any_mining: AtomicBool::new(false),
                delta: (0..self.shelf_vertices)
                    .map(|_| AtomicI32::new(0))
                    .collect(),
                touched: (0..self.bins.len())
                    .map(|_| AtomicBool::new(false))
                    .collect(),
                journal: Mutex::default(),
                revision: AtomicU64::new(0),
            }
        })
    }
    pub(super) fn current_top(&self, k: usize) -> f32 {
        if self.edits.get().is_some_and(|m| m.touched[k].load(Relaxed)) {
            self.tops[k] + FILL_METRES
        } else {
            self.tops[k]
        }
    }
    fn minimum(&self, id: u32) -> Option<i32> {
        let p = self.v[id as usize].p;
        if p.x.abs().max(p.z.abs()) >= LIMIT
            || p.y < -5.
            || p.y > 104.
            || self
                .necropolis
                .iter()
                .any(|site| site.guard_radius(p, 0.75))
        {
            return None;
        }
        let mut lowest = (-MAX_CUT).max(((FLOOR - p.y) * 1000.).ceil() as i32);
        if let Some(roof) = self.intersection(p.x, p.z, self.ground_end, u32::MAX, 1.) {
            // Match the original 2.8 m protected buffer on the way in.
            // Deeper cuts must still leave a solid ceiling over passages.
            if roof > p.y - 2.8 {
                return None;
            }
            let margin = ((p.y - roof - 0.37) * 1000.).floor() as i32;
            lowest = lowest.max(-margin.max(2800));
        }
        Some(lowest)
    }
    #[cfg(test)]
    fn modifiable(&self, id: u32) -> bool {
        self.minimum(id).is_some()
    }
}
pub fn nearby_ground(p: Vec3) -> Vec3 {
    p.with_y(super::floor(p.x, p.z))
}

// Exact ray/triangle hit, including boulders and cave roofs as blockers.
// Use both faces so a swimmer cannot aim at soil through a wall.
fn ray(eye: Vec3, dir: Vec3, [a, b, c]: [Vec3; 3]) -> Option<f32> {
    let ab = b - a;
    let ac = c - a;
    let v = dir.cross(ac);
    let det = ab.dot(v);
    if det.abs() < 1e-7 {
        return None;
    }
    let d = eye - a;
    let u = d.dot(v) / det;
    let q = d.cross(ab);
    let w = dir.dot(q) / det;
    if u < -0.00001 || w < -0.00001 || u + w > 1.00001 {
        return None;
    }
    let t = ac.dot(q) / det;
    (t > 0.015 && t <= REACH).then_some(t)
}
pub fn target(eye: Vec3, dir: Vec3) -> Option<Vec3> {
    aim(eye, dir).ok()
}
pub fn aim(eye: Vec3, dir: Vec3) -> Result<Vec3, &'static str> {
    trace(eye, dir, false)
}
pub fn pick_target(eye: Vec3, dir: Vec3) -> Result<Vec3, &'static str> {
    trace(eye, dir, true)
}
/// First visible physical surface, including non-diggable cave floors.
/// A planner must aim below the vault rather than at the highest elevation.
pub(in crate::island) fn first_surface(eye: Vec3, dir: Vec3) -> Option<Vec3> {
    let dir = dir.try_normalize()?;
    if !eye.is_finite() {
        return None;
    }
    if eye.x.abs().max(eye.z.abs()) + REACH >= 256. {
        // Streamed terrain need not have triangles in the resident bins.
        let mut prev = 0.;
        for i in 1..=48 {
            let mut t = i as f32 * (REACH / 48.);
            let p = eye + dir * t;
            if super::walking_height(p) >= p.y {
                for _ in 0..7 {
                    let mid = (prev + t) * 0.5;
                    let q = eye + dir * mid;
                    if super::walking_height(q) >= q.y {
                        t = mid;
                    } else {
                        prev = mid;
                    }
                }
                return Some(eye + dir * t);
            }
            prev = t;
        }
        return None;
    }
    let s = field();
    closest_face(&s, eye, dir).map(|(t, _)| eye + dir * t)
}
fn closest_face(s: &Field, eye: Vec3, dir: Vec3) -> Option<(f32, u32)> {
    let end = eye + dir * REACH;
    let lo = eye.min(end);
    let hi = eye.max(end);
    let mut nearest = REACH + 0.01;
    let mut picked = None;
    for j in bin(lo.z)..=bin(hi.z) {
        for i in bin(lo.x)..=bin(hi.x) {
            for &id in &s.bins[j * N + i] {
                if let Some(t) = ray(eye, dir, s.xyz(id)) {
                    if t < nearest {
                        nearest = t;
                        picked = Some(id)
                    }
                }
            }
        }
    }
    picked.map(|face| (nearest, face))
}
fn trace(eye: Vec3, dir: Vec3, pick: bool) -> Result<Vec3, &'static str> {
    let miss = if pick {
        "Aim at weathered rock or exposed bedrock"
    } else {
        "Aim down at exposed soil within 8 m"
    };
    let dir = dir.try_normalize().ok_or(miss)?;
    if !eye.is_finite() || !dir.is_finite() {
        return Err(miss);
    }
    let s = field();
    let (nearest, face) = closest_face(&s, eye, dir).ok_or(miss)?;
    let p = eye + dir * nearest;
    if p.x.abs().max(p.z.abs()) >= LIMIT || p.y < FLOOR - 0.01 {
        return Err(miss);
    }
    if face >= s.ground_end {
        if s.block_at(face).is_some() {
            return if pick {
                Ok(p)
            } else {
                Err("Use a pickaxe on this boulder")
            };
        }
        return Err("Solid cliff, cave or masonry");
    }
    if pick && !can_pick(&s, p, face) {
        return Err("Remove the soil first with the shovel");
    }
    Ok(p)
}
// Rock faces begin at the surface. The softer shelf has a mantle that
// thins toward the uplands and stays deep enough to flood at the shore.
fn soil(v: &Point) -> i32 {
    if v.mat >= 0.89 && v.mat <= 1.1 && v.n.y < 0.85 {
        return 0;
    }
    (4900. - 1700. * ramp(4., 20., v.p.y)).round() as i32
}
fn can_pick(s: &Field, p: Vec3, face: u32) -> bool {
    let ids = s.t[face as usize];
    let closest = ids
        .into_iter()
        .min_by(|&a, &b| {
            let d = |i: u32| (s.v[i as usize].p - p).with_y(0.).length_squared();
            d(a).total_cmp(&d(b))
        })
        .unwrap() as usize;
    let mm = s.edits.get().map_or(0, |l| l.delta[closest].load(Relaxed));
    mm <= -soil(&s.v[closest])
}
// The sparse map stores the deepest cut ever made. Refilling a quarry
// cannot mint additional stone. Weight by the projected triangle area
// so high and low resolution parts of the shelf yield the same volume.
fn chipped(s: &Field, j: &mut Journal, id: u32, base: i32, mm: i32, next: i32) -> u64 {
    let limit = base
        .min(mm)
        .min(j.quarried.get(&id).copied().unwrap_or(base));
    if next >= limit {
        return 0;
    }
    j.quarried.insert(id, next);
    let p = s.v[id as usize].p;
    let mut area = 0.;
    for &face in &s.bins[bin(p.z) * N + bin(p.x)] {
        if face >= s.ground_end {
            break;
        }
        let f = s.t[face as usize];
        if f.contains(&id) {
            let [a, b, c] = f.map(|i| s.v[i as usize].p);
            area += (b - a).cross(c - a).y.abs() / 6.;
        }
    }
    ((limit - next) as f32 * area * 1000.).round() as u64
}
fn brush(p: Vec3, hit: Vec3, mm: i32, tool: Tool) -> i32 {
    let dist = (p - hit).with_y(0.).length();
    if dist >= RADIUS {
        return mm;
    }
    let strength = 1. - ramp(INNER, RADIUS, dist);
    let d = match tool {
        Tool::Dig => -0.255,
        Tool::Pick => -0.225,
        Tool::Raise => CHANGE,
        Tool::Level(h) => (h - p.y - mm as f32 * 0.001).clamp(-CHANGE, CHANGE),
    };
    (mm + (d * strength * 1000.).round() as i32).clamp(-MAX_CUT, MAX_FILL)
}
pub fn apply(hit: Vec3, tool: Tool) -> Result<usize, &'static str> {
    if !hit.is_finite()
        || hit.x.abs().max(hit.z.abs()) >= LIMIT
        || hit.y < FLOOR - 0.01
        || matches!(tool, Tool::Level(h) if !h.is_finite())
    {
        return Err("Aim at island ground");
    }
    let s = field();
    let pick = matches!(tool, Tool::Pick);
    if pick {
        if let Some(ix) = s.tapped_block(hit) {
            let live = s.live();
            let mut j = live.journal.lock().unwrap_or_else(|e| e.into_inner());
            let n = live.hits[ix].load(Relaxed);
            let total = s.quarry[ix].hits;
            if n >= total {
                return Err("Rock depleted");
            }
            live.mine(&mut j, ix, n + 1);
            return Ok(if n + 1 == total { 2 } else { 1 });
        }
    }
    let (height, face) = s
        .hit(hit.x, hit.z, 0, s.ground_end, 1.)
        .ok_or("Aim at island ground")?;
    if (hit.y - height).abs() > 0.45 {
        return Err("Aim at the exposed ground");
    }
    let rock = can_pick(&s, hit, face);
    if pick && !rock {
        return Err("Remove the soil first with the shovel");
    }
    if matches!(tool, Tool::Dig) && rock {
        return Err("Use a pickaxe on bedrock");
    }
    let mut ids = BTreeSet::new();
    for j in bin(hit.z - RADIUS)..=bin(hit.z + RADIUS) {
        for i in bin(hit.x - RADIUS)..=bin(hit.x + RADIUS) {
            for &face in &s.bins[j * N + i] {
                if face >= s.ground_end {
                    break;
                }
                ids.extend(s.t[face as usize]);
            }
        }
    }
    let live = s.live();
    let mut journal = live.journal.lock().unwrap_or_else(|e| e.into_inner());
    let mut changed = 0;
    let mut blocked = false;
    let mut flooded = false;
    let mut ore = 0u64;
    for id in ids {
        let v = &s.v[id as usize];
        let p = v.p;
        let mm = live.delta[id as usize].load(Relaxed);
        let mut next = brush(p, hit, mm, tool);
        if next == mm {
            continue;
        }
        let base = -soil(v);
        if pick {
            if mm > base {
                continue;
            }
        } else {
            // Raising and levelling can refill a cut but never deepen
            // existing quarried terrain or dig through unmined rock.
            next = next.max(base.min(mm));
        }
        if next == mm {
            continue;
        }
        let Some(lowest) = s.minimum(id) else {
            blocked = true;
            continue;
        };
        next = next.max(lowest.min(mm));
        if next == mm {
            continue;
        }
        if pick {
            ore += chipped(&s, &mut journal, id, base, mm, next)
        }
        let before = p.y + mm as f32 * 0.001;
        let after = p.y + next as f32 * 0.001;
        flooded |= after < before && after < 0.15 && before > -0.44 && before - after > 0.012;
        live.commit(&s, &mut journal, id, next);
        changed += 1;
    }
    if flooded {
        journal.wash = Some(flood(&s, hit))
    }
    if changed > 0 {
        if pick {
            ore += journal.residue;
            journal.residue = ore % PER_STONE;
            Ok((ore / PER_STONE) as usize)
        } else {
            Ok(changed)
        }
    } else if blocked {
        Err("Rock, cave or protected ruins")
    } else {
        Err(match tool {
            Tool::Pick => "Cannot mine any deeper",
            Tool::Dig => "Reached bedrock. Switch to the pickaxe",
            Tool::Raise => "Fill limit reached",
            Tool::Level(_) => "Level or at soil limit",
        })
    }
}

// A cheap broad phase for the grass pass. Check exact displaced soil only
// within affected bins. Plants rooted on a separate ledge are left intact.
pub struct Mask(Arc<Field>);
pub fn mask() -> Option<Mask> {
    let s = WORLD.read().unwrap_or_else(|e| e.into_inner()).clone()?;
    s.edits.get()?;
    Some(Mask(s))
}
impl Mask {
    pub fn revision(&self) -> u64 {
        self.0.edits.get().unwrap().revision.load(Relaxed)
    }
    pub fn contains(&self, p: Vec3) -> bool {
        let s = &self.0;
        let live = s.edits.get().unwrap();
        let k = bin(p.z) * N + bin(p.x);
        if !live.touched[k].load(Relaxed) {
            return false;
        }
        let Some((h, id)) = s.hit(p.x, p.z, 0, s.ground_end, 1.) else {
            return false;
        };
        let face = s.t[id as usize];
        let [a, b, c] = face.map(|i| s.v[i as usize].p);
        let n = (b - a).cross(c - a);
        if n.y.abs() < 1e-7 {
            return false;
        }
        let base = a.y - ((p.x - a.x) * n.x + (p.z - a.z) * n.z) / n.y;
        (h - base).abs() > 0.016 && (p.y - base).abs().min((p.y - h).abs()) < 0.28
    }
}

fn packet(s: &Field, live: &Live, id: u32, scratch: &mut Mesh) -> Vertex {
    let i = id as usize;
    let v = &s.v[i];
    scratch.vtx.clear();
    super::shelf_vertex(scratch, s, i, v);
    let mut out = scratch.vtx[0];
    let p = live.point(s, id);
    out.p = p.into();
    // Include both orientations of the grid diagonal. Normalising each
    // triangle before averaging matches Field::face on unedited ground.
    let mut n = Vec3::ZERO;
    for &t in &s.bins[bin(p.z) * N + bin(p.x)] {
        if t >= s.ground_end {
            break;
        }
        if !s.t[t as usize].contains(&id) {
            continue;
        }
        let [a, b, c] = s.xyz(t);
        n += (b - a).cross(c - a).normalize_or_zero();
    }
    out.n = n.try_normalize().unwrap_or(v.n).into();
    let exposed = ramp(0.005, 0.16, (p.y - v.p.y).abs());
    if exposed > 0. {
        // Expose compact soil, then the same scan-based shoreline material
        // as the natural beach. Colour alone cannot opt into the strand
        // shader: its tag also enables wet packing, shell grit and glints.
        let mm = live.delta[i].load(Relaxed);
        let gravel = noise(p.x, p.z, 1.16, 205);
        let cover = (1. - ramp(0.25, 1.68, p.y + 0.145 * gravel)) * ramp(-2.9, -0.84, p.y);
        let depth = (v.p.y - p.y).max(0.);
        let seam = 0.91 + 0.17 * noise(p.x, p.z, 3.7, 623);
        let quartz = ramp(seam, seam + 1.46, depth);
        let bedrock = mm <= -soil(v);
        let sand = cover.max(quartz * 0.83) * (1. - ramp(1.8, 4.3, p.y));
        let dirt = vec3(0.55, 0.36, 0.24).lerp(vec3(0.71, 0.52, 0.31), quartz);
        let pigment = if bedrock {
            stone(p) * 0.79
        } else {
            dirt.lerp(vec3(0.91, 0.77, 0.54), sand)
        };
        let weight = if bedrock { 0. } else { sand * exposed };
        out.col = Vec3::from(out.col)
            .lerp(pigment * (0.95 + 0.11 * gravel), exposed)
            .into();
        out.mat = lerp(out.mat, if bedrock { ROCK } else { 0.14 }, exposed);
        out.motion = [
            0.16 + 0.18 * gravel,
            -19. - 8. * weight,
            0.018,
            0.13 + 0.54 * ramp(-0.1, 1.42, p.y),
        ];
    }
    out
}
pub fn drain() -> Vec<(u32, Vec<Vertex>)> {
    let mut uploads: Vec<(u32, Vec<Vertex>)> = Vec::new();
    let Some(Mask(s)) = mask() else {
        return uploads;
    };
    let live = s.edits.get().unwrap();
    let mut journal = live.journal.lock().unwrap_or_else(|e| e.into_inner());
    if journal.dirty.is_empty() && journal.dirty_blocks.is_empty() {
        return uploads;
    }
    let mut scratch = Mesh::default();
    for id in std::mem::take(&mut journal.dirty) {
        let v = packet(&s, live, id, &mut scratch);
        if let Some((start, row)) = uploads.last_mut() {
            if id == *start + row.len() as u32 {
                row.push(v);
                continue;
            }
        }
        uploads.push((id, vec![v]));
    }
    for ix in std::mem::take(&mut journal.dirty_blocks) {
        let q = &s.quarry[ix];
        let n = live.hits[ix].load(Relaxed);
        let mut row = Vec::with_capacity(q.vertices.len());
        for id in q.vertices.clone() {
            let i = id as usize;
            let p = &s.v[i];
            scratch.vtx.clear();
            super::shelf_vertex(&mut scratch, &s, i, p);
            let mut v = scratch.vtx[0];
            v.p = q.position(p.p, n).into();
            if n > 0 && n < q.hits {
                let scale = 1. - 0.62 * n as f32 / q.hits as f32;
                v.n = (p.n * vec3(1., 1. / scale, 1.)).normalize_or_zero().into();
                let chip = ramp(0.62, 0.97, noise(p.p.x, p.p.z, 0.19, 233) + 0.56);
                v.col = p.color.lerp(vec3(0.77, 0.66, 0.54), chip * 0.56).into();
            }
            row.push(v)
        }
        uploads.push((q.vertices.start, row));
    }
    uploads
}

pub fn save() -> Value {
    let Some(Mask(s)) = mask() else {
        return Value::Null;
    };
    let live = s.live();
    let j = live.journal.lock().unwrap_or_else(|e| e.into_inner());
    if j.changes.is_empty() && j.quarried.is_empty() && j.mining.is_empty() {
        return Value::Null;
    }
    let changes: Vec<_> = j.changes.iter().collect();
    let quarried: Vec<_> = j.quarried.iter().collect();
    let mining: Vec<_> = j.mining.iter().collect();
    let mut data = json!({"version":1,"seed":s.geo.seed,"generator":s.geo.generator,"relief":s.geo.relief,"changes":changes});
    if !mining.is_empty() {
        data["mining"] = json!(mining)
    }
    if !quarried.is_empty() {
        data["quarried"] = json!(quarried);
        data["chips"] = json!(j.residue)
    }
    data
}
pub fn load(v: &Value) {
    let s = field();
    let valid = v["version"] == 1
        && v["seed"].as_u64() == Some(s.geo.seed)
        && v["generator"] == s.geo.generator
        && v["relief"] == s.geo.relief;
    let changes = v["changes"]
        .as_array()
        .filter(|vs| valid && vs.len() <= s.shelf_vertices);
    if changes.is_none() && s.edits.get().is_none() {
        return;
    }
    let live = s.live();
    let mut j = live.journal.lock().unwrap_or_else(|e| e.into_inner());
    j.wash = None;
    j.residue = 0;
    j.quarried.clear();
    for (i, _) in std::mem::take(&mut j.mining) {
        live.mine(&mut j, i, 0)
    }
    live.any_mining.store(false, Relaxed);
    for (id, _) in std::mem::take(&mut j.changes) {
        live.commit(&s, &mut j, id, 0)
    }
    let Some(changes) = changes else { return };
    if let Some(mining) = v["mining"]
        .as_array()
        .filter(|vs| vs.len() <= s.quarry.len())
    {
        for b in mining {
            let (Some(i), Some(n)) = (b[0].as_u64(), b[1].as_u64()) else {
                continue;
            };
            if i < s.quarry.len() as u64 && n <= s.quarry[i as usize].hits as u64 {
                live.mine(&mut j, i as usize, n as u8)
            }
        }
    }
    if let Some(quarried) = v["quarried"]
        .as_array()
        .filter(|vs| vs.len() <= s.shelf_vertices)
    {
        for item in quarried {
            let (Some(id), Some(mm)) = (item[0].as_u64(), item[1].as_i64()) else {
                continue;
            };
            if id < s.shelf_vertices as u64 && (-i64::from(MAX_CUT)..0).contains(&mm) {
                j.quarried.insert(id as u32, mm as i32);
            }
        }
        j.residue = v["chips"].as_u64().unwrap_or(0).min(PER_STONE - 1)
    }
    for item in changes {
        let (Some(id), Some(mm)) = (item[0].as_u64(), item[1].as_i64()) else {
            continue;
        };
        if id < s.shelf_vertices as u64
            && (-i64::from(MAX_CUT)..=i64::from(MAX_FILL)).contains(&mm)
            && s.minimum(id as u32)
                .is_some_and(|bound| mm >= i64::from(bound.min(-2800)))
        {
            live.commit(&s, &mut j, id as u32, mm as i32);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::island::world;
    #[test]
    fn strokes_and_rays_have_finite_reach() {
        let p = vec3(1., 8., 1.);
        let [a, b, c] = [vec3(0., 8., 0.), vec3(0., 8., 3.), vec3(3., 8., 0.)];
        assert_eq!(ray(p + Vec3::Y * 2., -Vec3::Y, [a, b, c]), Some(2.));
        assert_eq!(ray(p + Vec3::Y * 9., -Vec3::Y, [a, b, c]), None);
        assert_eq!(brush(p, p, 0, Tool::Dig), -255);
        assert_eq!(brush(p, p, -4900, Tool::Pick), -5125);
        assert_eq!(brush(p, p, -MAX_CUT, Tool::Dig), -MAX_CUT);
        assert_eq!(brush(p, p, MAX_FILL, Tool::Raise), MAX_FILL);
        assert_eq!(brush(p, p, 0, Tool::Level(8.08)), 80);
        assert_eq!(brush(p, p, 80, Tool::Level(8.08)), 80);
        assert_eq!(brush(p + Vec3::X * (RADIUS + 0.01), p, 40, Tool::Dig), 40);
    }

    #[test]
    fn coastal_sediment_and_exposed_rock_are_distinct() {
        let mut point = Point {
            p: vec3(0., 2., 0.),
            n: Vec3::Y,
            color: Vec3::ONE,
            mat: GRASS,
            ao: 1.,
        };
        assert!(point.p.y - 0.001 * (soil(&point) as f32) < -1.36);
        point.p.y = 20.;
        assert_eq!(soil(&point), 3200);
        point.mat = ROCK;
        point.n = Vec3::X;
        assert_eq!(soil(&point), 0);
    }

    fn moat(f: &Field, id: u32, p: Vec3) {
        load(&Value::Null);
        let mut at = p;
        let mut wet = false;
        assert!(pick_target(p + Vec3::Y * 1.62, -Vec3::Y).is_err());
        // Work down through damp sand and keep cutting beyond swimming depth.
        for _ in 0..24 {
            if apply(at, Tool::Dig).is_err() {
                break;
            }
            at = nearby_ground(p);
            if !wet && at.y < 0. {
                let rows = drain();
                let v = rows
                    .iter()
                    .find_map(|(start, row)| row.get(id.checked_sub(*start)? as usize))
                    .expect("updated beach packet");
                assert!(v.motion[1] < -25., "sand {:?}", v.motion);
                assert!(wash(1.)[3] > 0.);
                assert_eq!(wash(4.), [0.; 4]);
                wet = true;
            }
        }
        assert!(wet && at.y < -1.36);
        assert!((p.y - at.y - 4.9).abs() < 0.003);
        assert!(apply(at, Tool::Dig).is_err());
        // A swimmer can point a pick at the now exposed stratum.
        let rock = pick_target(at + Vec3::Y * 1.2, -Vec3::Y).unwrap();
        let _ = apply(rock, Tool::Pick).unwrap();
        let mined = nearby_ground(p);
        assert!(mined.y < at.y - 0.22);
        let state = save();
        assert!(state["quarried"].as_array().is_some_and(|v| !v.is_empty()));
        load(&Value::Null);
        assert!(nearby_ground(p).distance(p) < 0.001);
        load(&state);
        assert_eq!(state, save());
        assert_eq!(nearby_ground(p), mined);
        let mut j = f.live().journal.lock().unwrap_or_else(|e| e.into_inner());
        assert_eq!(
            chipped(f, &mut j, id, -4900, -4900, -5125),
            0,
            "refilled rock should never pay twice"
        );
    }

    fn boulder(f: &Field) {
        load(&Value::Null);
        drain();
        let (face, q) = f
            .quarry
            .iter()
            .find_map(|q| {
                (q.first_face..q.last_face)
                    .find(|&i| {
                        let [a, b, c] = f.xyz(i);
                        (b - a).cross(c - a).length_squared() > 0.00001 && a.y > -5.
                    })
                    .map(|i| (i, q))
            })
            .expect("a loose boulder on the island");
        let original = f.xyz(face);
        let mut reward = 0;
        for _ in 0..q.hits {
            let [a, b, c] = f.xyz(face);
            let p = (a + b + c) / 3.;
            reward += apply(p, Tool::Pick).unwrap();
        }
        assert_eq!(reward, q.hits as usize + 1);
        assert!(f.xyz(face).iter().all(|p| p.y < -1200.));
        assert!(drain().iter().any(|(i, row)| *i == q.vertices.start
            && row.len() == q.vertices.len()
            && row.iter().all(|v| v.p[1] < -1200.)));
        let depleted = save();
        load(&Value::Null);
        assert_eq!(f.xyz(face), original);
        load(&depleted);
        assert_eq!(save(), depleted);
        assert!(f.xyz(face).iter().all(|p| p.y < -1200.));
    }

    #[test]
    #[ignore = "changes the game's shared active world; run in isolation"]
    fn three_shores_restore_edited_contact_and_uploads() {
        let old = world::active();
        let mut prior = Value::Null;
        for seed in [405, 2036, 693417] {
            world::activate(world::Spec {
                seed,
                ..world::DEFAULT
            });
            load(&prior);
            assert_eq!(save(), Value::Null);
            let f = field();
            let (id, sample) = f.v[..f.shelf_vertices]
                .iter()
                .enumerate()
                .find(|(i, v)| {
                    (0.5..2.3).contains(&v.p.y)
                        && v.n.y > 0.94
                        && f.modifiable(*i as u32)
                        && f.minimum(*i as u32).is_some_and(|m| m <= -5800)
                        // Exclude points underneath overhangs and next to
                        // cliff faces where a ray fits but a player cannot.
                        && [1.62,1.365].iter().all(|&lift|{
                            let eye=v.p+Vec3::Y*lift;
                            let ok=f.safe(eye);
                            if !ok {eprintln!("Seed {seed}, rock within standing clearance at {eye:?} before digging");}
                            ok
                        })
                        && target(v.p + Vec3::Y * 2., -Vec3::Y)
                            .is_some_and(|q| q.distance(v.p) < 0.001)
                })
                .expect("diggable shore");
            let p = sample.p;
            let old_digest = super::super::digest();
            let n = apply(p, Tool::Dig).unwrap();
            assert!(n > 2);
            let cut = nearby_ground(p);
            assert!((cut.y - p.y + 0.255).abs() < 0.001);
            assert!(mask().unwrap().contains(p));
            assert!((super::super::walking_height(p + Vec3::Y * 1.6) - cut.y).abs() < 0.001);
            assert!((super::super::height(p.x, p.z) - cut.y).abs() < 0.001);
            assert!(
                super::super::safe(cut + Vec3::Y * 1.62),
                "Seed {seed} eye blocked at {cut:?} after digging"
            );
            assert!(!super::super::safe(cut));
            let rows = drain();
            assert!(rows.iter().any(|(start, row)| id >= *start as usize
                && id < *start as usize + row.len()
                && Vec3::from(row[id - *start as usize].p).distance(cut) < 0.001));
            assert!(rows
                .iter()
                .flat_map(|(_, row)| row)
                .all(|v| Vec3::from(v.n).is_normalized()));
            assert!(drain().is_empty());
            assert_eq!(old_digest, super::super::digest());
            let bytes = serde_json::to_vec(&save()).unwrap();
            load(&Value::Null);
            assert!(nearby_ground(p).distance(p) < 0.001);
            assert!(!mask().unwrap().contains(p));
            prior = serde_json::from_slice(&bytes).unwrap();
            for _ in 0..2 {
                load(&prior);
                assert_eq!(save(), prior);
                assert_eq!(nearby_ground(p), cut);
            }
            apply(cut, Tool::Raise).unwrap();
            let raised = nearby_ground(p);
            assert!((raised.y - cut.y - 0.21).abs() < 0.001);
            apply(raised, Tool::Level(p.y)).unwrap();
            assert!(nearby_ground(p).distance(p) < 0.001);
            eprintln!(
                "Seed {seed} at {p:?}: {n} shelf vertices, {} GPU rows, {} bytes",
                rows.len(),
                bytes.len()
            );
            moat(&f, id as u32, p);
            boulder(&f);
        }
        load(&Value::Null);
        world::activate(old);
    }
}
