//! Short-range shore construction. State owns only authored pieces. Meshes,
//! collision contacts and exposed steps are all derived from this same list.
use super::{terrain, vec3, world, Mesh, Vec3};
use serde_json::{json, Value};
use std::sync::RwLock;
#[cfg(test)]
mod tests;
mod timber;
// Settlement ids 0..5 are stable. An open gate cannot be bought directly.
pub(super) const NAMES: [&str; 31] = [
    "Pier",
    "Floor",
    "Window",
    "Doorway",
    "Thatch",
    "Remove",
    "Plank wall",
    "Half wall",
    "Railing",
    "Palisade",
    "Wide arch",
    "Trellis",
    "Gable wall",
    "Timber frame",
    "Cross brace",
    "High roof",
    "Lean-to",
    "Pergola",
    "Table",
    "Bench",
    "Cot",
    "Sea chest",
    "Workbench",
    "Stool",
    "Steps",
    "Ramp",
    "Gate",
    "Louvers",
    "Post",
    "Crossbeam",
    "Open gate",
];
pub(super) const COST: [u32; 31] = [
    3, 3, 2, 2, 4, 0, 2, 1, 1, 3, 2, 2, 3, 2, 1, 5, 3, 3, 3, 2, 4, 2, 4, 1, 2, 2, 3, 2, 1, 1, 3,
];
const PIER: usize = 0;
const FLOOR: usize = 1;
const WALL: usize = 2;
const DOOR: usize = 3;
const ROOF: usize = 4;
const REMOVE: usize = 5;
const HALF: f32 = 1.60;
const SPAN: f32 = HALF * 2.;
const CORNER: f32 = 1.32;
const HIGH: f32 = 2.50;
const RANGE: f32 = 8.;
const CAP: usize = 768;
const SIDES: [Vec3; 4] = [Vec3::Z, Vec3::X, Vec3::NEG_Z, Vec3::NEG_X];
const POSTS: [Vec3; 4] = [
    Vec3::new(-CORNER, 0., -CORNER),
    Vec3::new(CORNER, 0., -CORNER),
    Vec3::new(CORNER, 0., CORNER),
    Vec3::new(-CORNER, 0., CORNER),
];
static SITE: RwLock<Vec<Piece>> = RwLock::new(Vec::new());

// Evaluate an empty plot with the exact same placement rules as the player.
// This is a dry run. No test structure is committed to the island.
pub(super) fn shore_fit(eye: Vec3, dir: Vec3, sea: Vec3) -> Option<f32> {
    let floor = plan(&[], eye, dir, FLOOR, 0, 24).ok()?;
    if floor.issue.is_some() {
        return None;
    }
    let center = floor.b.p;
    let origin = center + Vec3::Y * 1.62;
    let first = plan(
        &[floor.b],
        origin,
        center + sea * SPAN - origin,
        PIER,
        0,
        24,
    )
    .ok()?;
    if first.issue.is_some() || (first.b.p - center).dot(sea) < SPAN - 0.02 {
        return None;
    }
    let second = plan(
        &[floor.b, first.b],
        origin,
        center + sea * (SPAN * 2.) - origin,
        PIER,
        0,
        24,
    )
    .ok()?;
    if second.issue.is_some() || (second.b.p - center).dot(sea) < SPAN * 2. - 0.02 {
        return None;
    }
    let depth = terrain::floor(second.b.p.x, second.b.p.z);
    if depth >= -0.1 {
        return None;
    }
    let rise = (eye.y - origin.y).abs();
    if rise > 1.0 {
        return None;
    }
    Some(rise * 4. + (depth + 2.).abs().min(4.) * 0.4 + center.y.abs() * 0.25)
}
// A stored tile provides a stable return point even if the ground has changed.
pub(super) fn landing() -> Option<(Vec3, Vec3)> {
    let site = pieces();
    let base = site
        .iter()
        .rev()
        .find(|b| b.kind == FLOOR)
        .or_else(|| site.iter().rev().find(|b| b.tile()))?;
    let out = site
        .iter()
        .find(|b| b.kind == DOOR && b.shares(base.p))
        .map(|b| b.side())
        .or_else(|| {
            site.iter()
                .find(|b| {
                    b.kind == PIER && (base.p - b.p).length() < SPAN + 0.01 && !b.shares(base.p)
                })
                .map(|b| (b.p - base.p).normalize())
        })
        .unwrap_or_else(|| base.side());
    // A table or bed may now occupy the centre of the original landing.
    for b in std::iter::once(base).chain(site.iter().filter(|p| p.tile())) {
        for u in [
            Vec3::ZERO,
            out,
            -out,
            Vec3::Y.cross(out),
            -Vec3::Y.cross(out),
        ] {
            let eye = b.p + Vec3::Y * 1.62 + u * 1.02;
            if !site.iter().any(|piece| piece.obstructs(eye, 1.62)) {
                return Some((eye, out));
            }
        }
    }
    None
}

