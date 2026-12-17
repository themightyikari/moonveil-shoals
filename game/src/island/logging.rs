//! Harvest state for the resident woodland. The tree registry follows mesh
//! upload, so rebuilding a world never borrows rows from a worker in flight.
//! Local mesh ranges and instance slots are ephemeral. Only stable generation
//! keys, hit counts, felling directions and collection states enter the save.
use super::{clearance, terrain, world, Camera, Mesh, Vertex};
use glam::{vec3, Vec3};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, HashSet},
    f32::consts::TAU,
    ops::Range,
    sync::{Arc, LazyLock, RwLock},
};

// Keep the entire plant together. Its tip can be metres away from the soil
// moved by the shovel. Locations are local to the two resident mesh buffers.
#[derive(Clone)]
pub(super) struct Plant {
    root: Vec3,
    span: Range<usize>,
    garden: bool,
}
impl Mesh {
    pub(super) fn grow_at(&mut self, root: Vec3, grow: impl FnOnce(&mut Self)) {
        let first = self.vtx.len();
        let count = self.plants.len();
        grow(self);
        self.plants.truncate(count); // nested leaf/flower builders share a stem
        self.plant_range(root, first);
    }
    pub(super) fn plant_range(&mut self, root: Vec3, first: usize) {
        if first < self.vtx.len() {
            self.plants.push(Plant {
                root,
                span: first..self.vtx.len(),
                garden: false,
            });
        }
    }
    fn tracked_ground(&self, garden: bool) -> Vec<Plant> {
        let mut spans: Vec<_> = self.trees.iter().flat_map(|t| t.spans.iter()).collect();
        spans.sort_unstable_by_key(|s| s.start);
        self.plants
            .iter()
            .filter(|p| {
                let i = spans.partition_point(|s| s.end <= p.span.start);
                p.span.end <= self.vtx.len() && spans.get(i).is_none_or(|s| s.start >= p.span.end)
            })
            .cloned()
            .map(|mut p| {
                p.garden = garden;
                p
            })
            .collect()
    }
}
type Ball = (Vec3, f32);
type Key = [u32; 4];
const Y: Vec3 = Vec3::Y;
fn key(&(p, r): &Ball) -> Key {
    [p.x.to_bits(), p.y.to_bits(), p.z.to_bits(), r.to_bits()]
}
#[derive(Clone)]
pub(super) struct Tree {
    id: u64,
    root: Vec3,
    h: f32,
    r: f32,
    name: &'static str,
    spans: Vec<Range<usize>>,
    balls: Vec<Ball>,
    instance: Option<usize>,
    garden: bool,
}
impl Tree {
    fn new(
        id: u64,
        p: Vec3,
        h: f32,
        name: &'static str,
        balls: Vec<Ball>,
        instance: Option<usize>,
    ) -> Self {
        let r = balls
            .iter()
            .filter(|(q, _)| (q.y - p.y).abs() < 1.5)
            .map(|b| b.1)
            .fold(0f32, f32::max);
        let r = if r > 0. {
            r.min(0.57)
        } else if name == "Palm" {
            (h * 0.0148).clamp(0.105, 0.254)
        } else {
            (h * 0.031).clamp(0.06, 0.43)
        };
        Self {
            id,
            root: p,
            h,
            r,
            name,
            balls,
            instance,
            spans: vec![],
            garden: false,
        }
    }
    fn strikes(&self) -> u8 {
        if self.h < 3. {
            2
        } else if self.r > 0.38 {
            4
        } else {
            3
        }
    }
    fn wood(&self) -> u32 {
        if self.name == "Orchard" {
            return 7 + (self.id % 4) as u32;
        }
        (self.h * 1.5).round().clamp(3., 24.) as u32
    }
    fn trunk(&self, y: f32) -> Vec3 {
        let at = self.root.y + y;
        self.balls
            .iter()
            .filter(|(q, _)| {
                q.y > self.root.y - 0.12
                    && q.with_y(0.).distance(self.root.with_y(0.)) < self.r * 2. + 0.61
            })
            .min_by(|(a, _), (b, _)| (a.y - at).abs().total_cmp(&(b.y - at).abs()))
            .map_or(self.root, |b| b.0)
            .with_y(at)
    }
}
impl Mesh {
    pub(super) fn tree_record(
        &mut self,
        id: u64,
        start: usize,
        blocks: usize,
        p: Vec3,
        h: f32,
        name: &'static str,
        instance: Option<usize>,
    ) {
        if h < 1.1 || (instance.is_none() && start >= self.vtx.len()) {
            return;
        }
        let mut t = Tree::new(id, p, h, name, self.blocks[blocks..].to_vec(), instance);
        if start < self.vtx.len() {
            t.spans.push(start..self.vtx.len());
        }
        // The old beach palms rely entirely on voxel collision. Follow the
        // eight-sided rings of the original bent stem with narrow spheres.
        if name == "Palm" && t.balls.is_empty() && self.vtx.len() >= start + 35 * 8 {
            let mut prev = p;
            for j in 0..=34 {
                let a = start + j * 8;
                let q = self.vtx[a..a + 8]
                    .iter()
                    .map(|v| Vec3::from(v.p))
                    .sum::<Vec3>()
                    / 8.;
                if q.y - p.y > 3.1 {
                    break;
                }
                let n = (q.distance(prev) / (t.r * 1.45)).ceil().clamp(1., 8.) as usize;
                for k in 1..=n {
                    t.balls.push((prev.lerp(q, k as f32 / n as f32), t.r));
                }
                prev = q;
            }
        }
        self.trees.push(t);
    }
    pub(super) fn tree_detail(&mut self, start: usize, added: usize) {
        if self.vtx.len() > added {
            if let Some(t) = self
                .trees
                .iter_mut()
                .rev()
                .find(|t| t.spans.first().is_some_and(|r| r.start == start))
            {
                t.spans.push(added..self.vtx.len());
            }
        }
    }
}
mod fall;
mod saw;
pub(super) use fall::{advance, review_chain, take_seeds, Cut};
#[derive(Default)]
struct Forest {
    plants: Vec<Plant>,
    cleared: BTreeMap<usize, wgpu::Buffer>,
    trees: Vec<Tree>,
    cuts: BTreeMap<u64, Cut>,
    pines: usize,
    dirty: bool,
    hidden: Arc<HashSet<usize>>,
    fixed: Option<Vec<Ball>>,
    saw: saw::Saw,
    seeds: u32,
    flex: BTreeMap<usize, [[f32; 4]; 2]>,
    garden: Option<wgpu::Buffer>,
}
static FOREST: LazyLock<RwLock<Forest>> = LazyLock::new(Default::default);
pub(super) fn install(m: &Mesh) {
    super::husbandry::reset_roots();
    let plants = m.tracked_ground(false);
    super::husbandry::register(plants.iter().map(|v| v.root));
    *FOREST.write().unwrap() = Forest {
        plants,
        trees: m.trees.clone(),
        pines: m.specimen_pines.len(),
        dirty: true,
        ..Default::default()
    };
}
pub(super) fn garden(m: &Mesh, vb: &wgpu::Buffer) {
    let mut f = FOREST.write().unwrap();
    f.garden = Some(vb.clone());
    let plants = m.tracked_ground(true);
    super::husbandry::register(plants.iter().map(|v| v.root));
    f.plants.extend(plants);
    let base = f.pines;
    f.trees.extend(m.trees.iter().cloned().map(|mut t| {
        t.garden = true;
        if let Some(i) = &mut t.instance {
            *i += base
        }
        t
    }));
}
pub(super) fn stand(i: usize, p: Vec3, h: f32, name: &'static str, balls: Vec<Ball>) {
    let id = world::key(
        world::active().seed,
        0x74696d626572,
        (p.x * 256.).round() as i32,
        (p.z * 256.).round() as i32,
        0,
    );
    FOREST
        .write()
        .unwrap()
        .trees
        .push(Tree::new(id, p, h, name, balls, Some(i)));
}
pub(super) fn mask(mesh: &Mesh) -> Vec<bool> {
    if mesh.trees.is_empty() {
        return vec![];
    }
    let mut mask = vec![false; mesh.vtx.len()];
    for t in &mesh.trees {
        for r in &t.spans {
            mask[r.clone()].fill(true)
        }
    }
    mask
}
fn unchanged(trees: &[Tree], all: &[Ball]) -> Vec<Ball> {
    let excluded: HashSet<_> = trees.iter().flat_map(|t| t.balls.iter().map(key)).collect();
    all.iter()
        .copied()
        .filter(|b| !excluded.contains(&key(b)))
        .collect()
}
pub(super) fn without_trees(b: &[Ball]) -> Vec<Ball> {
    unchanged(&FOREST.read().unwrap().trees, b)
}
impl Forest {
    fn fallen(&self, t: &Tree) -> bool {
        self.cuts.get(&t.id).is_some_and(|c| c.hits >= t.strikes())
    }
    fn trunks(&self) -> Vec<Ball> {
        self.trees
            .iter()
            .filter(|t| !self.fallen(t))
            .flat_map(|t| t.balls.iter().copied())
            .collect()
    }
}
pub(super) fn trunks() -> Vec<Ball> {
    FOREST.read().unwrap().trunks()
}
pub(super) fn poses() -> BTreeMap<usize, [[f32; 4]; 2]> {
    FOREST.read().unwrap().flex.clone()
}
pub(super) fn hidden_instances() -> Arc<HashSet<usize>> {
    Arc::clone(&FOREST.read().unwrap().hidden)
}
pub(super) fn protects(p: Vec3, radius: f32) -> bool {
    if super::husbandry::protects(p, radius) {
        return true;
    }
    let f = FOREST.read().unwrap();
    f.trees.iter().any(|t| {
        p.with_y(0.).distance_squared(t.root.with_y(0.)) < (radius + t.r).powi(2)
            && (t.root.y - p.y).abs() < radius + 1.3
            && !f.fallen(t)
    })
}
pub(super) fn approaches(eye: Vec3) -> Vec<Vec3> {
    let f = FOREST.read().unwrap();
    let mut candidates = f
        .trees
        .iter()
        .filter(|t| t.h > 3. && t.root.y > 0.7 && !f.fallen(t))
        .map(|t| t.root)
        .collect::<Vec<_>>();
    candidates.sort_by(|a, b| a.distance_squared(eye).total_cmp(&b.distance_squared(eye)));
    candidates.truncate(36);
    candidates
}
pub(super) fn near(eye: Vec3) -> Option<Vec3> {
    let f = FOREST.read().unwrap();
    f.trees
        .iter()
        .filter(|t| t.h > 3. && t.root.y > 0.7 && !f.fallen(t))
        .min_by(|a, b| {
            a.root
                .distance_squared(eye)
                .total_cmp(&b.root.distance_squared(eye))
        })
        .map(|t| t.root)
}

