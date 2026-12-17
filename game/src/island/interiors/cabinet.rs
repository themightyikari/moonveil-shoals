use super::{dishes::*, goods::fish, *};

pub(super) fn planks(a: &mut Art, y: f32, x: f32, z: f32, n: i32, dye: Vec3) {
    let d = z * 2. / n as f32;
    for j in 0..n {
        let c = dye * (1. - 0.049 * (j * 5 % 3) as f32);
        a.board(
            v(0., y - 0.037, (j as f32 + 0.5) * d - z),
            x * 2.,
            d - 0.002,
            0.074,
            c,
        )
    }
}
pub(super) fn legs(a: &mut Art, x: f32, z: f32, h: f32) {
    for i in [-1., 1.] {
        for j in [-1., 1.] {
            let p = v(x * i, 0., z * j);
            a.lathe(
                p,
                Y,
                &[
                    (0., 0.047),
                    (0.036, 0.051),
                    (0.051, 0.049),
                    (0.087, 0.034),
                    (0.11, 0.042),
                    (0.129, 0.036),
                    (0.145, 0.028),
                    (0.69 * h, 0.044),
                    (0.78 * h, 0.055),
                    (0.83 * h, 0.04),
                    (h, 0.047),
                ],
                9,
                WALNUT,
                OAK,
                true,
            );
            a.hoop(p + Y * 0.123, Y, 0.038, 0.005, HONEY, OAK);
        }
    }
}
pub(super) fn drawer(a: &mut Art, p: Vec3, w: f32, h: f32, c: Vec3) {
    a.slab(p, v(w, h, 0.037), c, OAK);
    a.slab(p + Z * 0.022, v(w - 0.046, h - 0.044, 0.014), c * 0.83, OAK);
    if h > 0.26 {
        for s in [-1., 1.] {
            let rail = p + v(0., s * (h * 0.5 - 0.039), 0.031);
            a.board(rail, w - 0.054, 0.012, 0.017, c * 1.26);
            let start = p + v(s * (w * 0.5 - 0.038), 0., 0.031);
            a.beam(
                start - Y * (h * 0.5 - 0.047),
                start + Y * (h * 0.5 - 0.047),
                0.017,
                0.012,
                c * 1.26,
            );
            if h > 0.6 {
                a.board(
                    p + v(0., s * h * 0.22, 0.031),
                    w - 0.09,
                    0.013,
                    0.044,
                    c * 1.18,
                );
            }
        }
    }
    a.rod(p + Z * 0.024, p + Z * 0.056, 0.015, IRON, METAL);
    a.round(p + Z * 0.053, 0.018, BRASS, METAL)
}
fn chest(a: &mut Art, d: Vec3, h: f32, columns: i32, rows: i32, color: Vec3) {
    let (x, z) = (d.x, d.z);
    let ht = h - 0.186;
    legs(a, x - 0.101, z - 0.106, h - 0.055);
    a.slab(
        Y * (ht * 0.5 + 0.13),
        v(2. * x - 0.164, ht, 2. * z - 0.206),
        WALNUT,
        OAK,
    );
    a.board(Y * 0.136, 2. * x - 0.09, 2. * z - 0.122, 0.069, TEAK);
    let (w, b) = (
        (x * 2. - 0.224) / columns as f32,
        (ht - 0.084) / rows as f32,
    );
    for i in 0..columns {
        for j in 0..rows {
            let p = v(
                (i as f32 + 0.5) * w - x + 0.112,
                (j as f32 + 0.5) * b + 0.18,
                z - 0.078,
            );
            drawer(
                a,
                p,
                w - 0.011,
                b - 0.011,
                color * (1. - 0.058 * ((i + j) % 2) as f32),
            )
        }
    }
    planks(a, h, x, z, 3, TEAK)
}
fn rail(a: &mut Art, x: f32, z: f32, h: f32, c: Vec3) {
    for i in [-1., 1.] {
        let p = v(i * x, 0., z);
        a.beam(p, p + Y * h, 0.086, 0.086, c)
    }
    a.board(v(0., h - 0.056, z), 2. * x + 0.097, 0.093, 0.101, c)
}
fn rack(a: &mut Art, d: Vec3, n: i32, books: bool) {
    for side in [-1., 1.] {
        rail(a, d.x - 0.054, (d.z - 0.072) * side, d.y, WALNUT)
    }
    let h = (d.y - 0.244) / n as f32;
    for j in 0..n {
        let y = 0.156 + h * j as f32;
        planks(a, y, d.x - 0.022, d.z - 0.015, 3, TEAK);
        if books {
            let mut x = -d.x + 0.156;
            for k in 0..12 {
                let w = 0.064 + ((k * 7 + j * 2) % 5) as f32 * 0.012;
                let h = h * (0.56 + ((k * 5 + j * 4) % 7) as f32 * 0.045);
                let tint = [WINE, WALNUT, BLUE, SAGE, TEAK, SEA][((k * 7 + j * 5) % 6) as usize];
                let p = v(x + w * 0.5, y + h * 0.5, 0.04);
                a.slab(p, v(w, h, 0.286), tint, CLOTH);
                for t in [-0.33, 0.18, 0.32] {
                    a.slab(
                        p + v(0., h * t, 0.145),
                        v(w * 0.88, 0.012, 0.009),
                        BRASS,
                        METAL,
                    )
                }
                x += w + 0.006
            }
        } else {
            for i in -1..=1 {
                loaf(a, v(0.461 * i as f32, y, (j % 2) as f32 * 0.109 - 0.061))
            }
        }
    }
}
fn cushion(a: &mut Art, p: Vec3, x: f32, z: f32, h: f32, col: Vec3) {
    a.slab(p, v(x * 2., h, z * 2.), col, CLOTH);
    for s in [-1., 1.] {
        let b = p + Z * s * z;
        a.rod(b - X * x, b + X * x, 0.012, LINEN, CLOTH);
        a.rod(
            p + X * s * x - Z * z,
            p + X * s * x + Z * z,
            0.012,
            LINEN,
            CLOTH,
        );
    }
}
pub(super) fn home(a: &mut Art, k: usize) {
    let d = spec(k).dims;
    let (x, h, z) = (d.x, d.y, d.z);
    match k {
        344 => {
            planks(a, h, x, z, 5, HONEY);
            for s in [-1., 1.] {
                let p = X * s * 0.764;
                for side in [-1., 1.] {
                    a.beam(
                        p + v(0., 0.028, side * 0.356),
                        p + v(0., 0.744, -side * 0.238),
                        0.113,
                        0.102,
                        WALNUT,
                    );
                }
                a.beam(
                    p - Z * 0.418 + Y * 0.705,
                    p + Z * 0.418 + Y * 0.705,
                    0.166,
                    0.086,
                    TEAK,
                );
                a.rod(
                    p - X * 0.08 + Y * 0.441,
                    p + X * 0.08 + Y * 0.441,
                    0.032,
                    IRON,
                    METAL,
                );
            }
            a.board(Y * 0.267, 1.907, 0.095, 0.125, TEAK);
            for s in [-1., 1.] {
                a.beam(
                    v(s * 0.872, 0.155, 0.),
                    v(s * 0.872, 0.358, 0.),
                    0.045,
                    0.038,
                    HONEY,
                )
            }
        }
        345 => chest(a, d, h, 3, 2, TEAK),
        346 => {
            legs(a, 0.309, 0.28, h - 0.097);
            planks(a, 0.227, 0.385, 0.335, 4, WALNUT);
            for i in 0..7 {
                a.slab(
                    v((i as f32 - 3.) * 0.122, h - 0.077, 0.),
                    v(0.121, 0.154, 0.748),
                    if i % 2 == 0 { HONEY } else { TEAK },
                    OAK,
                )
            }
            for s in [-1., 1.] {
                a.slab(v(0., 0.764, s * 0.377), v(0.857, 0.044, 0.011), IRON, METAL);
                for j in -2..=2 {
                    a.round(v(j as f32 * 0.188, 0.764, s * 0.379), 0.009, BRASS, METAL)
                }
            }
        }
        347 => {
            legs(a, 0.601, 0.194, 0.649);
            planks(a, 0.646, 0.723, 0.25, 3, WALNUT);
            for s in [-1., 1.] {
                a.beam(
                    v(0., 0.604, s * 0.228),
                    v(0., 0.91, s * 0.344),
                    1.612,
                    0.04,
                    TEAK,
                );
                a.beam(
                    v(0.707 * s, 0.61, 0.),
                    v(0.801 * s, 0.904, 0.),
                    0.654,
                    0.052,
                    HONEY,
                );
            }
            for j in -2..=2 {
                a.bead(
                    v(j as f32 * 0.267, 0.678, 0.),
                    Y,
                    0.084,
                    0.132,
                    IVORY,
                    CLOTH,
                )
            }
        }
        348 => {
            legs(a, 0.651, 0.286, 0.788);
            planks(a, 0.76, x, z, 4, TEAK);
            planks(a, 0.265, x - 0.05, z - 0.044, 4, HONEY);
            bowl(a, v(-0.136, 0.76, 0.032), 0.299, 0.18, IVORY, BLUE);
            a.chain(
                &[
                    v(0.186, 0.758, -0.27),
                    v(0.186, 1.031, -0.27),
                    v(-0.046, 1.031, -0.27),
                    v(-0.046, 0.975, -0.183),
                ],
                0.022,
                COPPER,
                METAL,
            );
            a.slab(v(0.512, 0.79, 0.067), v(0.285, 0.059, 0.398), SEA, CLOTH);
            a.slab(v(0.53, 0.837, 0.071), v(0.251, 0.038, 0.344), LINEN, CLOTH)
        }
        349 => {
            chest(a, d, 0.804, 2, 2, BLUE);
            for s in [-1., 1.] {
                a.slab(v(0.759 * s, 1.4, -0.108), v(0.063, 1.194, 0.479), BLUE, OAK)
            }
            a.slab(v(0., 1.382, -0.317), v(1.55, 1.19, 0.043), WALNUT, OAK);
            for y in [1.192, 1.588, 1.967] {
                a.board(v(0., y, -0.089), 1.615, 0.493, 0.039, TEAK)
            }
            for j in 0..4 {
                let x = (j as f32 - 1.5) * 0.345;
                bowl(a, v(x, 1.212, -0.063), 0.151, 0.125, PEWTER, BRASS);
                bottle(a, v(x, 0.804, -0.186), 0.279, 0.072, [BLUE, SAGE][j % 2]);
                a.rod(
                    v(x, 1.774, -0.205),
                    v(x, 1.774, -0.172),
                    0.157,
                    PEWTER,
                    METAL,
                );
                a.hoop(v(x, 1.774, -0.17), Z, 0.127, 0.009, BRASS, METAL);
            }
            a.board(v(0., 2.037, -0.077), 1.689, 0.556, 0.073, HONEY)
        }
        350 => chest(a, d, h, 5, 5, TEAK),
        351 => rack(a, d, 5, false),
        352 => {
            legs(a, 0.688, 0.308, 0.768);
            a.slab(Y * 0.489, v(1.532, 0.706, 0.83), IRON, METAL);
            a.slab(Y * 0.839, v(1.617, 0.069, 0.89), PEWTER * 0.5, METAL);
            for s in [-1., 1.] {
                let p = v(0.376 * s, 0.46, 0.43);
                a.slab(p, v(0.641, 0.449, 0.033), PEWTER * 0.546, METAL);
                a.slab(p + Z * 0.018, v(0.587, 0.399, 0.002), IRON, METAL);
                a.rod(
                    p + v(-0.186, 0.131, 0.019),
                    p + v(0.186, 0.131, 0.019),
                    0.009,
                    BRASS,
                    METAL,
                );
                for j in -3..=3 {
                    a.slab(
                        p + v(0.067 * j as f32, -0.064, 0.018),
                        v(0.035, 0.166, 0.004),
                        WALNUT * 0.4,
                        METAL,
                    );
                }
                a.band(v(0.363 * s, 0.873, 0.099), 0.262, 0.024, IRON, METAL);
                a.hoop(v(0.363 * s, 0.895, 0.099), Y, 0.222, 0.011, PEWTER, METAL)
            }
            a.rod(
                v(-0.491, 0.842, -0.297),
                v(-0.491, 1.379, -0.297),
                0.129,
                IRON,
                METAL,
            );
            a.hoop(v(-0.491, 1.349, -0.297), Y, 0.128, 0.018, COPPER, METAL)
        }
        353 => {
            rail(a, 0.719, 0., 1.865, WALNUT);
            for i in [-1., 1.] {
                a.beam(
                    v(0.719 * i, 0.045, 0.316),
                    v(0.719 * i, 0.045, -0.316),
                    0.143,
                    0.09,
                    TEAK,
                )
            }
            a.rod(
                v(-0.744, 1.646, 0.),
                v(0.744, 1.646, 0.),
                0.028,
                BRASS,
                METAL,
            );
            for j in -1..=1 {
                let p = X * 0.418 * j as f32 + Y * (1.112 - 0.108 * j as f32);
                a.hoop(X * p.x + Y * 1.632, Z, 0.055, 0.009, IRON, METAL);
                a.rod(p, p.with_y(1.592), 0.017, WALNUT, OAK);
                a.rod(p + Z * 0.091, p - Z * 0.067, 0.179, COPPER, METAL);
                a.rod(p + Z * 0.088, p + Z * 0.097, 0.142, IRON, METAL);
                a.hoop(p + Z * 0.089, Z, 0.181, 0.01, BRASS, METAL)
            }
        }
        354 | 356 => {
            legs(a, x - 0.072, z - 0.093, 0.447);
            planks(a, 0.459, x, z, 4, TEAK);
            let count = if k == 354 { 5 } else { 11 };
            for i in 0..count {
                let p =
                    X * ((x - 0.086) * (2. * i as f32 / (count - 1) as f32 - 1.)) - Z * (z - 0.039);
                a.rod(p + Y * 0.409, p + Y * (h - 0.05), 0.023, WALNUT, OAK);
                a.bead(p + Y * 0.832, Y, 0.112, 0.039, TEAK, OAK)
            }
            a.board(v(0., h - 0.048, 0.042 - z), 2. * x, 0.084, 0.096, TEAK);
            if k == 356 {
                cushion(a, Y * 0.523, 0.877, 0.344, 0.127, BLUE);
                for s in [-1., 1.] {
                    a.rod(
                        v(0.928 * s, 0.424, 0.301),
                        v(0.928 * s, 0.747, 0.301),
                        0.038,
                        WALNUT,
                        OAK,
                    );
                    a.beam(
                        v(0.928 * s, 0.748, 0.349),
                        v(0.928 * s, 0.748, -0.353),
                        0.106,
                        0.063,
                        TEAK,
                    )
                }
            }
        }
        355 => {
            legs(a, 0.214, 0.21, 0.435);
            planks(a, 0.441, 0.318, 0.301, 3, TEAK);
            for i in -8..=8 {
                a.slab(
                    v(0.036 * i as f32, 0.47, 0.),
                    v(0.035, 0.06, 0.598),
                    if i % 2 == 0 { ROPE } else { LINEN },
                    CLOTH,
                )
            }
        }
        357 => {
            planks(a, 0.395, 0.792, 1.095, 7, WALNUT);
            for side in [-1., 1.] {
                for j in [-1., 1.] {
                    let p = v(0.749 * side, 0., 1.025 * j);
                    a.beam(p, p + Y * 2.079, 0.119, 0.12, WALNUT);
                    a.vessel(
                        p + Y * 2.073,
                        &[
                            (0., 0.082),
                            (0.038, 0.085),
                            (0.049, 0.041),
                            (0.084, 0.058),
                            (0.121, 0.019),
                        ],
                        BRASS,
                        METAL,
                    );
                    a.hoop(p + Y * 0.966, Y, 0.079, 0.013, BRASS, METAL);
                    // Pleats draw into the tie at mid-height and spread along the canopy rail.
                    let fold = |n: usize, y: f32, length: f32| {
                        let t = n as f32 / 16.;
                        let drape = 0.029 * (t * TAU * 4.).cos();
                        v((0.792 + drape) * side, y, (0.996 - length * t) * j)
                    };
                    for n in 0..16 {
                        let c = if n == 15 {
                            HONEY
                        } else {
                            BLUE * (0.94 + 0.04 * (n % 4) as f32)
                        };
                        for ((bottom, b), (top, t)) in [
                            ((0.42, 0.303), (0.966, 0.115)),
                            ((0.966, 0.115), (1.963, 0.71)),
                        ] {
                            a.sheet(
                                [
                                    fold(n, bottom, b),
                                    fold(n + 1, bottom, b),
                                    fold(n + 1, top, t),
                                    fold(n, top, t),
                                ],
                                c,
                                CLOTH,
                            );
                        }
                    }
                    a.rod(
                        v(0.83 * side, 0.966, 1.021 * j),
                        v(0.83 * side, 0.966, 0.873 * j),
                        0.009,
                        BRASS,
                        METAL,
                    );
                }
                a.beam(
                    v(0.749 * side, 2., -1.059),
                    v(0.749 * side, 2., 1.059),
                    0.086,
                    0.147,
                    TEAK,
                );
                a.board(v(0., 1.996, side * 1.025), 1.613, 0.079, 0.149, TEAK);
                a.board(
                    v(0., if side < 0. { 0.812 } else { 0.491 }, side * 1.025),
                    1.431,
                    0.083,
                    0.269,
                    WALNUT,
                );
                cushion(
                    a,
                    v(side * 0.328, 0.691, -0.647),
                    0.305,
                    0.193,
                    0.163,
                    IVORY,
                );
            }
            cushion(a, Y * 0.502, 0.681, 0.953, 0.212, LINEN);
            cushion(a, v(0., 0.621, 0.262), 0.696, 0.709, 0.065, BLUE);
            for z in [-0.335, 0.678, 0.761] {
                a.slab(v(0., 0.658, z), v(1.396, 0.015, 0.039), IVORY, CLOTH)
            }
        }
        358 => {
            for s in [-1., 1.] {
                a.chain(
                    &[
                        v(s * 0.481, 0.117, -0.366),
                        v(s * 0.481, 0.03, -0.149),
                        v(s * 0.481, 0.03, 0.149),
                        v(s * 0.481, 0.117, 0.366),
                    ],
                    0.03,
                    WALNUT,
                    OAK,
                );
                a.beam(
                    v(s * 0.481, 0.033, 0.),
                    v(s * 0.481, 0.374, 0.),
                    0.069,
                    0.078,
                    TEAK,
                );
                a.slab(v(0.547 * s, 0.568, 0.), v(0.072, 0.424, 0.562), TEAK, OAK);
                a.board(v(0., 0.661, s * 0.284), 1.117, 0.051, 0.066, TEAK);
                for j in -5..=5 {
                    let p = v(j as f32 * 0.087, 0.345, s * 0.282);
                    a.rod(p, p + Y * 0.316, 0.016, HONEY, OAK)
                }
            }
            planks(a, 0.371, 0.587, 0.28, 3, WALNUT);
            cushion(a, Y * 0.43, 0.51, 0.261, 0.117, SEA)
        }
        359 => chest(a, d, h, 1, 2, BLUE),
        360 => chest(a, d, h, 2, 1, SEA),
        361 => {
            chest(a, d, h, 1, 1, WALNUT);
            for s in [-1., 1.] {
                a.slab(
                    v(s * 0.484, 0.36, 0.312),
                    v(0.059, 0.46, 0.023),
                    IRON,
                    METAL,
                );
                a.slab(v(s * 0.484, 0.58, 0.), v(0.061, 0.044, 0.649), IRON, METAL)
            }
        }
        362 => {
            legs(a, 0.806, 0.285, 0.784);
            planks(a, 0.8, 0.9, 0.38, 3, TEAK);
            a.slab(v(0., 0.648, 0.), v(1.593, 0.168, 0.597), WALNUT, OAK);
            for i in -1..=1 {
                drawer(a, v(i as f32 * 0.496, 0.643, 0.308), 0.48, 0.148, TEAK)
            }
        }
        363 => {
            chest(a, d, 0.801, 2, 2, SEA);
            let p = v(0., 1.272, -0.248);
            a.rod(p - Z * 0.044, p + Z * 0.026, 0.411, PEWTER, METAL);
            a.hoop(p + Z * 0.031, Z, 0.411, 0.037, HONEY, OAK);
            for i in [-1., 1.] {
                a.rod(
                    v(i * 0.432, 0.744, -0.248),
                    v(i * 0.432, 1.332, -0.248),
                    0.036,
                    WALNUT,
                    OAK,
                );
            }
            bottle(a, v(0.436, 0.801, 0.013), 0.173, 0.053, BLUE);
            bottle(a, v(-0.46, 0.801, 0.009), 0.229, 0.056, WINE)
        }
        _ => unreachable!(),
    }
}
pub(super) fn shop(a: &mut Art, k: usize) {
    match k {
        414 => {
            for s in [-1., 1.] {
                rail(
                    a,
                    1.074,
                    s * 0.524,
                    if s > 0. { 1.966 } else { 2.261 },
                    WALNUT,
                )
            }
            let point = |x: f32, z: f32| v(x, 2.148 - z * 0.268, z);
            for i in 0..12 {
                let n = i as f32 * 0.21 - 1.26;
                let c = if i % 2 == 0 { WINE } else { LINEN };
                a.sheet(
                    [
                        point(n, -0.682),
                        point(n, 0.712),
                        point(n + 0.21, 0.712),
                        point(n + 0.21, -0.682),
                    ],
                    c,
                    CLOTH,
                );
                a.slab(v(n + 0.105, 1.884, 0.709), v(0.209, 0.148, 0.014), c, CLOTH);
                a.bead(v(n + 0.105, 1.812, 0.709), X, 0.105, 0.036, c, CLOTH)
            }
            planks(a, 0.879, 1.107, 0.598, 4, TEAK);
            for i in -4..=4 {
                a.slab(
                    v(i as f32 * 0.227, 0.449, 0.468),
                    v(0.22, 0.861, 0.054),
                    TEAK * (1. - 0.087 * ((i + 4) % 3) as f32),
                    OAK,
                )
            }
            for i in -3_i32..=3 {
                let p = v(i as f32 * 0.261, 0.879, 0.);
                bottle(
                    a,
                    p - Z * 0.193,
                    0.321,
                    0.074,
                    [SAGE, BLUE, WINE][((i + 3) % 3) as usize],
                );
                bowl(a, p + Z * 0.16, 0.122, 0.112, SEA, IVORY);
                a.round(
                    p + Z * 0.16 + Y * 0.122,
                    0.07,
                    if i % 2 == 0 { WINE } else { HONEY },
                    CLOTH,
                )
            }
        }
        415 => {
            chest(a, spec(k).dims, 1.09, 5, 1, WALNUT);
            a.rod(
                v(-1.213, 0.225, 0.384),
                v(1.213, 0.225, 0.384),
                0.024,
                BRASS,
                METAL,
            );
        }
        416 => {
            for i in [-1., 1.] {
                let x = X * i * 0.309;
                for s in [-1., 1.] {
                    a.beam(
                        x + v(0., 0.0398, s * 0.336),
                        x + v(0., 0.365, -s * 0.274),
                        0.096,
                        0.091,
                        TEAK,
                    )
                }
            }
            let p = Y * 0.69;
            a.lathe(
                p,
                X,
                &[
                    (-0.494, 0.337),
                    (-0.271, 0.383),
                    (0., 0.408),
                    (0.271, 0.383),
                    (0.494, 0.337),
                ],
                22,
                TEAK,
                OAK,
                true,
            );
            for x in [-0.451_f32, -0.212, 0.212, 0.451] {
                a.hoop(
                    p + X * x,
                    X,
                    if x.abs() < 0.3 { 0.391 } else { 0.348 },
                    0.019,
                    IRON,
                    METAL,
                )
            }
            a.rod(
                p + v(0., -0.156, 0.347),
                p + v(0., -0.156, 0.496),
                0.026,
                BRASS,
                METAL,
            );
            a.rod(
                p + v(0., -0.156, 0.493),
                p + v(0., -0.211, 0.493),
                0.024,
                COPPER,
                METAL,
            )
        }
        417 => {
            legs(a, 0.736, 0.343, 0.857);
            tray(a, Y * 0.847, 1.709, 0.903);
            for i in -1..=1 {
                for j in [-1., 1.] {
                    fish(a, v(j * 0.388 + 0.041, 0.947, i as f32 * 0.261))
                }
            }
        }
        418 => {
            a.board(Y * 0.023, 0.441, 0.279, 0.046, WALNUT);
            a.vessel(
                Y * 0.046,
                &[
                    (0., 0.089),
                    (0.048, 0.06),
                    (0.072, 0.028),
                    (0.552, 0.018),
                    (0.593, 0.039),
                    (0.649, 0.012),
                ],
                BRASS,
                METAL,
            );
            a.beam(
                v(-0.408, 0.567, 0.),
                v(0.408, 0.658, 0.),
                0.044,
                0.027,
                TEAK,
            );
            a.rod(
                v(0., 0.613, -0.047),
                v(0., 0.613, 0.047),
                0.027,
                IRON,
                METAL,
            );
            for s in [-1., 1.] {
                let p = v(s * 0.375, 0.176 + 0.041 * s, 0.);
                bowl(a, p, 0.136, 0.051, COPPER, BRASS);
                for i in 0..3 {
                    a.rod(
                        p + Y * 0.051 + circle(i, 3) * 0.135,
                        p + Y * 0.432,
                        0.004,
                        IRON,
                        METAL,
                    )
                }
            }
        }
        419 => rack(a, spec(k).dims, 4, true),
        _ => unreachable!(),
    }
}
