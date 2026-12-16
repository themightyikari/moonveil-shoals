//! Pearl beds occupy the shoulders of drowned ridges. A strait curves
//! through the intervening rock and opens onto terraced gardens.
use super::{
    clearance, ember, lagoon, midnight, pacific, passage, ruins, terrain, world, Camera, Mesh,
};
use crate::util::{lerp, smoothstep as ramp, vnoise2, Rng, PI, TAU};
use glam::{vec3, Vec3};
const PEARL: u64 = 0x506561726c731414;
const REACH: f32 = 87.;
const CLIP: f32 = 47.;
const SEARCH: f32 = REACH + CLIP;
const UP: Vec3 = Vec3::Y;
pub(super) const GUIDE: usize = 29;
pub(super) const NAMES: [&str; 3] = ["Pearl gardens", "Luminous caverns", "Violet shelves"];
#[derive(Clone, Copy, Debug)]
pub(super) struct Field {
    pub garden: Vec3,
    pub cave: Vec3,
    pub shelf: Vec3,
    pub along: Vec3,
    pub key: u64,
    level: f32,
    bend: f32,
    drop: f32,
}
#[derive(Default, Clone, Copy)]
pub(super) struct Bed {
    pub region: f32,
    pub bowl: f32,
    pub cavern: f32,
    pub shelf: f32,
}
impl Field {
    fn new(p: Vec3, along: Vec3, key: u64, y: f32) -> Self {
        let mut g = Rng::new(key ^ PEARL);
        let side = UP.cross(along);
        let garden = p - along * g.range(33., 39.) + side * g.sym() * 7.;
        let shelf = p + along * g.range(33., 41.) + side * g.sym() * 11.;
        Self {
            garden,
            cave: p,
            shelf,
            along,
            key,
            level: lerp(y.clamp(-31., -21.), -g.range(22., 29.), 0.45),
            bend: g.sym() * 1.53,
            drop: g.range(6., 11.),
        }
    }
    fn side(&self) -> Vec3 {
        UP.cross(self.along)
    }
    pub(super) fn throat(&self, t: f32) -> Vec3 {
        self.cave + self.along * t + self.side() * self.bend * (t * 0.18).sin()
    }
    fn section(&self, p: Vec3) -> (f32, f32) {
        let v = self.shelf - self.garden;
        let u = (p - self.garden).dot(v) / v.length_squared();
        let k = p.distance(self.garden + u.clamp(0., 1.) * v);
        (k, u)
    }
    fn gap(&self, p: Vec3) -> f32 {
        let (k, _) = self.section(p);
        (k - 9.2)
            .min(p.distance(self.garden) - 17.6)
            .min(p.distance(self.cave) - 18.2)
            .min(p.distance(self.shelf) - 22.4)
    }
    fn sample<const H: bool>(&self, p: Vec3) -> (Bed, f32) {
        if p.distance_squared(self.cave) > REACH * REACH {
            return (Default::default(), 0.);
        }
        let (k, u) = self.section(p);
        let s = p.distance(self.garden);
        let c = p.distance(self.cave);
        let d = p.distance(self.shelf);
        let v = self.key as u32;
        let noise = |r: f32, n: u32| 2. * vnoise2(p.x / r, p.z / r, v ^ n) - 1.;
        let bank = noise(13.2, 9);
        let region = ramp(34., 15., k.min(d - 7.).min(c - 3.) + bank * 2.6);
        if region <= 0. {
            return (Default::default(), 0.);
        }
        let bed = Bed {
            region,
            bowl: ramp(17., 5., s),
            cavern: ramp(19., 8., c),
            shelf: ramp(24., 10., d),
        };
        if !H {
            return (bed, 0.);
        }
        let along = (p - self.cave).dot(self.along);
        let sx = (p - self.throat(along)).dot(self.side()).abs();
        let r = noise(5.7, 17);
        let ripple = (1.55 * along + 2.6 * r + 2.8 * bank).sin();
        let datum = self.level + self.drop * (0.5 - ramp(0.08, 0.9, u));
        let sand =
            (0.11 * noise(1.4, 37) + 0.3 * r + 0.7 * bank + 0.1 * ripple) * (1. - 0.72 * bed.bowl);
        let bank_rise = (r * 1.35 + 0.23 * ripple + bank * 1.6 + 0.97) * ramp(6., 17., k);
        let cliff = ramp(3.8, 9.7, sx + r) * ramp(20., 11., along.abs()) * ramp(21., 12., sx);
        let w = (p - self.shelf).dot(self.side()) + 1.18 * (along * 0.33).sin() + 0.74 * r;
        let rim = 1.6 * ramp(3., 5., w.abs())
            + 1.85 * ramp(7., 9., w.abs())
            + 2.47 * ramp(11.5, 14., w.abs());
        let step = bed.shelf * rim * (0.96 + 0.11 * bank + 0.1 * w.signum());
        (
            bed,
            datum + sand + bank_rise + step - 1.35 * bed.bowl
                + cliff * (7.5 + 1.5 * bank + 1.2 * r),
        )
    }
}
struct Plan {
    seed: u64,
    sites: Vec<Field>,
    bins: Vec<Vec<usize>>,
}
fn cell(x: f32) -> usize {
    ((x / 64.).floor() as i32 + 16).clamp(0, 31) as usize
}
impl Plan {
    fn new(seed: u64) -> Self {
        let bed = terrain::pacific_plate(seed, 1);
        let peak = terrain::pacific_plate(seed, 2);
        let trenches = midnight::fields(seed);
        let rifts = ember::fields(seed);
        let towns = ruins::districts(seed);
        let banks = pacific::banks(seed);
        let lagoons = lagoon::coves(seed);
        let mut picks = Vec::new();
        // A circular broad phase alone rejects good routes parallel to
        // other habitats. The narrower test protects each end of the
        // corridor and the full 44m blend width around it.
        let open = |p: Vec3| {
            banks
                .iter()
                .all(|q| p.distance_squared(q.basin + q.out * 21.) >= 146. * 146.)
                && lagoons
                    .iter()
                    .all(|&(q, _)| p.distance_squared(q) >= 95. * 95.)
                && towns
                    .iter()
                    .all(|q| p.distance_squared(q.court) >= 137. * 137.)
                && rifts
                    .iter()
                    .all(|q| p.distance_squared(q.fissure) >= 124. * 124.)
        };
        // Consider shallower sites first, away from the other sculpted districts.
        for i in 0..6800 {
            let key = world::key(seed, PEARL, 0, 0, i);
            let mut g = Rng::new(key);
            let p = vec3(g.sym() * 906., 0., g.sym() * 906.);
            if p.abs().max_element() < 363.
                || trenches
                    .iter()
                    .any(|t| p.distance_squared(t.cave) < (REACH * 2.).powi(2))
                || !open(p)
            {
                continue;
            }
            let narrow = banks
                .iter()
                .any(|q| p.distance_squared(q.basin + q.out * 21.) < 193. * 193.)
                || lagoons
                    .iter()
                    .any(|&(q, _)| p.distance_squared(q) < 136. * 136.)
                || towns
                    .iter()
                    .any(|q| p.distance_squared(q.court) < 179. * 179.)
                || rifts
                    .iter()
                    .any(|q| p.distance_squared(q.fissure) < 170. * 170.);
            let y = bed(p);
            if y > -18. {
                continue;
            }
            let yaw = g.f32() * TAU;
            let mut best = f32::MIN;
            let mut candidate = None;
            for j in 0..6 {
                let (s, c) = (yaw + j as f32 * TAU / 6.).sin_cos();
                let d = Field::new(p, vec3(c, 0., s), key, y);
                if narrow && !(open(d.garden) && open(d.shelf)) {
                    continue;
                }
                let a = bed(d.garden);
                let b = bed(d.shelf);
                if a.max(b) > -12. {
                    continue;
                }
                let score =
                    -0.43 * (y + 26.).abs() - 0.26 * (a + 19.).abs() - 0.19 * (b + 33.).abs()
                        + 0.29 * (a - b).clamp(-14., 18.)
                        + 4. * g.sym();
                if score > best {
                    best = score;
                    candidate = Some(d)
                }
            }
            if let Some(d) = candidate {
                let primary = i < 2360 && y <= -20. && bed(d.garden).max(bed(d.shelf)) <= -13.;
                let rank = if primary { best } else { best - 120. };
                picks.push((d, if narrow { rank - 290. } else { rank }))
            }
        }
        picks.sort_by(|a, b| b.1.total_cmp(&a.1));
        let mut sites = Vec::<Field>::new();
        let mut bins = vec![Vec::new(); 1024];
        let wanted = 7 + (world::mix(seed ^ PEARL ^ 0xd1) % 6) as usize;
        for (d, _) in picks {
            if sites
                .iter()
                .any(|v| v.cave.distance_squared(d.cave) < (2. * REACH).powi(2))
            {
                continue;
            }
            // Keep even narrow surface crests, on all relief settings.
            if [d.garden, d.shelf, d.cave, d.throat(-23.), d.throat(16.)]
                .iter()
                .any(|&q| {
                    peak(q) > -5.
                        || (0..18).any(|k| {
                            let (s, c) = (k as f32 * TAU / 9.).sin_cos();
                            peak(q + vec3(c, 0., s) * if k < 9 { 18. } else { 9. }) > -4.3
                        })
                })
            {
                continue;
            }
            let p = d.cave;
            for j in cell(p.z - SEARCH)..=cell(p.z + SEARCH) {
                for i in cell(p.x - SEARCH)..=cell(p.x + SEARCH) {
                    bins[32 * j + i].push(sites.len())
                }
            }
            sites.push(d);
            if sites.len() == wanted {
                break;
            }
        }
        Self { seed, sites, bins }
    }
    fn near(&self, p: Vec3) -> impl Iterator<Item = &Field> {
        self.bins[32 * cell(p.z) + cell(p.x)]
            .iter()
            .map(|&i| &self.sites[i])
    }
}

