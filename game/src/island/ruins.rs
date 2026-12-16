//! Drowned towns on shelves of the parent bed. Build from the uninhabited
//! rock field once, then sample in world space across all streamed tiles.
use super::{lagoon, pacific, terrain, world};
use crate::util::{lerp, smoothstep as ramp, vnoise2, Rng, TAU};
use glam::{vec3, Vec3};

#[derive(Clone, Copy, Debug)]
pub(super) struct District {
    pub court: Vec3,
    pub street: Vec3,
    pub monument: Vec3,
    pub along: Vec3,
    pub key: u64,
    bend: f32,
    skew: f32,
}
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Bed {
    pub court: f32,
    pub street: f32,
    pub monument: f32,
    pub region: f32,
    pub dune: f32,
}
impl District {
    fn new(key: u64, court: Vec3, along: Vec3) -> Self {
        let mut rng = Rng::new(key);
        let turn = rng.range(0.06, 1.29) * if rng.chance(0.5) { 1. } else { -1. };
        let axis = Vec3::Y.cross(along);
        let monument = court + (axis * turn.sin() - along * turn.cos()) * rng.range(37., 48.);
        let mut d = Self {
            court,
            street: court,
            monument,
            along,
            key,
            bend: rng.range(2.6, 5.9) * if rng.chance(0.5) { 1. } else { -1. },
            skew: rng.sym() * 5.1,
        };
        d.street = d.road(36.).0;
        d
    }
    fn curve(&self, t: f32) -> (f32, f32) {
        let u = ((t - 10.) / 52.).clamp(0., 1.);
        let (s, c) = (u * std::f32::consts::PI).sin_cos();
        (
            self.bend * s * s + self.skew * u * u * (3. - 2. * u),
            (self.bend * TAU * s * c + self.skew * 6. * u * (1. - u)) / 52.,
        )
    }
    // Survey chainage along the main street. The public road is horizontal
    // so the builder can choose either a point or a multipoint foundation.
    pub fn road(&self, t: f32) -> (Vec3, Vec3) {
        let (x, slope) = self.curve(t);
        let across = Vec3::Y.cross(self.along);
        (
            self.court + self.along * t + across * x,
            (self.along + across * slope).normalize(),
        )
    }
}
const CIVIC: u64 = 0x6369_7479_7570_6c64;
const EXTENT: f32 = 92.;
const INNER: f32 = 371.;
const OUTER: f32 = 872.;
const MAX_GAP: f32 = 46.;
// Include a 60 m street plus its half-width and the largest clearance test.
// The extra allowance covers the bend and the monument spur.
const SEARCH: f32 = 75. + MAX_GAP;
struct Layout {
    d: District,
    court_height: f32,
    monument_height: f32,
    rise: f32,
    fault: f32,
    drift: f32,
    aspect: f32,
    seed: u32,
    shelf: f32,
}
impl Layout {
    fn new(d: District, bed: f32) -> Self {
        let mut rng = Rng::new(world::mix(d.key ^ 0x6572_6f64_6564));
        let court_height = lerp(bed.clamp(-29., -17.), -rng.range(17., 29.), 0.78);
        let monument_height = (court_height + rng.range(-3.5, 9.)).clamp(-30., -14.);
        Self {
            d,
            court_height,
            monument_height,
            rise: rng.range(2., 6.) * if rng.chance(0.56) { -1. } else { 1. },
            fault: rng.sym(),
            drift: rng.f32() * TAU,
            aspect: rng.sym(),
            seed: world::mix(d.key) as u32,
            shelf: rng.range(0.83, 1.18),
        }
    }
}
struct Plan {
    seed: u64,
    layouts: Vec<Layout>,
    bins: Vec<Vec<usize>>,
}
fn cell(x: f32) -> usize {
    ((x / 64.).floor() as i32 + 16).clamp(0, 31) as usize
}
impl Plan {
    fn new(seed: u64) -> Self {
        let mut layouts: Vec<Layout> = Vec::new();
        let mut bins = vec![Vec::new(); 1024];
        let plate = terrain::pacific_plate(seed, 1);
        let hill = terrain::pacific_plate(seed, 2);
        let banks = pacific::banks(seed);
        let lagoons = lagoon::coves(seed);
        let mut sites = Vec::new();
        // A sheltered headland, shallow spur or terrace can support a town.
        // Place its long axis approximately along an ancient contour.
        for i in 0..1280 {
            let key = world::key(seed, CIVIC, 0, 0, i);
            let mut g = Rng::new(key);
            let p = vec3(g.sym() * OUTER, 0., g.sym() * OUTER);
            if p.abs().max_element() < INNER
                || banks
                    .iter()
                    .any(|b| p.distance_squared(b.basin + b.out * 21.) < 194. * 194.)
                || lagoons
                    .iter()
                    .any(|&(e, _)| p.distance_squared(e) < 128. * 128.)
            {
                continue;
            }
            let base = plate(p);
            if !(-74.0..-8.5).contains(&base) {
                continue;
            }
            let angle = g.f32() * TAU;
            let mut best = f32::MIN;
            let mut axis = Vec3::X;
            for k in 0..6 {
                let (s, c) = (angle + k as f32 * TAU / 6.).sin_cos();
                let v = vec3(c, 0., s);
                let end = plate(p + v * 56.);
                let back = plate(p - v * 38.);
                let high = end.max(back);
                if high > -6. {
                    continue;
                }
                let score = -0.41 * (end - base).abs()
                    - 0.36 * (back - base).abs()
                    - 0.11 * (end + 29.).abs()
                    - 0.24 * (base + 24.).abs()
                    + 7. * g.sym();
                if score > best {
                    axis = v;
                    best = score
                }
            }
            if best > f32::MIN {
                let lee =
                    plate(p + Vec3::Y.cross(axis) * 34.).min(plate(p - Vec3::Y.cross(axis) * 34.));
                let shelter = 0.31 * (-base + lee).clamp(-24., 8.) + 9. * g.sym();
                sites.push((best + shelter, District::new(key, p, axis), base));
            }
        }
        sites.sort_by(|a, b| b.0.total_cmp(&a.0));
        let wanted = 9 + (world::mix(seed ^ CIVIC ^ 0xfa) % 6) as usize;
        for (_, d, base) in sites {
            let p = d.court;
            if layouts
                .iter()
                .any(|q| p.distance_squared(q.d.court) < (2. * EXTENT).powi(2))
            {
                continue;
            }
            // Check extreme island relief, including small volcanic ridges
            // too thin to detect in the broad search. Leave the coastline alone.
            let interrupted = |(q, r): (Vec3, f32)| {
                hill(q) > -6.
                    || (0..24).any(|j| {
                        let (s, c) = (TAU * j as f32 / 12.).sin_cos();
                        let radius = if j < 12 { r } else { r * 0.55 };
                        hill(q + vec3(c, 0., s) * radius) > -5.8
                    })
            };
            if interrupted((p, 17.))
                || interrupted((d.monument, 14.))
                || (0..=13).any(|i| {
                    let (q, v) = d.road(12. + i as f32 * 4.);
                    [-8., -4., 0., 4., 8.]
                        .into_iter()
                        .any(|w| hill(q + Vec3::Y.cross(v) * w) > -5.8)
                })
                || (1..6).any(|i| hill(d.court.lerp(d.monument, i as f32 / 6.)) > -6.)
            {
                continue;
            }
            let slot = layouts.len();
            layouts.push(Layout::new(d, base));
            // Include the reservation halo, which extends beyond the bed.
            for j in cell(p.z - SEARCH)..=cell(p.z + SEARCH) {
                for i in cell(p.x - SEARCH)..=cell(p.x + SEARCH) {
                    bins[32 * j + i].push(slot)
                }
            }
            if layouts.len() >= wanted {
                break;
            }
        }
        Self {
            seed,
            layouts,
            bins,
        }
    }
    fn near(&self, p: Vec3) -> impl Iterator<Item = &Layout> {
        self.bins[32 * cell(p.z) + cell(p.x)]
            .iter()
            .map(|&i| &self.layouts[i])
    }
}
fn with_plan<T>(seed: u64, f: impl FnOnce(&Plan) -> T) -> T {
    // World previews can alternate between the active world and another seed.
    // Bound the cache while avoiding rebuilding the district map for every pixel.
    thread_local! {
        static PLANS: std::cell::RefCell<Vec<Plan>> = const { std::cell::RefCell::new(Vec::new()) };
    }
    PLANS.with(|slots| {
        if let Some(plan) = slots.borrow().iter().rev().find(|p| p.seed == seed) {
            return f(plan);
        }
        let next = Plan::new(seed);
        let mut cache = slots.borrow_mut();
        if cache.len() == 2 {
            cache.remove(0);
        }
        cache.push(next);
        f(cache.last().unwrap())
    })
}
pub(super) fn districts(seed: u64) -> Vec<District> {
    with_plan(seed, |plan| plan.layouts.iter().map(|q| q.d).collect())
}
/// Approximate signed horizontal clearance from masonry in metres. Negative
/// means the point is inside a reserved footprint. Capped at 46 m.
pub(super) fn distance(seed: u64, p: Vec3) -> f32 {
    let p = p.with_y(0.);
    if !(INNER - SEARCH..OUTER + SEARCH).contains(&p.abs().max_element()) {
        return MAX_GAP;
    }
    with_plan(seed, |plan| {
        plan.near(p)
            .map(|q| {
                let d = &q.d;
                let u = p - d.court;
                let z = u.dot(d.along).clamp(11., 60.);
                let x = u.dot(Vec3::Y.cross(d.along));
                let (w, slope) = d.curve(z);
                let t = (z + (x - w) * slope / (1. + slope * slope)).clamp(11., 60.);
                let lane = p.distance(d.road(t).0) - 5.;
                lane.min(u.length() - 12.).min(p.distance(d.monument) - 8.)
            })
            .fold(MAX_GAP, f32::min)
    })
}

