//! Collision data lives as long as its draw buffers. Terrain (including the
//! arch's floor and roof) is resolved analytically by terrain::resolve.
//! Here the fine, sparsely occupied layer is just for scenery and wildlife.
use super::{habitat, world, Mesh, Vertex};
use glam::{vec3, Vec3};
use std::collections::{BTreeMap, HashMap};
use std::sync::RwLock;

type Key = [i32; 3];
const BIN: f32 = 2.;
const CELL: f32 = 0.2;
// Half the voxel diagonal plus the covering radius of a triangulated
// surface sampled with edge lengths at most CELL.
const SHELL: f32 = 0.29;

#[derive(Default)]
struct Samples {
    indices: HashMap<Key, usize>,
    bricks: Vec<[u8; 512]>,
    motion: f32,
}

fn brick(k: Key) -> Key {
    k.map(|n| n >> 3)
}

fn offset([x, y, z]: Key) -> usize {
    (((x & 7) << 6) | ((y & 7) << 3) | (z & 7)) as usize
}

impl Samples {
    fn near(&self, p: Vec3, r: f32) -> impl Iterator<Item = Ball> + '_ {
        let reach = r + SHELL + self.motion;
        let a = key(p - reach, CELL);
        let b = if self.indices.is_empty() {
            [i32::MIN; 3]
        } else {
            key(p + reach, CELL)
        };
        region(brick(a), brick(b))
            .filter_map(move |k| self.indices.get(&k).map(|&i| (k, &self.bricks[i])))
            .flat_map(move |(k, values)| {
                let lo = std::array::from_fn(|i| a[i].max(k[i] * 8));
                let hi = std::array::from_fn(|i| b[i].min(k[i] * 8 + 7));
                region(lo, hi).filter_map(move |pos| {
                    let value = values[offset(pos)];
                    if value == 0 {
                        return None;
                    }
                    let [x, y, z] = pos;
                    let p = (vec3(x as f32, y as f32, z as f32) + 0.5) * CELL;
                    Some(Ball {
                        p,
                        r: SHELL + f32::from(value - 1) * 0.01,
                    })
                })
            })
    }
}

#[derive(Default)]
struct Bounds(Option<(Vec3, Vec3)>);

impl Bounds {
    fn include(&mut self, p: Vec3, r: f32) {
        let (lo, hi) = self.0.get_or_insert((p, p));
        *lo = lo.min(p - r);
        *hi = hi.max(p + r);
    }

    fn overlaps(&self, p: Vec3, r: f32) -> bool {
        self.0
            .is_some_and(|(lo, hi)| (p + r).cmpge(lo).all() && (p - r).cmple(hi).all())
    }
}

#[derive(Clone, Copy)]
struct Ball {
    p: Vec3,
    r: f32,
}

// Centre, viewing direction, size and species of a colony on a resident tile.
#[derive(Clone, Copy)]
pub(super) struct Jet {
    pub p: Vec3,
    pub flow: Vec3,
    pub height: f32,
    pub width: f32,
}
pub(super) type Feature = (Vec3, Vec3, f32, usize);
pub(super) type Forager = (Vec3, Vec3, f32, usize);
#[derive(Default)]
pub struct Tile {
    pub(super) fauna: Vec<Forager>,
    pub(super) features: Vec<Feature>,
    pub(super) jets: Vec<Jet>,
    bins: HashMap<Key, Vec<Ball>>,
    samples: Samples,
    bounds: Bounds,
    flexible: Option<Box<Tile>>,
}

fn key(p: Vec3, scale: f32) -> Key {
    (p / scale).floor().as_ivec3().to_array()
}

fn region(a: Key, b: Key) -> impl Iterator<Item = Key> {
    (a[0]..=b[0])
        .flat_map(move |x| (a[1]..=b[1]).flat_map(move |y| (a[2]..=b[2]).map(move |z| [x, y, z])))
}

impl Tile {
    // Extra detail meshes can supply their own movement envelopes without
    // voxelizing every triangle. Their lifetime follows this tile's buffers.
    pub fn add_blocks(&mut self, blocks: &[(Vec3, f32)]) {
        for &(p, radius) in blocks {
            self.add(p, radius);
        }
    }

