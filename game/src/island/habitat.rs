//! Bathymetry and habitat suitability for the generated archipelago.
//! Read the rendered seabed once. None of these fields depend on live weather,
//! the camera, render distance or which decoration job first needs the field.
use super::{terrain, world};
use crate::util::{lerp, smoothstep as ramp, vnoise2};
use glam::{vec3, Vec3};
use std::collections::VecDeque;
use std::sync::{Arc, RwLock};
mod optics;
mod regions;
pub(super) use optics::water;

const STEP: f32 = 4.;
const SIDE: usize = 129;
const HALF: f32 = 256.;
const SOURCE: usize = 78 * SIDE + 64; // (0,56), below the surface immediately behind the lagoon
const MOON: usize = 0;
const LAGOON: usize = 1;
const KELP: usize = 2;
const EMBER: usize = 3;
const PACIFIC: usize = 4;
const ABYSS: usize = 5;
const RUINS: usize = 6;
const SPAWN: Vec3 = Vec3::new(0., -2.97, 54.);
const CLIMATE: u64 = 0x6272_6561_6b65_7273;

#[derive(Clone, Copy, Debug)]
pub struct Sample {
    /// In order: Moonveil, Lagoon, Kelp, Ember, Pacific, Abyss, Ruins.
    pub weights: [f32; 7],
    /// Depth at the swimmer, in metres. Environmental factors below are 0–1.
    pub depth: f32,
    pub slope: f32,
    /// Loose carbonate sand at zero and exposed hard rock at one.
    pub substrate: f32,
    pub current: f32,
    pub light: f32,
    pub shelter: f32,
    pub volcanic: f32,
}
impl Sample {
    pub fn dominant(&self) -> usize {
        (1..7).fold(0, |a, b| {
            if self.weights[b] > self.weights[a] {
                b
            } else {
                a
            }
        })
    }
}
#[derive(Clone, Copy, Default)]
struct Bed {
    floor: f32,
    top: f32,
    slope: f32,
    substrate: f32,
    shelter: f32,
    flow: f32,
    fracture: f32,
    patch: f32,
    swirl: f32,
}
impl Bed {
    fn blend(self, b: Self, t: f32) -> Self {
        Self {
            floor: lerp(self.floor, b.floor, t),
            top: lerp(self.top, b.top, t),
            slope: lerp(self.slope, b.slope, t),
            substrate: lerp(self.substrate, b.substrate, t),
            shelter: lerp(self.shelter, b.shelter, t),
            flow: lerp(self.flow, b.flow, t),
            fracture: lerp(self.fracture, b.fracture, t),
            patch: lerp(self.patch, b.patch, t),
            swirl: lerp(self.swirl, b.swirl, t),
        }
    }
}
struct Field {
    spec: world::Spec,
    regions: regions::Regions,
    cells: Vec<Bed>,
    sites: [Vec3; 7],
    paths: [Vec<Vec3>; 7],
}
static CACHE: RwLock<Option<Arc<Field>>> = RwLock::new(None);
pub fn reset() {
    *CACHE.write().unwrap_or_else(|e| e.into_inner()) = None;
}
fn field() -> Arc<Field> {
    let spec = world::active();
    if let Some(f) = CACHE
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .filter(|f| f.spec == spec)
    {
        return Arc::clone(f);
    }
    let mut slot = CACHE.write().unwrap_or_else(|e| e.into_inner());
    if slot.as_ref().is_none_or(|f| f.spec != spec) {
        *slot = Some(Arc::new(Field::new(spec)));
    }
    Arc::clone(slot.as_ref().unwrap())
}
pub fn sample(p: Vec3) -> Sample {
    let f = field();
    f.evaluate(p, f.bed(p.x, p.z))
}
/// Chart color at a diver's height above the seabed. The surface of a deep
/// ocean and the habitat on the bottom intentionally need not match.
pub fn column(x: f32, z: f32) -> Sample {
    let f = field();
    let b = f.bed(x, z);
    f.evaluate(vec3(x, (b.floor + 5.7).min(-1.), z), b)
}
pub fn sites() -> [Vec3; 7] {
    field().sites
}
/// A connected water route for the chart's final collision checks.
pub fn route(i: usize) -> Vec<Vec3> {
    field().paths[i].clone()
}

