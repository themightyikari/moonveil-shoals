//! Cave residents use a local frame about the centre of a clear pocket.
//! All parts of a wing share its shoulder and turn with the animal.
use super::*;
// Slot 3 is the old baked mesh. The other slots share the same shoulder,
// spine and tail anchors, regardless of the number of rings between them.
fn bead(m: &mut Mesh, p: Vec3, r: Vec3, c: Vec3, mat: f32, tier: usize) {
    let n = [16, 9, 5, 10][tier];
    let rows = [10, 5, 3, 7][tier];
    for j in 0..=rows {
        let t = PI * j as f32 / rows as f32;
        for k in 0..=n {
            let axis = ray(TAU * k as f32 / n as f32) * t.sin() + Y * t.cos();
            let v = m.v(
                p + r * axis,
                (axis / r).normalize(),
                c * (0.81 + 0.19 * axis.y),
                mat,
                0.91,
            );
            if j > 0 && k > 0 {
                stitch(m, v, n + 1);
            }
        }
    }
}
fn flier(m: &mut Mesh, k: usize, mat: f32, tint: Vec3, tier: usize) {
    let bat = k == 1;
    let rayfish = k == 3;
    let fur = if bat {
        rgb(0x73463c)
    } else if rayfish {
        rgb(0x487ba3)
    } else {
        rgb(0xf5b45a)
    };
    bead(
        m,
        Vec3::ZERO,
        if rayfish {
            vec3(0.39, 0.11, 0.55)
        } else {
            vec3(0.135, 0.13, 0.36)
        },
        fur,
        mat,
        tier,
    );
    if tier < 2 {
        // Separate the thorax and taper the abdomen. A raised nose leaf
        // and cheeks make the flying foxes readable outside silhouette.
        if bat {
            bead(
                m,
                vec3(0., 0.044, 0.222),
                vec3(0.141, 0.122, 0.154),
                rgb(0x895a43),
                mat,
                tier,
            );
            bead(
                m,
                vec3(0., -0.008, 0.342),
                vec3(0.078, 0.045, 0.103),
                rgb(0x52302c),
                mat,
                tier,
            );
            bead(
                m,
                vec3(0., 0.012, 0.428),
                vec3(0.047, 0.028, 0.025),
                rgb(0x241721),
                mat,
                tier,
            );
        } else if !rayfish {
            bead(
                m,
                vec3(0., 0.018, 0.171),
                vec3(0.162, 0.139, 0.181),
                rgb(0xe89933),
                mat,
                tier,
            );
            pipe(m, 10, mat, 11, |t| {
                let wax = 0.5 + 0.5 * (t * PI * 9.).cos();
                (
                    vec3(0., -t * t * 0.053, -0.06 - t * 0.42),
                    0.106 * (1. - t * t * 0.93),
                    rgb(0x8d4e20).lerp(rgb(0xfbb451), wax),
                    0.98,
                )
            });
        }
    }
    for sign in [-1., 1.] {
        let x = Vec3::X * sign;
        let z = Vec3::Z;
        let head = if rayfish {
            vec3(0.13 * sign, 0.091, 0.32)
        } else {
            vec3(0.065 * sign, 0.051, 0.29)
        };
        let head = if bat && tier < 2 {
            vec3(0.067 * sign, 0.054, 0.348)
        } else if tier == 3 || rayfish {
            head
        } else {
            head + x * 0.027 + z * 0.027 + Y * 0.021
        };
        if rayfish && tier < 2 {
            bead(
                m,
                head - Y * 0.041,
                vec3(0.071, 0.068, 0.117),
                rgb(0x437e98),
                mat,
                tier,
            );
            bead(
                m,
                head - z * 0.113 - Y * 0.009,
                vec3(0.037, 0.014, 0.056),
                rgb(0x09263c),
                mat,
                tier,
            );
        }
        let eye = if bat { 0.025 } else { 0.043 };
        if tier == 0 && (bat || rayfish) {
            let socket = if bat { 0x41202a } else { 0x214059 };
            bead(
                m,
                head - z * (eye * 0.48),
                vec3(1.39, 1.31, 0.99) * eye,
                rgb(socket),
                mat,
                tier,
            );
        }
        bead(m, head, Vec3::splat(eye), rgb(0x101023), mat, tier);
        if tier == 0 && (bat || rayfish) {
            let iris = head + z * (eye * 0.81);
            bead(
                m,
                iris,
                vec3(0.69, 0.7, 0.27) * eye,
                rgb(if bat { 0x995119 } else { 0xdca94a }),
                mat,
                tier,
            );
            bead(
                m,
                iris + z * (0.11 * eye),
                vec3(0.52, if bat { 0.54 } else { 0.22 }, 0.21) * eye,
                rgb(0x0a0c18),
                mat,
                tier,
            );
        }
        bead(
            m,
            head + (z * 1.06 + Y * 0.32 - Vec3::X * 0.19) * eye,
            Vec3::splat(eye * 0.16),
            rgb(0xf8fffa),
            mat,
            tier,
        );
        if bat {
            if tier < 2 {
                bead(
                    m,
                    x * 0.041 - Y * 0.006 + z * 0.352,
                    vec3(0.046, 0.055, 0.051),
                    rgb(0x895542),
                    mat,
                    tier,
                );
                bead(
                    m,
                    x * 0.018 + Y * 0.016 + z * 0.448,
                    vec3(0.009, 0.008, 0.008),
                    rgb(0x140e18),
                    mat,
                    tier,
                );
                pipe(m, 5, mat, 8, |t| {
                    let b = (t * PI).sin();
                    (
                        head + x * (t * 0.069 - 0.032) + Y * (0.019 + b * 0.016) - z * (t * 0.032),
                        0.008 + 0.006 * b,
                        rgb(0xa36741),
                        1.,
                    )
                });
            }
            let ear = |t: f32| {
                head + Y * (0.211 * t - 0.034) + x * (0.025 + 0.075 * t + 0.031 * (t * PI).sin())
                    - z * (0.087 + 0.067 * t)
            };
            pipe(m, [9, 6, 4, 7][tier], mat, [8, 4, 2, 5][tier], |t| {
                (ear(t), 0.060 * (1. - 0.93 * t * t), rgb(0x784835), 0.97)
            });
            if tier == 0 {
                pipe(m, 6, mat, 6, |t| {
                    (
                        ear(0.32 + t * 0.62) + z * (0.047 - 0.032 * t),
                        0.033 * (1. - 0.95 * t * t),
                        rgb(0x582132),
                        0.85,
                    )
                });
                for i in 0..3 {
                    let y = i as f32 * 0.013;
                    pipe(m, 3, mat, 3, |t| {
                        (
                            z * (0.379 + 0.026 * t - 0.034 * t * t)
                                + x * (0.037 + t * (0.107 + y))
                                + Y * (y - 0.022 + t * (y - 0.024)),
                            0.0016 * (1. - 0.91 * t),
                            rgb(0xca9969),
                            0.9,
                        )
                    });
                }
            }
        } else if rayfish && tier == 0 {
            // Spiracles, gill combs and a raised ridge to either side
            // of the rostrum sit on the elliptical body, under the wings.
            let side_skin = |u: f32, v: f32| {
                x * u + z * v
                    - Y * (0.11
                        * (1. - (u / 0.39).powi(2) - (v / 0.55).powi(2))
                            .max(0.)
                            .sqrt())
            };
            for i in 0..5 {
                pipe(m, 5, mat, 8, |t| {
                    let at = side_skin(0.129 + t * 0.09, 0.203 - i as f32 * 0.031 + 0.033 * t * t);
                    (at, 0.002 + 0.003 * (t * PI).sin(), rgb(0x072943), 1.)
                })
            }
            pipe(m, 6, mat, 7, |t| {
                let at = side_skin(t * 0.111, 0.389 + 0.023 * t * t);
                (at, 0.006 * (1. - 0.85 * t), rgb(0x102234), 1.)
            });
            bead(
                m,
                side_skin(0.086, 0.435),
                vec3(0.018, 0.011, 0.012),
                rgb(0x172443),
                mat,
                tier,
            );
        } else if !rayfish {
            pipe(m, [6, 4, 3, 5][tier], mat, [9, 5, 2, 7][tier], |t| {
                (
                    head + Y * 0.3 * t
                        + x * 0.23 * t
                        + z * 0.26 * t
                        + if tier == 3 {
                            Vec3::ZERO
                        } else {
                            Y * (0.094 * (t * PI).sin())
                        },
                    0.012,
                    rgb(0xffebb4),
                    1.,
                )
            });
            if tier == 0 {
                for f in 1..13 {
                    let u = f as f32 / 14.;
                    let stem =
                        head + Y * (0.3 * u + 0.094 * (u * PI).sin()) + x * 0.23 * u + z * 0.26 * u;
                    let reach = (u * PI).sin();
                    for side in [-1., 1.] {
                        pipe(m, 3, mat, 2, |s| {
                            (
                                stem + (x * side + Y * 0.43 + z * 0.16) * s * 0.047 * reach,
                                0.004 * (1. - s * 0.9),
                                rgb(0xfec46f),
                                1.,
                            )
                        });
                    }
                }
            }
        }
        let wing = |t: f32, q: f32| {
            let arch = (PI * t).sin().max(0.);
            let (fore, span) = if bat {
                (
                    0.2 + arch * 0.16 - 0.34 * t,
                    (1. - t).sqrt() * (0.58 + 0.13 * arch - 0.12 * (PI * 3. * t).sin().abs()),
                )
            } else if rayfish {
                (0.48 - 0.83 * t + 0.13 * arch, 1.08 * (1. - t).powf(0.72))
            } else {
                (
                    0.18 + 0.34 * arch,
                    (0.16 + 0.85 * arch.sqrt())
                        * (1. - 0.24 * t)
                        * (0.96 - 0.38 * (-135. * (t - 0.58).powi(2)).exp()),
                )
            };
            x * (0.04 + t)
                + z * (fore - q * span)
                + Y * (arch * (0.06 - 0.12 * (q * PI).sin()) + t * t * 0.06)
        };
        let rows = [35, 15, 8, 17][tier];
        let cols = [24, 10, 5, 12][tier];
        for j in 0..=rows {
            let t = j as f32 / rows as f32;
            for i in 0..=cols {
                let q = i as f32 / cols as f32;
                let pos = wing(t, q);
                let vein = (q * (if bat { 4. } else { 8. }) * PI).cos().abs().powi(12);
                let ocellus = ((t - 0.76) * 1.15).hypot(q - 0.27);
                let paint = if bat {
                    rgb(0x603334).lerp(rgb(0xbb7c52), 0.37 * vein)
                } else if rayfish {
                    let dots = ((i * 79 + j * 11) % 19 == 0) as u8 as f32;
                    tint.lerp(rgb(0x79f6ff), 0.68 * dots + 0.24 * vein)
                } else if ocellus < 0.14 {
                    if ocellus < 0.08 {
                        rgb(0x25162d)
                    } else {
                        rgb(0xfff2bc)
                    }
                } else {
                    tint.lerp(rgb(0x542a47), 0.39 * vein + 0.37 * t)
                };
                let rim = if i == 0 || j == rows || i == cols {
                    0.57
                } else {
                    1.
                };
                let normal = if tier == 3 {
                    Y
                } else {
                    let a = wing((t + 0.008).min(1.), q) - wing((t - 0.008).max(0.), q);
                    let b = wing(t, (q + 0.008).min(1.)) - wing(t, (q - 0.008).max(0.));
                    (a.cross(b) * sign).try_normalize().unwrap_or(Y)
                };
                let v = m.v(pos, normal, paint * rim, mat, 0.94);
                m.motion([t, q, sign, 1.]);
                if i > 0 && j > 0 {
                    stitch(m, v, cols + 1);
                }
            }
        }
        if bat && tier != 2 {
            for point in [0.31, 0.66, 1.] {
                pipe(m, 5, mat, 6, |t| {
                    (
                        wing(point * t, t) + Y * 0.011,
                        0.013 * (1. - t * 0.7),
                        rgb(0xbc906d),
                        1.,
                    )
                });
            }
        }
    }
    if rayfish {
        pipe(m, [10, 6, 4, 7][tier], mat, [20, 11, 6, 15][tier], |t| {
            (
                -Vec3::Z * (0.37 + 1.33 * t) + Y * (0.12 * t + 0.076 * t * t),
                0.053 * (1. - t * 0.94),
                tint,
                0.83,
            )
        });
    }
}
fn minnow(m: &mut Mesh, mat: f32, ink: Vec3, tier: usize) {
    let z = Vec3::Z;
    let rows = [31, 14, 8, 15][tier];
    let cols = [22, 10, 6, 10][tier];
    for j in 0..=rows {
        let t = j as f32 / rows as f32;
        let w = (t * PI).sin().max(0.).powf(0.67) * (1.13 - 0.66 * t) + 0.094 * t;
        for i in 0..=cols {
            let a = TAU * i as f32 / cols as f32;
            let n = vec3(a.cos(), a.sin(), 0.);
            let body = ink.lerp(rgb(0xdcffff), 0.48 - 0.38 * n.y);
            let col = if i % (cols / 2) == 0 && t > 0.14 {
                rgb(0x98fff9)
            } else {
                body
            };
            let k = m.v(
                z * (0.86 - 1.66 * t) + vec3(0.21, 0.32, 0.) * n * w,
                n,
                col,
                mat,
                0.96,
            );
            if i > 0 && j > 0 {
                stitch(m, k, cols + 1);
            }
        }
    }
    for s in [-1., 1.] {
        let eye = vec3(s * 0.15, 0.04, 0.57);
        if tier == 0 {
            bead(
                m,
                eye - Vec3::X * s * 0.021,
                vec3(0.058, 0.097, 0.1),
                rgb(0xefab50),
                mat,
                tier,
            );
            pipe(m, 5, mat, 14, |t| {
                let a = (t - 0.5) * PI * 0.84;
                (
                    vec3(
                        s * (0.093 + 0.066 * a.cos()),
                        0.217 * a.sin(),
                        0.44 - 0.159 * a.cos(),
                    ),
                    0.013,
                    rgb(0x15669c),
                    0.87,
                )
            });
        }
        bead(m, eye, Vec3::splat(0.071), rgb(0x182138), mat, tier);
        bead(
            m,
            eye + vec3(s * 0.052, 0.023, 0.024),
            Vec3::splat(0.021),
            rgb(0xffedb5),
            mat,
            tier,
        );
        for j in 0..=6 {
            let t = j as f32 / 6.;
            let k = m.v(
                -z * (0.71 + t * 0.44) + Y * (0.095 * t * t * s),
                Vec3::X,
                ink,
                mat,
                1.,
            );
            m.v(
                -z * (0.71 + t * 0.63) + Y * ((0.03 + 0.33 * t) * s),
                Vec3::X,
                rgb(0x7adcee),
                mat,
                1.,
            );
            if j > 0 {
                m.quad(k - 2, k - 1, k + 1, k);
            }
        }
    }
}
pub(in crate::island) fn animal_model(kind: usize, tier: usize) -> Mesh {
    let mut m = Mesh::default();
    let mat = 90. + kind as f32;
    let tint = rgb([0xffcb65, 0x863b5a, 0x318acc, 0x244b89][kind]);
    if kind == 2 {
        minnow(&mut m, mat, tint, tier);
        // Swept dorsal sail and two small, swept-back pectorals.
        for s in [-1., 0., 1.] {
            for i in 0..=10 {
                let t = i as f32 / 10.;
                let arch = (t * PI).sin().max(0.).powf(0.77);
                let (base, reach, n) = if s == 0. {
                    (
                        vec3(0., 0.21 - 0.12 * t, 0.13 - 0.65 * t),
                        vec3(0., 0.32, -0.21),
                        Vec3::X,
                    )
                } else {
                    (
                        vec3(s * 0.14, -0.05, 0.32 - 0.27 * t),
                        vec3(s * 0.24, -0.09, -0.23),
                        Y,
                    )
                };
                let k = m.v(base, n, tint, mat, 1.);
                let fringe = if i % 2 == 0 { 0.67 } else { 1. };
                m.v(base + reach * arch, n, rgb(0x50dfef) * fringe, mat, 1.);
                if i > 0 {
                    m.quad(k - 2, k - 1, k + 1, k);
                }
            }
        }
    } else {
        flier(&mut m, kind, mat, tint, tier);
    }
    m
}