// A former road is visible where currents sweep the paving clean. Its
// alignment changes continuously, including under the paving and fallen masonry.
impl Layout {
    fn relief<const HEIGHT: bool>(&self, p: Vec3) -> (Bed, f32) {
        let d = &self.d;
        let q = p - d.court;
        let along = q.dot(d.along);
        let across = q.dot(Vec3::Y.cross(d.along));
        let monument = d.monument - d.court;
        let strand = (q.dot(monument) / monument.length_squared()).clamp(0., 1.);
        let head = (q - monument).length();
        let reach = q.length();
        let walk = (q - monument * strand).length();
        let (sx, grad) = d.curve(along);
        let bank = across - sx;
        let t = along + (grad * bank / (1. + grad * grad)).clamp(-3., 3.);
        let road = bank.hypot(along - along.clamp(9., 59.));
        let noise = |period, salt| vnoise2(p.x / period, p.z / period, self.seed ^ salt) - 0.5;
        let rock = noise(10.6, 0x713) * 2.;
        let grain = noise(3.2, 0xbbd) * 2.;
        let wind = noise(23.3, 0x3c3) * 2.;
        // The civic apron becomes an asymmetric remnant of a slab.
        // The route to the monument spans a lower, scoured saddle.
        let shore = 3.7 * rock + 4.4 * wind;
        let apron = reach / self.shelf + shore;
        let main = ramp(75., 34., apron).max(ramp(38., 13., road + 0.52 * shore));
        let isle = ramp(38., 16., head + 0.5 * shore);
        let region = main.max(isle).max(ramp(20., 9., walk)) * ramp(EXTENT, 67., reach);
        if region <= 0. {
            return (Bed::default(), 0.);
        }
        let slip = (0.51 * bank + t * 0.19 + self.drift + 1.7 * wind + 0.22 * grain).sin();
        let sand = ramp(
            -0.42,
            0.83,
            slip * 0.58 + 0.38 * rock + 0.83 * wind + grain * 0.11,
        );
        let city = ramp(20., 11., reach + 0.84 * rock);
        let street = ramp(9.3, 2.6, road + 0.63 * grain);
        let temple = ramp(15., 7., head + 0.86 * rock);
        let bed = Bed {
            court: city * region,
            street: street * region,
            monument: temple * region,
            region,
            dune: sand * region,
        };
        if !HEIGHT {
            return (bed, 0.);
        }
        // Two short staircases are partly swallowed by the littoral drift.
        // Continuous ramps approximate the remnants at metre mesh spacing.
        let run = ramp(13., 61., t);
        let flight = |centre: f32| {
            let u = ((t - centre) * 0.60 + 2.).clamp(0., 4.);
            (u.floor() + ramp(0.13, 0.92, u.fract())) * 0.25
        };
        let level =
            self.court_height + self.rise * (0.54 * run + 0.24 * flight(26.) + 0.22 * flight(45.));
        let stone = 0.018 * grain + 0.066 * rock + 0.109 * wind;
        let dune = (1.12 * sand + 0.25 * slip + 0.14 * rock + 0.093 * grain)
            * ramp(0.8, 6., bank.abs())
            * ramp(14., 21., t);
        let paving = level + stone + dune * 0.57;
        let monument_floor = self.monument_height + stone;
        // Irregular, layered limestone frames the street. Keep breaks in
        // the ridges on different sides for independent ways in and out.
        let (east, north) = self.drift.sin_cos();
        let fold = (along * 0.29 + across * 0.136 + wind * 1.2 + self.drift).sin();
        let seam = (along * 0.68 - 0.39 * across + 1.2 * rock).sin();
        let scars = 0.5 * grain + 0.52 * rock + 0.3 * fold;
        let stairstep = (bank.abs() + 3.9 * rock + 1.7 * grain + self.fault * 5.).max(0.);
        let bend = 0.65 * wind + 0.46 * fold + 0.36 * seam;
        let spur = ramp(7., 19., stairstep)
            * ramp(32., 17., stairstep)
            * ramp(-0.86, 0.65, bend + bank.signum() * self.fault * 0.4)
            * ramp(5., 18., along);
        let side = 12.3 * spur + 0.6 * scars + 0.35 * seam + 0.73 * fold;
        let ridges = 2.1 * wind + 1.31 * rock + 0.28 * grain;
        let delta = along * east + across * north;
        let trench = ramp(23., 49., apron + 4. * bend)
            * ramp(-11., 22., delta + 4.1 * fold)
            * (6. + 6. * self.aspect.abs());
        let escarp = level + ridges + side - trench;
        let shelf_level = self.court_height + 7.2 * wind + 5.1 * rock + 0.8 * grain + 0.48 * seam;
        let spur = lerp(shelf_level, escarp, ramp(-9., 14., along + shore));
        let edge = head + 1.6 * rock + 0.91 * fold + 0.46 * grain;
        let base = lerp(self.court_height, self.monument_height, strand);
        let pass = 4. * strand * (1. - strand);
        let saddle =
            base - pass * (5.1 + 2.1 * self.aspect - 1.67 * rock) + 0.95 * grain + 0.44 * wind;
        let y = lerp(spur, saddle, ramp(21., 6., walk) * ramp(0.02, 0.37, strand));
        let jetty = monument_floor
            - ramp(11., 15., edge) * (1.8 + 1.52 * wind)
            - ramp(14., 21., edge) * (4.3 + 1.2 * self.aspect)
            - ramp(21., 27., edge) * (5.2 + 2.9 * wind)
            + 1.2 * scars;
        let outcrop = lerp(y, jetty, ramp(32., 18., edge));
        let y = lerp(outcrop, paving, ramp(15.2, 6.3, road + 0.48 * rock));
        let y = lerp(
            y,
            self.court_height + stone,
            ramp(22.5, 13.65, reach + 0.19 * rock),
        );
        let y = lerp(y, monument_floor, ramp(16., 9.7, head + 0.21 * rock));
        // Smooth cap on high rocks. Never lift a reef through the water.
        let wear = (y + 10.).max(0.);
        (bed, y - wear + wear / (1. + 0.235 * wear))
    }
}
fn field<const HEIGHT: bool>(seed: u64, p: Vec3) -> (Bed, f32) {
    let p = p.with_y(0.);
    if !(INNER - EXTENT..OUTER + EXTENT).contains(&p.abs().max_element()) {
        return (Bed::default(), 0.);
    }
    with_plan(seed, |plan| {
        plan.near(p)
            .find(|s| p.distance_squared(s.d.court) < EXTENT * EXTENT)
            .map_or_else(|| (Bed::default(), 0.), |q| q.relief::<HEIGHT>(p))
    })
}
pub(super) fn sample(seed: u64, p: Vec3) -> Bed {
    field::<false>(seed, p).0
}
pub(super) fn elevation(seed: u64, x: f32, z: f32, base: f32) -> f32 {
    let (b, h) = field::<true>(seed, vec3(x, 0., z));
    if b.region <= 0. {
        return base;
    }
    // Respect any naturally emergent coastline at the fringe of the district.
    lerp(base, h, b.region * ramp(-0.74, -4.6, base))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn district_layout_survives_seed_changes_and_thread_handoff() {
        let survey = |seed| {
            districts(seed)
                .into_iter()
                .map(|d| {
                    let q = d.road(46.).0;
                    (
                        d.key,
                        d.court,
                        d.monument,
                        q,
                        elevation(seed, q.x, q.z, -55.).to_bits(),
                    )
                })
                .collect::<Vec<_>>()
        };
        let a = survey(693417);
        assert_ne!(a, survey(405));
        assert_eq!(a, survey(693417));
        assert_eq!(
            a,
            std::thread::spawn(move || survey(693417)).join().unwrap()
        );
    }

    #[test]
    fn street_and_building_pads_follow_the_actual_seabed() {
        for seed in [693417, 2036, 405, 0, u64::MAX] {
            let sites = districts(seed);
            assert!((9..=14).contains(&sites.len()));
            let banks = pacific::banks(seed);
            let islands = lagoon::coves(seed);
            let height = |p: Vec3| terrain::preview(seed, 5, 2, p.x, p.z);
            for (i, d) in sites.iter().enumerate() {
                assert!(sites[..i]
                    .iter()
                    .all(|v| v.court.distance(d.court) >= 2. * EXTENT));
                assert!(banks
                    .iter()
                    .all(|b| d.court.distance(b.basin + b.out * 21.) >= 194.));
                assert!(islands.iter().all(|(p, _)| d.court.distance(*p) >= 128.));
                assert!(sample(seed, d.court).court > 0.99);
                assert!(sample(seed, d.monument).monument > 0.99);
                assert_eq!(d.street, d.road(36.).0);
                for (p, radius) in [(d.court, 12.), (d.monument, 8.)] {
                    let y = height(p);
                    assert!(y < -12.);
                    assert!(distance(seed, p.with_y(y)) < -7.);
                    for j in 0..16 {
                        let (s, c) = (j as f32 * TAU / 16.).sin_cos();
                        let q = p + vec3(c, 0., s) * radius;
                        assert!((height(q) - y).abs() < 0.38, "{seed} {q:?}");
                    }
                }
                let mut last = height(d.road(11.).0);
                for chainage in 12..=60 {
                    let (q, tangent) = d.road(chainage as f32);
                    let y = height(q);
                    assert!(tangent.is_normalized());
                    assert!(sample(seed, q).street > 0.97);
                    assert!(distance(seed, q) < -4.9);
                    assert!((y - last).abs() < 0.53, "{seed} {q:?} {last} {y}");
                    last = y;
                }
            }
        }
    }

    #[test]
    fn terrain_and_sand_masks_agree_across_streaming_seams() {
        for seed in [0, 81, 405] {
            for d in districts(seed) {
                for p in [d.court, d.monument, d.street] {
                    for axis in [Vec3::X, Vec3::Z] {
                        let u = axis.dot(p);
                        let q = p + axis * ((u / 64.).round() * 64. - u);
                        let e = axis * 0.001;
                        let a = sample(seed, q - e);
                        let b = sample(seed, q + e);
                        let y = |p: Vec3| elevation(seed, p.x, p.z, -54.);
                        assert!((a.region - b.region).abs() < 0.01);
                        assert!((a.dune - b.dune).abs() < 0.01);
                        assert!((y(q + e) - y(q - e)).abs() < 0.08);
                    }
                }
            }
        }
    }
}
