//! Save changes to a seed's ecology without serializing the generated forest.
//! The brush, grass pass, scanned understory and static shrubs share one mask.
//! New trees and grass enter the same instancing and LOD paths as wild plants.
use super::{construction, logging, terrain, world, Camera, Mesh};
use glam::{vec3, Vec3};
use serde_json::{json, Value};
use std::sync::{
    atomic::{AtomicU8, Ordering},
    Arc, LazyLock, RwLock,
};

pub(super) const CAP: usize = 384;
pub(super) const GRASS_TUFTS: usize = 13;
const BRUSH: f32 = 1.14;
const TREE_TIME: f32 = 90.;
const GRASS_TIME: f32 = 15.;
const MAX_MARKS: usize = 8192;
const HERBS: u8 = 1;
const TIMBER: u8 = 2;
const Y: Vec3 = Vec3::Y;
const GRID: i32 = 132;
const CELL: f32 = 4.;

// The same 4 m bins index the immutable population and the saved brush marks.
// Most cells are empty, so a renderer query usually costs just one array read.
fn axis(x: f32) -> i32 {
    ((x / CELL).floor() as i32 + GRID / 2).clamp(0, GRID - 1)
}
fn cell(x: i32, z: i32) -> usize {
    (z * GRID + x) as usize
}
fn bucket(p: Vec3) -> usize {
    cell(axis(p.x), axis(p.z))
}
fn cells(p: Vec3, r: f32) -> impl Iterator<Item = usize> {
    (axis(p.z - r)..=axis(p.z + r))
        .flat_map(move |z| (axis(p.x - r)..=axis(p.x + r)).map(move |x| cell(x, z)))
}
fn buckets<T>() -> Vec<Vec<T>> {
    (0..GRID * GRID).map(|_| Vec::new()).collect()
}
fn usable(p: Vec3) -> bool {
    p.is_finite() && p.x.abs().max(p.z.abs()) < 260. && (-16.0..=112.).contains(&p.y)
}
fn shade(key: u64) -> f32 {
    (world::mix(key) >> 40) as f32 / 16777216.
}

struct Roots {
    at: Vec<Vec<Vec3>>,
}
impl Default for Roots {
    fn default() -> Self {
        Self { at: buckets() }
    }
}
static ROOTS: LazyLock<RwLock<Roots>> = LazyLock::new(Default::default);
pub(super) fn reset_roots() {
    let mut roots = ROOTS.write().unwrap();
    for bucket in &mut roots.at {
        bucket.clear()
    }
    drop(roots);
    // Mesh installation is the boundary between resident world slots. The
    // owner loads its settlement after both sets of vegetation have uploaded.
    load(&Value::Null);
}
pub(super) fn register(roots: impl Iterator<Item = Vec3>) {
    let mut grid = ROOTS.write().unwrap();
    for p in roots {
        if usable(p) && p.y > 0.02 {
            grid.at[bucket(p)].push(p);
        }
    }
}
#[derive(Clone, Copy)]
struct Mark {
    at: Vec3,
    r: f32,
}
impl Mark {
    fn covers(self, p: Vec3) -> bool {
        let d = p - self.at;
        d.y.abs() < self.r * 0.83 + 0.26 && d.with_y(0.).length_squared() <= self.r * self.r
    }
    fn inside(self, prior: Self) -> bool {
        let d = self.at - prior.at;
        (d.with_y(0.).length() + self.r <= prior.r) && (d.y.abs() + self.r * 0.83 <= prior.r * 0.83)
    }
}
#[derive(Clone)]
pub(super) struct Ground {
    pub revision: u64,
    marks: Vec<Mark>,
    index: Vec<Vec<u16>>,
}
impl Default for Ground {
    fn default() -> Self {
        Self {
            revision: 1,
            marks: Vec::new(),
            index: buckets(),
        }
    }
}
impl Ground {
    pub fn empty(&self) -> bool {
        self.marks.is_empty()
    }
    pub fn contains(&self, p: Vec3) -> bool {
        !self.marks.is_empty()
            && self.index[bucket(p)]
                .iter()
                .any(|&id| self.marks[id as usize].covers(p))
    }
    fn mark(&mut self, cut: Mark) -> bool {
        if !usable(cut.at) || !(0.12..=4.).contains(&cut.r) || self.marks.len() >= MAX_MARKS {
            return false;
        }
        if self.index[bucket(cut.at)]
            .iter()
            .any(|&id| cut.inside(self.marks[id as usize]))
        {
            return false;
        }
        for k in cells(cut.at, cut.r) {
            self.index[k].push(self.marks.len() as u16)
        }
        self.marks.push(cut);
        self.revision = self.revision.wrapping_add(1);
        true
    }
}
pub(super) fn mask() -> Arc<Ground> {
    Arc::clone(&GARDEN.read().unwrap().ground)
}
static DIRTY: AtomicU8 = AtomicU8::new(0);
fn changed(bits: u8) {
    DIRTY.fetch_or(bits, Ordering::Release);
}
pub(super) fn changes() -> (bool, bool) {
    let bits = DIRTY.swap(0, Ordering::AcqRel);
    (bits & HERBS != 0, bits & TIMBER != 0)
}