fn plan<T>(seed: u64, f: impl FnOnce(&Plan) -> T) -> T {
    thread_local! {
        static PLANS:std::cell::RefCell<Vec<Plan>>=const{std::cell::RefCell::new(Vec::new())};
    }
    PLANS.with(|plans| {
        if let Some(p) = plans.borrow().iter().rev().find(|p| p.seed == seed) {
            return f(p);
        }
        let next = Plan::new(seed);
        let mut cache = plans.borrow_mut();
        if cache.len() == 2 {
            cache.remove(0);
        }
        cache.push(next);
        f(cache.last().unwrap())
    })
}
pub(super) fn fields(seed: u64) -> Vec<Field> {
    plan(seed, |p| p.sites.clone())
}
pub(super) fn gap(seed: u64, p: Vec3) -> f32 {
    let p = p.with_y(0.);
    if p.abs().max_element() < 355. - SEARCH {
        return CLIP;
    }
    plan(seed, |q| q.near(p).map(|v| v.gap(p)).fold(CLIP, f32::min))
}
fn field<const H: bool>(seed: u64, p: Vec3) -> (Bed, f32) {
    let p = p.with_y(0.);
    if p.abs().max_element() < 355. - REACH {
        return (Default::default(), 0.);
    }
    plan(seed, |q| {
        q.near(p)
            .map(|v| v.sample::<H>(p))
            .find(|(b, _)| b.region > 0.)
            .unwrap_or_default()
    })
}
pub(super) fn sample(seed: u64, p: Vec3) -> Bed {
    field::<false>(seed, p).0
}
pub(super) fn elevation(seed: u64, x: f32, z: f32, base: f32) -> f32 {
    let (bed, y) = field::<true>(seed, vec3(x, 0., z));
    lerp(base, y, bed.region * ramp(-1.15, -5.4, base))
}

