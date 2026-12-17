//! Socket origins match the light positions reported to the renderer. Holders,
//! ceramic reflectors and handles remain still, wicks move with the air.
use super::*;
fn bowl(a: &mut Art, p: Vec3, r: f32) {
    a.lathe(
        p,
        Y,
        &[
            (-r * 1.52, r * 0.427),
            (-r * 1.34, r * 0.593),
            (-r * 0.917, r),
            (-r * 0.873, r * 1.05),
            (-r * 0.828, r * 0.954),
            (-r * 1.12, r * 0.612),
        ],
        a.n(16, 9),
        IRON,
        METAL,
        true,
    );
    a.hoop(p - Y * r * 0.904, Y, r, 0.022, COPPER, METAL);
    a.rod(p - Y * r * 1.15, p - Y * r * 0.797, r * 0.368, BARK, ROCK)
}
fn lantern(a: &mut Art, p: Vec3, r: f32, h: f32, iron: bool) {
    let col = if iron { IRON } else { INDIGO };
    let rim = if iron { COPPER } else { CANE };
    let n = if iron { 6 } else { 4 };
    a.lathe(
        p,
        Y,
        &[
            (-h - 0.082, r * 0.778),
            (-h - 0.043, r * 1.086),
            (-h, r * 1.075),
            (-h + 0.031, r * 0.824),
        ],
        a.n(12, 8),
        col,
        METAL,
        true,
    );
    for i in 0..n {
        let f = ray(TAU * (i as f32 + 0.5) / n as f32);
        a.rod(p + f * r - Y * h, p + f * r + Y * h, 0.016, col, METAL);
        if a.fine {
            let g = p + f * r;
            a.bead(g - Y * (h - 0.017), Y, 0.024, 0.023, rim, METAL);
            if iron {
                let b = ray(TAU * (i as f32 + 1.5) / n as f32);
                a.rod(
                    g - Y * (h * 0.934),
                    p + b * r + Y * (h * 0.924),
                    0.007,
                    COPPER,
                    METAL,
                )
            }
        }
    }
    for s in [-1., 1.] {
        a.hoop(p + Y * s * h * 0.958, Y, r, 0.014, rim, METAL)
    }
    let top = p + Y * h;
    a.lathe(
        top,
        Y,
        &[
            (-0.028, r * 0.98),
            (0.013, r * 1.317),
            (0.039, r * 1.29),
            (0.063, r * 0.984),
            (0.131, r * 0.511),
            (0.144, r * 0.457),
            (0.182, r * 0.523),
            (0.194, r * 0.481),
        ],
        a.n(12, 8),
        col,
        METAL,
        true,
    );
    a.hoop(top + Y * 0.017, Y, r * 1.284, 0.012, rim, METAL);
    a.hoop(top + Y * 0.206, Z, 0.054, 0.012, COPPER, METAL);
    a.rod(p - Y * h, p - Y * 0.075, r * 0.411, BARK, METAL)
}
pub(super) fn make(a: &mut Art, k: usize) {
    let h = lamp(k);
    let p = Y * h;
    match k {
        30 => {
            for j in 0..3 {
                let d = ray(TAU * j as f32 / 3.);
                a.pole(d * 0.315 - Y * 0.046, d * 0.034 + Y * 0.49, 0.043)
            }
            a.pole(-Y * 0.05, p - Y * 0.141, 0.055);
            for y in [0.328, 0.516, 1.128, 1.267] {
                a.knot(Y * y, Y, if y < 0.35 { 0.096 } else { 0.065 })
            }
            bowl(a, p, 0.164);
            for j in 0..7 {
                let d = ray(j as f32 * TAU / 7.);
                a.rod(
                    p + d * 0.079 - Y * 0.273,
                    p + d * 0.194 - Y * 0.067,
                    0.019,
                    CANE,
                    OAK,
                )
            }
        }
        31 => {
            // Tall split plank with a small iron bracket and beaten brass back.
            let board = -Z * 0.257;
            a.beam(board - Y * 0.078, board + Y * 1.576, 0.098, 0.275, BARK);
            a.bead(
                board + Y * 1.176 + Z * 0.064,
                Y,
                0.261,
                0.144,
                COPPER,
                METAL,
            );
            a.beam(board + Y * 0.922, Y * 0.922, 0.085, 0.081, TIMBER);
            a.iron(board + Y * 0.71, Y * 0.911, 0.021);
            a.pegs(board + Y * 1.49 + Z * 0.05, board + Y * 0.568 + Z * 0.05);
            bowl(a, p, 0.17);
            a.beam(board - X * 0.332, board + X * 0.332, 0.191, 0.092, BARK);
        }
        32 => {
            for i in 0..3 {
                let f = ray(TAU * i as f32 / 3. + PI * 0.5);
                a.pole(f * 0.355 - Y * 0.05, f * 0.112 + Y * 0.755, 0.043)
            }
            a.hoop(Y * 0.377, Y, 0.261, 0.021, COPPER, METAL);
            a.rod(Y * 0.627, Y * 0.771, 0.147, BARK, OAK);
            lantern(a, p, 0.142, 0.186, false)
        }
        33 => {
            a.vessel(
                O,
                &[
                    (-0.017, 0.143),
                    (0.042, 0.199),
                    (0.167, 0.256),
                    (0.225, 0.251),
                    (0.243, 0.218),
                    (0.216, 0.189),
                ],
                INDIGO,
                ROCK,
            );
            a.hoop(Y * 0.195, Y, 0.249, 0.014, COPPER, METAL);
            a.hoop(Y * 0.465, Y, 0.127, 0.016, COIR, CORD);
            for i in 0..7 {
                let d = ray(TAU * i as f32 / 7.);
                a.cable(d * 0.243 + Y * 0.215, d * 0.127 + Y * 0.464, 0.011)
            }
            a.hoop(Y * 0.584, Z, 0.125, 0.015, COIR, CORD)
        }
        34 => {
            a.vessel(
                O,
                &[
                    (-0.04, 0.272),
                    (0.051, 0.334),
                    (0.127, 0.388),
                    (0.227, 0.426),
                    (0.303, 0.416),
                    (0.312, 0.351),
                    (0.204, 0.327),
                    (0.139, 0.229),
                ],
                CLAY,
                ROCK,
            );
            a.hoop(Y * 0.279, Y, 0.429, 0.024, INDIGO, ROCK);
            a.hoop(Y * 0.133, Y, 0.39, 0.014, FLAX, CORD);
            for i in 0..10 {
                let d = i as f32 * 2.399;
                let q = ray(d) * (0.23 * seed(d + 0.13).sqrt()) + Y * (0.24 + 0.021 * seed(d));
                a.bead(q, Y, 0.079, 0.105, v(0.78, 0.164, 0.037), 109.)
            }
        }
        35 => {
            // Bronze reflector. The two leaves of the shield sit behind
            // the oil cup rather than clipping through the centre of it.
            let k = Y * 0.502;
            for i in -5..=5 {
                let step = |j: i32| {
                    let angle = j as f32 * 0.211;
                    let w = v(angle.sin(), 0., -angle.cos());
                    let q = k + w * 0.447;
                    (q - Y * 0.417, q + Y * (0.49 + 0.154 * angle.cos()))
                };
                let (l, b) = step(i);
                let (r, d) = step(i + 1);
                a.sheet([l, r, d, b], COPPER * 0.893, METAL);
                a.iron(b, d, 0.015);
                a.iron(l, r, 0.022);
                if i % 3 == 0 {
                    a.rod(l, b, 0.018, IRON, METAL)
                }
            }
            for x in [-0.353, 0.353] {
                a.pole(v(x, -0.028, -0.333), v(x, 0.551, -0.318), 0.046);
                a.beam(
                    v(x, -0.011, -0.434),
                    v(x, -0.011, 0.291),
                    0.102,
                    0.104,
                    BARK,
                );
            }
            a.board(Y * 0.121, 1.068, 0.411, 0.132, BARK);
            a.rod(Y * 0.14, Y * 0.328, 0.121, COPPER, METAL);
            bowl(a, p, 0.235)
        }
        36 => {
            let post = -Z * 0.367;
            a.foot(post, 2.227, 0.067);
            a.beam(post + Y * 2.104, v(0., 2.104, 0.237), 0.107, 0.128, TIMBER);
            a.beam(post + Y * 1.728, v(0., 2.063, -0.064), 0.068, 0.095, BARK);
            for x in [-0.33, 0.33] {
                a.beam(
                    post + X * x - Y * 0.039,
                    post + Y * 0.538,
                    0.078,
                    0.085,
                    CANE,
                )
            }
            a.hoop(Y * 2.021, X, 0.083, 0.014, COPPER, METAL);
            lantern(a, p, 0.154, 0.218, false)
        }
        37 => {
            a.vessel(
                O,
                &[
                    (-0.026, 0.193),
                    (0.009, 0.224),
                    (0.093, 0.227),
                    (0.182, 0.204),
                    (0.241, 0.152),
                ],
                IRON,
                METAL,
            );
            a.hoop(Y * 0.127, Y, 0.216, 0.012, COPPER, METAL);
            for s in [-1., 1.] {
                let x = X * s;
                let q = x * 0.256 + Y * 0.289;
                let b = x * 0.277 + Y * 0.772;
                a.iron(x * 0.135 + Y * 0.155, q, 0.024);
                a.iron(q, b, 0.024);
                a.iron(b, x * 0.073 + Y * 0.907, 0.024);
                a.bead(b, Z, 0.025, 0.039, COPPER, METAL)
            }
            lantern(a, p, 0.165, 0.216, true);
        }
        _ => unreachable!(),
    }
}
pub(super) fn glow(a: &mut Art, k: usize, t: f32) {
    let h = lamp(k);
    let f = (t * 4.76).cos() * 0.053 + (t * 7.1).sin() * 0.026;
    let p = Y * h;
    let core = v(2.81, 1.14, 0.212) * (1. + f);
    if matches!(k, 30 | 31 | 34 | 35) {
        let n = a.n(4, 2);
        let width = if k == 34 { 0.158 } else { 0.061 };
        for i in 0..n {
            let phase = TAU * i as f32 / n as f32;
            let root = p + ray(phase) * width - Y * if k == 35 { 0.173 } else { 0.107 };
            let scale = 1. + 0.23 * (t * 6.2 + phase).sin();
            let d = v(
                0.241 * (phase + t * 4.).cos() + 0.171,
                1.,
                0.211 * (phase - t * 3.).sin(),
            )
            .normalize();
            let c = v(2.41, 0.477, 0.034) * (0.871 + 0.127 * (phase + t * 4.).cos());
            a.lathe(
                root,
                d,
                &[
                    (0., 0.024),
                    (0.059, 0.061),
                    (0.139 * scale, 0.042),
                    (0.249 * scale, 0.005),
                ],
                a.n(7, 4),
                c,
                GLOW,
                true,
            )
        }
        a.bead(p + Y * f * 0.29, Y, 0.161, width * 1.13, core, GLOW);
    } else {
        let r = if k == 33 { 0.134 } else { 0.095 };
        a.lathe(
            p,
            Y,
            &[
                (-0.166, r * 0.67),
                (-0.121, r),
                (-0.047, r * 1.068),
                (0.045, r),
                (0.129, r * 0.754),
                (0.175, r * 0.606),
            ],
            a.n(16, 8),
            core,
            GLOW,
            true,
        );
        if a.fine {
            for j in 0..5 {
                let d = ray(TAU * j as f32 / 5.);
                let q = p + d * r;
                a.rod(
                    q - Y * 0.117,
                    p + d * r * 1.068 - Y * 0.046,
                    0.006,
                    LINEN * 2.4,
                    GLOW,
                );
            }
        }
    }
}