fn pieces() -> std::sync::RwLockReadGuard<'static, Vec<Piece>> {
    SITE.read().unwrap_or_else(|e| e.into_inner())
}
#[derive(Clone, Copy, Debug)]
struct Piece {
    kind: usize,
    // Always the centre of the supporting tile. A wall's side is its rotation.
    p: Vec3,
    r: u8,
    // Distance down to the bed at each corner, independent of the mesh LOD.
    legs: [f32; 4],
    // Only loose furniture moves inside its supporting tile.
    offset: Vec3,
}
impl Piece {
    fn tile(self) -> bool {
        self.kind <= FLOOR
    }
    fn wall(self) -> bool {
        matches!(self.kind, WALL | DOOR | 6..=14 |24..=30)
    }
    fn roof(self) -> bool {
        matches!(self.kind, ROOF | 15..=17)
    }
    fn stair(self) -> bool {
        matches!(self.kind, 24 | 25)
    }
    fn fit(self) -> Option<Vec3> {
        Some(match self.kind {
            18 => vec3(0.91, 0.8, 0.46),
            19 => vec3(0.92, 0.51, 0.24),
            20 => vec3(1.06, 0.66, 0.53),
            21 => vec3(0.64, 0.67, 0.37),
            22 => vec3(1.06, 1.35, 0.52),
            23 => vec3(0.26, 0.49, 0.26),
            _ => return None,
        })
    }
    fn edge_limits(self) -> (f32, f32, f32) {
        match self.kind {
            7 => (HALF, 0., 1.24),
            8 => (HALF, 0., 0.99),
            9 => (HALF, 0., 2.),
            12 => (HALF, 0., HIGH + 0.80),
            28 => (0.105, 0., HIGH),
            29 => (HALF, HIGH - 0.18, HIGH),
            _ => (HALF, 0., HIGH),
        }
    }
    fn opening(self) -> f32 {
        match self.kind {
            DOOR => 0.72,
            10 => 1.08,
            13 => 1.36,
            30 => 1.12,
            _ => 0.,
        }
    }
    fn side(self) -> Vec3 {
        SIDES[self.r as usize]
    }
    fn right(self) -> Vec3 {
        Vec3::Y.cross(self.side())
    }
    fn edge(self) -> Vec3 {
        self.p + self.side() * HALF
    }
    fn shares(self, q: Vec3) -> bool {
        (self.p - q).abs().max_element() < 0.015
    }
    fn xy(self, q: Vec3) -> f32 {
        (q - self.p).with_y(0.).abs().max_element()
    }
    fn local(self, q: Vec3) -> Vec3 {
        let d = q - self.p - self.offset;
        vec3(d.dot(self.right()), d.y, d.dot(self.side()))
    }
    fn extents(self) -> Option<Vec3> {
        self.fit()
            .map(|e| self.right().abs() * e.x + self.side().abs() * e.z)
    }
    fn position(self, target: Vec3) -> Vec3 {
        let Some(e) = self.extents() else {
            return Vec3::ZERO;
        };
        let limit = (Vec3::splat(1.245) - e).with_y(0.);
        (target * 8.)
            .round()
            .clamp(-(limit * 8.).floor(), (limit * 8.).floor())
            / 8.
    }
    fn blocks_gate(self, gate: Self) -> bool {
        if !matches!(gate.kind, 26 | 30) {
            return false;
        }
        let Some(extent) = self.extents() else {
            return false;
        };
        if !self.shares(gate.p) {
            return false;
        }
        let q = gate.local(self.p + self.offset).abs();
        let inset = self.offset.dot(gate.side());
        inset + gate.side().abs().dot(extent) > 0.32 && q.x + gate.right().abs().dot(extent) > 0.91
    }
    fn conflicts(self, b: Self) -> bool {
        if self.tile() && b.tile() {
            return self.xy(b.p) < SPAN - 0.012;
        }
        if self.wall() && b.wall() {
            return self.edge().distance_squared(b.edge()) < 0.01;
        }
        if self.tile() && b.stair() {
            return self.shares(b.p + b.side() * SPAN);
        }
        if b.tile() && self.stair() {
            return b.shares(self.p + self.side() * SPAN);
        }
        if let (Some(u), Some(v)) = (self.extents(), b.extents()) {
            let gap = (self.offset - b.offset).abs() - u - v;
            return self.shares(b.p) && gap.x < 0.055 && gap.z < 0.055;
        }
        self.blocks_gate(b) || b.blocks_gate(self) || self.roof() && b.roof() && self.shares(b.p)
    }
    fn obstructs(self, eye: Vec3, body: f32) -> bool {
        if self.xy(eye) > HALF + 0.3 {
            return false;
        }
        let top = eye.y + 0.13 - self.p.y;
        let feet = eye.y - body - self.p.y;
        if self.tile() {
            if feet >= -0.025 {
                return false;
            }
            if top > -0.15 && feet < -0.08 && self.xy(eye) < HALF + 0.02 {
                return true;
            }
            return POSTS.iter().enumerate().any(|(i, post)| {
                top > -self.legs[i]
                    && ((eye - self.p).with_y(0.) - *post).length_squared() < 0.29 * 0.29
            });
        }
        if top < 0. {
            return false;
        }
        let d = self.local(eye);
        if let Some(e) = self.fit() {
            return feet < e.y && d.x.abs() < e.x + 0.19 && d.z.abs() < e.z + 0.19;
        }
        if self.stair() {
            return false;
        }
        if self.wall() {
            let (w, bottom, h) = self.edge_limits();
            return feet < h
                && top > bottom
                && (d.z - (HALF - 0.08)).abs() < 0.30
                && d.x.abs() < w + 0.15
                && (self.opening() == 0. || d.x.abs() > self.opening() - 0.25 || top > 2.13);
        }
        let ceiling = HIGH - 0.1
            + match self.kind {
                15 => (HALF - d.x.abs()) * 0.95,
                16 => (d.x + HALF) * 0.29,
                17 => 0.,
                _ => (HALF - d.x.abs()) * 0.52,
            };
        let post = d.x.abs() > 1.165 && d.z.abs() > 1.165 && d.x.abs() < 1.71 && d.z.abs() < 1.71;
        feet < ceiling + 0.26 && (post || top > ceiling)
    }
}
pub(super) fn save() -> Value {
    encode(&pieces())
}
fn encode(list: &[Piece]) -> Value {
    Value::Array(
        list.iter()
            .map(|b| {
                json!([
                    b.kind,
                    b.p.to_array().map(f32::to_bits),
                    b.r,
                    b.legs.map(f32::to_bits),
                    b.offset.to_array().map(f32::to_bits)
                ])
            })
            .collect(),
    )
}
fn parse(v: &Value) -> Option<Piece> {
    let kind = usize::try_from(v.get(0)?.as_u64()?).ok()?;
    let p = Vec3::from_array(
        serde_json::from_value::<[u32; 3]>(v.get(1)?.clone())
            .ok()?
            .map(f32::from_bits),
    );
    let r = u8::try_from(v.get(2)?.as_u64()?).ok()?;
    let legs = serde_json::from_value::<[u32; 4]>(v.get(3)?.clone())
        .ok()?
        .map(f32::from_bits);
    let offset = if let Some(v) = v.get(4) {
        Vec3::from_array(
            serde_json::from_value::<[u32; 3]>(v.clone())
                .ok()?
                .map(f32::from_bits),
        )
    } else {
        Vec3::ZERO
    };
    let b = Piece {
        kind,
        p,
        r,
        legs,
        offset,
    };
    (kind < NAMES.len()
        && kind != REMOVE
        && r < 4
        && p.is_finite()
        && offset.is_finite()
        && offset == b.position(offset)
        && p.y >= 0.
        && p.y < 109.
        && p.x.abs().max(p.z.abs()) <= world::bound()
        && legs.iter().all(|y| (0.0..=16.01).contains(y)))
    .then_some(b)
}
fn restore(v: &Value) -> Vec<Piece> {
    let mut out = Vec::<Piece>::new();
    for piece in v
        .as_array()
        .into_iter()
        .flatten()
        .take(CAP)
        .filter_map(parse)
    {
        if piece.tile() || out.iter().any(|b| b.tile() && b.shares(piece.p)) {
            if !out.iter().any(|b| b.conflicts(piece)) {
                out.push(piece)
            }
        }
    }
    out
}
pub(super) fn load(v: &Value) {
    let next = restore(v);
    *SITE.write().unwrap_or_else(|e| e.into_inner()) = next;
}
pub(super) fn len() -> usize {
    pieces().len()
}
pub(super) fn protects(p: Vec3, radius: f32) -> bool {
    pieces().iter().any(|b| {
        b.tile()
            && b.xy(p) < HALF + radius + 0.15
            && POSTS.iter().enumerate().any(|(i, post)| {
                let soil = b.p + *post - Vec3::Y * b.legs[i];
                (p.y - soil.y).abs() < radius + 2. && (soil - p).with_y(0.).length() < radius + 0.22
            })
    })
}
pub(super) fn room(eye: Vec3) -> bool {
    !pieces().iter().any(|b| b.obstructs(eye, 1.62))
}
pub(super) fn swimmable(eye: Vec3) -> bool {
    !pieces().iter().any(|b| b.obstructs(eye, 0.22))
}
pub(super) fn board(eye: Vec3, jump: bool) -> Option<f32> {
    pieces()
        .iter()
        .find(|b| {
            b.tile() && b.xy(eye) < HALF + 0.30 && (b.p.y - eye.y) <= if jump { 1.37 } else { 0.5 }
        })
        .map(|b| b.p.y)
}
fn stair_count(tile: Piece, dir: Vec3) -> usize {
    let mut length = 0f32;
    for (i, post) in POSTS.iter().enumerate() {
        if post.dot(dir) > 0. {
            length = length.max(tile.legs[i])
        }
    }
    if length < 0.205 || length > 1.12 {
        0
    } else {
        ((length / 0.18).ceil() as usize - 1).min(5)
    }
}
fn exposed(site: &[Piece], tile: Piece, dir: Vec3) -> bool {
    !site.iter().any(|b| {
        b.tile() && b.shares(tile.p + dir * SPAN)
            || b.wall() && b.opening() == 0. && b.shares(tile.p) && b.side() == dir
    })
}
fn standing(site: &[Piece], eye: Vec3, mut bed: f32) -> f32 {
    let foot = eye.y - 1.62;
    for &b in site {
        if b.stair() {
            let q = b.local(eye);
            let z = q.z - HALF;
            if (0.0..=1.92).contains(&z) && q.x.abs() < 0.84 && foot > b.p.y - 2. {
                let u = z / 0.24;
                let y = b.p.y - 0.17 * if b.kind == 24 { u.ceil() } else { u };
                if y - foot < 0.52 {
                    bed = bed.max(y)
                }
            }
        }
        if !b.tile() || b.p.y <= bed || b.xy(eye) > HALF + 1.4 || eye.y < b.p.y - 0.02 {
            continue;
        }
        if b.xy(eye) <= HALF + 0.02 {
            if b.p.y - foot < 1.4 {
                bed = bed.max(b.p.y);
            }
        } else if b.kind == FLOOR {
            let d = eye - b.p;
            for side in SIDES {
                let run = d.dot(side) - HALF;
                if run <= 0. || d.dot(Vec3::Y.cross(side)).abs() > 0.73 {
                    continue;
                }
                let i = (run / 0.27).ceil() as usize;
                if i <= stair_count(b, side) && exposed(site, b, side) {
                    bed = bed.max(b.p.y - i as f32 * 0.18)
                }
            }
        }
    }
    bed
}
pub(super) fn support(eye: Vec3, bed: f32) -> f32 {
    standing(&pieces(), eye, bed)
}

