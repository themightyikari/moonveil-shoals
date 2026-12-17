//! Root positions use island-local addresses. Broad differences in
//! moisture, aspect and exposure are sampled on the terrain. Short-range
//! swathes change shape across that field. Trails crop the plants first
//! and only become bare along their actual tread.
use super::*;
mod banks;
pub(super) mod greens;
mod scrub;
use crate::island::littoral;
use crate::island::upland::{
    self,
    Kind::{self, *},
};
use std::f32::consts::TAU;
const TURF: u64 = 0x42554e43484752;
const STEP: f32 = 1.44;
const PATCH: i32 = 5;

#[derive(Clone, Copy)]
struct Bed {
    kind: Kind,
    moisture: f32,
    flowers: f32,
    trail: f32,
}
fn palette(k: Kind) -> (u32, u32, f32, f32) {
    // Deep growth, new shoots, characteristic height, clumps per m².
    match k {
        Grassland => (0x315b31, 0x99b74a, 0.79, 19.4),
        Wildflowers => (0x2a582c, 0x89a842, 0.68, 18.8),
        Savanna => (0x56642e, 0xcba854, 0.91, 16.9),
        AlpineMeadow => (0x275338, 0x99b855, 0.65, 18.9),
        PineRidge => (0x315340, 0x9f9e41, 0.48, 10.2),
        Crags => (0x405a31, 0xb1af56, 0.33, 7.9),
        CloudForest => (0x1d4a33, 0x71ac4a, 0.45, 7.8),
        FernGully => (0x205b3a, 0x91c847, 0.59, 10.7),
        OrchidWood => (0x27562f, 0x92bc42, 0.43, 10.5),
        Limestone => (0x4b662f, 0x91a044, 0.3, 6.2),
        CliffGarden => (0x365e3a, 0x95af68, 0.34, 8.),
        Sinkhole => (0x235536, 0xa2ba55, 0.44, 8.7),
        PalmBay => (0x305727, 0xa8bd54, 0.57, 9.2),
        SaltScrub => (0x516139, 0xc1b972, 0.34, 6.8),
        Dunes => (0x636d43, 0xd0bb71, 0.68, 6.6),
    }
}
fn color(ink: u32) -> Vec3 {
    vec3(
        (ink >> 16) as f32,
        ((ink >> 8) & 255) as f32,
        (ink & 255) as f32,
    ) / 255.
}

// Vary how far each patch runs through its existing seeded scatter sequence.
fn root_density(kind: Kind, mat: f32) -> f32 {
    let extra = match kind {
        Grassland | Wildflowers | AlpineMeadow | Savanna => 0.14,
        FernGully | PineRidge | PalmBay | OrchidWood | CloudForest => 0.29,
        _ => 0.,
    };
    1. + extra * ramp(0.24, 0.78, mat)
}

fn grass_soil(y: f32, up: f32, center: f32, track: f32) -> bool {
    y >= 0.44 && up >= 0.71 && (y - center).abs() <= 1.39 && track < 0.69
}

fn species(kind: Kind, meadow: f32, damp: f32, bloom: f32, g: &mut Rng) -> usize {
    let sample = g.f32();
    let moisture = match kind {
        FernGully | Sinkhole | OrchidWood | CloudForest => 0.32,
        PalmBay | CliffGarden => 0.21,
        _ => 0.,
    };
    let seed = match kind {
        Dunes | SaltScrub | Savanna => 0.42,
        Grassland | Wildflowers | AlpineMeadow => 0.105,
        _ => 0.08,
    };
    let cultivar = if g.chance(0.64) {
        (meadow * 3.).floor().clamp(0., 2.) as usize
    } else {
        g.below(3)
    };
    let genus = if sample < bloom {
        3
    } else if sample < bloom + 0.09 * damp + moisture * 0.55 {
        4
    } else if g.chance(moisture + 0.079 * damp) {
        2
    } else if g.chance(seed) {
        1
    } else {
        0
    };
    genus * 3 + cultivar
}

