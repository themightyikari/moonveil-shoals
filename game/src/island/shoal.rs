//! Compact geometry is used only while surveying collision envelopes.
//! The renderer gets swimmers in world space and draws Cove's animated rigs.
mod dolphin;
mod fauna;
mod flock;
pub(super) use fauna::VISITORS;
mod lagoon_ray;
pub(super) mod memory;
mod portraits;
use super::{terrain, world, Mesh};
use crate::{
    fish::{
        meshgen,
        species::{species, SpeciesId, PART_BODY, PART_CAUDAL, PART_EYE, PART_MOUTH},
    },
    util::Rng,
};
pub(super) use flock::visitors;
use glam::{vec3, Vec3};
pub(super) use portraits::{portrait, School};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy)]
pub(super) struct Swimmer {
    pub(super) id: SpeciesId,
    // Dolphins use the cetacean animation rig, with a separate model and skin.
    pub(super) dolphin: bool,
    pub(super) lagoon_ray: bool,
    pub(super) lantern: bool,
    visitor: Option<fauna::Kind>,
    pigment: u32,
    center: Vec3,
    angle: f32,
    radius: f32,
    speed: f32,
    length: f32,
}

// Call only after the collision survey. Keep non-fish geometry and its
// original winding intact, even on tiles with interleaved moving vegetation.
pub(super) fn take(m: &mut Mesh) -> Vec<Swimmer> {
    if m.swimmers.is_empty() {
        return Vec::new();
    }
    let mut remap = Vec::with_capacity(m.vtx.len());
    let mut next = 0u32;
    m.vtx.retain(|v| {
        if v.mat == 10. {
            remap.push(u32::MAX);
            return false;
        }
        remap.push(next);
        next += 1;
        true
    });
    m.idx.retain_mut(|i| {
        *i = remap[*i as usize];
        *i != u32::MAX
    });
    debug_assert_eq!(m.idx.len() % 3, 0);
    for site in &mut m.harvest {
        site.remap_swimmers(&remap);
    }
    std::mem::take(&mut m.swimmers)
}

#[derive(Default)]
struct Sample {
    p: Vec3,
    n: Vec3,
    count: f32,
}
struct Model {
    id: SpeciesId,
    points: Vec<Sample>,
    faces: Vec<[u32; 3]>,
    wings: bool,
}

// Shared proxy meshes for fish swimming outside the original island.
static ROAMERS: std::sync::OnceLock<HashMap<SpeciesId, Model>> = std::sync::OnceLock::new();
static DOLPHIN: std::sync::OnceLock<Model> = std::sync::OnceLock::new();
pub(super) const DOLPHIN_KIND: usize = 11;
// A raft's seal shares the same hunting, memory and steering routines
// as open-water seals. The local habitat pass reserves its travel corridor.
pub(super) fn raft_seal(m: &mut Mesh, p: Vec3, key: u64) {
    let kind = fauna::Kind::Seal;
    let mut rng = Rng::new(key);
    let length = rng.range(1.23, 1.63);
    let guard = length * kind.radius() + 0.10;
    if p.y + guard > -0.85 || !terrain::sphere_clear(p, guard + 0.24) {
        return;
    }
    let radius = rng.range(2.68, 3.08);
    m.swimmers.push(Swimmer {
        id: kind.id(),
        visitor: Some(kind),
        dolphin: false,
        lagoon_ray: false,
        lantern: false,
        pigment: key as u32,
        center: p,
        angle: rng.sym() * std::f32::consts::PI,
        radius,
        speed: rng.range(0.89, 1.34) / radius,
        length,
    });
}
pub(super) fn migrant(
    m: &mut Mesh,
    kind: usize,
    center: Vec3,
    a: f32,
    r: f32,
    turn: f32,
    size: f32,
) {
    use SpeciesId::*;
    if kind == DOLPHIN_KIND {
        if ROAMERS.get().is_some() {
            let model = DOLPHIN.get_or_init(|| Model::from_mesh(Orca, true, dolphin::mesh()));
            model.emit(m, center, a, r, turn, -size);
            m.swimmers.last_mut().unwrap().dolphin = true;
        }
        return;
    }
    let id = [
        Idol, Clown, Bream, Grouper, BlueTang, Bonito, YellowTang, Sardine, Shark, Manta, Orca,
    ][kind];
    if let Some(models) = ROAMERS.get() {
        // The orca's flukes and the ray's wings flex vertically. Mark
        // their survey meshes the same way as the resident orca.
        let length = if matches!(id, Manta | Orca) {
            -size
        } else {
            size
        };
        models[&id].emit(m, center, a, r, turn, length)
    }
}