#[derive(Clone, Copy)]
pub(super) struct TreePose {
    pub flex: [[f32; 4]; 2],
    pub at: Vec3,
    pub height: f32,
    pub form: usize,
    pub rotation: f32,
    pub tint: f32,
}
#[derive(Clone, Copy)]
pub(super) struct Blade {
    on_road: bool,
    pub p: Vec3,
    pub n: Vec3,
    pub salt: f32,
    pub form: usize,
    pub angle: f32,
}
// Only called when scattering a new planting or restoring a save. The
// courtyard list is built once per patch, never once per blade or frame.
fn sowing_mask(at: Vec3) -> impl Fn(Vec3) -> bool {
    use super::{atoll, borough, garrison::sites, upland};
    let spec = world::active();
    let district = (spec.generator >= 13)
        .then(|| {
            terrain::districts()
                .into_iter()
                .find(|d| d.distance(at) < 1.)
        })
        .flatten();
    let plots = district
        .map(|_| borough::grass_reservations())
        .unwrap_or_default();
    move |p| {
        if district.is_some_and(|d| d.distance(p) < 0.) {
            // Mature sown blades reach farther than the village grass.
            if sites::paved(p, &plots, 0.48) || sites::trail_wear(p) >= sites::GRASS_WEAR_LIMIT {
                return true;
            }
        } else if sites::wild_grass_blocked(p) {
            return true;
        }
        spec.generator >= 10
            && atoll::near(spec.seed, p.x, p.z).is_some_and(|isle| {
                let (u, v) = isle.local(p);
                upland::path_wear(isle, u, v) >= upland::GRASS_TREAD
            })
    }
}
struct Planting {
    at: Vec3,
    tree: bool,
    age: f32,
    hits: u8,
    wound: Option<logging::Cut>,
    key: u64,
    // Grass is scattered once on the actual triangles, not projected onto a
    // horizontal disc. Tuft transforms are derived data, not part of the save.
    blades: Vec<Blade>,
}
impl Planting {
    fn new(at: Vec3, tree: bool, age: f32, hits: u8, key: u64) -> Self {
        let mut blades = Vec::new();
        if !tree {
            let on_road = sowing_mask(at);
            for i in 0..GRASS_TUFTS {
                let k = world::mix(key ^ i as u64);
                let a = shade(key) * 6.2831855 + i as f32 * 2.3999631;
                let d = (i as f32).sqrt() * (0.119 + shade(k) * 0.026);
                let foot = at + vec3(d * a.cos(), 0., d * a.sin());
                let (p, n) = terrain::bed_contact(foot.x, foot.z);
                if n.y < 0.58 || (p.y - at.y).abs() > 0.48 || p.y < 0.20 {
                    continue;
                }
                blades.push(Blade {
                    on_road: on_road(p),
                    p,
                    n,
                    salt: shade(k ^ 1),
                    form: if i % 5 == 2 { 3 } else { 0 } + (k % 3) as usize,
                    angle: a + shade(k ^ 2) * 1.74,
                });
            }
        }
        Self {
            at,
            tree,
            age,
            hits,
            wound: (hits > 0).then(|| logging::Cut::decode(hits, hits == 3, &Value::Null)),
            key,
            blades,
        }
    }
    fn ready_at(&self) -> f32 {
        if self.tree {
            TREE_TIME
        } else {
            GRASS_TIME
        }
    }
    fn grown(&self) -> bool {
        self.age >= self.ready_at()
    }
    fn height(&self) -> f32 {
        let t = (self.age / TREE_TIME).clamp(0., 1.);
        0.46 + (4.02 + 1.68 * shade(self.key)) * t * (1.54 - 0.54 * t)
    }
    fn radius(&self) -> f32 {
        (self.height() * 0.041).clamp(0.061, 0.256)
    }
    fn collision_stage(&self) -> u8 {
        if !self.tree || self.hits >= 3 || self.height() < 1.3 {
            0
        } else {
            (self.height() * 1.25).floor() as u8
        }
    }
    fn pose(&self) -> TreePose {
        // Exposed uplands favour the conifer scans. Near the high tide
        // line the tree is more often a broadleaf or a wind-trained crown.
        let form = match (self.at.y > 12., self.key % 6) {
            (true, 0..=2) => 8,
            (true, 3..=4) => 7,
            (_, 0) => 15,
            (_, 1) => 9,
            _ => 14,
        };
        let height = self.height();
        TreePose {
            flex: self.wound.map_or([[0.; 4]; 2], |c| {
                c.direction_and_angle(&logging::Tree::crop(self.at, self.height(), self.key))
            }),
            at: self.at - Y * (height * 0.018 + 0.018),
            height,
            form,
            rotation: shade(self.key ^ 813) * std::f32::consts::TAU,
            tint: 0.86 + 0.23 * shade(self.key ^ 742),
        }
    }
}
#[derive(Default)]
struct Garden {
    ground: Arc<Ground>,
    plants: Vec<Planting>,
    harvest: u32,
}
static GARDEN: LazyLock<RwLock<Garden>> = LazyLock::new(Default::default);
fn encode(s: &Garden) -> Value {
    let cuts: Vec<_> = s
        .ground
        .marks
        .iter()
        .map(|c| json!([c.at.to_array().map(f32::to_bits), c.r.to_bits()]))
        .collect();
    let crops: Vec<_> = s
        .plants
        .iter()
        .map(|p| {
            json!([
                p.at.to_array().map(f32::to_bits),
                p.tree,
                p.age.to_bits(),
                p.hits,
                p.key,
                p.wound.map(|c| c.encode())
            ])
        })
        .collect();
    json!({"cuts":cuts,"crops":crops,"harvest":s.harvest})
}
pub(super) fn save() -> Value {
    encode(&GARDEN.read().unwrap())
}
fn point(v: &Value) -> Option<Vec3> {
    let q = Vec3::from_array(
        serde_json::from_value::<[u32; 3]>(v.clone())
            .ok()?
            .map(f32::from_bits),
    );
    usable(q).then_some(q)
}
fn from_bits(v: &Value) -> Option<f32> {
    let n = f32::from_bits(v.as_u64()?.try_into().ok()?);
    n.is_finite().then_some(n)
}
fn decode(v: &Value) -> Garden {
    let mut s = Garden::default();
    s.harvest = v["harvest"].as_u64().unwrap_or_default() as u32;
    for row in v["cuts"].as_array().into_iter().flatten().take(MAX_MARKS) {
        let (Some(at), Some(r)) = (point(&row[0]), from_bits(&row[1])) else {
            continue;
        };
        Arc::make_mut(&mut s.ground).mark(Mark { at, r });
    }
    for row in v["crops"].as_array().into_iter().flatten().take(CAP) {
        let (Some(at), Some(tree), Some(age), Some(hits), Some(key)) = (
            point(&row[0]),
            row[1].as_bool(),
            from_bits(&row[2]),
            row[3].as_u64(),
            row[4].as_u64(),
        ) else {
            continue;
        };
        if hits > 3
            || (!tree && hits > 0)
            || at.y < 0.30
            || age < 0.
            || age > if tree { TREE_TIME } else { GRASS_TIME }
            || s.plants.iter().any(|q| q.at.distance_squared(at) < 0.20)
        {
            continue;
        }
        let mut p = Planting::new(at, tree, age, hits as u8, key);
        if tree && hits > 0 {
            let mut cut = logging::Cut::decode(hits as u8, hits == 3, &row[5]);
            // Earlier planted trees paid their full yield at felling.
            if hits == 3 && row[5][6].is_null() {
                cut.close()
            }
            p.wound = Some(cut);
        }
        if tree || !p.blades.is_empty() {
            s.plants.push(p)
        }
    }
    s
}
pub(super) fn load(v: &Value) {
    let mut next = decode(v);
    let mut s = GARDEN.write().unwrap();
    Arc::make_mut(&mut next.ground).revision = s.ground.revision.wrapping_add(1);
    *s = next;
    changed(HERBS | TIMBER);
}
pub(super) fn tick(dt: f32) {
    if !dt.is_finite() || dt <= 0. {
        return;
    }
    let mut s = GARDEN.write().unwrap();
    for p in &mut s.plants {
        if p.grown() {
            continue;
        }
        let prev = p.collision_stage();
        p.age = (p.age + dt).min(p.ready_at());
        if prev != p.collision_stage() {
            changed(TIMBER);
        }
    }
}
// Only materialize orchard contacts while a trunk is actually moving.
// Do not reacquire the woodland lock from inside this scope.
pub(super) fn in_motion(dt: f32, forest_active: bool) -> bool {
    let mut g = GARDEN.write().unwrap();
    let active = forest_active || g.plants.iter().any(|p| p.wound.is_some_and(|c| c.moving()));
    for tree in &mut g.plants {
        // Only standing mature and falling trees join the physics sweep.
        // Advance settled bundle animation even as another tree comes down.
        let swept = active && tree.grown();
        if let Some(c) = &mut tree.wound {
            if !swept || tree.hits == 3 && !c.moving() {
                c.age = (c.age + dt).min(99.)
            }
        }
    }
    active
}
// Settled crops keep their harvest state in the garden save. Use the
// same target and pickup paths as the native forest.
pub(super) fn fallen() -> Vec<(logging::Tree, logging::Cut)> {
    GARDEN
        .read()
        .unwrap()
        .plants
        .iter()
        .filter_map(|p| {
            let cut = p.wound?;
            (p.tree && p.hits == 3 && !cut.collected() && !cut.moving())
                .then(|| (logging::Tree::crop(p.at, p.height(), p.key), cut))
        })
        .collect()
}
pub(super) fn take_wood(t: &logging::Tree, i: usize) -> u32 {
    let mut g = GARDEN.write().unwrap();
    let Some(p) = g
        .plants
        .iter_mut()
        .find(|p| p.tree && p.key == t.id && p.hits == 3)
    else {
        return 0;
    };
    p.wound.as_mut().map_or(0, |c| c.take(t, i))
}
pub(super) fn orchard() -> Vec<(logging::Tree, Option<logging::Cut>)> {
    GARDEN
        .read()
        .unwrap()
        .plants
        .iter()
        .filter(|p| p.tree && p.grown() && (p.hits < 3 || p.wound.is_some_and(|c| c.moving())))
        .map(|p| (logging::Tree::crop(p.at, p.height(), p.key), p.wound))
        .collect()
}
pub(super) fn apply_impacts(updates: &[(u64, logging::Cut)]) {
    if updates.is_empty() {
        return;
    }
    let mut s = GARDEN.write().unwrap();
    for (key, cut) in updates {
        if let Some(tree) = s.plants.iter_mut().find(|p| p.tree && p.key == *key) {
            if tree.hits != cut.hits || tree.wound.is_some_and(|c| c.whole() != cut.whole()) {
                changed(TIMBER);
            }
            tree.hits = cut.hits;
            tree.wound = Some(*cut);
        }
    }
}
pub(super) fn trunks() -> Vec<(Vec3, f32)> {
    let mut out = Vec::new();
    for p in &GARDEN.read().unwrap().plants {
        if p.collision_stage() == 0 {
            continue;
        }
        let r = p.radius().max(0.103);
        let h = (p.height() * 0.55).min(2.28);
        let count = (h / (1.52 * r)).ceil() as usize;
        for i in 0..count {
            out.push((p.at + Y * (h * (i as f32 + 0.5) / count as f32), r));
        }
    }
    out
}
pub(super) fn trees() -> Vec<TreePose> {
    GARDEN
        .read()
        .unwrap()
        .plants
        .iter()
        .filter(|p| p.tree && (p.hits < 3 || p.wound.is_some_and(|c| c.moving() || c.whole())))
        .map(Planting::pose)
        .collect()
}
pub(super) fn grass(mut draw: impl FnMut(&Blade, f32)) {
    for p in &GARDEN.read().unwrap().plants {
        if p.tree {
            continue;
        }
        // Keep old crops recoverable with the brush even when a road
        // covers their entire patch.
        for b in p.blades.iter().filter(|b| !b.on_road) {
            let scale = 0.23 + 0.77 * (p.age / GRASS_TIME).clamp(0., 1.);
            draw(b, scale * (0.37 + 0.32 * b.salt));
        }
    }
}