    pub fn add_soft_blocks(&mut self, blocks: &[(Vec3, f32)]) {
        if !blocks.is_empty() {
            self.flexible
                .get_or_insert_with(Default::default)
                .add_blocks(blocks);
        }
    }
    pub fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.features.capacity() * std::mem::size_of::<Feature>()
            + self.jets.capacity() * std::mem::size_of::<Jet>()
            + self.fauna.capacity() * std::mem::size_of::<Forager>()
            + self.flexible.as_ref().map_or(0, |layer| layer.bytes())
            + self.samples.bricks.capacity() * 512
            + self.samples.indices.capacity() * (std::mem::size_of::<(Key, usize)>() + 1)
            + self.bins.capacity() * (std::mem::size_of::<(Key, Vec<Ball>)>() + 1)
            + self
                .bins
                .values()
                .map(|b| b.capacity() * std::mem::size_of::<Ball>())
                .sum::<usize>()
    }

    fn add(&mut self, p: Vec3, r: f32) {
        self.bounds.include(p, r);
        for bin in region(key(p - r, BIN), key(p + r, BIN)) {
            self.bins.entry(bin).or_default().push(Ball { p, r });
        }
    }

    fn contacts(&self, p: Vec3, r: f32) -> impl Iterator<Item = (f32, Vec3)> + '_ {
        region(key(p - r, BIN), key(p + r, BIN))
            .filter_map(|k| self.bins.get(&k))
            .flatten()
            .copied()
            .chain(self.samples.near(p, r))
            .filter_map(move |b| {
                let d = p - b.p;
                let reach = b.r + r;
                if d.length_squared() >= reach * reach {
                    return None;
                }
                let l = d.length();
                Some((reach - l, if l > 1e-6 { d / l } else { Vec3::Y }))
            })
    }

    pub(super) fn clear(&self, p: Vec3, r: f32) -> bool {
        self.passable(p, r) && self.flexible.as_ref().is_none_or(|f| f.passable(p, r))
    }

    pub(super) fn passable(&self, p: Vec3, r: f32) -> bool {
        !self.bounds.overlaps(p, r) || self.contacts(p, r).next().is_none()
    }

    // Reserve a continuous capsule by overlapping spheres whose intersection
    // disks have radius r even halfway between sample points.
    fn lane(&mut self, a: Vec3, b: Vec3, r: f32) {
        let n = a.distance(b).ceil().max(1.) as i32;
        let reach = r.hypot(0.5 * a.distance(b) / n as f32);
        for i in 0..=n {
            self.add(a.lerp(b, i as f32 / n as f32), reach);
        }
    }
}

// Upper bounds of the vertex displacement in shore.wgsl across all weather.
fn sway(v: &Vertex) -> f32 {
    match v.mat as u32 {
        4 if v.mat == 4.25 && v.motion[1] < 0. => -v.motion[1] * 0.39,
        5 => 0.24 * v.aux * v.aux,
        6 => 1.124 * v.motion[0].abs(),
        // Match the three ranges in vs_land. Reserve canopy motion only
        // where a tall stipe can actually reach it, keeping the windows
        // below each crown open to the passing schools.
        7 if v.motion[2] <= 0.5 => 0.33 * v.aux,
        7 if v.motion[3] > 0. => 0.35 * v.motion[3].min(1.) * (1.62 * v.aux).min(1.),
        7 => {
            let height = (v.p[1] + v.motion[2] - 1.).max(0.);
            let leaf = if v.motion[3] < 0. { 0.26 } else { 0. };
            (0.23 * height + leaf).min(0.72).min(4. * v.aux)
        }
        9 => v.motion[2].clamp(0., 0.49),
        _ => 0.,
    }
}

// Sparse samples account for coral branches protruding beyond stem blockers,
// flexible tips, and irregular rock faces. Preserve all authored solid volumes.
pub fn build(mesh: &Mesh) -> Tile {
    // Keep blade surfaces separate even within a voxel that also contains
    // stone. A swimmer can move through the former without tunnelling
    // through the latter. Wildlife and builders consult both layers.
    layers(mesh, &[])
}

