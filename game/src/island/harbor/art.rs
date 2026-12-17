use super::*;
use crate::island::{harbor::Site, voyage, Camera};
const TIN: Vec3 = Vec3::new(0.034, 0.258, 0.232);
const SIGNAL: Vec3 = Vec3::new(0.86, 0.091, 0.029);
const LINEN: Vec3 = Vec3::new(0.88, 0.746, 0.534);
const NIGHT: Vec3 = Vec3::new(0.03, 0.055, 0.086);
const OAK: Vec3 = Vec3::new(0.415, 0.227, 0.109);
const BRASS: Vec3 = Vec3::new(0.89, 0.492, 0.164);

pub(in crate::island) fn draw(m: &mut Mesh, c: Camera, s: Site, covered: bool, op: f32) {
    let water = if matches!(s.k, 278 | 280) {
        voyage::level(s.p, c)
    } else {
        0.
    };
    let mut r = Yard {
        m,
        p: s.p + Y * water,
        side: s.side(),
        right: s.right(),
        g: 0.,
        h: 0.,
        water,
        open: false,
        seed: (s.p.x * 0.52 + s.p.z * 0.7).sin(),
    };
    let age = c.t - op;
    let ring = if (0.0..3.).contains(&age) {
        (age * 10.).sin() * (-age * 1.28).exp()
    } else {
        0.
    };
    let lift = if (0.0..4.).contains(&age) {
        (age * PI * 0.25).sin()
    } else {
        0.
    };
    match s.k {
        254 | 266..=269 | 276 | 277 => landing(&mut r, s),
        255..=260 => boatyard(&mut r, s.k, c.t, lift),
        270..=275 => rig(&mut r, s.k, lift),
        278..=280 | 282 => mark(&mut r, s.k, c, covered, ring),
        281 | 283 => streamer(&mut r, c, s, s.k == 281),
        284 | 285 => signal(&mut r, s.k, ring, lift),
        286 | 287 => beacon(&mut r, s.k == 287, c, covered),
        288 | 289 => chart(&mut r, s.k),
        300..=343=>collection(&mut r,s,c),
        _ => {}
    }
}

fn sag(r: &mut Yard, a: Vec3, b: Vec3, d: f32, w: f32) {
    let mut last = a;
    for j in 1..=8 {
        let t = j as f32 / 8.;
        let q = a.lerp(b, t) - Y * (4. * t * (1. - t) * d);
        r.tie(last, q, w, TWINE);
        last = q;
    }
}

fn landing(r: &mut Yard, s: Site) {
    let e = s.dims();
    let stair = matches!(s.k, 266 | 267);
    let float = matches!(s.k, 268 | 277);
    let plank_count = if stair { 10 } else { 14 };
    let width = 2. * e.z / plank_count as f32;
    let h = |z| s.height(z) - s.p.y;
    for j in 0..plank_count {
        let z = -e.z + width * (j as f32 + 0.5);
        let p = vec3(0., h(z) - 0.043, z);
        let col = if s.k == 254 && j % 3 == 0 {
            TIN
        } else {
            OAK * (0.97 + 0.13 * (j as f32 * 9.2 + r.seed).sin())
        };
        r.board(p - X * e.x, p + X * e.x, width - 0.008, 0.083, col);
        for sign in [-1., 1.] {
            if stair && j > 0 && s.k == 266 && sign < 0. {
                let q = p - Z * width * 0.48 + Y * 0.095;
                r.board(
                    q - X * (e.x - 0.068),
                    q + X * (e.x - 0.068),
                    0.034,
                    0.151,
                    WALNUT,
                );
            }
            if j % 2 == 0 || stair {
                let q = p + X * sign * (e.x - 0.13);
                r.tube(q + Y * 0.04, q + Y * 0.045, 0.02, 0.017, IRON, POLISHED, 6);
            }
        }
    }
    for sign in [-1., 1.] {
        let a = vec3(sign * (e.x - 0.107), h(-e.z), -e.z);
        let b = vec3(a.x, h(e.z), e.z);
        r.board(a - Y * 0.12, b - Y * 0.12, 0.143, 0.146, WALNUT);
        if float {
            for u in [0.136, 0.864] {
                let centre = a.lerp(b, u) - X * sign * 0.134 - Y * 0.38;
                let p = centre - Z * 0.39;
                let q = centre + Z * 0.39;
                r.tube(p, q, 0.238, 0.238, TIN, WOOD_GRAIN, 12);
                for t in [0.14, 0.86] {
                    let hoop = p.lerp(q, t);
                    r.metal(hoop - Z * 0.031, hoop + Z * 0.031, 0.247, IRON);
                }
            }
            for p in [a + Z * 0.21, b - Z * 0.21] {
                let post = p - X * sign * 0.033;
                r.rod(post - Y * 0.24, post + Y * 0.237, 0.069, WALNUT);
                r.lash(post + Y * 0.14, 0.078);
                r.band(post + Y * 0.22, 0.087, 0.046, BRASS);
            }
        } else if s.k == 269 {
            let rail = Y * 0.045 - X * sign * 0.21;
            r.board(a + rail, b + rail, 0.137, 0.164, TIN);
            for j in 0..9 {
                let from = a.lerp(b, (j as f32 + 0.5) / 9.) + Y * 0.048;
                let p = from - X * sign * 0.151;
                r.metal(p, p - X * sign * 0.19, 0.053, COPPER);
                if sign > 0. {
                    let axis = from.with_x(0.);
                    r.tube(
                        axis - X * 0.792,
                        axis + X * 0.792,
                        0.069,
                        0.069,
                        CANE,
                        WOOD_GRAIN,
                        10,
                    );
                }
            }
        } else if s.k == 254 {
            for j in 0..6 {
                let p = a.lerp(b, (j as f32 + 0.5) / 6.) - X * sign * 0.11;
                r.board(p - X * 0.13, p + X * 0.13, 0.08, 0.08, CANE);
            }
        } else {
            let high = if s.k == 267 { 0.63 } else { 0.79 };
            let p = a + Z * 0.14;
            let q = b - Z * 0.14;
            let qh = if s.k == 267 { 0.33 } else { high };
            r.rod(p - Y * 0.10, p + Y * high, 0.05, OAK);
            r.rod(q - Y * 0.10, q + Y * qh, 0.05, OAK);
            if s.k == 276 {
                sag(r, p + Y * high, q + Y * qh, 0.17, 0.025)
            } else {
                r.rod(p + Y * high, q + Y * qh, 0.052, TIN)
            }
            for (point, y) in [(p, high), (q, qh)] {
                r.lash(point + Y * (y - 0.055), 0.061);
                r.band(point + Y * (y + 0.015), 0.06, 0.038, COPPER);
            }
        }
    }
}

