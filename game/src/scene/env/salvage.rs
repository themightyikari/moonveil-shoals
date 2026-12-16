//! Lantern Forest. The two pieces of salvage use their own local, metre-scale
//! frames. The bell leans on a boulder, the tug heels to its damaged side.
use super::*;
use glam::{vec3 as v, Vec3 as V};
const X: V = V::X;
const Y: V = V::Y;
const Z: V = V::Z;
const GOLD: u32 = 0xf2c46a;
const BRASS: u32 = 0xc18a42;
const AGED: u32 = 0x92603b;
const OXIDE: u32 = 0x4f9284;
const BLACK: u32 = 0x272d32;
const IRON: u32 = 0x434b4c;
const RUST: u32 = 0x985133;
const SCALE: u32 = 0xbd7143;
const RED: u32 = 0xa33b25;
const GREEN: u32 = 0x328281;
const IVORY: u32 = 0xd9c8a2;
const TEAK: u32 = 0x946247;
const HEMP: u32 = 0xa79067;
const AMBER: u32 = 0xffd971;
const GLASS: u32 = 0x71dcbd;
const GASKET: u32 = 0x121f29;
const LIME: u32 = 0xd6c498;

fn material(c: u32) -> f32 {
    match c {
        GOLD | BRASS | AGED | OXIDE => 20.,
        TEAK => 21.,
        HEMP => 25.,
        LIME => 26.,
        AMBER | GLASS => 29.,
        _ => 28.,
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
        if r > 0.065 { 12 } else { 7 },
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
fn chain(m: &mut Mb, start: V, to: V, sag: f32, n: usize, r: f32) {
    let point = |t: f32| start.lerp(to, t) - Y * (sag * 4. * t * (1. - t));
    let mut last = Z;
    for i in 0..n {
        let a = point(i as f32 / n as f32);
        let b = point((i + 1) as f32 / n as f32);
        let d = (b - a).normalize();
        last = (last - d * d.dot(last)).try_normalize().unwrap_or(X);
        let side = if i % 2 == 0 { last } else { d.cross(last) };
        ring(
            m,
            (a + b) * 0.5,
            (b - a) * 0.52 + d * r,
            side * (2.9 * r),
            r,
            if i % 3 == 0 { RUST } else { IRON },
        );
    }
}
fn colonies(m: &mut Mb, rng: &mut Rng, p: V, n: V, count: usize) {
    let x = n.any_orthonormal_vector();
    let y = n.cross(x);
    for _ in 0..count {
        let q = p + x * rng.sym() * 0.13 + y * rng.sym() * 0.11;
        let axis = (n + x * rng.sym() * 0.37 + y * rng.sym() * 0.38).normalize();
        let r = rng.range(0.023, 0.059);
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

// Pressed frame, leather seal, domed glass and a separately fitted guard.
fn viewport(m: &mut Mb, p: V, d: V, r: f32, lit: u32) {
    let x = Y.cross(d);
    let rim = [
        (-0.49, 0.90, AGED),
        (-0.16, 1.02, OXIDE),
        (-0.11, 1.03, BRASS),
        (-0.06, 0.99, GOLD),
        (-0.03, 0.95, BRASS),
        (0., 0.93, BRASS),
        (0.02, 0.89, GOLD),
        (0.02, 0.72, BRASS),
        (0.01, 0.69, AGED),
        (-0.038, 0.676, GASKET),
        (-0.08, 0.66, GASKET),
    ]
    .map(|(h, a, c)| (h * r, a * r, c));
    turn(m, p, d, &rim, 56);
    let glass = [
        (-0.09, 0.67, 0.11),
        (-0.04, 0.64, 0.27),
        (0.007, 0.57, 0.55),
        (0.04, 0.43, 0.93),
        (0.064, 0.29, 1.12),
        (0.074, 0.14, 1.),
        (0.076, 0.001, 0.91),
    ];
    let i = m.verts.len();
    turn(m, p, d, &glass.map(|(h, a, _)| (h * r, a * r, lit)), 48);
    for (j, w) in m.verts[i..].iter_mut().enumerate() {
        let n = V::from(w.nrm);
        let depth = glass[j / 48].2 * (0.632 - 0.31 * n.y);
        let rgb = mul3(hex(lit), depth);
        w.col[..3].copy_from_slice(&rgb);
    }
    ring(
        m,
        p + d * 0.016 * r,
        x * 0.72 * r,
        Y * 0.72 * r,
        0.026 * r,
        GOLD,
    );
    for j in 0..16 {
        let t = j as f32 * TAU / 16.;
        let a = p + (x * t.sin() + Y * t.cos()) * 0.823 * r + d * 0.016 * r;
        bolt(m, a, d, 0.044 * r, if j % 5 == 0 { OXIDE } else { GOLD });
    }
    for i in [-1., 0., 1.] {
        let w = 0.34 * i;
        let span = (0.75f32.powi(2) - w * w).sqrt();
        curve(m, 14, 0.031 * r, if i < 0. { OXIDE } else { AGED }, |t| {
            let u = t * 2. - 1.;
            p + (d * (0.02 + 0.127 * (1. - u * u)) + x * w + Y * (u * span)) * r
        });
    }
    curve(m, 14, 0.036 * r, AGED, |t| {
        let u = t * 2. - 1.;
        p + (d * (0.023 + 0.157 * (1. - u * u)) + x * (0.75 * u)) * r
    });
}

fn wheel(m: &mut Mb, p: V, d: V, r: f32, c: u32) {
    let x = d.any_orthonormal_vector();
    let y = d.cross(x);
    ring(m, p, x * r, y * r, 0.027, c);
    drum(m, p - d * 0.04, p + d * 0.05, r * 0.24, BRASS);
    bolt(m, p + d * 0.05, d, r * 0.144, IRON);
    for j in 0..6 {
        let t = TAU * j as f32 / 6.;
        let outward = x * t.sin() + y * t.cos();
        wire(m, &[p, p + outward * r], 0.018, c);
        if r > 0.3 {
            drum(m, p + outward * r, p + outward * (r + 0.12), 0.028, TEAK);
        }
    }
}

fn bell(m: &mut Mb, rng: &mut Rng) {
    let first = m.verts.len();
    let profile = [
        (0., 1.31, BLACK),
        (0., 1.47, IRON),
        (0.04, 1.52, AGED),
        (0.13, 1.52, OXIDE),
        (0.175, 1.48, GOLD),
        (0.18, 1.43, BRASS),
        (0.26, 1.437, AGED),
        (0.30, 1.405, IRON),
        (0.33, 1.42, BRASS),
        (0.38, 1.42, GOLD),
        (0.415, 1.39, BRASS),
        (0.56, 1.35, OXIDE),
        (0.62, 1.34, AGED),
        (0.735, 1.32, BRASS),
        (0.745, 1.38, BRASS),
        (0.77, 1.4, GOLD),
        (0.85, 1.4, BRASS),
        (0.89, 1.365, AGED),
        (0.91, 1.305, BLACK),
        (0.95, 1.29, BRASS),
        (1.23, 1.27, BRASS),
        (1.69, 1.26, AGED),
        (2.18, 1.26, BRASS),
        (2.38, 1.26, BRASS),
        (2.42, 1.29, AGED),
        (2.43, 1.34, BRASS),
        (2.46, 1.355, GOLD),
        (2.51, 1.355, AGED),
        (2.54, 1.34, BLACK),
        (2.56, 1.36, GOLD),
        (2.62, 1.36, OXIDE),
        (2.65, 1.33, BRASS),
        (2.66, 1.264, AGED),
    ];
    turn(m, V::ZERO, Y, &profile, 96);
    let dome = |t: f32| (2.65 + 1.15 * t.sin(), 1.264 * t.cos());
    let top: Vec<_> = (0..=30)
        .map(|i| {
            let (h, r) = dome(i as f32 * 1.566 / 30.);
            (h, r, if i < 4 { OXIDE } else { BRASS })
        })
        .collect();
    turn(m, V::ZERO, Y, &top, 96);
    // Clamping hoops, gussets, seams and raised strengthening ribs.
    for i in 0..64 {
        let a = TAU * i as f32 / 64.;
        let d = bearing(a);
        for (h, r) in [(0.222, 1.43), (0.813, 1.39), (2.487, 1.35), (2.596, 1.35)] {
            bolt(
                m,
                Y * h + d * r,
                d,
                0.038,
                if (i + 2) % 9 == 0 { OXIDE } else { GOLD },
            );
        }
        if i % 8 == 4 {
            curve(m, 23, 0.049, if i % 16 == 4 { GOLD } else { OXIDE }, |t| {
                let (h, r) = dome(t * 1.33);
                Y * h + d * r
            });
            wire(
                m,
                &[
                    Y * 0.14 + d * 1.49,
                    Y * 0.77 + d * 1.375,
                    Y * 1.08 + d * 1.268,
                    Y * 2.31 + d * 1.265,
                    Y * 2.55 + d * 1.34,
                ],
                0.056,
                AGED,
            );
        }
        if i % 8 == 0 {
            let a = Y * 0.14 + d * 1.43;
            let b = Y * 0.733 + d * 1.334;
            let side = Y.cross(d) * 0.075;
            panel(
                m,
                [a - side, a + side, b + side, b - side].map(|p| p + d * 0.052),
                d * 0.068,
                OXIDE,
                1.,
            );
        }
    }
    for i in 0..4 {
        let d = bearing(i as f32 * PI * 0.5);
        viewport(
            m,
            d * 1.424 + Y * 1.68,
            d,
            if i == 0 { 0.754 } else { 0.573 },
            if i % 2 == 0 { AMBER } else { GLASS },
        );
    }
    // Handrails stand clear of the hull on bronze stand-offs. Small pipes
    // wrap the shell and meet a pair of valves beneath the lifting bail.
    for j in 0..4 {
        let a = (j as f32 + 0.5) * PI / 2.;
        let d = bearing(a);
        let side = Y.cross(d);
        for sign in [-1., 1.] {
            let dir = bearing(a + sign * 0.094);
            for y in [1.09, 2.26] {
                drum(m, Y * y + dir * 1.22, Y * y + dir * 1.321, 0.090, OXIDE);
            }
            wire(
                m,
                &[
                    dir * 1.28 + Y * 1.09,
                    dir * 1.43 + Y * 1.09,
                    dir * 1.49 + Y * 1.16,
                    dir * 1.49 + Y * 2.19,
                    dir * 1.43 + Y * 2.26,
                    dir * 1.28 + Y * 2.26,
                ],
                0.035,
                BRASS,
            );
        }
        wire(
            m,
            &[
                Y * 0.33 + d * 1.34,
                Y * 0.463 + d * 1.465,
                Y * 2.73 + d * 1.46,
                Y * 2.81 + d * 1.365,
                Y * 2.81 + d * 1.18,
            ],
            0.041,
            OXIDE,
        );
        for h in [0.64, 1.28, 2.18, 2.68] {
            drum(m, Y * h + d * 1.46, Y * (h + 0.063) + d * 1.46, 0.066, GOLD);
        }
        let tap = d * 1.532 + Y * 1.72;
        drum(m, tap - d * 0.29, tap + d * 0.073, 0.106, BRASS);
        wheel(
            m,
            tap + d * 0.09,
            d,
            0.217,
            if j % 2 == 0 { RED } else { OXIDE },
        );
        if j % 2 == 1 {
            let q = Y * 3.40 + d * 1.07;
            drum(m, q - d * 0.45, q, 0.195, OXIDE);
            drum(m, q, q + d * 0.034, 0.165, IVORY);
            ring(m, q + d * 0.04, side * 0.17, Y * 0.17, 0.023, GOLD);
            for k in -5..=5 {
                let tick = k as f32 * 0.423;
                let radial = Y * tick.cos() + side * tick.sin();
                wire(
                    m,
                    &[q + d * 0.04 + radial * 0.112, q + d * 0.04 + radial * 0.146],
                    0.008,
                    IRON,
                );
            }
            wire(
                m,
                &[
                    q + d * 0.05 + side * 0.043,
                    q + d * 0.05 - side * 0.092 + Y * 0.072,
                ],
                0.011,
                RED,
            );
            bolt(m, q + d * 0.056, d, 0.029, IRON);
        }
    }
    turn(
        m,
        V::ZERO,
        Y,
        &[
            (3.67, 0.51, AGED),
            (3.73, 0.53, OXIDE),
            (3.77, 0.52, GOLD),
            (3.82, 0.48, BRASS),
            (3.83, 0.32, AGED),
            (3.92, 0.31, OXIDE),
            (3.94, 0.34, BRASS),
            (4., 0.34, GOLD),
            (4.03, 0.28, BRASS),
            (4.03, 0.005, AGED),
        ],
        48,
    );
    for i in 0..15 {
        bolt(
            m,
            Y * 3.817 + bearing(i as f32 * TAU / 15.) * 0.421,
            Y,
            0.04,
            GOLD,
        );
    }
    ring(m, Y * 4.193, X * 0.324, Y * 0.325, 0.092, AGED);
    ring(m, Y * 4.552, Z * 0.175, Y * 0.235, 0.054, OXIDE);
    let anchor = Y * 2.58 - bearing(0.87) * 1.47;
    for i in 0..3 {
        let q = anchor + Y * (0.285 * i as f32);
        drum(m, q, q + Y * 0.084, 0.099, BRASS);
    }
    wire(
        m,
        &[
            anchor - Y * 0.22,
            anchor + Y * 0.91,
            Y * 3.7 - bearing(0.87) * 1.26,
            Y * 3.7 - bearing(0.87) * 0.41,
        ],
        0.065,
        AGED,
    );
    wire(
        m,
        &[anchor - Y * 0.22, anchor - Y * 0.22 + bearing(0.87) * 0.31],
        0.066,
        BRASS,
    );
    for _ in 0..55 {
        let a = rng.range(0., TAU);
        let d = bearing(a);
        let (h, r) = if rng.chance(0.65) {
            (0.54, 1.36)
        } else {
            (2.58, 1.35)
        };
        colonies(m, rng, Y * h + d * r, d, 7);
    }
    let pose =
        Quat::from_rotation_z(0.237) * Quat::from_rotation_x(0.082) * Quat::from_rotation_y(0.475);
    let origin = v(-3.93, kelp_height(-3.93, -108.) - 0.26, -108.);
    finish(m, first, origin, pose);
    // The recovered end of the riser has slipped over the shoulder and
    // rests on the leeward rock. The cable continues along the bottom.
    let place = |p: V| origin + pose * p;
    let first_link = place(Y * 4.71);
    let lead = place(v(-0.79, 4.14, -0.80));
    let foot = place(v(-1.35, 3.41, -1.14));
    chain(m, first_link, lead, -0.22, 8, 0.029);
    chain(m, lead, foot, -0.064, 7, 0.03);
    let stone = v(-5.97, kelp_height(-5.97, -108.25) + 0.37, -108.25);
    // The outcrop helper sinks its satellites into Moonveil's floor. Here
    // each fragment sits independently on the Lantern Forest's sloped bed.
    let rock_start = m.verts.len();
    geology::rubble(m, stone, v(0.967, 1.22, 1.08), 0x7319, 5);
    for (j, (x, z, size)) in [
        (-2.71, -107.6, v(0.45, 0.39, 0.42)),
        (-2.92, -107.071, v(0.412, 0.314, 0.431)),
        (-3.10, -106.70, v(0.31, 0.216, 0.242)),
        (-3.375, -106.62, v(0.227, 0.199, 0.24)),
        (-2.43, -107.12, v(0.23, 0.141, 0.16)),
        (-3.08, -106.271, v(0.127, 0.08, 0.108)),
        (-2.90, -108.96, v(0.42, 0.314, 0.361)),
    ]
    .into_iter()
    .enumerate()
    {
        let p = v(x, kelp_height(x, z) + size.y * 0.17, z);
        geology::rubble(m, p, size, 2100 + j as u32, 3);
    }
    let tie = v(-6.35, kelp_height(-6.35, -107.04) + 0.05, -107.04);
    chain(m, foot, tie, 0.10, 25, 0.032);
    for j in 0..11 {
        let x = -5.55 + rng.range(-1.01, 0.86);
        let z = -106.94 + rng.sym() * 0.48;
        let r = if j == 1 { 0.52 } else { rng.range(0.09, 0.28) };
        geology::rubble(
            m,
            v(x, kelp_height(x, z) + 0.04, z),
            v(r, r * 0.78, r * 1.32),
            24 + j * 5,
            2,
        );
    }
    for w in &mut m.verts[rock_start..] {
        let p = V::from(w.pos);
        let ridge = fbm3(p * 3.3, 3, 821);
        let crust = smoothstep(0.44, 0.78, ridge + w.nrm[1] * 0.20);
        let rgb = mix3(hex(0x394843), hex(0x878346), crust);
        w.col[..3].copy_from_slice(&rgb);
    }
}

// Fore is +X. The screw sits below the overhanging counter at the after end,
// with a skeg below and a high, raked stem cutting the far end of the sheer.
const AFT: f32 = -7.88;
const FORE: f32 = 8.72;
fn shell(x: f32, h: f32, side: f32) -> V {
    let u = (x / FORE).max(0.);
    let a = (x / AFT).max(0.);
    let q = (1. - u.powf(2.75)).max(0.);
    let z = 2.17 * q.powf(0.846) * (1. - a.powf(4.4)).max(0.).sqrt();
    let beam = (h * 1.94).sin().max(0.).powf(0.493);
    let keel = 1.63 * smoothstep(0.57, 1., a) + 0.59 * u.powi(4);
    let rail = 2.44 + 0.79 * u.powi(3) + 0.21 * a.powi(2);
    v(
        x - 0.93 * u.powi(3) * (1. - h) + a.powi(5) * (1. - h) * 0.52,
        lerp(keel, rail, h),
        side * (0.025 + z * beam),
    )
}
fn rail(x: f32, s: f32) -> V {
    shell(x, 1., s)
}
fn deck(x: f32) -> V {
    let p = rail(x, 0.);
    p - Y * 0.106
}
fn hull(m: &mut Mb, rng: &mut Rng, s: f32) {
    let normal = Z * s;
    let gap = if s > 0. {
        (-4.92, -0.10)
    } else {
        (-3.38, -1.15)
    };
    for row in 0..7 {
        let h0 = row as f32 / 7.;
        let h1 = h0 + 1. / 7.;
        let base = [AGED, RED, RED, IRON, GREEN, GREEN, IRON][row];
        let d = smoothstep(0.19, 0.81, h1);
        let center = -2.36;
        let left = lerp(center, gap.0, d) + rng.sym() * 0.35;
        let right = lerp(center, gap.1, d) + rng.sym() * 0.35;
        let spans = if row == 0 {
            vec![(AFT, FORE)]
        } else {
            vec![(AFT, left), (right, FORE)]
        };
        for (start, end) in spans {
            let mut a = start;
            while end - a > 0.001 {
                let b = (a + rng.range(1.08, 1.93)).min(end);
                let count = ((b - a) / 0.16).ceil() as usize;
                let l = h0 + 0.003;
                let h = h1 - 0.002;
                let tint = rng.range(0.72, 1.18);
                let c = if rng.chance(0.14) { RUST } else { base };
                let off = normal * rng.range(-0.003, 0.012);
                for j in 0..count {
                    let x = lerp(a, b, j as f32 / count as f32);
                    let y = lerp(a, b, (j + 1) as f32 / count as f32);
                    let q = [
                        shell(x, l, s),
                        shell(y, l, s),
                        shell(y, h, s),
                        shell(x, h, s),
                    ]
                    .map(|p| p + off);
                    panel(m, q, normal * 0.044, c, tint);
                    if row > 1 && j % 2 == 0 {
                        let p = q[0].lerp(q[3], 0.80);
                        bolt(
                            m,
                            p + normal * 0.009,
                            normal,
                            0.024,
                            if row > 3 { SCALE } else { IRON },
                        );
                    }
                }
                if b - a > 0.21 && row > 1 {
                    for t in [0.14, 0.44, 0.74] {
                        let p = shell(b - 0.053, lerp(l, h, t), s) + off;
                        bolt(m, p, normal, 0.028, RUST);
                    }
                }
                a = b + 0.009;
            }
            if row > 0 {
                let (e, sign) = if start == AFT {
                    (end, 1.)
                } else {
                    (start, -1.)
                };
                // Ruptured strakes flare outwards at the torn opening.
                for j in 0..6 {
                    let h = lerp(h0, h1, j as f32 / 6.);
                    let p = shell(e, h, s);
                    let q = shell(e, h + (h1 - h0) / 6., s);
                    let torn = normal * rng.range(0.04, 0.23) + X * sign * rng.range(0.08, 0.30)
                        - Y * rng.sym() * 0.075;
                    panel(
                        m,
                        [p, p + torn, q + torn * 0.57, q],
                        normal * 0.023,
                        if j % 3 == 0 { SCALE } else { RUST },
                        0.79,
                    );
                }
            }
        }
    }
    for (a, b) in [(AFT, gap.0), (gap.1, FORE)] {
        for (h, r, c) in [
            (0.674, 0.066, BLACK),
            (0.715, 0.029, SCALE),
            (0.878, 0.051, IVORY),
            (1., 0.068, RUST),
        ] {
            curve(m, 63, r, c, |t| shell(lerp(a, b, t), h, s) + normal * 0.035);
        }
        let mut x = a + 0.14;
        while x < b - 0.20 {
            let top = rail(x, s);
            let end = (x + 0.86).min(b);
            let height = if x > 6.21 { 0.61 } else { 0.47 };
            let h = if x < -6.2 { 0.37 } else { height };
            if x > 0.2 && x < 3.86 || x < -6.7 || x > 5.8 {
                wire(m, &[top, top + Y * h], 0.032, RUST);
                for y in [0.49 * h, h] {
                    line(m, top + Y * y, rail(end, s) + Y * y, 0.016, 0.023, IVORY);
                }
                if end == b || x + 0.86 >= 3.82 || x < -6.7 {
                    wire(m, &[rail(end, s), rail(end, s) + Y * h], 0.029, RUST);
                }
            }
            x += 0.86;
        }
    }
    // Exposed bent web frames in the machinery space.
    for j in 0..23 {
        let x = -7.39 + 0.678 * j as f32;
        let height = if x > gap.0 && x < gap.1 {
            rng.range(0.37, 0.92)
        } else {
            1.
        };
        let kink = rng.sym() * 0.33;
        let point = |t: f32| {
            let p = shell(x, t * height, s);
            p - normal * 0.091
                + if height < 1. {
                    (normal * 0.15 + X * kink) * t.powi(4)
                } else {
                    V::ZERO
                }
        };
        for i in 0..11 {
            let a = point(i as f32 / 11.);
            let b = point((i + 1) as f32 / 11.);
            let w = X * 0.064;
            panel(m, [a - w, a + w, b + w, b - w], normal * 0.09, RUST, 1.);
        }
        curve(m, 14, 0.032, SCALE, |t| point(t) - normal * 0.097);
    }
    for x in [0.66, 1.53, 2.4, 3.27, 4.14, 5.01] {
        let p = shell(x, 0.80, s) + normal * 0.037;
        let d = (normal + X * 0.012 * x * x).normalize();
        let right = Y.cross(d);
        drum(m, p - d * 0.063, p, 0.171, AGED);
        drum(m, p, p + d * 0.024, 0.136, GASKET);
        ring(
            m,
            p + d * 0.03,
            Y * 0.157,
            right * 0.157,
            0.028,
            if x < 4. { OXIDE } else { BRASS },
        );
    }
    // Streaks from iron fasteners following the curvature of the shell.
    for _ in 0..77 {
        let x = rng.range(0.23, 7.39);
        let from = rng.range(0.75, 1.);
        let len = rng.range(0.04, 0.237);
        let w = rng.range(0.014, 0.06);
        let drip =
            |u: f32, t: f32| shell(x + w * u * (1.03 - t), from - len * t, s) + normal * 0.016;
        for j in 0..4 {
            let a = j as f32 * 0.25;
            let b = a + 0.25;
            face(
                m,
                [drip(-1., a), drip(1., a), drip(1., b), drip(-1., b)],
                RUST,
                1. - a * 0.48,
            );
        }
    }
    for _ in 0..43 {
        let x = rng.range(-6.75, 6.79);
        if x > gap.0 && x < gap.1 {
            continue;
        }
        let p = shell(x, rng.range(0.48, 1.), s);
        colonies(m, rng, p + normal * 0.022, normal, 6);
    }
}

fn hull_deck(m: &mut Mb, rng: &mut Rng) {
    for s in [-1., 1.] {
        hull(m, rng, s);
    }
    for (start, end) in [(AFT, -4.85), (-0.14, FORE)] {
        let count = ((end - start) / 0.27).ceil() as usize;
        for j in 0..count {
            let x = lerp(start, end, j as f32 / count as f32);
            let y = lerp(start, end, (j + 1) as f32 / count as f32);
            let q = |x: f32, k: f32| deck(x) + Z * rail(x, k).z;
            for i in 0..10 {
                if start == AFT && i >= 7 && x > -5.6 && rng.chance(0.34) {
                    continue;
                }
                let a = i as f32 * 0.2 - 1.;
                let b = a + 0.196;
                panel(
                    m,
                    [q(x, a), q(y, a), q(y, b), q(x, b)],
                    Y * 0.093,
                    if i % 3 == 0 { TEAK } else { AGED },
                    rng.range(0.65, 1.14),
                );
            }
        }
    }
    for j in 0..24 {
        let x = -7.46 + 0.656 * j as f32;
        let y = x + 0.66;
        beam(m, shell(x, 0., 0.), shell(y, 0., 0.), 0.29, 0.29, IRON);
        if !(-4.6..-0.32).contains(&x) {
            let p = deck(x) - Y * 0.133;
            beam(
                m,
                p - Z * rail(x, 1.).z,
                p + Z * rail(x, 1.).z,
                0.162,
                0.19,
                RUST,
            );
        }
    }
    for x in [AFT, FORE] {
        curve(m, 19, 0.097, IRON, |t| shell(x, t, 0.));
    }
}

fn machinery(m: &mut Mb, rng: &mut Rng) {
    // A Scotch boiler with a riveted shell, two furnace mouths and a tube
    // sheet visible through the breach. The smoke box leads into a raked stack.
    let center = v(-2.38, 1.46, 0.08);
    let axis = (Z + X * 0.21).normalize();
    let side = Y.cross(axis);
    let front = center + axis * 1.06;
    drum(m, center - axis * 1.32, front, 1.228, RUST);
    for i in 0..5 {
        let p = front - axis * (0.027 + i as f32 * 0.568);
        ring(m, p, side * 1.22, Y * 1.22, 0.052, IRON);
        for j in 0..28 {
            let a = j as f32 * TAU / 28.;
            let n = side * a.sin() + Y * a.cos();
            bolt(m, p + n * 1.258, n, 0.034, SCALE);
        }
    }
    ring(m, front, side * 1.08, Y * 1.08, 0.056, SCALE);
    for d in [-1., 1.] {
        let p = front + side * d * 0.416 - Y * 0.388;
        drum(m, p, p + axis * 0.108, 0.362, IRON);
        drum(m, p + axis * 0.107, p + axis * 0.113, 0.29, GASKET);
        ring(m, p + axis * 0.106, side * 0.305, Y * 0.305, 0.056, SCALE);
        for j in -2..=2 {
            let q = p + side * j as f32 * 0.101 + axis * 0.135;
            let span = Y * (0.31f32.powi(2) - (j as f32 * 0.101).powi(2)).sqrt();
            wire(m, &[q - span, q + span], 0.021, RUST);
        }
    }
    for j in 0..5 {
        for k in -5..=5 {
            let q = side * (k as f32 * 0.161) + Y * (0.179 + 0.163 * j as f32);
            if q.length() > 0.974 {
                continue;
            }
            drum(
                m,
                front + q - axis * 0.02,
                front + q + axis * 0.03,
                0.066,
                BLACK,
            );
        }
    }
    for j in 0..4 {
        let p = v(-3.75 + 0.149 * j as f32, 0.83, 1.59);
        let q = p + Y * (1.78 + 0.17 * j as f32);
        wire(
            m,
            &[
                p,
                q - Y * 0.16,
                q + X * 0.12,
                q + X * 0.75,
                q + X * 0.94 - Z * 0.17,
                q + X * 0.94 - Z * 1.52,
            ],
            0.061,
            if j == 2 { OXIDE } else { RUST },
        );
        drum(m, p + Y * 0.43, p + Y * 0.51, 0.10, BRASS);
    }
    let foot = v(-1.68, 2.13, -0.12);
    let up = v(-0.221, 1., -0.029).normalize();
    let stack = [
        (0., 0.84, BLACK),
        (0.73, 0.84, RUST),
        (0.82, 0.86, SCALE),
        (0.87, 0.84, IRON),
        (1.07, 0.617, RUST),
        (1.17, 0.60, IRON),
        (1.32, 0.57, BLACK),
        (2.06, 0.56, IRON),
        (2.12, 0.57, RUST),
        (2.14, 0.58, AGED),
        (2.18, 0.58, IVORY),
        (2.34, 0.58, IVORY),
        (2.37, 0.58, RED),
        (2.95, 0.57, RED),
        (2.98, 0.58, IVORY),
        (3.17, 0.58, IVORY),
        (3.20, 0.58, BLACK),
        (3.81, 0.58, IRON),
        (3.84, 0.64, RUST),
        (3.96, 0.64, SCALE),
        (3.99, 0.59, BLACK),
        (3.99, 0.514, BLACK),
        (3.87, 0.513, GASKET),
        (0.97, 0.51, GASKET),
    ];
    turn(m, foot, up, &stack, 64);
    let radial = up.cross(Z).normalize();
    let back = up.cross(radial);
    for k in 0..48 {
        let a = k as f32 * TAU / 48.;
        let d = radial * a.sin() + back * a.cos();
        for (h, r) in [(0.8, 0.852), (1.39, 0.57), (3.9, 0.64)] {
            bolt(m, foot + up * h + d * r, d, 0.033, RUST);
        }
        if k % 5 == 0 {
            let p = foot + up * rng.range(1.41, 3.81) + d * 0.56;
            colonies(m, rng, p, d, 6);
        }
    }
    for d in [radial, -radial] {
        let q = foot + d * 0.71;
        wire(
            m,
            &[q + up * 0.99, q + up * 3.19, q + up * 3.43 + d * 0.12],
            0.069,
            RUST,
        );
        for h in [1.5, 2.67] {
            wire(
                m,
                &[q + up * h - d * 0.20, q + up * h + d * 0.025],
                0.037,
                IRON,
            );
        }
    }
    for s in [-1., 1.] {
        let p = foot + up * 3.76 + back * s * 0.55;
        line(m, p, rail(-5.71, s), 0.33, 0.022, IRON);
        line(m, p, v(0.04, 4.47, s * 1.5), 0.13, 0.018, RUST);
    }
}
fn screw(m: &mut Mb) {
    let hub = v(-7.11, 0.81, 0.);
    drum(m, hub - X * 0.43, hub + X * 2.74, 0.145, IRON);
    drum(m, hub - X * 0.25, hub + X * 0.28, 0.238, OXIDE);
    for k in 0..4 {
        let a = k as f32 * PI / 2. + 0.375;
        let along = Y * a.sin() + Z * a.cos();
        let across = Y * a.cos() - Z * a.sin();
        let blade = |t: f32, s: f32| {
            let span = (t * PI).sin().max(0.).sqrt();
            hub + along * (0.19 + 0.606 * t)
                + across * (0.25 * t * t + s * 0.244 * span)
                + X * (s * 0.113 * span + 0.084 * t * t)
        };
        for j in 0..15 {
            let t = j as f32 / 15.;
            let u = (j + 1) as f32 / 15.;
            panel(
                m,
                [blade(t, -1.), blade(t, 1.), blade(u, 1.), blade(u, -1.)],
                X * 0.046,
                if j < 9 { AGED } else { OXIDE },
                1.,
            );
        }
    }
    let p = v(-7.58, 0.36, -0.044);
    wire(m, &[p - Y * 0.12, p + Y * 1.8], 0.091, RUST);
    let aft = v(-0.68, 0., 0.26);
    panel(
        m,
        [p, p + aft - Y * 0.13, p + aft + Y * 0.94, p + Y * 1.15],
        Z * 0.108,
        RUST,
        0.83,
    );
    for h in [0.16, 0.82] {
        wire(m, &[p + Y * h, p + Y * h + aft], 0.065, IRON);
    }
}

fn wheelhouse(m: &mut Mb) {
    const FLOOR: f32 = 2.32;
    const ROOF: f32 = 4.61;
    let corners = [
        v(0.12, FLOOR, 1.31),
        v(2.6, FLOOR, 1.31),
        v(3.23, FLOOR, 0.75),
        v(3.23, FLOOR, -0.75),
        v(2.6, FLOOR, -1.31),
        v(0.12, FLOOR, -1.31),
    ];
    for j in 0..6 {
        let a = corners[j];
        let b = corners[(j + 1) % 6];
        let out = (b - a).normalize().cross(Y);
        let n = [4, 1, 3, 1, 4, 4][j];
        let high = Y * (ROOF - FLOOR);
        let sill = Y * 1.11;
        let lintel = Y * 2.13;
        let middle = v(1.57, FLOOR, 0.);
        let awning = |p: V| middle + high + (p - middle) * 1.15;
        panel(
            m,
            [middle + high, awning(a), awning(b), middle + high],
            Y * 0.12,
            GREEN,
            0.94,
        );
        beam(m, awning(a), awning(b), 0.091, 0.157, IVORY);
        beam(m, a, b, 0.15, 0.17, RUST);
        beam(m, a + sill, b + sill, 0.163, 0.097, TEAK);
        beam(m, a + lintel, b + lintel, 0.15, 0.12, IRON);
        for k in 0..n {
            let p = a.lerp(b, k as f32 / n as f32);
            let q = a.lerp(b, (k + 1) as f32 / n as f32);
            beam(
                m,
                p,
                p + high,
                0.111,
                0.105,
                if k == 0 { RUST } else { IVORY },
            );
            if !(j == 5 && k == 1) {
                for row in 0..6 {
                    let y = row as f32 * 0.18;
                    let t = Y * y;
                    panel(
                        m,
                        [p + t, q + t, q + t + Y * 0.175, p + t + Y * 0.175],
                        out * 0.089,
                        if row == 0 || row == 5 { GREEN } else { IVORY },
                        0.81,
                    );
                }
                for h in [0.25, 0.80, 1.19, 2.01] {
                    bolt(m, p + out * 0.049 + Y * h, out, 0.028, RUST);
                }
            }
            if k % 2 == 0 {
                let v0 = p + sill;
                wire(
                    m,
                    &[
                        v0 + Y * 0.10,
                        v0 + Y * 0.435,
                        v0 + Y * 0.49 + (q - p) * 0.18,
                    ],
                    0.024,
                    TEAK,
                );
            }
        }
    }
    let helm = v(2.57, 3.51, 0.);
    drum(m, helm - Y * 1.26, helm, 0.076, IRON);
    drum(m, helm - X * 0.26, helm + X * 0.12, 0.079, BRASS);
    wheel(m, helm - X * 0.21, X, 0.385, TEAK);
    for j in 0..7 {
        let a = v(0.451, 2.48 + 0.28 * j as f32, 1.51);
        wire(m, &[a, a + X * 0.47], 0.025, RUST);
    }
    for x in [0.451, 0.921] {
        wire(
            m,
            &[
                v(x, 2.36, 1.51),
                v(x, 4.78, 1.51),
                v(x, 4.87, 1.38),
                v(x, 4.87, 1.16),
                v(x, 4.59, 1.08),
            ],
            0.032,
            IRON,
        );
    }
    for s in [-1., 1.] {
        let p = v(2.37, ROOF, s * 1.16);
        drum(m, p, p + Y * 0.21, 0.111, IRON);
        drum(
            m,
            p + Y * 0.2,
            p + Y * 0.37,
            0.087,
            if s > 0. { GLASS } else { RED },
        );
        drum(m, p + Y * 0.36, p + Y * 0.42, 0.124, BRASS);
    }
    let air = v(1.14, ROOF, 0.);
    drum(m, air, air + Y * 0.32, 0.082, BRASS);
    turn(
        m,
        air + Y * 0.25,
        X,
        &[
            (-0.18, 0.042, BRASS),
            (0.15, 0.055, BRASS),
            (0.35, 0.076, OXIDE),
            (0.58, 0.138, BRASS),
            (0.592, 0.152, GOLD),
            (0.6, 0.122, BLACK),
            (0.31, 0.041, GASKET),
        ],
        24,
    );
}
fn tug(m: &mut Mb, rng: &mut Rng) {
    let first = m.verts.len();
    hull_deck(m, rng);
    screw(m);
    machinery(m, rng);
    wheelhouse(m);
    working_deck(m, rng);
    let pose =
        Quat::from_rotation_y(0.123) * Quat::from_rotation_z(0.032) * Quat::from_rotation_x(0.218);
    let center = v(1., kelp_height(1., -126.) - 0.285, -126.);
    finish(m, first, center, pose);
}

pub(super) fn build(m: &mut Mb, seed: u64) {
    let first = m.verts.len();
    let mut rng = Rng::new(seed ^ 0x4c61_6e74_6572_6e73);
    bell(m, &mut rng);
    tug(m, &mut rng);
    stain(m, first);
}

// Iron twin-drum windlass and the short length of cable still in the hawse.
fn winch(m: &mut Mb) {
    let p = deck(5.12) + Y * 0.48;
    for x in [-0.29, 0.29] {
        let a = p + X * x;
        beam(
            m,
            a - Z * 0.91 - Y * 0.38,
            a + Z * 0.91 - Y * 0.38,
            0.175,
            0.208,
            IRON,
        );
    }
    drum(m, p - Z, p + Z, 0.102, RUST);
    for s in [-1., 1.] {
        let d = Z * s;
        let a = p + d * 0.443;
        let q = p + d * 0.836;
        panel(
            m,
            [
                q - X * 0.34 - Y * 0.36,
                q + X * 0.34 - Y * 0.36,
                q + X * 0.141 + Y * 0.15,
                q - X * 0.141 + Y * 0.15,
            ],
            d * 0.097,
            GREEN,
            0.76,
        );
        drum(m, a - d * 0.21, a + d * 0.21, 0.23, IRON);
        for sign in [-1., 1.] {
            let b = a + d * sign * 0.201;
            drum(m, b - d * 0.046, b + d * 0.047, 0.347, RUST);
            for j in 0..8 {
                let t = TAU * j as f32 / 8.;
                let n = X * t.sin() + Y * t.cos();
                wire(
                    m,
                    &[b + d * 0.047 + n * 0.104, b + d * 0.047 + n * 0.318],
                    0.022,
                    SCALE,
                );
            }
        }
        curve(m, 116, 0.031, HEMP, |t| {
            a + d * lerp(-0.136, 0.136, t)
                + (X * (TAU * 5. * t).cos() + Y * (TAU * 5. * t).sin()) * 0.251
        });
        let chock = rail(7.34, s);
        drum(m, q, q + d * 0.175, 0.125, BRASS);
        line(m, a + Y * 0.241, chock, 0.094, 0.041, HEMP);
        let hawse = shell(7.34, 0.764, s);
        let axis = (d + X * 0.50).normalize();
        let x = Y.cross(axis);
        drum(m, hawse - axis * 0.085, hawse + axis * 0.095, 0.224, RUST);
        drum(m, hawse + axis * 0.094, hawse + axis * 0.103, 0.158, GASKET);
        ring(m, hawse + axis * 0.13, x * 0.186, Y * 0.186, 0.046, SCALE);
        let eye = hawse + axis * 0.26 - Y * 0.48;
        chain(m, hawse + axis * 0.105, eye, 0.009, 4, 0.027);
        if s > 0. {
            // Folded flukes hug the bow under a broken shank.
            let head = eye - Y * 0.907 - X * 0.377;
            ring(m, eye + X * 0.02, x * 0.081, Y * 0.099, 0.031, IRON);
            beam(m, eye, head, 0.127, 0.135, RUST);
            let bar = (x - Y * 0.25).normalize();
            drum(m, head - bar * 0.451, head + bar * 0.451, 0.096, IRON);
            for k in [-1., 1.] {
                let p = head + bar * 0.327 * k;
                panel(
                    m,
                    [
                        p - bar * 0.118,
                        p + bar * 0.118,
                        p + bar * 0.088 + Y * 0.247 + axis * 0.192,
                        p - bar * 0.044 + Y * 0.363 + axis * 0.234,
                    ],
                    axis * 0.057,
                    RUST,
                    0.92,
                );
            }
        }
    }
    for x in [-5.69, 3.73, 6.56] {
        for s in [-1., 1.] {
            let p = rail(x, s) - Z * s * 0.34 - Y * 0.053;
            beam(m, p - X * 0.316, p + X * 0.316, 0.316, 0.139, RUST);
            for k in [-1., 1.] {
                let p = p + X * 0.168 * k;
                drum(m, p, p + Y * 0.318, 0.092, IRON);
                drum(m, p + Y * 0.296, p + Y * 0.352, 0.126, SCALE);
                if x < 0. {
                    ring(m, p + Y * 0.188, Z * 0.124, X * 0.124, 0.032, HEMP);
                }
            }
        }
    }
    for x in [-6.11, 4.33, 6.26] {
        let p = rail(x, 1.) + v(0., -0.61, 0.246);
        ring(m, p, X * 0.322, Y * 0.322, 0.117, BLACK);
        for z in [-0.086, 0.086] {
            ring(m, p + Z * z, X * 0.306, Y * 0.306, 0.035, IRON);
        }
        for t in [-1., 1.] {
            wire(
                m,
                &[
                    p + X * t * 0.121 + Y * 0.21 + Z * 0.082,
                    p + X * t * 0.121 + Y * 0.439 + Z * 0.095,
                    rail(x + t * 0.198, 1.),
                ],
                0.022,
                HEMP,
            );
        }
    }
}

// The trawl boom dropped over the aft rail. A pair of blocks remain hanging
// in the parted stay. The bent mast and loose shrouds read against open water.
fn working_deck(m: &mut Mb, rng: &mut Rng) {
    let hinge = deck(-5.762) + Y * 0.33;
    let head = hinge + v(-0.356, 2.713, -0.371);
    drum(m, hinge - Y * 0.48, head, 0.139, RUST);
    drum(m, hinge - Y * 0.26, hinge + Y * 0.22, 0.234, IRON);
    let end = hinge + v(-2.59, 0.744, 1.762);
    drum(m, hinge, end, 0.108, SCALE);
    let cross = Z * 0.93;
    let step = hinge.lerp(head, 0.771);
    beam(m, step - cross, step + cross, 0.091, 0.12, IRON);
    for s in [-1., 1.] {
        line(m, step + cross * s, rail(-5.21, s), 0.22, 0.019, IRON);
        line(m, head, step + cross * s, 0.041, 0.017, RUST);
        for t in [0.44, 0.694, 0.917] {
            let a = hinge.lerp(head, t);
            wire(m, &[a, a + Y * 0.062], 0.156, AGED);
        }
        line(
            m,
            head + Z * 0.055 * s,
            end + Z * 0.055 * s,
            if s > 0. { 0.08 } else { 0.44 },
            0.022,
            HEMP,
        );
    }
    for q in [end, head] {
        drum(m, q - Z * 0.109, q + Z * 0.109, 0.173, IRON);
        drum(m, q - Z * 0.087, q + Z * 0.087, 0.188, RUST);
        bolt(m, q + Z * 0.108, Z, 0.084, GOLD);
    }
    let block = end + v(0.118, -1.518, 0.061);
    chain(m, end, block, 0.013, 12, 0.027);
    curve(m, 24, 0.041, SCALE, |t| {
        let a = t * 5.02;
        block + Y * ((a.cos() - 1.) * 0.159) + X * (0.114 * a.sin())
    });
    // Low fish hold hatch and separate battens, part of the cover staved in.
    let p = deck(-6.757) + Y * 0.11;
    for k in [-1., 1.] {
        let w = X * 0.533 * k;
        let d = Z * 0.723 * k;
        beam(m, p + w - Z * 0.769, p + w + Z * 0.769, 0.088, 0.31, GREEN);
        beam(m, p + d - X * 0.551, p + d + X * 0.551, 0.089, 0.32, RUST);
    }
    for j in 0..7 {
        let a = p + X * (j as f32 * 0.164 - 0.501) + Y * 0.179;
        let k = if j == 2 || j == 3 {
            rng.range(-0.37, 0.05)
        } else {
            0.80
        };
        beam(m, a - Z * 0.795, a + Z * k, 0.156, 0.069, TEAK);
    }
    let heel = deck(4.046) - Z * 0.46;
    let mast = heel + v(0.68, 3.12, -0.161);
    drum(m, heel, mast, 0.084, AGED);
    drum(m, heel, heel + Y * 0.378, 0.181, IRON);
    let peak = mast + v(0.398, 0.547, -0.115);
    wire(m, &[mast, peak], 0.074, RUST);
    let yard = heel.lerp(mast, 0.84);
    beam(m, yard - Z * 1.03, yard + Z * 1.03, 0.076, 0.087, AGED);
    line(m, head, v(-2.98, 5.71, -0.34), 0.43, 0.019, BLACK);
    line(m, v(-1.96, 5.73, -0.34), peak, 0.662, 0.019, BLACK);
    line(m, peak, rail(8.44, 1.), 0.29, 0.021, RUST);
    for d in [-1., 1.] {
        let p = yard + Z * d * 1.03;
        let q = rail(4.35, d);
        line(m, peak, p, 0.06, 0.019, IRON);
        line(m, p, q, 0.23, 0.018, HEMP);
    }
    // A fallen life ring with four faded strips of sailcloth around the rim.
    let buoy = v(2.017, 2.94, 1.439);
    ring(m, buoy, X * 0.357, Y * 0.357, 0.097, RED);
    for j in 0..4 {
        let a = j as f32 * PI * 0.5 + 0.188;
        curve(m, 9, 0.104, IVORY, |t| {
            let b = a + 0.33 * t;
            buoy + X * 0.357 * b.cos() + Y * 0.357 * b.sin()
        });
    }
    line(
        m,
        buoy + Y * 0.319,
        v(2.319, 3.421, 1.335),
        0.032,
        0.025,
        HEMP,
    );
    line(
        m,
        buoy + Y * 0.333,
        v(1.717, 3.421, 1.335),
        0.032,
        0.025,
        HEMP,
    );
    winch(m);
}

fn stain(m: &mut Mb, first: usize) {
    // Surface-scale patina still reads when the shader's fine pits disappear.
    let rust = hex(RUST);
    let green = hex(OXIDE);
    for w in &mut m.verts[first..] {
        let mat = w.col[3];
        if mat != 20. && mat != 28. {
            continue;
        }
        let [x, y, z] = w.pos;
        let deposit = fbm2(x * 1.19 + z * 0.67, y * 0.76 + z * 0.46, 3, 582);
        let tide = smoothstep(-1.78, -4.99, y);
        let tint = if mat == 20. { green } else { rust };
        let fade = smoothstep(0.49, 0.94, deposit + tide * 0.107 - 0.11 * w.nrm[1]);
        for (i, c) in tint.into_iter().enumerate() {
            w.col[i] = lerp(w.col[i], c, fade * 0.73) * (0.864 + 0.218 * deposit);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grounded_salvage_clear_of_crossings() {
        let mut m = Mb {
            verts: Vec::new(),
            idx: Vec::new(),
        };
        build(&mut m, 7);
        eprintln!(
            "Salvage {} vertices, {} triangles",
            m.verts.len(),
            m.idx.len() / 3
        );
        assert!(m.verts.len() < 380_000);
        assert!(m.idx.iter().all(|&i| (i as usize) < m.verts.len()));
        let mut buried = [false; 2];
        let mut high = [false; 2];
        for w in &m.verts {
            let p = V::from(w.pos);
            assert!(
                p.is_finite() && V::from(w.nrm).is_normalized(),
                "{p:?} {:?}",
                w.nrm
            );
            assert!(w.col.iter().all(|c| c.is_finite()));
            let piece = usize::from(p.z < -120.);
            if !buried[piece] || !high[piece] {
                let altitude = p.y - kelp_height(p.x, p.z);
                buried[piece] |= altitude < 0.;
                high[piece] |= altitude > 4.;
            }
            if p.y > -2. {
                assert!(
                    p.x > -9.5 && (p.z < -120. || p.x.abs() > 2.),
                    "blocked crossing at {p:?}"
                );
            }
        }
        assert!(buried.iter().all(|&b| b) && high.iter().all(|&b| b));
    }
}