fn layers(mesh:&Mesh, timber:&[bool])->Tile {
    let mut solid = layer(mesh, false, timber);
    let soft = layer(mesh, true, timber);
    if soft.bounds.0.is_some() {
        solid.flexible = Some(Box::new(soft));
    }
    solid
}
fn layer(mesh: &Mesh, flexible: bool, timber:&[bool]) -> Tile {
    let mut tile = Tile::default();
    if !flexible && !timber.is_empty() {
        tile.add_blocks(&super::logging::without_trees(&mesh.blocks));
    } else {
        tile.add_blocks(if flexible { &mesh.soft } else { &mesh.blocks });
    }
    // Use one byte per occupied brick cell. Zero is empty, the remaining
    // values encode the motion radius, rounded up to the next centimetre.
    let mut previous = ([i32::MIN; 3], 0);
    let samples = &mut tile.samples;
    let mut mark = |p: Vec3, s: f32| {
        let k = key(p, CELL);
        let b = brick(k);
        if previous.0 != b {
            let i = *samples.indices.entry(b).or_insert_with(|| {
                let i = samples.bricks.len();
                samples.bricks.push([0; 512]);
                i
            });
            previous = (b, i);
        }
        let v = &mut samples.bricks[previous.1][offset(k)];
        let extent = (s * 100.).ceil();
        *v = (*v).max((1. + extent) as u8);
        samples.motion = samples.motion.max(extent * 0.01);
    };
    for (id,v) in mesh.vtx.iter().enumerate() {
        if !timber.get(id).copied().unwrap_or(false) && v.mat >= 1.
            && v.mat < 10.
            && (v.mat == 7. || (v.mat == 5. && v.motion[3] == -7.)) == flexible
        {
            mark(Vec3::from(v.p), sway(v));
        }
    }
    // Coarse geometry can have triangles spanning several cells. Cover
    // their interiors too; thin coral is already densely tessellated.
    for t in mesh.idx.chunks_exact(3) {
        let a = &mesh.vtx[t[0] as usize];
        if timber.get(t[0] as usize).copied().unwrap_or(false) || !(1.0..10.0).contains(&a.mat)
            || (a.mat == 7. || (a.mat == 5. && a.motion[3] == -7.)) != flexible
        {
            continue;
        }
        let b = &mesh.vtx[t[1] as usize];
        let c = &mesh.vtx[t[2] as usize];
        let p = Vec3::from(a.p);
        let u = Vec3::from(b.p) - p;
        let v = Vec3::from(c.p) - p;
        let d = u
            .length_squared()
            .max(v.length_squared())
            .max((u - v).length_squared());
        if d <= CELL * CELL {
            continue;
        }
        let n = (d.sqrt() / CELL).ceil() as i32;
        let s = sway(a).max(sway(b)).max(sway(c));
        // Existing static corner samples need no second write. Animated
        // triangles still propagate their largest excursion to all corners.
        let u = u / n as f32;
        let v = v / n as f32;
        let skip = i32::from(s == 0.);
        for i in 0..=n - skip {
            let origin = p + u * (i as f32);
            let edge = if i == 0 { skip } else { 0 };
            for j in edge..=n - i - edge {
                mark(origin + v * (j as f32), s);
            }
        }
    }
    samples.bricks.shrink_to_fit();
    let padding = SHELL + samples.motion;
    for &[x, y, z] in samples.indices.keys() {
        let center = (vec3(x as f32, y as f32, z as f32) + 0.5) * (CELL * 8.);
        tile.bounds.include(center, CELL * 4. + padding);
    }
    tile
}

// Each animal orbits a fixed center in world space. Reserve its swept
// annulus, including tail flex and vertical bob, rather than the whole disk.
// Cameras may still follow schools and swim through the open center.
pub struct Orbit {
    center: Vec3,
    inner: f32,
    outer: f32,
    bottom: f32,
    top: f32,
}

impl Orbit {
    pub fn overlaps(&self, p: Vec3, r: f32) -> bool {
        if p.y + r < self.bottom || p.y - r > self.top {
            return false;
        }
        let q = p - self.center;
        let d = q.x * q.x + q.z * q.z;
        if d > (self.outer + r).powi(2) || d < (self.inner - r).max(0.).powi(2) {
            return false;
        }
        // The nearest point can lie on the top or bottom rim. Expanding
        // both axes by the full radius overestimates the volume there.
        let y = (self.bottom - p.y).max(p.y - self.top).max(0.);
        let radial = d.sqrt();
        let x = (self.inner - radial).max(radial - self.outer).max(0.);
        x * x + y * y <= r * r
    }
}

pub fn orbits(mesh: &Mesh) -> Vec<Orbit> {
    let mut paths = Vec::new();
    for body in mesh
        .vtx
        .chunk_by(|a, b| a.motion == b.motion && a.mat == b.mat)
    {
        if body[0].mat == 12. {
            // A jelly bell bobs in place. Bound the swept tendrils in
            // their own column using the two lateral wave amplitudes.
            let [_, _, lift, swing] = body[0].motion;
            let center = Vec3::from(body[0].p).with_y(0.);
            let mut path = Orbit {
                center,
                inner: 0.,
                outer: 0.,
                bottom: f32::INFINITY,
                top: f32::NEG_INFINITY,
            };
            for v in body {
                let p = Vec3::from(v.p);
                let side = 1.121 * (v.aux * swing).abs();
                path.outer = path.outer.max(p.with_y(0.).distance(center) + side);
                path.bottom = path.bottom.min(p.y - lift.abs());
                path.top = path.top.max(p.y + lift.abs());
            }
            paths.push(path);
            continue;
        }
        if body[0].mat != 10. {
            continue;
        }
        let [x, z, _, size] = body[0].motion;
        let len = size.abs();
        let bob = 0.18f32.min(len * 0.36);
        // Native bodies pitch with the swim vector and bank on turns.
        // Reserve space for the real fins, undulation and spine curvature
        // in addition to the resting proxy. Negative lengths are the ray
        // wings and orca flukes, whose stroke is primarily vertical.
        let native = !mesh.swimmers.is_empty();
        let mut path = Orbit {
            center: vec3(x, 0., z),
            inner: f32::INFINITY,
            outer: 0.,
            bottom: f32::INFINITY,
            top: f32::NEG_INFINITY,
        };
        for v in body {
            let [vx, y, vz] = v.p;
            let tail = v.aux * v.aux;
            let radial = ((vx - x).powi(2) + (vz - z).powi(2)).sqrt();
            let (side, lift) = match (native, size < 0.) {
                (true, false) => (0.084 + 0.26 * tail, 0.093 + 0.049 * tail),
                (true, true) => (0.066 + 0.058 * tail, 0.115 + 0.25 * tail),
                (false, false) => (0.006 + 0.14 * tail, 0.),
                (false, true) => (0., 0.006 + 0.14 * tail),
            };
            let side = side * len;
            let up = bob + lift * len;
            path.inner = path.inner.min(radial - side);
            path.outer = path.outer.max(radial + side);
            path.bottom = path.bottom.min(y - up);
            path.top = path.top.max(y + up);
        }
        paths.push(path);
    }
    paths
}