#[path = "nacre/garden.rs"]
mod garden;
#[path = "nacre/soundings.rs"]
mod soundings;
pub(super) use garden::populate;
pub(super) use soundings::{guide, visit};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeded_fields_have_separate_beds_and_reserved_approaches() {
        for seed in [693417, 405, 2036] {
            let basins = fields(seed);
            assert!(basins.len() >= 2);
            let trenches = midnight::fields(seed);
            for (i, f) in basins.iter().enumerate() {
                assert!(trenches
                    .iter()
                    .all(|q| f.cave.distance(q.cave) >= 2. * REACH));
                assert!(basins[..i]
                    .iter()
                    .all(|q| f.cave.distance(q.cave) >= 2. * REACH));
                assert!(sample(seed, f.garden).bowl > 0.99);
                assert!(sample(seed, f.cave).cavern > 0.99);
                assert!(sample(seed, f.shelf).shelf > 0.99);
                for p in [f.garden, f.cave, f.shelf] {
                    let deep = elevation(seed, p.x, p.z, -50.);
                    assert!((-44. ..-10.).contains(&deep));
                    assert!(gap(seed, p.with_y(deep)) <= -15.);
                    assert_eq!(elevation(seed, p.x, p.z, 0.), 0.);
                }
                for k in -24..=24 {
                    let p = f.throat(k as f32 * 0.5);
                    let (_, height) = f.sample::<true>(p);
                    assert!(height.is_finite());
                    assert!(gap(seed, p) < -6.);
                }
            }
        }
    }

    #[test]
    fn plan_rebuilds_identically_after_cache_eviction() {
        let fingerprint = |seed| {
            fields(seed)
                .iter()
                .map(|f| {
                    (
                        f.key,
                        f.cave.to_array().map(f32::to_bits),
                        f.along.to_array().map(f32::to_bits),
                    )
                })
                .collect::<Vec<_>>()
        };
        let before = fingerprint(1317);
        assert_ne!(before, fingerprint(405));
        assert_ne!(before, fingerprint(507));
        assert_eq!(before, fingerprint(1317));
    }
}