fn boatyard(r: &mut Yard, k: usize, t: f32, op: f32) {
    let long = k == 256;
    match k {
        255 | 256 => {
            let z = if long { 1.16 } else { 0.58 };
            r.board(
                -Z * (z + 0.15) + Y * 0.16,
                Z * (z + 0.15) + Y * 0.16,
                0.33,
                0.24,
                WALNUT,
            );
            for a in [-1., 1.] {
                let keel = Z * z * a;
                r.board(
                    keel - X * 0.92 + Y * 0.08,
                    keel + X * 0.92 + Y * 0.08,
                    0.26,
                    0.18,
                    OAK,
                );
                for d in [-1., 1.] {
                    let p = keel + X * 0.82 * d + Y * 0.11;
                    let q = keel + X * 0.47 * d + Y * if long { 1.08 } else { 0.48 };
                    r.board(p, q, 0.19, 0.21, OAK);
                    r.board(p - X * 0.63 * d, q, 0.1, 0.12, WALNUT);
                    r.board(
                        q - X * 0.13 * d - Y * 0.10,
                        q + X * 0.14 * d + Y * 0.126,
                        0.36,
                        0.096,
                        TIN,
                    );
                    r.metal(p - Z * 0.16, p + Z * 0.16, 0.045, BRASS);
                }
                if long {
                    r.board(
                        X * 0.92 * a - Z * z + Y * 0.2,
                        X * 0.92 * a + Z * z + Y * 0.2,
                        0.13,
                        0.13,
                        WALNUT,
                    )
                }
            }
        }
        257 => {
            for d in [-1., 1.] {
                for u in [-1., 1.] {
                    r.post(0.96 * d, 0.47 * u, 0., 0.7, 0.13, WALNUT);
                }
                r.board(
                    vec3(d * 0.96, 0.57, -0.59),
                    vec3(d * 0.96, 0.57, 0.59),
                    0.15,
                    0.18,
                    TIN,
                );
                r.metal(
                    vec3(0.93 * d, 0.65, 0.12),
                    vec3(0.93 * d, 1.07, 0.12),
                    0.05,
                    IRON,
                );
                r.band(vec3(0.93 * d, 1.065, 0.12), 0.092, 0.047, BRASS);
            }
            for j in -2..=2 {
                let p = vec3(0., 0.69, j as f32 * 0.237);
                r.board(p - X * 1.3, p + X * 1.3, 0.23, 0.099, OAK);
            }
            for j in 0..12 {
                let slat = |i: usize| {
                    let x = i as f32 / 6. - 1.;
                    vec3(1.19 * x, 0.88, -0.32 + (0.49 + op * 0.23) * x * x)
                };
                r.board(slat(j), slat(j + 1), 0.089, 0.22, CANE);
            }
            r.metal(-Z * 0.22 + Y * 0.86, -Z * 0.58 + Y * 0.86, 0.063, COPPER);
            r.rod(
                vec3(-0.27, 0.86 - op * 0.24, -0.58),
                vec3(0.27, 0.86 + op * 0.24, -0.58),
                0.045,
                WALNUT,
            );
        }
        258 => {
            for a in [-1., 1.] {
                let p = X * 1.28 * a;
                for d in [-1., 1.] {
                    let q = p + Z * 1.24 * d;
                    r.rod(q - Y * 0.03, q + Y * 2.25, 0.079, WALNUT);
                    r.lash(q + Y * 2.13, 0.09);
                    r.rod(q + Y * 1.68, q + Y * 2.12 - Z * 0.47 * d, 0.044, OAK);
                    r.rod(q + Y * 2.13, p + Y * 2.53, 0.047, OAK);
                }
                r.rod(p + Y * 2.13 - Z * 1.36, p + Y * 2.13 + Z * 1.36, 0.071, TIN);
                for j in 0..7 {
                    let sail = |j: usize, u: f32| {
                        let x = j as f32 * 0.40 - 1.4;
                        vec3(
                            x,
                            2.58 - 0.39 * u + (0.06 * (t * 1.7 + x).sin() - 0.25) * u * (1. - u),
                            a * 1.37 * u,
                        )
                    };
                    for v in 0..4 {
                        let u = v as f32 * 0.25;
                        let col = if j == 0 || j == 6 || v == 3 {
                            TIN
                        } else {
                            LINEN
                        };
                        r.sheet(
                            sail(j, u),
                            sail(j + 1, u),
                            sail(j + 1, u + 0.25),
                            sail(j, u + 0.25),
                            col,
                            BAKED,
                        );
                        r.sheet(
                            sail(j, u + 0.25),
                            sail(j + 1, u + 0.25),
                            sail(j + 1, u),
                            sail(j, u),
                            col * 0.7,
                            BAKED,
                        );
                    }
                }
            }
            r.rod(-X * 1.42 + Y * 2.53, X * 1.42 + Y * 2.53, 0.061, WALNUT);
            for i in 0..3 {
                let p = Y * (1.41 + 0.28 * i as f32) - Z * 1.21;
                r.tube(
                    p - X * 1.17,
                    p + X * 1.17,
                    0.126,
                    0.126,
                    if i == 1 { SIGNAL } else { LINEN },
                    BAKED,
                    12,
                );
                for d in [-1., 1.] {
                    r.tie(p + X * d * 0.72, p + X * d * 0.79, 0.138, TWINE);
                }
            }
        }
        259 => {
            for a in [-1., 1.] {
                r.post(0.89 * a, 0., -0.02, 1.61, 0.103, OAK);
                r.board(
                    vec3(0.89 * a, 0.07, -0.39),
                    vec3(0.89 * a, 0.07, 0.39),
                    0.17,
                    0.14,
                    WALNUT,
                );
                r.board(
                    X * a * 0.98 + Y * 0.22,
                    X * a * 0.98 + Y * 0.88 - Z * 0.32,
                    0.06,
                    0.09,
                    TIN,
                );
            }
            for y in [0.28, 1.45] {
                r.board(-X + Y * y, X + Y * y, 0.168, 0.135, TIN);
            }
            for j in 0..5 {
                let p = X * ((j as f32 - 2.) * 0.318) + Z * 0.13;
                let q = p + Y * (2.26 + 0.09 * (j as f32 * 1.93).sin()) - Z * 0.04;
                r.rod(p + Y * 0.1, q, 0.035, OAK);
                r.rod(q - X * 0.093, q + X * 0.093, 0.042, WALNUT);
                r.board(
                    p + Y * 0.035,
                    p + Y * 0.59,
                    0.224,
                    0.044,
                    if j % 2 == 0 { OAK } else { CANE },
                );
                r.board(p + Y * 0.12, p + Y * 0.217, 0.236, 0.049, SIGNAL);
                r.lash(p + Y * 0.65, 0.041);
            }
        }
        _ => {
            for d in [-1., 1.] {
                let p = X * 1.125 * d;
                r.board(
                    p - Z * 0.66 + Y * 0.09,
                    p + Z * 0.66 + Y * 0.09,
                    0.22,
                    0.18,
                    WALNUT,
                );
                for a in [-1., 1.] {
                    r.board(p + Z * 0.48 * a, p + Y * 2.28, 0.13, 0.13, OAK);
                }
                r.lash(p + Y * 2.17, 0.103);
                let pulley = p * 0.65 + Y * 1.94;
                r.tie(pulley, p * 0.65 + Y * 2.25, 0.024, TWINE);
                r.metal(pulley - Z * 0.047, pulley + Z * 0.047, 0.13, COPPER);
                r.tie(pulley, p * 0.65 + Y * 0.53, 0.025, TWINE);
            }
            r.board(
                vec3(-1.28, 2.27, 0.),
                vec3(1.28, 2.27, 0.),
                0.19,
                0.158,
                TIN,
            );
            for d in [-1., 1.] {
                sag(
                    r,
                    vec3(-0.73, 0.53, 0.04 * d),
                    vec3(0.73, 0.53, 0.04 * d),
                    0.33,
                    0.038,
                );
            }
        }
    }
}

