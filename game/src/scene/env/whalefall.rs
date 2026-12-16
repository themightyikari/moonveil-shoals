//! Abyss. The lost lunar clock and an articulated whale fall.
//! Both models are drawn in local metres with the hardpan at zero.
use super::*;
use glam::{vec3 as v, Vec3 as V};
const X: V = V::X;
const Y: V = V::Y;
const Z: V = V::Z;
const GOLD: u32 = 0xf8c675;
const BRASS: u32 = 0xad703b;
const AGE: u32 = 0x694636;
const GREEN: u32 = 0x488683;
const LAPIS: u32 = 0x194a82;
const NIGHT: u32 = 0x0d1937;
const GLINT: u32 = 0xb2faff;
const TIDE: u32 = 0x4ddfea;
const IVORY: u32 = 0xe3d6bb;
const WORN: u32 = 0xb7a590;
const CREAM: u32 = 0xcfbfa9;
const SHADE: u32 = 0x826e60;
const BIO: u32 = 0x84fff2;
const VIOLET: u32 = 0x9373f0;

fn material(c: u32) -> f32 {
    match c {
        GOLD | BRASS | AGE | GREEN => 20.,
        GLINT | TIDE => 24.,
        IVORY | WORN | CREAM | SHADE => 28.,
        BIO | VIOLET => 29.,
        _ => 3.,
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

// Parametric section loft. Normals follow the actual local contours, including
// the crown of the skull and the flared condyles at the ends of the long bones.
fn shell(m: &mut Mb, n: usize, k: usize, c: u32, f: impl Fn(f32, f32) -> V) {
    let off = m.verts.len() as u32;
    let mut pos = Vec::with_capacity((n + 1) * k);
    for i in 0..=n {
        for j in 0..k {
            pos.push(f(i as f32 / n as f32, TAU * j as f32 / k as f32));
        }
    }
    for i in 0..=n {
        for j in 0..k {
            let p = pos[i * k + j];
            let t = pos[(i + 1).min(n) * k + j] - pos[i.saturating_sub(1) * k + j];
            let s = pos[i * k + (j + 1) % k] - pos[i * k + (j + k - 1) % k];
            let norm = s.cross(t).try_normalize().unwrap_or(Y);
            let a = m.v(p, norm, hex(c), material(c), [0.; 4]);
            if i != 0 {
                let b = off + (i * k + (j + 1) % k) as u32;
                m.quad(a - k as u32, b - k as u32, b, a);
            }
        }
    }
}
fn bead(m: &mut Mb, p: V, r: V, c: u32, n: usize) {
    shell(m, n / 2, n, c, |t, a| {
        let b = (t - 0.5) * (PI - 0.009);
        p + r * v(b.cos() * a.cos(), b.sin(), -b.cos() * a.sin())
    });
}
fn spoke(a: f32) -> V {
    X * a.sin() + Y * a.cos()
}
fn mark(m: &mut Mb, p: V, from: V, to: V, w: f32, c: u32) {
    wire(m, &[p + from, p + to], w, c);
}
fn star(m: &mut Mb, p: V, d: V, r: f32, c: u32) {
    let perp = d.cross(Z);
    for j in 0..4 {
        let a = j as f32 * PI / 4.;
        let dir = d * a.cos() + perp * a.sin();
        let l = if j == 0 {
            r
        } else if j % 2 == 0 {
            0.64 * r
        } else {
            0.41 * r
        };
        tube(
            m,
            &[p - dir * l, p, p + dir * l],
            &[0.001, 0.136 * r, 0.001],
            6,
            &|_| hex(c),
            material(c),
            &|_| [0.; 4],
            true,
        );
    }
}

fn dial(m: &mut Mb, o: V, rng: &mut Rng) {
    // The bezel is machined in steps. The numeral ring is recessed below
    // raised borders and a third graduated track floats around the moon.
    turn(
        m,
        o,
        Z,
        &[
            (-0.286, 0.001, NIGHT),
            (-0.286, 1.398, NIGHT),
            (-0.25, 1.482, GREEN),
            (-0.203, 1.535, BRASS),
            (-0.179, 1.573, GOLD),
            (0.094, 1.573, BRASS),
            (0.156, 1.536, GOLD),
            (0.179, 1.511, GOLD),
            (0.18, 1.478, AGE),
            (0.09, 1.462, LAPIS),
            (0.09, 1.331, LAPIS),
            (0.125, 1.315, GOLD),
            (0.12, 1.281, BRASS),
            (0.083, 1.266, NIGHT),
            (0.084, 1.011, NIGHT),
            (0.124, 1.006, GOLD),
            (0.13, 0.957, GOLD),
            (0.077, 0.936, LAPIS),
            (0.077, 0.827, LAPIS),
            (0.125, 0.804, GOLD),
            (0.123, 0.78, GREEN),
            (0.055, 0.761, NIGHT),
            (0.055, 0.001, NIGHT),
        ],
        112,
    );
    for (r, z, w, c) in [
        (1.52, 0.163, 0.024, GOLD),
        (1.461, 0.1, 0.011, TIDE),
        (1.302, 0.128, 0.015, GLINT),
        (0.966, 0.126, 0.012, GOLD),
        (0.807, 0.127, 0.013, TIDE),
        (0.64, 0.072, 0.009, GOLD),
    ] {
        let p = o + Z * z;
        for i in 0..4 {
            curve(m, 38, w, c, |t| p + spoke((t + i as f32) * PI * 0.5) * r);
        }
    }
    for i in 0..120 {
        let a = i as f32 * TAU / 120.;
        let d = spoke(a);
        let c = if i % 5 == 0 { GLINT } else { GOLD };
        let p = o + Z * 0.102;
        mark(
            m,
            p,
            d * 1.332,
            d * if i % 5 == 0 { 1.445 } else { 1.393 },
            if i % 5 == 0 { 0.014 } else { 0.009 },
            c,
        );
        if i % 2 == 0 {
            mark(
                m,
                p,
                d * 0.89,
                d * if i % 10 == 0 { 0.821 } else { 0.852 },
                0.007,
                GOLD,
            );
        }
        if i % 10 == 5 {
            star(m, p + d * 1.145, d, 0.061, TIDE);
        }
        if i % 2 == 0 {
            let q = o + d * 1.575;
            let c = if i % 5 == 0 { GOLD } else { AGE };
            wire(m, &[q - Z * 0.2, q + Z * 0.113], 0.023, c);
            bolt(m, p + d * 1.511 + Z * 0.083, Z, 0.026, c);
        }
    }
    for (i, s) in [
        "XII", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI",
    ]
    .iter()
    .enumerate()
    {
        let d = spoke(i as f32 * TAU / 12.);
        let right = d.cross(Z);
        let p = o + d * 1.139 + Z * 0.105;
        let width = |c: char| if c == 'I' { 0.054 } else { 0.131 };
        let mut h = -0.5 * s.chars().map(width).sum::<f32>();
        for c in s.chars() {
            let l = width(c);
            let q = p + right * (h + l * 0.5);
            let y = d * 0.091;
            let x = right * (l * 0.396);
            if c == 'I' {
                mark(m, q, -y, y, 0.013, GOLD);
                for sign in [-1., 1.] {
                    mark(m, q, y * sign - x, y * sign + x, 0.009, GOLD);
                }
            } else {
                let b = if c == 'X' { x } else { V::ZERO };
                mark(m, q, y - x, -y + b, 0.015, GOLD);
                mark(m, q, y + x, -y - b, 0.011, GOLD);
            }
            h += l;
        }
    }
    for _ in 0..64 {
        let p = o + Z * 0.065 + spoke(rng.range(0., TAU)) * rng.range(0.1, 0.735);
        let r = rng.range(0.005, 0.019);
        bolt(m, p, Z, r, if rng.chance(0.36) { TIDE } else { GOLD });
    }
    // Crescent inlaid in enamel, with a thin polished rim around the dark limb.
    let moon = o + Z * 0.104 + Y * 0.07 - X * 0.035;
    let tip = 0.817_f32;
    let phase = |t: f32| spoke(-tip - t * (TAU - 2. * tip)) * 0.49;
    let inner = |t: f32| phase(t) + Y * 0.455 * (PI * t).sin();
    // Outer limb rotated toward the lower left.
    let rotate = Quat::from_rotation_z(-0.872);
    let cusp = |t: f32| moon + rotate * phase(t);
    let rim = |t: f32| moon + rotate * inner(t);
    for i in 0..96 {
        let t = i as f32 / 96.;
        let h = (i + 1) as f32 / 96.;
        let k = m.verts.len() as u32;
        for p in [cusp(t), rim(t), rim(h), cusp(h)] {
            m.v(p, Z, hex(GLINT), 24., [0., 0., 0., 0.92]);
        }
        m.quad(k, k + 1, k + 2, k + 3);
    }
    curve(m, 72, 0.014, GOLD, cusp);
    curve(m, 72, 0.011, GOLD, rim);
    star(m, moon + X * 0.235 + Y * 0.235, Y, 0.162, GLINT);
    for (j, (a, len)) in [(-1.092_f32, 0.894), (0.993, 1.211), (2.903, 1.382)]
        .into_iter()
        .enumerate()
    {
        let first = m.verts.len();
        let d = spoke(a);
        let x = d.cross(Z);
        let p = o + Z * (0.192 + j as f32 * 0.054);
        let c = if j == 2 { TIDE } else { GOLD };
        mark(
            m,
            p,
            d * (-0.273),
            d * len,
            if j == 0 { 0.036 } else { 0.018 },
            c,
        );
        let b = p - d * 0.29;
        ring(m, b, x * 0.049, d * 0.057, 0.012, c);
        if j != 2 {
            for s in [-1., 1.] {
                wire(
                    m,
                    &[
                        p + d * (len - 0.374),
                        p + d * (len - 0.239) + x * 0.087 * s,
                        p + d * len,
                    ],
                    0.017,
                    c,
                );
            }
            star(m, p + d * (len - 0.241), d, 0.079, GLINT);
        }
        // env.wgsl rotates these complete assemblies about the spindle.
        for w in &mut m.verts[first..] {
            w.sway[1] = -11. - j as f32;
            w.sway[2] = -TAU / [43200., 3600., 60.][j];
        }
    }
    drum(m, o + Z * 0.105, o + Z * 0.374, 0.125, BRASS);
    ring(m, o + Z * 0.369, X * 0.116, Y * 0.116, 0.013, GOLD);
    bead(m, o + Z * 0.365, v(0.083, 0.083, 0.067), TIDE, 16);
    // The service side is openwork with a pair of visible meshing wheels.
    for (x, y, r, n) in [
        (-0.424, 0.185, 0.777, 32),
        (0.646, -0.2, 0.384, 16),
        (0.016, -0.694, 0.207, 9),
    ] {
        let p = o + v(x, y, -0.337);
        ring(m, p, X * r, Y * r, 0.045, BRASS);
        ring(
            m,
            p - Z * 0.031,
            X * (r - 0.03),
            Y * (r - 0.03),
            0.021,
            GOLD,
        );
        drum(m, p - Z * 0.091, p + Z * 0.083, 0.114, BRASS);
        for i in 0..n {
            let d = spoke(i as f32 * TAU / n as f32);
            mark(m, p, d * r, d * (r + 0.083), 0.032, BRASS);
            if i % 4 == 0 {
                mark(m, p, V::ZERO, d * r, 0.035, GOLD);
            }
        }
    }
}

fn spire(m: &mut Mb, p: V, s: f32) {
    let h = |y: f32| p + Y * y * s;
    turn(
        m,
        p,
        Y,
        &[
            (0., 0.198 * s, BRASS),
            (0.086 * s, 0.204 * s, GOLD),
            (0.16 * s, 0.138 * s, GREEN),
            (0.3 * s, 0.095 * s, BRASS),
            (0.41 * s, 0.103 * s, GOLD),
            (0.48 * s, 0.083 * s, AGE),
            (0.79 * s, 0.009, GOLD),
        ],
        12,
    );
    bead(m, h(0.754), V::splat(0.055 * s), GLINT, 10);
    for i in 0..6 {
        let d = bearing(i as f32 * TAU / 6.);
        wire(
            m,
            &[h(0.1) + d * 0.18 * s, h(0.378) + d * 0.092 * s, h(0.781)],
            0.014 * s,
            GOLD,
        );
    }
}
fn clock(m: &mut Mb, rng: &mut Rng) {
    let first = m.verts.len();
    let o = Y * 2.87;
    turn(
        m,
        V::ZERO,
        Y,
        &[
            (-0.21, 1.715, NIGHT),
            (0.086, 1.865, AGE),
            (0.198, 1.836, GREEN),
            (0.244, 1.754, GOLD),
            (0.28, 1.647, AGE),
            (0.407, 1.626, LAPIS),
            (0.44, 1.503, GOLD),
            (0.479, 1.471, BRASS),
            (0.49, 1.226, NIGHT),
            (0.583, 1.161, BRASS),
            (0.672, 0.837, GREEN),
            (0.788, 0.657, GOLD),
            (1.09, 0.48, LAPIS),
            (1.174, 0.685, GOLD),
            (1.263, 0.787, BRASS),
            (1.527, 0.501, AGE),
            (1.621, 0.015, NIGHT),
        ],
        16,
    );
    for i in 0..32 {
        let d = bearing(i as f32 * TAU / 32.);
        let p = Y * 0.343 + d * if i % 2 == 0 { 1.64 } else { 1.61 };
        bolt(m, p, d, 0.066, if i % 4 == 0 { TIDE } else { GOLD });
        if i % 2 == 0 {
            wire(
                m,
                &[
                    Y * 0.603 + d * 1.123,
                    Y * 0.809 + d * 0.646,
                    Y * 1.09 + d * 0.493,
                    Y * 1.239 + d * 0.79,
                ],
                0.037,
                BRASS,
            );
        }
    }
    for i in 0..24 {
        let d = spoke(i as f32 * TAU / 24.);
        let a = o + d * 1.565;
        let b = o + d * 1.762;
        let x = d.cross(Z);
        for s in [-1., 1.] {
            curve(m, 12, 0.022, GOLD, |t| {
                a.lerp(b, t) + x * s * 0.086 * (PI * t).sin()
            });
        }
        bead(
            m,
            a.lerp(b, 0.45),
            V::splat(0.047),
            if i % 3 == 0 { TIDE } else { LAPIS },
            10,
        );
    }
    ring(m, o, X * 1.777, Y * 1.777, 0.037, BRASS);
    for side in [-1., 1.] {
        let d = X * side;
        let p = d * 1.826;
        turn(
            m,
            p,
            Y,
            &[
                (-0.104, 0.343, NIGHT),
                (0.154, 0.362, GREEN),
                (0.293, 0.274, BRASS),
                (0.356, 0.276, GOLD),
                (0.506, 0.19, BRASS),
                (2.39, 0.157, LAPIS),
                (2.468, 0.207, GOLD),
                (2.591, 0.13, AGE),
                (2.876, 0.153, BRASS),
                (3.062, 0.227, GOLD),
                (3.154, 0.212, AGE),
            ],
            8,
        );
        for i in 0..8 {
            let f = bearing(i as f32 * TAU / 8.);
            wire(
                m,
                &[p + Y * 0.451 + f * 0.197, p + Y * 2.45 + f * 0.165],
                0.019,
                GOLD,
            );
        }
        spire(m, p + Y * 3.132, 1.086);
        for z in [-0.109, 0.109] {
            let pivot = p + Z * z;
            wire(
                m,
                &[
                    pivot + Y * 0.431,
                    pivot + Y * 0.828 - d * 0.336,
                    pivot + Y * 1.235 - d * 0.614,
                    pivot + Y * 1.856 - d * 0.711,
                ],
                0.083,
                BRASS,
            );
            curve(m, 46, 0.031, GOLD, |t| {
                let a = t * TAU * 1.27;
                return pivot + Y * 1.31 - d * 0.275
                    + (Y * a.sin() + d * a.cos()) * (0.261 - 0.219 * t);
            });
            curve(m, 32, 0.045, BRASS, |t| {
                pivot + Y * (3.125 + 1.484 * t) - d * 1.738 * t * t
            });
        }
        let p = p + Z * 0.053 + Y * 2.801;
        bead(m, p + Z * 0.119, v(0.12, 0.198, 0.084), TIDE, 16);
        ring(m, p + Z * 0.16, X * 0.136, Y * 0.232, 0.022, GOLD);
    }
    spire(m, Y * 4.542, 1.19);
    dial(m, o, rng);
    let pose = Quat::from_rotation_y(0.4) * Quat::from_rotation_x(-0.104);
    // Tilt the clock above the plinth to catch the light from the slot.
    finish(
        m,
        first,
        v(-4.65, -5.25, -388.7) + Z * 0.272 + X * 0.115,
        pose,
    );
}

// Long bones are swept along quadratic arcs with independent width and
// depth so the broad flipper paddle and a flat rib have different sections.
fn bone(m: &mut Mb, a: V, b: V, bow: V, r: f32, end: f32, flat: f32, c: u32) {
    let d = (b - a).normalize();
    let l = (b - a).length();
    let side = if d.x.abs() < 0.92 { X } else { Z };
    let pos = |t: f32| a.lerp(b, t) + bow * (4. * t * (1. - t));
    let n = if l > 1. {
        22
    } else if r > 0.092 {
        12
    } else {
        8
    };
    shell(m, n, if n > 8 { 12 } else { 7 }, c, |t, theta| {
        let t2 = 0.5 - 0.5 * (PI * t).cos();
        let tangent = ((b - a) + bow * (4. - 8. * t2)).normalize();
        let x = tangent.cross(side).normalize_or_zero();
        let y = tangent.cross(x);
        let joint = 1. - (PI * t).sin();
        let k = lerp(r, end, t2)
            * (0.885 + 0.638 * joint * joint)
            * (t.min(1. - t) * n as f32 * 1.04).clamp(0.017, 1.);
        pos(t2) + (x * theta.cos() + y * (theta.sin() * flat)) * k
    });
}

fn meadow(m: &mut Mb, rng: &mut Rng, p: V, count: usize) {
    for _ in 0..count {
        let a = rng.range(0., TAU);
        let d = bearing(a);
        let q = p + d * rng.range(0., 0.182) - Y * 0.052;
        let h = rng.range(0.092, 0.294);
        let z = q + Y * h + d * h * 0.343;
        let c = if rng.chance(0.397) { BIO } else { VIOLET };
        wire(m, &[q, q + Y * h * 0.618, z], 0.012, 0x895885);
        for i in 0..5 {
            let dir = bearing(i as f32 * TAU / 5.);
            let top = z + Y * 0.068 + dir * 0.027;
            tube(
                m,
                &[z, top + dir * 0.014 - Y * 0.024, top],
                &[0.01, 0.014, 0.005],
                4,
                &|_| hex(c),
                29.,
                &|_| [0., 0., 0., 0.58],
                true,
            );
        }
    }
}

fn spine(t: f32) -> V {
    v(
        3.414 - 12.38 * t,
        0.245 + 2.354 * (-((t - 0.223) * 3.61).powi(2)).exp(),
        0.173 - 0.741 * (t * PI).sin() + 0.684 * (t * TAU).sin(),
    )
}
fn back(m: &mut Mb, rng: &mut Rng) {
    // Graduated centra with neural arch, dorsal spine and transverse processes.
    for i in 0..55 {
        let phase = |j: f32| (j / 55.) * (1.16 - 0.16 * j / 55.);
        let t = phase(i as f32);
        let a = spine(t);
        let b = spine(phase(i as f32 + 1.));
        let d = (b - a).normalize();
        let u = d.cross(Z).normalize();
        let z = u.cross(d);
        let r = 0.088 + 0.194 * (1. - t * t) * (0.738 + 0.29 * (t * PI).sin());
        let l = (b - a).length();
        let mid = (a + b) * 0.5;
        turn(
            m,
            a,
            d,
            &[
                (0.011, 0.005, SHADE),
                (0.013, r * 0.914, WORN),
                (0.033, r, IVORY),
                (l * 0.49, r * 0.765, CREAM),
                (l - 0.036, r * 0.954, IVORY),
                (l - 0.009, r * 0.89, WORN),
                (l - 0.007, 0.005, SHADE),
            ],
            14,
        );
        if i > 47 {
            continue;
        }
        let top = mid + u * r * 1.84;
        for side in [-1., 1.] {
            let q = mid + z * r * 0.685 * side + u * 0.44 * r;
            bone(
                m,
                q,
                top,
                z * side * r * 0.331,
                r * 0.324,
                r * 0.284,
                0.96,
                CREAM,
            );
            let w = if i < 4 {
                1.63
            } else if i > 36 {
                1.42
            } else {
                2.09
            };
            bone(
                m,
                q,
                mid + z * r * w * side + u * 0.322 * r + d * r * 0.349,
                -u * 0.121 * r,
                r * 0.412,
                r * 0.217,
                0.868,
                WORN,
            );
        }
        let h = if i < 6 {
            0.927
        } else {
            1.33 + 0.569 * (PI * t).sin()
        };
        let fracture = if matches!(i, 8 | 15 | 16 | 24 | 33 | 34 | 39 | 42) {
            0.46
        } else {
            1. + 0.111 * (i as f32 * 4.157).sin()
        };
        bone(
            m,
            top - u * r * 0.237,
            top + d * r * (0.733 + 0.161 * (i as f32 * 2.431).sin()) + u * r * h * fracture,
            -d * r * 0.124,
            r * 0.329,
            r * 0.248,
            1.17,
            IVORY,
        );
        if i % 6 == 1 {
            meadow(m, rng, mid + u * r * 1.238 + z * r, 4);
        }
    }
    // A gentle roll of the cage twists the ribs. On the exposed side a few
    // have snapped and the lower ends have settled beside the thorax.
    for side in [-1., 1.] {
        for j in 0..14 {
            let t = j as f32 / 13.;
            let root = spine(0.064 + t * 0.348);
            let p = root + Z * side * 0.31 + Y * 0.116;
            let wide = 0.782 + 1.021 * (PI * t * 0.932 + 0.21).sin() + rng.sym() * 0.057;
            let h = p.y + 0.128 - t * t * t * 0.47 + 0.117 * (j as f32 * 4.049 + side).sin();
            let broken = side > 0. && (j == 4 || j == 10 || j == 11);
            let extent = if broken { rng.range(0.312, 0.651) } else { 1. };
            let shape = |u: f32| {
                let a = u * 2.386;
                p + Z * side * (wide * a.sin() + u * 0.089)
                    - X * ((t * 0.767 + 0.184) * u + 0.174 * a.sin())
                    - Y * h * ((1. - a.cos()) * 0.58)
                    + Y * 0.098 * a.sin()
            };
            let mut path = vec![];
            let mut rad = vec![];
            for k in 0..=32 {
                let u = k as f32 / 32. * extent;
                path.push(shape(u));
                rad.push(
                    (0.095 + 0.027 * (t * PI).sin()) * (1. - 0.421 * u + 0.311 * (-18. * u).exp()),
                );
            }
            tube(
                m,
                &path,
                &rad,
                12,
                &|s| mul3(hex(IVORY), 0.968 - 0.253 * s),
                28.,
                &|_| [0.; 4],
                true,
            );
            if j % 3 == 1 {
                meadow(m, rng, shape(0.346) + Y * 0.055, 6);
            }
            if broken {
                let q = shape(1.) + Z * 0.489;
                bone(
                    m,
                    v(q.x, 0.041, q.z),
                    v(q.x - 0.76, 0.06, q.z + 0.343),
                    Z * 0.144,
                    0.085,
                    0.066,
                    0.927,
                    CREAM,
                );
            }
        }
    }
}

// Occipital shield, lateral orbital bars and the split roof of a long
// toothless rostrum. The two detached mandibular rami settle independently.
fn skull(m: &mut Mb, rng: &mut Rng) {
    let core = v(4.259, 1.585, 0.);
    shell(m, 32, 40, CREAM, |t, a| {
        let k = (0.012 + PI * 0.992 * t).sin();
        let wa = 0.95 * k.powf(0.62);
        let depression = 0.86 + 0.126 * (a * 3.).cos() + 0.063 * (a * 5. + t * PI).sin();
        core + X * (t - 0.461) * 2.383
            + Y * (wa * a.cos() * depression + 0.18 - 0.483 * t)
            + Z * (wa * a.sin() * (1.15 - 0.147 * (3. * a).cos()))
    });
    bead(
        m,
        core - X * 0.588 + Y * 0.308,
        v(0.643, 0.554, 0.674),
        IVORY,
        24,
    );
    for side in [-1., 1.] {
        let d = Z * side;
        let eye = core + X * 0.294 + d * 1.331 - Y * 0.182;
        // The zygomatic arch projects beyond the narrower braincase.
        let socket = |t: f32| {
            eye + X * (0.519 * t.cos())
                + Y * (0.333 * t.sin() - 0.099 * t.cos())
                + d * (0.057 * (2. * t).cos())
        };
        shell(m, 44, 14, IVORY, |t, a| {
            let theta = t * TAU;
            let r = 0.129 + 0.068 * theta.sin() + 0.019 * (3. * theta).cos();
            socket(theta) + (Z * a.cos() + (X * theta.cos() + Y * theta.sin()) * a.sin()) * r
        });
        bone(
            m,
            core - X * 0.662 + Y * 0.063 + d * 0.438,
            socket(PI),
            d * 0.196,
            0.417,
            0.178,
            1.2,
            IVORY,
        );
        bone(
            m,
            core + Y * 0.49 + d * 0.29,
            socket(1.351),
            Y * 0.039,
            0.334,
            0.238,
            1.16,
            IVORY,
        );
        bone(
            m,
            core + X * 0.512 + Y * 0.312 + d * 0.379,
            socket(0.295),
            -X * 0.039,
            0.31,
            0.225,
            1.117,
            CREAM,
        );
        let jaw = |t: f32| {
            v(
                3.711 + 5.274 * t,
                0.154 + 0.831 * (1. - t).powi(5) + 0.068 * (t * PI) * t * t,
                0.,
            ) + d * (0.997 * (1. - t.powi(3)) + 0.563 * (PI * t).sin() + 0.108)
        };
        shell(m, 56, 19, CREAM, |t, a| {
            let r = (0.248 - 0.157 * t + 0.157 * (-28. * t).exp())
                * (t.min(1. - t) * 56.).clamp(0.016, 1.);
            jaw(t) + Y * (a.cos() * r * 1.263) + Z * (a.sin() * r * 0.78)
        });
        bone(
            m,
            jaw(0.039),
            jaw(0.103) + Y * 0.744 + X * 0.142,
            X * 0.073,
            0.277,
            0.047,
            0.677,
            WORN,
        );
        bead(m, jaw(0.012), v(0.292, 0.433, 0.295), WORN, 18);
        let snout = |t: f32| {
            v(
                4.655 + 4.296 * t,
                1.658 - 1.024 * t + 0.144 * (PI * t).sin(),
                0.,
            ) + d * (0.492 * (1. - t) + 0.22 * (PI * t).sin() + 0.057)
        };
        shell(m, 52, 23, IVORY, |t, a| {
            let k = (1. - t).powf(0.72);
            let w = (0.061 + k * 0.572) * (t.min(1. - t) * 52.).clamp(0.03, 1.);
            snout(t)
                + Y * ((0.664 - 0.374 * t) * a.cos() * w)
                + Z * w * a.sin()
                + Y * (a.sin() * side * w * (-0.44 + 0.182 * t))
        });
        bone(
            m,
            core + Y * 0.71 + d * 0.214,
            snout(0.904) + Y * 0.108 - d * 0.047,
            Y * 0.126 - d * 0.184,
            0.154,
            0.047,
            1.123,
            CREAM,
        );
        for j in 0..22 {
            let t = 0.179 + 0.716 * j as f32 / 22.;
            let r = 0.061 + (1. - t).powf(0.72) * 0.572;
            let p = snout(t) + d * 0.886 * r - Y * (0.7 - 0.28 * t) * r;
            bone(
                m,
                p,
                p - X * 0.107 - Y * r * 0.108,
                Y * 0.018,
                0.012,
                0.008,
                0.76,
                SHADE,
            );
            if j % 4 == 1 {
                let q = jaw(t) + d * (0.197 - 0.119 * t) + Y * 0.055;
                bead(m, q, v(0.023, 0.013, 0.009), SHADE, 8);
            }
        }
        meadow(m, rng, socket(1.771) + Y * 0.157, 9);
        meadow(m, rng, jaw(0.46) + Y * 0.194, 7);
    }
    bone(
        m,
        core + Y * 0.134,
        v(8.744, 0.603, 0.),
        -Y * 0.103,
        0.318,
        0.056,
        1.095,
        WORN,
    );
    meadow(m, rng, core - X * 0.153 + Y * 0.958, 9);
}

fn flipper(m: &mut Mb, rng: &mut Rng, side: f32) {
    let d = Z * side;
    let socket = v(2.251, 0.952, 0.) + d * 1.967;
    // A broad fan-shaped scapula tapering toward the humeral head.
    shell(m, 26, 28, CREAM, |t, a| {
        let r = (0.24 + t * 0.634) * (t.min(1. - t) * 18.).clamp(0.017, 1.);
        socket + Y * (t * 1.434) - X * t * 0.637 - d * (0.401 * t * t) + X * r * a.cos()
            - Z * r * (0.178 * a.sin() + 0.224 * a.cos() * a.cos() * side)
            + Y * r * 0.232 * a.cos()
    });
    for k in [-0.652, 0., 0.785] {
        bone(
            m,
            socket - X * 0.127 + Y * 0.204,
            socket + Y * (1.327 + 0.138 * k) + X * (-0.602 + 0.719 * k) - d * 0.293,
            d * 0.14,
            0.092,
            0.057,
            0.862,
            IVORY,
        );
    }
    let elbow = v(1.91, 0.357, 0.) + d * 2.656;
    let wrist = v(1.04, 0.134, 0.) + d * 3.428;
    bone(m, socket, elbow, X * 0.061, 0.245, 0.217, 1.23, WORN);
    bead(m, socket, v(0.236, 0.194, 0.267), IVORY, 18);
    for k in [-1., 1.] {
        let a = X * 0.148 * k + d * 0.105 * k;
        bone(
            m,
            elbow + a,
            wrist + a * 1.25,
            a * 0.49,
            0.124,
            0.135,
            1.157,
            CREAM,
        );
    }
    for finger in 0..4 {
        let offset = finger as f32 - 1.5;
        let k = X * 0.204 * offset + d * 0.172 * offset;
        let dir = (-X * (1. - offset * 0.087) + d * (0.669 + 0.086 * offset)).normalize();
        let n = [5, 8, 7, 5][finger];
        let q = wrist + k;
        bead(m, q, v(0.126, 0.077, 0.122), WORN, 10);
        for j in 0..n {
            let t = j as f32 / n as f32;
            let e = q + dir * (j as f32 * 0.306 + 0.087) - X * 0.092 * t * t - Y * 0.085 * t;
            let r = 0.088 - 0.044 * t;
            bone(
                m,
                e,
                e + dir * (0.296 - 0.029 * t),
                Y * 0.013,
                r,
                r * 0.936,
                1.14,
                IVORY,
            );
        }
    }
    meadow(m, rng, wrist + 0.061 * Y, 6);
}
// Brittle stars trail thin articulated arms across the sediment in the
// shelter of the jaw and the long bones of the flipper. Their luminous
// lateral spines are paired rather than a continuous line of light.
fn brittle(m: &mut Mb, base: V, size: f32, phase: f32) {
    let p = base + Y * size * 0.047;
    let skin = 0xa06c85;
    let tint = if phase < 2.1 { VIOLET } else { BIO };
    shell(m, 10, 25, skin, |t, a| {
        let r = 0.195 * size * (1. + 0.083 * (5. * (a - phase)).cos()) * (t * PI).sin();
        p + bearing(a) * r + Y * size * (t - 0.5) * 0.146
    });
    for i in 0..5 {
        let a = phase + i as f32 * TAU / 5.;
        let d = bearing(a);
        let side = d.cross(Y);
        let l = 0.772 + 0.102 * (phase * 3.1 + a * 8.12).sin();
        let path = |t: f32| {
            p + d * size * (0.119 + l * t)
                + side * size * t * (0.117 * (t * 9.2 + a * 2.).sin() + 0.152 * a.cos())
                + Y * size * (0.014 * (27. * t + a).sin() - 0.029 * t)
        };
        let q = p + d * size * 0.091;
        bead(m, q + Y * size * 0.064, V::splat(0.019 * size), tint, 8);
        let mut centers = Vec::with_capacity(27);
        let mut widths = Vec::with_capacity(27);
        for k in 0..=26 {
            let t = k as f32 / 26.;
            let c = path(t);
            let r = (0.051 - 0.046 * t) * size;
            centers.push(c);
            widths.push(r * if k % 2 == 0 { 0.936 } else { 1.08 });
            if k % 3 == 2 {
                for sign in [-1., 1.] {
                    let e = c + (side * (sign * 1.783) + d * 0.79 + Y * 0.67) * r;
                    wire(m, &[c, e], 0.007 * size, skin);
                    if k % 6 == 2 {
                        bead(m, e, V::splat(0.011 * size), tint, 6);
                    }
                }
            }
        }
        tube(
            m,
            &centers,
            &widths,
            7,
            &|t| mix3(hex(skin), hex(0x6c548e), t),
            3.,
            &|_| [0.; 4],
            true,
        );
    }
}

fn bivalves(m: &mut Mb, rng: &mut Rng, p: V) {
    for _ in 0..13 {
        let c = p + bearing(rng.range(0., TAU)) * rng.range(0.015, 0.292);
        let h = rng.range(0.085, 0.231);
        let d = bearing(rng.range(0., TAU));
        let up = (Y + d * rng.range(0.527, 1.974)).normalize();
        let x = up.cross(d).normalize();
        let y = up.cross(x);
        let color = if rng.chance(0.439) {
            0x423956
        } else {
            0x2b4457
        };
        shell(m, 12, 12, color, |t, a| {
            let r = (0.15 + 0.289 * t) * (t * PI).sin().max(0.).sqrt();
            c + (up * t + (x * a.cos() * 0.617 + y * a.sin()) * r) * h
        });
        curve(m, 10, 0.0038, 0xa897b1, |t| {
            let r = (0.15 + 0.289 * t) * (t * PI).sin().max(0.);
            c + (up * t + y * r.sqrt() * ((0.15 + 0.289 * t).sqrt())) * h
        });
    }
}

fn scavengers(m: &mut Mb, rng: &mut Rng) {
    for (x, z, size, phase) in [
        (-3.142, 2.155, 0.533, 1.163),
        (-5.882, -2.419, 0.472, 3.173),
        (0.121, 2.954, 0.392, 4.06),
        (2.925, 2.843, 0.371, 1.891),
        (4.262, 2.337, 0.707, 1.241),
        (5.592, -2.49, 0.566, 3.846),
        (6.719, 2.504, 0.445, 4.031),
    ] {
        brittle(m, v(x, 0., z), size, phase);
    }
    for (x, z) in [
        (-7.129, -1.843),
        (-4.184, -1.612),
        (-4.448, -0.582),
        (-1.925, 1.107),
        (0.571, 3.022),
        (0.806, 3.364),
        (2.586, -2.033),
        (3.823, 1.412),
        (5.334, 1.682),
        (5.701, 1.627),
        (6.96, 1.417),
        (7.947, -0.992),
    ] {
        bivalves(m, rng, v(x, -0.024, z));
    }
}

// Dark mineral-stained patches shelter the borers, while little raised
// collars and a bleached lip catch the side light. Sample directly from
// the bone mesh so that the colonies follow every turn of the ribs.
fn colonies(m: &mut Mb, first: usize, rng: &mut Rng) {
    let end = m.verts.len();
    let mut count = 0;
    for _ in 0..1600 {
        let id = first + rng.range(0., (end - first - 1) as f32) as usize;
        let w = m.verts[id];
        if w.col[3] != 28. || w.nrm[1] < -0.36 || w.pos[1] < 0.075 {
            continue;
        }
        let p = V::from(w.pos);
        let n = V::from(w.nrm);
        let x = n.any_orthonormal_vector();
        let y = n.cross(x);
        let size = if p.x > 3.4 && p.y > 0.65 { 1.32 } else { 0.93 };
        for j in 0..5 {
            let k = rng.range(0.021, 0.063) * size;
            let q = p + (x * rng.sym() + y * rng.sym()) * k * 1.22;
            let d = (n + x * rng.sym() * 0.32 + y * rng.sym() * 0.27).normalize();
            let h = k * rng.range(0.46, 1.46);
            let c = if j % 2 == 0 { 0x8f7d76 } else { 0x556860 };
            turn(
                m,
                q,
                d,
                &[
                    (-k, k, c),
                    (0., k, c),
                    (h * 0.84, k * 0.689, c),
                    (h, k * 0.58, 0xc2b294),
                    (h * 0.87, k * 0.41, 0x423838),
                    (0., 0.001, 0x29293a),
                ],
                6,
            );
        }
        if count % 12 == 0 {
            for _ in 0..6 {
                let q = p + x * rng.sym() * 0.055 + y * rng.sym() * 0.046;
                let t = q + n * rng.range(0.104, 0.246) + Y * 0.078 + x * rng.sym() * 0.067;
                let b = q.lerp(t, 0.578) + y * 0.017;
                wire(m, &[q - n * 0.026, b, t], 0.012, 0x776073);
                for side in [-1., 1.] {
                    wire(
                        m,
                        &[t, t + n * 0.037 + x * side * 0.017, t + n * 0.069],
                        0.008,
                        0xd57d95,
                    );
                }
            }
        }
        count += 1;
        if count == 210 {
            break;
        }
    }
}
fn sediment(m: &mut Mb, rng: &mut Rng) {
    for i in 0..162 {
        let t = rng.range(0., 1.);
        let mut p = if i < 101 {
            spine(t)
        } else {
            v(3.65 + 4.824 * t, 0., 0.)
        };
        p.y = -0.084;
        p.z += rng.sym() * if t > 0.67 && i < 101 { 1.12 } else { 2.24 };
        let r = rng.range(0.126, 0.581);
        let h = rng.range(0.09, 0.194);
        bead(
            m,
            p,
            v(r, h, r * 0.671),
            if i % 3 == 0 { 0x1b3046 } else { 0x253951 },
            10,
        );
        if i % 9 == 0 {
            meadow(m, rng, p + Y * h, 6);
        }
        for _ in 0..3 {
            let q = p + bearing(rng.range(0., TAU)) * rng.range(0.076, 0.711) + Y * 0.091;
            let scale = rng.range(0.035, 0.133);
            bead(
                m,
                q,
                v(scale, scale * 0.342, scale * 0.596),
                if rng.chance(0.307) { SHADE } else { 0x344456 },
                6,
            );
        }
    }
}

pub(super) fn build(m: &mut Mb, seed: u64) {
    let mut rng = Rng::new(seed ^ 0x681d_bc52);
    let first = m.verts.len();
    clock(m, &mut rng);
    let skeleton = m.verts.len();
    back(m, &mut rng);
    skull(m, &mut rng);
    for side in [-1., 1.] {
        flipper(m, &mut rng, side);
    }
    let hard = m.verts.len();
    sediment(m, &mut rng);
    scavengers(m, &mut rng);
    for w in &mut m.verts[skeleton..hard] {
        if w.col[3] == 28. {
            let p = V::from(w.pos);
            let pattern = (p.x * 7.32 + p.z * 9.3 + p.y * 4.7).sin()
                * (p.x * 13.63 - p.z * 5.11 + p.y * 17.7).cos();
            let pore = (p.x * 81.88 + p.y * 57.257 + p.z * 91.84).sin();
            let stain = smoothstep(0.469, 0.736, fbm3(p * 2.74, 3, 552) + 0.071 * pattern);
            let pit = smoothstep(0.879, 1., pore) * stain;
            let erosion = (0.811 + 0.164 * pattern + 0.057 * pore + 0.137 * w.nrm[1])
                * (0.55 + 0.45 * smoothstep(0., 0.68, p.y));
            for (c, absorb) in w.col[..3].iter_mut().zip([0.643, 0.501, 0.532]) {
                *c *= erosion * (1. - absorb * stain) * (1. - 0.52 * pit);
            }
            w.pos =
                (p + V::from(w.nrm) * (0.0117 * pattern + 0.0036 * pore - 0.024 * pit)).to_array();
        }
    }
    colonies(m, skeleton, &mut rng);
    finish(
        m,
        skeleton,
        v(0., -5.9, -410.),
        Quat::from_rotation_y(-0.258),
    );
    for w in &mut m.verts[first..] {
        if (w.col[3] == 24. || w.col[3] == 29.) && w.sway[3] == 0. {
            w.sway[3] = 0.743;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn abyss_clock_and_whale_fall_are_finite_grounded_and_clear() {
        let mut m = Mb {
            verts: vec![],
            idx: vec![],
        };
        build(&mut m, 41);
        let tris = m.idx.len() / 3;
        eprintln!("Abyss relics {} vertices {tris} triangles", m.verts.len());
        assert!(tris <= 500000, "{tris} triangles");
        assert!(m.idx.iter().all(|&i| (i as usize) < m.verts.len()));
        let mut feet = [false; 2];
        let mut crown = [false; 2];
        let mut lights = [0; 2];
        let mut hands = [0; 3];
        let spindle = v(-4.651024, -2.395507, -388.702423);
        let axis = v(0.3873143, 0.10381262, 0.9160844);
        for w in &m.verts {
            let p = V::from(w.pos);
            let n = V::from(w.nrm);
            assert!(
                p.is_finite() && n.is_normalized() && w.col.iter().all(|v| v.is_finite()),
                "bad vertex {p:?} normal {n:?}"
            );
            let i = (p.z < -400.) as usize;
            if i == 0 {
                if w.sway[1] < 0. {
                    let j = (-11. - w.sway[1]) as usize;
                    let period = [43200., 3600., 60.][j];
                    assert!((period * w.sway[2] + TAU).abs() < 0.00001);
                    let plane = 0.192 + j as f32 * 0.054;
                    assert!(((p - spindle).dot(axis) - plane).abs() < 0.042);
                    hands[j] += 1;
                }
                assert!(
                    (p.x + 4.65).hypot(p.z + 388.7) < 3.35,
                    "clock exceeds pad {p:?}"
                );
            } else {
                assert!(
                    p.x.abs() < 10.1 && (p.z + 410.).abs() < 6.5,
                    "whale exceeds pad {p:?}"
                );
            }
            feet[i] |= p.y < [-5.25, -5.9][i];
            crown[i] |= p.y > [-0.14, -2.78][i];
            if w.col[3] == 24. + 5. * i as f32 {
                assert!(w.sway[3] > 0. && w.sway[3] <= 1.);
                lights[i] += 1;
            }
        }
        assert_eq!(feet, [true, true]);
        assert_eq!(crown, [true, true]);
        assert!(lights.iter().all(|&n| n > 100));
        assert!(hands.iter().all(|&n| n > 60));
    }
}