// Exposure to the island's prevailing wind limits height along ridges.
// The glassy low strand and summit scree both exclude meadow flowers.
fn exposure(isle: atoll::Island, n: Vec3, elevation: f32) -> f32 {
    let (a, b) = isle.phase.sin_cos();
    let windward = (0.5 + 0.64 * n.dot(isle.a * a + isle.b * b)).clamp(0., 1.);
    let high = ramp(12., 34., elevation);
    high * (0.49 + 0.51 * windward) + (1. - high) * 0.18 * windward
}
fn bloom_rate(kind: Kind, y: f32, normal_y: f32, habitat: f32, colony: f32, light: f32) -> f32 {
    // A continuous exclusion mask leaves large sweeps of unbroken grass.
    // A second, shorter wavelength carves ragged edges into the few drifts.
    let rate = match kind {
        Wildflowers => 0.33,
        Grassland | AlpineMeadow => 0.20,
        OrchidWood | FernGully | CloudForest => 0.10,
        Dunes | SaltScrub | PalmBay | Crags => return 0.,
        _ => 0.10,
    };
    let support = ramp(0.81, 0.93, normal_y) * ramp(1.8, 4.3, y) * (1. - ramp(20., 31., y));
    support * habitat * rate * ramp(0.33, 0.72, 0.81 * colony + 0.19 * light)
}

fn root_plant(
    patch: &mut Patch,
    counts: &mut [usize; FAMILIES],
    id: usize,
    p: Vec3,
    n: Vec3,
    h: f32,
    tint: Vec3,
    g: &mut Rng,
) {
    let angle = g.f32() * TAU;
    if crate::island::garrison::sites::wild_grass_blocked(p) {
        return;
    }
    sprout(patch, counts, id, p, n, h, tint, angle, g);
}

fn sprout(
    patch: &mut Patch,
    counts: &mut [usize; FAMILIES],
    id: usize,
    p: Vec3,
    n: Vec3,
    h: f32,
    tint: Vec3,
    angle: f32,
    g: &mut Rng,
) {
    let (sin, cos) = angle.sin_cos();
    let p = p - Vec3::Y * (0.007 + 0.022 * h).min(0.035);
    let pose = [
        [p.x, p.y, p.z, h],
        [n.x, n.z, cos, sin],
        [
            tint.x,
            tint.y,
            tint.z,
            if id >= BUSH_FIRST {
                1. + 0.999 * g.f32()
            } else {
                g.f32()
            },
        ],
    ];
    patch.low = patch.low.min(p - Vec3::splat(1.48 * h));
    patch.high = patch.high.max(p + Vec3::splat(1.67 * h));
    patch.clumps.push(Clump {
        form: id as u8,
        last: UNSEEN,
        cleared: false,
        pose,
    });
    counts[id / 3] += 1;
}