// Partitioning welds indices only along triangle edges. All three LODs
// therefore share the same tree-owned vertex spans. Collapse those spans
// in a single edit. Keep only the felled vertices for same-seed restores.
// Called only for a terrain or settlement change, never on a camera turn.
// Retain just the removed vertex spans to support restoring a save in place.
pub(super) fn soil(d: &wgpu::Device, q: &wgpu::Queue, vb: &wgpu::Buffer) {
    let mask = terrain::digging::mask();
    let mown = super::husbandry::mask();
    let tiles = super::construction::footprints();
    let mut f = FOREST.write().unwrap();
    if mask.is_none() && mown.empty() && tiles.is_empty() && f.cleared.is_empty() {
        return;
    }
    let stride = std::mem::size_of::<Vertex>() as u64;
    let mut cmd = d.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("Clear disturbed plants"),
    });
    let mut writes = 0;
    for i in 0..f.plants.len() {
        let plant = &f.plants[i];
        let clear = mown.contains(plant.root)
            || mask.as_ref().is_some_and(|m| m.contains(plant.root))
            || super::construction::covered(&tiles, plant.root);
        if clear == f.cleared.contains_key(&i) {
            continue;
        }
        let src = if plant.garden {
            f.garden.as_ref().unwrap()
        } else {
            vb
        };
        let begin = plant.span.start as u64 * stride;
        let len = plant.span.len() as u64 * stride;
        if clear {
            let saved = d.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Rooted plant"),
                size: len,
                usage: wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            cmd.copy_buffer_to_buffer(src, begin, &saved, 0, len);
            cmd.clear_buffer(src, begin, Some(len));
            f.cleared.insert(i, saved);
        } else {
            cmd.copy_buffer_to_buffer(&f.cleared[&i], 0, src, begin, len);
            f.cleared.remove(&i);
        }
        writes += 1;
    }
    if writes > 0 {
        q.submit([cmd.finish()]);
    }
    if std::env::args().any(|a| a == "--workshop-check") {
        eprintln!(
            "Roots  {} cleared / {} registered",
            f.cleared.len(),
            f.plants.len()
        )
    }
}
pub(super) fn flush(
    d: &wgpu::Device,
    q: &wgpu::Queue,
    vb: &wgpu::Buffer,
    blocks: &mut Vec<Ball>,
) -> bool {
    let (cut, trees) = super::husbandry::changes();
    let mut f = FOREST.write().unwrap();
    let full = f.dirty || trees;
    let moving = f.cuts.values().any(|c| c.moving() || c.age < 0.46);
    if !full && !moving {
        return cut;
    }
    saw::edit(&mut f, d, q, vb, full);
    let mut flex = BTreeMap::new();
    let mut hidden = HashSet::new();
    for t in &f.trees {
        let Some(i) = t.instance else { continue };
        let Some(&c) = f.cuts.get(&t.id) else {
            continue;
        };
        if c.visible(t) {
            flex.insert(i, c.direction_and_angle(t));
        } else {
            hidden.insert(i);
        }
    }
    f.flex = flex;
    if !full {
        return cut;
    }
    f.hidden = Arc::new(hidden);
    let mut trunks = f.trunks();
    trunks.extend(super::husbandry::trunks());
    if f.fixed.is_none() {
        f.fixed = Some(unchanged(&f.trees, blocks));
    }
    blocks.clear();
    blocks.extend_from_slice(f.fixed.as_ref().unwrap());
    blocks.extend_from_slice(&trunks);
    f.dirty = false;
    drop(f);
    clearance::replace_trunks(&trunks);
    true
}

