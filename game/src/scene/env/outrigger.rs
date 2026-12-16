//! The lagoon wreck and the holiday that got away. These objects use
//! separate local frames so all rigging, seams and canopy ribs follow the
//! same swept curves even on the back of the relic.
use super::*;
use glam::{vec3 as v, Vec3 as V};
const X: V = V::X;
const Y: V = V::Y;
const Z: V = V::Z;
const RED: u32 = 0xcc4734;
const GOLD: u32 = 0xf0b04c;
const CREAM: u32 = 0xffe5ac;
const BLUE: u32 = 0x20576a;
const SEA: u32 = 0x1a9085;
const TEAK: u32 = 0xaa613a;
const OAK: u32 = 0x814933;
const TAR: u32 = 0x472e2d;
const HEMP: u32 = 0xc7a574;
const CORD: u32 = 0x8f7049;
const BRASS: u32 = 0xe4ac54;
const OXIDE: u32 = 0x518e7e;
const AGED: u32 = 0x9f6638;
const BLACK: u32 = 0x282838;
const IRON: u32 = 0x515053;
const RUST: u32 = 0xb1643a;
const LIME: u32 = 0xe9be88;
const STRIPE: u32 = 0xff4850;
const WHITE: u32 = 0xfff4cf;
const AQUA: u32 = 0x12c5b4;
const MARINE: u32 = 0x0b768d;
const DARK: u32 = 0x14375b;
const LENS: u32 = 0x291631;
const RIM: u32 = 0xfebd83;

fn material(c: u32) -> f32 {
    match c {
        HEMP | CORD => 25.,
        WHITE | STRIPE | AQUA | MARINE | DARK | RIM => 26.,
        BRASS | OXIDE | AGED => 20.,
        LENS => 19.,
        BLACK | IRON | RUST => 28.,
        LIME => 17.,
        _ => 21.,
    }
}

fn bearing(a: f32) -> V {
    X * a.sin() + Z * a.cos()
}
fn finish(m: &mut Mb, first: usize, at: V, rot: Quat) {
    for w in &mut m.verts[first..] {
        w.pos = (at + rot * V::from(w.pos)).to_array();
        w.nrm = (rot * V::from(w.nrm)).to_array();
    }
}
fn face(m: &mut Mb, q: [V; 4], c: u32, tone: f32) {
    let Some(n) = (q[2] - q[0]).cross(q[3] - q[1]).try_normalize() else {
        return;
    };
    let i = m.verts.len() as u32;
    for p in q {
        m.v(p, n, mul3(hex(c), tone), material(c), [0.; 4]);
    }
    m.quad(i, i + 1, i + 2, i + 3);
}
fn panel(m: &mut Mb, mut q: [V; 4], depth: V, c: u32, tone: f32) {
    if (q[1] - q[0]).cross(q[3] - q[0]).dot(depth) < 0. {
        q.reverse();
    }
    let back = q.map(|p| p - depth);
    face(m, q, c, tone);
    face(m, [back[3], back[2], back[1], back[0]], c, tone * 0.48);
    for j in 0..4 {
        let k = (j + 1) % 4;
        face(
            m,
            [q[k], q[j], back[j], back[k]],
            c,
            tone * [0.59, 0.84, 1.21, 0.74][j],
        );
    }
}
fn beam(m: &mut Mb, a: V, b: V, width: f32, thick: f32, c: u32) {
    let dir = (b - a).normalize();
    let across = dir
        .cross(if dir.y.abs() > 0.91 { Z } else { Y })
        .normalize()
        * (width * 0.5);
    let up = across.cross(dir).normalize() * thick;
    panel(
        m,
        [a - across, b - across, b + across, a + across].map(|p| p + up * 0.5),
        up,
        c,
        1.,
    );
}
fn wire(m: &mut Mb, p: &[V], r: f32, c: u32) {
    tube(
        m,
        p,
        &vec![r; p.len()],
        if r > 0.065 { 10 } else { 6 },
        &|t| mul3(hex(c), 0.83 + 0.16 * t),
        material(c),
        &|_| [0.; 4],
        true,
    );
}
fn curve(m: &mut Mb, n: usize, r: f32, c: u32, f: impl Fn(f32) -> V) {
    wire(
        m,
        &(0..=n).map(|j| f(j as f32 / n as f32)).collect::<Vec<_>>(),
        r,
        c,
    );
}
fn ring(m: &mut Mb, p: V, x: V, y: V, r: f32, c: u32) {
    let n = if x.length() > 0.5 {
        48
    } else if x.length() > 0.2 {
        28
    } else {
        16
    };
    curve(m, n, r, c, |t| {
        p + x * (t * TAU).cos() + y * (t * TAU).sin()
    });
}
fn line(m: &mut Mb, a: V, b: V, sag: f32, r: f32, c: u32) {
    curve(m, 19, r, c, |t| {
        a.lerp(b, t) - Y * (sag * 4. * t * (1. - t))
    });
}
// Revolved sections are specified from the foot to the crown in (height,
// radius, finish). Return the profile inwards to form real recessed collars.
fn turn(m: &mut Mb, origin: V, axis: V, profile: &[(f32, f32, u32)], steps: u32) {
    let x = axis.any_orthonormal_vector();
    let y = axis.cross(x);
    for (k, &(height, radius, c)) in profile.iter().enumerate() {
        let a = profile[k.saturating_sub(1)];
        let b = profile[(k + 1).min(profile.len() - 1)];
        let albedo = hex(c);
        for i in 0..steps {
            let theta = i as f32 * TAU / steps as f32;
            let radial = x * theta.cos() + y * theta.sin();
            let n = (radial * (b.0 - a.0) - axis * (b.1 - a.1))
                .try_normalize()
                .unwrap_or(radial);
            let pos = origin + axis * height + radial * radius;
            let wear = if steps > 14 && material(c) != 29. {
                0.91 + 0.14 * (12.1 * pos.x + 8. * pos.z + 2.3 * pos.y).sin()
                    + 0.09 * (31. * pos.z - 15.2 * pos.x).cos()
            } else {
                1.
            };
            let j = m.v(pos, n, mul3(albedo, wear), material(c), [0.; 4]);
            if k > 0 {
                let h = if i + 1 == steps { j + 1 - steps } else { j + 1 };
                m.quad(j - steps, h - steps, h, j);
            }
        }
    }
}
fn drum(m: &mut Mb, a: V, b: V, r: f32, c: u32) {
    let len = a.distance(b);
    let d = (len * 0.24).min(0.09 * r);
    turn(
        m,
        a,
        (b - a) / len,
        &[
            (0., 0.001, c),
            (0., 0.92 * r, c),
            (d, r, c),
            (len - d, r, c),
            (len, 0.92 * r, c),
            (len, 0.001, c),
        ],
        if r > 0.24 { 36 } else { 14 },
    );
}
fn bolt(m: &mut Mb, p: V, axis: V, r: f32, c: u32) {
    turn(
        m,
        p,
        axis,
        &[
            (-0.30 * r, r, c),
            (0.41 * r, r, c),
            (0.76 * r, r * 0.60, c),
            (r * 0.83, 0.0005, c),
        ],
        6,
    );
}
fn colonies(m: &mut Mb, rng: &mut Rng, p: V, n: V, count: usize) {
    let x = n.any_orthonormal_vector();
    let y = n.cross(x);
    for _ in 0..count {
        let q = p + x * rng.sym() * 0.13 + y * rng.sym() * 0.11;
        let axis = (n + x * rng.sym() * 0.37 + y * rng.sym() * 0.38).normalize();
        let r = rng.range(0.025, 0.073);
        let h = r * rng.range(0.6, 1.55);
        let c = if rng.chance(0.5) { OXIDE } else { AGED };
        turn(
            m,
            q,
            axis,
            &[
                (-r * 0.8, r, c),
                (0., r, c),
                (h * 0.85, r * 0.71, LIME),
                (h, r * 0.58, LIME),
                (h * 0.9, r * 0.34, BLACK),
                (0., 0.001, BLACK),
            ],
            6,
        );
    }
}
// A regular, smoothed skin with normals from the actual deformed surface.
// The centre orientation determines the winding of the entire patch so a
// section can roll through a leading edge without flipping its normals.
fn loft(m: &mut Mb, nx: u32, ny: u32, hint: V, c: u32, f: impl Fn(f32, f32) -> V) {
    let at = |i: u32, j: u32| f(i as f32 / nx as f32, j as f32 / ny as f32);
    let first = m.verts.len() as u32;
    let a = nx / 2;
    let b = ny / 2;
    let flip = (at(a + 1, b) - at(a, b))
        .cross(at(a, b + 1) - at(a, b))
        .dot(hint)
        < 0.;
    for j in 0..=ny {
        for i in 0..=nx {
            let p = at(i, j);
            let x = at((i + 1).min(nx), j) - at(i.saturating_sub(1), j);
            let y = at(i, (j + 1).min(ny)) - at(i, j.saturating_sub(1));
            let n = (x.cross(y) * if flip { -1. } else { 1. })
                .try_normalize()
                .unwrap_or(hint);
            m.v(p, n, hex(c), material(c), [0.; 4]);
            if i > 0 && j > 0 {
                let k = first + i - 1 + (j - 1) * (nx + 1);
                if flip {
                    m.quad(k, k + nx + 1, k + nx + 2, k + 1);
                } else {
                    m.quad(k, k + 1, k + nx + 2, k + nx + 1);
                }
            }
        }
    }
}