fn rig(r: &mut Yard, k: usize, lift: f32) {
    match k {
        270 => {
            r.tube(-Y * 0.074, Y * 1.01, 0.165, 0.127, OAK, WOOD_GRAIN, 11);
            for y in [0.08, 0.27, 0.8, 0.98] {
                r.band(
                    Y * y,
                    if y > 0.4 { 0.147 } else { 0.176 },
                    0.052,
                    if y > 0.9 { BRASS } else { NIGHT },
                );
            }
            r.lash(Y * 0.725, 0.149);
            r.lash(Y * 0.67, 0.15);
            r.rod(-X * 0.197 + Y * 0.88, X * 0.197 + Y * 0.88, 0.044, TIN);
        }
        271 => {
            r.metal(Y * 0.012, Y * 0.057, 0.126, IRON);
            for a in [-1., 1.] {
                r.metal(
                    X * 0.054 * a + Y * 0.025,
                    X * 0.085 * a + Y * 0.164,
                    0.038,
                    BRASS,
                );
                r.tube(
                    Y * 0.157,
                    X * 0.302 * a + Y * 0.196,
                    0.053,
                    0.032,
                    COPPER,
                    POLISHED,
                    10,
                );
                r.orb(
                    X * 0.293 * a + Y * 0.196,
                    Vec3::splat(0.038),
                    BRASS,
                    POLISHED,
                );
            }
        }
        272 => {
            for a in [-1., 1.] {
                let p = X * 0.69 * a;
                r.rod(p - Y * 0.03, p + Y * 0.63, 0.098, OAK);
                r.band(p + Y * 0.6, 0.115, 0.059, BRASS);
                r.band(p + Y * 0.05, 0.132, 0.083, TIN);
                r.lash(p + Y * 0.48, 0.104);
            }
            for s in [-1., 1.] {
                let p = Z * 0.05 * s + Y * 0.508;
                sag(r, p - X * 0.693, p + X * 0.693, 0.105 + s * 0.030, 0.024);
            }
            r.band(Y * 0.48, 0.062, 0.104, COPPER);
        }
        273 => {
            r.rod(-X * 0.215 + Y * 0.075, X * 0.215 + Y * 0.075, 0.063, TIN);
            for a in [-1., 1.] {
                let lug = X * a * 0.146;
                r.metal(lug, lug + Y * 0.105, 0.043, COPPER);
                r.tie(lug + Y * 0.092, lug + Y * 0.058 + Z * 0.275, 0.019, TWINE);
                r.tie(
                    lug + Y * 0.058 + Z * 0.275,
                    lug * 0.48 - Y * 0.104 + Z * 0.398,
                    0.019,
                    TWINE,
                );
            }
            r.p += r.side * 0.436 - Y * 0.39;
            r.rod(Y * 0.025, Y * 0.285, 0.136, WALNUT);
            for i in 0..7 {
                let t = i as f32 / 6.;
                let w = 0.131 + 0.067 * (PI * t).sin();
                r.tube(
                    Y * (0.014 + 0.039 * i as f32),
                    Y * (0.052 + 0.039 * i as f32),
                    w,
                    w,
                    TWINE * (1. - 0.149 * (i % 2) as f32),
                    ROPE,
                    14,
                );
            }
            for i in 0..6 {
                let d = span(1., i, 6);
                r.tie(d * 0.116 + Y * 0.006, d * 0.201 + Y * 0.154, 0.014, WALNUT);
                r.tie(d * 0.201 + Y * 0.154, d * 0.116 + Y * 0.304, 0.014, WALNUT);
            }
        }
        274 => {
            for d in [-1., 1.] {
                let p = X * 0.59 * d - Z * 0.52;
                r.board(
                    p - Z * 0.26 + Y * 0.075,
                    p + Z * 0.89 + Y * 0.075,
                    0.221,
                    0.173,
                    OAK,
                );
                r.board(p, p + Y * 1.41, 0.142, 0.148, WALNUT);
                r.board(p + Z * 0.81, p + Y * 1.09, 0.127, 0.126, TIN);
            }
            let a = -Z * 0.52 + Y * 0.91;
            let pivot = -Z * 0.49 + Y * 2.83;
            let b = Z * 0.724 + Y * 2.127;
            r.rod(a - Y * 0.86, pivot, 0.123, OAK);
            r.board(a, b, 0.17, 0.18, TIN);
            for u in [0.1, 0.44, 0.86] {
                let p = a.lerp(b, u);
                r.metal(p, p + (b - a) * 0.022, 0.137, BRASS);
            }
            r.band(pivot, 0.152, 0.08, COPPER);
            r.lash(pivot - Y * 0.098, 0.137);
            r.lash(Y * 1.35 - Z * 0.509, 0.138);
            r.metal(a - X * 0.734, a + X * 0.734, 0.087, IRON);
            for sign in [-1., 1.] {
                r.tie(pivot + X * 0.08 * sign, b + X * 0.08 * sign, 0.021, TWINE);
                r.tie(pivot + X * 0.06 * sign, a + X * 0.57 * sign, 0.02, TWINE);
            }
            let hook = b - Y * (1.43 - lift * 1.05);
            r.metal(b - X * 0.137, b + X * 0.137, 0.135, COPPER);
            r.tie(b + Z * 0.129, hook + Z * 0.068, 0.02, TWINE);
            r.tie(b - Z * 0.129, hook - Z * 0.068, 0.02, TWINE);
            r.metal(hook - X * 0.043, hook + X * 0.043, 0.082, TIN);
            for j in 0..7 {
                let q = |i: usize| {
                    let (s, c) = (i as f32 * 0.69).sin_cos();
                    hook - Y * 0.164 + Y * 0.099 * c + X * 0.099 * s
                };
                r.metal(q(j), q(j + 1), 0.015, BRASS);
            }
        }
        _ => {
            r.board(
                -X * 0.65 + Y * 0.073,
                X * 0.65 + Y * 0.073,
                0.81,
                0.145,
                WALNUT,
            );
            let pivot = Y * 0.692;
            for s in [-1., 1.] {
                let p = X * 0.38 * s;
                r.board(p - Z * 0.343 + Y * 0.115, p + pivot, 0.131, 0.15, TIN);
                r.board(p + Z * 0.343 + Y * 0.115, p + pivot, 0.131, 0.15, TIN);
                r.metal(pivot + X * 0.241 * s, pivot + X * 0.301 * s, 0.274, COPPER);
            }
            r.metal(pivot - X * 0.527, pivot + X * 0.554, 0.068, IRON);
            for i in -5..=5 {
                let p = pivot + X * (i as f32 * 0.043);
                r.tie(
                    p - X * 0.021,
                    p + X * 0.021,
                    0.185,
                    TWINE * (0.95 + 0.066 * (i as f32 * 3.01).sin()),
                );
            }
            let p = pivot + X * 0.511;
            let a = Y * (lift * TAU).cos() + Z * (lift * TAU).sin();
            r.metal(p, p + a * 0.398, 0.03, BRASS);
            r.rod(p + a * 0.398, p + a * 0.398 + X * 0.132, 0.046, OAK);
        }
    }
}

