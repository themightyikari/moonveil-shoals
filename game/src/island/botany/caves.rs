//! Colonies straddle the walkable and swimmable corridors. Roots use
//! the bed or the first physical roof hit, never top-of-island terrain.
use super::*;
use crate::island::caverns::spine;
mod fauna;
mod gallery;
pub(in crate::island) use fauna::animal_model;
const TISSUE: f32 = 94.;
const PEARL: f32 = 95.;
const CALCITE: f32 = 96.;
const ROOT: f32 = 97.;
const GILL: f32 = 98.;

fn blade(m: &mut Mesh, p: Vec3, reach: Vec3, width: f32, tint: Vec3, bend: Vec3, fern: bool) {
    let side = reach.cross(Y).normalize_or_zero();
    let path = |t: f32| p + reach * t + bend * t * t;
    // Move tessellation into the hero plants and keep the low turf light.
    let small = reach.length_squared() < 0.19;
    let rows = if fern {
        11
    } else if small {
        8
    } else {
        16
    };
    for j in 0..=rows {
        let t = j as f32 / rows as f32;
        let s = (PI * t).sin().max(0.).powf(0.65);
        let q = path(t);
        let n = side.cross(reach + 2. * t * bend).normalize_or_zero();
        let w = if fern {
            0.055
        } else {
            0.94 + 0.086 * (23. * t + p.z * 6.).sin() + 0.047 * (11. * t + p.x).cos()
        };
        for i in 0..3 {
            let x = i as f32 - 1.;
            let v = m.v(
                q + width * s * (side * x * w + n * (1. - x.abs()) * w * 0.38),
                (n + x * side * 0.32).normalize_or_zero(),
                tint * (0.47 + 0.65 * t + 0.23 * (1. - x.abs())),
                TISSUE,
                if fern { 0.56 + 0.44 * t } else { 1.6 + 0.4 * x },
            );
            m.motion([p.x, p.y, p.z, t]);
            if j > 0 && i > 0 {
                stitch(m, v, 3)
            }
        }
    }
    if fern {
        // Alternating pairs turn up along the rachis. Their creased tips
        // keep relief even in profile, rather than presenting a flat diamond.
        let count = if reach.length_squared() > 0.67 { 16 } else { 9 };
        let phase = p.dot(vec3(1.9, 0.7, 1.37));
        for j in 1..count {
            for sign in [-1., 1.] {
                let t = (j as f32 + sign * 0.13) / count as f32;
                let size = (PI * t).sin().max(0.).powf(0.64);
                let tangent = (reach + 2. * bend * t).normalize_or(Y);
                let up = side.cross(tangent).normalize_or(Y);
                let q = path(t);
                let length = size * width * (0.93 + 0.11 * (phase + 8. * t).cos());
                let arc = 0.14 * (phase + 16. * t + sign).sin();
                let r = q + length * (side * sign + tangent * (0.28 + 0.67 * t) + up * arc);
                let mid = q.lerp(r, 0.51);
                let span = tangent * (0.38 * length).min(reach.length() * 0.49 / count as f32);
                let normal = (up - side * sign * arc).normalize_or(Y);
                let first = m.vtx.len() as u32;
                for (pos, value, tilt) in [
                    (q, 0.67, 0.),
                    (mid - span, 0.83, -0.39),
                    (mid + up * length * 0.17, 1.19, 0.),
                    (mid + span, 0.91, 0.39),
                    (r, 1.12, 0.),
                ] {
                    m.v(
                        pos,
                        (normal + tilt * tangent).normalize_or(Y),
                        tint * (value * (0.69 + 0.48 * t)),
                        TISSUE,
                        0.8,
                    );
                    m.motion([p.x, p.y, p.z, t]);
                }
                m.quad(first, first + 1, first + 4, first + 2);
                m.quad(first, first + 2, first + 4, first + 3);
            }
        }
    }
}
fn fronds(m: &mut Mesh, p: Vec3, h: f32, tint: Vec3, fern: bool, g: &mut Rng) {
    let a = g.f32() * TAU;
    for j in 0..if fern { 6 } else { 11 } {
        let d = ray(a + GOLD * j as f32);
        let l = h * g.range(0.65, 1.27);
        let reach = l * (Y * g.range(0.96, 1.47) + d * g.range(0.38, 1.12));
        let bend = l * (d * 0.29 - Y * g.range(0.37, 0.91));
        blade(
            m,
            p,
            reach,
            l * if fern { 0.184 } else { 0.083 },
            tint * g.range(0.79, 1.19),
            bend,
            fern,
        )
    }
}
// Preserve two random samples per host. Its phase controls both the
// species and the age of the cap, without changing any neighbouring bed.
fn cup(m: &mut Mesh, p: Vec3, h: f32, ink: Vec3, wet: bool, g: &mut Rng) {
    let d = ray(g.f32() * TAU);
    let phase = g.f32() * TAU;
    let bell = !wet && phase < 1.94;
    let funnel = !wet && phase > 3.93;
    let r = h * if wet {
        0.261
    } else if bell {
        0.336
    } else {
        0.438
    };
    let center = |t: f32| p + h * (t * Y + 0.24 * t * t * d);
    let stem = ink.lerp(rgb(0xffedbb), if wet { 0.12 } else { 0.85 });
    let neck = if wet {
        0.59
    } else if funnel {
        0.58
    } else {
        0.72
    };
    pipe(m, 7, if wet { TISSUE } else { ROOT }, 6, |t| {
        let foot = (1. - t).powi(4);
        let collar = (-((t - 0.71) * 11.).powi(2)).exp();
        (
            center(t * neck),
            r * if wet {
                0.65 - 0.13 * t + 0.15 * foot
            } else {
                0.121 + 0.133 * foot + 0.079 * collar + 0.06 * t.powi(5)
            },
            stem * (0.69 + 0.31 * t + 0.08 * collar),
            0.48 + 0.51 * t,
        )
    });
    // Start under the lip and turn back across its upper surface. Local
    // disk coordinates are continuous across the 2-pi seam, even on a cap
    // whose ridges are leaning and folding under the light.
    let ring: [(f32, f32); 9] = if wet {
        [
            (0.525, 0.51),
            (0.61, 0.66),
            (0.77, 0.62),
            (0.93, 0.91),
            (0.982, 1.),
            (0.991, 0.85),
            (0.91, 0.68),
            (0.748, 0.43),
            (0.69, 0.001),
        ]
    } else if bell {
        [
            (0.69, 0.12),
            (0.67, 0.41),
            (0.59, 0.65),
            (0.46, 0.92),
            (0.43, 1.),
            (0.54, 0.96),
            (0.84, 0.77),
            (0.98, 0.32),
            (1., 0.001),
        ]
    } else if funnel {
        [
            (0.48, 0.104),
            (0.55, 0.33),
            (0.66, 0.63),
            (0.792, 0.86),
            (0.868, 1.),
            (0.89, 0.948),
            (0.79, 0.73),
            (0.715, 0.39),
            (0.613, 0.001),
        ]
    } else {
        [
            (0.64, 0.13),
            (0.656, 0.4),
            (0.639, 0.7),
            (0.611, 0.96),
            (0.643, 1.),
            (0.716, 0.957),
            (0.86, 0.711),
            (0.941, 0.354),
            (0.982, 0.001),
        ]
    };
    let n: u32 = if h > 0.79 {
        36
    } else if h > 0.37 {
        24
    } else {
        16
    };
    let mantle = ink.lerp(rgb(0xfcd595), if wet { 0.05 } else { 0.36 });
    let side = d.cross(Y);
    let lip = if wet { rgb(0x97ffe0) } else { rgb(0xffdea8) };
    let point = |j: usize, a: f32| {
        let (y, w) = ring[j];
        let flute = (3. * a + phase).sin() + 0.39 * (7. * a - phase).cos();
        let fold = 0.073 * flute + 0.036 * (a * 5. + 2.8 * phase).cos();
        let ridge = (a * (n / 2) as f32 + 0.69 * y).cos();
        let pleats = if bell || wet { 0.028 } else { 0.012 };
        let radius = r * w * (1. + fold + ridge * pleats);
        center(y)
            + radius * (ray(a) + side * (0.12 * a.cos()))
            + Y * h * w * w * (fold * if funnel { 1.42 } else { 0.56 } + 0.008 * ridge)
    };
    for (j, &(_, w)) in ring.iter().enumerate() {
        for i in 0..=n {
            let a = TAU * i as f32 / n as f32;
            let tangent = point(j, a + 0.039) - point(j, a - 0.039);
            let rise = point((j + 1).min(8), a) - point(j.saturating_sub(1), a);
            let nx = rise.cross(tangent).normalize_or(Y);
            let face = if wet {
                [0.46, 0.66, 0.82, 0.94, 1.1, 0.9, 0.53, 0.31, 0.18][j]
            } else {
                [0.51, 0.74, 0.83, 0.97, 1.06, 0.96, 0.85, 0.75, 0.65][j]
            };
            let tint = if j == 4 {
                lip.lerp(ink, 0.31)
            } else if j <= 3 && !wet {
                mantle
            } else {
                ink
            };
            let v = m.v(point(j, a), nx, tint * face, GILL, 0.71 + 0.26 * w);
            m.motion([
                w * a.cos(),
                w * a.sin(),
                j as f32 * 0.125,
                if wet { -3. } else { -2. },
            ]);
            if i > 0 && j > 0 {
                stitch(m, v, n + 1)
            }
        }
    }
    // Feathery crowns burst out of the larger siphons. Their bases stay
    // tied to the mouth while the tips react to the local current.
    if wet && h > 0.47 && phase > 2.18 {
        for j in 0..n / 2 {
            let a = TAU * j as f32 * 2. / n as f32;
            let foot = point(6, a);
            let width = ray(a).cross(Y) * r * 0.075;
            let extent = r * (0.37 + 0.21 * (phase + a * 5.).cos());
            let start = m.vtx.len() as u32;
            for k in 0..=3 {
                let t = k as f32 / 3.;
                let q = foot + extent * t * (Y + ray(a) * (0.64 - t));
                for sign in [-1., 1.] {
                    m.v(
                        q + width * sign * (1. - 0.87 * t),
                        (ray(a) + Y * t).normalize(),
                        ink.lerp(lip, t * t),
                        TISSUE,
                        0.77 + t * 0.23,
                    );
                    m.motion([p.x, p.y, p.z, t * extent.min(0.22) * 2.2]);
                }
                if k > 0 {
                    stitch(m, start + k * 2 + 1, 2);
                }
            }
        }
    }
}
fn roots(m: &mut Mesh, p: Vec3, h: f32, water: bool, g: &mut Rng) {
    let d = ray(g.f32() * TAU);
    let a = g.f32() * TAU;
    let point = |t: f32| p - Y * t * h + 0.19 * d * t * h + 0.17 * t * ray(a + t * 8.);
    pipe(m, 7, ROOT, 12, |t| {
        (
            point(t),
            h * (0.026 - 0.024 * t),
            rgb(0x654531) * (0.61 + t * 0.55),
            0.8,
        )
    });
    for i in 1..12 {
        let t = i as f32 / 13.;
        let dir = ray(a + i as f32 * GOLD);
        let pigment = if water { rgb(0x489995) } else { rgb(0x619d36) };
        let l = g.range(0.18, 0.39) * (1. - t * 0.5);
        blade(m, point(t), l * dir, l * 0.29, pigment, -Y * 0.17, false);
        if i % 4 == 1 {
            let o = point(t);
            pipe(m, 8, PEARL, 9, |v| {
                (
                    o - Y * v * l * 0.49,
                    l * 0.112 * (v * PI).sin().abs().sqrt(),
                    if water { rgb(0x81eaff) } else { rgb(0xffb842) },
                    1.,
                )
            })
        }
    }
}
fn flute(m: &mut Mesh, p: Vec3, h: f32, width: f32, down: bool, c: Vec3, g: &mut Rng) {
    let phase = g.f32() * TAU;
    let curve = ray(phase) * g.range(0.04, 0.19);
    let normal = if down { -Y } else { Y };
    // Fluted curtains on the ceiling, fuller flowstone on the floor.
    // A few deeper folds are interrupted by mineral terraces near the base.
    let n = if width > 0.38 {
        22
    } else if width > 0.213 {
        16
    } else {
        12
    };
    let rows = if h > 2.1 { 16 } else { 10 };
    let curtain = if down {
        0.57 + 0.35 * phase.sin()
    } else {
        0.02
    };
    let axis = ray(phase);
    let side = axis.cross(Y);
    let exponent = if down { 1.27 } else { 1.55 };
    for j in 0..=rows {
        let t = j as f32 / rows as f32;
        for i in 0..=n {
            let a = i as f32 * TAU / n as f32;
            let d = ray(a);
            let flute = 5. * a + phase + t * 1.33;
            let vein = 3. * a + phase - t * 2.43;
            let blade = 7. * a + phase + t * 0.62;
            let rib = 0.134 * flute.sin() + 0.095 * vein.cos() + 0.052 * blade.cos();
            let dr = 0.67 * flute.cos() - 0.285 * vein.sin() - 0.364 * blade.sin();
            let rim = (0.5 + 0.5 * (t * 19. + phase + 1.7 * rib).sin()).powi(3);
            let w = width * (0.009 + (1. - t).powf(exponent)) * (0.957 + rib + 0.113 * rim);
            let fold = 1. - curtain * 0.71;
            let arm = d - side * d.dot(side) * (1. - fold);
            let drip = axis * (width * curtain * (t * PI).sin() * 0.208);
            let point = p + normal * (h * t - 0.13) + arm * w + curve * t + drip;
            let across = d - d.cross(Y) * dr;
            let face = across + side * across.dot(side) * (1. / fold - 1.);
            let tilt = width * exponent * (1. - t).powf(exponent - 1.);
            let nx =
                (face + normal * ((tilt - face.dot(curve)) / h.max(0.08))).normalize_or(normal);
            let ivory = rgb(0xfff4ca);
            let k = m.v(
                point,
                nx,
                c.lerp(ivory, 0.19 * rim + 0.24 * t.powi(4)) * (0.78 + rib + 0.23 * t),
                CALCITE,
                0.34 + t * 0.65,
            );
            m.motion([d.x, d.z, t, -5.]);
            if i > 0 && j > 0 {
                stitch(m, k, n + 1)
            }
        }
    }
}