const HALF: f32 = 7.34;
const BEAM: f32 = 1.982;
fn hull(x: f32, h: f32, s: f32, k: f32) -> V {
    let t = (x / HALF).abs().min(1.);
    let keel = 1.34 * t.powi(5) + if x > 0. { 0.39 * t.powi(6) } else { 0. };
    let lip = 1.528 + t.powi(4) * if x > 0. { 1.21 } else { 0.788 };
    let breadth = (1. - t.powf(2.44)).max(0.).powf(0.69);
    let r = 0.868 * breadth * (h * 1.702).sin().max(0.).powf(0.543);
    v(x, lerp(keel, lip, h), s * BEAM + k * (0.032 + r))
}
fn lip(x: f32, s: f32) -> V {
    hull(x, 1., s, 0.)
}
fn lash(m: &mut Mb, p: V, axis: V, r: f32, length: f32, turns: usize) {
    let x = axis.any_orthonormal_vector();
    let y = axis.cross(x);
    curve(m, turns * 10, length / turns as f32 * 0.52, HEMP, |t| {
        let a = t * TAU * turns as f32;
        p + axis * length * (t - 0.5) + (x * a.cos() + y * a.sin()) * r
    });
}
fn strakes(m: &mut Mb, rng: &mut Rng, s: f32, k: f32) {
    let out = Z * k;
    let gap = if s > 0. { (-2.89, -1.19) } else { (1.15, 2.48) };
    for row in 0..8 {
        let c = [TAR, OAK, TEAK, 0x9d5d36, RED, SEA, BLUE, RED][row];
        let h = row as f32 / 8.;
        let a = h + 0.002;
        let b = h + 0.124;
        let bite = smoothstep(0.212, 0.83, h);
        let center = (gap.0 + gap.1) * 0.5;
        let split = if bite > 0. {
            vec![
                (-HALF, lerp(center, gap.0, bite) + rng.sym() * 0.252),
                (lerp(center, gap.1, bite) + rng.sym() * 0.222, HALF),
            ]
        } else {
            vec![(-HALF, HALF)]
        };
        for (from, to) in split {
            let count = ((to - from) / 0.192).ceil() as usize;
            let tint = rng.range(0.88, 1.106);
            for i in 0..count {
                let x = lerp(from, to, i as f32 / count as f32);
                let y = lerp(from, to, (i + 1) as f32 / count as f32);
                panel(
                    m,
                    [
                        hull(x, a, s, k),
                        hull(y, a, s, k),
                        hull(y, b, s, k),
                        hull(x, b, s, k),
                    ],
                    out * 0.053,
                    c,
                    tint,
                );
            }
            if bite > 0. {
                let (x, d) = if from == -HALF { (to, 1.) } else { (from, -1.) };
                for j in 0..4 {
                    let lo = lerp(a, b, j as f32 * 0.25);
                    let p = hull(x, lo, s, k);
                    let q = hull(x, lo + 0.031, s, k);
                    let t = X * d * rng.range(0.056, 0.351) + out * rng.range(-0.035, 0.145);
                    panel(m, [p, p + t, q + t * 0.48, q], out * 0.042, TEAK, 0.74);
                }
            }
        }
    }
    for (a, b) in [(-HALF, gap.0 - 0.12), (gap.1 + 0.14, HALF)] {
        for (r, h, c) in [
            (0.078, 1., TAR),
            (0.031, 0.94, CREAM),
            (0.023, 0.884, GOLD),
            (0.029, 0.629, CREAM),
            (0.047, 0.453, OAK),
        ] {
            curve(m, 42, r, c, |t| {
                hull(lerp(a, b, t), h, s, k) + out * r * 0.36
            });
        }
        // A hand-painted procession of paired white triangles under the rail.
        let n = ((b - a) / 0.317).round() as usize;
        for i in 0..n {
            let px =
                |u: f32, h: f32| hull(lerp(a, b, (i as f32 + u) / n as f32), h, s, k) + out * 0.022;
            face(
                m,
                [
                    px(0.03, 0.843),
                    px(0.461, 0.683),
                    px(0.529, 0.683),
                    px(0.955, 0.843),
                ],
                if i % 4 == 0 { GOLD } else { CREAM },
                1.,
            );
            face(
                m,
                [
                    px(0.218, 0.849),
                    px(0.47, 0.758),
                    px(0.51, 0.758),
                    px(0.779, 0.849),
                ]
                .map(|p| p + out * 0.007),
                BLUE,
                1.,
            );
            if i % 2 == 0 {
                let p = px(0.45, 0.525);
                bolt(m, p, out, 0.034, BRASS);
            }
        }
    }
    for j in 0..16 {
        let x = -6.343 + 0.837 * j as f32;
        let broken = x > gap.0 && x < gap.1;
        let h = if broken {
            rng.range(0.575, 1.03)
        } else {
            0.991
        };
        curve(m, 11, 0.062, OAK, |t| {
            hull(x, h * t, s, k) - out * 0.077 + if broken { X * (0.227 * t * t) } else { V::ZERO }
        });
    }
    for _ in 0..15 {
        let x = rng.range(-6.6, 6.7);
        if (gap.0..gap.1).contains(&x) {
            continue;
        }
        let p = hull(x, rng.range(0.383, 0.815), s, k);
        colonies(m, rng, p, out, 6);
    }
}
fn carved_ends(m: &mut Mb, s: f32, d: f32) {
    let p = lip(HALF * d, s);
    let up = if d > 0. { 1.18 } else { 0.738 };
    let prow =
        |t: f32| p + X * d * (0.801 * t - 0.332 * t * t * t) + Y * (up * t - 0.24 * (1. - t));
    // Built-up scroll, with an open centre and cut shell inlay on both faces.
    for j in 0..16 {
        let a = j as f32 / 16.;
        let b = a + 1. / 16.;
        let q = |u: f32, k: f32| prow(u) + X * k * (0.242 - 0.139 * u) + Z * 0.121;
        panel(
            m,
            [q(a, -1.), q(a, 1.), q(b, 1.), q(b, -1.)],
            Z * 0.242,
            OAK,
            1.,
        );
    }
    for k in [-1., 1.] {
        curve(m, 17, 0.033, CREAM, |t| prow(t) + Z * k * 0.122);
        for j in 0..5 {
            let a = 0.12 + j as f32 * 0.16;
            bolt(m, prow(a) + Z * k * 0.144, Z * k, 0.052, SEA);
        }
    }
    let tip = prow(1.) - X * d * 0.193;
    ring(m, tip, X * 0.232, Y * 0.232, 0.098, RED);
    for k in [-1., 1.] {
        ring(m, tip + Z * k * 0.092, X * 0.223, Y * 0.223, 0.025, GOLD);
    }
    let lower = hull(HALF * d, 0., s, 0.);
    wire(m, &[lower, p, prow(0.355)], 0.117, TEAK);
    for sign in [-1., 1.] {
        let n = (Z * sign + X * d * 0.355).normalize();
        let eye = hull(6.77 * d, 0.731, s, sign) + n * 0.078;
        drum(m, eye - n * 0.139, eye, 0.217, RED);
        drum(m, eye, eye + n * 0.018, 0.161, CREAM);
        drum(m, eye + n * 0.02, eye + n * 0.033, 0.101, TAR);
        bolt(m, eye + n * 0.037 + Y * 0.037, n, 0.034, LIME);
    }
}
fn platform(m: &mut Mb, rng: &mut Rng) {
    for s in [-1., 1.] {
        strakes(m, rng, s, 1.);
        strakes(m, rng, s, -1.);
        for d in [-1., 1.] {
            carved_ends(m, s, d);
        }
        for x in [-5.22, -4.37, 3.87, 4.98] {
            beam(
                m,
                hull(x, 0.802, s, -1.),
                hull(x, 0.802, s, 1.),
                0.321,
                0.093,
                OAK,
            );
        }
    }
    for x in [-3.86, -2.974, -0.972, 0.171, 1.758, 3.042, 3.96] {
        let y = lip(x, 1.).y + 0.073;
        let p = v(x, y, 0.);
        drum(m, p - Z * 3.12, p + Z * 3.12, 0.126, OAK);
        for k in [-1., 1.] {
            for z in [1.225, 2.773] {
                lash(m, p + Z * k * z, Z, 0.127, 0.241, 5);
            }
            wire(m, &[p + Z * k * 2.541, hull(x, 0.314, k, k)], 0.048, HEMP);
        }
    }
    for j in 0..24 {
        let z = -2.21 + j as f32 * 0.187;
        if j == 4 || j == 8 || j == 20 {
            continue;
        }
        let end = if j > 16 {
            rng.range(0.664, 2.951)
        } else {
            rng.range(3.891, 4.056)
        };
        let from = if j > 15 {
            rng.range(-1.002, -0.461)
        } else {
            rng.range(-4.181, -3.852)
        };
        let plank = |x: f32| v(x, lip(x, 1.).y + 0.231, z);
        for i in 0..9 {
            if (j == 10 || j == 11 || j == 12) && (5..7).contains(&i) {
                continue;
            }
            let sag = |q: f32| {
                Y * (0.018 * (j as f32 * 2.81 + q).cos()
                    - if j % 5 == 2 {
                        0.314 * smoothstep(0.67, 1., q)
                    } else {
                        0.
                    })
            };
            let a = plank(lerp(from, end, i as f32 / 9.)) + sag(i as f32 / 9.);
            let b = plank(lerp(from, end, (i + 1) as f32 / 9.)) + sag((i + 1) as f32 / 9.);
            beam(m, a, b, 0.179, 0.089, if j % 4 == 2 { OAK } else { TEAK });
        }
    }
    // Split ribs under the broken forward deck and a hand-wound cable.
    for i in 0..5 {
        let p = v(-2.38 + 0.246 * i as f32, 1.687, -1.137);
        beam(m, p, p + Z * rng.range(1.295, 2.296), 0.122, 0.11, TAR);
    }
    curve(m, 122, 0.036, HEMP, |t| {
        let a = t * TAU * 5.4;
        v(-2.221, 1.894 + 0.047 * t, 0.077) + bearing(a) * (0.183 + t * 0.371)
    });
}