fn bronze_bell(r: &mut Yard, p: Vec3, f: f32, ring: f32) {
    let axis = vec3(0.62 * ring, -1., 0.).normalize();
    let p = p + axis * 0.066 * f;
    r.metal(p - axis * 0.093 * f, p, 0.035 * f, IRON);
    for (y, z, a, b) in [
        (0., 0.06, 0.05, 0.134),
        (0.06, 0.227, 0.134, 0.153),
        (0.227, 0.312, 0.153, 0.224),
        (0.312, 0.333, 0.225, 0.225),
    ] {
        r.tube(
            p + axis * (f * y),
            p + axis * (f * z),
            a * f,
            b * f,
            BRASS,
            POLISHED,
            16,
        );
    }
    r.tube(
        p + axis * (f * 0.334),
        p + axis * (f * 0.341),
        0.195 * f,
        0.195 * f,
        IRON,
        POLISHED,
        16,
    );
    let q = p + axis * (f * 0.40) - X * (f * 0.26 * ring);
    r.metal(p + axis * 0.33 * f, q, 0.019 * f, COPPER);
    r.orb(q, Vec3::splat(0.051 * f), BRASS, POLISHED);
    r.tie(q, q - Y * 0.246 * f, 0.019 * f, TWINE);
    r.orb(q - Y * 0.239 * f, Vec3::splat(0.035 * f), SIGNAL, ROPE);
}