fn ray_box(eye: Vec3, dir: Vec3, centre: Vec3, half: Vec3) -> Option<f32> {
    let mut low = 0f32;
    let mut high = RANGE;
    let off = centre - eye;
    for k in 0..3 {
        if dir[k].abs() < 1e-6 {
            if off[k].abs() > half[k] {
                return None;
            }
            continue;
        }
        let a = (off[k] - half[k]) / dir[k];
        let b = (off[k] + half[k]) / dir[k];
        low = low.max(a.min(b));
        high = high.min(a.max(b));
    }
    (high >= low).then_some(low)
}
fn ray_hit(b: Piece, eye: Vec3, dir: Vec3) -> Option<f32> {
    if b.tile() {
        return ray_box(eye, dir, b.p - Vec3::Y * 0.09, vec3(HALF, 0.095, HALF));
    }
    let q = b.local(eye);
    let ray = vec3(b.right().dot(dir), dir.y, b.side().dot(dir));
    if let Some(e) = b.fit() {
        return ray_box(q, ray, Vec3::Y * e.y * 0.5, e.with_y(e.y * 0.5));
    }
    if b.stair() {
        return (0..8)
            .filter_map(|i| {
                ray_box(
                    q,
                    ray,
                    vec3(0., -0.17 * (i as f32 + 1.), HALF + 0.12 + 0.24 * i as f32),
                    vec3(0.84, 0.13, 0.13),
                )
            })
            .min_by(f32::total_cmp);
    }
    if b.wall() {
        let (w, lo, h) = b.edge_limits();
        let gap = b.opening();
        if gap == 0. {
            return ray_box(
                q,
                ray,
                vec3(0., (h + lo) * 0.5, HALF - 0.08),
                vec3(w, (h - lo) * 0.5, 0.12),
            );
        }
        let x = (HALF + gap) * 0.5;
        [(-x, HALF - x, 0.), (x, HALF - x, 0.), (0., gap, 2.13)]
            .into_iter()
            .filter_map(|(x, w, y)| {
                ray_box(
                    q,
                    ray,
                    vec3(x, (HIGH + y) * 0.5, HALF - 0.08),
                    vec3(w, (HIGH - y) * 0.5, 0.1),
                )
            })
            .min_by(f32::total_cmp)
    } else {
        if b.kind == 17 {
            return ray_box(q, ray, vec3(0., HIGH, 0.), vec3(1.73, 0.17, 1.73));
        }
        if b.kind == 16 {
            let proj = |v: Vec3| vec3(v.x + 0.29 * v.y, v.y - v.x * 0.29, v.z);
            return ray_box(
                proj(q - Vec3::Y * (HIGH + 0.51)),
                proj(ray),
                Vec3::ZERO,
                vec3(1.94, 0.14, 1.74),
            );
        }
        let slope_y = if b.kind == 15 { 0.95 } else { 0.52 };
        [-1., 1.]
            .into_iter()
            .filter_map(|s| {
                let slope = Vec3::new(s, -slope_y, 0.).normalize();
                let norm = vec3(slope_y * s, 1., 0.).normalize();
                let project = |v: Vec3| vec3(v.dot(slope), v.dot(norm), v.z);
                ray_box(
                    project(q - vec3(s * 0.83, HIGH + slope_y * 0.87, 0.)),
                    project(ray),
                    Vec3::ZERO,
                    vec3(1.24, 0.2, 1.7),
                )
            })
            .min_by(f32::total_cmp)
    }
}