const TACK: V = V::new(4.31, 2.103, 0.114);
const HEAD: V = V::new(0.37, 9.131, -0.734);
const CLEW: V = V::new(-5.88, 3.467, 0.187);

fn cloth(t: f32, u: f32) -> V {
    let curve = (u * PI).sin();
    let edge = CLEW.lerp(HEAD, u) + v(1.034, -0.653, 0.138) * curve;
    let fold = 0.078 * (u * 36. + 1.33 * t).sin()
        + 0.055 * (t * 41. + u * 12.).sin()
        + 0.033 * (t * 69. + u * 57.).sin();
    TACK.lerp(edge, t)
        + Z * curve * (0.78 * (t * PI).sin() + t * fold)
        + Y * (0.085 * (t * PI).sin() * (u * 2. - 1.))
}
fn pattern(p: V, t: f32, u: f32) -> u32 {
    let x = p.x;
    let y = p.y;
    let border = t.min(1. - t).min(0.753 * t * (1. - u).min(u));
    let step = if border == 1. - t { u * 18. } else { t * 19. };
    let tooth = (step.fract() - 0.5).abs() * 2.;
    if border < 0.015 {
        return 0x79321f;
    }
    if border < 0.031 {
        return 0xffbc47;
    }
    if border < 0.095 {
        let h = (border - 0.031) / 0.064;
        return if tooth < 1. - h {
            if tooth + 0.4 < h {
                0x124457
            } else {
                0xef7430
            }
        } else if tooth > h + 0.24 {
            0x22565c
        } else {
            0xffe8ac
        };
    }
    if border < 0.113 {
        return 0x872f23;
    }
    if border < 0.131 {
        return 0xf9d782;
    }
    let wave = 3.731 + 0.288 * (x * 1.382 + 0.733).sin() + 0.387 * (-(x + 1.462).powi(2)).exp();
    let line = y - wave;
    if line < 0.704 {
        if line < 0. && line > -0.176 {
            return 0xffeabc;
        }
        if line < -0.176 {
            let stripe = (line * 4.34 + 0.39 * x).sin();
            return if stripe < -0.31 {
                0x15475c
            } else if stripe < 0.5 {
                0x16888a
            } else {
                0x25c1a3
            };
        }
    }
    let d = (x - 0.122).hypot(y - 4.98);
    if d < 1.17 {
        if d > 1.05 {
            return 0xffde83;
        }
        if y < 4.32 && (14. * y).sin() > 0.13 {
            return 0xf68230;
        }
        return 0xd53422;
    }
    if d < 1.268 {
        return 0xba4623;
    }
    let a = (y - 4.98).atan2(x - 0.122);
    if d < 1.305 + 0.326 * (a * 16.).cos().max(0.) {
        return 0xea5c27;
    }
    if y > 6.5 && (x * 5.1 - y * 2.889).sin() > 0.16 {
        return 0xffb72b;
    }
    if line < 0.115 {
        return 0x32ac9c;
    }
    if line < 0.185 {
        return 0x165668;
    }
    0xffd974
}
fn ripped(t: f32, u: f32) -> bool {
    let wobble = 0.012 * (t * 136. + u * 63.).sin() + 0.006 * (u * 199. - t * 93.).cos();
    let notch = |a: f32, b: f32, r: f32, h: f32| {
        ((t - a) / r).hypot((u - b + (t - a) * 0.131 + wobble) / h) < 1.
    };
    let slash = 0.344 + 0.089 * (1. - t) + wobble;
    notch(0.971, 0.74, 0.119, 0.071)
        || notch(0.812, 0.619, 0.054, 0.031)
        || notch(0.948, 0.558, 0.076, 0.029)
        || notch(0.548, 0.941, 0.077, 0.031)
        || notch(0.631, 0.118, 0.036, 0.026)
        || notch(0.834, 0.726, 0.041, 0.018)
        || notch(0.803, 0.241, 0.085, 0.048)
        || notch(0.729, 0.196, 0.020, 0.016)
        || notch(0.949, 0.158, 0.124, 0.061)
        || notch(0.502, 0.072, 0.074, 0.009)
        || (t > 0.737 && (u - slash).abs() < 0.249 * (t - 0.736))
        || (t > 0.991 + wobble && u > 0.071 && u < 0.95)
}
fn sail(m: &mut Mb, rng: &mut Rng, island: bool) {
    // Preserve battens, cords and fabric as a single connected sheet in Shoals.
    // The two spar edges and the tack stay pinned, and the leech can curl.
    let fill = |t: f32, u: f32| {
        if island {
            (u * PI).sin().max(0.) * t.sqrt() * (0.76 + 0.24 * (PI * t).sin())
        } else {
            0.
        }
    };
    let nx = 232u32;
    let ny = 178u32;
    let first = m.verts.len() as u32;
    for j in 0..=ny {
        let u = j as f32 / ny as f32;
        for i in 0..=nx {
            let t = 0.002 + 0.998 * i as f32 / nx as f32;
            let p = cloth(t, u);
            let a = cloth(t + 0.002, u) - cloth(t - 0.002, u);
            let b = cloth(t, u + 0.002) - cloth(t, u - 0.002);
            let n = b.cross(a).try_normalize().unwrap_or(Z);
            let mut dye = hex(pattern(p, t, u));
            for (dt, du) in [
                (-0.0018, -0.0022),
                (0.0018, -0.0022),
                (-0.0018, 0.0022),
                (0.0018, 0.0022),
            ] {
                let q = p + a * (dt * 250.) + b * (du * 250.);
                let sub = hex(pattern(q, t + dt, u + du));
                for k in 0..3 {
                    dye[k] += sub[k];
                }
            }
            dye = mul3(dye, 0.2);
            let stripe = 0.084 * (t * 77.).cos() + 0.098 * fbm2(2.8 * p.x, 2.14 * p.y, 3, 241);
            let fray = if ripped(t + 0.011, u) || ripped(t, u - 0.011) {
                0.65
            } else {
                1.
            };
            let shade = (0.901 + stripe + 0.064 * rng.sym()) * fray;
            let id = m.v(p, n, mul3(dye, shade), 26., [fill(t, u), 0., 0., 0.]);
            if i > 0 && j > 0 && !ripped(t, u) {
                m.quad(id - nx - 2, id - 1, id, id - nx - 1);
            }
        }
    }
    debug_assert_eq!(m.verts.len() as u32 - first, (nx + 1) * (ny + 1));
    // Woven-in battens only extend across cloth remaining after the tear.
    for i in 1..11 {
        let u = i as f32 / 11.;
        for j in 0..16 {
            let a = j as f32 / 16.;
            let b = a + 0.0625;
            if !(0..8).any(|k| ripped(lerp(a, b, k as f32 / 7.), u)) {
                let start = m.verts.len();
                curve(m, 5, 0.0085, CORD, |q| cloth(lerp(a, b, q), u) + Z * 0.006);
                if island {
                    let p = cloth(a, u);
                    let span = cloth(b, u) - p;
                    for pt in &mut m.verts[start..] {
                        let q = ((V::from(pt.pos) - p).dot(span)
                            / span.length_squared().max(0.0001))
                        .clamp(0., 1.);
                        pt.sway[0] = fill(lerp(a, b, q), u);
                        pt.sway[1] = -24.;
                    }
                }
            }
        }
    }
    for j in 0..84 {
        let u = rng.range(0.018, 0.972);
        let t = if j % 3 == 0 { 0.765 } else { 0.979 };
        let u = if j % 3 == 0 {
            0.36 + rng.sym() * 0.021
        } else {
            u
        };
        if ripped(t, u) {
            continue;
        }
        let p = cloth(t, u);
        let d = v(
            -rng.range(0.05, 0.48),
            rng.range(-0.21, 0.09),
            rng.sym() * 0.19,
        );
        let start = m.verts.len();
        curve(m, 5, 0.007, HEMP, |t| {
            p + d * t + Z * 0.03 * (t * TAU).sin()
        });
        if island {
            for pt in &mut m.verts[start..] {
                pt.sway[0] = fill(t, u);
                pt.sway[1] = -24.;
            }
        }
    }
    for q in [HEAD, CLEW] {
        let dir = (q - TACK).normalize();
        drum(m, TACK - dir * 0.211, q + dir * 0.321, 0.091, OAK);
        for i in 0..18 {
            let t = 0.034 + 0.056 * i as f32;
            lash(m, TACK.lerp(q, t), dir, 0.094, 0.058, 2);
        }
    }
    let mast = v(0., 1.701, -0.614);
    let tip = v(0.328, 7.581, -1.002);
    drum(m, mast, tip, 0.131, OAK);
    for (t, l) in [
        (0.072, 0.301),
        (0.31, 0.146),
        (0.876, 0.171),
        (0.984, 0.127),
    ] {
        lash(m, mast.lerp(tip, t), (tip - mast).normalize(), 0.141, l, 6);
    }
    line(m, tip, HEAD, 0.094, 0.035, HEMP);
    for s in [-1., 1.] {
        line(m, TACK, lip(5.948, s), 0.039, 0.038, CORD);
        line(m, CLEW, lip(-5.902, s), 0.242, 0.032, HEMP);
        line(m, tip, lip(-3.828, s), 0.243, 0.021, CORD);
        line(m, HEAD, lip(5.314, s), 0.111, 0.023, HEMP);
    }
    for i in 0..3 {
        let p = HEAD - Y * (i as f32 * 0.146);
        let len = 1.39 - i as f32 * 0.294;
        loft(m, 22, 2, Z, [STRIPE, WHITE, AQUA][i], |t, h| {
            p + v(
                -t * len,
                0.17 * (t * 5.3).sin() + (h - 0.5) * 0.129 * (1. - 0.88 * t),
                0.174 * t * (t * 6.7).sin(),
            )
        });
    }
}

