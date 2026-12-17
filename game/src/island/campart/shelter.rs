//! Palm lashings, sewn edges, woven slings, sun-faded sail cloth and
//! overlapping fronds. The large silhouettes survive the distant LOD.
use super::*;
fn pillow(a: &mut Art, q: Vec3, r: f32, dye: Vec3) {
    a.lathe(
        q,
        X,
        &[
            (-r, 0.069),
            (-r * 0.96, 0.119),
            (-r * 0.57, 0.142),
            (0., 0.13),
            (r * 0.72, 0.144),
            (r * 0.978, 0.108),
            (r, 0.077),
        ],
        a.n(13, 8),
        dye,
        CORD,
        true,
    );
    for s in [-1., 1.] {
        a.hoop(q + X * r * s * 0.853, X, 0.127, 0.012, INDIGO, CORD);
        if a.fine {
            a.cable(
                q + X * r * s * 0.99,
                q + X * r * s * 1.071 - Y * 0.082,
                0.013,
            )
        }
    }
}
fn mat(a: &mut Art) {
    let rows = a.n(38, 17);
    for i in 0..rows {
        let t = i as f32 / rows as f32;
        let dye = if t < 0.05 || (0.78..=0.86).contains(&t) || t > 0.94 {
            INDIGO
        } else if (0.1..=0.14).contains(&t) || (0.87..=0.899).contains(&t) {
            CLAY
        } else {
            FLAX * (0.877 + 0.175 * seed(i as f32))
        };
        for j in 0..10 {
            let at = |q: i32, each: f32| {
                let z = -0.966 + 1.936 * (t + each / rows as f32);
                v(
                    (q - 5) as f32 * 0.107,
                    0.029
                        + if (q + i as i32) % 2 == 0 {
                            0.006
                        } else {
                            0.001
                        },
                    z,
                )
            };
            a.sheet(
                [at(j, 0.), at(j + 1, 0.), at(j + 1, 1.), at(j, 1.)],
                dye,
                CORD,
            )
        }
    }
    for s in [-1., 1.] {
        a.cable(
            v(0.536 * s, 0.028, -0.979),
            v(0.536 * s, 0.028, 0.985),
            0.023,
        );
        a.cable(v(-0.54, 0.026, 0.97 * s), v(0.54, 0.026, 0.97 * s), 0.017);
        if a.fine {
            for i in -10..=10 {
                let top = v(i as f32 * 0.05, 0.026, s * 0.966);
                a.cable(
                    top,
                    top + v(
                        0.021 * (i as f32).cos(),
                        -0.021,
                        s * (0.065 + 0.021 * seed(i as f32)),
                    ),
                    0.009,
                );
            }
        }
    }
    pillow(a, v(0., 0.169, -0.741), 0.425, CANE)
}
fn hammock(a: &mut Art) {
    for s in [-1., 1.] {
        let root = X * s * 1.387 - Y * 0.054;
        let top = v(s * 1.668, 1.652, 0.);
        a.pole(root, top, 0.08);
        a.beam(root - Z * 0.598, root + Z * 0.598, 0.128, 0.164, BARK);
        let q = root.lerp(top, 0.856);
        a.knot(q, top - root, 0.086);
        for z in [-1., 1.] {
            a.pole(root + Z * z * 0.524, root.lerp(top, 0.386), 0.043)
        }
        a.pole(v(s * 1.02, 0.856, -0.55), v(s * 1.02, 0.856, 0.55), 0.03);
        for i in -4..=4 {
            a.cable(q, v(s * 1.02, 0.851, 0.126 * i as f32), 0.012)
        }
    }
    let point = |x: f32, z: f32| {
        v(
            x * 1.024,
            0.461 + 0.398 * x * x + 0.185 * (1. - x * x) * z * z,
            z * (0.493 - 0.099 * (1. - x * x)),
        )
    };
    let nx = a.n(19, 9) as i32;
    let nz = a.n(17, 9) as i32;
    for j in 0..nz {
        let z = j as f32 * 2. / nz as f32 - 1.;
        let next = z + 2. / nz as f32;
        let dye = if j == 0 || j + 1 == nz {
            CLAY
        } else if j % 4 == 2 {
            LINEN
        } else {
            INDIGO
        };
        for i in 0..nx {
            let x = i as f32 * 2. / nx as f32 - 1.;
            let right = x + 2. / nx as f32;
            let q = point(x, z);
            let b = point(right, z);
            a.sheet([q, b, point(right, next), point(x, next)], dye, CORD);
            if j == 0 || j + 1 == nz {
                let p = point(x, z.signum());
                let end = point(right, z.signum());
                a.cable(p, end, 0.014);
                if a.fine {
                    let down = Y * (0.093 + 0.029 * (i as f32 * PI).cos());
                    let fringe = (p + end) * 0.5 - down;
                    a.cable(p, fringe, 0.006);
                    a.cable(end, fringe, 0.006);
                    if i % 2 == 0 {
                        a.bead(fringe - Y * 0.029, Y, 0.042, 0.012, CLAY, CORD)
                    }
                }
            }
        }
    }
}
fn net_bunk(a: &mut Art) {
    for s in [-1., 1.] {
        let x = X * s * 1.085;
        let z = Z * s * 0.546;
        for d in [-1., 1.] {
            a.foot(x + z * d, 1.102, 0.062)
        }
        a.pole(x - Z * 0.611 + Y * 0.895, x + Z * 0.611 + Y * 0.895, 0.048);
        a.pole(z - X * 1.189 + Y * 0.896, z + X * 1.189 + Y * 0.896, 0.052);
        a.pole(z - X * 1.155 + Y * 0.319, z + X * 1.155 + Y * 0.319, 0.034);
    }
    // Opposed runs keep the knot pattern physical when viewed from below.
    let knot = |u: f32, w: f32| {
        v(
            u * 1.086,
            0.891 - 0.167 * (1. - u * u) * (1. - w * w),
            w * 0.546,
        )
    };
    let count = a.n(16, 8) as i32;
    for i in 0..count {
        for j in 0..count / 2 {
            let at = |x: i32, z: i32| {
                knot(
                    x as f32 * 2. / count as f32 - 1.,
                    z as f32 * 4. / count as f32 - 1.,
                )
            };
            a.cable(at(i, j), at(i + 1, j + 1), 0.013);
            a.cable(at(i + 1, j), at(i, j + 1), 0.013)
        }
    }
    for j in -2..=2 {
        let p = v(-0.82, 0.897, j as f32 * 0.148);
        a.rod(
            p - X * 0.158,
            p + X * 0.159,
            0.086,
            if j % 2 == 0 { INDIGO } else { LINEN },
            CORD,
        )
    }
}
fn cot(a: &mut Art) {
    for s in [-1., 1.] {
        a.board(v(0., 0.366, s * 0.945), 1.6, 0.092, 0.127, BARK);
        a.beam(
            v(s * 0.732, 0.365, -1.),
            v(s * 0.732, 0.365, 1.),
            0.12,
            0.15,
            TIMBER,
        );
        for t in [-1., 1.] {
            a.foot(
                v(s * 0.731, 0., t * 0.948),
                if t < 0. { 0.914 } else { 0.541 },
                0.073,
            )
        }
    }
    for j in 0..3 {
        a.board(
            v(0., 0.473 + j as f32 * 0.136, -0.95),
            1.534,
            0.071,
            0.11,
            CANE,
        )
    }
    for i in 0..12 {
        let z = i as f32 * 0.151 - 0.83;
        a.board(v(0., 0.413, z), 1.397, 0.142, 0.073, TIMBER);
        for s in [-1., 1.] {
            let col = if i <= 4 {
                FLAX
            } else if i == 5 || i == 10 {
                CLAY
            } else if i == 6 || i == 11 {
                LINEN
            } else {
                INDIGO
            };
            let p = v(s * 0.356, 0.467, z);
            a.rod(p - X * 0.336, p + X * 0.336, 0.078, col, CORD)
        }
    }
    for s in [-1., 1.] {
        pillow(a, v(s * 0.367, 0.624, -0.679), 0.302, LINEN);
        for j in 0..10 {
            let z = 0.82 - j as f32 * 0.104;
            let colour = if j == 1 || j == 7 {
                CLAY
            } else if j == 0 || j == 6 {
                LINEN
            } else {
                INDIGO
            };
            let a0 = v(s * 0.511, 0.531, z);
            let b0 = v(s * 0.766, 0.482, z);
            let c0 = v(s * (0.806 + 0.017 * (j as f32).sin()), 0.28, z);
            a.sheet([a0, b0, b0 + Z * 0.108, a0 + Z * 0.108], colour, CORD);
            a.sheet([b0, c0, c0 + Z * 0.108, b0 + Z * 0.108], colour, CORD);
        }
    }
}
fn canopy(a: &mut Art) {
    for s in [-1., 1.] {
        for t in [-1., 1.] {
            let p = v(0.89 * s, 0., 1.062 * t);
            a.foot(p, 2.15, 0.04);
            let belt = p + v(-0.053 * s, 0.922, -0.069 * t);
            for j in -2..=2 {
                let g = j as f32;
                let wing = if j <= 0 { X * 0.211 * s } else { Z * 0.223 * t };
                let q = p - wing * g.abs() + Y * 2.017;
                let knot = belt + wing * g * 0.058;
                a.cable(q, knot, 0.013);
                a.cable(knot, p - wing * g.abs() * 0.236 + Y * 0.075, 0.009);
                if a.fine && j < 2 {
                    let r = if j == -1 {
                        p + Y * 2.017
                    } else if j == 0 {
                        p - Z * 0.223 * t + Y * 2.017
                    } else {
                        p - wing * (g + 1.).abs() + Y * 2.017
                    };
                    let b = q.lerp(knot, 0.72);
                    let c = r.lerp(knot, 0.71);
                    a.sheet([q, r, c, b], LINEN, CORD)
                }
            }
            a.knot(belt, Y, 0.096);
        }
        a.pole(v(0.89 * s, 2.036, -1.139), v(0.89 * s, 2.036, 1.139), 0.036);
        a.pole(
            v(-0.953, 2.036, 1.062 * s),
            v(0.953, 2.036, 1.062 * s),
            0.036,
        );
    }
    // The long front is left open. Mesh curtains use real gaps so foliage
    // still shows through them in either camera.
    let n = a.n(16, 7);
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let z = 2. * t - 1.;
        let h = 0.133 + t * 1.89;
        for s in [-1., 1.] {
            a.cable(
                v(s * 0.896, 0.119, z * 1.06),
                v(s * 0.896, 2.012, z * 1.06),
                0.0042,
            );
            a.cable(v(s * 0.896, h, -1.053), v(s * 0.896, h, 1.053), 0.0042)
        }
        a.cable(v(-0.893, h, -1.064), v(0.893, h, -1.064), 0.005);
        a.cable(
            v(0.893 * z, 0.127, -1.064),
            v(0.893 * z, 2.026, -1.064),
            0.005,
        );
        if i > 0 {
            let point = |x: f32, y: f32| {
                v(
                    0.938 * x,
                    2.056 + 0.207 * (1. - x.abs()) - 0.097 * (1. - y * y),
                    1.119 * y,
                )
            };
            for s in [-1., 1.] {
                let prev = z - 2. / n as f32;
                a.sheet(
                    [point(0., z), point(s, z), point(s, prev), point(0., prev)],
                    if i == n || i == 1 { INDIGO } else { LINEN },
                    CORD,
                )
            }
        }
    }
}
// A single folded leaf, with a drooping tip and alternating torn edges.
// Three transitions along its midrib prevent an angular billboard profile.
fn frond(a: &mut Art, root: Vec3, tip: Vec3, axis: Vec3, width: f32, key: f32) {
    let n = a.n(8, 4);
    let arch = |u: f32| root.lerp(tip, u) + Y * (0.099 * (PI * u).sin());
    let hue = seed(key * 1.051);
    let c = MOSS.lerp(CANE, 0.191 + 0.576 * hue) * (0.767 + 0.392 * seed(key + 0.71));
    for side in [-1., 1.] {
        let rim = |i: u32| {
            let u = i as f32 / n as f32;
            let f = if i == n {
                0.19
            } else {
                0.837 + 0.178 * (u * PI).sin()
            };
            arch(u)
                + axis * (side * width * f * (0.833 + 0.214 * seed(key + 0.813 * i as f32 + side)))
                - Y * (0.024 + u * 0.037)
        };
        for i in 0..n {
            let u = i as f32 / n as f32;
            let next = (i + 1) as f32 / n as f32;
            let p = arch(u);
            let q = arch(next);
            a.sheet(
                [p, q, rim(i + 1), rim(i)],
                c * (0.93 + 0.07 * side + 0.055 * seed(u + key)),
                CORD,
            );
            if a.fine && i % 2 == 0 {
                let b = p.lerp(rim(i + 1), 0.971) + Y * 0.003;
                a.rod(p + Y * 0.002, b, 0.0035, c * 1.43, CORD)
            }
            if a.fine && side > 0. {
                a.rod(p, q, 0.009 * (1. - u * 0.671), CANE, CORD)
            }
        }
    }
}
fn leaf_hut(a: &mut Art) {
    for x in [-1.076, 1.076] {
        let ridge = v(x, 2.081, -0.295);
        for s in [-1., 1.] {
            let p = v(x, -0.041, 1.09 * s);
            let g = v(x, if s < 0. { 0.443 } else { 1.546 }, p.z);
            a.pole(p, g, 0.057);
            a.knot(g, Y, 0.059);
            a.beam(g, ridge, 0.095, 0.098, BARK);
            if s > 0. {
                a.pole(v(x, 1.011, 1.09), g.lerp(ridge, 0.438), 0.035)
            }
        }
    }
    a.pole(v(-1.364, 2.092, -0.295), v(1.364, 2.092, -0.295), 0.082);
    for s in [-1., 1.] {
        let start = v(0., 2.14, -0.295);
        let end = v(0., if s < 0. { 0.392 } else { 1.484 }, s * 1.261);
        let rows = if s < 0. { 4 } else { 3 };
        let strip = |j: i32| start.lerp(end, j as f32 / rows as f32);
        for i in 0..rows {
            let p = strip(i);
            let q = strip(i + 1);
            let w = X * 1.23;
            a.pole(q - w, q + w, 0.045);
            a.sheet([p - w, p + w, q + w, q - w], MOSS * 0.624, CORD);
            let cols = if a.fine { 12 } else { 9 };
            for j in 0..cols {
                let key = (j + cols * i) as f32 * 1.117 + s * 21.;
                let left = j as f32 / (cols - 1) as f32 - 0.5;
                let base = p + X * (left * 2.303) + Y * (0.081 - 0.012 * i as f32);
                let over = if i + 1 == rows { 0.062 } else { 0.149 };
                let tip = q + X * (left * 2.35 + 0.052 * (seed(key) - 0.5)) + Z * (s * over)
                    - Y * (0.055 + 0.056 * seed(2. + key));
                frond(a, base, tip, X, if a.fine { 0.151 } else { 0.203 }, key)
            }
        }
    }
    for x in [-1.046, 1.046] {
        a.knot(v(x, 2.142, -0.296), X, 0.107)
    }
}
fn awning(a: &mut Art) {
    let at = |u: f32, w: f32| {
        v(
            u * 1.356,
            1.883 + 0.36 * w - 0.166 * (1. - u * u) * (1. - w * w) + 0.036 * (u * PI * 7.).cos(),
            w * 1.148,
        )
    };
    for s in [-1., 1.] {
        for d in [-1., 1.] {
            let q = at(s * 0.929, d * 0.903);
            a.foot(q.with_y(0.), q.y + 0.13, 0.062);
            a.pole(q - Y * 0.398, q - Y * 0.075 - Z * d * 0.377, 0.036);
        }
        a.pole(
            at(-0.99, s * 0.92) - Y * 0.065,
            at(0.99, s * 0.92) - Y * 0.065,
            0.065,
        );
        a.pole(
            at(s * 0.925, -0.962) - Y * 0.038,
            at(s * 0.925, 0.962) - Y * 0.038,
            0.054,
        );
    }
    let slices = a.n(42, 14);
    let n = a.n(8, 4);
    for i in 0..slices {
        let x = i as f32 * 2. / slices as f32 - 1.;
        let r = x + 2. / slices as f32;
        let band = (i * 14 / slices) % 7;
        let col = match band {
            0 | 6 => INDIGO,
            1 => CANE,
            _ => LINEN,
        };
        for j in 0..n {
            let z = j as f32 * 2. / n as f32 - 1.;
            let w = z + 2. / n as f32;
            a.sheet([at(x, z), at(r, z), at(r, w), at(x, w)], col, CORD)
        }
        let drop = Y * (0.171 + 0.044 * (x * PI * 14.).cos());
        let p = at(x, 1.);
        let q = at(r, 1.);
        a.sheet([p, q, q - drop, p - drop], col, CORD);
        if a.fine && i % 3 == 0 {
            a.cable(p - drop, p - drop - Y * 0.082, 0.009)
        }
    }
}
fn partition(a: &mut Art, hide: bool) {
    let w = if hide { 1.039 } else { 0.91 };
    let h = if hide { 1.31 } else { 1.89 };
    let center = Y * h;
    for s in [-1., 1.] {
        let q = X * w * s;
        a.foot(q, h + 0.123, 0.047);
        a.beam(
            q - Z * 0.361 - Y * 0.017,
            q + Z * 0.361 - Y * 0.017,
            0.095,
            0.105,
            BARK,
        );
        a.pole(q + Y * 0.418, q + Z * 0.274, 0.023);
    }
    a.pole(center - X * (w + 0.116), center + X * (w + 0.116), 0.047);
    if hide {
        a.pole(
            Y * 0.137 - X * (w + 0.078),
            Y * 0.137 + X * (w + 0.078),
            0.043,
        );
        let pt = |x: f32, y: f32| {
            let scallop = (x * 5.413 + 1.17).cos().abs() * x.abs();
            let notch = (y * 3.93 + 0.247).sin().abs() * y.abs();
            v(
                x * (w - 0.112 - 0.195 * notch),
                0.716 + y * (0.481 - 0.138 * scallop),
                0.073 * (x * 4.7 + y).sin() + 0.082 * (1. - x * x),
            )
        };
        let n = a.n(18, 8) as i32;
        for i in 0..n {
            let x = 2. * i as f32 / n as f32 - 1.;
            let r = x + 2. / n as f32;
            for j in 0..n {
                let y = 2. * j as f32 / n as f32 - 1.;
                let u = y + 2. / n as f32;
                let f = (x * 3.177 + y * 0.491).cos();
                let c = BARK.lerp(
                    CANE,
                    (f * f * 0.516 + 0.218) * (0.886 + 0.146 * seed(x + y)),
                );
                a.sheet([pt(x, y), pt(r, y), pt(r, u), pt(x, u)], c, CORD);
            }
            if i % 2 == 0 {
                a.cable(pt(x, -1.), v(x * w, 0.132, 0.), 0.012);
                a.cable(pt(x, 1.), center + X * (x * w), 0.011);
                for s in [-1., 1.] {
                    a.cable(pt(s, x), v(s * w, 0.716 + x * 0.536, 0.), 0.01)
                }
            }
        }
    } else {
        let at = |x: f32, y: f32| {
            v(
                x * (w - 0.073),
                0.137 + y * (h - 0.228) + 0.031 * (x * 4. * PI).cos(),
                0.105 * (x * PI * 6. + 0.135 * y).sin() + 0.041 * (1. - y),
            )
        };
        let n = a.n(48, 24);
        let bands = [0., 0.046, 0.071, 0.119, 0.772, 0.838, 0.862, 1.];
        for i in 0..n {
            let x = i as f32 * 2. / n as f32 - 1.;
            let r = x + 2. / n as f32;
            for (j, y) in bands.windows(2).enumerate() {
                let col = match j {
                    0 | 6 => INDIGO,
                    1 | 4 => CLAY,
                    2 | 5 => CANE,
                    _ => LINEN,
                };
                a.sheet(
                    [at(x, y[0]), at(r, y[0]), at(r, y[1]), at(x, y[1])],
                    col,
                    CORD,
                )
            }
            if i % (n / 12) == 0 {
                a.cable(at(x, 1.), center + X * (x * w), 0.014);
                a.hoop(center + X * (x * w), X, 0.063, 0.011, COPPER, METAL)
            }
        }
    }
}
pub(super) fn make(a: &mut Art, k: usize) {
    match k {
        20 => mat(a),
        21 => hammock(a),
        22 => net_bunk(a),
        23 => cot(a),
        24 => canopy(a),
        25 => {
            for i in 0..3 {
                let f = ray(i as f32 * TAU / 3.);
                a.pole(f * 0.277 - Y * 0.045, f * 0.146 + Y * 0.429, 0.044);
                a.knot(f * 0.226 + Y * 0.134, Y - f * 0.264, 0.045)
            }
            a.hoop(Y * 0.146, Y, 0.234, 0.02, COIR, CORD);
            a.vessel(
                O,
                &[
                    (0.414, 0.255),
                    (0.432, 0.312),
                    (0.486, 0.333),
                    (0.511, 0.312),
                ],
                TIMBER,
                OAK,
            );
            a.hoop(Y * 0.484, Y, 0.325, 0.013, INDIGO, CORD);
            a.rod(Y * 0.509, Y * 0.516, 0.298, CANE, CUT)
        }
        26 => leaf_hut(a),
        27 => awning(a),
        28 => partition(a, true),
        29 => partition(a, false),
        _ => unreachable!(),
    }
}