pub(super) fn routes(mut lane: impl FnMut(Vec3, Vec3)) {
    for i in 0..7 {
        let mut route = habitat::route(i);
        if let Some(p) = route.last() {
            route.push(vec3(p.x, 0.6, p.z));
        }
        for w in route.windows(2) {
            lane(w[0], w[1]);
        }
    }
    let bay = vec3(0., -2.5, 54.);
    for route in [
        &[
            bay,
            vec3(39., -2.5, 51.),
            vec3(39., -34., 51.),
            vec3(90., -34., 51.),
            vec3(90., 0.8, 51.),
        ][..],
        &[vec3(39., -2.5, 51.), vec3(90., -2.5, 51.)],
        &[vec3(52., 0.42, 38.), vec3(52., 0.42, -28.)],
        &[
            vec3(-76., 0.42, 54.),
            vec3(72., 0.42, 54.),
            vec3(72., 0.42, -65.),
            vec3(-76., 0.42, -64.),
            vec3(-76., 0.42, 54.),
        ],
        &[bay, vec3(-54., -2.5, 54.), vec3(-54., -3., 38.)],
    ] {
        for w in route.windows(2) {
            lane(w[0], w[1]);
        }
    }
    for x in [-30., 30.] {
        let end = vec3(x, -3., 84.);
        lane(vec3(0., -2.97, 54.), end);
        lane(end, vec3(x, 0.6, 84.));
    }
}

fn lanes() -> Tile {
    let mut paths = Tile::default();
    routes(|a, b| paths.lane(a, b, 1.));
    let spec = world::active();
    if spec.generator >= 6 {
        // A running jump has a longer reach than a standing plunge. Reserve
        // the swept volume below both quays before growing the wall layer.
        for m in super::atoll::islands(spec.seed) {
            for y in [-1.4, -3.65] {
                paths.lane(m.point(0., 2., y), m.point(0., 14., y), 1.6);
            }
            for side in [-1., 1.] {
                let y = if side > 0. { -1.6 } else { -4.9 };
                let axis = |u: f32| m.point(u, m.stream(u), y);
                for i in 9..62 {
                    paths.lane(axis(side * i as f32), axis(side * (i + 1) as f32), 0.82);
                }
            }
        }
    }
    paths
}

fn outer_lane(eye: Vec3, p: Vec3, r: f32) -> bool {
    let d = vec3(0., -0.89, -3.9);
    let t = ((p - eye).dot(d) / d.length_squared()).clamp(0., 1.);
    p.distance_squared(eye + d * t) < (1.3 + r).powi(2)
}

// A few surface-reaching kelp ribbons cross survey lines. Compress the
// crown smoothly below each approach, keeping the roots fixed. Use the
// same geometry for the rendered mesh, the fish and camera collision.
pub fn part_foliage(mesh: &mut Mesh) {
    if world::active().generator < 4 {
        return;
    }
    let mut paths = HashMap::<[i32; 2], Vec<(Vec3, Vec3)>>::new();
    let cell = |p: Vec3| {
        let [x, _, z] = key(p, 4.);
        [x, z]
    };
    routes(|a, b| {
        if a.y.min(b.y) < -5. || a.with_y(0.) == b.with_y(0.) {
            return;
        }
        let lo = cell(a.min(b) - 2.8);
        let hi = cell(a.max(b) + 2.8);
        for x in lo[0]..=hi[0] {
            for z in lo[1]..=hi[1] {
                let group = paths.entry([x, z]).or_default();
                if !group.contains(&(a, b)) {
                    group.push((a, b));
                }
            }
        }
    });
    for v in &mut mesh.vtx {
        if v.mat != 7. || v.p[1] < -8. {
            continue;
        }
        let p = Vec3::from(v.p);
        let Some(group) = paths.get(&cell(p)) else {
            continue;
        };
        let mut lower = 0f32;
        for &(a, b) in group {
            let d = (b - a).with_y(0.);
            let t = ((p - a).dot(d) / d.length_squared()).clamp(0., 1.);
            let q = a.lerp(b, t);
            let horizontal = (p - q).with_y(0.).length_squared();
            if horizontal > 7.84 {
                continue;
            }
            let ramp = ((7.84 - horizontal) / 6.4).min(1.);
            let y = (p.y - q.y.min(-0.35) + 2.6 - 0.35 * horizontal).max(0.);
            let drop = y * y / (y + 1.36);
            lower = lower.max(drop * ramp * ramp * (3. - 2. * ramp));
        }
        v.p[1] -= lower;
    }
}