fn ground_target(eye: Vec3, dir: Vec3) -> Vec3 {
    let mut prev = 0.;
    let mut hit = 8.;
    for i in 1..=24 {
        let t = i as f32 / 3.;
        let p = eye + dir * t;
        if terrain::height(p.x, p.z).max(0.) >= p.y {
            hit = t;
            for _ in 0..4 {
                let mid = (prev + hit) * 0.5;
                let p = eye + dir * mid;
                if terrain::height(p.x, p.z).max(0.) >= p.y {
                    hit = mid
                } else {
                    prev = mid
                }
            }
            break;
        }
        prev = t;
    }
    // At swimming height the crosshair reaches the water almost immediately.
    // Give the player room to put down a first deck without intersecting it.
    if eye.y < 1. && hit < 2.25 {
        eye + dir.with_y(0.).normalize_or(Vec3::NEG_Z) * 2.65
    } else {
        eye + dir * hit
    }
}
fn aim_deck(eye: Vec3, dir: Vec3, tile: Piece) -> Vec3 {
    let h = tile.p.y - eye.y;
    let t = if dir.y.abs() > 0.01 && h * dir.y > 0. {
        (h / dir.y).min(RANGE)
    } else {
        ((tile.p - eye).dot(dir) + 0.7).clamp(0., RANGE)
    };
    (eye + dir * t).with_y(tile.p.y)
}
fn edge_towards(q: Vec3) -> u8 {
    if q.x.abs() > q.z.abs() {
        if q.x > 0. {
            1
        } else {
            3
        }
    } else if q.z > 0. {
        0
    } else {
        2
    }
}
fn adjacent(site: &[Piece], eye: Vec3, dir: Vec3, target: Vec3) -> Option<Vec3> {
    let mut best = None;
    let mut nearest = f32::INFINITY;
    for &tile in site {
        if !tile.tile() || tile.xy(eye) > RANGE + HALF {
            continue;
        }
        let q = aim_deck(eye, dir, tile);
        if tile.xy(q) > SPAN + HALF && tile.xy(target) > SPAN + HALF {
            continue;
        }
        let handle = if tile.xy(q) <= SPAN + HALF { q } else { target };
        for side in SIDES {
            let pos = tile.p + side * SPAN;
            let score = (pos - handle).with_y(0.).length_squared();
            if score < nearest && (pos - eye).length() <= RANGE + 0.25 && (pos - eye).dot(dir) > 0.2
            {
                nearest = score;
                best = Some(pos);
            }
        }
    }
    best
}