fn mark(r: &mut Yard, k: usize, c: Camera, closed: bool, ring: f32) {
    if matches!(k, 279 | 282) {
        let high = if k == 279 { 1.76 } else { 1.78 };
        r.rod(-Y * 3.45, Y * high, 0.082, OAK);
        for i in -3..9 {
            let p = Y * (i as f32 * 0.191);
            if k == 282 {
                r.board(
                    p,
                    p + Y * 0.191,
                    0.181,
                    0.114,
                    if i % 2 == 0 { LINEN } else { SIGNAL },
                );
                for q in 0..4 {
                    let m = p + Y * (0.02 + q as f32 * 0.0477);
                    let w = if q == 0 { 0.147 } else { 0.084 };
                    r.board(
                        m - X * w + Z * 0.065,
                        m + X * w + Z * 0.065,
                        0.069,
                        0.019,
                        NIGHT,
                    );
                    r.board(
                        m - X * w - Z * 0.065,
                        m + X * w - Z * 0.065,
                        0.069,
                        0.019,
                        NIGHT,
                    );
                }
            } else if i % 2 == 0 {
                r.band(p, 0.088, 0.174, LINEN);
            }
        }
        if k == 279 {
            r.tube(Y * 1.72, Y * 2.25, 0.159, 0.019, SIGNAL, BAKED, 14);
            r.band(Y * 1.858, 0.135, 0.071, LINEN);
        } else {
            r.band(Y * 1.756, 0.136, 0.072, TIN);
        }
        return;
    }
    let radar = k == 278;
    let a = if radar { 0.333 } else { 0.444 };
    let col = if radar { SIGNAL } else { TIN };
    r.tie(-Y * 2.19, -Y * 0.216, 0.023, IRON);
    r.tube(-Y * 0.38, Y * 0.008, 0.145, a, col, BAKED, 14);
    r.tube(Y * 0.008, Y * 0.358, a, a * 0.77, col, BAKED, 14);
    r.band(Y * 0.014, a + 0.011, 0.06, NIGHT);
    r.band(Y * 0.186, a * 0.909, 0.093, LINEN);
    r.band(Y * 0.34, a * 0.8, 0.058, COPPER);
    if radar {
        r.rod(Y * 0.35, Y * 0.983, 0.051, LINEN);
        for i in 0..4 {
            let d = span(1., i, 4);
            r.metal(Y * 0.35 + d * 0.231, Y * 0.91 + d * 0.091, 0.019, BRASS);
        }
        r.band(Y * 0.91, 0.135, 0.048, TIN);
        light(r, Y * 1.116, 0.173, c, closed);
    } else {
        for a in [-1., 1.] {
            r.rod(
                Y * 0.33 + X * 0.284 * a,
                Y * 1.519 + X * 0.22 * a,
                0.041,
                COPPER,
            );
            r.metal(X * 0.26 * a + Y * 0.526, Y * 0.53, 0.032, BRASS);
        }
        r.board(
            Y * 1.49 - X * 0.28,
            Y * 1.49 + X * 0.28,
            0.119,
            0.086,
            LINEN,
        );
        bronze_bell(r, Y * 1.476, 0.845, ring);
        r.tube(Y * 1.537, Y * 1.698, 0.294, 0.04, SIGNAL, BAKED, 10);
    }
}