// Generator 10 worlds use the original baked, time-driven paths.
pub(super) fn residents(m: &mut Mesh, isle: atoll::Island, site: usize, g: &mut Rng) -> usize {
    let kind = site / 3;
    let mat = 90. + kind as f32;
    let mut count = 0;
    let total = [7, 14, 6, 4, 3, 5, 9, 11, 22, 3, 2, 4][site];
    for _ in 0..total * 6 {
        let q = spine(
            isle,
            site,
            g.sym() * if kind == 2 { 1.56 } else { 3.42 },
            g.sym() * if kind == 0 { 2.25 } else { 1.59 },
        );
        let floor = terrain::floor(q.x, q.z);
        let Some(cap) = terrain::soffit(q) else {
            continue;
        };
        let h = match kind {
            0 => floor + g.range(0.7, 2.15),
            1 => floor + g.range(2.55, 4.35),
            2 => g.range(-5.95, -3.94),
            _ => g.range(-6.1, -3.27),
        };
        let extent = [0.51, 1.46, 0.99, 1.4][kind];
        let p = q.with_y(h);
        if h + extent > cap
            || h - extent < floor
            || (kind < 2 && floor < 0.55)
            || !terrain::chamber_clear(p, extent)
        {
            continue;
        }
        let start = m.vtx.len();
        let scale = match kind {
            0 => g.range(0.062, 0.109),
            1 => g.range(0.215, 0.335),
            2 => g.range(0.094, 0.156),
            _ => g.range(0.37, 0.56),
        };
        let tint = [0xffcb65, 0x863b5a, 0x318acc, 0x244b89][kind];
        if kind == 2 {
            minnow(m, mat, rgb(tint), 3)
        } else {
            flier(m, kind, mat, rgb(tint), 3)
        }
        let phase = if kind == 2 {
            isle.phase + g.sym() * 0.37
        } else {
            g.f32() * TAU
        };
        for v in &mut m.vtx[start..] {
            v.p = (p + Vec3::from(v.p) * scale).into();
            v.motion = [p.x, p.y, p.z, phase];
        }
        count += 1;
        if count == total {
            break;
        }
    }
    count
}