pub(super) fn protects(p: Vec3, radius: f32) -> bool {
    GARDEN.read().unwrap().plants.iter().any(|tree| {
        let d = tree.at - p;
        tree.tree
            && tree.hits < 3
            && d.y.abs() < radius + 1.4
            && d.with_y(0.).length_squared() < (radius + tree.radius()).powi(2)
    })
}
fn ready_site(p: Vec3, tree: bool) -> Result<Vec3, &'static str> {
    if !usable(p) {
        return Err("Aim at soil");
    }
    let (root, n) = terrain::bed_contact(p.x, p.z);
    if (root.y - p.y).abs() > 0.18 || (terrain::floor(root.x, root.z) - root.y).abs() > 0.16 {
        return Err("Plant on open soil, away from rock");
    }
    if root.y < if tree { 0.54 } else { 0.31 } {
        return Err("Plant above the high tide line");
    }
    if n.y < if tree { 0.84 } else { 0.66 } {
        return Err("Choose flatter ground");
    }
    let reach = if tree { 1.36 } else { 0.48 };
    if construction::footprints().iter().any(|q| {
        (*q - root).with_y(0.).abs().max_element() < 1.6 + reach && (q.y - root.y).abs() < 7.
    }) {
        return Err("Move away from the deck");
    }
    if terrain::in_temple(root) || !terrain::safe(root + Y * 0.34) {
        return Err("No soil here");
    }
    if tree && logging::protects(root, 1.78) {
        return Err("Leave room for a crown");
    }
    Ok(root)
}
fn clearance(s: &Garden, at: Vec3, tree: bool) -> Result<(), &'static str> {
    if s.plants.len() >= CAP {
        return Err("Planting limit reached");
    }
    if s.plants.iter().any(|v| {
        let extent = match (tree, v.tree) {
            (true, true) => 2.45,
            (false, false) => 0.74,
            _ => 0.83,
        };
        (v.at - at).with_y(0.).length_squared() < extent * extent && (at.y - v.at.y).abs() < 2.5
    }) {
        return Err("Leave a little more room");
    }
    Ok(())
}
fn prepare_planting(p: Vec3, tree: bool) -> Result<Planting, &'static str> {
    let at = ready_site(p, tree)?;
    let harvest = {
        let s = GARDEN.read().unwrap();
        clearance(&s, at, tree)?;
        s.harvest
    };
    let seed = world::key(
        world::active().seed,
        0x67726f77,
        (at.x * 128.).round() as i32,
        (at.z * 128.).round() as i32,
        harvest as u64,
    );
    let planting = Planting::new(at, tree, 0., 0, seed);
    if !tree && planting.blades.first().is_some_and(|b| b.on_road) {
        return Err("Sow off the road on open soil");
    }
    if !tree && planting.blades.iter().filter(|b| !b.on_road).count() < 5 {
        return Err("Find a wider patch of soil");
    }
    Ok(planting)
}
pub(super) fn preview(p: Vec3, tree: bool) -> Result<(), &'static str> {
    prepare_planting(p, tree).map(|_| ())
}
pub(super) fn plant(p: Vec3, tree: bool) -> Result<(), &'static str> {
    let planting = prepare_planting(p, tree)?;
    let mut s = GARDEN.write().unwrap();
    clearance(&s, planting.at, tree)?;
    s.plants.push(planting);
    if tree {
        changed(TIMBER)
    }
    Ok(())
}