impl Model {
    fn bake(id: SpeciesId) -> Self {
        Self::loft(id, false)
    }
    fn loft(id: SpeciesId, compact: bool) -> Self {
        let mut spec = species(id);
        let hero = matches!(id, SpeciesId::Orca | SpeciesId::Shark);
        let modern = world::active().generator > 1;
        if (!hero && !modern) || compact {
            for fin in &mut spec.median {
                fin.na = fin.na.min(17);
                fin.nb = fin.nb.min(4);
            }
            for fin in &mut spec.paired {
                fin.na = fin.na.min(8);
                fin.nb = fin.nb.min(4);
            }
            if let Some(fin) = spec.caudal.as_mut() {
                fin.na = fin.na.min(18);
                fin.nb = fin.nb.min(5);
            }
        }
        Self::from_mesh(id, compact, meshgen::generate(&spec))
    }
    fn from_mesh(id: SpeciesId, compact: bool, mesh: meshgen::FishMesh) -> Self {
        let hero = matches!(id, SpeciesId::Orca | SpeciesId::Shark);
        let modern = world::active().generator > 1;
        let mut cells = HashMap::new();
        let mut points = Vec::<Sample>::new();
        let mut indices = Vec::with_capacity(mesh.verts.len());
        let fine = if compact {
            if hero {
                30.
            } else {
                13.
            }
        } else if modern {
            match id {
                SpeciesId::Sardine => 36.,
                SpeciesId::Orca | SpeciesId::Shark => 240.,
                SpeciesId::BlueTang
                | SpeciesId::YellowTang
                | SpeciesId::Clown
                | SpeciesId::Idol => 92.,
                _ => 58.,
            }
        } else {
            match id {
                SpeciesId::Sardine => 30.,
                SpeciesId::Orca | SpeciesId::Shark => 195.,
                SpeciesId::Idol | SpeciesId::Clown => 55.,
                _ => 44.,
            }
        };
        // Preserve the eyes and boundaries between adjoining fins even
        // when a membrane and the body fall in the same simplification cell.
        for v in mesh.verts {
            if v.part >= PART_MOUTH {
                indices.push(u32::MAX);
                continue;
            }
            let p = Vec3::from(v.pos);
            let key = if v.part == PART_EYE {
                let eye = if compact {
                    2.
                } else if modern {
                    14.
                } else {
                    7.
                };
                vec3(v.aux[0] * eye, v.aux[1] * eye, p.z.signum())
            } else if id == SpeciesId::Manta {
                // Keep both sides of the thin wing and whip tail apart.
                let mut cell = p * vec3(21., 64., 21.);
                if p.x < -0.5 {
                    cell.z = v.nrm[2] * 1.62;
                    cell.y = v.nrm[1] * 1.62
                } else {
                    cell.y += v.nrm[1].signum() * 0.67
                }
                cell
            } else if compact && v.part == PART_CAUDAL && id == SpeciesId::Orca {
                // Both flukes have almost identical vertical coordinates.
                // Keep the lateral span in the swimming envelope.
                vec3(p.x * 36., v.nrm[1].signum(), p.z * 37.)
            } else if compact && v.part == PART_CAUDAL {
                // Preserve the root of the fork, which is narrower than a
                // spatial cell even for a large bonito.
                vec3(
                    v.aux[0] * if hero { 17. } else { 10. },
                    v.aux[1] * if hero { 5. } else { 3. },
                    0.,
                )
            } else if compact && v.part == PART_BODY && p.x < -0.21 {
                // Re-sample the narrowing tail peduncle by station and
                // angle. Voxels alone can collapse it into a line and
                // leave the caudal fin apparently detached in silhouette.
                let steps = if hero { 6. } else { 4. };
                let angle = (v.aux[1] * steps).round();
                let side = if angle <= 0. || angle >= steps {
                    0.
                } else {
                    p.z.signum()
                };
                vec3(64. + v.aux[0] * if hero { 34. } else { 18. }, angle, side)
            } else if v.part == PART_BODY {
                p * fine
            } else {
                p * fine * 1.45
            };
            let key = (v.part as u8, key.round().as_ivec3().to_array());
            let index = *cells.entry(key).or_insert_with(|| {
                points.push(Sample::default());
                points.len() as u32 - 1
            });
            let point = &mut points[index as usize];
            point.p += p;
            point.n += Vec3::from(v.nrm);
            point.count += 1.;
            indices.push(index);
        }
        for v in &mut points {
            v.p /= v.count;
            v.n = v.n.try_normalize().unwrap_or(Vec3::Y);
        }
        let mut faces = vec![];
        for tri in mesh.idx.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|j| indices[tri[j] as usize]);
            if a != b && b != c && c != a && a.max(b).max(c) != u32::MAX {
                faces.push([a, b, c]);
            }
        }
        Self {
            id,
            points,
            faces,
            wings: id == SpeciesId::Manta,
        }
    }
    fn emit(&self, m: &mut Mesh, center: Vec3, angle: f32, radius: f32, speed: f32, length: f32) {
        let pigment = center.x.to_bits()
            ^ center.z.to_bits().rotate_left(15)
            ^ angle.to_bits().rotate_left(9)
            ^ length.abs().to_bits();
        // The photophore texture belongs to an entire deep school. Its
        // members share a pivot and turn rate but differ in size/phase.
        let lantern = self.id == SpeciesId::Sardine && center.y < -5. && {
            if world::active().generator >= 5 {
                crate::util::hash2(
                    center.x.to_bits() as i32,
                    center.z.to_bits() as i32,
                    speed.to_bits(),
                ) < if center.y < -31. {
                    0.74
                } else if center.y < -14. {
                    0.36
                } else {
                    0.13
                }
            } else {
                crate::util::hash2(pigment as i32, 24, 713) < 0.38
            }
        };
        m.swimmers.push(Swimmer {
            visitor: None,
            id: self.id,
            dolphin: false,
            lagoon_ray: false,
            lantern,
            pigment,
            center,
            angle,
            radius,
            speed,
            length: length.abs(),
        });
        let radial = vec3(angle.cos(), 0., angle.sin());
        let heading = vec3(-radial.z, 0., radial.x) * speed.signum();
        let side = heading.cross(Vec3::Y);
        let world = |p: Vec3| p.x * heading + p.y * Vec3::Y + p.z * side;
        let pos = center + radial * radius;
        let mut base = 0;
        for (k, v) in self.points.iter().enumerate() {
            let tail = if self.wings {
                // Mirror the wave over both pectoral fins and leave the
                // central disk stable. The whip follows with lower amplitude.
                (v.p.z.abs() / meshgen::MANTA_HALF_SPAN)
                    .max((-v.p.x - 0.42) * 0.56)
                    .clamp(0., 1.)
            } else {
                ((0.5 - v.p.x) / 1.32).clamp(0., 1.)
            };
            let i = m.v(
                pos + world(v.p) * length.abs(),
                world(v.n),
                Vec3::ZERO,
                10.,
                tail,
            );
            if k == 0 {
                base = i;
            }
            m.motion([center.x, center.z, speed, length]);
        }
        for &[a, b, c] in &self.faces {
            m.tri(a + base, b + base, c + base);
        }
    }
}