#[test]
fn cave_caps_are_continuous_and_leave_neighbor_seeds_unchanged() {
    for wet in [true, false] {
        for seed in 0..24 {
            let mut mesh = Mesh::default();
            let mut g = Rng::new(seed);
            let mut control = Rng::new(seed);
            let h = [0.17, 0.58, 1.35][seed as usize % 3];
            let origin = vec3(132., if wet { -5. } else { 3. }, -102.);
            cup(&mut mesh, origin, h, rgb(0xe59839), wet, &mut g);
            control.f32();
            control.f32();
            assert_eq!(g.next_u64(), control.next_u64());
            assert!(mesh.idx.iter().all(|&i| (i as usize) < mesh.vtx.len()));
            let rim: Vec<_> = mesh.vtx.iter().filter(|v| v.mat == GILL).collect();
            assert_eq!(rim.len() % 9, 0);
            assert!(rim.len() >= 9 * 17);
            for line in rim.chunks_exact(rim.len() / 9) {
                let head = Vec3::from(line[0].p);
                let tail = Vec3::from(line.last().unwrap().p);
                assert!(head.distance(tail) < 0.0001);
                for v in line {
                    assert_eq!(v.motion[3], if wet { -3. } else { -2. });
                    assert!(Vec3::from(v.n).is_normalized());
                    assert!(Vec3::from(v.col).is_finite());
                    assert!(v.motion.iter().all(|f| f.is_finite()));
                }
            }
        }
    }
}