fn anchor(k: usize) -> Vec3 {
    vec3(
        (k % SIDE) as f32 * STEP - HALF,
        -0.9,
        (k / SIDE) as f32 * STEP - HALF,
    )
}
fn tile(x: isize, z: isize) -> usize {
    let n = SIDE as isize - 1;
    (z.clamp(0, n) * SIDE as isize + x.clamp(0, n)) as usize
}
fn survey(spec: world::Spec) -> Vec<Bed> {
    let seed = world::key(spec.seed, CLIMATE, 0, 0, spec.relief as u64) as u32;
    let (sn, cs) = ((seed % 360) as f32).to_radians().sin_cos();
    let mut cells: Vec<_> = (0..SIDE * SIDE)
        .map(|k| {
            let p = anchor(k);
            Bed {
                floor: terrain::floor(p.x, p.z),
                top: terrain::rock_top(p.x, p.z),
                ..Bed::default()
            }
        })
        .collect();
    for k in 0..cells.len() {
        let p = anchor(k);
        let a = (k % SIDE) as isize;
        let b = (k / SIDE) as isize;
        let h = |i, j| cells[tile(a + i, b + j)].floor;
        let dx = (h(1, 0) - h(-1, 0)) / (2. * STEP);
        let dz = (h(0, 1) - h(0, -1)) / (2. * STEP);
        let slope = ramp(0.01, 1.25, (dx * dx + dz * dz).sqrt());
        let crust = ramp(0.15, 2.7, cells[k].top - cells[k].floor);
        let lee = |i: f32, j: f32| {
            let sample = |r: f32| {
                cells[tile(a + (i * r).round() as isize, b + (j * r).round() as isize)].top
            };
            (ramp(-15., 1., sample(2.)) * 0.96)
                .max(ramp(-12., 3., sample(5.)) * 0.84)
                .max(ramp(-9., 5., sample(10.)) * 0.68)
        };
        let shelter = 0.54 * lee(cs, sn) + 0.23 * (lee(cs - sn, sn + cs) + lee(cs + sn, sn - cs));
        let patch = vnoise2(p.x / 41., p.z / 41., seed ^ 0x589);
        let swirl = vnoise2((p.x + p.z) * 0.051, (p.z - p.x) * 0.041, seed ^ 0x33a);
        let mineral = vnoise2(p.x / 14., p.z / 14., seed ^ 0x91);
        // Sinuous fracture belts intensify at breaks in the shelf.
        let strike = cs * p.z + sn * p.x + 15. * (swirl - 0.5) + 38. * (patch - 0.5);
        let seam = 1.
            - ramp(
                0.008,
                0.235,
                (vnoise2(strike / 38., (sn * p.z - cs * p.x) / 121., seed ^ 0x62) - 0.5).abs(),
            );
        let fracture = seam * (0.41 + 0.36 * slope + 0.23 * mineral);
        let substrate = (0.55 * slope + 0.68 * crust + 0.52 * mineral + 0.15 * seam).min(1.);
        let flow = ((0.25 + 0.46 * patch + 0.27 * swirl) * (1. - 0.82 * shelter)
            + 0.22 * (dz * cs - dx * sn).abs().min(1.))
        .min(1.);
        cells[k] = Bed {
            slope,
            substrate,
            shelter,
            flow,
            fracture,
            patch,
            swirl,
            ..cells[k]
        };
    }
    cells
}
impl Field {
    // Sample the offshore shelf on demand. The original dense survey remains
    // local to the seven resident reefs and their pathfinding graph.
    fn shelf(&self, x: f32, z: f32) -> Bed {
        let s = self.spec;
        let seed = world::key(s.seed, CLIMATE, 0, 0, s.relief as u64) as u32;
        let height = |x, z| terrain::preview(s.seed, s.generator, s.relief, x, z);
        let floor = height(x, z);
        let dx = (height(x + 2., z) - floor) * 0.5;
        let dz = (height(x, z + 2.) - floor) * 0.5;
        let slope = ramp(0.01, 1.25, dx.hypot(dz));
        let patch = vnoise2(x / 62., z / 62., seed ^ 0x589);
        let swirl = vnoise2((x + z) * 0.025, (z - x) * 0.019, seed ^ 0x33a);
        let mineral = vnoise2(x / 21., z / 21., seed ^ 0x91);
        let seam = 1.
            - ramp(
                0.03,
                0.19,
                (vnoise2((x + 58. * swirl) / 96., z / 152., seed ^ 0x62) - 0.5).abs(),
            );
        let fracture = seam * (0.61 + 0.23 * slope + 0.16 * mineral);
        let shelter = ramp(-25., -1., floor) * (0.29 + 0.71 * patch);
        let substrate = (0.62 * slope + 0.65 * mineral + 0.18 * seam).min(1.);
        let flow = (0.29 + 0.36 * swirl + 0.33 * patch) * (1. - 0.74 * shelter);
        Bed {
            floor,
            top: floor,
            slope,
            substrate,
            shelter,
            flow,
            fracture,
            patch,
            swirl,
        }
    }
    fn bed(&self, x: f32, z: f32) -> Bed {
        let (u, v) = (x, z);
        let d = x.abs().max(z.abs());
        if self.spec.generator >= 4 && d >= HALF {
            return self.shelf(x, z);
        }
        let x = ((x + HALF) / STEP).clamp(0., SIDE as f32 - 1.);
        let z = ((z + HALF) / STEP).clamp(0., SIDE as f32 - 1.);
        let a = (x as usize).min(SIDE - 2);
        let b = (z as usize).min(SIDE - 2);
        let row =
            |j: usize| self.cells[j * SIDE + a].blend(self.cells[j * SIDE + a + 1], x - a as f32);
        let old = row(b).blend(row(b + 1), z - b as f32);
        if self.spec.generator >= 4 && d > HALF - 12. {
            old.blend(self.shelf(u, v), ramp(HALF - 12., HALF, d))
        } else {
            old
        }
    }
    fn evaluate(&self, p: Vec3, b: Bed) -> Sample {
        let depth = (-p.y).max(0.);
        let roof = ramp(0.5, 5., b.top - p.y) * ramp(0.5, 5., b.top - b.floor);
        let shelf = ramp(48., 12., -b.floor);
        let bottom = ramp(31., 4., p.y - b.floor);
        let shelter = 1. - (1. - b.shelter) * (1. - roof * 0.93);
        let current = b.flow * (1. - roof * 0.63) * (1. - bottom * 0.19);
        let light =
            (-depth * (0.032 + 0.011 * shelter)).exp() * (1. - 0.93 * roof) * (1. - 0.26 * shelter);
        let deep = ramp(18., 69., depth);
        let shallow = ramp(28., 5., depth);
        let sand = 1. - b.substrate;
        let mut volcanic = b.fracture * bottom * ramp(4., 28., depth);
        let mut w = [
            (0.14 + 0.56 * shelter + 0.32 * b.swirl + 0.47 * roof)
                * (0.37 + 0.63 * bottom)
                * (1. - 0.72 * deep),
            (0.2 + 0.53 * sand + 0.46 * shelter + 0.16 * b.swirl) * light * shallow * shelf,
            (0.21 + 0.5 * b.substrate + 0.44 * current + 0.51 * (1. - b.swirl))
                * shallow
                * bottom
                * (0.4 + 0.6 * light),
            0.04 + 1.14 * volcanic,
            (0.29 + 0.57 * current + 0.42 * (1. - bottom) + 0.23 * (1. - shelf))
                * (1. - 0.85 * deep)
                * (1. - 0.63 * shelter),
            0.018 + deep * (0.52 + 0.61 * bottom) + 0.49 * roof * ramp(18., 40., depth),
            (0.13 + 0.76 * ramp(0.42, 0.91, b.patch))
                * bottom
                * (1. - 0.89 * b.slope)
                * ramp(37., 11., depth),
        ];
        // Overlap can cross depths in one water column. Multiply by an
        // irregular footprint, preserving continuous fog and light everywhere.
        let mut accent = [0f32; 7];
        let mut colony = |i: usize, center: Vec3, r: f32, h: f32| {
            let d = p - center;
            let scale = 1. + 0.46 * (b.swirl - 0.5) + 0.27 * (b.patch - 0.5);
            let t = (d.x * d.x * 0.94 + d.z * d.z * 0.78 + d.x * d.z * 0.31) / (r * r * scale)
                + d.y * d.y / (h * h);
            accent[i] = accent[i].max(ramp(1., 0.06, t));
        };
        for (i, site) in self.sites.iter().enumerate() {
            colony(
                i,
                *site - vec3(0., 2., 6.),
                [37., 35., 39., 37., 44., 44., 33.][i],
                [19., 14., 18., 20., 29., 33., 16.][i],
            );
        }
        colony(
            world::palette(self.spec),
            SPAWN - vec3(2., 1., 6.),
            34.,
            14.,
        );
        colony(KELP, vec3(-52., -5., 34.), 26., 14.);
        colony(MOON, vec3(56., -34., 51.), 25., 16.);
        colony(ABYSS, vec3(86., -35., 51.), 25., 20.);
        if self.spec.generator >= 4 && p.x.abs().max(p.z.abs()) > 256. {
            for (i, v) in world::outer().into_iter().enumerate() {
                colony(
                    [MOON, KELP, LAGOON, EMBER][i],
                    v - vec3(0., 2., 6.),
                    40.,
                    17.,
                );
            }
        }
        volcanic = volcanic.max(accent[EMBER]);
        let mut total = 0.;
        for i in 0..7 {
            let t = w[i].max(0.01) + accent[i] * 2.28;
            w[i] = t * t * t;
            total += w[i];
        }
        for v in &mut w {
            *v /= total;
        }
        if self.spec.generator < 3 {
            w = [0.; 7];
            w[world::palette(self.spec)] = 1.;
        }
        let scene = Sample {
            weights: w,
            depth,
            slope: b.slope,
            substrate: b.substrate,
            current,
            light,
            shelter,
            volcanic,
        };
        if self.spec.generator >= 5 {
            let mut region = self.regions.integrate(p, b, accent, scene);
            if self.spec.generator >= 6 {
                super::atoll::water(self.spec.seed, p, &mut region.weights);
            }
            region
        } else {
            scene
        }
    }
}

