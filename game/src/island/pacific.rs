//! Exposed banks where a broken volcanic plateau falls into deep water.
//! Plan first on the underlying geology. Terrain, growth, wrecks and pilot
//! bearings can then independently query the same bank, in any tile order.
use super::{lagoon, terrain, world};
use crate::util::{lerp, smoothstep as ramp, vnoise2, Rng, TAU};
use glam::{vec3, Vec3};

#[derive(Clone, Copy, Debug)]
pub(super) struct Bank {
    pub basin: Vec3,
    pub tower: Vec3,
    pub lip: Vec3,
    pub out: Vec3,
    pub large: bool,
}
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Bed {
    pub reef: f32,
    pub sand: f32,
    pub tower: f32,
    pub drop: f32,
    pub out: Vec3,
}
#[derive(Clone, Copy)]
struct Pillar {
    centre: Vec3,
    axis: Vec3,
    width: f32,
    reach: f32,
    top: f32,
    phase: f32,
}
struct Shelf {
    bank: Bank,
    mid: Vec3,
    salt: u32,
    phase: f32,
    floor: f32,
    toe: f32,
    reach: f32,
    span: f32,
    pillars: Vec<Pillar>,
}
impl Shelf {
    fn new(key: u64, basin: Vec3, out: Vec3, large: bool) -> Self {
        let mut r = Rng::new(key);
        let right = Vec3::Y.cross(out) * if r.chance(0.5) { 1. } else { -1. };
        let mid = basin + out * 21.;
        let size = if large { 1. } else { r.range(0.72, 0.93) };
        let lip = basin + out * (r.range(43., 51.) * size);
        let tower = lip - out * r.range(5., 11.) + right * r.range(15., 24.);
        let bank = Bank {
            basin,
            tower,
            lip,
            out,
            large,
        };
        let mut pillars = Vec::with_capacity(7);
        let mut add = |r: &mut Rng, centre: Vec3, width: f32, top: f32| {
            let (s, c) = r.range(-1.4, 1.4).sin_cos();
            pillars.push(Pillar {
                centre,
                axis: right * c + out * s,
                width,
                reach: width * r.range(1.04, 1.41),
                top,
                phase: TAU * r.f32(),
            });
        };
        // Dissolution changes crown width and height without moving
        // neighbouring features or advancing their random stream.
        let mut karst = Rng::new(world::mix(key ^ 0x50494c4c));
        add(
            &mut r,
            tower,
            karst.range(8.25, 11.85),
            -karst.range(5.9, 8.8),
        );
        // Broken spurs, with one side of the pass eroded more than the
        // other. Leave a saddle at the lip, clear of the primary crown.
        for i in 0..5 {
            let (side, forward, width) = match i {
                0 => (-r.range(17., 26.), -r.range(2., 10.), r.range(6., 10.)),
                1 => (r.range(31., 43.), -r.range(5., 22.), r.range(7., 11.)),
                2 => (-r.range(36., 45.), -r.range(9., 19.), r.range(5., 10.)),
                3 => (r.range(13., 27.), r.range(9., 16.), r.range(6., 9.)),
                _ => (-r.range(11., 24.), r.range(11., 18.), r.range(6., 10.)),
            };
            if i > 0 && r.chance(0.35) {
                continue;
            }
            let p = lip + right * side + out * forward;
            let high = if i < 3 {
                -r.range(7., 16.)
            } else {
                -r.range(13., 23.)
            };
            add(&mut r, p, width, high);
        }
        Self {
            bank,
            mid,
            pillars,
            salt: key as u32,
            phase: r.f32() * TAU,
            floor: -r.range(23., 31.),
            toe: -r.range(68., 91.),
            reach: r.range(90., 98.) * size,
            span: r.range(76., 92.) * size,
        }
    }
}