fn scatter(
    patch: &mut Patch,
    isle: atoll::Island,
    i: i32,
    j: i32,
    corners: [Bed; 4],
    counts: &mut [usize; FAMILIES],
    coast: &littoral::Survey,
) {
    let mut g = Rng::new(world::key(isle.seed, TURF, i, j, isle.id as u64));
    let (u, v) = ((i as f32 + 0.5) * STEP, (j as f32 + 0.5) * STEP);
    let center = isle.point(u, v, 0.);
    let floor = terrain::height(center.x, center.z);
    if floor < 0.09 {
        return;
    }
    let seed = world::mix(isle.seed ^ TURF ^ isle.id as u64) as u32;
    scrub::thicket(patch, isle, i, j, u, v, seed, counts, coast);
    let limits = corners.map(|site| palette(site.kind).3);
    let maximum = limits.into_iter().fold(0., f32::max);
    let pasture = corners
        .iter()
        .any(|s| matches!(s.kind, Grassland | Wildflowers | Savanna));
    let cover = if isle.cave != 0 && pasture {
        1.55
    } else {
        1.32
    };
    let clump = vnoise2(u * 0.17, v * 0.26, seed ^ 0x11df);
    let density = corners
        .iter()
        .map(|s| root_density(s.kind, clump))
        .sum::<f32>()
        * 0.25;
    let attempts = (cover * maximum * density * STEP * STEP + g.f32()) as usize;
    let shift = (g.f32(), g.f32());
    for k in 0..attempts {
        // A scrambled additive sequence avoids a square lattice at a
        // meadow boundary. The last positions are as useful as the first.
        let a = (shift.0 + k as f32 * 0.75487767 + g.sym() * 0.047).rem_euclid(1.);
        let b = (shift.1 + k as f32 * 0.5698403 + g.sym() * 0.047).rem_euclid(1.);
        let blend = |f: [f32; 4]| {
            let x = f[0] + (f[1] - f[0]) * a;
            x + (f[2] + (f[3] - f[2]) * a - x) * b
        };
        let track = blend(corners.map(|s| s.trail));
        if track > 0.9 {
            continue;
        }
        let site = corners[usize::from(g.chance(a)) + 2 * usize::from(g.chance(b))];
        let mut kind = site.kind;
        let density = palette(kind).3;
        let x = u + STEP * (a - 0.5);
        let z = v + STEP * (b - 0.5);
        let humidity = blend(corners.map(|s| s.moisture));
        let flowers = blend(corners.map(|s| s.flowers));
        let flow = vnoise2(0.072 * x, 0.117 * z, seed);
        let bank = vnoise2(x * 0.31 + flow * 2.6, z * 0.62 - flow * 2.55, seed ^ 9);
        let wet = ramp(0.21, 0.84, 0.58 * humidity + 0.28 * bank + 0.14 * flow);
        let mat = ramp(0.24, 0.6, flow * 0.45 + bank * 0.55);
        // Sparse, cropped growth creeps over the track edges. Keep
        // the most heavily worn ground clear down the centre of a path.
        let grazing = 1. - ramp(0.16, 0.93, track + (bank - 0.5) * 0.14);
        let bare = match kind {
            Grassland | AlpineMeadow | Savanna | Wildflowers => 0.62,
            Crags | CliffGarden | PineRidge | Limestone => 0.27,
            _ => 0.109,
        };
        if !g.chance((bare + (1. - bare) * mat) * density / maximum * grazing) {
            continue;
        }
        let s = isle.point(x, z, 0.);
        let (q, n) = terrain::bed_contact(s.x, s.z);
        if !grass_soil(q.y, n.y, floor, track) {
            continue;
        }
        // Bilinear cover is only a density estimate. At a bend the
        // 1.44 m survey can average a bare tread into a grassy verge.
        if track > 0. && upland::path_wear(isle, x, z) >= upland::GRASS_TREAD {
            continue;
        }
        let slope = ramp(0.70, 0.94, n.y);
        if !g.chance(0.27 + 0.73 * slope) || crate::island::temples::reserved(q) {
            continue;
        }
        // Swards occupy the soil rather than the top of a bare boulder.
        if q.y > terrain::height(q.x, q.z) + 0.11 {
            continue;
        }
        let dune = if let Some(zone) = coast.sample(q, n.y) {
            if zone.kind == littoral::Kind::Swash || !g.chance(zone.grass) {
                continue;
            }
            // Let inland grasses mix into the back slope before there is
            // a change to the forest or pasture beyond.
            g.chance(ramp(0., 0.62, zone.blend))
        } else {
            false
        };
        if dune {
            kind = Dunes;
        }
        let (dark, light, tall, _) = palette(kind);
        let local = vnoise2(x * 0.87, z * 0.91, seed ^ 167);
        let bloomfield = vnoise2(x * 0.31 - bank * 0.71, z * 0.4 + flow, seed ^ 211);
        let meadow = vnoise2(x * 0.178 + 0.41 * bank, z * 0.19, seed ^ 321);
        let habitat = crate::island::bloom_patch(q, n.y, isle.seed);
        let bloom = bloom_rate(kind, q.y, n.y, habitat, bloomfield, flowers);
        let id = if dune {
            // Pale, upright marram grasses on protected sand.
            if g.chance(0.28 * mat) {
                3 + g.below(3)
            } else {
                1
            }
        } else {
            species(kind, meadow, wet, bloom, &mut g)
        };
        let wind = exposure(isle, n, q.y);
        let habit = [1., 1.15, 0.99, 1.11, 0.62][id / 3];
        let stand = ramp(0.23, 0.83, 0.57 * flow + 0.28 * meadow + 0.15 * wet);
        let scale = (0.52 + 0.19 * local + 0.17 * mat + 0.41 * stand)
            * (0.49 + 0.51 * slope)
            * (1. - 0.33 * wind);
        let edge = 0.19 + 0.81 * grazing;
        let growth = if id < 6 && !dune {
            1. + 0.19 * ramp(0.20, 0.78, 0.57 * local + 0.43 * clump) * grazing * slope
        } else {
            1.
        };
        let h = (scale * tall * edge * habit * growth * g.range(0.68, 1.30)).clamp(0.085, 1.26);
        let fresh = (0.14 + 0.49 * flow + 0.29 * local + 0.22 * bank - 0.26 * wet).clamp(0., 1.);
        // Drying progresses through whole swathes over tens of metres.
        // Keep the undergrowth beneath trees cooler than exposed plains.
        let sweep = vnoise2(
            x * 0.032 + z * 0.018 + 0.29 * flow,
            z * 0.045 - x * 0.012,
            seed ^ 0xb4c3,
        );
        let dry = ramp(0.26, 0.82, 0.58 * sweep + 0.33 * (1. - wet) + 0.09 * wind);
        let (gold, shade) = match kind {
            Savanna => (0.72, 0.06),
            Grassland | Wildflowers => (0.41, 0.18),
            SaltScrub | Dunes => (0.41, 0.03),
            AlpineMeadow | PineRidge => (0.25, 0.28),
            _ => (0.09, 0.21),
        };
        let tint = color(dark)
            .lerp(color(light), fresh)
            .lerp(color(0x26624b), shade * (1. - dry))
            .lerp(
                color(0xdcb968),
                (gold + 0.13 * ramp(0.66, 0.92, bank)) * dry + wind * 0.08,
            )
            * g.range(0.86, 1.13);
        root_plant(patch, counts, id, q, n, h, tint, &mut g);
    }
}
pub(super) fn populate(out: &mut Vec<Patch>, isle: atoll::Island, counts: &mut [usize; FAMILIES]) {
    let coast = terrain::littoral();
    let radius = isle.extent();
    let n = (radius / STEP).ceil() as i32;
    let span = 2 * n + 1;
    let mut field = vec![
        Bed {
            kind: Dunes,
            moisture: 0.,
            flowers: 0.,
            trail: 1.
        };
        (span * span) as usize
    ];
    let address = |i: i32, j: i32| ((j + n) * span + i + n) as usize;
    for j in -n..=n {
        for i in -n..=n {
            let (u, v) = (i as f32 * STEP, j as f32 * STEP);
            if u * u + v * v > radius * radius {
                continue;
            }
            let q = isle.point(u, v, 0.);
            if terrain::height(q.x, q.z) < -0.9 {
                continue;
            }
            let (kind, site) = upland::cover(isle, u, v);
            field[address(i, j)] = Bed {
                kind,
                moisture: site.moisture,
                flowers: site.flower,
                trail: site.trail,
            };
        }
    }
    for z in (-n..n).step_by(PATCH as usize) {
        for x in (-n..n).step_by(PATCH as usize) {
            let mut patch = Patch {
                low: Vec3::splat(f32::INFINITY),
                high: Vec3::splat(f32::NEG_INFINITY),
                clumps: vec![],
            };
            for j in z..(z + PATCH).min(n) {
                for i in x..(x + PATCH).min(n) {
                    let first = address(i, j);
                    let second = address(i, j + 1);
                    let bed = [
                        field[first],
                        field[first + 1],
                        field[second],
                        field[second + 1],
                    ];
                    if bed.iter().all(|s| s.trail > 0.9) {
                        continue;
                    }
                    scatter(&mut patch, isle, i, j, bed, counts, &coast);
                }
            }
            if !patch.clumps.is_empty() {
                out.push(patch);
            }
        }
    }
    banks::populate(out, isle, &field, n, counts, &coast);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn patches_favour_sheltered_soil_and_keep_the_tread_bare() {
        assert!(grass_soil(1.8, 0.94, 1.7, 0.13));
        assert!(!grass_soil(0.31, 1., 0.31, 0.));
        assert!(!grass_soil(8., 0.50, 8., 0.));
        assert!(!grass_soil(3., 1., 1., 0.));
        assert!(!grass_soil(2., 1., 2., 0.72));
        for k in [Dunes, SaltScrub, Crags, CliffGarden, Limestone] {
            assert_eq!(root_density(k, 1.), 1.);
        }
        for k in [Grassland, Savanna, CloudForest, FernGully] {
            assert_eq!(root_density(k, 0.), 1.);
            assert!((1.1..1.31).contains(&root_density(k, 1.)));
        }
    }
    // Rebuilding three contact fields replaces shared state in the island
    // simulator, so this test must run separately from the ordinary suite.
    #[test]
    #[ignore = "regenerates the active world, run in isolation"]
    fn seeded_meadows_avoid_the_temple_floors_and_hold_on_slopes() {
        let restore = world::active();
        for seed in [405, 2036, 693417] {
            let spec = world::Spec {
                seed,
                ..world::DEFAULT
            };
            world::activate(spec);
            let mut counts = [0; FAMILIES];
            let mut patches = Vec::new();
            for isle in atoll::islands_for(seed, spec.generator) {
                populate(&mut patches, isle, &mut counts);
            }
            let total = counts.iter().sum::<usize>();
            let flowers = counts[3] + counts[7];
            eprintln!("Island flora {seed} total {total}, flowers {flowers}, families {counts:?}");
            // A small island can have no flower-supporting ledges.
            assert!(
                counts.iter().enumerate().all(|(k, &n)| k == 7 || n > 0),
                "{seed} {counts:?}"
            );
            assert!(
                flowers * 25 < total,
                "flower patches overtook grass on {seed}: {counts:?}"
            );
            let shore = terrain::littoral();
            let mut tall = 0;
            for patch in patches {
                for plant in patch.clumps {
                    let pose = plant.pose;
                    let id = plant.form as usize;
                    let [x, y, z, h] = pose[0];
                    let p = vec3(x, y, z);
                    assert!(p.cmpge(patch.low).all() && p.cmple(patch.high).all());
                    assert!(h.is_finite() && id < FORMS);
                    let (ground, slope) = terrain::bed_contact(x, z);
                    if (BANK_FIRST..BUSH_FIRST).contains(&id) {
                        assert!(slope.y >= 0.18 && (ground.y - y).abs() < 0.003);
                    } else {
                        assert!(slope.y >= 0.71 && (ground.y - y).abs() < 0.036);
                    }
                    if matches!(id / 3, 3 | 7) {
                        assert!(slope.y > 0.81 && ground.y > 1.8 && ground.y < 31.);
                        assert!(crate::island::bloom_patch(ground, slope.y, seed) > 0.);
                    }
                    if id >= BUSH_FIRST {
                        assert!(slope.y >= 0.83);
                    }
                    if id / 3 == 6 {
                        assert!(slope.y >= 0.67);
                    }
                    if id < 6 && h > 0.57 {
                        tall += 1;
                    }
                    if let Some(b) = shore.sample(ground, slope.y) {
                        assert_ne!(b.kind, littoral::Kind::Swash);
                    }
                    assert!(!crate::island::temples::reserved(ground));
                }
            }
            assert!(tall > 90, "Missing stretches of tall grass on {seed}");
        }
        world::activate(restore);
    }
    #[test]
    fn flowers_need_soil_elevation_and_a_flowering_colony() {
        for k in [AlpineMeadow, Grassland, Wildflowers, FernGully, PineRidge] {
            assert!(bloom_rate(k, 8., 1., 1., 1., 1.) > 0.);
            assert_eq!(bloom_rate(k, 8., 1., 0., 1., 1.), 0.);
            assert_eq!(bloom_rate(k, 8., 0.81, 1., 1., 1.), 0.);
            assert_eq!(bloom_rate(k, 1.8, 1., 1., 1., 1.), 0.);
            assert_eq!(bloom_rate(k, 31., 1., 1., 1., 1.), 0.);
        }
    }
    #[test]
    fn seeded_botanical_variants_are_reachable_in_each_habitat() {
        for kind in [
            Grassland,
            Wildflowers,
            Savanna,
            CloudForest,
            FernGully,
            OrchidWood,
            PalmBay,
            SaltScrub,
            Dunes,
            AlpineMeadow,
            Crags,
            PineRidge,
            Limestone,
            CliffGarden,
            Sinkhole,
        ] {
            let mut counts = [0; BANK_FIRST];
            let mut g = Rng::new(405);
            for _ in 0..20000 {
                counts[species(kind, g.f32(), 0.65, 0.09, &mut g)] += 1;
            }
            assert!(counts.iter().all(|n| *n > 0), "{kind:?} {counts:?}");
        }
    }
}