// Walk a graph of wet cells from the lagoon. We check the actual triangles on
// the selected edges before accepting a path. Rejecting an edge triggers a new
// search, so a small rock in one channel can never cut off the other channels.
struct Routes {
    parents: Vec<usize>,
    closed: Vec<bool>,
    tested: Vec<bool>,
}
impl Routes {
    fn new(cells: &[Bed]) -> Self {
        let mut s = Self {
            parents: vec![usize::MAX; cells.len()],
            closed: vec![false; cells.len()],
            tested: vec![false; cells.len()],
        };
        s.flood(cells);
        s
    }
    fn flood(&mut self, cells: &[Bed]) {
        self.parents.fill(usize::MAX);
        self.parents[SOURCE] = SOURCE;
        let mut pending = VecDeque::from([SOURCE]);
        while let Some(k) = pending.pop_front() {
            for (dx, dz) in [(-2, 0), (2, 0), (0, -2), (0, 2)] {
                let q = tile((k % SIDE) as isize + dx, (k / SIDE) as isize + dz);
                let m = (k + q) / 2;
                if self.parents[q] == usize::MAX
                    && cells[q].top < -2.
                    && cells[m].top < -2.
                    && !self.closed[m]
                {
                    self.parents[q] = k;
                    pending.push_back(q);
                }
            }
        }
    }
    fn path(&mut self, cells: &[Bed], k: usize, p: Vec3) -> Option<Vec<Vec3>> {
        if !clear(anchor(k), p) || !clear(anchor(k), vec3(p.x, 0., p.z)) {
            return None;
        }
        'retry: while self.parents[k] != usize::MAX {
            let mut path = vec![p, anchor(k)];
            let mut a = k;
            while a != SOURCE {
                let b = self.parents[a];
                let m = (a + b) / 2;
                if !self.tested[m] {
                    if !clear(anchor(a), anchor(b)) {
                        self.closed[m] = true;
                        self.flood(cells);
                        continue 'retry;
                    }
                    self.tested[m] = true;
                }
                path.push(anchor(b));
                a = b;
            }
            path.push(SPAWN);
            path.reverse();
            return Some(path);
        }
        None
    }
}
fn clear(a: Vec3, b: Vec3) -> bool {
    let n = (a.distance(b) / 0.34).ceil().max(1.) as usize;
    // At most 17 cm can lie between a sample and its nearest point on
    // the segment. Inflate the 27 cm body to cover that entire interval,
    // including grazing edges (regression seed 8675309, relief 1).
    (0..=n).all(|k| {
        let p = a.lerp(b, k as f32 / n as f32);
        terrain::safe(p) && terrain::resolve(p, 0.46).distance_squared(p) < 1e-6
    })
}
fn offset(a: Vec3, b: Vec3) -> f32 {
    let q = a - b;
    (q.x * q.x + q.z * q.z).sqrt()
}
fn berth(p: Vec3) -> f32 {
    // Leave the pilot's fixed passages and the home garden unobstructed.
    [
        SPAWN,
        vec3(-54., 0., 36.),
        vec3(52., 0., 38.),
        vec3(52., 0., 6.),
        vec3(86., 0., 51.),
        vec3(68., 0., -23.),
        vec3(39., 0., 51.),
    ]
    .into_iter()
    .map(|q| offset(p, q))
    .fold(f32::MAX, f32::min)
}
struct Venue {
    k: usize,
    p: Vec3,
    rise: f32,
    relief: f32,
}
impl Venue {
    // The deep ravines can have excellent vistas even with more than
    // eighteen metres of relief. Survey their whole sightline and widen
    // the search to the edge of the resident chart before relaxing depth.
    fn trench(k: usize, cells: &[Bed]) -> Option<Self> {
        let mut p = anchor(k);
        if p.x.abs().max(p.z.abs()) > 232. || berth(p) < 36. || cells[k].top > -30.5 {
            return None;
        }
        let mut hi = cells[k].top;
        let mut lo = cells[k].floor;
        for j in 0..=4 {
            for i in 0..=2 {
                let cell = cells[k - j * SIDE + i - 1];
                hi = hi.max(cell.top);
                lo = lo.min(cell.floor);
            }
        }
        p.y = (cells[k - 2 * SIDE].floor + 5.8).max(hi + 3.6).max(-116.);
        if p.y > -28. {
            return None;
        }
        Some(Self {
            k,
            p,
            rise: hi - lo,
            relief: cells[k].floor - lo,
        })
    }
    fn from_grid(k: usize, cells: &[Bed]) -> Option<Self> {
        let mut p = anchor(k);
        let bed = cells[k];
        if bed.top > -6.8
            || bed.floor < -123.
            || p.x.abs() > 192.
            || p.z.abs() > 192.
            || berth(p) < 36.
        {
            return None;
        }
        // The first 16 m are the diver's field of view. Prefer level banks
        // with room for fans, shoals, the colonnade or a small field of vents.
        let mut lo = bed.floor;
        let mut hi = bed.floor;
        let mut ceiling = bed.top;
        for j in 0..=4 {
            for i in 0..=2 {
                let c = cells[k - j * SIDE + i - 1];
                lo = lo.min(c.floor);
                hi = hi.max(c.floor);
                ceiling = ceiling.max(c.top);
            }
        }
        p.y = (0.4 * bed.floor + 0.6 * cells[k - 2 * SIDE].floor + 5.8).clamp(-116., -2.6);
        p.y = p.y.max(hi + 3.5);
        if p.y > -1.7 || ceiling > p.y - 1.6 {
            return None;
        }
        Some(Self {
            k,
            p,
            rise: hi - lo,
            relief: bed.floor - lo,
        })
    }
    fn score(&self, f: &Field, i: usize, spacing: f32) -> i32 {
        let b = f.cells[self.k];
        let p = self.p;
        let depth = -p.y;
        let target = [15., 3.5, 6., 28., 13., 86., 7.][i];
        let width = [15., 6., 7., 17., 16., 23., 9.][i];
        let fit = (1. - ((depth - target) / width).abs()).clamp(-1.8, 1.);
        let exposed = b.flow * (1. - b.shelter);
        let quality = match i {
            MOON => 0.73 * b.shelter + 0.53 * b.swirl + 0.21 * b.slope,
            LAGOON => 0.62 * b.shelter + 0.43 * (1. - b.substrate),
            KELP => 0.38 * b.flow + 0.55 * b.substrate + 0.26 * (1. - b.swirl),
            EMBER => 1.25 * b.fracture + 0.16 * b.slope,
            PACIFIC => 0.72 * exposed + 0.14 * self.relief.min(3.),
            ABYSS => 0.42 * b.swirl + 0.37 * b.patch,
            _ => 0.27 * b.patch + 0.45 * (1. - b.slope) - 0.52 * self.rise,
        };
        let chosen = world::key(f.spec.seed, CLIMATE, p.x as i32, p.z as i32, i as u64);
        let jitter = (chosen >> 40) as f32 / 16777216.;
        let roughness = self.rise * [0.11, 0.21, 0.13, 0.1, 0.09, 0.1, 0.15][i];
        let distance = (p.x * p.x + p.z * p.z).sqrt();
        let access = 0.45 * ramp(215., 96., distance) + 0.56 * ramp(41., 95., spacing);
        ((1.47 * fit + quality - roughness + access + jitter * 0.77) * 4096.).round() as i32
    }
    fn clear_view(p: Vec3, flat: bool) -> bool {
        if !terrain::safe(p) || terrain::rock_top(p.x, p.z) > p.y - 2. {
            return false;
        }
        for z in [3., 6., 9., 12., 15.] {
            for x in [-5., -2., 0., 2., 5.] {
                let q = p + vec3(x, -0.18 * z, -z);
                if !terrain::safe(q) || terrain::rock_top(q.x, q.z) > p.y - 2.5 {
                    return false;
                }
                if flat && (terrain::floor(q.x, q.z) - p.y + 5.8).abs() > 1.9 {
                    return false;
                }
            }
        }
        true
    }
}
impl Field {
    fn new(spec: world::Spec) -> Self {
        let mut f = Self {
            spec,
            regions: regions::Regions::new(spec),
            cells: survey(spec),
            sites: [Vec3::ZERO; 7],
            paths: Default::default(),
        };
        if spec.generator < 3 {
            return f;
        }
        let mut routes = Routes::new(&f.cells);
        let candidates: Vec<_> = (0..f.cells.len())
            .filter(|k| k % SIDE % 2 == 0 && k / SIDE % 2 == 0 && routes.parents[*k] != usize::MAX)
            .filter_map(|k| Venue::from_grid(k, &f.cells))
            .collect();
        // Most constrained footprints choose first. If an exceptionally
        // steep seed leaves no site, relax scenery preferences in stages.
        let mut placed = vec![];
        for i in [RUINS, LAGOON, EMBER, KELP, MOON, PACIFIC, ABYSS] {
            if i == ABYSS && spec.generator >= 4 {
                let mut depths: Vec<_> = (0..f.cells.len())
                    .filter(|k| {
                        k % SIDE % 2 == 0 && k / SIDE % 2 == 0 && routes.parents[*k] != usize::MAX
                    })
                    .filter_map(|k| Venue::trench(k, &f.cells))
                    .filter_map(|v| {
                        let spacing = placed.iter().map(|&q| offset(v.p, q)).fold(192., f32::min);
                        if spacing < 32. {
                            return None;
                        }
                        let score = v.score(&f, i, spacing);
                        Some((v, score))
                    })
                    .collect();
                depths.sort_unstable_by_key(|(v, score)| {
                    // The fixed southeast drainage is a useful fallback.
                    // Prefer a seed-specific trench of comparable depth.
                    let drainage = offset(v.p, vec3(215., 0., 217.)) < 34.;
                    (v.p.y > -50., drainage, -*score, v.k)
                });
                for (v, _) in depths {
                    if !Venue::clear_view(v.p, false) {
                        continue;
                    }
                    if let Some(path) = routes.path(&f.cells, v.k, v.p) {
                        f.paths[i] = path;
                        f.sites[i] = v.p;
                        break;
                    }
                }
                if !f.paths[i].is_empty() {
                    continue;
                }
            }
            let mut ranked: Vec<_> = candidates
                .iter()
                .map(|v| {
                    let spacing = placed.iter().map(|&q| offset(v.p, q)).fold(192., f32::min);
                    (v, v.score(&f, i, spacing), spacing)
                })
                .collect();
            ranked.sort_unstable_by_key(|(v, s, _)| (-*s, v.k));
            'pick: for (gap, height, strict) in [
                (60., if i == EMBER { 8.8 } else { 5.8 }, true),
                (46., 9., true),
                (40., 18., true),
                (40., 18., false),
                (32., f32::MAX, false),
            ] {
                for &(v, _, spacing) in &ranked {
                    if spacing < gap || v.rise > height || routes.parents[v.k] == usize::MAX {
                        continue;
                    }
                    let mut p = v.p;
                    let facing = terrain::floor(p.x, p.z - 10.);
                    p.y = p.y.clamp(facing + 5.1, facing + 6.8).min(-2.);
                    if spec.generator >= 4 && i == ABYSS && p.y > -28. {
                        continue;
                    }
                    let low = [4., 2., 2., 14., 4., 56., 2.][i];
                    let high = [35., 11., 17., 48., 28., 116., 18.][i];
                    if strict && !(low..=high).contains(&-p.y) {
                        continue;
                    }
                    if !Venue::clear_view(p, i == RUINS && strict) {
                        continue;
                    }
                    let Some(path) = routes.path(&f.cells, v.k, p) else {
                        continue;
                    };
                    f.paths[i] = path;
                    f.sites[i] = p;
                    placed.push(p);
                    break 'pick;
                }
            }
            if f.paths[i].is_empty() {
                // The southern rim is deep, connected water on all supported
                // geographies. Keep this recovery independent of search order.
                for a in 0..27 {
                    let k = 114 * SIDE + 64 + (a * 2) - 26;
                    let mut p = anchor(k);
                    if placed.iter().any(|&q| offset(p, q) < 32.) {
                        continue;
                    }
                    p.y = (f.cells[k].top + 6.).clamp(-116., -3.);
                    if spec.generator >= 4
                        && i == ABYSS
                        && (p.y > -28. || !Venue::clear_view(p, false))
                    {
                        continue;
                    }
                    if let Some(path) = routes.path(&f.cells, k, p) {
                        f.sites[i] = p;
                        f.paths[i] = path;
                        placed.push(p);
                        break;
                    }
                }
            }
        }
        f
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_seven_dives_have_a_clear_swim_and_a_matching_garden() {
        let eyes = sites();
        assert_eq!(sample(SPAWN).dominant(), world::palette(world::active()));
        for (i, &eye) in eyes.iter().enumerate() {
            let walk = route(i);
            assert_eq!(walk.first(), Some(&SPAWN));
            assert_eq!(walk.last(), Some(&eye));
            assert!(eyes[..i].iter().all(|&p| offset(eye, p) >= 32.));
            assert_eq!(sample(eye).dominant(), i);
            assert_eq!(sample(eye + vec3(0., -3., -10.)).dominant(), i);
            assert_eq!(column(eye.x, eye.z).dominant(), i);
            assert!(clear(eye, vec3(eye.x, 0., eye.z)));
            for pair in walk.windows(2) {
                let n = (pair[0].distance(pair[1]) / 0.09).ceil().max(1.) as usize;
                for j in 0..=n {
                    let p = pair[0].lerp(pair[1], j as f32 / n as f32);
                    assert!(terrain::safe(p), "reef {i} at {p:?}");
                }
            }
        }
    }

