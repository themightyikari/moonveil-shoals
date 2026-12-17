//! Eroded banks expose much more surface than a top-down scatter sees.
//! Moisture streaks support moss. Grass and saxifrage need ledges with
//! enough soil and relatively flat surfaces to sustain upright shoots.
use super::*;
use std::collections::BTreeMap;

// A coastal path has a horizontal wear map. If a cliff drops away from
// the bench that projection would scrub the entire wall underneath it.
fn track_wear(roads: &[[Vec3; 8]], p: Vec3, grade: f32, wear: f32) -> f32 {
    if wear <= 0. || grade >= 0.71 {
        return wear;
    }
    let mut d2 = 4f32;
    for line in roads {
        for segment in line.windows(2) {
            let ab = segment[1] - segment[0];
            let ap = p - segment[0];
            let t = (ap.dot(ab) / ab.length_squared().max(0.0001)).clamp(0., 1.);
            d2 = d2.min((ap - t * ab).length_squared());
            if d2 <= 1.35 * 1.35 {
                return wear;
            }
        }
    }
    wear * (1. - ramp(1.35, 2., d2.sqrt()) * (1. - ramp(0.38, 0.71, grade)))
}

#[test]
fn steep_banks_below_a_trail_can_regrow_but_the_tread_stays_clear() {
    let road: [Vec3; 8] = std::array::from_fn(|i| vec3(i as f32, 5., 0.));
    assert_eq!(track_wear(&[road], vec3(1.4, 4.1, 0.), 0.4, 1.), 1.);
    assert_eq!(track_wear(&[road], vec3(1.4, 2., 0.), 0.2, 1.), 0.);
    assert_eq!(track_wear(&[road], vec3(1.4, 2., 0.), 0.85, 1.), 1.);
}