fn sling(t: f32, x: f32) -> V {
    let a = v(x, 1.914, -0.831);
    let b = v(x, 0.612, -0.197);
    let c = v(x, 0.396, 0.149);
    let d = v(x, 0.708, 0.803);
    let u = 1. - t;
    let sag = 0.108 * (1. - (x / 0.612).powi(2));
    a * (u * u * u) + b * (3. * t * u * u) + c * (3. * t * t * u) + d * (t * t * t)
        - Y * sag * (PI * t).sin()
        + Z * 0.016 * (x * 25. + t).sin() * (PI * t).sin()
}
fn canvas(m: &mut Mb, rng: &mut Rng) {
    for i in 0..11 {
        let c = if i % 2 == 0 { STRIPE } else { WHITE };
        let a = lerp(-0.612, 0.612, i as f32 / 11.);
        let b = lerp(-0.612, 0.612, (i + 1) as f32 / 11.);
        loft(m, 5, 47, Z, c, |x, t| sling(t, lerp(a, b, x)));
        for t in [0., 1.] {
            let p = sling(t, 0.);
            let start = p + X * a;
            let end = p + X * b;
            drum(m, start, end, 0.059, c);
        }
        if i < 10 {
            curve(m, 23, 0.0036, RIM, |t| sling(t, b));
        }
    }
    for t in [0.032, 0.047, 0.941, 0.957] {
        curve(m, 28, 0.0052, HEMP, |u| {
            sling(t, lerp(-0.611, 0.611, u)) + Z * 0.006
        });
    }
    for t in [0., 1.] {
        let p = sling(t, 0.);
        drum(m, p - X * 0.743, p + X * 0.743, 0.051, TEAK);
    }
    for s in [-1., 1.] {
        let front = v(s * 0.664, 0.01, 0.939);
        let back = v(s * 0.762, 0.024, -1.082);
        let upper = v(s * 0.664, 2.004, -0.899);
        let foot = v(s * 0.762, 0.735, 0.883);
        beam(m, front, upper, 0.093, 0.121, TEAK);
        beam(m, back, foot, 0.09, 0.12, OAK);
        let pivot = front.lerp(upper, 0.266);
        let far = v(s * 0.759, 1.072, -0.326);
        let near = v(s * 0.759, 1.038, 0.746);
        beam(m, foot - X * 0.044 * s, near, 0.054, 0.07, OAK);
        beam(
            m,
            far - X * 0.037 * s,
            front.lerp(upper, 0.588),
            0.075,
            0.087,
            OAK,
        );
        beam(m, far - Z * 0.116, near + Z * 0.107, 0.187, 0.075, TEAK);
        beam(
            m,
            front.lerp(upper, 0.657) + X * 0.086 * s,
            back.lerp(foot, 0.071),
            0.063,
            0.089,
            TEAK,
        );
        for i in 0..5 {
            let p = back.lerp(foot, 0.065 + i as f32 * 0.045);
            wire(m, &[p, p + v(0., 0.091, 0.025)], 0.024, BRASS);
        }
        for p in [
            pivot,
            far,
            near,
            upper - Y * 0.09,
            foot - Z * 0.081,
            back + Z * 0.075,
        ] {
            drum(m, p - X * s * 0.091, p + X * s * 0.081, 0.045, BRASS);
            bolt(m, p + X * s * 0.079, X * s, 0.031, OXIDE);
        }
        colonies(m, rng, back + Z * 0.14, Y, 11);
        colonies(m, rng, front + Y * 0.059, Y, 9);
        curve(m, 23, 0.012, WHITE, |t| sling(t, s * 0.611));
    }
    for (z, h) in [(-1.014, 0.052), (0.853, 0.097)] {
        drum(m, v(-0.671, h, z), v(0.671, h, z), 0.046, OAK);
    }
}