// Preserve the old raster origin (including f32 rounding) in earlier saves.
fn extent() -> usize {
    if world::active().generator < 3 {
        640
    } else {
        1280
    }
}
const STEP: f32 = 0.4;
fn cell(x: f32, grid: usize) -> usize {
    ((x / STEP + grid as f32 * 0.5) as usize).min(grid - 1)
}
// Survey the actual surfaces around each pivot. Include every point of the
// leaves and coral crowns, even small ones below the camera collision limit.
fn shoreline(flora: &Mesh) -> Vec<f32> {
    let grid = extent();
    let mut map = vec![-150f32; grid * grid];
    for v in &flora.vtx {
        let [x, y, z] = v.p;
        let h = &mut map[cell(z, grid) * grid + cell(x, grid)];
        *h = h.max(y);
    }
    map
}
fn route(profile: &[f32], center: Vec3, radius: f32, margin: f32) -> Vec<f32> {
    let grid = extent();
    let mut top = vec![-150f32; ((radius + margin + 1.) / STEP) as usize];
    // Only ignore the overhead layer in the original through passage.
    let deep = center.y < -25.
        && (world::active().generator < 3
            || ((40.0..=82.0).contains(&center.x) && (center.z - 51.).abs() < 0.1));
    let reach = radius + margin + 0.5;
    for j in cell(center.z - reach, grid)..=cell(center.z + reach, grid) {
        let z = (j as f32 - grid as f32 * 0.5 + 0.5) * STEP;
        for i in cell(center.x - reach, grid)..=cell(center.x + reach, grid) {
            let x = (i as f32 - grid as f32 * 0.5 + 0.5) * STEP;
            let d = (x - center.x).hypot(z - center.z);
            if (d - radius).abs() > margin {
                continue;
            }
            let y = if deep {
                terrain::floor(x, z) + 4.
            } else {
                terrain::rock_top(x, z).max(profile[j * grid + i])
            };
            let bin = &mut top[(d / STEP) as usize];
            *bin = bin.max(y);
        }
    }
    top
}