#[test]
fn cave_levels_preserve_full_extent_and_lose_triangles_with_distance() {
    for k in 0..4 {
        let mut last = usize::MAX;
        let mut upper = 0f32;
        for tier in 0..3 {
            let mesh = animal_model(k, tier);
            let longest = mesh
                .vtx
                .iter()
                .map(|v| Vec3::from(v.p).length())
                .fold(0., f32::max);
            if tier == 0 {
                upper = longest;
            }
            eprintln!(
                "Cave {k} tier {tier} {} triangles, radius {longest:.3}",
                mesh.idx.len() / 3
            );
            assert!((longest - upper).abs() < 0.13);
            assert!(mesh.idx.len() < last && !mesh.idx.is_empty());
            assert!(mesh
                .idx
                .iter()
                .all(|&i| Vec3::from(mesh.vtx[i as usize].n).is_normalized()));
            last = mesh.idx.len();
        }
    }
}

#[test]
fn enclosed_resident_models_have_finite_normals_and_indexed_faces() {
    for kind in 0..4 {
        let mesh = animal_model(kind, 0);
        let mat = 90. + kind as f32;
        assert!(mesh.idx.len() > 600);
        assert!(mesh.idx.iter().all(|&i| (i as usize) < mesh.vtx.len()));
        for (i, v) in mesh.vtx.iter().enumerate() {
            assert!(
                v.mat == mat && Vec3::from(v.p).is_finite() && Vec3::from(v.n).is_normalized(),
                "kind {kind} vertex {i} p {:?} n {:?}",
                v.p,
                v.n
            );
        }
    }
}