// The sock and pennant use the actual weather heading. Cloth narrows toward
// the leech and hangs down as the wind dies away.
fn streamer(r: &mut Yard, c: Camera, s: Site, sock: bool) {
    let [wx, wz, w, _] = c.sky.uniform()[0];
    let wind = vec3(wx, 0., wz).normalize_or_zero();
    let direction = vec3(s.right().dot(wind), 0., s.side().dot(wind)).normalize_or_zero();
    let d = if direction == O { Z } else { direction };
    let across = Y.cross(d);
    let w = w.clamp(0., 1.);
    let point = |t: f32| {
        let flutter = (t * 8. - c.t * (3.9 + 3.5 * w)).sin();
        Y * (2.32 - 0.78 * t * t * (1. - w) + 0.054 * t * flutter)
            + d * (0.11 + t * (0.55 + w * 1.06))
            + across * (0.113 * t * flutter)
    };
    r.rod(-Y * 0.03, Y * 2.62, 0.052, OAK);
    r.band(Y * 0.068, 0.126, 0.149, TIN);
    r.lash(Y * 2.151, 0.068);
    r.orb(Y * 2.631, Vec3::splat(0.078), BRASS, POLISHED);
    if sock {
        for j in 0..10 {
            let u = j as f32 * 0.1;
            let col = if j % 4 < 2 { SIGNAL } else { LINEN };
            for i in 0..9 {
                let edge = |t: f32, i: usize| {
                    let (a, b) = (TAU * i as f32 / 9.).sin_cos();
                    point(t) + (Y * a + across * b) * (0.222 - t * 0.137)
                };
                r.sheet(
                    edge(u, i),
                    edge(u + 0.1, i),
                    edge(u + 0.1, i + 1),
                    edge(u, i + 1),
                    col,
                    BAKED,
                );
                if j == 0 {
                    r.metal(edge(u, i), edge(u, i + 1), 0.012, BRASS);
                }
            }
        }
    } else {
        for j in 0..12 {
            let a = j as f32 / 12.;
            let b = a + 1. / 12.;
            let q = |t: f32| Y * (0.292 - t * 0.271);
            let color = if j == 3 || j == 4 { LINEN } else { SIGNAL };
            r.sheet(
                point(a) - q(a),
                point(b) - q(b),
                point(b) + q(b),
                point(a) + q(a),
                color,
                BAKED,
            );
            r.sheet(
                point(a) + q(a),
                point(b) + q(b),
                point(b) - q(b),
                point(a) - q(a),
                color * 0.90,
                BAKED,
            );
        }
    }
}