pub(super) fn save() -> Value {
    snapshot(&FOREST.read().unwrap())
}
fn snapshot(f: &Forest) -> Value {
    Value::Array(
        f.cuts
            .iter()
            .map(|(id, c)| json!([id, c.hits, c.direction, c.collected, c.uprooted, c.encode()]))
            .collect(),
    )
}
pub(super) fn load(v: &Value) {
    restore(&mut FOREST.write().unwrap(), v)
}
fn restore(f: &mut Forest, v: &Value) {
    f.cuts.clear();
    f.seeds = 0;
    for row in v.as_array().into_iter().flatten() {
        let Some(id) = row[0].as_u64() else { continue };
        let Some(t) = f.trees.iter().find(|t| t.id == id) else {
            continue;
        };
        let Some(n) = row[1]
            .as_u64()
            .filter(|&n| n >= 1 && n <= t.strikes() as u64)
        else {
            continue;
        };
        let direction = row[2].as_i64().unwrap_or(0).clamp(-3142, 3142) as i16;
        let collected = n == t.strikes() as u64 && row[3].as_bool() == Some(true);
        f.cuts.insert(
            id,
            Cut {
                hits: n as u8,
                direction,
                collected,
                uprooted: collected && row[4].as_bool() == Some(true),
                ..Cut::decode(n as u8, n == t.strikes() as u64, &row[5])
            },
        );
    }
    f.dirty = true;
}
struct Aim {
    idx: usize,
    at: Vec3,
    r: f32,
    score: f32,
    felled: bool,
}
fn end_points(t: &Tree, c: Cut) -> (Vec3, Vec3) {
    let dir = c.dir();
    let point = |x: f32| {
        let p = t.root + dir * x;
        p.with_y(terrain::height(p.x, p.z).max(-0.08) + t.r * 0.71)
    };
    (
        point(t.r + 0.26),
        point(t.r + 0.26 + (t.h * 0.29).clamp(0.82, 2.18)),
    )
}
fn aimed(f: &Forest, c: Camera) -> Option<Aim> {
    let eye = c.eye;
    let d = c.dir();
    let mut best: Option<Aim> = None;
    for (idx, t) in f.trees.iter().enumerate() {
        if eye.distance_squared(t.root) > 8.5 * 8.5 {
            continue;
        }
        let felled = f.fallen(t);
        let mut test = |p: Vec3, r: f32| {
            let q = p - eye;
            let dist = q.dot(d);
            if !(0.08..=5.8).contains(&dist) {
                return;
            }
            let miss = q.cross(d).length();
            let slack = 0.13 + dist * 0.056;
            if miss > r + slack {
                return;
            }
            let cost = (miss - r).max(0.) / slack + dist * 0.124 + 0.092 * miss;
            if best.as_ref().is_some_and(|a| a.score < cost) {
                return;
            }
            // Reject trunks behind rock faces and floors.
            let forward = (q.length() - r).max(0.);
            for n in 1..=(forward * 3.).floor() as u32 {
                let probe = eye + q.normalize_or_zero() * (n as f32 / 3.);
                if !terrain::safe(probe) {
                    return;
                }
            }
            best = Some(Aim {
                idx,
                at: p,
                r,
                score: cost,
                felled,
            });
        };
        if felled {
            let cut = f.cuts[&t.id];
            if cut.uprooted || cut.moving() {
                continue;
            }
            // Include the sawn top and a little air above it. Grass can
            // stand higher than the log on a sheltered bank.
            let ground = terrain::height(t.root.x, t.root.z);
            for h in [0.26, 0.48, 0.69] {
                test(t.root.with_y(ground + h), t.r.max(0.22) + 0.08);
            }
            if cut.collected {
                continue;
            }
            let (a, b) = end_points(t, cut);
            for j in 0..=7 {
                test(a.lerp(b, j as f32 / 7.) + Y * 0.15, t.r.max(0.25));
            }
        } else {
            for k in 1..=14 {
                let y = k as f32 * 0.21;
                if y > t.h * 0.87 {
                    break;
                }
                test(t.trunk(y), t.r);
            }
        }
    }
    best
}
pub(super) fn aim(c: Camera) -> Option<(Vec3, String)> {
    let f = FOREST.read().unwrap();
    let target = aimed(&f, c)?;
    let t = &f.trees[target.idx];
    let hits = f.cuts.get(&t.id).map_or(0, |c| c.hits);
    let label = if target.felled && f.cuts[&t.id].collected {
        "Remove stump".to_string()
    } else if target.felled {
        format!("Collect log  +{} timber", t.wood().div_ceil(5))
    } else {
        format!("{}  {hits}/{}  +{} timber", t.name, t.strikes(), t.wood())
    };
    Some((target.at, label))
}
pub(super) fn hit(c: Camera) -> (u32, String) {
    let mut f = FOREST.write().unwrap();
    let Some(target) = aimed(&f, c) else {
        return (0, "Aim at a nearby trunk".into());
    };
    strike(&mut f, target, c.eye)
}
fn strike(f: &mut Forest, target: Aim, eye: Vec3) -> (u32, String) {
    let t = &f.trees[target.idx];
    let (id, wood, hits, name) = (t.id, t.wood(), t.strikes(), t.name);
    let away = (t.root - eye).with_y(0.).normalize_or_zero();
    let entry = f.cuts.entry(id).or_default();
    if entry.collected {
        entry.uprooted = true;
        return (0, "Stump cleared".into());
    }
    if entry.hits >= hits {
        entry.collected = true;
        entry.impact = 0.61;
        entry.angle = 0.;
        entry.stop = 0.;
        entry.speed = 0.;
        entry.generation = 0;
        let n = wood.div_ceil(5);
        return (n, format!("Recovered log  +{n} timber"));
    }
    entry.contact(entry.hits + 1, away, entry.hits + 1 == hits);
    f.dirty = true;
    if entry.hits == hits {
        (wood, format!("{name} felled  +{wood} timber"))
    } else {
        (0, format!("{name}  {}/{} cuts", entry.hits, hits))
    }
}