struct Plan {
    b: Piece,
    remove: Option<usize>,
    issue: Option<&'static str>,
}
impl Plan {
    fn rejected(b: Piece, issue: &'static str) -> Self {
        Self {
            b,
            remove: None,
            issue: Some(issue),
        }
    }
    fn message(&self) -> &'static str {
        self.issue.unwrap_or(match self.b.kind {
            _ if self.remove.is_some() => "Remove and recover timber",
            PIER => "Set pilings and decking",
            FLOOR => "Lay a floor with steps",
            DOOR => "Place an open doorway",
            WALL => "Fit a timber wall",
            _ if self.b.wall() => "Fit to this edge",
            _ if self.b.roof() => "Cover this tile",
            _ => "Furnish this tile",
        })
    }
}
fn plan(
    site: &[Piece],
    eye: Vec3,
    dir: Vec3,
    item: usize,
    rotation: u8,
    timber: u32,
) -> Result<Plan, &'static str> {
    layout(site, eye, dir, item, rotation, timber, 0)
}
// Snap 0 follows the sight line, 1..4 pin an edge, 5 is independent placement.
fn layout(
    site: &[Piece],
    eye: Vec3,
    dir: Vec3,
    item: usize,
    rotation: u8,
    timber: u32,
    snap_mode: u8,
) -> Result<Plan, &'static str> {
    if !eye.is_finite() || !dir.is_finite() || dir.length_squared() < 0.01 || item >= 30 {
        return Err("Choose a piece");
    }
    let dir = dir.normalize();
    if item == REMOVE {
        let (_, ix) = site
            .iter()
            .enumerate()
            .filter_map(|(ix, b)| ray_hit(*b, eye, dir).map(|t| (t, ix)))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .ok_or("Aim at a built piece")?;
        let b = site[ix];
        if b.tile() && site.iter().any(|v| !v.tile() && v.shares(b.p)) {
            return Ok(Plan::rejected(b, "Remove the fittings on this tile first"));
        }
        return Ok(Plan {
            b,
            remove: Some(ix),
            issue: None,
        });
    }
    let mut b = Piece {
        p: Vec3::ZERO,
        r: rotation % 4,
        kind: item,
        legs: [0.; 4],
        offset: Vec3::ZERO,
    };
    if b.tile() {
        let target = ground_target(eye, dir);
        let snap = match snap_mode {
            1..=4 => site
                .iter()
                .filter(|v| v.tile() && v.xy(target) < SPAN + HALF)
                .min_by(|a, b| a.xy(target).total_cmp(&b.xy(target)))
                .map(|v| v.p + SIDES[snap_mode as usize - 1] * SPAN),
            5 => None,
            _ => adjacent(site, eye, dir, target),
        };
        b.p = snap.unwrap_or_else(|| (target * 8.).round() / 8.);
        if b.p.x.abs().max(b.p.z.abs()) + HALF > world::bound() {
            return Err("Outside the island boundary");
        }
        if b.p.distance(eye) > RANGE + 0.4 && snap.is_none() {
            return Err("Aim closer");
        }
        let mut hi = f32::NEG_INFINITY;
        let mut low = f32::INFINITY;
        // Probe both the centre and outer faces so a plank cannot cut the bank.
        for i in -2..=2 {
            for j in -2..=2 {
                let x = b.p.x + i as f32 * 0.79;
                let z = b.p.z + j as f32 * 0.79;
                let y = terrain::height(x, z);
                hi = hi.max(y);
                low = low.min(y);
            }
        }
        for (i, offset) in POSTS.iter().enumerate() {
            let q = b.p + *offset;
            let y = terrain::height(q.x, q.z);
            b.legs[i] = y;
            hi = hi.max(y);
            low = low.min(y);
        }
        if snap.is_none() {
            b.p.y = (hi + 0.14).max(0.68)
        }
        for h in &mut b.legs {
            *h = (b.p.y - *h).clamp(0., 16.)
        }
        if !b.p.is_finite() || b.p.y > 108.0 {
            return Err("Ground is outside building range");
        }
        if eye.distance(b.p) > RANGE + 0.6 {
            return Err("Aim at nearby ground");
        }
        if hi > b.p.y + 0.015 {
            return Ok(Plan::rejected(b, "Lower the bank or level the ground"));
        }
        if b.p.y - low > if b.kind == PIER { 16. } else { 4.5 } {
            return Ok(Plan::rejected(b, "Too deep for these posts"));
        }
        if low < 0. && b.kind == FLOOR && snap.is_none() && hi < -0.7 {
            return Ok(Plan::rejected(b, "Start with a pier over deeper water"));
        }
        if b.xy(eye) < HALF + 0.20 && eye.y - b.p.y < 1.54 {
            return Ok(Plan::rejected(b, "Step clear of the deck"));
        }
        for i in -1..=1 {
            for j in -1..=1 {
                let q = b.p + vec3(i as f32 * 1.21, 0.54, j as f32 * 1.21);
                if !terrain::safe(q) || !super::clearance::swimmable(q, 0.16) {
                    return Ok(Plan::rejected(b, "Clear the site before building"));
                }
            }
        }
    } else {
        // Prefer the footprint actually crossed by the ray, with a little
        // tolerance around the edge so it can be selected from the water.
        let hit = site
            .iter()
            .filter(|p| p.tile() && p.p.distance(eye) < RANGE + 0.12)
            .filter_map(|p| {
                let aim = aim_deck(eye, dir, *p);
                let score = p.xy(aim);
                let ahead = (p.p - eye).dot(dir);
                if ahead < -0.2 && p.xy(eye) > HALF {
                    return None;
                }
                let actual = ray_hit(*p, eye, dir);
                if actual.is_none() && score > HALF + 0.94 {
                    return None;
                }
                Some((actual.unwrap_or(RANGE + score), *p, aim))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .ok_or("Aim at a floor or pier")?;
        b.p = hit.1.p;
        b.offset = b.position(hit.2 - b.p);
        if b.wall() {
            b.r = (if (1..=4).contains(&snap_mode) {
                snap_mode - 1
            } else {
                edge_towards(hit.2 - b.p)
            } + b.r)
                % 4;
        }
        if b.obstructs(eye, 1.62) {
            return Ok(Plan::rejected(
                b,
                if b.fit().is_some() {
                    "Aim farther from your feet"
                } else {
                    "Step clear of the frame"
                },
            ));
        }
    }
    if site.iter().any(|v| v.conflicts(b)) {
        return Ok(Plan::rejected(b, "Space already occupied"));
    }
    if site.len() >= CAP {
        return Ok(Plan::rejected(b, "Settlement limit reached"));
    }
    if timber < COST[item] {
        return Ok(Plan::rejected(b, "Chop a tree for more timber"));
    }
    Ok(Plan {
        b,
        remove: None,
        issue: None,
    })
}
pub(super) fn focus(eye: Vec3, dir: Vec3, item: usize, rotation: u8) -> Option<Vec3> {
    let p = plan(&pieces(), eye, dir, item, rotation, u32::MAX).ok()?;
    Some(if p.b.wall() { p.b.edge() } else { p.b.p })
}
pub(super) fn draw(m: &mut Mesh) {
    let site = pieces();
    for &b in site.iter() {
        timber::piece(m, b, &site)
    }
}
pub(super) fn preview(
    m: &mut Mesh,
    eye: Vec3,
    dir: Vec3,
    item: usize,
    rotation: u8,
    timber: u32,
    snap: u8,
    blocked:Option<&'static str>,
) -> &'static str {
    match layout(&pieces(), eye, dir, item, rotation, timber, snap) {
        Err(reason) => {
    if item!=REMOVE{
    let d=dir.with_y(0.).normalize_or(Vec3::NEG_Z);
    let pos=eye+d*3.5;
    let p=pos.with_y(terrain::rock_top(pos.x,pos.z).max(-0.1));
    let b=Piece{p,r:rotation%4,kind:item,legs:[p.y-0.3;4],offset:Vec3::ZERO};
    timber::piece(m,b,&[]);super::camp::color(m,false);
    }
    reason
    },
        Ok(p) => {
            if p.remove.is_some(){timber::outline(m,p.b,vec3(1.,0.54,0.04))}
            else{timber::piece(m,p.b,&pieces())}
            super::camp::color(m,p.issue.is_none()&&blocked.is_none()&&p.remove.is_none());
            blocked.unwrap_or(p.message())
        }
    }
}
fn commit(site: &mut Vec<Piece>, p: Plan, timber: &mut u32) -> Result<&'static str, &'static str> {
    if let Some(err) = p.issue {
        return Err(err);
    }
    let cost = COST[p.b.kind];
    if let Some(ix) = p.remove {
        site.remove(ix);
        *timber = timber.saturating_add(cost);
        return Ok("Timber recovered");
    }
    if *timber < cost {
        return Err("Need more timber");
    }
    *timber -= cost;
    site.push(p.b);
    Ok(match p.b.kind {
        PIER => "Pier built",
        FLOOR => "Floor built",
        WALL => "Wall built",
        DOOR => "Doorway built",
        _ if p.b.roof() => "Roof built",
        _ => "Piece fitted",
    })
}
pub(super) fn act(
    eye: Vec3,
    dir: Vec3,
    item: usize,
    rotation: u8,
    timber: &mut u32,
    snap: u8,
) -> Result<&'static str, &'static str> {
    // Validate the current aim on confirmation. Geometry queries may touch the
    // terrain system, so never hold a write lock while evaluating a site.
    let p = layout(&pieces(), eye, dir, item, rotation, *timber, snap)?;
    let mut list = SITE.write().unwrap_or_else(|e| e.into_inner());
    commit(&mut list, p, timber)
}