// Harvest only roots still visible on this soil. A second swing on the same
// patch has no yield. The sequence is deterministic across a save/reload.
pub(super) fn clear(p: Vec3) -> Result<bool, &'static str> {
    if !usable(p) {
        return Err("Aim at plants within reach");
    }
    let tiles = construction::footprints();
    let soil = terrain::digging::mask();
    let cut = Mark { at: p, r: BRUSH };
    let mut s = GARDEN.write().unwrap();
    let wild = {
        let native = ROOTS.read().unwrap();
        cells(p, BRUSH).any(|k| {
            native.at[k].iter().any(|&q| {
                cut.covers(q)
                    && !s.ground.contains(q)
                    && !construction::covered(&tiles, q)
                    && !soil.as_ref().is_some_and(|mask| mask.contains(q))
            })
        })
    };
    let seeded = s
        .plants
        .iter()
        .any(|crop| !crop.tree && crop.grown() && cut.covers(crop.at));
    if wild && !Arc::make_mut(&mut s.ground).mark(cut) {
        return Err("This plot cannot be cleared further");
    }
    let n = s.plants.len();
    s.plants.retain(|v| v.tree || !cut.covers(v.at));
    if !wild && s.plants.len() == n {
        return Err("Aim at uncut grass or brush");
    }
    if wild {
        changed(HERBS)
    }
    if !wild && !seeded {
        return Ok(false);
    }
    let key = world::mix(world::active().seed ^ 0x4772617373);
    let harvest = s.harvest as u64;
    s.harvest = s.harvest.wrapping_add(1);
    // Each group of three cuts contains one seed, without a fixed rhythm.
    Ok(world::mix(key ^ ((harvest / 3).wrapping_mul(0x956ab))) % 3 == harvest % 3)
}
pub(super) fn disturb(p: Vec3, radius: f32) {
    if !usable(p) || !radius.is_finite() || radius <= 0. {
        return;
    }
    let cut = Mark {
        at: p,
        r: radius.clamp(0.12, 4.),
    };
    let mut s = GARDEN.write().unwrap();
    s.plants.retain(|v| {
        v.tree && (v.hits < 3 || v.wound.is_some_and(|c| !c.collected() || c.moving()))
            || !cut.covers(v.at)
    });
    let native = ROOTS.read().unwrap();
    let affected = cells(p, cut.r).any(|k| {
        native.at[k]
            .iter()
            .any(|&q| cut.covers(q) && !s.ground.contains(q))
    });
    if affected && Arc::make_mut(&mut s.ground).mark(cut) {
        changed(HERBS)
    }
}
fn target(s: &Garden, c: Camera) -> Option<(usize, Vec3, f32)> {
    target_if(s, c, terrain::safe)
}
fn target_if(s: &Garden, c: Camera, clear: impl Fn(Vec3) -> bool) -> Option<(usize, Vec3, f32)> {
    let dir = c.dir();
    let mut best: Option<(usize, Vec3, f32)> = None;
    for (i, plant) in s.plants.iter().enumerate() {
        if !plant.tree
            || c.eye.distance_squared(plant.at) > 64.
            || (plant.hits == 3 && plant.wound.is_some_and(|c| !c.collected() || c.moving()))
        {
            continue;
        }
        let h = if plant.hits == 3 {
            0.30
        } else {
            (plant.height() * 0.77).min(2.55)
        };
        let r = plant.radius();
        let count = (h / 0.18).ceil() as i32;
        for j in 1..=count {
            let p = plant.at + Y * (h * j as f32 / count as f32);
            let ray = p - c.eye;
            let t = ray.dot(dir);
            if !(0.08..=5.8).contains(&t) {
                continue;
            }
            let miss = ray.cross(dir).length();
            let tolerance = 0.13 + 0.052 * t;
            if miss > r + tolerance {
                continue;
            }
            let score = (miss - r).max(0.) / tolerance + 0.124 * t;
            if best.is_some_and(|(_, _, prior)| prior <= score) {
                continue;
            }
            if (1..(ray.length() * 3.) as usize)
                .any(|k| !clear(c.eye + ray.normalize_or_zero() * (k as f32 / 3.)))
            {
                continue;
            }
            best = Some((i, p, score));
        }
    }
    best
}
pub(super) fn aim(c: Camera) -> Option<(Vec3, String)> {
    let s = GARDEN.read().unwrap();
    let (i, p, _) = target(&s, c)?;
    let v = &s.plants[i];
    let label = if v.hits == 3 {
        "Remove stump".into()
    } else if !v.grown() {
        format!(
            "Sapling   {} s until mature   •   Two cuts to uproot",
            (TREE_TIME - v.age).ceil() as usize
        )
    } else {
        format!("Grown tree   {}/3 cuts", v.hits)
    };
    Some((p, label))
}
pub(super) fn fell(c: Camera, edge: bool) -> Option<(u32, String)> {
    let mut s = GARDEN.write().unwrap();
    let (i, _, _) = target(&s, c)?;
    let p = &mut s.plants[i];
    if p.hits == 3 {
        s.plants.remove(i);
        return Some((0, "Stump cleared".into()));
    }
    p.hits += 1;
    let away = (p.at - c.eye).with_y(0.).normalize_or(Vec3::Z);
    p.wound
        .get_or_insert_with(Default::default)
        .contact(p.hits, away, p.hits == 3);
    if !p.grown() {
        if p.hits == 2 {
            s.plants.remove(i);
            changed(TIMBER);
            return Some((0, "Sapling uprooted".into()));
        }
        return Some((
            0,
            "Young sapling. Strike again to uproot without timber.".into(),
        ));
    }
    if p.hits == 3 {
        if let Some(cut) = p.wound.as_mut() {
            cut.sharpened(edge)
        }
        changed(TIMBER);
        return Some((0, "Tree felled   Chop the fallen trunk twice".into()));
    }
    Some((0, format!("Grown tree   {}/3 cuts", p.hits)))
}