// World-space geometry is shared by the normal terrain material pass and
// the tool preview. Keep fresh end grain separate from the bark material.
pub(super) fn cylinder(
    m: &mut Mesh,
    a: Vec3,
    b: Vec3,
    ra: f32,
    rb: f32,
    color: Vec3,
    sides: u32,
    cut: bool,
) {
    let axis = (b - a).normalize_or_zero();
    if axis == Vec3::ZERO {
        return;
    }
    let u = axis.any_orthonormal_vector();
    let v = axis.cross(u);
    let base = m.vtx.len() as u32;
    for j in 0..sides {
        let f = j as f32 * TAU / sides as f32;
        let ray = u * f.cos() + v * f.sin();
        let factor = 1. + 0.042 * (f * 5.).sin() + 0.036 * (f * 3.).cos();
        let shade = color * (0.94 + (f * 7.).sin() * 0.078);
        for (p, r) in [(a, ra), (b, rb)] {
            m.v(p + ray * r * factor, ray, shade, 4., 0.92);
            if cut {
                m.motion([0., 0., 0., -8.]);
            }
        }
    }
    for j in 0..sides {
        let i = base + j * 2;
        let k = base + (j + 1) % sides * 2;
        m.quad(i, k, k + 1, i + 1);
    }
    if !cut {
        return;
    }
    for (center, r, n) in [(b, rb, axis), (a, ra, -axis)] {
        let center_ix = m.v(center, n, vec3(0.74, 0.48, 0.22), 4., 1.);
        let mut prev = center_ix;
        for (j, w) in [0.28, 0.34, 0.6, 0.65, 0.87, 1.].into_iter().enumerate() {
            let tone = match j {
                1 | 3 => vec3(0.58, 0.34, 0.16),
                5 => color,
                _ => vec3(0.92, 0.7, 0.39),
            };
            let start = m.vtx.len() as u32;
            for i in 0..sides {
                let f = i as f32 * TAU / sides as f32;
                let shape = 1. + 0.042 * (f * 5.).sin() + 0.036 * (f * 3.).cos();
                let ray = u * f.cos() + n.cross(u) * f.sin();
                m.v(center + ray * (r * w * shape), n, tone, 4., 1.);
            }
            for i in 0..sides {
                let k = (i + 1) % sides;
                if j == 0 {
                    m.tri(center_ix, start + i, start + k)
                } else {
                    m.quad(prev + i, start + i, start + k, prev + k)
                }
            }
            prev = start;
        }
    }
}
pub(super) fn band(m: &mut Mesh, p: Vec3, r: f32, width: f32, col: Vec3, glow: bool) {
    let start = m.vtx.len() as u32;
    for i in 0..24 {
        let a = i as f32 * TAU / 24.;
        let n = vec3(a.cos(), 0., a.sin());
        for y in [0., width] {
            m.v(p + n * r + Y * y, n, col, if glow { 8. } else { 4. }, 1.);
        }
    }
    for i in 0..24 {
        let a = start + i * 2;
        let b = start + ((i + 1) % 24) * 2;
        m.quad(a, a + 1, b + 1, b);
    }
}
fn scatter(m: &mut Mesh, t: &Tree, cut: Cut) {
    let time = cut.age;
    if time > 0.57 {
        return;
    }
    let site = t.hinge() - cut.dir() * t.r;
    for j in 0..14 {
        let a = j as f32 * 2.399;
        let side = cut.dir().cross(Y);
        let throw = side * (2.43 * a.cos()) - cut.dir() * (1.32 + 0.8 * a.sin())
            + Y * (1.96 + 0.87 * (a * 1.5).sin());
        let p = site + throw * time - Y * 5.65 * time * time;
        let spin = (a + time * 22.).sin();
        let chip = (side * spin + Y * (1. - spin.abs())) * (0.046 + 0.02 * a.sin());
        cylinder(
            m,
            p,
            p + chip,
            0.013,
            0.003,
            vec3(0.80, 0.53, 0.23),
            3,
            false,
        );
    }
}
// Broken cambium curls out of the cut. Two sloping split faces converge
// toward the exposed heartwood. Irregular lips deepen after each swing.
pub(super) fn damage(m: &mut Mesh, t: &Tree, cut: Cut) {
    scatter(m, t, cut);
    let pivot = t.hinge();
    let r = t.r.clamp(0.078, 0.46);
    let d = cut.dir();
    let side = Y.cross(d);
    let fill = cut.hits as f32 / t.strikes() as f32;
    if cut.hits >= t.strikes() {
        for j in 0..17 {
            let a = TAU * j as f32 / 17.;
            let axis = side * a.sin() + d * a.cos();
            let p = pivot + axis * r * (0.81 + 0.06 * (a * 9.).sin());
            let length = r * (0.31 + 0.59 * (0.5 + 0.5 * (a * 6.).sin()));
            cylinder(
                m,
                p - Y * 0.08,
                p + Y * length + axis * length * 0.32,
                r * 0.12,
                r * 0.009,
                vec3(0.73, 0.46, 0.20),
                4,
                false,
            );
        }
        if cut.impact >= 0. && cut.moving() {
            impact_litter(m, t, cut)
        }
        return;
    }
    for s in [-1., 1.] {
        let first = m.vtx.len() as u32;
        let count = 22;
        for i in 0..=count {
            let a = (i as f32 / count as f32 - 0.5) * (1.38 + fill * 1.9);
            let axis = side * a.sin() - d * a.cos();
            let radial = (1. - (a * 0.83).abs().min(1.)).max(0.08);
            let ragged = 0.86 + 0.14 * (a * 24.).sin() + 0.067 * (a * 71.).sin();
            let span = (0.045 + 0.19 * fill) * radial.sqrt() * ragged;
            let outer = r * (1.25 + 0.08 * (a * 24.).cos());
            let deep = axis * outer + d * (0.79 * fill * r * radial);
            for (k, (pos, tone)) in [
                (deep, vec3(0.13, 0.057, 0.024)),
                (
                    axis * outer + d * (0.64 * fill * r * radial) + Y * (s * span * 0.15),
                    vec3(0.57, 0.288, 0.103),
                ),
                (axis * outer + Y * (s * span * 0.79), vec3(0.95, 0.69, 0.32)),
                (
                    axis * (outer * 1.055) + Y * (s * span),
                    vec3(0.58, 0.30, 0.11),
                ),
                (
                    axis * (r * 0.85) + Y * (s * (span + 0.031)),
                    vec3(0.22, 0.11, 0.06),
                ),
            ]
            .into_iter()
            .enumerate()
            {
                let normal = (axis - Y * (s * if k < 3 { 0.83 } else { 0.13 })).normalize_or(axis);
                let v = m.v(pivot + pos, normal, tone * ragged, 4., 1.);
                if v > first + 4 && k > 0 {
                    m.quad(v - 6, v - 5, v, v - 1);
                    m.quad(v - 1, v, v - 5, v - 6);
                }
            }
        }
    }
}
fn impact_litter(m: &mut Mesh, t: &Tree, c: Cut) {
    let elapsed = c.impact;
    let axis = Y * c.stop.cos() + c.dir() * c.stop.sin();
    let side = c.dir().cross(Y);
    for j in 0..52 {
        let f = j as f32 * 2.39996;
        let r = 0.66 + 0.34 * f.cos();
        let at = t.hinge() + axis * t.shaft() * (0.21 + 0.79 * r) + side * 0.55 * f.sin();
        let lift = (0.29 + 0.71 * r) * 3.6;
        let air = elapsed * (lift - 5.6 * elapsed);
        if air < 0. {
            continue;
        }
        let p = at + air * Y + side * elapsed * 2.12 * f.sin() + c.dir() * elapsed * 1.93 * r;
        let d = (side * (f + elapsed * 11.).cos() + Y * (f + elapsed * 11.).sin()) * 0.15 * r;
        let w = c.dir() * 0.075 * r;
        let a = m.vtx.len() as u32;
        let color = if j % 5 == 0 {
            vec3(0.62, 0.35, 0.13)
        } else {
            vec3(0.29, 0.46, 0.11)
        };
        for q in [p - d, p + w, p + d, p - w] {
            m.v(q, Y, color, 5., 0.72);
        }
        m.quad(a, a + 1, a + 2, a + 3);
        m.quad(a + 3, a + 2, a + 1, a);
    }
}
pub(super) fn remains(m: &mut Mesh, t: &Tree, cut: Cut) {
    let bark = if t.name == "Palm" {
        vec3(0.53, 0.37, 0.21)
    } else {
        vec3(0.36, 0.225, 0.135)
    };
    let radius = t.r.clamp(0.088, 0.39);
    let ground = terrain::height(t.root.x, t.root.z);
    let base = t.root.with_y(ground);
    let top = t.hinge();
    cylinder(
        m,
        base - Y * 0.29,
        top,
        radius * 1.27,
        radius,
        bark,
        15,
        true,
    );
    if cut.collected {
        return;
    }
    if cut.moving() {
        return;
    }
    let (a, b) = end_points(t, cut);
    cylinder(m, a, b, radius * 0.95, radius * 0.79, bark, 16, true);
    // Each round retains an exposed sapwood ring and two or three broken
    // lateral branch collars. Short lengths settle to local grade on a hill.
    let tangent = (b - a).normalize_or(Y);
    let offset = tangent.cross(Y).normalize_or(Vec3::Z);
    for i in 0..3 {
        let at = a.lerp(b, 0.18 + 0.31 * i as f32);
        let d = (offset * (if i == 1 { -1. } else { 1. })
            + Y * (0.26 + i as f32 * 0.71)
            + tangent * 0.46)
            .normalize_or(Y);
        cylinder(
            m,
            at + d * radius * 0.58,
            at + d * radius * 1.42,
            radius * 0.35,
            radius * 0.2,
            bark,
            7,
            true,
        );
    }
    let n = ((t.shaft() / 2.4).floor() as usize).min(6);
    for i in 1..n {
        let along = t.r + 0.26 + i as f32 * 2.3;
        let p = t.root + cut.dir() * along;
        let q = p + cut.dir() * 2.14;
        let thick = radius * (1. - i as f32 * 0.1);
        let foot = |p: Vec3| p.with_y(terrain::rock_top(p.x, p.z).max(-0.08) + 0.7 * thick);
        let a = foot(p);
        let b = foot(q);
        if (b.y - a.y).abs() < 0.96 && (a.y - base.y).abs() < 2.4 {
            cylinder(m, a, b, thick * 0.92, thick * 0.79, bark, 11, true);
        }
    }
}