// Concentrate each colony around a few patches. The broad centreline and
// the stair landings remain open while tall growth follows the flanks.
fn bed(m: &mut Mesh, isle: atoll::Island, k: usize, g: &mut Rng) -> usize {
    let wet = k >= 6;
    let shade = [
        0x67aa42, 0x93ca51, 0x4d9153, 0x64b848, 0xad9055, 0x78c591, 0x2ba99f, 0x5375bf, 0x69ddea,
        0x8961bb, 0x3980ad, 0x3068a4,
    ][k];
    let dye = [
        0xe09b49, 0xff794f, 0x98d0d1, 0xbdd75c, 0xdf5b23, 0xffc06e, 0xe5b5ad, 0xb683f1, 0x70e8e6,
        0x915aff, 0xe76464, 0x42a5f3,
    ][k];
    let mut placed = 0;
    for patch in 0..10 {
        let sign = if patch % 2 == 0 { -1. } else { 1. };
        let start = g.range(-4.7, 4.7);
        let spread = match k {
            0..=2 => g.range(1.75, 3.61),
            3..=5 => g.range(2.46, 6.76),
            _ => g.range(1.78, 3.93),
        };
        let scale = g.range(0.49, 1.57);
        let amount = [5, 8, 5, 6, 6, 5, 7, 7, 6, 7, 9, 5][k];
        let pigment = rgb(dye).lerp(rgb(0xffcd93), g.range(0., 0.21));
        for j in 0..amount {
            let a = start + g.sym() * 1.28;
            let dist = (spread + g.sym() * 0.79).max(1.32);
            let q = spine(isle, k, a, sign * dist);
            let p = q.with_y(terrain::floor(q.x, q.z));
            let Some(cap) = terrain::soffit(p) else {
                continue;
            };
            if cap - p.y < 1.58 || (wet && (p.y > -3. || cap > 0.)) || (!wet && p.y < 0.23) {
                continue;
            }
            let ceiling = p.with_y(cap);
            if j < 3 {
                let range = (cap - p.y - 1.5).min(if wet { 2.39 } else { 4.71 });
                let h = (g.range(0.36, 1.) * scale * range).min(range);
                if h > 0.2 {
                    if (k < 4 || k == 8 || k == 9) && j == 0 {
                        roots(m, ceiling + Y * 0.08, h, wet, g);
                    } else {
                        let rock = if wet { rgb(0x6a7184) } else { rgb(0xa99172) };
                        flute(m, ceiling, h, g.range(0.12, 0.39) * scale, true, rock, g);
                    }
                }
            }
            let l = (scale
                * if j == 0 {
                    g.range(0.96, 1.52)
                } else {
                    g.range(0.27, 0.83)
                })
            .min((cap - p.y) * 0.51);
            let pos = p - Y * 0.052;
            let l = if wet { l } else { l * 0.69 };
            let first = m.vtx.len();
            match k {
                0 | 3 | 9 if j % 3 == 0 => fronds(m, pos, l * 0.81, rgb(shade), true, g),
                1 | 4 | 7 | 10 if j % 4 != 0 => cup(m, pos, l * 0.79 + 0.1, pigment, wet, g),
                5 | 6 | 11 if j < 3 => {
                    flute(
                        m,
                        pos,
                        1.36 * l,
                        l * 0.28,
                        false,
                        if k == 5 { rgb(0xffe197) } else { rgb(0x79acc6) },
                        g,
                    );
                    let b = pos + ray(g.f32() * TAU) * l * 0.16;
                    cup(m, b, 0.69 * l, pigment, wet, g)
                }
                2 | 8 if j % 2 == 1 => cup(m, pos, l * 0.46, pigment, wet, g),
                _ if j == 0 || j == 3 => fronds(m, pos, l * 1.33, rgb(shade), false, g),
                _ => {
                    for j in 0..6 {
                        let h = g.range(0.35, 1.04) * l;
                        let rad = ray(j as f32 * GOLD);
                        blade(
                            m,
                            pos,
                            (Y + rad * 0.69) * h,
                            h * 0.15,
                            rgb(shade) * g.range(0.71, 1.22),
                            -Y * 0.46 * h,
                            false,
                        );
                    }
                }
            }
            m.plant_range(p, first);
            placed += 1;
        }
    }
    placed
}
// Jointed banks and loose rubble follow the gallery walls. Each fan has
// a continuous holdfast, a shared stem and two orders of curved laterals.
fn fan(m: &mut Mesh, p: Vec3, h: f32, a: f32, ink: Vec3) {
    // All branches of a suspended fan share the same holdfast and age
    // coordinate, including the downward-pointing ceiling colonies.
    let first = m.vtx.len();
    let side = ray(a);
    let current = side.cross(Y);
    let axis =
        |t: f32| p + h * (Y * t + side * (0.073 * (t * 5.).sin()) + current * (0.11 * t * t));
    pipe(m, 6, TISSUE, 10, |t| {
        (axis(t), h.abs() * (0.033 - 0.029 * t), ink, 0.53 + t * 0.4)
    });
    for i in 1..13 {
        let t = i as f32 / 14.;
        let dir = if i % 2 == 0 { -side } else { side };
        let root = axis(t);
        let reach = 0.45 * (PI * t).sin().sqrt() * h;
        let stem = |q: f32| {
            root + reach * (dir * q + Y * (0.18 * q + 0.46 * q * q) + current * (q * 0.09))
        };
        pipe(m, 5, TISSUE, 6, |q| {
            (
                stem(q),
                h.abs() * (0.018 - 0.013 * q),
                ink * (0.78 + q * 0.35),
                0.84,
            )
        });
        for j in 1..6 {
            let b = j as f32 / 6.;
            let start = stem(b);
            let growth =
                (dir * 0.32 + Y * (1. - b * 0.41) + current * (j % 2) as f32 * 0.31) * reach * 0.34;
            pipe(m, 4, GILL, 3, |q| {
                (
                    start + q * growth,
                    0.009 * h.abs() * (1.1 - q * 0.71),
                    ink.lerp(rgb(0xffeeb4), 0.68 * q.powi(4)),
                    0.94,
                )
            });
        }
    }
    for v in &mut m.vtx[first..] {
        let s = ((v.p[1] - p.y) / h).clamp(0., 1.);
        v.motion = [p.x, p.y, p.z, s * h.abs().min(1.)];
    }
}
fn verge(m: &mut Mesh, isle: atoll::Island, k: usize, g: &mut Rng) {
    let wet = k >= 6;
    let wet_color = if k >= 9 { rgb(0xd5473e) } else { rgb(0xfed585) };
    let turf = if k <= 2 {
        rgb(0x5d903b)
    } else if k == 4 {
        rgb(0x937339)
    } else {
        rgb(0x326a53)
    };
    let bias = g.sym() * 1.5;
    for i in 0..if wet { 11 } else { 33 } {
        let side = if i % 2 == 0 { -1. } else { 1. };
        let along = g.range(-5.2, 5.2) + bias;
        let dist = if wet {
            g.range(2.31, 3.89)
        } else if k < 3 {
            g.range(1.71, 4.23)
        } else {
            g.range(2.13, 6.3)
        };
        let q = spine(isle, k, along, dist * side);
        let p = q.with_y(terrain::floor(q.x, q.z));
        let Some(cap) = terrain::soffit(q) else {
            continue;
        };
        if cap - p.y < 1.1 || (wet && (p.y > -3. || cap > 0.)) || (!wet && p.y < 0.48) {
            continue;
        }
        if wet {
            if k == 9 || k == 6 || i % 3 == 0 {
                let up = g.chance(0.42);
                let h = g.range(0.83, 2.18).min(0.68 * (cap - p.y));
                let axis = if up {
                    p - Y * 0.08
                } else {
                    p.with_y(cap + 0.08)
                };
                let first = m.vtx.len();
                fan(
                    m,
                    axis,
                    if up { h } else { -h },
                    isle.phase + g.sym() * 1.42,
                    wet_color,
                );
                if up {
                    m.plant_range(p, first);
                }
            }
            continue;
        }
        let scale = g.range(0.32, 1.1);
        let axis = ray(isle.phase + 0.34 * g.sym());
        let stone = rgb(0x706958).lerp(turf, g.range(0.04, 0.61));
        let top = if k == 4 { rgb(0x9b834d) } else { rgb(0x728e33) };
        if i % 2 == 0 {
            for j in 0..5 {
                let f = 1. - j as f32 * 0.153;
                let offset = ray(GOLD * j as f32) * scale * (1. - f);
                let at = p + offset;
                let at = at.with_y(terrain::floor(at.x, at.z));
                if (at.y - p.y).abs() > 0.46 {
                    continue;
                }
                let size = scale * f;
                let h = size * g.range(0.17, 0.54);
                let first = m.vtx.len();
                super::wayside::slab(
                    m,
                    at - Y * h * 0.46,
                    axis,
                    size * 0.85,
                    size * 0.62,
                    h,
                    stone,
                    g,
                );
                for v in &mut m.vtx[first..] {
                    v.mat = 96.;
                    if v.n[1] > 0.7 {
                        v.col = Vec3::from(v.col).lerp(top, 0.31).into()
                    }
                }
            }
        }
        if i % 5 == 0 && (k == 2 || k == 0 || k == 3) {
            roots(
                m,
                p.with_y(cap + 0.13),
                (cap - p.y - 0.34) * g.range(0.55, 0.89),
                false,
                g,
            )
        }
        for _ in 0..7 {
            let q = p + ray(TAU * g.f32()) * g.range(0.21, 1.12);
            let q = q.with_y(terrain::floor(q.x, q.z));
            if (q.y - p.y).abs() > 0.51 {
                continue;
            }
            let h = scale * g.range(0.17, 0.64);
            let dx = ray(g.f32() * TAU);
            let first = m.vtx.len();
            blade(
                m,
                q - Y * 0.032,
                h * (Y + dx),
                h * 0.21,
                turf * g.range(0.63, 1.12),
                -Y * h * 0.57,
                g.chance(0.62),
            );
            m.plant_range(q, first);
        }
    }
}
pub(super) fn populate(mesh: &mut Mesh, spec: world::Spec) {
    for isle in atoll::islands_for(spec.seed, spec.generator) {
        let mut beds = [0; 12];
        let mut animals = [0; 12];
        let start = mesh.vtx.len();
        for k in 0..12 {
            let key = world::key(
                spec.seed,
                0x6d75_7368_726f_6f6d,
                isle.id as i32,
                k as i32,
                0,
            );
            let mut g = Rng::new(key);
            beds[k] = bed(mesh, isle, k, &mut g);
            verge(mesh, isle, k, &mut g);
            if spec.generator < 11 {
                animals[k] = fauna::residents(mesh, isle, k, &mut Rng::new(world::mix(key)));
            }
        }
        if isle.cave != 0 {
            gallery::populate(mesh, isle);
        }
        eprintln!(
            "Caverns island {} beds {:?} vertices {}",
            isle.id,
            beds,
            mesh.vtx.len() - start
        );
        if spec.generator < 11 {
            eprintln!("Legacy cave animals {animals:?}");
        }
    }
}