struct Resident {
    scenery: Tile,
    timber: Tile,
    lanes: Tile,
    outer: [Vec3; 4],
    animals: Vec<Orbit>,
}

#[derive(Default)]
struct Space {
    base: Option<Resident>,
    tiles: BTreeMap<(i32, i32), Tile>,
}

impl Space {
    fn near(&self) -> impl Iterator<Item = &Tile> {
        self.base
            .iter()
            .flat_map(|b| [&b.scenery, &b.timber])
            .chain(self.tiles.values())
    }

    fn clear(&self, p: Vec3, r: f32) -> bool {
        self.near().all(|t| t.clear(p, r))
    }

    fn resolve(&self, mut p: Vec3, r: f32) -> Vec3 {
        // Re-query after each correction so adjacent bins and streamed
        // seams can constrain the next step. Caller checks the final
        // result against terrain and falls back if there is no space.
        for _ in 0..8 {
            let best = self
                .near()
                .filter(|t| t.bounds.overlaps(p, r))
                .flat_map(|t| t.contacts(p, r))
                .max_by(|a, b| {
                    a.0.total_cmp(&b.0)
                        .then_with(|| a.1.y.total_cmp(&b.1.y))
                        .then_with(|| a.1.x.total_cmp(&b.1.x))
                        .then_with(|| a.1.z.total_cmp(&b.1.z))
                });
            let Some((depth, normal)) = best else {
                break;
            };
            p += normal * (depth + 0.002);
        }
        p
    }
}

static SPACE: RwLock<Space> = RwLock::new(Space {
    base: None,
    tiles: BTreeMap::new(),
});

pub fn reset() {
    let old = std::mem::take(&mut *SPACE.write().unwrap());
    drop(old);
}

pub fn resident(flora: &Mesh, fish: &Mesh) {
    if world::active().generator < 4 {
        return;
    }
    // Tree trunks have a replaceable layer. Their permanent footprint in
    // the coarse samples would leave invisible walls after harvesting.
    let mask = super::logging::mask(flora);
    let data = Resident {
        scenery: layers(flora, &mask),
        timber: timber_layer(&super::logging::trunks()),
        lanes: lanes(),
        outer: world::outer(),
        animals: orbits(fish),
    };
    SPACE.write().unwrap().base = Some(data);
}

// Installed exactly once per resident reset, after stand placement has
// tested the existing routes. Only solid trunks, ceramics and rocks block
// walking. Clearing the resident world also drops all of these balls.
pub(super) fn add_stands(blocks: &[(Vec3, f32)]) {
    let fixed = super::logging::without_trees(blocks);
    let trunks = timber_layer(&super::logging::trunks());
    if let Some(base) = SPACE.write().unwrap().base.as_mut() {
        base.scenery.add_blocks(&fixed);
        base.timber = trunks;
    }
}
fn timber_layer(balls: &[(Vec3,f32)]) -> Tile {
    let mut trunks=Tile::default();
    trunks.add_blocks(balls);
    trunks
}
pub(super) fn replace_trunks(balls:&[(Vec3,f32)]) {
    let trunks=timber_layer(balls);
    if let Some(base) = SPACE.write().unwrap().base.as_mut() {
        base.timber = trunks;
    }
}

// Workers place colonies against persistent geometry only. Results must
// never depend on the order neighbouring tiles happened to arrive.
pub fn resident_clear(p: Vec3, radius: f32) -> bool {
    let space = SPACE.read().unwrap();
    space
        .base
        .as_ref()
        .map_or(true, |b| b.scenery.clear(p, radius) && b.timber.clear(p, radius))
}

// Streamed animals may share a camera route, but their full swimming
// envelopes must clear the schools that live by the chart entrances.
pub(super) fn away_from_residents(p: Vec3, radius: f32) -> bool {
    let space = SPACE.read().unwrap();
    space
        .base
        .as_ref()
        .is_none_or(|b| !b.animals.iter().any(|path| path.overlaps(p, radius + 0.08)))
}

