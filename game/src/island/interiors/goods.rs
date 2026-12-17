use super::{dishes::*, *};
const GOLD: Vec3 = v(0.956, 0.438, 0.051);
const LIME: Vec3 = v(0.572, 0.724, 0.126);
const CRUMB: Vec3 = v(0.918, 0.602, 0.236);

fn leaf(a: &mut Art, p: Vec3, d: Vec3, c: Vec3) {
    let across = d.cross(Y).normalize_or_zero() * d.length() * 0.145;
    if across.length_squared() < 1e-9 {
        return;
    }
    let mid = p + d * 0.43 + Y * 0.024;
    for s in [-1., 1.] {
        let edge = across * s;
        a.sheet([p, mid + edge, p + d, mid + Y * 0.009], c, CLOTH);
    }
    a.rod(p, p + d, 0.0026, SAGE, CLOTH)
}
fn basket(a: &mut Art, r: f32, h: f32) {
    a.vessel(
        O,
        &[
            (0., r * 0.67),
            (0.38 * h, r * 0.88),
            (0.95 * h, r),
            (0.99 * h, r * 0.922),
            (0.28 * h, r * 0.718),
        ],
        ROPE,
        CLOTH,
    );
    for j in 0..20 {
        let dir = circle(j, 20);
        a.chain(
            &[
                dir * r * 0.67 + Y * 0.005,
                dir * r * 0.882 + Y * 0.38 * h,
                dir * r + Y * 0.95 * h,
            ],
            0.005,
            TEAK,
            CLOTH,
        )
    }
    for (frac, rad) in [(0.39, 0.9), (0.71, 0.963), (0.964, 1.)] {
        a.hoop(Y * h * frac, Y, r * rad, 0.008, HONEY, CLOTH)
    }
}
fn fruit(a: &mut Art, p: Vec3, r: f32, col: Vec3) {
    a.round(p, r, col, CLOTH);
    a.rod(p + Y * r * 0.88, p + Y * r * 1.15, r * 0.064, TEAK, OAK);
    leaf(a, p + Y * r * 1.08, v(0.78, -0.27, 0.259) * r, SAGE)
}
pub(super) fn fish(a: &mut Art, p: Vec3) {
    a.lathe(
        p,
        X,
        &[
            (-0.185, 0.011),
            (-0.09, 0.05),
            (0.03, 0.068),
            (0.125, 0.062),
            (0.17, 0.021),
        ],
        11,
        SEA,
        METAL,
        true,
    );
    a.bead(p - Z * 0.018, X, 0.156, 0.055, PEWTER, METAL);
    for i in [-1., 1.] {
        let q = p + v(0.122, i * 0.055, 0.012);
        a.round(q, 0.012, IVORY, METAL);
        a.round(q + Y * i * 0.006, 0.008, IRON, METAL);
        a.sheet(
            [
                p - X * 0.151,
                p - X * 0.26 + Z * i * 0.07,
                p - X * 0.228,
                p - X * 0.177 - Z * i * 0.003,
            ],
            GOLD,
            CLOTH,
        );
    }
    for i in -2..=2 {
        let q = p + v(0.035 * i as f32, 0.063, 0.);
        a.rod(q + Z * 0.033, q - Z * 0.019 - X * 0.012, 0.003, BLUE, METAL)
    }
}
fn book(a: &mut Art, p: Vec3, c: Vec3) {
    a.slab(p + Y * 0.027, v(0.358, 0.04, 0.255), LINEN, CLOTH);
    for y in [0.004, 0.051] {
        a.slab(p + Y * y, v(0.374, 0.008, 0.263), c, CLOTH)
    }
    a.rod(
        p + v(-0.175, 0.027, 0.125),
        p + v(0.175, 0.027, 0.125),
        0.027,
        c,
        CLOTH,
    );
    for s in [-1., 1.] {
        a.rod(
            p + v(0.138 * s, 0.027, 0.125),
            p + v(0.138 * s + 0.011, 0.027, 0.125),
            0.028,
            BRASS,
            METAL,
        )
    }
}

