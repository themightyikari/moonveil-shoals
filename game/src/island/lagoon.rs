//! The tide builds a bank on the inside of a turn and cuts the opposite shore.
//! The same world-space courses drive bed elevation, sediments, reef growth
//! and wildlife. No calls into terrain or habitat here. Both need this field
//! before either of their caches can be published.
use super::world;
use crate::util::{lerp, smoothstep as ramp, vnoise2};
use glam::{vec3, Vec3};

#[derive(Clone, Copy)]
pub(super) struct Bed {
    pub channel: f32,
    pub beach: f32,
    pub garden: f32,
    pub shoal: f32,
    pub flow: Vec3,
}

#[derive(Clone, Copy)]
struct Bank {
    salt: u32,
    phase: f32,
    axis: Vec3,
    centre: f32,
    hand: f32,
    tide: f32,
    arc: f32,
    split: f32,
    run: f32,
    bar: f32,
    tidepool: f32,
    aperture: f32,
}
impl Bank {
    fn new(seed: u64) -> Self {
        let h = world::mix(seed ^ 0x5355_5246_4241_4e4b);
        let part = |i: u32| ((h >> i) & 1023) as f32 / 1023.;
        let (sn, cs) = (std::f32::consts::TAU * part(0)).sin_cos();
        Self {
            salt: (h >> 32) as u32,
            phase: std::f32::consts::TAU * part(10),
            axis: vec3(cs, 0., sn),
            centre: 4. + 7.8 * part(20),
            hand: if h & (1 << 30) == 0 { 1. } else { -1. },
            tide: 2.8 * part(31) - 1.4,
            arc: 0.78 + 0.51 * part(41),
            split: 9. + 4.5 * part(51),
            run: 2.6 * part(15) - 1.3,
            bar: 0.62 + 0.59 * part(29),
            tidepool: ramp(0.12, 0.93, part(37)),
            aperture: 0.89 + 0.25 * part(48),
        }
    }

    // The northern inlet sits between the headlands of the home island.
    // Its two branches merge below a changing spit. Open outer channels
    // still follow their own current, even near the home island.
    fn inlet(self, x: f32, z: f32) -> f32 {
        ramp(30., 14.5, (x - self.centre).abs()) * ramp(-47., -36., z) * ramp(-5., -16., z)
    }
    fn river(self, x: f32, z: f32) -> (f32, f32, f32, Vec3) {
        let s = (z + 42.) * 0.187;
        let (sn, cs) = (s + self.phase).sin_cos();
        let (run, drift) = (0.47 * s - self.phase).sin_cos();
        let centre = self.centre + 2.65 * sn + 1.74 * run;
        let d = x - centre;
        // At the head of a braided channel the two cuts can meet
        // again. A higher bar leaves a sandy spit above the water.
        let u = ramp(-39. + self.run, -21. + self.run, z);
        let fork = d - self.hand * (0.33 + self.split * u);
        let split = ramp(0., 1.5, d.abs() - fork.abs());
        let turn = (2.65 * cs + 1.74 * 0.47 * drift) * 0.187
            + split * self.hand * (self.split / 3.) * u * (1. - u);
        let bend = 1. + 0.11 * (z * 0.57 + self.phase).sin();
        let main = ramp(4.6, 1.28, d.abs() / (self.aperture * bend));
        let second = ramp(3.4, 0.93, fork.abs() * bend / self.aperture);
        let back = ((z + 21.7 + self.run + (d * 0.43 + self.phase).sin()) * 1.4)
            .hypot((d * self.hand - self.split * 0.44) * 0.51);
        let pan = ramp(6., 1.7, back) * self.tidepool;
        let open = main.max(second * 0.86).max(pan) * ramp(-15., -22., z);
        let bar = ramp(8.4, 3.8, d.abs().min(fork.abs()));
        let ridge = 1. - ramp(0.86, 5.6, (d.abs().min(fork.abs()) - 6.).abs());
        (open, bar, ridge, vec3(turn, 0., 1.).normalize())
    }
    fn shelf(self, x: f32, z: f32) -> (f32, f32, f32, Vec3) {
        let along = self.axis.x * x + self.axis.z * z;
        let across = self.axis.x * z - self.axis.z * x;
        let curl = vnoise2(along / 33., across / 22., self.salt ^ 0xc6a) - 0.5;
        let (sn, cs) = (along / 17. + self.phase).sin_cos();
        let t = across + 6.5 * sn + 10. * curl;
        let v = vnoise2(t / 33., along / 57., self.salt ^ 0x964) - 0.5;
        let fork = vnoise2((t + along * 0.72) / 31., along / 42., self.salt ^ 0x23e) - 0.5;
        let d = v.abs().min(fork.abs() * 1.42);
        let run = self.axis + self.axis.cross(Vec3::Y) * (-0.38 * cs + curl);
        (
            ramp(0.106, 0.018, d),
            ramp(0.172, 0.06, d),
            ramp(0.142, 0.025, (d - 0.127).abs()),
            run.normalize(),
        )
    }
    fn bed(self, p: Vec3) -> Bed {
        let (x, z) = (p.x, p.z);
        let local = self.inlet(x, z);
        let (mut channel, mut bar, mut ridge, mut flow) = self.shelf(x, z);
        if local > 0. {
            let (c, b, r, f) = self.river(x, z);
            channel = lerp(channel, c, local);
            bar = lerp(bar, b, local);
            ridge = lerp(ridge, r, local);
            // Pick ebb vs. flood once per bank. Picking a direction
            // at every sample would flip the current across a bend.
            flow = flow
                .lerp(if self.axis.z < 0. { -f } else { f }, local)
                .normalize_or(f);
        }
        let fleck = vnoise2(x / 9.6, z / 12.7, self.salt ^ 0x2b5);
        let fertile = vnoise2(
            (x + z * 0.37) / 18.,
            (z - x * 0.23) / 16.,
            self.salt ^ 0x8a6,
        );
        let beach = ramp(-2.35, -0.62, p.y) * ramp(1.87, 0.82, p.y) * (1. - channel * 0.62);
        let shoal = (1. - channel) * (0.21 + 0.79 * bar) * (0.54 + 0.46 * fleck);
        let garden = ramp(0.12, 0.71, 0.37 * ridge + 0.52 * fertile + 0.26 * fleck)
            * (1. - channel).powi(2)
            * ramp(-0.55, -2.12, p.y)
            * ramp(-31., -13., p.y);
        Bed {
            channel,
            beach,
            garden,
            shoal,
            flow,
        }
    }
}
// The outer plate is built from jittered elliptical banks. Reference those
// exact IDs and dimensions rather than dropping coves on a second lattice.
// Only shoulders likely to break the surface can offer a sheltered beach.
#[derive(Clone, Copy)]
struct Cove {
    bank: Bank,
    origin: Vec3,
    up: Vec3,
    right: Vec3,
    width: f32,
    reach: f32,
    hook: f32,
    back: f32,
}

