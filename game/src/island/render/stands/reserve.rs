//! Placement of the Blender Reserve. Distances in metres. The IDs mirror
//! tools/bake_reserve.py. Entries 16–19 and 20–28 are the extra members of
//! the original side-by-side snag and sapling sets, each with its own pivot.
use super::*;
use crate::island::{
    atoll::Island,
    temples,
    upland::{self, Kind},
};
use std::f32::consts::TAU;

pub(super) const FORMS: usize = 29;
const LABELS: [&str; 16] = [
    "sedge",
    "planter",
    "basalt",
    "flagstone",
    "grass-slab",
    "pinnacle",
    "fir",
    "larch",
    "spruce",
    "autumn",
    "bush",
    "snag",
    "fern",
    "sapling",
    "broadleaf",
    "twisted",
];
const SNAGS: [usize; 5] = [11, 16, 17, 18, 19];
const PINES: [usize; 10] = [13, 20, 21, 22, 23, 24, 25, 26, 27, 28];

fn species(form: usize) -> usize {
    match form {
        16..=19 => 11,
        20..=28 => 13,
        _ => form,
    }
}
fn canopy(kind: usize) -> bool {
    matches!(kind,6..=9|11|13..=15)
}
// The biome under a beach still identifies the inland forest. Never let
// the imported canopy pass seed that forest across the dry-sand layer.
fn coastal_clearance(kind: usize, p: Vec3, up: f32) -> bool {
    if p.y >= 4.61 || crate::island::world::active().generator < 11 {
        return true;
    }
    let survey = crate::island::terrain::littoral();
    if survey.sample(p, up).is_some() {
        return false;
    }
    if !canopy(kind) {
        return true;
    }
    if p.y < 2.8 || matches!(kind, 6..=9 | 13) {
        return false;
    }
    // Check the foot of the canopy on a thin bank between beach and meadow.
    for d in [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z] {
        let a = p + d * 1.35;
        let q = a.with_y(terrain::height(a.x, a.z));
        if survey.sample(q, 1.).is_some_and(|b| b.blend > 0.45) {
            return false;
        }
    }
    true
}
fn habitats(zone: Kind) -> &'static [usize] {
    use Kind::*;
    // Intentional repeated entries bias the predominant species. In
    // particular there are no free-standing pots or conifers in the dunes.
    match zone {
        CloudForest => &[14, 14, 12, 10, 8, 11, 15, 12, 4, 13],
        FernGully => &[12, 12, 10, 11, 14, 12, 4, 2],
        OrchidWood => &[14, 10, 15, 15, 12, 9, 14, 11],
        Grassland => &[0, 0, 10, 4, 3, 14, 11, 6, 7],
        Wildflowers => &[0, 10, 4, 3, 9, 9, 7, 14],
        Savanna => &[14, 14, 11, 10, 2, 3, 0, 9],
        Crags => &[2, 2, 5, 5, 5, 3, 11, 13, 6],
        AlpineMeadow => &[6, 7, 0, 4, 13, 13, 9, 8, 3],
        PineRidge => &[6, 6, 7, 8, 8, 13, 13, 13, 11, 2],
        Dunes => &[0, 0, 0, 3, 2, 10],
        PalmBay => &[12, 10, 10, 0, 14, 3, 4],
        SaltScrub => &[11, 10, 10, 0, 0, 2, 3, 5],
        CliffGarden => &[5, 2, 4, 10, 15, 12, 14, 13],
        Sinkhole => &[12, 12, 15, 11, 14, 10, 4, 2],
        Limestone => &[3, 3, 4, 4, 2, 5, 11, 9],
    }
}
fn height(kind: usize, g: &mut Rng) -> f32 {
    let (lo, hi) = match kind {
        0 => (0.49, 1.27),
        1 => (0.81, 1.05),
        2 => (0.91, 2.28),
        3 | 4 => (1.19, 2.35),
        5 => (1.66, 3.38),
        6 | 7 => (3.84, 6.28),
        8 => (5.98, 8.94),
        9 => (3.92, 6.67),
        10 => (0.98, 2.18),
        11 => (3.46, 6.18),
        12 => (0.76, 1.89),
        13 => (1.45, 3.14),
        14 => (3.81, 6.62),
        15 => (3.79, 6.12),
        _ => unreachable!(),
    };
    g.range(lo, hi)
}
fn radius(kind: usize, size: f32) -> f32 {
    size * match kind {
        6..=8 | 11 => 0.17,
        9 | 14 | 15 => 0.245,
        13 => 0.215,
        0 | 10 | 12 => 0.36,
        _ => 0.48,
    }
}
fn spacing(p: &Plant) -> f32 {
    if p.id >= SCANS {
        radius(species(p.id - SCANS), p.size)
    } else if p.id == 0 {
        p.size * 0.21
    } else {
        p.size * 0.51
    }
}