fn signal(r: &mut Yard, k: usize, ring: f32, lift: f32) {
    if k == 285 {
        for d in [-1., 1.] {
            let p = X * d * 0.522;
            r.board(
                p - Z * 0.411 + Y * 0.064,
                p + Z * 0.411 + Y * 0.064,
                0.197,
                0.13,
                WALNUT,
            );
            r.board(p + Z * 0.3, p + Y * 1.89, 0.133, 0.123, TIN);
            r.board(p - Z * 0.3, p + Y * 1.89, 0.133, 0.123, TIN);
            r.lash(p + Y * 1.76, 0.101);
            r.rod(p + Y * 1.32, p + Y * 1.89 - X * d * 0.40, 0.044, OAK);
        }
        r.board(
            Y * 1.881 - X * 0.646,
            Y * 1.881 + X * 0.646,
            0.24,
            0.15,
            OAK,
        );
        r.board(
            Y * 2.014 - X * 0.648,
            Y * 2.014 + X * 0.648,
            0.797,
            0.085,
            COPPER,
        );
        bronze_bell(r, Y * 1.829, 1.43, ring);
    } else {
        let p = Y * 1.44;
        for i in 0..3 {
            r.rod(span(0.398, i, 3), p - Y * 0.312, 0.054, OAK);
        }
        r.rod(Y * 0.71, p, 0.056, TIN);
        r.lash(Y * 1.07, 0.079);
        let n = (Z + Y * (lift * 0.47 + 0.15)).normalize();
        r.metal(p - n * 0.07, p + n * 0.069, 0.406, COPPER);
        r.tube(
            p + n * 0.064,
            p + n * 0.084,
            0.376,
            0.376,
            if lift > 0.2 {
                LINEN
            } else {
                vec3(0.72, 0.829, 0.835)
            },
            if lift > 0.2 { 110. } else { POLISHED },
            20,
        );
        r.metal(p - X * 0.438, p - X * 0.383, 0.054, BRASS);
        r.metal(p + X * 0.438, p + X * 0.383, 0.054, BRASS);
    }
}

fn light(r: &mut Yard, p: Vec3, a: f32, c: Camera, closed: bool) {
    r.band(p - Y * a, a, 0.17 * a, COPPER);
    let hot = 1. + 0.07 * (c.t * 6.4 + r.seed).sin();
    if closed {
        r.tube(p - Y * a, p + Y * a, 0.836 * a, 0.836 * a, NIGHT, BAKED, 12);
    } else {
        r.orb(
            p,
            vec3(0.54, 0.802, 0.54) * a,
            vec3(0.984, 0.548, 0.171) * hot,
            110.,
        );
        r.orb(
            p - Y * 0.364 * a,
            vec3(0.69, 0.386, 0.69) * a,
            vec3(0.878, 0.143, 0.023),
            109.,
        );
    }
    for i in 0..6 {
        let q = p + span(0.905 * a, i, 6);
        r.metal(q - Y * a, q + Y * a, 0.047 * a, TIN);
    }
    r.band(p + Y * a, a, 0.163 * a, TIN);
    r.tube(
        p + Y * a,
        p + Y * 1.41 * a,
        a * 1.27,
        a * 0.174,
        COPPER,
        POLISHED,
        12,
    );
}

fn beacon(r: &mut Yard, tall: bool, c: Camera, closed: bool) {
    if tall {
        for j in 0..4 {
            let a = wheel((j as f32 + 0.5) * PI * 0.5) * 1.307;
            let b = wheel((j as f32 + 1.5) * PI * 0.5) * 1.307;
            let frame = |d: Vec3, y: f32| d * (1. - y * 0.132) + Y * y;
            r.board(a - Y * 0.06, frame(a, 4.29), 0.194, 0.198, WALNUT);
            for y in [0., 1.35, 2.70] {
                let x = frame(a, y + 0.20);
                let z = frame(b, y + 0.20);
                r.board(x, z, 0.135, 0.177, if y < 1. { TIN } else { OAK });
                r.board(x, frame(b, y + 1.42), 0.07, 0.098, OAK);
                r.board(z, frame(a, y + 1.42), 0.07, 0.099, OAK);
                r.band(x, 0.162, 0.096, COPPER);
                r.lash(x + Y * 0.131, 0.149);
            }
            let p = a * 0.74 + Y * 4.18;
            r.rod(p, p + Y * 0.751, 0.04, TIN);
            sag(r, p + Y * 0.679, b * 0.74 + Y * 4.859, 0.146, 0.021);
            let q = a * 0.84 + Y * 4.094;
            r.board(q, b * 0.84 + Y * 4.094, 0.148, 0.17, TIN);
            r.board(frame(a, 3.16), q, 0.125, 0.122, OAK);
        }
        for i in -5..=5 {
            let p = Y * 4.21 + Z * (i as f32 * 0.164);
            r.board(p - X * 0.85, p + X * 0.85, 0.159, 0.077, OAK);
        }
        for i in 0..11 {
            let p = Y * (0.30 + 0.348 * i as f32) + Z * (0.92 - i as f32 * 0.042);
            r.rod(p - X * 0.272, p + X * 0.272, 0.032, OAK);
        }
        for d in [-1., 1.] {
            r.rod(
                X * 0.258 * d + Z * 0.942,
                X * 0.258 * d + Z * 0.43 + Y * 4.16,
                0.036,
                TIN,
            );
        }
        light(r, Y * 4.84, 0.54, c, closed);
        r.orb(Y * 5.664, Vec3::splat(0.106), BRASS, POLISHED);
    } else {
        for j in 0..3 {
            let a = span(0.36, j, 3);
            r.rod(a, a * 0.54 + Y * 1.286, 0.048, WALNUT);
            r.rod(a + Y * 0.156, span(0.182, j + 1, 3) + Y * 1.163, 0.029, TIN);
        }
        r.band(Y * 1.2, 0.259, 0.113, COPPER);
        light(r, Y * 1.454, 0.226, c, closed);
    }
}