impl Cove {
    fn at(seed: u64, i: i32, j: i32) -> Option<Cove> {
        let h = world::key(seed, BANKS, i, j, 0);
        let part = |b: u32| ((h >> b) & 255) as f32 / 255.;
        let kind = part(40);
        let ring = kind >= 0.39;
        // Leave a significant fraction of islands wild. The remaining
        // high slopes and submerged barrier reefs need their own biomes.
        if kind > 0.56 || (ring && part(48) < 0.34) || (!ring && part(48) > 0.80) {
            return None;
        }
        let k = world::mix(h ^ 0x41746f6c6c);
        let v = |b: u32| ((k >> b) & 1023) as f32 / 1023.;
        let (sn, cs) = (part(16) * std::f32::consts::TAU).sin_cos();
        let a = vec3(cs, 0., sn);
        let b = vec3(-sn, 0., cs);
        let major = 54. + 49. * part(24);
        let minor = 31. + 40. * part(32);
        let centre = vec3(
            PITCH * i as f32 - (part(0) - 0.5) * 166.,
            0.,
            PITCH * j as f32 - (part(8) - 0.5) * 166.,
        );
        let (point, normal) = if ring {
            // Inner shore of an open, broken caldera rim.
            let t = 0.68 + 1.78 * v(0);
            let (v, u) = t.sin_cos();
            let arc = 0.54 + 0.22 * part(56);
            (
                centre + arc * (major * u * a + minor * v * b),
                (u * a / major + v * b / minor).normalize(),
            )
        } else {
            // Work around the lee of the lower headland. Heavier islands
            // cast a wider shelter, with the exposed ridge left at the back.
            let t = (v(0) - 0.5) * 1.78;
            let (v, u) = t.sin_cos();
            (
                centre - 0.40 * major * u * a + 0.31 * minor * v * b,
                (u * a / major - v * b / minor).normalize(),
            )
        };
        // Recover real shoreline coordinates from the offshore noise warp.
        // A damped fit avoids jumping between opposite sides of tight folds.
        let salt = super::terrain::sand_salt(seed);
        let mut origin = point;
        for _ in 0..5 {
            let n =
                |scale: f32, id| 2. * vnoise2(origin.x / scale, origin.z / scale, salt ^ id) - 1.;
            let a = n(61., 0x41ac);
            let b = n(27., 0x1342);
            let delta = vec3(
                23. * a + 7.3 * b + 2.5 * n(8.6, 0x2042),
                0.,
                27. * n(127., 0x4f12) + 6.3 * b - 1.9 * n(2.51, 0x6363),
            );
            origin = origin.lerp(point - delta, 0.48);
        }
        if !(293.0..882.).contains(&origin.abs().max_element()) {
            return None;
        }
        Some(Self {
            bank: Bank::new(k),
            origin,
            up: normal,
            right: Vec3::Y.cross(normal),
            width: (0.83 + 0.66 * v(10)) * (if ring { 1.1 } else { 1. }),
            reach: 0.82 + 0.55 * v(20),
            hook: (v(30) - 0.5) * 0.52,
            back: if ring { 0.56 + 0.24 * v(40) } else { 1. },
        })
    }
    fn local(self, p: Vec3) -> (f32, f32) {
        let d = p - self.origin;
        let z = d.dot(self.up) / self.reach;
        let x = d.dot(self.right) / self.width + self.hook * z;
        // A high headland deflects the whole channel around its flank.
        // Open atolls instead admit a second arch of shallow water.
        let shore = if self.back < 1. {
            3.6 * (x * 0.217 + self.bank.phase).sin() * (1. - ramp(0., 21., x.abs()))
        } else {
            let d = (x * self.bank.hand + 6.4 + self.bank.tide).abs();
            (4.8 * ramp(9., 0., d) - 1.3 * ramp(4., 14., d)) * (0.48 + self.bank.tidepool)
        };
        let t = 1. - ramp(5., 19., z.abs());
        (x + self.bank.centre, z - 21.4 + shore * t)
    }
    fn mask(self, x: f32, z: f32) -> f32 {
        // Sinuous, patchy apron beyond the beach. It fades across the
        // original bed instead of drawing a constant rim on every atoll.
        let back = ramp(16.4 * self.back, 5.4 * self.back, z + 21.4);
        let w = 1.65 * (x * 0.35 + self.bank.phase).sin();
        let edge = ((x - self.bank.centre) / 24.).hypot(((z + 24.) + w) / 21.);
        ramp(1.19, 0.66, edge) * back
    }
}