struct Garden<'a> {
    isle: Island,
    plants: &'a mut Vec<Plant>,
    solids: Vec<(Vec3, f32)>,
    starts: &'a [Vec3],
    counts: [usize; 16],
}
impl Garden<'_> {
    fn put(&mut self, u: f32, v: f32, kind: usize, g: &mut Rng) -> Option<f32> {
        let isle = self.isle;
        if u.hypot(v) > isle.extent() - 1.5 || upland::reserve(isle, u, v) {
            return None;
        }
        let q = isle.point(u, v, 0.);
        let (p, n) = terrain::bed_contact(q.x, q.z);
        let flat = matches!(kind, 3 | 4);
        let slope = if flat {
            0.91
        } else if canopy(kind) {
            0.82
        } else {
            0.76
        };
        if n.y < slope
            || p.y < 0.81
            || !coastal_clearance(kind, p, n.y)
            || p.y > terrain::height(q.x, q.z) + 0.22
            || temples::reserved(p)
            || crate::island::garrison::sites::street(p)
        {
            return None;
        }
        let size = height(kind, g);
        let r = radius(kind, size);
        let gap = if canopy(kind) { 0.42 } else { 0.14 };
        if self
            .starts
            .iter()
            .any(|s| p.distance_squared(*s) < (r + 2.4).powi(2))
            || self
                .plants
                .iter()
                .any(|s| p.distance_squared(s.p) < (r + spacing(s)).powi(2))
            || self
                .solids
                .iter()
                .any(|&(at, n)| p.distance_squared(at) < (r + n + gap).powi(2))
            || clearance::reserved(p, r + gap)
        {
            return None;
        }
        // Probe the physical mesh, not the height approximation. A slab
        // can bridge a small dip, but never leave a bright floating edge.
        let footprint = size
            * match kind {
                3 | 4 => 0.48,
                2 | 5 => 0.42,
                0 | 10 | 12 => 0.25,
                15 => 0.102,
                _ => 0.076,
            };
        // Fit the slab to the measured plane rather than requiring a
        // level field. A signed tag in the shade channel carries two
        // 11-bit slopes. Rocks, lichens and sprigs all share the transform.
        let gradient = if flat {
            vec3(-n.x / n.y, 0., -n.z / n.y)
        } else {
            Vec3::ZERO
        };
        let mut low = p.y;
        let mut high = p.y;
        let rotation = g.range(0., TAU);
        for j in 0..8 {
            let a = rotation + TAU * j as f32 / 8.;
            let axis = vec3(a.cos(), 0., a.sin());
            let at = p + axis * footprint;
            let y = terrain::bed_contact(at.x, at.z).0.y - gradient.dot(at - p);
            low = low.min(y);
            high = high.max(y);
            if high - low
                > size
                    * match kind {
                        3 | 4 => 0.077,
                        2 | 5 => 0.25,
                        0 | 10 | 12 => 0.16,
                        _ => 0.114,
                    }
            {
                return None;
            }
            if j % 2 == 0 && (canopy(kind) || matches!(kind, 2..=5)) {
                let edge = p + axis * (r + 0.14);
                let (x, z) = isle.local(edge);
                if upland::reserve(isle, x, z) || temples::reserved(edge) || crate::island::garrison::sites::street(edge) {
                    return None;
                }
            }
        }
        let form = match kind {
            11 => SNAGS[g.below(SNAGS.len())],
            13 => PINES[g.below(PINES.len())],
            _ => kind,
        };
        let base = match kind {
            0 | 10 | 12 => p.y - 0.029 * size,
            2 | 5 => low - 0.051 * size,
            3 | 4 => low - 0.009 * size,
            _ => low - 0.017 * size,
        };
        self.plants.push(Plant {
            p: p.with_y(base),
            id: SCANS + form,
            a: rotation,
            size,
            shade: if flat {
                let pack = |s: f32| ((s + 0.5) * 2047.).round().clamp(0., 2047.) as u32;
                -((pack(gradient.x) | (pack(gradient.z) << 11)) as f32)
            } else {
                g.range(0.85, 1.17)
            },
        });
        self.counts[kind] += 1;
        Some(size)
    }

    fn fill(&mut self) {
        let isle = self.isle;
        let first = self.plants.len();
        let budget = (isle.extent().powi(2) * 0.0105).round().clamp(44., 119.) as usize;
        for index in 0..8200 {
            let scout = index >= 4400 || self.plants.len() >= first + budget;
            if scout
                && self
                    .counts
                    .iter()
                    .enumerate()
                    .all(|(k, n)| k == 1 || *n > 0)
            {
                break;
            }
            // Candidate seeds isolate rejected or added patches from all
            // other flora and from the random sequence on other islands.
            let mut g = Rng::new(world::key(
                isle.seed,
                0x72657365727665,
                isle.id as i32,
                0,
                index,
            ));
            let u = g.sym() * isle.extent();
            let v = g.sym() * isle.extent();
            if u.hypot(v) > isle.extent() - 1.5 {
                continue;
            }
            let zone = upland::zone(isle, u, v).kind;
            let candidates = habitats(zone);
            let mut kind = candidates[g.below(candidates.len())];
            if scout {
                // Give rarer eligible species a second chance on small
                // islands without forcing a species onto unsuitable ground.
                let offset = g.below(candidates.len());
                let Some(k) = (0..candidates.len())
                    .map(|j| candidates[(j + offset) % candidates.len()])
                    .find(|&k| self.counts[k] == 0)
                else {
                    continue;
                };
                kind = k;
            } else if self.counts[kind] > 0 && g.chance(0.68) {
                let next = candidates[g.below(candidates.len())];
                if self.counts[next] < self.counts[kind] {
                    kind = next;
                }
            }
            let Some(size) = self.put(u, v, kind, &mut g) else {
                continue;
            };
            if scout {
                continue;
            }
            // Regenerating saplings, woodland ground cover and sediment
            // patches spread irregularly. Follow the edge of the same zone.
            let understory = match kind {
                6..=8 | 13 => 13,
                9 | 14 | 15 => 10,
                0 | 10 | 12 => kind,
                11 if candidates.contains(&12) => 12,
                2..=5 if candidates.contains(&0) => 0,
                _ => continue,
            };
            if !candidates.contains(&understory) || !g.chance(0.62) {
                continue;
            }
            let mut angle = g.range(0., TAU);
            for _ in 0..=g.below(4) {
                angle += g.range(1.1, 2.87);
                let distance = radius(kind, size) + g.range(0.82, 2.86);
                let a = u + angle.cos() * distance;
                let b = v + angle.sin() * distance;
                if upland::zone(isle, a, b).kind == zone {
                    self.put(a, b, understory, &mut g);
                }
            }
        }
    }
}