// A split stake beside young trees marks a successful planting even before
// there is a large canopy. The tree itself is drawn via stands and shadows.
pub(super) fn draw(m: &mut Mesh, c: Camera) {
    let bark = vec3(0.38, 0.214, 0.111);
    let cut = vec3(0.74, 0.49, 0.24);
    for tree in &GARDEN.read().unwrap().plants {
        if !tree.tree || tree.at.distance_squared(c.eye) > 38. * 38. {
            continue;
        }
        let at = tree.at;
        let h = tree.height();
        let r = tree.radius();
        if let Some(cut) = tree.wound {
            let model = logging::Tree::crop(tree.at, tree.height(), tree.key);
            logging::damage(m, &model, cut);
            if tree.hits == 3 {
                logging::remains(m, &model, cut, c);
                continue;
            }
        }
        if tree.hits == 3 {
            logging::cylinder(m, at - Y * 0.16, at + Y * 0.28, r * 1.2, r, bark, 13, true);
            continue;
        }
        if h < 1.6 {
            let angle = shade(tree.key ^ 521) * std::f32::consts::TAU;
            let axis = vec3(angle.sin(), 0., angle.cos());
            let base = at + axis * 0.14;
            let top = base + Y * 0.44 - axis * 0.053;
            logging::cylinder(m, base - Y * 0.15, top, 0.021, 0.017, cut, 6, false);
            logging::cylinder(
                m,
                top,
                top + Y * 0.04 - axis * 0.006,
                0.017,
                0.004,
                cut * 1.18,
                6,
                false,
            );
            for y in [0.245, 0.278] {
                let tie = base + Y * y - axis * 0.034;
                logging::cylinder(
                    m,
                    tie,
                    tie + Y * 0.021,
                    0.029,
                    0.029,
                    vec3(0.54, 0.37, 0.16),
                    7,
                    false,
                );
            }
        }
    }
}