pub fn reserved(p: Vec3, radius: f32) -> bool {
    if super::trenches::reserved(p, radius) {
        return true;
    }
    let space = SPACE.read().unwrap();
    space.base.as_ref().is_some_and(|b| {
        b.outer.iter().any(|&eye| outer_lane(eye, p, radius))
            || !b.lanes.clear(p, radius)
            || b.animals.iter().any(|path| path.overlaps(p, radius + 0.08))
    })
}

pub fn publish(i: i32, j: i32, tile: Tile) {
    let old = SPACE.write().unwrap().tiles.insert((i, j), tile);
    drop(old);
}

// The renderer can reclaim a retired tile on its cleanup thread.
pub fn retire(i: i32, j: i32) -> Option<Tile> {
    SPACE.write().unwrap().tiles.remove(&(i, j))
}

// Pick a clear angle around an existing animal. Never alter the animal's
// location or the scene to make the close-up fit.
pub(super) fn watch(mut c: super::Camera, (p, f, scale, _): Forager) -> Option<super::Camera> {
    let up = super::terrain::bed_contact(p.x, p.z).1;
    let side = up.cross(f).normalize_or_zero();
    let at = p + up * (scale * 0.31);
    for (along, across, rise) in [
        (2.55, 1.31, 1.76),
        (2.55, -1.31, 1.76),
        (1.3, 2.4, 2.3),
        (1.4, -2.4, 2.3),
        (1.2, 0., 3.),
    ] {
        let eye = p + (f * along + side * across + up * rise) * scale;
        if eye.y > -0.45 {
            continue;
        }
        c.look(eye, at);
        c.fov = 48.;
        if super::world::can_swim(c, &[])
            && super::terrain::sphere_clear(c.eye, 0.19)
            && (1..8).all(|k| {
                let q = eye.lerp(at, k as f32 / 8.);
                clear(q, 0.07) && super::terrain::sphere_clear(q, 0.036)
            })
        {
            return Some(c);
        }
    }
    None
}

// Only actual smokers on currently installed tiles may bend light.
// Never approximate the effect by applying a filter to an entire biome.
pub(super) fn nearest_jets(eye: Vec3, out: &mut [[f32; 4]; 16]) -> usize {
    let space = SPACE.read().unwrap();
    let mut scores = [f32::MAX; 8];
    let mut count = 0;
    for j in space.tiles.values().flat_map(|t| &t.jets) {
        let delta = j.p - eye;
        let d = delta
            .with_y((delta.y + j.height).min(0.) + delta.y.max(0.))
            .length_squared();
        if d > 38. * 38. || d >= scores[7] {
            continue;
        }
        let n = scores.partition_point(|s| *s < d);
        scores.copy_within(n..7, n + 1);
        out.copy_within(2 * n..14, 2 * n + 2);
        scores[n] = d;
        out[2 * n] = delta.extend(j.height).to_array();
        out[2 * n + 1] = [j.flow.x, j.flow.z, j.width, j.p.x * 0.714 + j.p.z * 0.453];
        count = (count + 1).min(8);
    }
    count
}
pub(super) fn features() -> Vec<Feature> {
    SPACE
        .read()
        .unwrap()
        .tiles
        .values()
        .flat_map(|t| t.features.iter().copied())
        .collect()
}
pub(super) fn observe(mut c: super::Camera, (p, n, q, k): Feature) -> Option<super::Camera> {
    let tangent = if n.y.abs() < 0.999 {
        Vec3::Y.cross(n).normalize()
    } else {
        Vec3::X
    };
    let at = if k == 7 { p - Vec3::Y * q * 0.18 } else { p };
    for angle in [0.27f32, -0.38, 0.85, -0.85, 1.5, -1.5, 2.3, -2.3, 3.14] {
        let dir = if k == 7 {
            (n * angle.cos() + tangent * angle.sin() + Vec3::Y * 0.13).normalize()
        } else {
            (n * angle.cos() + tangent * angle.sin() + Vec3::Y * 0.14).normalize()
        };
        let eye = at + dir * (q * if k == 7 { 1.54 } else { 1.35 } + 0.66);
        if eye.y > -0.5 {
            continue;
        }
        c.look(eye, at);
        c.fov = 52.;
        if super::world::can_swim(c, &[])
            && super::terrain::sphere_clear(eye, 0.21)
            && (1..7).all(|i| {
                let a = eye.lerp(at, i as f32 / 10.);
                clear(a, 0.065) && super::terrain::sphere_clear(a, 0.06)
            })
        {
            return Some(c);
        }
    }
    None
}
pub(super) fn animals() -> Vec<Forager> {
    SPACE
        .read()
        .unwrap()
        .tiles
        .values()
        .flat_map(|tile| tile.fauna.iter().copied())
        .filter(|&(p, _, _, _)| super::salvage::alive(p))
        .collect()
}