// The 2 km world has fewer than a hundred exposed banks. Cache the small
// immutable list per worker, indexed by the tile bounding each inlet.
// Only world identity matters; a tile can be revisited from any direction.
pub(super) const PITCH: f32 = 208.;
pub(super) const BANKS: u64 = 0x42414e4b5f34304b;
struct Coasts {
    seed: u64,
    home: Bank,
    coast: Vec<Cove>,
    bins: Vec<Vec<usize>>,
}
fn cell(x: f32) -> usize {
    ((x / 64.).floor() as i32 + 16).clamp(0, 31) as usize
}
impl Coasts {
    fn plan(seed: u64) -> Self {
        let mut plan = Self {
            seed,
            home: Bank::new(seed),
            coast: Vec::new(),
            bins: vec![Vec::new(); 32 * 32],
        };
        for j in -5..=5 {
            for i in -5..=5 {
                let Some(c) = Cove::at(seed, i, j) else {
                    continue;
                };
                // A pair of colliding banks leaves a rocky passage.
                if plan
                    .coast
                    .iter()
                    .any(|other| c.origin.distance_squared(other.origin) < 106. * 106.)
                {
                    continue;
                }
                let k = plan.coast.len();
                plan.coast.push(c);
                for z in cell(c.origin.z - 55.)..=cell(c.origin.z + 55.) {
                    for x in cell(c.origin.x - 55.)..=cell(c.origin.x + 55.) {
                        plan.bins[z * 32 + x].push(k);
                    }
                }
            }
        }
        plan
    }
    fn project(&self, p: Vec3) -> Option<(Cove, f32, f32, f32)> {
        for &id in &self.bins[cell(p.z) * 32 + cell(p.x)] {
            let c = self.coast[id];
            let (x, z) = c.local(p);
            let w = c.mask(x, z);
            if w > 0. {
                return Some((c, x, z, w));
            }
        }
        None
    }
}
fn with_plan<T>(seed: u64, f: impl FnOnce(&Coasts) -> T) -> T {
    // World previews can alternate between the active world and another seed.
    // Bound the cache while avoiding rebuilding the district map for every pixel.
    thread_local! {
        static PLANS: std::cell::RefCell<Vec<Coasts>> = const { std::cell::RefCell::new(Vec::new()) };
    }
    PLANS.with(|slots| {
        if let Some(plan) = slots.borrow().iter().rev().find(|p| p.seed == seed) {
            return f(plan);
        }
        let next = Coasts::plan(seed);
        let mut cache = slots.borrow_mut();
        if cache.len() == 2 {
            cache.remove(0);
        }
        cache.push(next);
        f(cache.last().unwrap())
    })
}

