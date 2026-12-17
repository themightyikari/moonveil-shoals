//! Storage. Raised free-standing backboards let wall hangings work on a beach
//! as well as on a built floor. Quantities change the visible contents.
use super::*;
fn satchel(a: &mut Art, p: Vec3, col: Vec3) {
    a.vessel(
        p,
        &[
            (0., 0.062),
            (0.03, 0.109),
            (0.116, 0.134),
            (0.19, 0.12),
            (0.25, 0.072),
            (0.287, 0.049),
            (0.329, 0.089),
            (0.334, 0.08),
            (0.307, 0.043),
        ],
        col,
        CORD,
    );
    a.hoop(p + Y * 0.271, Y, 0.066, 0.012, FLAX, CORD);
    if a.fine {
        for s in [-1., 1.] {
            let f = p + v(0.051 * s, 0.155, 0.112);
            a.cable(p + v(0.019 * s, 0.27, 0.069), f, 0.008);
            a.bead(f, Y, 0.022, 0.016, COPPER, METAL);
        }
    }
}
// Alternating horizontal passes and upright ribs. A return along the
// inside gives the rim thickness and a dark cavity for actual supplies.
pub(super) fn basket(a: &mut Art, p: Vec3, h: f32, r: f32, col: Vec3) {
    let pts = [
        (0., r * 0.74),
        (h * 0.08, r * 0.81),
        (h * 0.36, r * 0.97),
        (h * 0.74, r),
        (h, r * 0.9),
        (h, r * 0.816),
        (h * 0.58, r * 0.92),
        (h * 0.15, r * 0.721),
    ];
    a.vessel(p, &pts, col * 0.81, CORD);
    for t in [0.04, 0.94, 1.] {
        a.hoop(
            p + Y * (h * t),
            Y,
            r * if t < 0.5 { 0.757 } else { 0.88 },
            r * 0.053,
            FLAX,
            CORD,
        );
    }
    if a.fine {
        let rings = 16;
        let sides = 24;
        // Small over-under sinusoid, with all strips tapering into the rim.
        for row in 0..rings {
            let t = (row as f32 + 0.5) / rings as f32;
            let sample = |z: f32| {
                let j = pts[..5]
                    .windows(2)
                    .find(|q| q[1].0 >= z * h)
                    .unwrap_or(&pts[3..5]);
                let r0 = j[0].1;
                let r1 = j[1].1;
                r0 + (r1 - r0) * ((z * h - j[0].0) / (j[1].0 - j[0].0))
            };
            let dye = if row == 3 || row == 11 || row == 13 {
                INDIGO
            } else {
                col * (0.92 + 0.16 * seed(row as f32))
            };
            for i in 0..sides {
                let pos = |j: i32, q: f32| {
                    let u = t + q / rings as f32;
                    let h0 = if (j + row) % 2 == 0 { 0.017 } else { 0.049 };
                    p + ray(j as f32 * TAU / sides as f32) * (sample(u) + r * h0) + Y * h * u
                };
                a.face(
                    [
                        pos(i, -0.445),
                        pos(i, 0.445),
                        pos(i + 1, 0.445),
                        pos(i + 1, -0.445),
                    ],
                    dye,
                    CORD,
                );
            }
        }
    }
}
fn store_box(a: &mut Art, wide: bool) {
    let x = if wide { 0.613 } else { 0.474 };
    let z = if wide { 0.37 } else { 0.34 };
    let y = if wide { 0.61 } else { 0.699 };
    for i in 0..5 {
        let yy = y * (i as f32 + 0.5) / 5.;
        for s in [-1., 1.] {
            a.board(
                v(0., yy, s * z),
                2. * x,
                0.059,
                y * 0.197,
                TIMBER * (0.79 + 0.31 * seed(i as f32)),
            );
            a.beam(
                v(s * x, yy, -z),
                v(s * x, yy, z),
                0.059,
                y * 0.197,
                BARK * 1.28,
            );
        }
    }
    a.board(Y * 0.046, 2. * x, 2. * z, 0.081, BARK);
    for s in [-1., 1.] {
        for t in [-1., 1.] {
            let foot = v(s * x, 0., t * z);
            a.beam(foot - Y * 0.045, foot + Y * y, 0.083, 0.083, BARK);
        }
        if wide {
            // Two arched cedar lids and darkened metal straps.
            for i in 0..8 {
                let pos = |j: i32| {
                    let t = j as f32 / 4. - 1.;
                    v(s * x * 0.5, y + 0.135 * (1. - t * t), t * z)
                };
                let start = pos(i);
                let end = pos(i + 1);
                let c = (start + end) * 0.5;
                a.beam(
                    start,
                    end,
                    x - 0.016,
                    0.047,
                    TIMBER * (0.94 + 0.15 * seed(i as f32)),
                );
                for k in [-1., 1.] {
                    let q = X * ((x * 0.5 - 0.077) * k) + Y * 0.025;
                    a.beam(start + q, end + q, 0.052, 0.013, IRON);
                }
                if i == 0 || i == 7 {
                    a.board(c.with_y(y - 0.024), x - 0.016, 0.093, 0.092, TIMBER);
                }
            }
            for xx in [s * (x - 0.072), s * 0.072] {
                for t in [-1., 1.] {
                    let q = v(xx, 0., t * (z + 0.04));
                    a.beam(q, q + Y * (y + 0.026), 0.018, 0.06, IRON);
                    if t > 0. {
                        a.pegs(q + Y * 0.077, q + Y * (y - 0.06))
                    }
                }
            }
            let clasp = v(s * x * 0.5, y - 0.082, z + 0.062);
            a.board(clasp, 0.14, 0.061, 0.21, COPPER);
            a.hoop(clasp + v(0., -0.047, 0.054), Z, 0.057, 0.012, IRON, METAL);
        } else {
            for j in 0..5 {
                a.board(
                    v(0., y, (j as f32 - 2.) * z * 0.4),
                    x * 2.,
                    z * 0.394,
                    0.045,
                    TIMBER * 1.17,
                )
            }
            let q = Z * s * (z + 0.04);
            for h in [0.062, y - 0.064] {
                a.board(q + Y * h, 2. * x + 0.103, 0.057, 0.111, CANE);
                a.pegs(q + v(-x + 0.024, h, 0.024), q + v(x - 0.024, h, 0.024));
            }
            a.beam(
                q + v(-x, 0.098, 0.),
                q + v(x, y - 0.109, 0.),
                0.067,
                0.11,
                CANE,
            );
        }
    }
}
pub(super) fn make(a: &mut Art, k: usize) {
    match k {
        0 => {
            // V cradle made of paired lashed forks.
            for x in [-0.58, 0.58] {
                for s in [-1., 1.] {
                    a.pole(v(x, -0.067, s * 0.32), v(x, 0.934, -s * 0.503), 0.053);
                }
                a.knot(v(x, 0.32, 0.), Z, 0.088)
            }
            for z in [-0.21, 0., 0.21] {
                a.board(v(0., 0.348, z), 1.55, 0.182, 0.114, BARK)
            }
            for z in [-0.315, 0.315] {
                a.pole(v(-0.78, 0.68, z), v(0.78, 0.68, z), 0.041);
                for x in [-0.58, 0.58] {
                    a.knot(v(x, 0.68, z), X, 0.061)
                }
            }
        }
        1 => {
            for y in [0.106, 0.315, 0.524] {
                for s in [-1., 1.] {
                    a.board(v(0., y, s * 0.37), 1.12, 0.069, 0.142, TIMBER);
                    a.beam(
                        v(s * 0.54, y, -0.36),
                        v(s * 0.54, y, 0.36),
                        0.065,
                        0.142,
                        CANE,
                    )
                }
            }
            for s in [-1., 1.] {
                for t in [-1., 1.] {
                    a.foot(v(s * 0.545, 0., t * 0.379), 0.711, 0.056)
                }
            }
        }
        2 => {
            a.foot(-Z * 0.17, 1.63, 0.071);
            a.board(v(0., 1.43, -0.045), 0.787, 0.25, 0.053, TIMBER);
            a.beam(
                v(0., 1.18, -0.17),
                v(0.27, 1.416, -0.04),
                0.034,
                0.047,
                CANE,
            );
            for x in [-0.274, 0., 0.274] {
                let f = v(x, 1.41, 0.02);
                a.iron(f, f - Y * 0.166, 0.018);
                a.iron(f - Y * 0.166, f + v(0., -0.151, 0.075), 0.015);
                a.iron(f + v(0., -0.151, 0.075), f + v(0., -0.106, 0.075), 0.012);
            }
            satchel(a, v(0., 0.977, 0.062), INDIGO);
            for s in [-1., 1.] {
                a.beam(
                    v(s * 0.393, -0.04, -0.19),
                    v(0., 0.38, -0.17),
                    0.069,
                    0.069,
                    BARK,
                );
            }
        }
        3 => {
            a.vessel(
                O,
                &[
                    (0., 0.326),
                    (0.22, 0.415),
                    (0.67, 0.446),
                    (0.687, 0.396),
                    (0.07, 0.313),
                ],
                BARK,
                OAK,
            );
            let n = a.n(19, 12);
            for i in 0..n {
                let d = ray(i as f32 * TAU / n as f32);
                a.pole(
                    d * 0.36,
                    d * 0.448 + Y * (0.67 + 0.027 * seed(i as f32)),
                    0.025,
                );
            }
            for (y, r) in [(0.075, 0.381), (0.463, 0.462), (0.632, 0.474)] {
                a.hoop(Y * y, Y, r, 0.024, IRON, METAL);
            }
            for s in [-1., 1.] {
                a.hoop(v(s * 0.473, 0.523, 0.), X, 0.078, 0.017, COPPER, METAL)
            }
        }
        4 => {
            for s in [-1., 1.] {
                a.foot(v(s * 0.66, 0., -0.055), 1.654, 0.059);
                a.beam(
                    v(s * 0.66, -0.008, -0.33),
                    v(s * 0.66, -0.008, 0.34),
                    0.105,
                    0.102,
                    BARK,
                );
            }
            for i in 0..3 {
                a.board(
                    v(0., 0.998 + i as f32 * 0.188, 0.),
                    1.52,
                    0.068,
                    0.175,
                    if i == 1 { CANE } else { TIMBER },
                );
            }
            for i in -2..=2 {
                let h = v(0.25 * i as f32, 1.346, 0.03);
                a.pole(h, h + v(0., 0.052, 0.188), 0.029);
                a.rod(
                    h + v(0., 0.05, 0.171),
                    h + v(0., 0.06, 0.203),
                    0.038,
                    COPPER,
                    METAL,
                )
            }
            let p = v(-0.495, 1.248, 0.122);
            a.hoop(p, Z, 0.13, 0.029, FLAX, CORD);
            a.cable(p - Y * 0.116, p + v(0.065, -0.44, 0.), 0.018);
        }
        5 => {
            basket(a, O, 0.525, 0.373, CANE);
            for s in [-1., 1.] {
                a.hoop(v(0.363 * s, 0.495, 0.), X, 0.092, 0.022, COIR, CORD);
            }
        }
        6 | 7 => store_box(a, k == 7),
        8 => {
            // Ventilated cedar cupboard with cane shutters and a brass catch.
            for x in [-0.464, 0.464] {
                for z in [-0.37, 0.37] {
                    a.foot(v(x, 0., z), 1.67, 0.056)
                }
            }
            for y in [0.29, 0.875, 1.52] {
                a.board(Y * y, 1.04, 0.811, 0.066, BARK)
            }
            for s in [-1., 1.] {
                for j in -3..=3 {
                    let q = v(0.465 * s, 0., 0.094 * j as f32);
                    a.beam(q + Y * 0.26, q + Y * 1.534, 0.074, 0.056, TIMBER)
                }
                a.beam(
                    v(0.418 * s, 0.293, 0.395),
                    v(0.418 * s, 1.5, 0.395),
                    0.069,
                    0.067,
                    BARK,
                );
                for j in 0..8 {
                    let t = (j as f32 + 0.5) / 8.;
                    let x = t * 0.393 * s;
                    a.rod(v(x, 0.321, 0.396), v(x, 1.512, 0.396), 0.016, CANE, OAK);
                    a.rod(v(x, 0.321, -0.37), v(x, 1.512, -0.37), 0.024, BARK, OAK)
                }
            }
            a.board(v(0., 1.595, 0.), 1.16, 0.968, 0.091, INDIGO);
            a.board(v(0., 0.91, 0.45), 0.19, 0.043, 0.088, COPPER);
            a.hoop(v(0., 0.84, 0.483), Z, 0.066, 0.012, COPPER, METAL);
        }
        9 => {
            for s in [-1., 1.] {
                a.foot(v(s * 0.78, 0., -0.179), 1.845, 0.058)
            }
            for i in 0..4 {
                let h = 0.431 + 0.43 * i as f32;
                a.board(
                    v(0., h, 0.02),
                    1.707,
                    0.501,
                    0.052,
                    if i == 3 { CANE } else { TIMBER },
                );
                if i == 3 {
                    break;
                }
                for x in [-0.765, -0.255, 0.255, 0.765] {
                    a.beam(v(x, h, 0.), v(x, h + 0.43, 0.), 0.426, 0.042, BARK)
                }
                a.board(v(0., h + 0.084, 0.259), 1.6, 0.033, 0.082, CANE);
                a.board(v(0., h + 0.193, -0.201), 1.594, 0.052, 0.342, BARK)
            }
        }
        _ => unreachable!(),
    }
}
pub(super) fn cargo(a: &mut Art, k: usize, qty: u32) {
    let count = qty.min(6);
    match k {
        0 => {
            for i in 0..count {
                let (y, z) = match i {
                    0..=2 => (0.5, i as f32 * 0.21 - 0.21),
                    3 | 4 => (0.679, i as f32 * 0.21 - 0.735),
                    _ => (0.856, 0.),
                };
                let dx = X * (0.81 + 0.05 * seed(i as f32));
                let q = v(0., y, z);
                a.rod(
                    q - dx,
                    q + dx,
                    0.10,
                    TIMBER * (0.68 + 0.33 * seed(i as f32 + 1.)),
                    OAK,
                )
            }
        }
        1 | 3 => {
            let rock = k == 1;
            let n = if rock { count * 3 } else { count * 4 };
            for i in 0..n {
                let j = i as f32;
                let p = if rock {
                    v(
                        (i % 3) as f32 * 0.264 - 0.264,
                        0.142 + (i / 6) as f32 * 0.237,
                        (i / 3 % 2) as f32 * 0.294 - 0.147,
                    )
                } else {
                    ray(j * 2.398) * (0.244 * seed(j).sqrt()) + Y * (0.125 + j * 0.024)
                };
                let pigment = if rock { BASALT } else { v(0.093, 0.082, 0.078) };
                a.bead(
                    p,
                    (Y + ray(j * 2.1) * 0.35).normalize(),
                    0.129,
                    0.138,
                    pigment * (0.81 + 0.37 * seed(j)),
                    ROCK,
                )
            }
        }
        2 => {
            for i in 0..count.min(2) {
                satchel(
                    a,
                    v(if i == 1 { 0.274 } else { -0.274 }, 0.977, 0.062),
                    if i == 1 { CLAY } else { FLAX },
                )
            }
        }
        4 => {
            for i in 0..count.min(4) {
                let q = v((i as f32 - 1.) * 0.25, 1.312, 0.12);
                a.hoop(q, Z, 0.052, 0.011, FLAX, CORD);
                a.cable(q - Y * 0.051, q + v(0.058, -0.468, 0.), 0.027);
                a.bead(q + v(0.057, -0.509, 0.), Y, 0.089, 0.059, INDIGO, METAL);
            }
        }
        5 => {
            for j in 0..count + 1 {
                a.hoop(Y * (0.135 + j as f32 * 0.068), Y, 0.203, 0.046, COIR, CORD)
            }
        }
        6 | 7 => {
            let h = if k == 6 { 0.696 } else { 0.605 };
            let z = if k == 6 { 0.409 } else { 0.413 };
            let spot = v(0., h * 0.52, z + 0.053);
            a.board(spot, 0.246, 0.026, 0.134, INDIGO);
            for j in 0..count {
                let p = spot + v(j as f32 * 0.032 - 0.08, 0., 0.018);
                a.cable(p - Y * 0.039, p + v(0.011, 0.039, 0.), 0.007)
            }
        }
        8 => {
            for j in 0..count {
                let q = v(
                    (j % 3) as f32 * 0.246 - 0.246,
                    1.456 - (j / 3) as f32 * 0.59,
                    0.,
                );
                a.cable(q, q - Y * 0.17, 0.011);
                a.bead(q - Y * 0.31, Y, 0.184, 0.107, CLAY, ROCK)
            }
        }
        9 => {
            for j in 0..count {
                satchel(
                    a,
                    v(
                        (j % 3) as f32 * 0.51 - 0.51,
                        0.46 + (j / 3) as f32 * 0.43,
                        0.062,
                    ),
                    if j % 2 == 1 { FLAX } else { INDIGO },
                );
            }
        }
        _ => {}
    }
}