fn parasol(m: &mut Mb, rng: &mut Rng) {
    let low = v(-0.842, -0.081, -0.813);
    let peak = v(-1.076, 3.269, -1.014);
    let up = (peak - low).normalize();
    let x = up.cross(Z).normalize();
    let z = x.cross(up);
    drum(m, low, peak + up * 0.112, 0.046, TEAK);
    let slider = peak - up * 1.044;
    drum(m, slider - up * 0.085, slider + up * 0.143, 0.083, BRASS);
    let surface = |i: usize, u: f32, t: f32| {
        let a = TAU * (i as f32 + u) / 10.;
        let bend = (PI * u).sin();
        let reach = 1.287 * t * (1. - 0.037 * bend);
        let h = 0.596 * t.powf(1.73) + 0.064 * t * bend;
        peak + (x * a.sin() + z * a.cos()) * reach - up * h
    };
    for i in 0..10 {
        let rib = |t: f32| surface(i, 0., t);
        wire(m, &[slider, rib(0.55) - up * 0.021], 0.017, IRON);
        curve(m, 16, 0.017, AGED, |u| rib(u) - up * 0.022);
        bolt(m, rib(1.), -up, 0.039, BRASS);
        if i == 4 || i == 7 {
            continue;
        }
        let base = if i % 2 == 0 { AQUA } else { WHITE };
        let edge = if i % 2 == 0 { MARINE } else { AQUA };
        for (a, b, c) in [
            (0.006, 0.707, base),
            (0.707, 0.759, edge),
            (0.759, 0.923, base),
            (0.923, 1., edge),
        ] {
            loft(m, 15, 10, up, c, |u, t| {
                let r = lerp(a, b, t);
                let k = if i == 9 || i == 3 {
                    1. - 0.374 * (u * PI).sin() * r * r * (0.819 + 0.292 * (u * 33.).sin())
                } else {
                    1.
                };
                surface(i, u, r * k)
            });
        }
        if i == 9 || i == 3 {
            for j in 0..11 {
                let u = j as f32 / 11.;
                let p = surface(
                    i,
                    u,
                    1. - 0.374 * (u * PI).sin() * (0.819 + 0.292 * (u * 33.).sin()),
                );
                let d = v(rng.sym() * 0.117, -rng.range(0.135, 0.37), 0.042);
                curve(m, 8, 0.006, WHITE, |t| {
                    p + d * t + x * 0.06 * (t * PI).sin()
                });
            }
        } else {
            loft(m, 24, 5, bearing(i as f32 * TAU / 10.), base, |u, t| {
                surface(i, u, 1.) - up * t * (0.145 + 0.059 * (u * PI).sin())
                    + Z * t * 0.014 * (u * 15.).sin()
            });
            curve(m, 24, 0.011, edge, |u| {
                surface(i, u, 1.) - up * (0.145 + 0.059 * (u * PI).sin())
            });
        }
    }
    drum(m, peak - up * 0.071, peak + up * 0.079, 0.081, AGED);
    bolt(m, peak + up * 0.06, up, 0.088, BRASS);
    colonies(m, rng, low + Y * 0.143, Y, 14);
}
fn holiday(m: &mut Mb, rng: &mut Rng) {
    let first = m.verts.len();
    canvas(m, rng);
    parasol(m, rng);
    sandals(m);
    coconut(m);
    shades(m);
    accessories(m, rng);
    finish(
        m,
        first,
        v(-4.3, -3.948, -232.8),
        Quat::from_rotation_y(0.382),
    );
}
pub(super) fn build(m: &mut Mb, seed: u64) {
    build_with_cloth(m, seed, false)
}
pub(super) fn build_with_cloth(m: &mut Mb, seed: u64, island: bool) {
    let mut rng = Rng::new(seed ^ 0x5ea_1a60);
    let first = m.verts.len();
    platform(m, &mut rng);
    sail(m, &mut rng, island);
    reef_life(m, &mut rng);
    for (x, s, k) in [
        (-5.2, 1., 0.45),
        (-1.01, 1., 0.63),
        (3.45, 1., 0.38),
        (5.2, -1., 0.47),
        (-3.13, -1., 0.57),
    ] {
        garden(m, &mut rng, hull(x, 1., s, s), k);
    }
    finish(
        m,
        first,
        v(0., -4.484, -250.),
        Quat::from_rotation_y(-0.197) * Quat::from_rotation_x(0.079),
    );
    holiday(m, &mut rng);
    flotsam(m, &mut rng);
    weather(m, first);
}