pub(super) fn footprints() -> Vec<Vec3> {
    pieces().iter().filter(|p| p.tile()).map(|p| p.p).collect()
}

pub(super) fn covered(tiles: &[Vec3], p: Vec3) -> bool {
    tiles
        .iter()
        .any(|t| (p.y - t.y).abs() < 1.9 && (p - *t).with_y(0.).abs().max_element() < HALF + 0.06)
}
pub(super) fn gate_in_reach(eye: Vec3, dir: Vec3) -> bool {
    pieces().iter().any(|b| {
        matches!(b.kind, 26 | 30)
            && ray_hit(Piece { kind: 26, ..*b }, eye, dir).is_some_and(|v| v < 4.)
    })
}
pub(super) fn gate(eye: Vec3, dir: Vec3) -> Option<&'static str> {
    let mut list = SITE.write().unwrap_or_else(|e| e.into_inner());
    let (i, _) = list
        .iter()
        .enumerate()
        .filter_map(|(i, b)| {
            let mut b = *b;
            if b.kind == 30 {
                b.kind = 26
            }
            ray_hit(b, eye, dir).filter(|d| *d < 4.).map(|d| (i, d))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))?;
    let b = &mut list[i];
    b.kind = match b.kind {
        26 => 30,
        30 => 26,
        _ => return None,
    };
    if b.obstructs(eye, 1.62) {
        b.kind = 30;
        return Some("Move out of the gate first");
    }
    Some(if b.kind == 30 {
        "Gate opened"
    } else {
        "Gate closed"
    })
}