pub(super) fn populate(
    out: &mut Vec<Patch>,
    isle: atoll::Island,
    field: &[Bed],
    n: i32,
    counts: &mut [usize; FAMILIES],
    coast: &littoral::Survey,
) {
    let mut patches = BTreeMap::new();
    let radius = isle.extent();
    let bins = |q: f32| ((q - radius) / 64.).floor() as i32..=((q + radius) / 64.).floor() as i32;
    let seed = world::mix(isle.seed ^ TURF ^ 0xf70e ^ isle.id as u64) as u32;
    let roads: [[Vec3; 8]; 9] = std::array::from_fn(|k| upland::trail(isle, k));
    for x in bins(isle.o.x) {
        for z in bins(isle.o.z) {
            terrain::visit_faces(x, z, |[a, b, c], raw| {
                let grade = raw.y.abs();
                if grade < 0.18 || grade > 0.96 || a.y.max(b.y).max(c.y) < 0.65 {
                    return;
                }
                let center = (a + b + c) / 3.;
                if (center - isle.o).with_y(0.).length_squared() > radius * radius {
                    return;
                }
                let mut g = Rng::new(world::key(
                    isle.seed,
                    TURF ^ 77,
                    center.x.to_bits() as i32,
                    center.z.to_bits() as i32,
                    center.y.to_bits() as u64,
                ));
                let area = (b - a).cross(c - a).length() * 0.5;
                // Bare ribs break up the garden. Near-vertical faces retain
                // only wet streaks. Leave room for the older ground scatter
                // as the ledge flattens out.
                let ledge = 0.22 + 0.78 * ramp(0.23, 0.62, grade);
                let attempts =
                    (area * 9.2 * ledge * (1. - ramp(0.78, 0.96, grade)) + g.f32()) as usize;
                for _ in 0..attempts.min(128) {
                    let p = a.lerp(b.lerp(c, g.f32()), g.f32().sqrt());
                    if p.y < 0.65 || p.y > 34. {
                        continue;
                    }
                    let (u, v) = isle.local(p);
                    let i = (u / STEP).floor() as i32;
                    let j = (v / STEP).floor() as i32;
                    if i < -n || i >= n || j < -n || j >= n {
                        continue;
                    }
                    let stride = (2 * n + 1) as usize;
                    let k = (j + n) as usize * stride + (i + n) as usize;
                    let corners = [
                        field[k],
                        field[k + 1],
                        field[k + stride],
                        field[k + stride + 1],
                    ];
                    let tx = u / STEP - i as f32;
                    let tz = v / STEP - j as f32;
                    let blend = |[a, b, c, d]: [f32; 4]| {
                        (a + (b - a) * tx) * (1. - tz) + (c + (d - c) * tx) * tz
                    };
                    let trail = if corners.iter().any(|s| s.trail > 0.06 && s.moisture > 0.) {
                        track_wear(
                            &roads,
                            vec3(u, p.y - isle.o.y, v),
                            grade,
                            upland::path_wear(isle, u, v),
                        )
                    } else {
                        0.
                    };
                    if trail >= upland::GRASS_TREAD || coast.sample(p, grade).is_some() {
                        continue;
                    }
                    let flow = vnoise2(u * 0.139 + p.y * 0.082, v * 0.17, seed);
                    let seam = vnoise2(
                        0.26 * u + 0.31 * v + 1.3 * flow,
                        1.21 * p.y + 2.13 * flow,
                        seed ^ 18,
                    );
                    let fleck = vnoise2(u * 1.2 + p.y * 1.51, v * 1.22 - p.y * 0.79, seed ^ 29);
                    let wet = (blend(corners.map(|s| s.moisture)) * 0.64
                        + 0.41 * flow
                        + 0.12 * raw.z * raw.y.signum())
                    .clamp(0., 1.);
                    let ribbon = ramp(0.41, 0.72, seam * 0.43 + fleck * 0.15 + wet * 0.42);
                    let shoulder = 1. - ramp(0.17, 0.67, trail);
                    let soil = ramp(0.25, 0.70, grade);
                    let moisture = ramp(0.46, 0.74, wet);
                    let ledge_support = soil + (1. - soil) * moisture * ribbon;
                    let cold = ramp(19., 34., p.y);
                    if !g.chance(
                        0.91 * ribbon
                            * shoulder
                            * ledge_support
                            * (1. - 0.82 * cold)
                            * ramp(0.65, 1.8, p.y),
                    ) {
                        continue;
                    }
                    // Reject buried faces, cave roofs, vertical seams and reserved footprints.
                    let (q, up) = terrain::bed_contact(p.x, p.z);
                    if up.y < 0.18
                        || up.y > 0.965
                        || up.dot(raw).abs() < 0.985
                        || (q.y - p.y).abs() > 0.014
                        || coast.sample(q, up.y).is_some()
                        || crate::island::temples::reserved(q)
                        || crate::island::garrison::sites::wild_grass_blocked(q)
                    {
                        continue;
                    }
                    // A horizontal cap on a newly spawned rock is still
                    // exposed stone. Only moss can root there.
                    let has_soil = up.y >= 0.67 && q.y <= terrain::height(q.x, q.z) + 0.11;
                    let bloom = if has_soil && up.y >= 0.85 {
                        bloom_rate(
                            AlpineMeadow,
                            q.y,
                            up.y,
                            crate::island::bloom_patch(q, up.y, isle.seed),
                            seam,
                            blend(corners.map(|s| s.flowers)),
                        )
                    } else {
                        0.
                    };
                    let family = if g.chance(bloom * shoulder) {
                        7
                    } else if has_soil && g.chance(ramp(0.67, 0.82, up.y) * 0.83) {
                        6
                    } else {
                        5
                    };
                    let variant = if g.chance(0.81) {
                        (vnoise2(u * 0.23 + p.y * 0.52, v * 0.31, seed ^ 341) * 4.6 - 0.8)
                            .clamp(0., 2.) as usize
                    } else {
                        g.below(3)
                    };
                    let h = (0.35 + 0.28 * ribbon + 0.17 * g.sym())
                        * (0.53 + 0.47 * shoulder)
                        * (1. - 0.33 * cold)
                        * (0.65 + 0.35 * soil);
                    let (sin, cos) =
                        (g.sym() * 0.47 + if g.chance(0.5) { TAU * 0.5 } else { 0. }).sin_cos();
                    let green = color(0x90a145).lerp(color(0x357353), wet);
                    let tint = green.lerp(color(0xbaca61), 0.06 + 0.35 * fleck)
                        * (if family == 5 { 0.85 } else { 1.0 } + 0.17 * g.sym());
                    let pose = [
                        [q.x, q.y, q.z, h],
                        [up.x, up.z, cos, sin],
                        [tint.x, tint.y, tint.z, 2. + g.f32() * 0.999],
                    ];
                    let tile = |s: f32| (s / 7.2).floor() as i32;
                    let patch = patches
                        .entry((tile(q.x), tile(q.y), tile(q.z)))
                        .or_insert_with(|| Patch {
                            low: q,
                            high: q,
                            clumps: vec![],
                        });
                    let reach = Vec3::splat(h * if family == 5 { 0.92 } else { 1.62 } + 0.018);
                    patch.low = patch.low.min(q - reach);
                    patch.high = patch.high.max(q + reach);
                    patch.clumps.push(Clump {
                        pose,
                        form: (family * 3 + variant) as u8,
                        last: UNSEEN,
                        cleared: false,
                    });
                    counts[family] += 1;
                }
            });
        }
    }
    out.extend(patches.into_values());
}