// Rigid envelopes follow the broad shapes of the source geometry.
// Leaves, low flat stones, litter and flexible shrubs can be brushed past.
pub(super) fn harvest(i:usize, plant:&Plant) {
    let kind=species(plant.id-SCANS);
    if canopy(kind){
        let mut balls=Vec::new();
        solid_parts(plant, &mut balls);
        crate::island::logging::stand(i,plant.p,plant.size,LABELS[kind],balls);
    }
}
fn solid_parts(plant: &Plant, balls: &mut Vec<(Vec3, f32)>) {
    let kind = species(plant.id - SCANS);
    let (s, c) = plant.a.sin_cos();
    let h = plant.size;
    let mut ball = |x: f32, y: f32, z: f32, r: f32| {
        balls.push((plant.p + vec3(c * x + s * z, y, c * z - s * x) * h, r * h));
    };
    match kind {
        1 => ball(0., 0.29, 0., 0.30),
        2 => {
            ball(-0.26, 0.13, 0., 0.235);
            ball(0.01, 0.21, 0.01, 0.25);
            ball(0.25, 0.23, -0.03, 0.246);
            ball(0.27, 0.48, -0.025, 0.184);
        }
        5 => {
            ball(0., 0.19, 0., 0.385);
            ball(0., 0.45, -0.01, 0.29);
            ball(-0.064, 0.67, -0.038, 0.211);
            ball(-0.086, 0.857, -0.06, 0.125);
        }
        k if canopy(k) => {
            let r = match k {
                6 => 0.052,
                7 | 8 => 0.063,
                15 => 0.073,
                13 | 14 => 0.036,
                _ => 0.045,
            };
            let trunk_radius = (h * r).clamp(0.105, 0.51);
            let end = (0.42 * h).clamp(1.18, 2.33);
            let count = (end / (trunk_radius * 1.53)).ceil() as usize;
            for i in 0..count {
                let y = (i as f32 + 0.5) * end / count as f32;
                ball(0., y / h, 0., trunk_radius / h);
            }
        }
        _ => (),
    }
}