fn sandals(m: &mut Mb) {
    // A pair of abandoned flip-flops, one partly buried under the frame.
    for (pos, angle, s) in [
        (v(0.812, 0.081, 1.412), 0.711, 1.),
        (v(1.227, 0.051, 0.952), -0.42, -1.),
    ] {
        let first = m.verts.len();
        let sole = |a: f32| {
            v(
                (0.113 + 0.016 * a.cos() + 0.012 * (a * 3.).cos()) * a.sin()
                    + s * 0.019 * (2. * a).cos(),
                0.,
                0.288 * a.cos(),
            )
        };
        for (a, b, c) in [
            (-0.048, -0.012, DARK),
            (-0.012, 0., WHITE),
            (0., 0.022, AQUA),
        ] {
            for j in 0..6 {
                let t = j as f32 * TAU / 6.;
                loft(m, 9, 2, bearing(t + 0.51), c, |u, h| {
                    sole(t + u * TAU / 6.) + Y * lerp(a, b, h)
                });
            }
        }
        loft(m, 54, 4, Y, MARINE, |a, t| sole(a * TAU) * t + Y * 0.022);
        let p = v(s * 0.023, 0.031, 0.164);
        wire(m, &[p, p + Y * 0.072], 0.015, STRIPE);
        for k in [-1., 1.] {
            let q = v(0.094 * k, 0.023, -0.074);
            curve(m, 13, 0.023, STRIPE, |t| {
                (p + Y * 0.081).lerp(q, t) + Y * 0.032 * (t * PI).sin()
            });
        }
        bolt(m, p + Y * 0.089, Y, 0.033, WHITE);
        finish(m, first, pos, Quat::from_rotation_y(angle));
    }
}

fn shades(m: &mut Mb) {
    let first = m.verts.len();
    for s in [-1., 1.] {
        let p = X * s * 0.121;
        let ellipse = |a: f32| X * (0.106 * a.sin()) + Z * (0.078 * a.cos());
        loft(m, 36, 6, Y, LENS, |u, r| {
            p + ellipse(u * TAU) * r + Y * 0.021 * (1. - r * r)
        });
        ring(m, p, X * 0.109, Z * 0.082, 0.012, RIM);
        wire(
            m,
            &[
                p + X * s * 0.103,
                p + X * s * 0.107 - Z * 0.03 - Y * 0.024,
                p - X * s * 0.218 - Y * 0.034,
            ],
            0.011,
            BLACK,
        );
    }
    wire(
        m,
        &[
            v(-0.031, 0., -0.034),
            v(0., 0.018, -0.049),
            v(0.031, 0., -0.034),
        ],
        0.012,
        RIM,
    );
    finish(
        m,
        first,
        v(0.757, 1.116, 0.478),
        Quat::from_rotation_y(-1.41) * Quat::from_rotation_x(-0.05),
    );
}