pub(super) fn sample(seed: u64, p: Vec3) -> Bed {
    with_plan(seed, |plan| {
        let mut local = plan.home.bed(p);
        if let Some((c, x, z, w)) = plan.project(p) {
            let o = c.bank.bed(vec3(x, p.y, z));
            local.channel = lerp(local.channel, o.channel, w);
            local.beach = lerp(local.beach, o.beach, w);
            local.shoal = lerp(local.shoal, o.shoal, w);
            local.garden = lerp(local.garden, o.garden, w);
            let f = c.right * o.flow.x + c.up * o.flow.z;
            let sign = if plan.home.axis.dot(c.up) * c.bank.axis.z < 0. {
                -1.
            } else {
                1.
            };
            local.flow = local.flow.lerp(f * sign, w).normalize_or(f);
        }
        local
    })
}

pub(super) fn inlet(seed: u64, p: Vec3) -> f32 {
    with_plan(seed, |plan| {
        if p.x.abs().max(p.z.abs()) < 220. {
            plan.home.inlet(p.x, p.z)
        } else {
            plan.project(p).map_or(0., |q| q.3)
        }
    })
}

/// Suggested surface bearings in stable chart order. The first is the
/// home island. The pilot checks the actual rock and growth at arrival.
pub(super) fn coves(seed: u64) -> Vec<(Vec3, Vec3)> {
    with_plan(seed, |plan| {
        let centre = plan.home.centre;
        let mut out = Vec::with_capacity(1 + plan.coast.len());
        out.push((vec3(centre, 0.38, -37.), vec3(centre, 1., -18.)));
        for c in &plan.coast {
            let eye = c.origin - c.up * (14.5 * c.reach) + c.right * (c.hook * 14.5 * c.width);
            let look = c.origin + c.up * (4.3 * c.reach);
            out.push((eye.with_y(0.38), look.with_y(1.)));
        }
        out
    })
}

pub(super) fn offshore(seed: u64, x: f32, z: f32, y: f32) -> f32 {
    if !(-31.0..45.).contains(&y) || x.abs().max(z.abs()) < 220. {
        return y;
    }
    with_plan(seed, |plan| {
        let Some((c, a, b, w)) = plan.project(vec3(x, y, z)) else {
            return y;
        };
        let f = ramp(-31., -13., y) * ramp(45., 25., y);
        lerp(y, contour(c.bank, a, b), w * f)
    })
}

