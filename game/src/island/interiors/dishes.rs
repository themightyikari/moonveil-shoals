use super::*;

pub(super) fn plate(a: &mut Art, p: Vec3, r: f32, trim: Vec3) {
    a.vessel(
        p,
        &[
            (0., r * 0.59),
            (0.008, r * 0.61),
            (0.025, r * 0.84),
            (0.037, r),
            (0.044, r),
            (0.04, r * 0.92),
            (0.021, r * 0.74),
        ],
        IVORY,
        METAL,
    );
    a.hoop(p + Y * 0.042, Y, r * 0.96, 0.003, trim, METAL);
    a.hoop(p + Y * 0.026, Y, r * 0.775, 0.002, trim, METAL)
}
pub(super) fn bowl(a: &mut Art, p: Vec3, r: f32, h: f32, body: Vec3, trim: Vec3) {
    a.vessel(
        p,
        &[
            (0., r * 0.38),
            (0.09 * h, r * 0.4),
            (0.24 * h, r * 0.67),
            (0.48 * h, 0.86 * r),
            (h * 0.88, r),
            (h, 0.99 * r),
            (0.99 * h, 0.92 * r),
            (0.56 * h, r * 0.81),
            (0.25 * h, r * 0.53),
        ],
        body,
        METAL,
    );
    a.hoop(p + Y * (h * 0.875), Y, r, 0.004, trim, METAL);
}
pub(super) fn cup(a: &mut Art, p: Vec3, body: Vec3) {
    a.vessel(
        p,
        &[
            (0., 0.039),
            (0.012, 0.045),
            (0.058, 0.065),
            (0.104, 0.064),
            (0.113, 0.068),
            (0.113, 0.061),
            (0.029, 0.048),
        ],
        body,
        METAL,
    );
    a.hoop(p + Y * 0.104, Y, 0.065, 0.003, BRASS, METAL);
    a.hoop(p + v(0.078, 0.062, 0.), Z, 0.03, 0.008, body, METAL);
    a.band(p + Y * 0.089, 0.059, 0.003, WALNUT * 0.5, METAL);
}
fn pourer(a: &mut Art, p: Vec3, tea: bool) {
    let c = if tea { IVORY } else { BLUE };
    if tea {
        a.vessel(
            p,
            &[
                (0., 0.072),
                (0.055, 0.123),
                (0.105, 0.128),
                (0.166, 0.096),
                (0.18, 0.071),
            ],
            c,
            METAL,
        );
        a.vessel(
            p + Y * 0.181,
            &[
                (0., 0.083),
                (0.017, 0.077),
                (0.029, 0.025),
                (0.04, 0.012),
                (0.049, 0.021),
                (0.056, 0.009),
            ],
            BLUE,
            METAL,
        );
        a.hoop(p + Y * 0.139, Y, 0.114, 0.005, BLUE, METAL);
        a.lathe(
            p + v(-0.076, 0.071, 0.),
            v(-0.75, 0.66, 0.).normalize(),
            &[
                (0., 0.042),
                (0.045, 0.036),
                (0.147, 0.018),
                (0.168, 0.023),
                (0.168, 0.016),
                (0.15, 0.014),
            ],
            12,
            c,
            METAL,
            true,
        );
        a.hoop(p + v(0.127, 0.109, 0.), Z, 0.06, 0.011, c, METAL);
    } else {
        a.vessel(
            p,
            &[
                (0., 0.075),
                (0.025, 0.081),
                (0.113, 0.12),
                (0.17, 0.112),
                (0.227, 0.073),
                (0.29, 0.078),
                (0.31, 0.105),
                (0.311, 0.092),
                (0.29, 0.065),
                (0.228, 0.061),
            ],
            c,
            METAL,
        );
        a.hoop(p + v(0.107, 0.188, 0.), Z, 0.076, 0.013, c, METAL);
        for y in [0.105, 0.119] {
            a.hoop(p + Y * y, Y, 0.119, 0.003, IVORY, METAL)
        }
        a.hoop(p + Y * 0.308, Y, 0.104, 0.004, BRASS, METAL);
        a.bead(p + v(-0.1, 0.304, 0.), X, 0.036, 0.013, c, METAL);
    }
}
pub(super) fn bottle(a: &mut Art, p: Vec3, h: f32, r: f32, col: Vec3) {
    a.vessel(
        p,
        &[
            (0., r * 0.93),
            (0.039 * h, r),
            (0.605 * h, r),
            (0.674 * h, r * 0.89),
            (0.74 * h, r * 0.423),
            (0.83 * h, r * 0.341),
            (0.903 * h, r * 0.338),
            (0.915 * h, r * 0.427),
            (0.95 * h, r * 0.426),
        ],
        col,
        METAL,
    );
    a.band(p + Y * h * 0.24, r * 1.008, h * 0.235, LINEN, CLOTH);
    a.band(p + Y * h * 0.258, r * 1.018, h * 0.016, WINE, CLOTH);
    a.band(p + Y * h * 0.934, r * 0.31, h * 0.066, HONEY, OAK);
    a.bead(p + v(0., h * 0.37, r), Z, 0.004, r * 0.32, WINE, METAL);
}
pub(super) fn tray(a: &mut Art, p: Vec3, w: f32, d: f32) {
    a.board(p + Y * 0.015, w, d, 0.03, TEAK);
    for s in [-1., 1.] {
        a.board(
            p + v(0., 0.039, (d * 0.5 - 0.009) * s),
            w,
            0.018,
            0.023,
            HONEY,
        );
        a.slab(
            p + v((w * 0.5 - 0.009) * s, 0.039, 0.),
            v(0.018, 0.023, d - 0.036),
            HONEY,
            OAK,
        )
    }
}
fn spoon(a: &mut Art, p: Vec3) {
    a.bead(p + Z * 0.051, Z, 0.089, 0.011, TEAK, OAK);
    a.rod(p - Z * 0.035, p - Z * 0.08, 0.007, PEWTER, METAL);
    a.bead(p - Z * 0.089, Z, 0.044, 0.024, PEWTER, METAL);
}
fn fork(a: &mut Art, p: Vec3) {
    a.bead(p + Z * 0.067, Z, 0.074, 0.013, TEAK, OAK);
    a.rod(p, p - Z * 0.085, 0.007, PEWTER, METAL);
    a.slab(p - Z * 0.085, v(0.041, 0.009, 0.011), PEWTER, METAL);
    for n in -1..=1 {
        let q = p + X * n as f32 * 0.016;
        a.rod(q - Z * 0.085, q - Z * 0.131, 0.004, PEWTER, METAL)
    }
}
fn knife(a: &mut Art, p: Vec3) {
    a.rod(p + Z * 0.136, p + Z * 0.008, 0.014, WALNUT, OAK);
    a.slab(
        p - Z * 0.061 + X * 0.007,
        v(0.028, 0.005, 0.157),
        PEWTER,
        METAL,
    );
    for z in [0.037, 0.109] {
        a.rod(p + Z * z, p + Z * z + Y * 0.016, 0.003, BRASS, METAL)
    }
}
pub(super) fn loaf(a: &mut Art, p: Vec3) {
    a.bead(p + Y * 0.056, X, 0.201, 0.06, v(0.757, 0.37, 0.104), CLOTH);
    for i in -2..=2 {
        let z = p + v(i as f32 * 0.058, 0.111 - (i * i) as f32 * 0.0035, 0.);
        a.bead(z, v(0.33, 0., 1.).normalize(), 0.035, 0.005, LINEN, CLOTH)
    }
}
pub(super) fn make(a: &mut Art, k: usize) {
    match k {
        364 => {
            plate(a, O, 0.174, BLUE);
            for i in 0..24 {
                let r = circle(i, 24);
                a.bead(r * 0.151 + Y * 0.035, r, 0.01, 0.004, BLUE, METAL);
            }
        }
        365 => {
            for i in 0..3 {
                bowl(
                    a,
                    Y * i as f32 * 0.035,
                    0.166 - 0.007 * i as f32,
                    0.113,
                    [SEA, IVORY, BLUE][i],
                    BRASS,
                )
            }
        }
        366 => cup(a, O, IVORY),
        367 => {
            a.vessel(
                O,
                &[
                    (0., 0.079),
                    (0.033, 0.076),
                    (0.152, 0.067),
                    (0.193, 0.074),
                    (0.194, 0.065),
                    (0.034, 0.064),
                ],
                HONEY,
                OAK,
            );
            for (h, r) in [(0.012, 0.08), (0.17, 0.074)] {
                a.lathe(Y * h, Y, &[(0., r), (0.016, r)], 20, PEWTER, METAL, false)
            }
            a.chain(
                &[
                    v(0.06, 0.169, 0.),
                    v(0.117, 0.155, 0.),
                    v(0.117, 0.048, 0.),
                    v(0.065, 0.033, 0.),
                ],
                0.013,
                IRON,
                METAL,
            )
        }
        368 => pourer(a, O, false),
        369 => {
            tray(a, O, 0.357, 0.18);
            for i in [-1., 1.] {
                bottle(
                    a,
                    v(0.08 * i, 0.03, 0.),
                    0.184,
                    0.052,
                    if i < 0. { SAGE } else { WINE },
                )
            }
        }
        370 => {
            a.vessel(
                O,
                &[
                    (0., 0.068),
                    (0.009, 0.064),
                    (0.021, 0.02),
                    (0.082, 0.011),
                    (0.099, 0.022),
                    (0.118, 0.02),
                    (0.136, 0.047),
                    (0.19, 0.071),
                    (0.22, 0.07),
                    (0.22, 0.065),
                    (0.17, 0.059),
                    (0.135, 0.031),
                ],
                PEWTER,
                METAL,
            );
            for (y, r) in [(0.093, 0.021), (0.213, 0.07)] {
                a.hoop(Y * y, Y, r, 0.004, BRASS, METAL)
            }
        }
        371 => {
            a.slab(Y * 0.008, v(0.267, 0.016, 0.317), BLUE, CLOTH);
            knife(a, v(-0.076, 0.03, 0.));
            fork(a, Y * 0.031);
            spoon(a, v(0.076, 0.036, 0.));
        }
        372 => {
            a.slab(Y * 0.006, v(0.68, 0.012, 0.43), SEA, CLOTH);
            plate(a, v(-0.024, 0.012, 0.005), 0.177, BRASS);
            fork(a, v(-0.259, 0.027, 0.));
            knife(a, v(0.204, 0.027, 0.059));
            cup(a, v(0.221, 0.012, -0.127), IVORY);
        }
        373 => {
            tray(a, O, 0.767, 0.48);
            pourer(a, v(-0.115, 0.03, 0.), true);
            for s in [-1., 1.] {
                cup(a, v(0.224, 0.03, s * 0.108), BLUE)
            }
        }
        374 => {
            a.vessel(
                O,
                &[
                    (0., 0.103),
                    (0.031, 0.134),
                    (0.126, 0.149),
                    (0.196, 0.111),
                    (0.211, 0.077),
                ],
                COPPER,
                METAL,
            );
            a.hoop(Y * 0.139, Y, 0.144, 0.006, BRASS, METAL);
            a.band(Y * 0.21, 0.08, 0.019, IRON, METAL);
            a.round(Y * 0.24, 0.021, BRASS, METAL);
            a.chain(
                &[
                    v(-0.105, 0.181, 0.),
                    v(-0.114, 0.301, 0.),
                    v(-0.072, 0.338, 0.),
                    v(0.072, 0.338, 0.),
                    v(0.114, 0.301, 0.),
                    v(0.105, 0.181, 0.),
                ],
                0.01,
                IRON,
                METAL,
            );
            a.rod(v(-0.075, 0.338, 0.), v(0.075, 0.338, 0.), 0.02, TEAK, OAK);
            a.lathe(
                v(0.115, 0.071, 0.),
                v(0.707, 0.707, 0.).normalize(),
                &[
                    (0., 0.055),
                    (0.061, 0.043),
                    (0.167, 0.026),
                    (0.176, 0.032),
                    (0.176, 0.022),
                    (0.153, 0.021),
                ],
                12,
                COPPER,
                METAL,
                true,
            )
        }
        375 => {
            a.vessel(
                -X * 0.149,
                &[(0., 0.146), (0.056, 0.177), (0.059, 0.17), (0.009, 0.143)],
                IRON,
                METAL,
            );
            a.rod(v(-0.004, 0.03, 0.), v(0.312, 0.079, 0.), 0.018, IRON, METAL);
            a.hoop(v(0.32, 0.079, 0.), Y, 0.016, 0.005, PEWTER, METAL)
        }
        376 => {
            a.vessel(
                O,
                &[(0., 0.133), (0.046, 0.163), (0.191, 0.17), (0.208, 0.178)],
                SEA,
                METAL,
            );
            for s in [-1., 1.] {
                a.hoop(v(s * 0.193, 0.163, 0.), Y, 0.056, 0.012, IRON, METAL)
            }
            a.vessel(
                Y * 0.21,
                &[(0., 0.18), (0.017, 0.179), (0.046, 0.121), (0.053, 0.042)],
                SEA,
                METAL,
            );
            a.round(Y * 0.28, 0.026, BRASS, METAL);
            a.hoop(Y * 0.224, Y, 0.176, 0.005, BRASS, METAL)
        }
        377 => {
            bowl(a, O, 0.121, 0.131, PEWTER * 0.76, IRON);
            a.rod(v(-0.028, 0.051, 0.), v(0.126, 0.213, 0.), 0.028, TEAK, OAK);
            a.round(v(0.126, 0.213, 0.), 0.036, HONEY, OAK);
        }
        378 => {
            a.board(Y * 0.022, 0.634, 0.37, 0.044, HONEY);
            a.slab(v(-0.08, 0.056, 0.), v(0.289, 0.022, 0.108), PEWTER, METAL);
            a.rod(v(0.048, 0.065, 0.), v(0.277, 0.065, 0.), 0.026, WALNUT, OAK);
            for i in 0..3 {
                a.round(v(0.097 + 0.067 * i as f32, 0.091, 0.), 0.005, BRASS, METAL)
            }
        }
        379 => {
            a.rod(v(-0.33, 0.048, 0.), v(0.33, 0.048, 0.), 0.024, WALNUT, OAK);
            a.rod(v(-0.203, 0.048, 0.), v(0.203, 0.048, 0.), 0.048, HONEY, OAK)
        }
        380 => {
            a.vessel(
                O,
                &[
                    (0., 0.082),
                    (0.016, 0.09),
                    (0.177, 0.083),
                    (0.19, 0.09),
                    (0.19, 0.078),
                    (0.14, 0.076),
                ],
                CLAY,
                STONE,
            );
            for i in 0..4 {
                let dir = circle(i, 4);
                let tip = Y * (0.363 - i as f32 * 0.02) + dir * 0.106;
                a.rod(Y * 0.11 + dir * 0.01, tip, 0.012, HONEY, OAK);
                a.bead(
                    tip,
                    Y,
                    0.042,
                    0.026,
                    if i == 2 { PEWTER } else { TEAK },
                    if i == 2 { METAL } else { OAK },
                )
            }
        }
        381 => {
            a.vessel(
                O,
                &[
                    (0., 0.162),
                    (0.068, 0.202),
                    (0.078, 0.206),
                    (0.078, 0.192),
                    (0.01, 0.154),
                ],
                PEWTER,
                METAL,
            );
            for i in 0..20 {
                let r = circle(i, 20);
                a.rod(
                    r * 0.16 + Y * 0.005,
                    r * 0.2 + Y * 0.073,
                    0.007,
                    PEWTER,
                    METAL,
                )
            }
        }
        382 => {
            tray(a, O, 0.562, 0.22);
            for i in 0..3 {
                let p = v((i as f32 - 1.) * 0.16, 0.03, 0.);
                a.vessel(
                    p,
                    &[(0., 0.056), (0.019, 0.07), (0.114, 0.063), (0.133, 0.046)],
                    [WINE, BLUE, SEA][i],
                    METAL,
                );
                a.band(p + Y * 0.134, 0.057, 0.023, TEAK, OAK);
                a.round(p + Y * 0.163, 0.015, BRASS, METAL);
            }
        }
        383 => {
            a.vessel(
                O,
                &[(0., 0.173), (0.451, 0.122), (0.473, 0.143), (0.49, 0.142)],
                TEAK,
                OAK,
            );
            for (h, r) in [(0.041, 0.171), (0.39, 0.132)] {
                a.hoop(Y * h, Y, r, 0.008, IRON, METAL)
            }
            a.rod(Y * 0.491, Y * 0.706, 0.019, HONEY, OAK);
            a.rod(
                v(-0.091, 0.704, 0.),
                v(0.091, 0.704, 0.),
                0.024,
                WALNUT,
                OAK,
            )
        }
        _ => unreachable!(),
    }
}