fn chart(r: &mut Yard, k: usize) {
    if k == 289 {
        r.rod(-Y * 0.06, Y * 1.87, 0.071, OAK);
        r.band(Y * 1.824, 0.086, 0.062, BRASS);
        for d in [-1., 1.] {
            let p = Z * 0.08 * d + Y * 1.46;
            r.board(p - X * 0.584, p + X * 0.584, 0.072, 0.416, TIN);
            let q = p + Z * 0.049 * d;
            // The arrow points toward the bow of the next voyage.
            r.board(q - X * 0.424, q + X * 0.357, 0.013, 0.061, LINEN);
            for a in [-1., 1.] {
                r.board(
                    q + X * 0.346,
                    q + X * 0.113 + Y * 0.132 * a,
                    0.018,
                    0.058,
                    LINEN,
                );
            }
            for x in [-0.52, 0.52] {
                r.metal(p + X * x, p + X * x + Z * d * 0.05, 0.028, BRASS);
            }
        }
        r.lash(Y * 1.18, 0.084);
    } else {
        for d in [-1., 1.] {
            for q in [-1., 1.] {
                r.post(d * 0.795, q * 0.407, -0.014, 0.898, 0.106, WALNUT);
            }
            r.board(
                X * 0.792 * d - Z * 0.47 + Y * 0.696,
                X * 0.792 * d + Z * 0.47 + Y * 0.696,
                0.126,
                0.128,
                TIN,
            );
        }
        for i in -2..=2 {
            let p = Y * 0.893 + Z * (i as f32 * 0.201);
            r.board(p - X * 0.98, p + X * 0.98, 0.197, 0.103, OAK);
        }
        let a = Y * 0.95 - X * 0.098;
        r.sheet(
            a - X * 0.57 - Z * 0.405,
            a - X * 0.57 + Z * 0.405,
            a + X * 0.57 + Z * 0.405,
            a + X * 0.57 - Z * 0.405,
            LINEN,
            BAKED,
        );
        for d in [-1., 1.] {
            r.tube(
                a + X * 0.589 * d - Z * 0.41 + Y * 0.033,
                a + X * 0.589 * d + Z * 0.41 + Y * 0.033,
                0.039,
                0.039,
                LINEN,
                BAKED,
                9,
            );
        }
        for i in 0..6 {
            let p = a + vec3(
                0.413 * (i as f32 * 2.58).cos(),
                0.006,
                0.279 * (i as f32 * 3.516).sin(),
            );
            r.orb(p, vec3(0.074, 0.006, 0.056), TIN, BAKED);
        }
        for i in 0..12 {
            let p = a + vec3(
                i as f32 * 0.078 - 0.46,
                0.011,
                0.164 * (i as f32 * 0.52).sin(),
            );
            r.board(p, p + X * 0.041, 0.014, 0.005, SIGNAL);
        }
        let p = X * 0.776 + Y * 0.957 + Z * 0.209;
        r.band(p, 0.147, 0.068, COPPER);
        r.band(p + Y * 0.036, 0.128, 0.015, NIGHT);
        r.board(
            p + Y * 0.049 - Z * 0.104,
            p + Y * 0.049 + Z * 0.104,
            0.019,
            0.01,
            LINEN,
        );
        r.board(
            p + Y * 0.049 - X * 0.103,
            p + Y * 0.049 + X * 0.103,
            0.019,
            0.01,
            SIGNAL,
        );
        r.orb(p + Y * 0.053, Vec3::splat(0.022), BRASS, POLISHED);
        r.tube(
            vec3(0.77, 0.993, -0.13),
            vec3(0.77, 0.993, -0.432),
            0.058,
            0.091,
            BRASS,
            POLISHED,
            10,
        );
    }
}

include!("collection.rs");