pub(super) fn make(a: &mut Art, k: usize) {
    match k {
        384 => {
            a.vessel(
                O,
                &[
                    (0., 0.11),
                    (0.04, 0.131),
                    (0.217, 0.126),
                    (0.268, 0.091),
                    (0.293, 0.093),
                ],
                SEA,
                METAL,
            );
            a.band(Y * 0.294, 0.114, 0.019, LINEN, CLOTH);
            for j in 0..10 {
                let dir = circle(j, 10);
                let left = circle(j + 1, 10);
                a.sheet(
                    [
                        dir * 0.11 + Y * 0.313,
                        dir * 0.126 + Y * 0.249,
                        left * 0.126 + Y * (0.246 + j as f32 * 0.002),
                        left * 0.11 + Y * 0.313,
                    ],
                    LINEN,
                    CLOTH,
                )
            }
            a.hoop(Y * 0.291, Y, 0.121, 0.006, WINE, CLOTH);
            a.slab(v(0., 0.174, 0.127), v(0.117, 0.078, 0.007), IVORY, CLOTH);
            a.bead(v(0., 0.174, 0.132), Z, 0.007, 0.023, SAGE, CLOTH)
        }
        385 => bottle(a, O, 0.349, 0.078, v(0.109, 0.262, 0.15)),
        386 => {
            for (i, p) in [
                v(-0.147, 0., 0.079),
                v(0.009, 0., -0.084),
                v(0.145, 0., 0.073),
            ]
            .into_iter()
            .enumerate()
            {
                bottle(
                    a,
                    p,
                    [0.293, 0.34, 0.255][i],
                    0.076,
                    [COPPER * 0.7, BLUE, SEA][i],
                )
            }
        }
        387 => {
            a.vessel(
                O,
                &[
                    (0., 0.127),
                    (0.079, 0.18),
                    (0.247, 0.183),
                    (0.304, 0.135),
                    (0.347, 0.063),
                    (0.373, 0.111),
                    (0.39, 0.124),
                    (0.385, 0.102),
                    (0.348, 0.058),
                ],
                LINEN,
                CLOTH,
            );
            for y in [0.322, 0.331, 0.339] {
                a.hoop(Y * y, Y, (0.348 - y) * 1.681 + 0.067, 0.007, ROPE, CLOTH)
            }
            a.band(Y * 0.361, 0.081, 0.006, IVORY, CLOTH);
            a.slab(v(0., 0.172, 0.182), v(0.136, 0.073, 0.009), TEAK, CLOTH);
            for i in -2..=2 {
                a.bead(
                    v(i as f32 * 0.021, 0.173, 0.187),
                    Y,
                    0.024,
                    0.007,
                    LINEN,
                    CLOTH,
                )
            }
        }
        388 => {
            a.vessel(
                O,
                &[
                    (0., 0.076),
                    (0.035, 0.11),
                    (0.118, 0.114),
                    (0.15, 0.083),
                    (0.17, 0.097),
                    (0.17, 0.08),
                    (0.141, 0.078),
                ],
                GOLD,
                METAL,
            );
            a.band(Y * 0.148, 0.077, 0.005, HONEY, METAL);
            a.rod(
                v(-0.113, 0.147, 0.),
                v(0.181, 0.221, 0.),
                0.009,
                WALNUT,
                OAK,
            );
            for j in 0..4 {
                a.hoop(
                    v(-0.139 + j as f32 * 0.014, 0.145, 0.),
                    X,
                    0.021,
                    0.006,
                    TEAK,
                    OAK,
                )
            }
        }
        389 => {
            basket(a, 0.207, 0.106);
            for i in 0..6 {
                fruit(
                    a,
                    circle(i, 6) * 0.123 + Y * 0.117,
                    0.056,
                    [GOLD, WINE, SAGE][i % 3],
                )
            }
            fruit(a, Y * 0.161, 0.064, LIME)
        }
        390 => {
            for i in -1..=1 {
                let p = v(-0.048, 0.044, 0.091 * i as f32);
                a.lathe(
                    p,
                    X,
                    &[
                        (-0.213, 0.004),
                        (-0.044, 0.029),
                        (0.134, 0.044),
                        (0.169, 0.033),
                    ],
                    10,
                    GOLD,
                    CLOTH,
                    true,
                );
                for j in -1..=1 {
                    leaf(
                        a,
                        p + X * 0.168,
                        v(0.151, 0.082 - 0.019 * j as f32, 0.048 * j as f32),
                        SAGE,
                    )
                }
            }
        }
        391 => {
            for i in 0..4 {
                let p = v(
                    -0.132 + 0.088 * i as f32,
                    0.041,
                    0.038 * if i % 2 == 0 { 1. } else { -1. },
                );
                for j in 0..6 {
                    a.bead(p + circle(j, 6) * 0.021, Y, 0.041, 0.022, IVORY, CLOTH)
                }
                a.rod(p, p + Y * 0.059, 0.01, ROPE, CLOTH)
            }
            a.chain(
                &[
                    v(-0.132, 0.071, 0.038),
                    v(-0.044, 0.073, -0.038),
                    v(0.044, 0.072, 0.038),
                    v(0.132, 0.071, -0.038),
                ],
                0.005,
                ROPE,
                CLOTH,
            )
        }
        392 => {
            for i in 0..3 {
                let p = circle(i, 3) * 0.094 + Y * 0.062;
                fruit(a, p, 0.062, GOLD);
                for j in 0..9 {
                    a.round(p + circle(j, 9) * 0.06, 0.005, WALNUT, CLOTH)
                }
            }
        }
        393 => {
            a.vessel(
                O,
                &[
                    (0., 0.074),
                    (0.156, 0.121),
                    (0.171, 0.132),
                    (0.191, 0.132),
                    (0.191, 0.114),
                    (0.16, 0.11),
                ],
                CLAY,
                STONE,
            );
            a.band(Y * 0.168, 0.114, 0.009, WALNUT * 0.52, STONE);
            for i in 0..9 {
                let dir = circle(i, 9);
                let p = Y * 0.169 + dir * 0.05;
                leaf(
                    a,
                    p,
                    dir * 0.129 + Y * (0.139 + 0.033 * (i % 3) as f32),
                    if i % 2 == 0 { SAGE } else { SAGE * 0.71 },
                )
            }
        }
        394 => {
            tray(a, O, 0.671, 0.413);
            for s in [-1., 1.] {
                loaf(a, v(0.082 * s, 0.03, s * 0.082))
            }
        }
        395 => {
            let n = 24;
            for j in 2..n - 2 {
                let (b, c) = (circle(j, n) * 0.188, circle(j + 1, n) * 0.188);
                let t = Y * 0.12;
                if j == 2 {
                    a.face([O, b, t + b, t], CRUMB, CLOTH);
                }
                if j == n - 3 {
                    a.face([O, t, c + t, c], CRUMB, CLOTH);
                }
                a.face([b, b + t, c + t, c], GOLD, CLOTH);
                for (q, r, s, normal) in [(t, c + t, b + t, Y), (O, b, c, -Y)] {
                    let first = a.m.v(q, normal, CRUMB, STONE, 1.);
                    a.m.v(r, normal, CRUMB, STONE, 1.);
                    a.m.v(s, normal, CRUMB, STONE, 1.);
                    a.m.tri(first, first + 1, first + 2)
                }
            }
            for i in 0..10 {
                let r = if i % 2 == 0 { 0.121 } else { 0.084 };
                a.bead(
                    circle(i + 2, 14) * r + Y * 0.12,
                    Y,
                    0.002,
                    0.009 + 0.003 * (i % 3) as f32,
                    HONEY,
                    CLOTH,
                )
            }
        }
        396 => {
            tray(a, O, 0.608, 0.445);
            fish(a, v(0.043, 0.099, 0.013));
            for i in -1..=1 {
                let p = v(0.081 * i as f32, 0.03, 0.141);
                a.band(p, 0.039, 0.022, LIME, CLOTH);
                a.band(p + Y * 0.022, 0.032, 0.005, IVORY, CLOTH)
            }
        }
        397 => {
            bowl(a, O, 0.151, 0.135, BLUE, IVORY);
            a.band(Y * 0.105, 0.137, 0.006, CLAY, METAL);
            for i in 0..9 {
                let p = circle(i, 9) * 0.082 + Y * 0.113;
                a.slab(p, v(0.031, 0.016, 0.032), [GOLD, SAGE, CRUMB][i % 3], CLOTH)
            }
            a.rod(
                v(0.033, 0.103, 0.036),
                v(0.145, 0.187, 0.049),
                0.008,
                TEAK,
                OAK,
            );
        }
        398 => {
            tray(a, O, 0.578, 0.443);
            a.bead(Y * 0.11, X, 0.184, 0.081, CLAY * 0.68, CLOTH);
            a.rod(v(0.11, 0.12, 0.), v(0.233, 0.155, 0.), 0.019, LINEN, STONE);
            for s in [-1., 1.] {
                a.round(v(0.231, 0.164, 0.021 * s), 0.024, IVORY, STONE)
            }
            for i in -2..=2 {
                a.rod(
                    v(i as f32 * 0.043, 0.174, -0.051),
                    v(0.023 + i as f32 * 0.043, 0.174, 0.046),
                    0.006,
                    WALNUT,
                    CLOTH,
                )
            }
        }
        399 => {
            bowl(a, O, 0.199, 0.076, SEA, IVORY);
            a.band(Y * 0.067, 0.182, 0.014, WINE, METAL);
            a.hoop(Y * 0.079, Y, 0.183, 0.021, CRUMB, CLOTH);
            for i in -3..=3 {
                let c = i as f32 * 0.046;
                let half = (0.178_f32 * 0.178 - c * c).sqrt();
                a.slab(v(c, 0.09, 0.), v(0.019, 0.015, half * 2.), CRUMB, CLOTH);
                a.slab(v(0., 0.103, c), v(half * 2., 0.015, 0.019), HONEY, CLOTH)
            }
        }
        400 => {
            tray(a, O, 0.716, 0.477);
            plate(a, v(-0.109, 0.03, 0.), 0.167, SEA);
            cup(a, v(0.191, 0.03, -0.097), BLUE);
            for s in [-1., 1.] {
                let p = v(-0.114 + 0.067 * s, 0.06, 0.);
                a.band(p, 0.061, 0.013, IVORY, CLOTH);
                a.round(p + Y * 0.024, 0.032, GOLD, METAL)
            }
            a.bead(v(0.194, 0.079, 0.09), X, 0.109, 0.05, HONEY, CLOTH)
        }
        401 => {
            tray(a, O, 0.63, 0.414);
            for i in -1_i32..=1 {
                let p = Y * 0.078 + Z * i as f32 * 0.115;
                a.rod(p - X * 0.29, p + X * 0.29, 0.006, TEAK, OAK);
                for j in 0..6 {
                    a.slab(
                        p + X * (j as f32 * 0.068 - 0.182),
                        v(0.061, 0.081, 0.074),
                        [SAGE, CLAY, GOLD, WINE][(i + j + 1) as usize % 4],
                        CLOTH,
                    )
                }
            }
        }
        402 => {
            for i in [-1., 1.] {
                let p = X * 0.112 * i;
                a.lathe(
                    p,
                    Y,
                    &[(0., 0.041), (0.043, 0.084), (0.104, 0.107), (0.107, 0.099)],
                    20,
                    WALNUT,
                    CLOTH,
                    false,
                );
                a.lathe(
                    p,
                    Y,
                    &[
                        (0.107, 0.099),
                        (0.112, 0.098),
                        (0.112, 0.08),
                        (0.053, 0.062),
                        (0.024, 0.017),
                    ],
                    20,
                    IVORY,
                    CLOTH,
                    false,
                );
                a.band(p, 0.041, 0.025, IVORY, CLOTH);
            }
        }
        403 => {
            for (y, r) in [(0., 0.192), (0.144, 0.127)] {
                a.band(Y * y, r, 0.129, HONEY, CLOTH);
                a.band(Y * (y + 0.042), r + 0.002, 0.019, IVORY, CLOTH);
                a.band(Y * (y + 0.126), r + 0.004, 0.02, IVORY, CLOTH);
                for j in 0..10 {
                    a.round(
                        Y * (y + 0.15) + circle(j, 10) * (r - 0.026),
                        0.017,
                        WINE,
                        METAL,
                    )
                }
            }
            a.round(Y * 0.307, 0.028, WINE, METAL)
        }
        404 => {
            book(a, -X * 0.068, BLUE);
            for j in 0..6 {
                a.slab(
                    v(-0.073, 0.058, j as f32 * 0.028 - 0.089),
                    v(0.207, 0.003, 0.007),
                    BRASS,
                    METAL,
                )
            }
            let p = X * 0.192;
            a.vessel(
                p,
                &[
                    (0., 0.063),
                    (0.046, 0.056),
                    (0.073, 0.033),
                    (0.083, 0.04),
                    (0.083, 0.031),
                    (0.063, 0.031),
                ],
                IRON,
                METAL,
            );
            a.rod(p + Y * 0.066, p + v(-0.117, 0.325, 0.), 0.004, TEAK, OAK);
            for i in 0..8 {
                let u = p + v(-0.064 - i as f32 * 0.006, 0.198 + i as f32 * 0.014, 0.);
                for s in [-1., 1.] {
                    a.bead(
                        u + v(s * 0.018, 0.0161, 0.),
                        v(s, 0.82, 0.).normalize(),
                        0.027,
                        0.008,
                        IVORY,
                        CLOTH,
                    );
                }
            }
        }
        405 => {
            for i in 0..3 {
                book(
                    a,
                    v(i as f32 * 0.013 - 0.013, i as f32 * 0.056, 0.),
                    [WINE, BLUE, TEAK][i],
                )
            }
        }
        406 => {
            for i in 0..3 {
                let p = v(
                    0.014 * (i as f32 - 1.),
                    0.004 + i as f32 * 0.007,
                    0.007 * i as f32,
                );
                a.slab(p, v(0.269, 0.008, 0.192), LINEN, CLOTH);
                for s in [-1., 1.] {
                    a.rod(
                        p + v(0.127 * s, 0.005, -0.088),
                        p + Y * 0.005,
                        0.002,
                        TEAK,
                        CLOTH,
                    )
                }
                a.band(p + Y * 0.005, 0.019, 0.008, WINE, METAL)
            }
        }
        407 => {
            for p in [
                v(0., 0.049, 0.061),
                v(0.01, 0.049, -0.061),
                v(-0.011, 0.115, 0.),
            ] {
                a.rod(p - X * 0.239, p + X * 0.239, 0.041, LINEN, CLOTH);
                a.hoop(p, X, 0.042, 0.007, WINE, CLOTH)
            }
        }
        408 => {
            a.board(Y * 0.018, 0.507, 0.174, 0.036, WALNUT);
            for i in [-1., 1.] {
                a.rod(
                    X * i * 0.156 + Y * 0.033,
                    X * i * 0.156 + Y * 0.149,
                    0.022,
                    BRASS,
                    METAL,
                )
            }
            a.lathe(
                Y * 0.157,
                X,
                &[
                    (-0.277, 0.064),
                    (-0.15, 0.062),
                    (-0.128, 0.048),
                    (0.067, 0.048),
                    (0.088, 0.033),
                    (0.264, 0.033),
                    (0.265, 0.041),
                    (0.278, 0.041),
                ],
                14,
                BRASS,
                METAL,
                true,
            );
            a.rod(
                v(-0.136, 0.157, 0.),
                v(0.076, 0.157, 0.),
                0.053,
                WALNUT,
                OAK,
            );
            a.rod(
                v(-0.281, 0.157, 0.),
                v(-0.276, 0.157, 0.),
                0.053,
                BLUE,
                METAL,
            );
        }
        409 => {
            for y in [0., 0.313] {
                a.band(Y * y, 0.096, 0.024, WALNUT, OAK)
            }
            for j in 0..3 {
                let p = circle(j, 3) * 0.085;
                a.rod(p + Y * 0.023, p + Y * 0.32, 0.009, BRASS, METAL)
            }
            a.vessel(
                O,
                &[
                    (0.024, 0.054),
                    (0.08, 0.068),
                    (0.163, 0.014),
                    (0.178, 0.014),
                    (0.248, 0.067),
                    (0.315, 0.054),
                ],
                v(0.428, 0.632, 0.682),
                METAL,
            );
            a.vessel(
                O,
                &[(0.024, 0.055), (0.078, 0.069), (0.119, 0.051)],
                CRUMB,
                CLOTH,
            );
        }
        410 => {
            a.vessel(
                O,
                &[(0., 0.13), (0.021, 0.13), (0.048, 0.04), (0.17, 0.022)],
                WALNUT,
                OAK,
            );
            let p = Y * 0.244;
            a.round(p, 0.152, BLUE, METAL);
            for i in 0..9 {
                let r = circle(i, 9);
                a.bead(
                    p + r * 0.14 + Y * ((i % 3) as f32 - 1.) * 0.036,
                    Y,
                    0.04,
                    0.018,
                    SAGE,
                    OAK,
                )
            }
            a.hoop(p, v(0.93, 0.37, 0.).normalize(), 0.168, 0.009, BRASS, METAL);
        }
        411 => {
            a.vessel(
                O,
                &[
                    (0., 0.09),
                    (0.015, 0.09),
                    (0.041, 0.03),
                    (0.114, 0.019),
                    (0.129, 0.067),
                    (0.142, 0.064),
                ],
                BRASS,
                METAL,
            );
            a.band(Y * 0.139, 0.036, 0.119, IVORY, CLOTH);
            a.rod(Y * 0.25, Y * 0.28, 0.003, IRON, METAL);
            a.bead(Y * 0.285, Y, 0.034, 0.013, v(2.2, 1.2, 0.29), 110.)
        }
        412 => {
            a.vessel(
                O,
                &[
                    (0., 0.059),
                    (0.07, 0.104),
                    (0.151, 0.082),
                    (0.202, 0.037),
                    (0.226, 0.056),
                    (0.225, 0.042),
                    (0.192, 0.033),
                ],
                BLUE,
                METAL,
            );
            a.hoop(Y * 0.139, Y, 0.087, 0.005, IVORY, METAL);
            for i in 0..6 {
                let d = circle(i, 6);
                let p = Y * (0.385 + i as f32 * 0.017) + d * 0.131;
                a.rod(Y * 0.195, p, 0.004, SAGE, CLOTH);
                leaf(a, Y * 0.256 + d * 0.037, d * 0.109 + Y * 0.076, SAGE);
                for j in 0..6 {
                    let u = circle(j, 6);
                    a.bead(
                        p + u * 0.026,
                        u,
                        0.024,
                        0.011,
                        if i % 2 == 0 { WINE } else { IVORY },
                        CLOTH,
                    )
                }
                a.round(p + Y * 0.006, 0.017, GOLD, METAL)
            }
        }
        413 => {
            basket(a, 0.191, 0.143);
            for i in 0..3 {
                let p = Y * 0.167 + circle(i, 3) * 0.09;
                a.round(p, 0.074, [BLUE, WINE, SEA][i], CLOTH);
                for n in -2..=2 {
                    a.hoop(
                        p + Y * n as f32 * 0.016,
                        Y,
                        0.072 - (n * n) as f32 * 0.0018,
                        0.004,
                        LINEN,
                        CLOTH,
                    )
                }
            }
            for i in [-1., 1.] {
                a.rod(Y * 0.099, Y * 0.274 + X * 0.044 * i, 0.005, TEAK, OAK)
            }
        }
        _ => unreachable!(),
    }
}