    #[test]
    fn the_same_sea_column_has_different_light_and_wildlife_at_depth() {
        let p = sites()[ABYSS];
        if world::active().generator >= 4 {
            assert!(p.y <= -28.);
            assert!(Venue::clear_view(p, false));
        }
        let shallow = sample(vec3(p.x, -1., p.z));
        let deep = sample(p);
        assert!(deep.light < shallow.light * 0.25);
        assert!(deep.weights[ABYSS] > 0.7);
        assert_ne!(shallow.dominant(), ABYSS);
        assert!(sample(sites()[EMBER]).volcanic > 0.7);
    }

    #[test]
    fn weights_overlap_and_interpolate_across_cell_boundaries() {
        let mut overlaps = 0;
        for k in (0..SIDE * SIDE).step_by(7) {
            let p = anchor(k);
            let s = sample(p);
            assert!((s.weights.iter().sum::<f32>() - 1.).abs() < 0.00001);
            for v in [
                s.current,
                s.shelter,
                s.light,
                s.substrate,
                s.slope,
                s.volcanic,
            ] {
                assert!((0.0..=1.0).contains(&v));
            }
            if s.weights.iter().filter(|&&x| x > 0.15).count() > 1 {
                overlaps += 1;
            }
            let a = sample(p - Vec3::X * 0.0001);
            let b = sample(p + Vec3::X * 0.0001);
            assert!(
                a.weights
                    .iter()
                    .zip(b.weights)
                    .all(|(x, y)| (x - y).abs() < 0.01),
                "seam at {p:?} weights {:?} / {:?}",
                a.weights,
                b.weights
            );
        }
        assert!(overlaps > 20);
    }
}