// Camera::look attaches any above-water viewpoint to the moving sea.
// The walking test must keep its eye at the surveyed ground height.
fn face_on_foot(c: &mut Camera, target: Vec3) {
    let d = (target - c.eye).normalize();
    c.yaw = d.x.atan2(-d.z);
    c.pitch = d.y.asin();
    c.float = false;
    c.motion.foot = true;
}

// Real-world smoke-test entry point. The call site uses a temporary world
// directory. Restore the garden even when a check fails.
pub(super) fn review_cycle() -> Result<(), String> {
    if std::env::var_os("MOONVEIL_WORLD_DIR").is_none() {
        return Err("Use an isolated world for the planting test".into());
    }
    let old = save();
    let check = (|| {
        let candidates = {
            let grid = ROOTS.read().unwrap();
            // Check several islands and all elevations without a huge copy.
            grid.at
                .iter()
                .flat_map(|v| v.iter().step_by(23).copied())
                .filter(|p| p.y > 1.)
                .collect::<Vec<_>>()
        };
        // Select a patch with space to stand on the same terrace. The first
        // registered grass blade can be on an isolated shelf beside a drop.
        let (at, mut c) = candidates
            .into_iter()
            .find_map(|p| {
                let at = ready_site(p, true).ok()?;
                let mut probe = Garden::default();
                probe
                    .plants
                    .push(Planting::new(at, true, TREE_TIME, 0, world::active().seed));
                for radius in [1.6, 1.95, 2.4, 1.25] {
                    for i in 0..12 {
                        let (x, z) = (i as f32 * std::f32::consts::TAU / 12.).sin_cos();
                        let (floor, normal) =
                            terrain::bed_contact(at.x + x * radius, at.z + z * radius);
                        let eye = floor + Y * 1.62;
                        if normal.y < 0.74 || (floor.y - at.y).abs() > 0.62 || !terrain::safe(eye) {
                            continue;
                        }
                        let mut c = Camera::new();
                        c.eye = eye;
                        face_on_foot(&mut c, at + Y * 0.27);
                        probe.plants[0].hits = 3;
                        if target(&probe, c).is_none() {
                            continue;
                        }
                        face_on_foot(&mut c, at + Y * 1.18);
                        if target(&probe, c).is_some() {
                            continue;
                        }
                        probe.plants[0].hits = 0;
                        if target(&probe, c).is_some() {
                            return Some((at, c));
                        }
                    }
                }
                None
            })
            .ok_or("No accessible plot for the planted trunk and stump")?;
        clear(at)?;
        if clear(at).is_ok() {
            return Err("Duplicate harvest".into());
        }
        plant(at, false)?;
        tick(GRASS_TIME);
        if !GARDEN.read().unwrap().plants.iter().any(|q| {
            !q.tree && q.at.distance_squared(at) < 0.01 && q.grown() && !q.blades.is_empty()
        }) {
            return Err("Seeded grass did not reach maturity".into());
        }
        clear(at)?;
        plant(at, true)?;
        let height = || {
            trees()
                .iter()
                .find(|v| v.at.with_y(0.).distance_squared(at.with_y(0.)) < 0.01)
                .map_or(0., |p| p.height)
        };
        let start = height();
        tick(TREE_TIME * 0.5);
        let midway = height();
        let saved = save();
        load(&Value::Null);
        load(&saved);
        if save() != saved || height() != midway || !mask().contains(at) {
            return Err("Plant or cut changed on load".into());
        }
        tick(TREE_TIME * 0.5);
        let end = height();
        if !(start > 0.2 && start < midway && midway < end && end > 4. && protects(at, 0.1)) {
            return Err("Tree failed to grow".into());
        }
        if aim(c).is_none() {
            return Err("Mature tree missing at planting site".into());
        }
        let mut gained = 0;
        for _ in 0..3 {
            gained += fell(c, false).ok_or("Missed planted trunk")?.0;
        }
        if gained != 0 || protects(at, 0.1) || aim(c).is_some() {
            return Err("Harvest paid twice or left a collider".into());
        }
        // Test split progress on the actual garden record. The planted
        // physics test uses an isolated tree to avoid disturbing neighbouring
        // native trees in the smoke-test world.
        let mut model = GARDEN
            .read()
            .unwrap()
            .plants
            .iter()
            .find(|p| p.tree && p.at.distance_squared(at) < 0.01)
            .map(|p| {
                (
                    logging::Tree::crop(p.at, p.height(), p.key),
                    p.wound.unwrap(),
                )
            })
            .ok_or("Missing planted tree")?;
        logging::review_crop(&mut model)?;
        apply_impacts(&[(model.0.id, model.1)]);
        gained += take_wood(&model.0, 0);
        let partial = save();
        load(&partial);
        if take_wood(&model.0, 0) != 0 {
            return Err("Paid planted log twice".into());
        }
        gained += take_wood(&model.0, 1);
        if !(7..=10).contains(&gained) {
            return Err("Incorrect crop yield".into());
        }
        face_on_foot(&mut c, at + Y * 0.27);
        if fell(c, false).ok_or("Missed planted stump")?.0 != 0 || aim(c).is_some() {
            return Err("Stump paid timber or was not removed".into());
        }
        eprintln!("GARDEN PASS  seed {}  grass cut  sapling {start:.2} / {midway:.2} / {end:.2} m  timber {gained}",world::active().seed);
        Ok(())
    })();
    load(&old);
    check
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn felling_changes_the_aim_point_to_the_remaining_stump() {
        let at = vec3(-22.3, 3.7, 45.8);
        for key in world::SEEDS {
            let mut s = Garden::default();
            s.plants.push(Planting::new(at, true, TREE_TIME, 0, key));
            let mut c = Camera::new();
            c.eye = at + Y * 1.18 + Vec3::Z * 0.8;
            c.pitch = 0.;
            c.yaw = 0.;
            for hits in 0..3 {
                s.plants[0].hits = hits;
                assert!(target_if(&s, c, |_| true).is_some());
            }
            s.plants[0].hits = 3;
            assert!(target_if(&s, c, |_| true).is_none());
            let eye = c.eye;
            face_on_foot(&mut c, at + Y * 0.27);
            assert_eq!(c.eye, eye);
            let (_, p, _) = target_if(&s, c, |_| true).expect("stump within reach");
            assert!(p.y - at.y <= 0.301);
            assert!(target_if(&s, c, |_| false).is_none());
        }
    }
    #[test]
    fn brush_crosses_bin_seams_but_not_other_terraces() {
        let mut m = Ground::default();
        let brush = Mark {
            at: vec3(-4.01, 4., 3.98),
            r: BRUSH,
        };
        assert!(m.mark(brush));
        assert!(!m.mark(brush));
        assert!(m.contains(vec3(-3.89, 4.31, 4.24)));
        assert!(!m.contains(vec3(-3.89, 7.31, 4.24)));
        assert!(!m.contains(vec3(-2.1, 4.31, 4.24)));
    }
    #[test]
    fn planted_tree_and_ground_survive_roundtrip() {
        let mut s = Garden::default();
        let root = vec3(29.24, 1.61, -18.4);
        Arc::make_mut(&mut s.ground).mark(Mark { at: root, r: BRUSH });
        s.plants.push(Planting::new(root, true, 18.46, 1, 4532));
        s.harvest = 27;
        let encoded = encode(&s);
        let restored = decode(&encoded);
        assert!(restored.ground.contains(root));
        assert_eq!(encode(&restored), encoded);
        assert_eq!(restored.plants[0].pose().height, s.plants[0].height());
    }
    #[test]
    fn malformed_plots_do_not_spawn() {
        let bad = json!({"cuts":[[[0,0,0],f32::NAN.to_bits()]],"crops":[[[0,1.4f32.to_bits(),0],true,3.2f32.to_bits(),47,842],null,[[f32::INFINITY.to_bits(),1,0],true,0,0,0]]});
        let s = decode(&bad);
        assert!(s.ground.empty() && s.plants.is_empty());
    }
}