const BANKS: u64 = 0x4d50_4143_4946_4943;
const RADIUS: f32 = 101.;
struct Plan {
    seed: u64,
    sites: Vec<Shelf>,
    bins: Vec<Vec<usize>>,
}
fn cell(x: f32) -> usize {
    ((x / 64.).floor() as i32 + 16).clamp(0, 31) as usize
}
impl Plan {
    fn new(seed: u64) -> Self {
        let mut sites: Vec<Shelf> = Vec::new();
        let mut bins = vec![Vec::new(); 1024];
        let sound = terrain::pacific_plate(seed, 1);
        let cliffs = terrain::pacific_plate(seed, 2);
        let lagoons = lagoon::coves(seed);
        let mut choices = Vec::new();
        // Sample headlands, reserving the lower shores and charted
        // lagoons. A continental scarp wants a significant depth change
        // across an approach from a submerged bench to open ocean.
        for i in 0..1050 {
            let k = world::key(seed, BANKS, 0, 0, i);
            let mut r = Rng::new(k);
            let p = vec3(r.sym() * 869., 0., r.sym() * 869.);
            if p.abs().max_element() < 403. {
                continue;
            }
            let h = sound(p);
            if !(-51.0..-12.0).contains(&h) {
                continue;
            }
            let phase = r.f32() * TAU;
            let mut best = f32::MIN;
            let mut out = Vec3::Z;
            for j in 0..8 {
                let (s, c) = (phase + j as f32 * TAU / 8.).sin_cos();
                let dir = vec3(c, 0., s);
                let relief = 0.66 * sound(p + 72. * dir) + 0.34 * sound(p + 101. * dir);
                let score = h - relief;
                if score > best {
                    best = score;
                    out = dir;
                }
            }
            let mid = p + out * 21.;
            if best < 9.
                || lagoons
                    .iter()
                    .any(|(q, _)| mid.distance_squared(*q) < 160. * 160.)
            {
                continue;
            }
            let right = Vec3::Y.cross(out);
            let high = [
                p - out * 42.,
                p + right * 45.,
                p - right * 45.,
                p + out * 39. + right * 36.,
                p + out * 39. - right * 36.,
            ]
            .into_iter()
            .map(&sound)
            .fold(h, f32::max);
            if high > -6.5 {
                continue;
            }
            let score = best.min(49.) - 1.21 * (h + 28.).abs() - 0.63 * (high + 18.).max(0.)
                + 11. * r.sym();
            choices.push((score, k, p, out));
        }
        let wanted = 10 + (world::mix(seed ^ BANKS) % 7) as usize;
        let wide = 2 + (world::mix(seed ^ BANKS ^ 0x27) % 4) as usize;
        choices.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, k, basin, out) in choices {
            let mid = basin + out * 21.;
            if sites
                .iter()
                .any(|s| mid.distance_squared(s.mid) < (2. * RADIUS).powi(2))
            {
                continue;
            }
            let slot = sites.len();
            let shelf = Shelf::new(k, basin, out, slot < wide);
            // Small surviving pieces of volcanic rim can hide between
            // the initial soundings. A transport needs a wide, continuous
            // sand sheet, even on the steepest island setting.
            if cliffs(shelf.bank.tower) > -5.
                || (slot < wide
                    && (1..=5).any(|j| {
                        let count = 8 * j;
                        (0..count).any(|i| {
                            let (s, c) = ((i as f32 + 0.5) * TAU / count as f32).sin_cos();
                            let q = out * (26. * s) + Vec3::Y.cross(out) * (35. * c);
                            cliffs(basin + q * (j as f32 / 5.)) > -5.3
                        })
                    }))
            {
                continue;
            }
            sites.push(shelf);
            for z in cell(mid.z - RADIUS)..=cell(mid.z + RADIUS) {
                for x in cell(mid.x - RADIUS)..=cell(mid.x + RADIUS) {
                    bins[z * 32 + x].push(slot);
                }
            }
            if sites.len() >= wanted {
                break;
            }
        }
        Self { seed, sites, bins }
    }
    fn at(&self, p: Vec3) -> Option<&Shelf> {
        self.bins[cell(p.z) * 32 + cell(p.x)]
            .iter()
            .map(|&i| &self.sites[i])
            .find(|s| s.mid.distance_squared(p.with_y(0.)) < RADIUS * RADIUS)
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

pub(super) fn banks(seed: u64) -> Vec<Bank> {
    with_plan(seed, |s| s.sites.iter().map(|q| q.bank).collect())
}
pub(super) fn towers(seed: u64) -> Vec<Vec3> {
    with_plan(seed, |s| {
        s.sites
            .iter()
            .flat_map(|q| q.pillars.iter().map(|p| p.centre))
            .collect()
    })
}

// The lip follows warped bedding planes. The face is cut in two stages,
// interrupted by a quieter bench where the bottom current turns along
// the shelf. Both steps vary with position along each break.
impl Shelf {
    #[inline]
    fn profile<const HEIGHT: bool>(&self, p: Vec3) -> (Bed, f32) {
        let a = self.bank;
        let u = Vec3::Y.cross(a.out);
        let d = p - a.basin;
        let x = d.dot(u);
        let z = d.dot(a.out);
        let n = |size: f32, id| vnoise2(p.x / size, p.z / size, self.salt ^ id) * 2. - 1.;
        let broad = n(22.7, 0xac7f);
        let veins = n(7.4, 0x7531);
        let radius = (x / self.span).hypot((z - 21.) / self.reach);
        let edge = ramp(1.0, 0.57, radius + 0.052 * broad + 0.021 * veins);
        // Some banks have a large sediment trap. Keep the trapped sand
        // gently rippled right across the supports of a grounded plane.
        let c = (0.17 * x + 0.054 * z + self.phase + 0.64 * broad).sin();
        let sand = if a.large {
            let r = (x / 35.).hypot(z / 26.);
            ramp(1.39 + 0.076 * veins + 0.076 * c, 1.012, r)
        } else {
            let r = ((x + 4.8 * c) / 23.).hypot((z + 1.7 * veins) / 16.);
            ramp(1.44, 0.67, r + 0.24 * broad)
        };
        let q = (p - a.lip).dot(a.out);
        let arch = (x * 0.103 + self.phase + broad).sin();
        let gap = ramp(-0.36, 0.74, 0.54 * arch + 0.46 * broad);
        let offset = q + 2.75 * arch + 4.1 * broad + 1.45 * veins + 0.0028 * x * x;
        let ledge = offset - 3.9 * c + 1.3 * veins;
        let drop = ramp(-9., 5., offset) * ramp(45., 29., offset);
        let mut foot: f32 = 0.;
        let mut y = if HEIGHT {
            let top = self.floor + 2.7 + 2.08 * broad + 1.13 * veins + 0.67 * c;
            let bench = -43. - 8. * gap + 3.1 * broad + 1.9 * veins;
            let shelf = lerp(top, bench, ramp(0., 17. + 4.6 * gap, offset));
            let bank = lerp(
                shelf,
                self.toe + 3.8 * veins + 1.9 * arch,
                ramp(18., 41. - 6. * gap, ledge),
            );
            let strata =
                (bank * 0.78 + veins * 1.3).sin() + 0.32 * (bank * 1.76 + 2.4 * broad).sin();
            bank + drop * strata * 0.61
        } else {
            0.
        };
        // Raise each spur from the same scarp. Adjacent column bases merge
        // without stacking their heights. An indented heel and an uneven
        // shoulder leave steep strips separated by ledges for fan colonies.
        for h in &self.pillars {
            let off = p - h.centre;
            let long = off.dot(h.axis) / h.reach;
            let side = off.dot(Vec3::Y.cross(h.axis)) / h.width;
            let r = long.hypot(side);
            if r >= 1.75 {
                continue;
            }
            let groove = (long * 6.3 + h.phase + 1.24 * veins).sin();
            let tooth = (side * 5.1 + h.phase * 2.4 + broad).cos();
            let rib = 0.077 * groove + 0.062 * tooth + 0.121 * veins;
            let wear = r + rib * ramp(0.07, 0.62, r);
            // Alternate between a high split crest and a broken shoulder.
            // Both follow the pillar's individual grain, so even adjacent
            // towers expose different facets to a swim along the fault.
            let notch = ramp(0.31, 0.03, (side + 0.22 * long + 0.14 * groove).abs())
                * ramp(0.1, 0.63, -long);
            let spur = ((long - 0.73) * 0.82).hypot(side + 0.26 * tooth) + 0.42 * rib;
            let spur_mask = ramp(0.63, 0.23, spur) * ramp(1.63, 1.32, r);
            let apron = ramp(1.66, 0.86, wear) * ramp(1.75, 1.52, r);
            foot = foot.max(ramp(1.43, 0.45, wear).max(spur_mask));
            if HEIGHT {
                let flank = 0.53 * groove + 0.76 * tooth;
                let rise = y.max(h.top - 12.2 + 2.6 * flank + 1.6 * broad);
                let foot = lerp(y, rise, apron);
                let shoulder = ramp(1.02, 0.66, wear + 0.096 * tooth + 0.26 * notch);
                let step = lerp(foot, foot.max(h.top - 7.7 + 1.4 * flank), shoulder);
                let spur_top = h.top - 4.5 + 1.28 * flank + 1.27 * broad;
                let broken = lerp(step, step.max(spur_top), spur_mask);
                let joint = ramp(0.71, 0.34, wear + 0.10 * side + 0.23 * notch);
                let crown = ramp(0.46, 0.14, wear - 0.09 * groove);
                let cap = h.top + 0.65 * veins + 0.69 * flank - 2.68 * (1. - crown);
                y = lerp(broken, broken.max(cap), joint);
            }
        }
        let core =
            edge.max(sand).max(foot * 0.92) * ramp(RADIUS, 85., (p - self.mid).with_y(0.).length());
        let bed = Bed {
            reef: core,
            out: a.out,
            sand: sand * core,
            drop: drop * core * (1. - sand),
            tower: foot * core * (1. - sand),
        };
        if HEIGHT {
            let small = n(2.33, 0x7b46);
            // Keep relief sub-metre on the sand sheet. Broken ribbons
            // at its margin grow into the coarser ribs on the bank.
            let ripple = (0.52 * x + 0.16 * z + 1.41 * veins).sin();
            let sediment =
                self.floor + 0.21 * broad + 0.12 * veins + 0.048 * small + 0.052 * ripple;
            let chalk = y + 0.43 * small + 0.17 * (y * 1.67 + 0.62 * broad).sin();
            y = lerp(chalk.min(-4.9), sediment, sand);
        }
        (bed, y)
    }
}
pub(super) fn sample(seed: u64, p: Vec3) -> Bed {
    if !(281.0..992.).contains(&p.x.abs().max(p.z.abs())) {
        return Bed::default();
    }
    with_plan(seed, |plan| {
        plan.at(p)
            .map_or_else(Bed::default, |s| s.profile::<false>(p).0)
    })
}
pub(super) fn elevation(seed: u64, x: f32, z: f32, base: f32) -> f32 {
    if !(281.0..992.).contains(&x.abs().max(z.abs())) {
        return base;
    }
    let p = vec3(x, 0., z);
    with_plan(seed, |plan| {
        let Some(s) = plan.at(p) else { return base };
        let (bed, y) = s.profile::<true>(p);
        // Retain any emergent land and wave-cut rock at the margins.
        lerp(base, y, bed.reef * ramp(-1., -4.6, base))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bank_masks_and_geology_meet_at_the_same_shelf() {
        for seed in [693417, 2036, 405, 27, u64::MAX] {
            let sites = banks(seed);
            assert!(sites.iter().any(|q| q.large));
            assert!(sites.iter().any(|q| !q.large));
            let sounding = |p: Vec3| terrain::preview(seed, 5, 2, p.x, p.z);
            for b in sites {
                let sand = sounding(b.basin);
                let summit = sounding(b.tower);
                let lip = sounding(b.lip);
                let scarp = sounding(b.lip + b.out * 38.);
                assert!(b.out.is_normalized());
                assert!(
                    summit > sand + 8. && summit < -4.6,
                    "{seed} {b:?} {summit} {sand}"
                );
                assert!(sample(seed, b.tower).tower > 0.55);
                assert!(lip - scarp > 10., "{seed} {b:?} {lip} {scarp}");
                if b.large {
                    // The pad edge can graze the tip of an older submerged
                    // volcanic rim. Include that edge on the steepest world.
                    for i in 0..24 {
                        let (s, c) = (TAU * i as f32 / 24.).sin_cos();
                        let q = b.basin + b.out * (26. * s) + Vec3::Y.cross(b.out) * (35. * c);
                        let bed = sample(seed, q);
                        assert!(bed.sand > 0.97 && bed.tower < 0.03);
                        assert!((sounding(q) - sand).abs() < 0.96, "{seed} {b:?} {q:?}");
                    }
                }
            }
            for (eye, _) in lagoon::coves(seed) {
                assert_eq!(sample(seed, eye).reef, 0.);
            }
        }
    }

    #[test]
    fn shoreline_order_and_thread_do_not_move_the_shelf() {
        let read = |seed| {
            let mut points = Vec::new();
            for b in banks(seed) {
                for q in [b.basin, b.tower, b.lip] {
                    points.push((
                        q.to_array().map(f32::to_bits),
                        elevation(seed, q.x, q.z, -33.).to_bits(),
                    ));
                }
            }
            points
        };
        let first = read(2036);
        assert_ne!(read(405), first);
        assert_eq!(read(2036), first);
        assert_eq!(
            std::thread::spawn(move || read(2036)).join().unwrap(),
            first
        );
    }

    #[test]
    fn signed_tile_borders_share_the_same_coral_and_drop_masks() {
        for seed in [0, 81, 405] {
            for b in banks(seed) {
                for centre in [b.lip, b.tower, b.basin] {
                    for axis in [Vec3::X, Vec3::Z] {
                        let t = axis.dot(centre);
                        let q = centre + axis * ((t / 64.).round() * 64. - t);
                        let e = axis * 0.001;
                        let a = sample(seed, q + e);
                        let b = sample(seed, q - e);
                        for (l, r) in [
                            (a.reef, b.reef),
                            (a.sand, b.sand),
                            (a.tower, b.tower),
                            (a.drop, b.drop),
                        ] {
                            assert!((l - r).abs() < 0.01);
                        }
                        let y = |p: Vec3| elevation(seed, p.x, p.z, -52.);
                        assert!((y(q + e) - y(q - e)).abs() < 0.16);
                    }
                }
            }
        }
    }
}