pub(super) fn bench(p:Vec3)->bool {
    pieces().iter().any(|b|b.kind==22&&(b.p+b.offset+Vec3::Y*0.76).distance(p)<4.3)
}
pub(super) fn plot(p:Vec3,r:f32)->bool{
    pieces().iter().any(|b|b.tile()&&b.xy(p)<HALF+r&&(b.p.y-p.y).abs()<2.7)
}

pub(super) fn focus_snap(eye:Vec3,dir:Vec3,item:usize,rotation:u8,snap:u8)->Option<Vec3>{
    layout(&pieces(),eye,dir,item,rotation,u32::MAX,snap).ok().map(|p|p.b.p)
}

pub(super) fn deck(eye:Vec3,dir:Vec3)->Option<Vec3>{
 pieces().iter().filter(|v|v.tile()&&dir.y< -0.06).filter_map(|v|{
 let t=(v.p.y-eye.y)/dir.y;let q=eye+dir*t;
 ((0.1..6.5).contains(&t)&&v.xy(q)<HALF).then_some((t,q.with_y(v.p.y)))
 }).min_by(|a,b|a.0.total_cmp(&b.0)).map(|a|a.1)
}
pub(super) fn roof_at(p:Vec3)->bool{pieces().iter().any(|v|v.roof()&&v.kind!=17&&v.xy(p)<HALF&&(p.y-v.p.y).abs()<1.8)}
pub(super) fn occupied(p:Vec3,r:f32)->bool{
 pieces().iter().filter(|v|!v.tile()&&(v.p.y-p.y).abs()<1.6).any(|v|{
 if let Some(e)=v.extents(){let d=(v.p+v.offset-p).abs();return d.x<e.x+r&&d.z<e.z+r}
 if v.wall(){let d=v.edge()-p;return d.dot(v.side()).abs()<0.11+r&&d.dot(v.right()).abs()<HALF+r}
 false
 })
}
pub(super) fn utility(eye:Vec3,dir:Vec3)->Option<(usize,Vec3)>{
 pieces().iter().filter(|p|matches!(p.kind,20|21)).filter_map(|v|{
 let p=v.p+v.offset;let ray=p+Vec3::Y*0.42-eye;
 (ray.length()<4.3&&ray.dot(dir)>0.&&ray.cross(dir).length()<0.83).then_some((v.kind,p,ray.cross(dir).length()))
 }).min_by(|a,b|a.2.total_cmp(&b.2)).map(|a|(a.0,a.1))
}
pub(super) fn protected(site:&super::camp::Camp,eye:Vec3,dir:Vec3,item:usize,rotation:u8,snap:u8)->Option<&'static str>{
 let v=layout(&pieces(),eye,dir,item,rotation,u32::MAX,snap).ok()?.b;
 if item==REMOVE && v.kind==21 && site.full(super::camp::key(v.p+v.offset,38)){return Some("Empty the sea chest first")}
 if v.tile() && site.protected(v.p,1.58){return Some("Move the camp fittings first")}
 if let Some(e)=v.fit(){if site.protected(v.p+v.offset,e.x*0.72){return Some("Move the camp fittings first")}}
 None
}