pub(super) fn generate(plants: &mut Vec<Plant>, blocks: &[(Vec3, f32)]) -> Vec<(Vec3, f32)> {
    let spec = world::active();
    if spec.generator < 11 {
        return vec![];
    }
    let first = plants.len();
    let starts: Vec<_> = (0..8).map(|i| spec.start(i).eye).collect();
    for isle in atoll::islands(spec.seed) {
        let solids = blocks
            .iter()
            .copied()
            .filter(|&(p, r)| {
                p.y + r >= 0.28 && (p.x - isle.o.x).hypot(p.z - isle.o.z) <= isle.extent() + r + 3.
            })
            .collect();
        Garden {
            isle,
            plants,
            solids,
            starts: &starts,
            counts: [0; 16],
        }
        .fill();
    }
    for (i, p) in temples::planters().into_iter().enumerate() {
        let mut g = Rng::new(world::key(spec.seed, 0x706c616e746572, i as i32, 0, 0));
        plants.push(Plant {
            p,
            id: SCANS + 1,
            a: g.range(0., TAU),
            size: height(1, &mut g),
            shade: g.range(0.94, 1.07),
        });
    }
    let mut balls = Vec::new();
    let mut counts = [0u32; 16];
    for p in &plants[first..] {
        counts[species(p.id - SCANS)] += 1;
        solid_parts(p, &mut balls);
    }
    let rows: Vec<_> = LABELS
        .iter()
        .zip(counts)
        .map(|(label, n)| format!("{label}={n}"))
        .collect();
    eprintln!(
        "Reserve {} plants and rocks, {} colliders. {}",
        plants.len() - first,
        balls.len(),
        rows.join(" ")
    );
    balls
}

