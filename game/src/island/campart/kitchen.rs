//! Fire fittings rise above the 46 cm top of the campfire log pile. Spit
//! turns along local X and carries the roast and ties in the same basis.
use super::*;
fn spit(a: &mut Art) {
    for s in [-1., 1.] {
        let x = 0.955 * s;
        let socket = v(x, 0.997, 0.);
        for d in [-1., 1.] {
            a.pole(
                v(x, -0.088, d * 0.407),
                socket + v(0.021 * s, 0.186, -d * 0.093),
                0.063,
            );
            a.rod(
                socket + v(0.021 * s, 0.115, -d * 0.053),
                socket + v(0.024 * s, 0.194, -d * 0.101),
                0.066,
                BARK,
                OAK,
            )
        }
        a.beam(
            v(x, 0.193, -0.337),
            v(x, 0.193, 0.337),
            0.069,
            0.083,
            TIMBER,
        );
        a.knot(socket - Y * 0.106, X, 0.113);
        a.hoop(socket + Y * 0.083, X, 0.073, 0.016, IRON, METAL);
        a.rod(
            socket - X * 0.073 + Y * 0.083,
            socket + X * 0.073 + Y * 0.083,
            0.049,
            COPPER,
            METAL,
        );
    }
    a.iron(v(-1.11, 1.08, 0.), v(1.087, 1.08, 0.), 0.034);
    for s in [-1., 1.] {
        let p = v(0.517 * s, 1.08, 0.);
        a.iron(p - Y * 0.132, p + Y * 0.132, 0.017);
        for d in [-1., 1.] {
            a.iron(p + Y * 0.109 * d, p + Y * 0.107 * d - X * 0.116 * s, 0.012)
        }
    }
}
fn grate(a: &mut Art) {
    for s in [-1., 1.] {
        let x = 0.628 * s;
        let z = 0.676;
        for t in [-1., 1.] {
            let q = v(x, 0., t * z);
            a.iron(q - Y * 0.079, q + Y * 0.784, 0.033);
            a.rod(q + Y * 0.742, q + Y * 0.799, 0.044, COPPER, METAL);
            a.rod(q - Y * 0.028, q + Y * 0.096, 0.049, IRON, METAL);
        }
        a.iron(v(x, 0.69, -z), v(x, 0.69, z), 0.035);
        a.iron(v(-x, 0.692, s * z), v(x, 0.692, s * z), 0.035);
        a.iron(v(x, 0.693, z * 0.244), v(x, 0.827, z * 0.244), 0.023);
        a.iron(v(x, 0.693, -z * 0.244), v(x, 0.827, -z * 0.244), 0.023);
        a.rod(
            v(x, 0.827, z * 0.256),
            v(x, 0.827, -z * 0.256),
            0.034,
            COPPER,
            METAL,
        );
    }
    for i in -6..=6 {
        let x = i as f32 * 0.088;
        a.iron(v(x, 0.707, -0.676), v(x, 0.707, 0.676), 0.018);
    }
    if a.fine {
        for z in [-0.482, -0.24, 0., 0.24, 0.482] {
            a.iron(v(-0.625, 0.678, z), v(0.625, 0.678, z), 0.012)
        }
    }
}
fn tripod(a: &mut Art) {
    let crown = Y * 1.573;
    for i in 0..3 {
        let f = ray(i as f32 * TAU / 3. - PI * 0.5);
        let d = f * 1.008 - Y * 0.057;
        a.pole(d, crown - f * 0.123 + Y * 0.202, 0.049);
        a.rod(d, d.lerp(crown, 0.129), 0.052, IRON, METAL);
        let link = f * 0.411 + Y * 0.923;
        a.iron(crown - Y * 0.047, link, 0.011);
        for j in 0..4 {
            let g = link.lerp(crown - Y * 0.047, j as f32 * 0.222 + 0.069);
            if a.fine {
                a.hoop(g, Y.cross(f), 0.021, 0.007, COPPER, METAL)
            }
        }
        a.iron(link, link - d.with_y(0.) * 0.11 - Y * 0.17, 0.016)
    }
    a.knot(crown - Y * 0.031, Y, 0.091);
    a.vessel(
        O,
        &[
            (0.681, 0.213),
            (0.74, 0.341),
            (0.929, 0.439),
            (0.959, 0.451),
            (0.959, 0.411),
            (0.767, 0.317),
        ],
        BARK,
        METAL,
    );
    for h in [0.918, 0.958] {
        a.hoop(Y * h, Y, 0.44, 0.016, COPPER, METAL)
    }
    for i in 0..16 {
        let f = ray(i as f32 * TAU / 16.);
        a.rod(
            f * 0.32 + Y * 0.742,
            f * 0.439 + Y * 0.914,
            0.012,
            COPPER,
            METAL,
        )
    }
}
fn hood(a: &mut Art) {
    // Tile courses and a broken ridge leave an open throat for smoke.
    for x in [-1.09, 1.09] {
        for s in [-1., 1.] {
            a.foot(v(x, 0., s * 0.86), 2.02, 0.069);
            a.beam(v(x, 1.985, 0.), v(x, 1.985, s * 0.985), 0.098, 0.105, BARK);
            a.beam(
                v(x, 1.508, s * 0.859),
                v(x, 1.944, s * 0.426),
                0.067,
                0.084,
                TIMBER,
            );
            a.beam(
                v(x, 2.576, s * 0.118),
                v(x, 1.958, s * 1.033),
                0.11,
                0.11,
                TIMBER,
            );
        }
        a.beam(v(x, 1.969, 0.), v(x, 2.741, 0.), 0.089, 0.082, BARK)
    }
    for s in [-1., 1.] {
        a.board(v(0., 2.024, s * 0.917), 2.511, 0.104, 0.147, INDIGO);
        a.board(v(0., 2.52, s * 0.159), 2.561, 0.095, 0.081, TIMBER);
        for i in 0..4 {
            for j in -4..=4 {
                let z = 0.106 + 0.227 * i as f32;
                let q = v(j as f32 * 0.284, 2.678 - z * 0.653, s * z);
                let tile = v(0., -0.196, s * 0.305);
                let dye = CLAY * (0.873 + 0.251 * seed(i as f32 * 7.39 + j as f32));
                a.beam(q, q + tile, 0.286, 0.036, dye);
                if a.fine {
                    let off = X * 0.14 + Y * 0.024;
                    a.rod(q + off, q + tile + off, 0.026, dye * 1.18, ROCK);
                }
            }
        }
    }
    for s in [-1., 1.] {
        a.beam(
            v(0., 2.851, 0.),
            v(0., 2.688, s * 0.315),
            2.717,
            0.048,
            INDIGO,
        );
        a.board(v(0., 2.696, s * 0.315), 2.751, 0.035, 0.048, COPPER)
    }
    a.pole(v(-1.387, 2.858, 0.), v(1.387, 2.858, 0.), 0.047)
}
fn grill(a: &mut Art) {
    for i in 0..3 {
        let y = 0.109 + i as f32 * 0.207;
        for j in 0..9 {
            let theta = (j as f32 + 0.5 * (i % 2) as f32) * TAU / 9.;
            let f = ray(theta);
            let q = f * 0.617 + Y * y;
            let across = f.cross(Y) * 0.214;
            let rad = 0.104 + 0.032 * seed(theta * 0.37 + i as f32);
            let side = across.normalize();
            let col = BASALT * (0.713 + 0.492 * seed(theta));
            let ring = |dir: f32, t: f32| {
                q + side * (dir * (0.212 - 0.022 * t.abs()))
                    + Y * (0.106 * t + 0.011 * (dir + theta).sin())
                    + f * (rad * (1. - 0.173 * t.abs()) + 0.016 * (dir + theta).cos())
            };
            let point = |s: f32, t: f32, p: f32| ring(s, t) - f * (p * rad * 1.96);
            for (u, w) in [(-1., -0.76), (-0.76, 0.71), (0.71, 1.)] {
                for s in [-1., 1.] {
                    let p = if s < 0. { 1. } else { 0. };
                    let other = 1. - p;
                    a.face(
                        [
                            point(-s, u, p),
                            point(s, u, p),
                            point(s, w, p),
                            point(-s, w, p),
                        ],
                        col,
                        ROCK,
                    );
                    a.face(
                        [
                            point(s, u, p),
                            point(s, u, other),
                            point(s, w, other),
                            point(s, w, p),
                        ],
                        col * 0.885,
                        ROCK,
                    )
                }
            }
            a.face(
                [
                    point(-1., 1., 0.),
                    point(1., 1., 0.),
                    point(1., 1., 1.),
                    point(-1., 1., 1.),
                ],
                col * 1.08,
                ROCK,
            );
            if a.fine {
                let wedge = q + across + f * 0.038;
                a.bead(wedge, Y, 0.094, 0.059, col * 0.71, ROCK)
            }
        }
    }
    a.vessel(
        O,
        &[(0.12, 0.532), (0.363, 0.505), (0.396, 0.489)],
        IRON,
        ROCK,
    );
    let n = a.n(25, 11);
    for j in 0..n {
        let h = j as f32 * 0.321;
        let c =
            ray(j as f32 * 2.399) * (0.375 * seed(h).sqrt()) + Y * (0.416 + 0.036 * seed(h - 3.));
        a.bead(c, Y, 0.056, 0.101, v(0.527, 0.136, 0.026), 109.)
    }
    a.hoop(Y * 0.625, Y, 0.677, 0.027, IRON, METAL);
    for i in -6..=6 {
        let z = i as f32 * 0.09;
        let x = (0.677_f32.powi(2) - z * z).sqrt();
        a.iron(v(-x, 0.649, z), v(x, 0.649, z), 0.019)
    }
}
fn smoker(a: &mut Art) {
    a.vessel(
        O,
        &[
            (-0.031, 0.44),
            (0.14, 0.511),
            (0.34, 0.482),
            (0.381, 0.413),
            (0.491, 0.336),
            (0.504, 0.299),
            (0.38, 0.216),
        ],
        CLAY,
        ROCK,
    );
    for h in [0.09, 0.244, 0.409] {
        a.hoop(
            Y * h,
            Y,
            if h > 0.36 { 0.387 } else { 0.494 },
            0.024,
            INDIGO,
            ROCK,
        )
    }
    for j in 0..15 {
        let f = ray(j as f32 * TAU / 15.);
        let x = f * 0.474;
        a.pole(f * 0.312 + Y * 0.476, x + Y * 0.683, 0.016);
        a.pole(x + Y * 0.683, f * 0.446 + Y * 1.134, 0.017);
        a.pole(f * 0.446 + Y * 1.134, f * 0.105 + Y * 1.426, 0.016);
    }
    for h in [0.569, 0.713, 0.785, 1.055, 1.141, 1.253, 1.423] {
        let r = if h < 0.66 {
            0.388
        } else if h <= 1.141 {
            0.488 - (h - 0.704) * 0.061
        } else if h < 1.3 {
            0.312
        } else {
            0.107
        };
        a.hoop(Y * h, Y, r, 0.021, COIR, CORD)
    }
    a.vessel(O, &[(0.442, 0.288), (0.516, 0.305)], BARK, ROCK);
    a.vessel(
        O,
        &[
            (1.349, 0.153),
            (1.41, 0.141),
            (1.484, 0.123),
            (1.522, 0.151),
            (1.522, 0.095),
            (1.381, 0.09),
        ],
        BARK,
        ROCK,
    );
    a.rod(v(-0.43, 1.114, 0.), v(0.43, 1.114, 0.), 0.027, IRON, METAL)
}
fn cookpot(a: &mut Art) {
    for i in 0..3 {
        let f = ray(i as f32 * TAU / 3. + PI * 0.5);
        a.bead(f * 0.351 + Y * 0.148, Y, 0.202, 0.111, BASALT, ROCK)
    }
    a.vessel(
        Y * 0.227,
        &[
            (0., 0.249),
            (0.062, 0.366),
            (0.166, 0.46),
            (0.31, 0.482),
            (0.465, 0.413),
            (0.545, 0.312),
            (0.59, 0.334),
            (0.621, 0.37),
            (0.633, 0.326),
            (0.603, 0.294),
            (0.52, 0.271),
            (0.354, 0.397),
            (0.242, 0.372),
            (0.094, 0.222),
        ],
        CLAY,
        ROCK,
    );
    for (h, r) in [(0.646, 0.451), (0.693, 0.413), (0.84, 0.366)] {
        a.hoop(Y * h, Y, r, 0.017, INDIGO, ROCK)
    }
    for s in [-1., 1.] {
        a.hoop(v(s * 0.488, 0.606, 0.), Z, 0.103, 0.029, CLAY, ROCK)
    }
    if a.fine {
        for j in 0..23 {
            let d = ray(j as f32 * TAU / 23.);
            let next = ray((j as f32 + 0.5) * TAU / 23.);
            let q = d * 0.455 + Y * 0.452;
            let b = next * 0.481 + Y * 0.573;
            a.rod(q, b, 0.008, FLAX, ROCK);
            a.rod(
                b,
                ray((j + 1) as f32 * TAU / 23.) * 0.455 + Y * 0.452,
                0.008,
                FLAX,
                ROCK,
            )
        }
    }
}
fn tray(a: &mut Art) {
    for s in [-1., 1.] {
        let x = s * 0.541;
        for d in [-1., 1.] {
            a.pole(v(x, -0.052, d * 0.352), v(x, 0.653, -d * 0.259), 0.045)
        }
        a.knot(v(x, 0.361, 0.), X, 0.063);
        a.board(v(0., 0.734, s * 0.376), 1.367, 0.043, 0.163, CANE);
        a.beam(
            v(s * 0.66, 0.748, -0.396),
            v(s * 0.66, 0.748, 0.396),
            0.044,
            0.166,
            TIMBER,
        );
    }
    a.pole(v(-0.587, 0.354, 0.), v(0.587, 0.354, 0.), 0.041);
    a.board(Y * 0.662, 1.35, 0.768, 0.07, BARK);
    for i in -1..=1 {
        a.beam(
            v(i as f32 * 0.31, 0.716, -0.35),
            v(i as f32 * 0.31, 0.716, 0.35),
            0.026,
            0.092,
            TIMBER,
        );
    }
    let n = a.n(24, 8);
    for i in 0..n {
        let x = (i % 4) as f32 * 0.323 - 0.484;
        let p = v(x, 0.709, seed(i as f32 * 0.347) * 0.512 - 0.258);
        a.bead(
            p,
            Y,
            0.034 + seed(i as f32) * 0.035,
            0.116,
            LINEN * 1.16,
            ROCK,
        )
    }
}
fn rack(a: &mut Art) {
    for s in [-1., 1.] {
        let x = s * 0.886;
        for d in [-1., 1.] {
            a.pole(v(x, -0.09, d * 0.531), v(x, 1.596, -d * 0.085), 0.054)
        }
        a.knot(v(x, 1.369, 0.), X, 0.083);
        a.beam(
            v(x, 0.297, -0.417),
            v(x, 0.297, 0.417),
            0.084,
            0.068,
            TIMBER,
        )
    }
    for (y, z) in [(1.537, 0.), (0.854, 0.197)] {
        a.pole(v(-1.084, y, z), v(1.084, y, z), 0.043);
        for j in -3..=3 {
            let q = v(0.234 * j as f32, y, z);
            a.knot(q, X, 0.043);
            a.cable(q - Y * 0.042, q + v(0.017, -0.179, 0.), 0.009)
        }
    }
}
pub(super) fn screen(a: &mut Art, w: f32, h: f32, dye: Vec3) {
    for x in [-w, 0., w] {
        a.foot(X * x, h + 0.163, 0.056);
        a.beam(v(x, -0.016, -0.348), v(x, -0.016, 0.348), 0.123, 0.11, BARK)
    }
    for y in [0.16, h] {
        a.pole(v(-w - 0.09, y, 0.068), v(w + 0.09, y, 0.068), 0.041);
        for x in [-w, 0., w] {
            a.knot(v(x, y, 0.052), X, 0.059)
        }
    }
    let n = a.n(21, 10);
    for i in 0..n {
        let u = i as f32 / n as f32;
        let tint = if i == 1 || i == n - 2 {
            INDIGO
        } else {
            dye * (0.91 + 0.181 * seed(i as f32))
        };
        for j in 0..12 {
            let pt = |q: i32, y: f32| {
                let x = q as f32 / 6. - 1.;
                v(
                    w * x,
                    0.167 + (h - 0.167) * (u + y / n as f32),
                    0.044
                        + if (q + i as i32) % 2 == 0 {
                            0.028
                        } else {
                            -0.028
                        },
                )
            };
            a.sheet(
                [pt(j, 0.), pt(j + 1, 0.), pt(j + 1, 0.972), pt(j, 0.972)],
                tint,
                CORD,
            )
        }
    }
}
pub(super) fn make(a: &mut Art, k: usize) {
    match k {
        10 => grate(a),
        11 => spit(a),
        12 => tripod(a),
        13 => hood(a),
        14 => grill(a),
        15 => smoker(a),
        16 => cookpot(a),
        17 => tray(a),
        18 => rack(a),
        19 => screen(a, 1.087, 1.106, CANE),
        _ => unreachable!(),
    }
}
fn fillet(a: &mut Art, p: Vec3, f: Vec3) {
    let front = if f.z.abs() > 0.91 { Y } else { Z };
    let side = f.cross(front).normalize();
    a.lathe(
        p,
        f,
        &[
            (-0.181, 0.014),
            (-0.099, 0.047),
            (0.022, 0.073),
            (0.097, 0.063),
            (0.17, 0.013),
        ],
        a.n(9, 6),
        INDIGO * 1.24,
        METAL,
        true,
    );
    a.bead(
        p + front * 0.014 - side * 0.019,
        f,
        0.143,
        0.056,
        LINEN * 0.928,
        METAL,
    );
    a.bead(
        p + f * 0.097 + front * 0.064,
        front,
        0.012,
        0.014,
        IRON,
        METAL,
    );
    a.sheet(
        [
            p + f * 0.059 + side * 0.043,
            p + side * 0.105,
            p - f * 0.063 + side * 0.088,
            p - f * 0.079 + side * 0.035,
        ],
        CANE,
        METAL,
    );
    if a.fine {
        for j in -2..=1 {
            let g = p + f * (0.031 * j as f32) + front * 0.065;
            a.rod(
                g - side * 0.034 - f * 0.008,
                g + side * 0.02,
                0.004,
                COIR,
                METAL,
            )
        }
    }
    let end = p - f * 0.159;
    for s in [-1., 1.] {
        let tip = end - f * 0.108 + side * 0.078 * s;
        a.sheet(
            [end, tip, end - f * 0.08 + side * 0.019 * s, end - f * 0.061],
            CANE,
            METAL,
        )
    }
}
fn roast(a: &mut Art, p: Vec3, d: Vec3, r: f32, s: f32) {
    a.lathe(
        p,
        d,
        &[
            (-r, 0.29 * r),
            (-r * 0.79, 0.665 * r),
            (-0.22 * r, 0.76 * r),
            (0.25 * r, 0.723 * r),
            (0.79 * r, 0.646 * r),
            (r, 0.32 * r),
        ],
        a.n(14, 7),
        CLAY * 0.83,
        ROCK,
        true,
    );
    for u in [-0.56, 0.47] {
        a.hoop(p + d * r * u, d, r * 0.705, 0.009, LINEN, CORD)
    }
    if a.fine {
        for i in 0..5 {
            let angle = TAU * i as f32 / 5. + s;
            let (x, y) = frame(d);
            let offset = x * angle.sin() + y * angle.cos();
            let q = p + offset * r * 0.761;
            a.rod(
                q - d * r * 0.543 - offset * 0.012,
                q + d * r * 0.419 - offset * 0.008,
                0.012,
                BARK * 0.411,
                ROCK,
            )
        }
    }
}
pub(super) fn meal(a: &mut Art, k: usize, t: f32, qty: u32) {
    let n = qty.min(4);
    match k {
        10 | 14 => {
            for j in 0..n {
                let p = v(
                    (j % 2) as f32 * 0.454 - 0.227,
                    if k == 10 { 0.812 } else { 0.759 },
                    (j / 2) as f32 * 0.37 - 0.185,
                );
                roast(a, p, X, 0.149, 0.)
            }
        }
        11 => {
            let axis = Y * (t * 1.61).sin() + Z * (t * 1.61).cos();
            let q = Y * 1.08;
            let num = n.min(2);
            for j in 0..num {
                roast(
                    a,
                    q + X * ((j as f32 - (num - 1) as f32 * 0.5) * 0.425) + axis * 0.028,
                    X,
                    0.238,
                    t * 1.61,
                )
            }
            let arm = q - X * 1.111;
            a.iron(arm, arm + axis * 0.195, 0.022);
            a.pole(arm + axis * 0.195, arm + axis * 0.195 - X * 0.133, 0.029)
        }
        12 | 16 => {
            let h = if k == 12 { 0.911 } else { 0.774 };
            let r = if k == 12 { 0.403 } else { 0.302 };
            a.rod(Y * (h - 0.056), Y * h, r, v(0.615, 0.206, 0.038), METAL);
            for i in 0..n * 3 {
                let f = i as f32 * 2.4 + t * 0.137;
                let p = ray(f) * (r * 0.692 * seed(i as f32))
                    + Y * (h + 0.011 + 0.006 * (f + t * 3.).cos());
                let c = if i % 2 == 0 { CANE } else { MOSS };
                a.bead(p, ray(f + 1.), 0.062, 0.031, c, ROCK)
            }
        }
        15 | 18 => {
            for j in 0..if k == 15 { n.min(3) } else { qty.min(12) } {
                let x = if k == 15 {
                    j as f32 * 0.204 - 0.21
                } else {
                    (j % 6) as f32 * 0.234 - 0.702
                };
                let p = if k == 15 {
                    v(x, 0.824, 0.)
                } else {
                    v(x, 1.2 - (j / 6) as f32 * 0.683, (j / 6) as f32 * 0.197)
                };
                if k == 15 {
                    a.cable(p + Y * 0.132, p + Y * 0.291, 0.01);
                    roast(a, p, Y, 0.142, 0.)
                } else {
                    fillet(a, p, (X * 0.13 + Y).normalize())
                }
            }
        }
        17 => {
            for j in 0..n {
                fillet(
                    a,
                    v(j as f32 * 0.317 - 0.473, 0.829, 0.),
                    Z.lerp(X, 0.076).normalize(),
                )
            }
        }
        _ => {}
    }
}