// The seeded kelp forest can occupy the preferred swimming ring. Probe
// nearby gaps among its blades. The regular full-route clearance test below
// still runs for every individual, so a forest can safely reject a school.
fn kelp_opening(profile: &[f32], center: Vec3, radius: f32, size: f32) -> (Vec3, f32) {
    let margin = if world::active().generator >= 3 {
        1.45 + radius * 0.44
    } else {
        1.45
    };
    for j in 0..37 {
        let a = j as f32 * 2.399963;
        let p = center + vec3(a.cos(), 0., a.sin()) * (j as f32).sqrt() * 0.91;
        let path = route(profile, p, radius, margin);
        for scale in [1., 0.78, 0.56] {
            let r = radius * scale;
            let lo = ((r - 0.65 - 0.52 * size) / STEP) as usize;
            let hi = ((r + 0.65 + 0.52 * size) / STEP) as usize;
            let highest = path[lo..=hi].iter().copied().fold(-150f32, f32::max);
            if highest + 0.67 + size * 0.48 < center.y + 1.13 {
                return (p, r);
            }
        }
    }
    (center, radius)
}

pub fn build(m: &mut Mesh, flora: &Mesh) {
    use SpeciesId::*;
    let profile = shoreline(flora);
    let spec = world::active();
    let mut rng = Rng::new(0xab33_f174_1e80);
    // Build the resident survey meshes in parallel.
    let models: HashMap<_, _> = std::thread::scope(|scope| {
        let mut ids = vec![
            BlueTang, YellowTang, Clown, Idol, Sardine, Bream, Bonito, Shark, Orca,
        ];
        if spec.generator >= 3 {
            ids.push(Grouper);
        }
        let jobs: Vec<_> = ids
            .into_iter()
            .map(|id| (id, scope.spawn(move || Model::bake(id))))
            .collect();
        jobs.into_iter()
            .map(|(id, job)| (id, job.join().expect("island fish model")))
            .collect()
    });

    if spec.generator >= 4 {
        ROAMERS.get_or_init(|| {
            models
                .keys()
                .copied()
                .chain(std::iter::once(Manta))
                .map(|id| (id, Model::loft(id, true)))
                .collect()
        });
    }
    // Preferred depths and shoaling radii follow the available water at
    // each site. Signed speed selects the direction around a patch of reef.
    // species, count, pivot, radius, bearing at startup, speed m/s, size.
    let mut schools = vec![
        (BlueTang, 7, [-1., -2.25, 51.3], 2.1, -1.64, 0.48, 0.45),
        (YellowTang, 5, [2.9, -2.9, 51.9], 1.26, -2.14, -0.38, 0.39),
        (Clown, 4, [-1.6, -3.8, 50.8], 1.15, 1.3, -0.26, 0.32),
        (Idol, 4, [5.9, -3.1, 51.9], 2.4, -1.87, 0.47, 0.48),
        (Sardine, 21, [0., -1.55, 54.], 8., -1.87, 0.96, 0.31),
        (Bream, 6, [2.5, -3.8, 59.], 4.1, 1.9, -0.62, 0.58),
        (YellowTang, 6, [37., -5.1, 51.], 5.4, 1.14, 0.51, 0.48),
        (Bonito, 5, [39., -11.7, 51.], 4.6, 0.15, -0.86, 0.68),
        (Shark, 1, [39., -20., 51.], 4.3, 2.81, 1.11, 2.4),
        (Sardine, 17, [48., -33.5, 51.], 3.1, -0.31, 0.67, 0.38),
        (Bream, 4, [62., -35.5, 51.], 2.8, 2.4, -0.53, 0.72),
        (Bonito, 5, [79., -31.6, 51.], 5.6, 0.2, -1.15, 0.93),
        (Orca, 1, [94., -5.6, 46.], 17., 3.21, -2.35, 5.55),
        (Idol, 5, [52., -2.5, 23.], 4.4, 1.53, 0.54, 0.48),
        (Sardine, 19, [66., -2.3, 27.], 8.6, -1.6, -1.21, 0.34),
        (BlueTang, 6, [65., -3.5, -20.], 4.2, -0.96, -0.65, 0.49),
        (Shark, 1, [63., -4.4, -48.], 11., 0.16, -1.1, 2.35),
        (Bream, 7, [8., -2.6, -56.], 6., 2.66, 0.72, 0.54),
        (Bonito, 5, [-47., -4.5, -58.], 8.2, 0.16, -1.05, 0.82),
        (Bream, 6, [-59., -4.45, 24.], 3.1, 0.48, 0.59, 0.61),
        (Sardine, 14, [-53., -3.1, 28.], 1.68, -0.55, -0.58, 0.31),
        (YellowTang, 5, [-56., -4.3, 37.], 1.1, -1.45, 0.46, 0.42),
        (Bream, 5, [-38., -3.8, 45.], 2.55, 0.11, 0.59, 0.55),
        (BlueTang, 5, [-24., -2.5, 52.], 4.1, -0.2, 0.47, 0.53),
    ];
    let fixed = schools.len();
    if spec.generator >= 3 {
        use super::habitat;
        for eye in habitat::sites() {
            // Survey each school at its swimming depth. Schools in neighbouring
            // patch boundaries can differ from the one circling the camera.
            for layer in 0..3 {
                let (offset, radius, bearing) = match layer {
                    0 => (vec3(0., -0.91, -5.3), 1.78, -1.63),
                    1 => (vec3(0.62, 0.36, -9.61), 2.84, 1.52),
                    _ => (vec3(-1.31, 0.85, -13.34), 4.3, -1.33),
                };
                let p = eye + offset;
                let conditions = habitat::sample(p);
                let table = match conditions.dominant() {
                    0 => [(Idol, 5, 0.55), (BlueTang, 9, 0.61), (Sardine, 18, 0.38)],
                    1 => [(Clown, 5, 0.43), (YellowTang, 6, 0.56), (BlueTang, 7, 0.56)],
                    2 => [(Bream, 6, 0.6), (Grouper, 2, 0.95), (Sardine, 16, 0.39)],
                    3 => [(Grouper, 3, 0.69), (Bonito, 6, 0.87), (Shark, 1, 2.18)],
                    4 => [(Bonito, 4, 0.72), (Shark, 1, 2.42), (Sardine, 19, 0.37)],
                    5 => [(Sardine, 12, 0.42), (Bonito, 6, 0.89), (Shark, 1, 2.96)],
                    _ => [(Idol, 4, 0.55), (Grouper, 3, 0.76), (YellowTang, 7, 0.52)],
                };
                let (id, count, scale) = table[layer];
                let speed = if id == Shark {
                    1.2
                } else if layer == 1 {
                    -0.68
                } else {
                    0.51
                };
                schools.push((
                    id,
                    count,
                    p.to_array(),
                    radius,
                    bearing,
                    speed * (0.79 + conditions.current * 0.73),
                    scale,
                ));
            }
        }
        // Wider channels are hunting grounds, with school positions
        // independent from the named swimming stops and their galleries.
        for (i, eye) in habitat::sites().iter().enumerate() {
            let mut g = Rng::new(world::key(spec.seed, world::WILDLIFE, i as i32, 18, 9));
            for j in 0..3 {
                let a = g.f32() * std::f32::consts::TAU;
                let mut p = *eye + vec3(a.sin(), 0., a.cos()) * g.range(17., 37.);
                p.y = (terrain::rock_top(p.x, p.z) + 5.).clamp(-28., -2.5);
                let s = habitat::sample(p);
                let id = match s.dominant() {
                    1 => YellowTang,
                    2 => Bream,
                    3 => Grouper,
                    4 if j == 0 => Shark,
                    4 | 5 => Bonito,
                    _ => Sardine,
                };
                let (count, scale) = match id {
                    Shark => (1, 3.1),
                    Grouper => (2, 0.96),
                    Sardine => (9, 0.42),
                    _ => (4, 0.64),
                };
                schools.push((
                    id,
                    count,
                    p.to_array(),
                    g.range(3., 7.),
                    a,
                    0.68 + s.current,
                    scale,
                ));
            }
        }
    }
    for (index, (id, count, anchor, radius, bearing, speed, scale)) in
        schools.into_iter().enumerate()
    {
        let site = Vec3::from(anchor);
        let (center, radius) =
            if (index < fixed && spec.generator > 1 && site.x < -49. && site.z > 18.)
                || index >= fixed && scale < 0.98
            {
                kelp_opening(&profile, site, radius, scale)
            } else {
                (site, radius)
            };
        let model = &models[&id];
        let spread = (radius * 0.31f32).min(1.3);
        let envelope = spread + 1.3 + scale * 0.57;
        let path = route(&profile, center, radius, envelope);
        let turn = speed / radius;
        let mut group = Vec::<(Vec3, f32)>::new();
        // A school and each of its fish get independent streams. A rejected
        // route changes neither the next school nor the generator for its neighbours.
        let school = world::key(
            spec.seed,
            world::WILDLIFE,
            (site.x * 100.).round() as i32,
            (site.z * 100.).round() as i32,
            id as u64,
        );
        // The old viewing stops placed three stacked groups at every
        // camera. Keep a distinct shoal as a landmark where a patch takes,
        // and give the tiny reef residents and visiting predators room.
        let count = if spec.generator >= 5 && count > 2 {
            let roll = (world::mix(school ^ 0xee1c734) >> 40) as f32 / 16777216.;
            if index >= fixed && roll > 0.53 {
                continue;
            }
            if index < fixed && index < 6 && (index == 1 || index == 3 || index == 5) {
                continue;
            }
            if id == Sardine {
                (count * 2 / 3).max(5)
            } else {
                (count / 2).max(2)
            }
        } else {
            count
        };
        for fid in 0..count {
            if spec.generator > 1 {
                rng = Rng::new(world::key(school, world::WILDLIFE, 0, 0, fid as u64));
            }
            for _ in 0..36 {
                let size = scale * rng.range(0.84, 1.14);
                let rad = radius + spread * rng.sym();
                let buffer = 0.57 + size * 0.39;
                let lo = ((rad - buffer) / STEP) as usize;
                let hi = ((rad + buffer) / STEP) as usize;
                let obstacle = path[lo..=hi].iter().copied().fold(-150f32, f32::max);
                let y = (center.y + rng.sym() * spread * 0.72)
                    .max(obstacle + 0.4 + size * 0.4 + rng.f32() * 0.27);
                // Don't push a deep swimmer up into a shallower layer just
                // to get around a ledge. Pick a narrower route instead.
                if y > -(0.58 + size * 0.43) || y > center.y + 1.85 {
                    continue;
                }
                let start = bearing + rng.sym() * (0.38 + count as f32 * size * 0.44 / radius);
                let p = vec3(start.cos() * rad, y, start.sin() * rad);
                if group
                    .iter()
                    .any(|&(q, len)| p.distance(q) < (len + size) * 0.69)
                {
                    continue;
                }
                if spec.generator >= 5 {
                    let q = vec3(center.x, y, center.z);
                    let margin = size * 0.72 + 0.33;
                    if super::discoveries::reserved(q, rad + margin) {
                        continue;
                    }
                    // The center can cross the lee of an island. Check the
                    // complete circular course against each local trough.
                    if (0..12).any(|j| {
                        let angle = j as f32 * std::f32::consts::TAU / 12.;
                        y + size * 0.48 + 0.27
                            > super::surface::trough(
                                q.x + rad * angle.cos(),
                                q.z + rad * angle.sin(),
                            )
                    }) {
                        continue;
                    }
                }
                group.push((p, size));
                let length = if id == Orca { -size } else { size };
                model.emit(
                    m,
                    vec3(center.x, y, center.z),
                    start - 3. * turn,
                    rad,
                    turn,
                    length,
                );
                break;
            }
        }
    }
    if spec.generator >= 5 {
        super::botany::entrances(m, flora);
    }
}