pub(super) fn views(plants: &[Plant]) -> Vec<(String, Camera)> {
    let mut out = Vec::new();
    for (k, label) in LABELS.iter().enumerate() {
        let mut best: Option<(f32, Camera)> = None;
        for tree in plants
            .iter()
            .filter(|p| p.id >= SCANS && species(p.id - SCANS) == k)
        {
            let size = tree.size;
            let lift = match k {
                0 | 10 | 12 => 0.175,
                3 | 4 => 0.065,
                2 => 0.32,
                _ => 0.46,
            };
            let focus = tree.p + Vec3::Y * size * lift;
            for j in 0..12 {
                let a = tree.a + j as f32 * 2.4;
                let distance = size * if canopy(k) { 1.16 } else { 1.28 };
                let p = tree.p + vec3(a.cos(), 0., a.sin()) * distance;
                let y = tree.p.y
                    + if canopy(k) {
                        (0.45 * size).max(1.45)
                    } else {
                        0.82 * size
                    };
                let eye = p.with_y(y);
                if !terrain::sphere_clear(eye, 0.25) || !clearance::swimmable(eye, 0.19) {
                    continue;
                }
                let mut clear = 0;
                for i in 1..8 {
                    let q = eye.lerp(focus, i as f32 / 10.);
                    if !terrain::sphere_clear(q, 0.06) {
                        break;
                    }
                    if clearance::swimmable(q, 0.055) {
                        clear += 1;
                    }
                }
                if clear < 6 {
                    continue;
                }
                let score = size + clear as f32 * 0.24;
                if best.is_none_or(|(x, _)| score > x) {
                    let mut c = Camera::new();
                    c.look(eye, focus);
                    c.eye = eye;
                    c.float = false;
                    c.fov = 57.;
                    best = Some((score, c));
                }
            }
        }
        if let Some((_, camera)) = best {
            out.push((format!("reserve-{label}"), camera));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reserve_uses_every_source_triangle_and_valid_atlas_charts() {
        let models = baked();
        let mut totals = [0usize; 3];
        let mut materials = std::collections::BTreeSet::new();
        for (i, (verts, idx)) in models[SCANS * 3..].iter().enumerate() {
            totals[i % 3] += idx.len() / 12;
            let mut chart = Vec::with_capacity(verts.len() / 40);
            let mut trunk = false;
            for v in verts.chunks_exact(40) {
                let at = |j: usize| f32::from_le_bytes(v[j * 4..j * 4 + 4].try_into().unwrap());
                let m = at(8) as i32 - 128;
                assert!(matches!(m,30|44|62|72..=76|78|84..=89));
                assert!((0.0..=16777215.0).contains(&at(9)));
                trunk |= matches!(m, 44 | 75 | 76 | 78);
                materials.insert(m);
                chart.push(m);
                let n = vec3(at(3), at(4), at(5));
                assert!((n.length_squared() - 1.).abs() < 0.0001);
                if i / 3 == 1 {
                    // Temple ledges leave a 0.85 m diameter clear patch.
                    assert!(at(0).hypot(at(2)) * 2. * 1.05 <= 0.85);
                    assert!(at(1) * 1.05 <= 1.4);
                }
            }
            assert_eq!(
                trunk,
                canopy(species(i / 3)),
                "form {} tier {}",
                i / 3,
                i % 3
            );
            for tri in idx.chunks_exact(12) {
                let id = |j: usize| {
                    chart[u32::from_le_bytes(tri[j * 4..j * 4 + 4].try_into().unwrap()) as usize]
                };
                assert!(id(0) == id(1) && id(1) == id(2));
            }
        }
        // 64,142 source triangles plus 170 restored trunk faces.
        assert_eq!(totals, [502629, 207150, 64312]);
        assert_eq!(materials.len(), 15);
    }

    #[test]
    fn reserve_models_have_a_habitat_and_soft_foliage_does_not_block_walking() {
        use Kind::*;
        let zones = [
            CloudForest,
            FernGully,
            OrchidWood,
            Grassland,
            Wildflowers,
            Savanna,
            Crags,
            AlpineMeadow,
            PineRidge,
            Dunes,
            PalmBay,
            SaltScrub,
            CliffGarden,
            Sinkhole,
            Limestone,
        ];
        let mut g = Rng::new(12729);
        for f in 0..FORMS {
            let kind = species(f);
            assert_eq!(
                zones.iter().any(|&zone| habitats(zone).contains(&kind)),
                kind != 1
            );
            let plant = Plant {
                p: Vec3::ZERO,
                id: SCANS + f,
                size: height(kind, &mut g),
                a: 1.44,
                shade: 1.,
            };
            let mut colliders = vec![];
            solid_parts(&plant, &mut colliders);
            assert_eq!(
                !colliders.is_empty(),
                canopy(kind) || matches!(kind, 1 | 2 | 5)
            );
            for (p, r) in colliders {
                assert!(r > 0. && p.is_finite());
                assert!(p.x.hypot(p.z) + r < radius(kind, plant.size) + 0.3);
            }
        }
    }
}