fn coconut(m: &mut Mb) {
    let p = v(-0.931, 0.081, 0.917);
    turn(
        m,
        p,
        Y,
        &[
            (-0.057, 0.129, TAR),
            (0.031, 0.204, OAK),
            (0.164, 0.258, TEAK),
            (0.249, 0.246, OAK),
            (0.316, 0.211, AGED),
            (0.329, 0.166, WHITE),
            (0.316, 0.143, WHITE),
            (0.213, 0.126, BLACK),
            (0.20, 0.001, TAR),
        ],
        32,
    );
    let straw = p + Y * 0.579 + X * 0.093;
    wire(
        m,
        &[p + Y * 0.172, straw, straw + v(0.12, 0.021, 0.038)],
        0.018,
        STRIPE,
    );
    let q = p + v(-0.155, 0.519, 0.012);
    wire(m, &[p + Y * 0.147, q], 0.009, TEAK);
    for j in 0..9 {
        let a = j as f32 * TAU / 9.;
        loft(
            m,
            6,
            4,
            Y,
            if j % 2 == 0 { STRIPE } else { GOLD },
            |u, t| q + bearing(a + u * TAU / 9.) * 0.178 * t - Y * 0.078 * t,
        );
    }
}

fn paddle(m: &mut Mb, p: V, d: V, across: V) {
    let n = d.cross(across).normalize();
    wire(m, &[p, p + d * 2.203], 0.045, TEAK);
    drum(m, p + across * 0.14, p - across * 0.14, 0.043, TAR);
    lash(m, p + d * 0.28, d, 0.048, 0.225, 8);
    let blade = |t: f32, w: f32| {
        p + d * (1.769 + 1.057 * t)
            + across * w * (0.024 + (PI * t).sin().max(0.).powf(0.7) * 0.246)
    };
    for s in [-1., 1.] {
        let tip = |t: f32, w: f32| blade(t, w) + n * s * (0.015 + 0.026 * (1. - w.abs()));
        for (a, b, c) in [
            (0., 0.36, OAK),
            (0.36, 0.43, CREAM),
            (0.43, 0.72, RED),
            (0.72, 0.784, GOLD),
            (0.784, 1., SEA),
        ] {
            loft(m, 12, 6, n * s, c, |t, w| tip(lerp(a, b, t), w * 2. - 1.));
        }
        curve(m, 30, 0.017, TEAK, |t| tip(t, s));
    }
}