pub fn swimmable(p: Vec3, radius: f32) -> bool {
    SPACE.read().unwrap().near().all(|t| t.passable(p, radius))
}

pub fn clear(p: Vec3, radius: f32) -> bool {
    SPACE.read().unwrap().clear(p, radius)
}

pub fn resolve(p: Vec3, radius: f32) -> Vec3 {
    SPACE.read().unwrap().resolve(p, radius)
}

#[cfg(test)]
#[path = "clearance/checks.rs"]
mod checks;

#[cfg(test)]
mod tests {
    use super::*;

    fn ball(p: Vec3, r: f32) -> Tile {
        let mut t = Tile::default();
        t.add(p, r);
        t
    }

    fn vertex(p: Vec3, mat: f32, aux: f32, motion: [f32; 4]) -> Vertex {
        Vertex {
            p: p.into(),
            n: [0., 1., 0.],
            col: [1.; 3],
            mat,
            aux,
            motion,
        }
    }

    #[test]
    fn a_negative_corner_sees_both_owners_until_each_is_retired() {
        let mut space = Space::default();
        let edge = vec3(-64., -3., 0.);
        space
            .tiles
            .insert((-2, -1), ball(edge - vec3(0.18, 0., 0.18), 0.27));
        space
            .tiles
            .insert((-1, 0), ball(edge + vec3(0.18, 0., 0.18), 0.27));
        assert!(!space.clear(edge, 0.19));
        space.tiles.remove(&(-2, -1));
        assert!(!space.clear(edge - vec3(0.09, 0., 0.09), 0.19));
        let end = space.resolve(edge, 0.19);
        assert!(space.clear(end, 0.19));
        space.tiles.insert((-1, 0), Tile::default());
        assert!(space.clear(edge, 0.19));
    }

    #[test]
    fn body_radius_controls_both_width_and_headroom() {
        let mut channel = Tile::default();
        for side in [Vec3::X, -Vec3::X, Vec3::Y, -Vec3::Y] {
            channel.add(side, 0.72);
        }
        assert!(channel.clear(Vec3::ZERO, 0.19));
        assert!(!channel.clear(Vec3::ZERO, 0.31));
        assert!(!channel.clear(Vec3::Y * 0.13, 0.19));
        assert!(channel.clear(Vec3::Y * 3., 0.55));
        assert!(channel.clear(-Vec3::Y * 3., 0.55));
    }

    #[test]
    fn parallel_walls_do_not_change_depth_when_sliding_along_the_lane() {
        let mut space = Space::default();
        let mut wall = Tile::default();
        for x in [-0.62, 0.62] {
            for step in -8..=8 {
                wall.add(vec3(x, -5., step as f32 * 0.13), 0.36);
            }
        }
        space.tiles.insert((-1, -1), wall);
        let mut p = vec3(0., -5., -0.8);
        for _ in 0..18 {
            p = space.resolve(p + vec3(0.035, 0., 0.09), 0.19);
            assert!(space.clear(p, 0.19));
            assert!((p.y + 5.).abs() < 1e-6);
        }
        assert!(p.z > 0.6);
    }

    #[test]
    fn authored_details_extend_bounds_across_a_tile_edge_without_resampling() {
        let mut tile = ball(Vec3::ZERO, 0.18);
        let p = vec3(64.05, -7.15, -0.2);
        let initial = tile.bytes();
        assert!(tile.clear(p, 0.19));
        tile.add_blocks(&[(p, 0.3)]);
        assert!(tile.bytes() > initial);
        assert!(!tile.clear(p - Vec3::X * 0.42, 0.19));
        assert!(!tile.clear(Vec3::ZERO, 0.19));
    }

    #[test]
    fn center_of_a_block_produces_a_finite_escape() {
        let mut space = Space::default();
        space.tiles.insert((0, 0), ball(Vec3::ZERO, 0.75));
        let p = space.resolve(Vec3::ZERO, 0.19);
        assert!(p.is_finite());
        assert!(space.clear(p, 0.19));
    }

    #[test]
    fn soft_leaf_and_stalk_yield_to_camera_but_stay_in_animal_map() {
        let mut mesh = Mesh::default();
        let p = vec3(-64.03, -3.1, 63.9);
        mesh.soft_block(p, 0.63);
        for q in [p, p + Vec3::Y * 3., p + Vec3::X * 3.] {
            mesh.vtx.push(vertex(q, 7., 1., [0.; 4]));
        }
        mesh.idx.extend([0, 1, 2]);
        let q = p + Vec3::Y + Vec3::X;
        let t = build(&mesh);
        for x in [p, q] {
            assert!(t.passable(x, 0.19));
            assert!(!t.clear(x, 0.19));
        }
        mesh.vtx.push(vertex(q, 1., 0., [0.; 4]));
        assert!(!build(&mesh).passable(q, 0.19));
    }