// Keep the main fairways and the edge of the resident plate fixed. Where
// the flanking ridges approach the sea, expose a crescent of dry carbonate
// grading into a broad knee-deep shelf. The split channel can be followed
// right into the head of the cove, with a return on the far side of the bar.
pub(super) fn elevation(seed: u64, x: f32, z: f32, base: f32) -> f32 {
    if x.abs() > 39. || !(-40.0..-7.).contains(&z) {
        return base;
    }
    let bank = Bank::new(seed);
    let dx = x - bank.centre;
    let cover = ramp(26., 13.5, dx.abs()) * ramp(-40., -34.6, z) * ramp(-7., -15., z);
    lerp(base, contour(bank, x, z), cover)
}
fn contour(bank: Bank, x: f32, z: f32) -> f32 {
    let dx = x - bank.centre;
    let wave = vnoise2(x / 7.1, z / 6.4, bank.salt ^ 0x19) - 0.5;
    let trim = vnoise2(x / 2.1, z / 3.3, bank.salt ^ 0x8cd) - 0.5;
    let reach = 21.4
        + bank.tide
        + 0.021 * bank.arc * dx * dx
        + 0.93 * (x * 0.41 + bank.phase).sin()
        + 1.04 * wave;
    let u = z + reach;
    let (channel, bar, _, _) = bank.river(x, z);
    let shore = u * 0.174 - 0.020 * (-u - 3.4).max(0.).powi(2) + 0.124 * wave + 0.085 * trim;
    let shoal = bank.bar * bar * ramp(1.8, -3.4, u) * (0.66 + 0.65 * wave);
    let depth = -2.52 + 0.17 * wave + 0.18 * (z * 0.53 + bank.phase).cos();
    let cut = (shore + shoal).min(depth) - 0.63 * ramp(-23., -35., z);
    lerp(shore + shoal, cut, channel)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channels_shelve_and_branch_before_reaching_the_berm() {
        for seed in [0, 81, 2036, 405, 1317, 507, 9597, u64::MAX] {
            let b = Bank::new(seed);
            // At half-metre intervals follow the deepest stretch of the
            // primary creek from the outer break to the head of the bay.
            let mut last = b.centre;
            let mut dry = 0;
            for i in 0..31 {
                let z = -36. + i as f32 * 0.5;
                let x = (-14..=14)
                    .map(|j| b.centre + 0.35 * j as f32)
                    .filter(|&x| i == 0 || (x - last).abs() < 0.85)
                    .min_by(|a, bx| {
                        let loss = |x: f32| (1. - b.river(x, z).0) + (last - x).abs() * 0.006;
                        loss(*a).total_cmp(&loss(*bx))
                    })
                    .unwrap();
                // The actual protected mouth ties into the existing shelf.
                let y = elevation(seed, x, z, -8.);
                assert!(y < -1.64, "seed {seed} at {x} {y} {z}");
                last = x;
            }
            let mut fork = false;
            for j in -28..=-18 {
                let mut was = false;
                let mut cuts = 0;
                for i in -25..=25 {
                    let x = b.centre + i as f32 * 0.5;
                    let z = j as f32;
                    let y = elevation(seed, x, z, 1.);
                    let t = sample(seed, vec3(x, y, z));
                    if y > 0.1 && t.beach > 0.3 {
                        dry += 1
                    }
                    let is_cut = y < -1.39 && t.channel > 0.5;
                    if !was && is_cut {
                        cuts += 1
                    }
                    was = is_cut;
                }
                fork |= cuts >= 2;
            }
            assert!(dry > 8 && fork, "seed {seed}, dry {dry}, fork {fork}");
            assert_eq!(elevation(seed, b.centre, -40., -9.7), -9.7);
            assert_eq!(elevation(seed, -54., -22., -7.2), -7.2);
        }
    }
    #[test]
    fn coves_follow_their_islands_and_stay_put_when_streaming() {
        let mut locations = std::collections::BTreeSet::new();
        for seed in [0, 2036, 81, 405, 1317, 507, 9597, u64::MAX] {
            let plan = Coasts::plan(seed);
            assert!(plan.coast.len() >= 6);
            let bearings = coves(seed);
            assert_eq!(bearings.len(), plan.coast.len() + 1);
            assert!(bearings[0].0.x.abs() < 15.);
            for (eye, target) in bearings {
                assert!(eye.is_finite() && target.is_finite());
                assert!(eye.distance(target) > 12.);
                assert!(inlet(seed, eye) > 0.40);
            }
            let mut signs = [false; 4];
            for c in &plan.coast {
                let p = c.origin;
                signs[2 * usize::from(p.x > 0.) + usize::from(p.z > 0.)] = true;
                assert!(inlet(seed, p) > 0.88);
                for q in [p, p + 10. * c.up, p - 10. * c.up, p + 18. * c.right] {
                    let b = sample(seed, q);
                    assert!(b.flow.is_normalized());
                    for w in [b.channel, b.beach, b.garden, b.shoal] {
                        assert!((0.0..=1.).contains(&w))
                    }
                    let a = inlet(seed, q);
                    let _ = inlet(seed.wrapping_add(1), q);
                    assert_eq!(a.to_bits(), inlet(seed, q).to_bits());
                }
            }
            assert!(signs.into_iter().filter(|&x| x).count() >= 3);
            let origin = plan.coast[0].origin;
            assert!(locations.insert((origin.x.to_bits(), origin.z.to_bits())));
        }
    }
    #[test]
    fn streaming_edges_match_across_signed_cells() {
        for seed in [81, 405, 2036] {
            for i in -15..16 {
                for j in -15..16 {
                    let p = vec3(i as f32 * 64., -4., j as f32 * 64.);
                    let d = vec3(0.001, 0., 0.001);
                    assert!((inlet(seed, p + d) - inlet(seed, p - d)).abs() < 0.006);
                    let a = sample(seed, p + d);
                    let b = sample(seed, p - d);
                    assert!((a.channel - b.channel).abs() < 0.01);
                    assert!((a.garden - b.garden).abs() < 0.01);
                    assert!(
                        (offshore(seed, p.x + d.x, p.z + d.z, -9.)
                            - offshore(seed, p.x - d.x, p.z - d.z, -9.))
                        .abs()
                            < 0.05
                    );
                }
            }
        }
    }
}