pub(super) fn draw(m: &mut Mesh, c: Camera, highlight: bool) {
    let f = FOREST.read().unwrap();
    if !f.cuts.is_empty() {
        for t in &f.trees {
            let Some(&cut) = f.cuts.get(&t.id) else {
                continue;
            };
            if cut.uprooted || t.root.distance_squared(c.eye) > 85. * 85. {
                continue;
            }
            damage(m, t, cut);
            if cut.hits >= t.strikes() {
                remains(m, t, cut)
            }
        }
    }
    if highlight {
        if let Some(a) = aimed(&f, c) {
            let t = &f.trees[a.idx];
            if a.felled {
                band(
                    m,
                    a.at + Y * 0.055,
                    a.r + 0.042,
                    0.043,
                    vec3(0.16, 0.79, 0.48),
                    true,
                );
            } else {
                band(
                    m,
                    t.hinge() - Y * 0.25,
                    a.r * 1.2 + 0.044,
                    0.031,
                    vec3(0.95, 0.64, 0.18),
                    true,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn make(seed: u64) -> Forest {
        let mut data = Forest::default();
        for n in 0..2 {
            let root = vec3(n as f32 * 6., 2., 1.);
            let id = world::key(seed, 0x74726565, 0, 0, n);
            data.trees
                .push(Tree::new(id, root, 9., "Fig", vec![(root + Y, 0.31)], None));
        }
        data
    }
    fn click(data: &mut Forest, idx: usize) -> u32 {
        let at = data.trees[idx].root;
        let a = Aim {
            idx,
            at,
            r: 0.31,
            score: 0.,
            felled: data.fallen(&data.trees[idx]),
        };
        strike(data, a, at + Vec3::X * 2.).0
    }
    #[test]
    fn reload_between_hits_and_after_collection_preserves_credits_and_collision() {
        for seed in [405, 2036, 693417] {
            let mut original = make(seed);
            let id = original.trees[0].id;
            assert_eq!(click(&mut original, 0), 0);
            let partial = snapshot(&original);
            let mut fresh = make(seed);
            fresh.trees.swap(0, 1); // e.g. another tile streaming order
            restore(&mut fresh, &partial);
            assert_eq!(fresh.cuts[&id].hits, 1);
            assert_eq!(fresh.trunks().len(), 2);
            assert_eq!(click(&mut fresh, 1), 0);
            assert_eq!(click(&mut fresh, 1), 14);
            assert_eq!(fresh.trunks().len(), 1);
            let log = snapshot(&fresh);
            restore(&mut original, &log);
            assert!(original.fallen(&original.trees[0]));
            assert_eq!(click(&mut original, 0), 3);
            let final_state = snapshot(&original);
            restore(&mut fresh, &final_state);
            assert_eq!(snapshot(&fresh), final_state);
            assert_eq!(click(&mut fresh, 1), 0);
            let cleared = snapshot(&fresh);
            restore(&mut original, &cleared);
            assert!(original.cuts[&id].uprooted);
            assert_eq!(click(&mut original, 0), 0);
            assert_eq!(snapshot(&original), cleared);
            restore(&mut fresh, &Value::Null);
            assert_eq!(fresh.trunks().len(), 2);
            let mut other = make(seed + 1);
            restore(&mut other, &final_state);
            assert!(other.cuts.is_empty());
        }
    }
    #[test]
    fn canopy_exclusion_includes_distant_vines_but_leaves_neighbours_intact() {
        let mut m = Mesh::default();
        let add = |m: &mut Mesh| {
            m.v(Vec3::ZERO, Y, Vec3::ONE, 4., 1.);
        };
        add(&mut m);
        add(&mut m);
        add(&mut m);
        m.block(Vec3::X, 0.33);
        m.block(Vec3::Z, 0.2);
        m.tree_record(17, 1, 1, Vec3::Z, 6., "Fig", None);
        add(&mut m);
        add(&mut m);
        m.tree_detail(1, 4);
        assert_eq!(mask(&m), [false, true, true, false, true]);
        assert_eq!(unchanged(&m.trees, &m.blocks), vec![(Vec3::X, 0.33)]);
    }
}

pub(super) fn review_roots() -> Vec<Vec3> {
    let f = FOREST.read().unwrap();
    let mut candidates: Vec<_> = f
        .plants
        .iter()
        .filter(|p| p.root.y > 0.5 && p.root.y < 30.)
        .collect();
    candidates.sort_by_key(|p| std::cmp::Reverse(p.span.len()));
    candidates.iter().take(4000).map(|p| p.root).collect()
}
pub(super) fn cleared_count() -> usize {
    FOREST.read().unwrap().cleared.len()
}