fn garden(m: &mut Mb, rng: &mut Rng, p: V, scale: f32) {
    // Locally branching fans and sponge mouths overgrow the splintered boards.
    let side = bearing(rng.range(0., TAU));
    let branch = Y + side * 0.278;
    let c = if rng.chance(0.49) { 0xe36f52 } else { 0x9f5ba0 };
    for s in [-1., 1.] {
        let q = p + (branch + side * s * 0.599) * scale * 0.624;
        wire(
            m,
            &[p - Y * 0.05, p + Y * scale * 0.271, q],
            scale * 0.039,
            c,
        );
        for j in 0..5 {
            let a = (p + Y * scale * 0.271).lerp(q, 0.176 + 0.201 * j as f32);
            let k = if j % 2 == 0 { 0.453 } else { -0.474 };
            let b = a + (branch + side * s * k) * rng.range(0.22, 0.537) * scale;
            wire(
                m,
                &[a, a.lerp(b, 0.614) + side * 0.031, b],
                scale * 0.025,
                c,
            );
            for u in [-1., 1.] {
                let d = b + (Y + side * u * 0.72) * scale * rng.range(0.072, 0.185);
                wire(m, &[b, d], 0.011 * scale, c);
                bolt(m, d, Y, 0.024 * scale, CREAM);
            }
        }
    }
    for _ in 0..7 {
        let dir = bearing(rng.range(0., TAU));
        let pos = p + dir * scale * rng.range(0., 0.213);
        let h = rng.range(0.141, 0.451) * scale;
        let r = rng.range(0.044, 0.086) * scale;
        turn(
            m,
            pos,
            (Y + dir * 0.58).normalize(),
            &[
                (-r, r, OAK),
                (0., r, RED),
                (0.67 * h, 0.71 * r, RED),
                (h, r, GOLD),
                (h * 0.98, r * 0.744, CREAM),
                (h * 0.714, r * 0.512, TAR),
                (0.05 * h, 0.001, TAR),
            ],
            8,
        );
    }
}
fn flotsam(m: &mut Mb, rng: &mut Rng) {
    let center = v(0., -4.4, -250.);
    let forward = v(0.963, 0., 0.267).normalize();
    let side = forward.cross(Y);
    paddle(m, center + v(-4.32, 0.071, 3.121), forward, side);
    paddle(
        m,
        center + v(1.054, 0.048, 4.382),
        (forward - side * 0.47).normalize(),
        (side + forward * 0.47).normalize(),
    );
    for p in [
        v(-4.83, 0., 2.348),
        v(-1.984, 0., 2.753),
        v(2.763, 0., 3.213),
        v(4.167, 0., 3.802),
        v(-0.051, 0., -2.792),
    ] {
        garden(m, rng, p + center, 0.792);
        for j in 0..7 {
            let q = center + p + bearing(rng.range(0., TAU)) * rng.range(0.077, 0.592);
            let r = rng.range(0.062, 0.183);
            let start = m.verts.len();
            geology::rubble(m, q, v(1.342, 0.772, 1.166) * r, 801 + j, 1);
            for w in &mut m.verts[start..] {
                w.col[..3].copy_from_slice(&hex(0xcdb179));
                w.col[3] = 17.;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn torn_sail_clears_surface_and_empty_chair_leaves_lane() {
        let mut m = Mb {
            verts: vec![],
            idx: vec![],
        };
        build(&mut m, 7);
        let n = m.idx.len() / 3;
        eprintln!(
            "Lagoon canoe, chair and island objects {} vertices, {n} triangles",
            m.verts.len()
        );
        assert!(n < 450_000, "{n}");
        assert!(m.idx.iter().all(|&j| (j as usize) < m.verts.len()));
        let mut grounded = [false; 2];
        let mut high = [false; 2];
        for w in &m.verts {
            let p = V::from(w.pos);
            assert!(
                p.is_finite() && V::from(w.nrm).is_normalized(),
                "{p:?} {:?}",
                w.nrm
            );
            assert!(w.col.iter().all(|v| v.is_finite()) && w.col[3] < 30.);
            let chair = p.z > -243.;
            let floor = if chair {
                assert!(
                    (p.x + 4.3).hypot(p.z + 232.8) < 3. && p.x < -2.,
                    "chair beyond footprint at {p:?}"
                );
                -3.9
            } else {
                assert!(
                    p.x.abs() < 9. && (p.z + 250.).abs() < 6.5,
                    "wreck beyond footprint at {p:?}"
                );
                -4.4
            };
            assert!(p.y < crate::scene::SURFACE_Y);
            grounded[chair as usize] |= p.y < floor;
            high[chair as usize] |= p.y > floor + if chair { 3. } else { 8. };
        }
        assert!(grounded == [true, true] && high == [true, true]);
    }
}

fn weather(m: &mut Mb, first: usize) {
    let brine = hex(0x426c58);
    let mould = hex(0x465044);
    for w in &mut m.verts[first..] {
        let [x, y, z] = w.pos;
        let wear = fbm3(v(x * 2.113, y * 2.121, z * 2.97), 3, 4985);
        let patches = fbm2(x * 0.967 - z * 0.734, y * 1.32 + z * 0.62, 3, 6671);
        let tide = smoothstep(-1.41, -4.27, y);
        let grime = (0.63 * wear + 0.37 * patches + 0.136 * tide).clamp(0., 1.);
        let fibre = w.col[3] == 26.;
        let age = if z > -242. { 0.57 } else { 1. };
        let pigment = if fibre {
            hex(0xac8259)
        } else {
            mix3(brine, mould, wear)
        };
        let fade = if fibre {
            smoothstep(0.49, 0.786, grime) * 0.53
        } else {
            smoothstep(0.486, 0.826, grime) * 0.867
        };
        let shade = (0.764 + wear * 0.431) * (1. - 0.197 * age * tide);
        for (i, c) in pigment.iter().enumerate() {
            w.col[i] = lerp(w.col[i], *c, fade * age) * shade;
        }
    }
}
fn reef_life(m: &mut Mb, rng: &mut Rng) {
    // Overlapping scrolls and crusts attached to broken ribs and the waterline.
    for (x, s) in [
        (-5.86, 1.),
        (-4.24, 1.),
        (-2.93, 1.),
        (-0.921, 1.),
        (2.87, 1.),
        (4.15, 1.),
        (5.27, 1.),
        (6.54, 1.),
        (4.63, -1.),
        (-4.64, -1.),
        (-1.629, -1.),
    ] {
        for _ in 0..4 {
            let a = x + rng.sym() * 0.301;
            let h = rng.range(0.417, 1.);
            let p = hull(a, h, s, s);
            colonies(m, rng, p, Z * s, 8);
        }
        let root = hull(x, 0.927, s, s);
        for j in 0..4 {
            let q = root + v(rng.sym() * 0.163, -j as f32 * 0.086, 0.044 * s);
            let r = rng.range(0.109, 0.29);
            let p = |u: f32, t: f32| {
                let a = PI * u;
                let w = r * (1. + 0.099 * (a * 8.51).sin()) * t;
                q + v(
                    w * a.cos(),
                    w * (0.122 + 0.085 * (a * 5.).sin()),
                    s * w * a.sin(),
                )
            };
            loft(m, 14, 3, Y, if j % 2 == 0 { 0xb07344 } else { 0xb95b61 }, p);
            curve(m, 15, 0.012, LIME, |t| p(t, 1.));
        }
    }
    for (x, z) in [
        (-3.41, 0.371),
        (1.573, -0.394),
        (2.64, 0.71),
        (-0.25, 0.78),
        (-1.171, -0.528),
    ] {
        let p = v(x, 1.837, z);
        colonies(m, rng, p, Y, 11);
        for j in 0..9 {
            let k = bearing(rng.range(0., TAU));
            let q = p + k * rng.range(0., 0.221);
            let h = rng.range(0.137, 0.477);
            let w = rng.range(0.046, 0.101);
            let c = if j % 2 == 0 { 0xbb5a42 } else { 0xd68d58 };
            turn(
                m,
                q,
                (Y + k * 0.518).normalize(),
                &[
                    (-0.091, w, c),
                    (0.411 * h, 0.867 * w, c),
                    (0.88 * h, w, c),
                    (h, 0.946 * w, GOLD),
                    (h, 0.744 * w, AGED),
                    (h * 0.576, 0.007, BLACK),
                ],
                8,
            );
        }
    }
    // A spar fallen across the split deck, its tethers still around one end.
    let a = v(-0.92, 1.89, 0.454);
    let b = v(-3.34, 1.72, 2.291);
    drum(m, a, b, 0.096, OAK);
    lash(m, b.lerp(a, 0.193), (b - a).normalize(), 0.103, 0.29, 7);
    line(
        m,
        b.lerp(a, 0.193),
        v(-2.976, 1.621, 3.017),
        0.381,
        0.023,
        CORD,
    );
    for j in 0..6 {
        let p = v(-1.012, 1.752, 0.96 + j as f32 * 0.186);
        let q = p - X * rng.range(0.074, 0.748) - Y * rng.range(0.095, 0.521);
        panel(
            m,
            [p - Z * 0.081, p + Z * 0.081, q + Z * 0.021, q - Z * 0.046],
            Y * 0.05,
            OAK,
            0.74,
        );
    }
}
fn accessories(m: &mut Mb, rng: &mut Rng) {
    // Handwoven sun hat hanging from the chair back.
    let o = v(-0.557, 1.833, -0.631);
    let n = v(-0.072, 0.416, 1.).normalize();
    let side = Y.cross(n).normalize();
    let up = n.cross(side);
    let brim = |u: f32, r: f32| {
        let a = u * TAU;
        o + (side * a.cos() + up * a.sin()) * r + n * (0.095 * (a * 2.322).sin() * r)
    };
    loft(m, 52, 7, n, HEMP, |u, t| brim(u, 0.017 + 0.363 * t));
    for i in 0..8 {
        curve(m, 48, 0.008, CORD, |u| brim(u, 0.189 + 0.027 * i as f32));
    }
    turn(
        m,
        o,
        n,
        &[
            (-0.026, 0.211, HEMP),
            (0.019, 0.214, DARK),
            (0.084, 0.201, DARK),
            (0.092, 0.204, HEMP),
            (0.153, 0.191, HEMP),
            (0.181, 0.167, HEMP),
            (0.196, 0.111, HEMP),
            (0.187, 0.011, HEMP),
        ],
        32,
    );
    for i in 0..4 {
        ring(
            m,
            o + n * (0.096 + 0.017 * i as f32),
            side * 0.196,
            up * 0.196,
            0.006,
            CORD,
        );
    }
    // A towel slung over the left arm, with a folded selvage and fringe.
    let towel = |u: f32, t: f32| {
        let x = if t < 0.26 {
            -0.623 - 1.012 * t
        } else {
            -0.886 - 0.113 * (t - 0.26) + 0.038 * (u * 16.).cos()
        };
        let y = 1.128 - 1.102 * (t - 0.246).max(0.) + 0.029 * (u * 11. + t * 4.2).sin();
        v(x, y, 0.057 + u * 0.574 + t * 0.065)
    };
    for (a, b, c) in [
        (0., 0.74, AQUA),
        (0.74, 0.78, WHITE),
        (0.78, 0.836, MARINE),
        (0.836, 0.869, WHITE),
        (0.869, 1., AQUA),
    ] {
        loft(m, 22, 18, -X, c, |u, t| towel(u, lerp(a, b, t)));
    }
    for j in 0..19 {
        let q = towel(j as f32 / 18., 1.);
        wire(
            m,
            &[q, q - Y * rng.range(0.062, 0.146) + X * rng.sym() * 0.035],
            0.007,
            WHITE,
        );
    }
}