    #[test]
    fn canopy_motion_keeps_the_holdfast_and_nursery_small() {
        let root = vec3(-63.7, -12., 29.5);
        let stem = [root.x, root.z, 13., 0.];
        let blade = [root.x, root.z, 13., -12345.];
        let shoot = [root.x, root.z, 13., 0.22];
        assert_eq!(sway(&vertex(root, 7., 0., stem)), 0.);
        assert!(sway(&vertex(root + Vec3::Y, 7., 0.06, stem)) <= 0.24);
        assert!(sway(&vertex(root + Vec3::Y, 7., 0.35, blade)) < 0.5);
        assert!(sway(&vertex(root + Vec3::Y * 0.22, 7., 0.8, shoot)) < 0.08);
        assert_eq!(sway(&vertex(root + Vec3::Y * 10., 7., 0.7, stem)), 0.72);
    }

    #[test]
    fn sparse_cells_include_faces_and_the_full_range_of_motion() {
        let mut mesh = Mesh::default();
        let corner = vec3(-64.03, -4., -128.05);
        for p in [corner, corner + Vec3::X * 4., corner + Vec3::Z * 4.] {
            mesh.vtx.push(vertex(p, 1., 0., [0.; 4]));
        }
        mesh.idx.extend([0, 1, 2]);
        let tip = vec3(-64.9, -2.9, -128.1);
        mesh.vtx.push(vertex(tip, 6., 0., [0.3, 1., 1., 1.]));
        let tile = build(&mesh);
        assert!(!tile.clear(corner + vec3(1., 0., 1.), 0.08));
        assert!(tile.clear(corner + vec3(1., 0.9, 1.), 0.08));
        assert!(!tile.clear(tip + Vec3::X * 0.60, 0.12));
        assert!(tile.clear(tip + Vec3::X * 1.1, 0.12));
    }

    #[test]
    fn schools_reserve_turning_room_without_building_a_solid_disk() {
        let mut mesh = Mesh::default();
        mesh.vtx
            .push(vertex(vec3(-4., -5., -8.), 10., 1., [-8., -8., 0.5, 1.]));
        mesh.vtx
            .push(vertex(vec3(-3.8, -5., -8.), 10., 0., [-8., -8., 0.5, 1.]));
        mesh.vtx
            .push(vertex(vec3(-4., -6., -8.), 10., 1., [-8., -8., 0.6, -3.]));
        mesh.vtx.push(vertex(vec3(-8., -5., -8.), 11., 1., [0.; 4]));
        let rings = orbits(&mesh);
        assert_eq!(rings.len(), 2);
        assert!(!rings[0].overlaps(vec3(-8., -5., -8.), 0.9));
        assert!(rings[0].overlaps(vec3(-8., -4.8, -12.18), 0.07));
        assert!(!rings[0].overlaps(vec3(-8., -4., -12.18), 0.2));
        assert!(rings[1].overlaps(vec3(-8., -5.42, -12.), 0.05));
        assert!(build(&mesh).clear(vec3(-4., -5., -8.), 0.2));
    }

    #[test]
    fn orbit_uses_the_true_distance_to_the_rim() {
        let ring = Orbit {
            center: Vec3::ZERO,
            inner: 2.,
            outer: 3.,
            bottom: -1.,
            top: 1.,
        };
        assert!(!ring.overlaps(vec3(3.8, 1.8, 0.), 1.));
        assert!(ring.overlaps(vec3(3.6, 1.6, 0.), 1.));
        assert!(!ring.overlaps(vec3(1.2, -1.8, 0.), 1.));
    }

    #[test]
    fn jelly_column_covers_the_moving_tentacles() {
        let mut mesh = Mesh::default();
        let movement = [0.2, 0.7, 0.25, 0.2];
        mesh.vtx.push(vertex(Vec3::ZERO, 12., 0., movement));
        mesh.vtx.push(vertex(vec3(0.3, -1., 0.), 12., 1., movement));
        let rings = orbits(&mesh);
        assert_eq!(rings.len(), 1);
        assert!(rings[0].overlaps(vec3(0.48, -1.24, 0.), 0.01));
        assert!(!rings[0].overlaps(vec3(0.66, -1.24, 0.), 0.01));
    }

    #[test]
    fn reserved_approaches_have_no_holes_between_samples() {
        let mut path = Tile::default();
        path.lane(-Vec3::X, Vec3::X, 1.);
        assert!(!path.clear(vec3(-0.5, 0.999, 0.), 0.001));
        assert!(path.clear(vec3(0., 1.23, 0.), 0.05));
        assert!(outer_lane(Vec3::ZERO, vec3(1.29, -0.44, -1.95), 0.01));
        assert!(!outer_lane(Vec3::ZERO, vec3(1.6, -0.44, -1.95), 0.1));
    }
}
