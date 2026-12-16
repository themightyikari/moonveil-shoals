//! Ember. A carved stone lantern on the rim and a civilian sampling
//! submersible at the foot of the shelf. All dimensions are in metres.
use super::*;
use glam::{vec3 as v, Vec3 as V};
const X: V = V::X;
const Y: V = V::Y;
const Z: V = V::Z;
const GRANITE: u32 = 0x91867a;
const BASALT: u32 = 0x484953;
const EDGE: u32 = 0xbeb09a;
const CINDER: u32 = 0x605b60;
const GILT: u32 = 0xe1b065;
const BRASS: u32 = 0xb3864f;
const OXIDE: u32 = 0x488278;
const AGED: u32 = 0x906039;
const HEMP: u32 = 0xc7a678;
const CORD: u32 = 0x8c6542;
const SILK: u32 = 0xd02e19;
const PAPER: u32 = 0xdac5a2;
const TEAK: u32 = 0x763622;
const EMBER: u32 = 0xfb7621;
const FLAME: u32 = 0xffb646;
const LIGHT: u32 = 0xffe4a5;
const LIME: u32 = 0xdac1a0;
const BLACK: u32 = 0x1b2027;
const IRON: u32 = 0x434453;
const RUST: u32 = 0xa75832;
const SCALE: u32 = 0xc08145;
const ORANGE: u32 = 0xee612a;
const WHITE: u32 = 0xdad7c9;
const YELLOW: u32 = 0xeebb42;
const GLASS: u32 = 0x224e5f;
const SLATE: u32 = 0x293b49;
const STEEL: u32 = 0xa7b0b5;
fn material(c: u32) -> f32 {
    match c {
        GRANITE | BASALT | EDGE | CINDER => 10.,
        GILT | BRASS | OXIDE | AGED => 20.,
        HEMP | CORD => 25.,
        TEAK => 21.,
        FLAME | EMBER | LIGHT => 24.,
        SILK | PAPER => 26.,
        LIME => 17.,
        IRON | RUST | SCALE | BLACK => 28.,
        GLASS => 19.,
        _ => 18.,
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

fn bell(m: &mut Mb, p: V, phase: f32) {
    line(m, p, p - Y * 0.236, 0., 0.014, HEMP);
    ring(m, p - Y * 0.21, X * 0.057, Y * 0.062, 0.014, BRASS);
    turn(
        m,
        p,
        -Y,
        &[
            (0.25, 0.021, GILT),
            (0.262, 0.071, BRASS),
            (0.33, 0.12, BRASS),
            (0.45, 0.136, OXIDE),
            (0.474, 0.17, GILT),
            (0.506, 0.17, AGED),
            (0.516, 0.118, BLACK),
            (0.277, 0.024, BLACK),
        ],
        20,
    );
    let tip = p - Y * 0.614 + bearing(phase) * 0.072;
    wire(m, &[p - Y * 0.389, tip], 0.012, CORD);
    drum(m, tip, tip + Y * 0.086, 0.044, BRASS);
    for i in 0..8 {
        let d = bearing(i as f32 * PI / 4.);
        curve(m, 7, 0.01, SILK, |t| {
            tip - Y * 0.251 * t + d * (0.018 + t * 0.039) + X * (0.121 * t * t)
        });
    }
}

fn pagoda(m: &mut Mb) {
    // The broad swept canopy has a rolled edge and a curved underside.
    for i in 0..6 {
        let a = (i as f32 - 0.5) * TAU / 6.;
        let x = bearing(a);
        let z = bearing(a + TAU / 6.);
        let roof = |u: f32, t: f32| {
            let curl = (2. * u - 1.).abs().powf(2.76) * t.powi(4);
            x.lerp(z, u) * (0.207 + 1.47 * t + 0.11 * curl)
                + Y * (3.504
                    + 0.604 * (1. - t).powf(2.26)
                    + 0.324 * curl
                    + 0.029 * (u * TAU * 8.).cos() * t)
        };
        loft(m, 64, 18, Y, BASALT, roof);
        loft(m, 36, 9, -Y, CINDER, |u, t| roof(u, t) - Y * 0.168);
        for (lo, hi, c) in [
            (0., 0.04, EDGE),
            (0.04, 0.137, GRANITE),
            (0.137, 0.173, BASALT),
        ] {
            loft(m, 48, 2, bearing(a + PI / 6.), c, |u, t| {
                roof(u, 1.) - Y * lerp(lo, hi, t)
            });
        }
        curve(m, 23, 0.071, GRANITE, |t| roof(0., t) + Y * 0.031);
        for k in 1..8 {
            let u = k as f32 / 8.;
            curve(m, 13, 0.032, CINDER, |t| roof(u, t) + Y * 0.017);
            let p = roof(u, 1.) - Y * 0.083;
            bolt(m, p, x.lerp(z, u).normalize(), 0.041, GILT);
        }
        let cap = roof(0., 1.);
        drum(m, cap - Y * 0.14, cap + Y * 0.076, 0.107, AGED);
        bolt(m, cap + Y * 0.072, Y, 0.069, GILT);
        bell(m, cap - Y * 0.141, a);
        // Six faceted screens are backed with a warm, graded light well.
        let d = bearing(a + PI / 6.);
        let side = Y.cross(d);
        let box_at = |u: f32, h: f32| d * 0.648 + side * (0.375 * u) + Y * (2.072 + h * 1.184);
        let start = m.verts.len();
        loft(m, 12, 14, d, FLAME, |u, t| box_at(2. * u - 1., t));
        for w in &mut m.verts[start..] {
            let p = V::from(w.pos);
            let f = (1. - (p.y - 2.645).abs() * 1.64).max(0.) * (1. - p.dot(side).abs() * 1.32);
            w.col[..3].copy_from_slice(&mix3(hex(EMBER), hex(LIGHT), f));
            w.sway[3] = 0.632 + 0.368 * f;
        }
        let p = box_at(-1., 0.);
        turn(
            m,
            p,
            Y,
            &[
                (-0.021, 0.113, BASALT),
                (0.099, 0.116, EDGE),
                (0.143, 0.086, CINDER),
                (0.172, 0.077, GILT),
                (1.027, 0.076, GRANITE),
                (1.066, 0.112, BRASS),
                (1.214, 0.117, CINDER),
            ],
            8,
        );
        for h in [0.124, 0.202, 0.782, 0.858] {
            wire(m, &[box_at(-1., h), box_at(1., h)], 0.024, TEAK);
        }
        let mid = box_at(0., 0.49) + d * 0.015;
        ring(m, mid, side * 0.27, Y * 0.27, 0.028, TEAK);
        ring(m, mid + d * 0.017, side * 0.24, Y * 0.24, 0.012, GILT);
        for x in [-0.638, -0.319, 0., 0.319, 0.638] {
            let h = (0.247f32.powi(2) - (0.375 * x) * (0.375 * x))
                .max(0.)
                .sqrt()
                / 1.184;
            wire(m, &[box_at(x, 0.054), box_at(x, 0.49 - h)], 0.016, TEAK);
            wire(m, &[box_at(x, 0.49 + h), box_at(x, 0.951)], 0.016, TEAK);
        }
        if i % 2 == 1 {
            for j in 0..6 {
                let k = j as f32 * PI / 3.;
                let petal = |a: f32| side * a.sin() + Y * a.cos();
                wire(
                    m,
                    &[
                        mid + petal(k - 0.73) * 0.207,
                        mid + petal(k) * 0.08,
                        mid + petal(k + 0.73) * 0.207,
                    ],
                    0.014,
                    TEAK,
                );
            }
        }
    }
    turn(
        m,
        V::ZERO,
        Y,
        &[
            (3.158, 0.938, CINDER),
            (3.23, 1.011, GRANITE),
            (3.273, 1.05, EDGE),
            (3.327, 1.026, CINDER),
            (3.411, 1.138, BASALT),
            (3.456, 0.781, GRANITE),
            (3.981, 0.229, BASALT),
            (4.094, 0.317, GRANITE),
            (4.122, 0.402, EDGE),
            (4.168, 0.39, BASALT),
            (4.228, 0.244, AGED),
            (4.281, 0.248, GILT),
            (4.331, 0.18, OXIDE),
            (4.411, 0.258, GRANITE),
            (4.512, 0.259, GRANITE),
            (4.611, 0.197, EDGE),
            (4.772, 0.051, BRASS),
            (4.939, 0.002, GILT),
        ],
        48,
    );
}
fn shrine(m: &mut Mb, rng: &mut Rng) {
    let start = m.verts.len();
    turn(
        m,
        V::ZERO,
        Y,
        &[
            (-0.124, 1.03, BASALT),
            (0.109, 1.134, BASALT),
            (0.178, 1.082, GRANITE),
            (0.207, 0.937, GRANITE),
            (0.226, 0.922, CINDER),
            (0.281, 0.982, EDGE),
            (0.364, 0.946, GRANITE),
            (0.606, 0.522, BASALT),
            (0.64, 0.43, CINDER),
            (0.696, 0.513, GRANITE),
            (0.74, 0.521, EDGE),
            (0.762, 0.404, CINDER),
            (0.818, 0.367, GRANITE),
            (1.419, 0.329, GRANITE),
            (1.475, 0.44, BASALT),
            (1.537, 0.46, EDGE),
            (1.591, 0.332, CINDER),
            (1.791, 0.749, BASALT),
            (1.883, 1.058, GRANITE),
            (1.919, 1.113, EDGE),
            (1.968, 1.112, BASALT),
            (2.039, 1.15, GRANITE),
            (2.082, 1.087, EDGE),
            (2.085, 0.881, CINDER),
            (2.11, 0.001, BASALT),
        ],
        12,
    );
    for j in 0..18 {
        let d = bearing(j as f32 * TAU / 18.);
        let side = Y.cross(d);
        for top in [false, true] {
            let petal = |u: f32, t: f32| {
                let r = lerp(0.383, 0.97, t);
                let h = if top {
                    1.627 + 0.253 * t
                } else {
                    0.637 - 0.279 * t
                };
                d * (r + 0.102 * (PI * t).sin() * (1. - u * u))
                    + side * (0.146 * u * (PI * t).sin())
                    + Y * h
            };
            loft(
                m,
                7,
                12,
                d,
                if j % 2 == 0 { GRANITE } else { EDGE },
                |u, t| petal(u * 2. - 1., t),
            );
            curve(m, 11, 0.017, AGED, |t| petal(0., t));
        }
        let p = d * 0.349;
        wire(m, &[p + Y * 0.787, p + Y * 1.42], 0.024, CINDER);
    }
    for i in 0..3 {
        curve(m, 138, 0.037, HEMP, |t| {
            let a = t * TAU;
            let k = a * 14. + i as f32 * TAU / 3.;
            bearing(a) * (0.436 + 0.041 * k.cos())
                + Y * (1.238 - 0.104 * (3. * a).cos() + 0.041 * k.sin())
        });
    }
    for i in 0..7 {
        let a = i as f32 * TAU / 7.;
        let d = bearing(a);
        let side = Y.cross(d);
        let p = d * 0.485 + Y * (1.22 - 0.104 * (3. * a).cos());
        for j in 0..4 {
            let start = p - Y * j as f32 * 0.068 + d * 0.019 * j as f32;
            let w = side * 0.04;
            let end = start
                + v(0., -0.073, 0.)
                + d * 0.037
                + side * (if j % 2 == 0 { 0.078 } else { -0.078 });
            panel(
                m,
                [start - w, start + w, end + w, end - w],
                d * 0.006,
                PAPER,
                1.,
            );
        }
    }
    pagoda(m);
    for _ in 0..32 {
        let d = bearing(rng.range(0., TAU));
        let p = if rng.chance(0.67) {
            d * 1.064 + Y * 0.119
        } else {
            d * 1.083 + Y * 1.941
        };
        colonies(m, rng, p, d, 7);
    }
    finish(
        m,
        start,
        v(-4.65, -5.2, -308.7),
        Quat::from_rotation_y(0.378),
    );
}

const HUB: V = V::new(2.38, 2.322, 0.);
fn disc(m: &mut Mb, p: V, d: V, r: f32, c: u32) {
    let u = d.any_orthonormal_vector();
    let w = d.cross(u);
    drum(m, p - d * (0.27 * r), p + d * (0.044 * r), r, IRON);
    drum(m, p, p + d * (0.068 * r), r * 0.794, c);
    ring(
        m,
        p + d * 0.059 * r,
        u * r * 0.847,
        w * r * 0.847,
        r * 0.089,
        STEEL,
    );
    for j in 0..8 {
        let a = j as f32 * PI / 4.;
        bolt(
            m,
            p + (u * a.cos() + w * a.sin()) * r * 0.917 + d * 0.061 * r,
            d,
            r * 0.064,
            RUST,
        );
    }
}

fn cockpit(m: &mut Mb, rng: &mut Rng) {
    let radial = |a: f32| Z * a.cos() + Y * a.sin();
    let lens = |t: f32, a: f32| HUB + (X * t.cos() + radial(a) * t.sin()) * 1.658;
    // The acrylic sphere has failed on the high side. Each remnant is a
    // sector of the same pressure dome, including the edge of the fracture.
    let mut shard = vec![];
    for j in 0..95 {
        let a = TAU * j as f32 / 95.;
        let gap = smoothstep(-0.82, 0.72, (a - 0.434).cos());
        let t = 0.514 + gap * 0.817 + rng.sym() * 0.166 + 0.062 * (13. * a).cos();
        shard.push(t);
    }
    for j in 0..95 {
        let a = TAU * j as f32 / 95.;
        let x = shard[j];
        let y = shard[(j + 1) % 95];
        let point = |u: f32, t: f32| lens(lerp(lerp(x, y, u), 1.562, t), a + u * TAU / 95.);
        loft(m, 3, 15, radial(a), GLASS, point);
        let p = point(0., 0.);
        let q = point(1., 0.);
        let n = ((p + q) * 0.5 - HUB).normalize();
        panel(
            m,
            [p, q, q - n * 0.037, p - n * 0.037],
            n.cross(q - p).normalize() * 0.012,
            STEEL,
            0.91,
        );
        if j % 6 == 0 {
            curve(m, 8, 0.009, STEEL, |t| {
                point(0.382 + 0.148 * (t * 11.).cos(), t * 0.611) + n * 0.009
            });
        }
    }
    for j in 0..48 {
        let d = radial(TAU * j as f32 / 48.);
        bolt(m, HUB + d * 1.79 + X * 0.082, X, 0.037, STEEL);
        if j % 7 == 0 {
            colonies(m, rng, HUB + d * 1.81, d, 8);
        }
    }
    // Framing, pilot's bucket seat, headrest and armrests.
    let wall = HUB - X * 0.433;
    drum(m, wall - X * 0.046, wall, 1.561, SLATE);
    disc(m, wall + Y * 0.182 + X * 0.076, X, 0.65, IRON);
    let seat = HUB + X * 0.44 - Y * 0.362;
    drum(m, seat - Y * 1.21, seat, 0.138, IRON);
    beam(m, seat - X * 0.302, seat + X * 0.434, 0.808, 0.207, BLACK);
    beam(
        m,
        seat - X * 0.256,
        seat - X * 0.449 + Y * 0.925,
        0.207,
        0.823,
        BLACK,
    );
    for side in [-1., 1.] {
        let d = Z * side;
        let arm = seat + d * 0.38;
        let belt = |t: f32| {
            let y = 0.931 - 0.811 * t;
            seat - X * (0.137 + 0.208 * y - 0.041 * (PI * t).sin()) + d * (0.219 - 0.11 * t) + Y * y
        };
        loft(m, 14, 3, X, HEMP, |t, h| belt(t) + Z * (h - 0.5) * 0.077);
        let buckle = seat + X * 0.198 + Y * 0.126 + d * 0.089;
        loft(m, 10, 3, Y, HEMP, |t, h| {
            belt(1.).lerp(buckle, t) + Z * (h - 0.5) * 0.077 + Y * 0.026 * (TAU * t).sin().abs()
        });
        beam(
            m,
            buckle - X * 0.065,
            buckle + X * 0.042,
            0.109,
            0.049,
            STEEL,
        );
        bolt(m, buckle + Y * 0.025, Y, 0.037, ORANGE);
        wire(
            m,
            &[
                arm - X * 0.213,
                arm - X * 0.216 + Y * 0.383,
                arm + X * 0.247 + Y * 0.383,
                arm + X * 0.247,
            ],
            0.041,
            STEEL,
        );
        beam(
            m,
            arm - X * 0.239 + Y * 0.41,
            arm + X * 0.306 + Y * 0.41,
            0.113,
            0.096,
            ORANGE,
        );
        wire(
            m,
            &[
                seat - X * 0.443 + Y * 0.663 + d * 0.28,
                seat - X * 0.514 + Y * 1.123 + d * 0.202,
            ],
            0.041,
            IRON,
        );
        let q = seat + d * 0.848 + Y * 0.234;
        beam(m, q - X * 0.796, q + X * 0.571, 0.398, 0.323, STEEL);
        let stick = q - X * 0.436 + Y * 0.161;
        let top = stick + X * 0.052 + Y * 0.323 - d * 0.026;
        drum(m, stick, stick + Y * 0.067, 0.102, IRON);
        drum(m, stick, top, 0.034, STEEL);
        drum(m, stick.lerp(top, 0.46), top, 0.059, BLACK);
        bolt(m, top, Y, 0.036, ORANGE);
        for i in 0..5 {
            for k in 0..1 + i % 2 {
                let p =
                    q + X * (0.177 * i as f32 - 0.251) + Z * (0.153 * k as f32 - 0.057) + Y * 0.173;
                drum(
                    m,
                    p,
                    p + Y * 0.046,
                    0.045,
                    if i == 1 {
                        FLAME
                    } else if i == 3 {
                        ORANGE
                    } else {
                        BLACK
                    },
                );
            }
        }
        let screen = q - X * 0.613 + Y * 0.552;
        beam(
            m,
            screen - Y * 0.348,
            screen + Y * 0.318,
            0.121,
            0.594,
            BLACK,
        );
        let monitor = screen + X * 0.079;
        face(
            m,
            [
                monitor - Y * 0.23 - Z * 0.223,
                monitor + Y * 0.23 - Z * 0.223,
                monitor + Y * 0.23 + Z * 0.223,
                monitor - Y * 0.23 + Z * 0.223,
            ],
            GLASS,
            1.,
        );
        // Faint range arcs on the two acoustic survey displays.
        let first = m.verts.len();
        let origin = monitor + X * 0.007 - Y * 0.131;
        for r in [0.084, 0.164, 0.244] {
            curve(m, 21, 0.0048, FLAME, |t| {
                let theta = (t - 0.5) * 1.93;
                origin + (Z * theta.sin() + Y * theta.cos()) * r
            });
        }
        wire(m, &[origin, origin + Y * 0.253 + d * 0.091], 0.005, LIGHT);
        for w in &mut m.verts[first..] {
            w.sway[3] = 0.32;
        }
        for j in 0..5 {
            let p = wall + Z * side * (0.575 + j as f32 * 0.094);
            wire(
                m,
                &[
                    p - Y * 0.302,
                    p + X * 0.177 + Y * 0.291,
                    p + X * 0.2 + Y * 0.913,
                    p + Y * 1.107,
                ],
                0.031,
                if j % 2 == 0 { YELLOW } else { IRON },
            );
        }
    }
    drum(
        m,
        seat - X * 0.484 + Y * 1.151 - Z * 0.297,
        seat - X * 0.484 + Y * 1.151 + Z * 0.297,
        0.146,
        SLATE,
    );
    for h in [-1., 1.] {
        curve(m, 22, 0.068, ORANGE, |t| {
            HUB + X * (1.757 * (t * PI).sin())
                + Y * h * 1.794 * (t * PI).cos()
                + Z * (h * 0.609 * (t * PI).sin())
        });
    }
}

fn fan(m: &mut Mb, p: V, d: V, r: f32) {
    let x = d.any_orthonormal_vector();
    let y = d.cross(x);
    let point = |a: f32| x * a.cos() + y * a.sin();
    turn(
        m,
        p,
        d,
        &[
            (-0.834 * r, 0.873 * r, IRON),
            (-0.762 * r, r, ORANGE),
            (-0.04 * r, r, ORANGE),
            (0., 0.962 * r, STEEL),
            (0., 0.834 * r, WHITE),
            (-0.11 * r, 0.806 * r, BLACK),
            (-0.752 * r, 0.886 * r, IRON),
        ],
        36,
    );
    drum(m, p - d * 0.82 * r, p - d * 0.121 * r, 0.214 * r, IRON);
    bolt(m, p - d * 0.143 * r, d, 0.207 * r, BRASS);
    for j in 0..7 {
        let a = j as f32 * TAU / 7.;
        let blade = |u: f32, t: f32| {
            p + r
                * (point(a + 0.318 * t + 0.276 * u) * (0.173 + 0.628 * t) + (0.222 * u - 0.468) * d)
        };
        loft(m, 6, 8, d, AGED, blade);
    }
    for i in 0..12 {
        let n = point(TAU * i as f32 / 12.);
        wire(
            m,
            &[p + n * 0.17 * r - d * 0.149 * r, p + n * 0.844 * r],
            r * 0.023,
            STEEL,
        );
        bolt(m, p + n * 0.913 * r, d, 0.043 * r, RUST);
    }
    ring(
        m,
        p - d * 0.083 * r,
        x * r * 0.483,
        y * r * 0.483,
        r * 0.022,
        IRON,
    );
}

fn arm(m: &mut Mb, s: f32) {
    let axis = s * Z;
    let shoulder = v(2.357, 1.111, 1.398 * s);
    let elbow = if s > 0. {
        v(4.14, 1.752, 2.092)
    } else {
        v(4.24, 0.879, -1.62)
    };
    let wrist = if s > 0. {
        v(5.327, 1.372, 2.331)
    } else {
        v(5.914, 1.874, -1.662)
    };
    for (a, b) in [(shoulder, elbow), (elbow, wrist)] {
        let t = (b - a).normalize();
        let up = axis.cross(t).normalize();
        beam(m, a, b, 0.239, 0.257, ORANGE);
        for k in [-1., 1.] {
            let p = a + up * 0.22 * k;
            let q = b + up * 0.168 * k;
            drum(m, p, q, 0.048, STEEL);
            drum(m, p, p.lerp(q, 0.562), 0.092, IRON);
            drum(m, p.lerp(q, 0.51), p.lerp(q, 0.599), 0.098, YELLOW);
        }
        curve(m, 13, 0.034, BLACK, |u| {
            a.lerp(b, u) + axis * 0.169 + up * 0.269 * (PI * u).sin()
        });
        drum(m, a - axis * 0.161, a + axis * 0.161, 0.311, SLATE);
        disc(m, a + axis * 0.187, axis, 0.22, ORANGE);
    }
    let t = (wrist - elbow).normalize();
    let side = t.cross(axis).normalize();
    drum(m, wrist - t * 0.256, wrist + t * 0.153, 0.206, STEEL);
    drum(m, wrist + t * 0.047, wrist + t * 0.157, 0.216, BLACK);
    for j in 0..3 {
        let a = j as f32 * TAU / 3.;
        let r = side * a.sin() + axis * a.cos();
        let u = wrist + t * 0.083 + r * 0.107;
        let q = u + t * 0.211 + r * 0.141;
        wire(
            m,
            &[u, q, q + t * 0.181 - r * 0.032, q + t * 0.31 - r * 0.215],
            0.052,
            YELLOW,
        );
        bolt(m, q, r, 0.072, BLACK);
    }
}

fn barrel(m: &mut Mb, rng: &mut Rng) {
    let o = HUB - X * HUB.x;
    // Pressure sphere, tapering afterbody and rear propulsion duct.
    turn(
        m,
        o,
        X,
        &[
            (-5.383, 0.052, BLACK),
            (-5.272, 0.464, IRON),
            (-5.116, 0.667, STEEL),
            (-4.611, 0.985, WHITE),
            (-4.271, 1.196, ORANGE),
            (-3.81, 1.435, ORANGE),
            (-3.337, 1.565, SLATE),
            (-3.24, 1.597, IRON),
            (-3.167, 1.606, BLACK),
            (1.748, 1.631, BLACK),
            (1.809, 1.775, STEEL),
            (1.936, 1.847, ORANGE),
            (2.221, 1.852, ORANGE),
            (2.277, 1.918, WHITE),
            (2.371, 1.926, STEEL),
            (2.437, 1.882, ORANGE),
            (2.459, 1.664, ORANGE),
            (2.374, 1.609, BLACK),
            (1.98, 1.566, SLATE),
        ],
        72,
    );
    fan(m, o - X * 5.971, -X, 1.051);
    for j in 0..6 {
        let a = j as f32 * TAU / 6.;
        let n = Z * a.cos() + Y * a.sin();
        wire(
            m,
            &[
                o - X * 5.196 + n * 0.821,
                o - X * 4.882 + n * 0.914,
                o - X * 4.074 + n * 1.274,
            ],
            0.056,
            IRON,
        );
    }
    for x in [-4.23, -3.22, -2.714, -1.331, -0.038, 0.821, 1.778, 2.13] {
        let r = if x < -4. {
            1.26
        } else if x < -3. {
            1.612
        } else if x > 2. {
            1.849
        } else {
            1.725
        };
        ring(
            m,
            o + X * x,
            Y * r,
            Z * r,
            0.043,
            if x > 1. { STEEL } else { RUST },
        );
        for i in 0..24 {
            let a = i as f32 * PI / 12.;
            let n = Z * a.cos() + Y * a.sin();
            bolt(m, o + X * x + n * (r + 0.034), n, 0.034, IRON);
        }
    }
    let dir = |a: f32| Z * a.cos() + Y * a.sin();
    // Staggered seams in the removable enamel fairing. Several panels
    // are gone, revealing the conduits and cooling loops inside.
    for i in 0..24 {
        let a = TAU * i as f32 / 24.;
        let b = a + TAU / 24. - 0.008;
        let n = dir((a + b) * 0.5);
        for (j, (u, w)) in [
            (-3.231, -2.699),
            (-2.684, -1.312),
            (-1.286, -0.024),
            (-0.012, 0.804),
            (0.822, 1.824),
        ]
        .into_iter()
        .enumerate()
        {
            let color = if n.y < -0.52 {
                SLATE
            } else if j == 0 || j == 4 || n.y > 0.73 {
                ORANGE
            } else {
                WHITE
            };
            let r = rng.range(1.697, 1.722);
            let position = |x: f32, t: f32| o + X * lerp(u, w, x) + dir(lerp(a, b, t)) * r;
            if (j == 1 || j == 2) && (i >= 22 || i == 0) {
                for k in 0..4 {
                    let d = dir(lerp(a, b, (k as f32 + 0.32) / 4.));
                    let p = o + X * u + d * 1.639;
                    let q = o + X * w + d * 1.639;
                    wire(m, &[p, q], 0.042, if k % 3 == 0 { AGED } else { IRON });
                    wire(m, &[p.lerp(q, 0.64), p.lerp(q, 0.721)], 0.058, RUST);
                }
                if i != 0 {
                    continue;
                }
                let splits = if j == 1 {
                    [0., 0.162, 0.282, 0.547, 0.764, 1.]
                } else {
                    [0., 0.355, 0.491, 0.658, 0.706, 1.]
                };
                for (k, edges) in splits.windows(2).enumerate() {
                    let x = edges[0];
                    let w = edges[1] - x;
                    let loose = n * rng.range(0.076, 0.356) - Y * rng.range(0., 0.278);
                    if (k == 2 && j == 1) || (k == 4 && j == 2) {
                        continue;
                    }
                    panel(
                        m,
                        [
                            position(x, 1.),
                            position(x + w, 1.),
                            position(x + w * 0.87, [0.52, 0.287, 0.14, 0.746, 0.349][k])
                                + loose * 0.51,
                            position(x, [0.187, 0.611, 0.472, 0.23, 0.07][k]) + loose,
                        ],
                        n * 0.033,
                        ORANGE,
                        0.862,
                    );
                }
                continue;
            }
            loft(m, 9, 5, n, color, position);
            for (x, t) in [(0.07, 0.117), (0.94, 0.75)] {
                bolt(
                    m,
                    position(x, t),
                    dir(lerp(a, b, t)),
                    0.026,
                    if j == 2 { STEEL } else { RUST },
                );
            }
        }
    }
    for side in [-1., 1.] {
        let d = Z * side;
        for x in [-2.077, -0.634, 0.419] {
            let p = o + X * x + (d * 0.894 + Y * 0.447) * 1.753;
            disc(m, p, (d * 0.894 + Y * 0.447).normalize(), 0.301, GLASS);
        }
        let p = v(-4.119, 2.308, side * 1.885);
        beam(m, p - d * 0.961, p, 0.593, 0.531, SLATE);
        fan(m, p + d * 0.41, d, 0.732);
        for k in [-1., 1.] {
            let q = p + Y * 0.742 * k;
            wire(
                m,
                &[
                    q - X * 0.519 - d * 1.165,
                    q - X * 0.38 - d * 0.204,
                    q + X * 0.221,
                    q + X * 0.866 - d * 0.487,
                ],
                0.068,
                RUST,
            );
        }
        let pod = v(-0.924, 1.192, side * 1.663);
        turn(
            m,
            pod,
            X,
            &[
                (-2.614, 0.029, IRON),
                (-2.543, 0.231, STEEL),
                (-2.289, 0.399, WHITE),
                (-1.973, 0.452, WHITE),
                (-1.75, 0.45, ORANGE),
                (1.729, 0.452, ORANGE),
                (1.787, 0.463, BLACK),
                (1.906, 0.449, WHITE),
                (2.115, 0.415, WHITE),
                (2.345, 0.292, STEEL),
                (2.432, 0.166, IRON),
                (2.51, 0.004, RUST),
            ],
            36,
        );
        for x in [-1.723, -0.758, 0.954, 1.736] {
            ring(
                m,
                pod + X * x,
                Z * 0.452,
                Y * 0.452,
                0.043,
                if x > 1. { RUST } else { STEEL },
            );
        }
        for j in 0..17 {
            let x = rng.range(-2.285, 2.098);
            let n = (d + rng.sym() * Y).normalize();
            colonies(m, rng, pod + X * x + n * 0.449, n, 5);
            if j % 5 == 0 {
                let q = pod + X * x + d * 0.424;
                wire(
                    m,
                    &[q, q + Y * 0.087, q + Y * 0.091 + X * 0.073],
                    0.021,
                    IRON,
                );
            }
        }
        let light = v(2.833, 3.389, 1.572 * side);
        wire(
            m,
            &[v(1.932, 3.131, 1.351 * side), light - X * 0.252],
            0.092,
            IRON,
        );
        drum(m, light - X * 0.426, light, 0.228, ORANGE);
        disc(m, light, X, 0.209, LIGHT);
        for h in [-1., 0., 1.] {
            let a = light + Y * h * 0.091 + X * 0.029;
            wire(m, &[a - d * 0.177, a + d * 0.177], 0.012, IRON);
        }
        arm(m, side);
    }
}

fn hatch(m: &mut Mb) {
    let p = v(-0.663, 3.548, -0.043);
    turn(
        m,
        p,
        Y,
        &[
            (0., 0.661, IRON),
            (0.39, 0.712, STEEL),
            (0.47, 0.763, SLATE),
            (0.55, 0.703, ORANGE),
            (0.854, 0.693, ORANGE),
            (0.901, 0.753, WHITE),
            (1.021, 0.746, STEEL),
            (1.045, 0.537, BLACK),
            (0.278, 0.542, BLACK),
            (0.272, 0.043, BLACK),
        ],
        40,
    );
    let hinge = p + Y * 1.117 - X * 0.689;
    let axis = (X * 0.849 + Y * 0.452).normalize();
    let q = hinge + axis.cross(Z) * (-0.713);
    drum(m, q - axis * 0.099, q + axis * 0.092, 0.728, ORANGE);
    drum(m, q + axis * 0.079, q + axis * 0.157, 0.553, IRON);
    let wheel = q + axis * 0.273;
    drum(m, q, wheel, 0.074, STEEL);
    let u = axis.cross(Z);
    ring(m, wheel, Z * 0.306, u * 0.306, 0.034, YELLOW);
    for i in 0..6 {
        let a = TAU * i as f32 / 6.;
        wire(
            m,
            &[wheel, wheel + (u * a.sin() + Z * a.cos()) * 0.306],
            0.036,
            YELLOW,
        );
    }
    drum(m, hinge - Z * 0.31, hinge + Z * 0.31, 0.126, RUST);
    for s in [-1., 1.] {
        let d = Z * s;
        let base = v(0.502, 3.824, 0.778 * s);
        wire(
            m,
            &[
                base,
                base + Y * 0.672,
                base + Y * 0.79 - X * 0.092,
                base + Y * 0.79 - X * 1.803,
                base + Y * 0.63 - X * 1.952,
                base - X * 1.952,
            ],
            0.034,
            STEEL,
        );
        let p = v(-2.46, 4.319, 0.544 * s);
        beam(m, p - Y * 0.713, p, 0.21, 0.267, IRON);
        drum(m, p, p + Y * 0.917, 0.083, STEEL);
        drum(m, p + Y * 0.417, p + Y * 0.534, 0.134, YELLOW);
        drum(m, p + Y * 0.874, p + Y * 1.001, 0.184, IRON);
        if s > 0. {
            wire(
                m,
                &[
                    p + Y * 0.972,
                    p + Y * 1.513 - X * 0.257,
                    p + Y * 1.807 - X * 0.753,
                ],
                0.029,
                IRON,
            );
        } else {
            drum(m, p + Y * 0.99, p + Y * 1.184, 0.097, FLAME);
        }
        line(
            m,
            p + Y * 0.521,
            base - X * 1.925 + Y * 0.617,
            0.238,
            0.032,
            BLACK,
        );
        let rail = |t: f32| v(0.729, 2.322, 0.) + (Y * t.cos() + d * t.sin()) * 1.858;
        for x in [0., 0.436] {
            curve(m, 19, 0.033, YELLOW, |t| rail(t * 1.752) - X * x);
        }
        for j in 0..7 {
            let t = j as f32 * 0.291;
            wire(m, &[rail(t), rail(t) - X * 0.436], 0.032, IRON);
        }
    }
}
fn chassis(m: &mut Mb) {
    for s in [-1., 1.] {
        let d = Z * s;
        let p = d * 1.253;
        let rail = |x: f32, y: f32| p + X * x + Y * y;
        wire(
            m,
            &[
                rail(-5.317, 0.516),
                rail(-4.973, 0.146),
                rail(-4.574, 0.119),
                rail(2.887, 0.119),
                rail(3.387, 0.193),
                rail(3.812, 0.746),
            ],
            0.118,
            RUST,
        );
        for x in [-4.011, -2.317, -0.35, 1.238, 2.599] {
            let a = rail(x, 0.178);
            wire(
                m,
                &[a, a + Y * 0.717 - d * 0.275, a + Y * 1.06],
                0.109,
                IRON,
            );
            beam(m, a, a - d * 1.273, 0.184, 0.159, IRON);
            if x > 2. {
                beam(
                    m,
                    a + Y * 0.923,
                    a + d * 0.531 + Y * 0.924,
                    0.332,
                    0.318,
                    STEEL,
                );
            }
        }
        let q = d * 1.974;
        wire(
            m,
            &[
                q - X * 4.671 + Y * 1.53,
                q - X * 3.432 + Y * 0.718,
                q + X * 1.737 + Y * 0.718,
                q + X * 2.343 + Y * 1.003,
            ],
            0.063,
            WHITE,
        );
    }
    // Sample basket, vertical dividers and screw-capped cores.
    let p = v(3.875, 0.475, 0.);
    for i in 0..5 {
        let x = i as f32 * 0.242;
        for k in [-1., 1.] {
            let a = p + X * (x - 0.441) + Z * k * 1.029;
            wire(m, &[a, a + Y * 0.494], 0.022, IRON);
        }
    }
    for i in 0..4 {
        let q = p + Y * i as f32 * 0.164;
        let a = X * 0.527;
        let b = Z * 1.041;
        wire(
            m,
            &[q - a - b, q + a - b, q + a + b, q - a + b, q - a - b],
            0.035,
            if i == 3 { YELLOW } else { IRON },
        );
    }
    for j in 0..10 {
        let a = p + Z * (j as f32 * 0.215 - 0.967);
        wire(
            m,
            &[a - X * 0.511, a + X * 0.524, a + X * 0.524 + Y * 0.526],
            0.024,
            STEEL,
        );
        if j % 3 != 0 {
            drum(m, a, a + Y * 0.491, 0.091, GLASS);
            drum(m, a + Y * 0.459, a + Y * 0.547, 0.101, ORANGE);
        }
    }
    for s in [-1., 1.] {
        beam(
            m,
            v(2.452, 0.468, 0.752 * s),
            p + X * 0.356 + Z * 0.752 * s,
            0.131,
            0.14,
            IRON,
        );
    }
}
fn submarine(m: &mut Mb, rng: &mut Rng) {
    let first = m.verts.len();
    barrel(m, rng);
    chassis(m);
    hatch(m);
    cockpit(m, rng);
    damage(m, rng);
    let pose = Quat::from_rotation_y(-0.569)
        * Quat::from_rotation_z(-0.033)
        * Quat::from_rotation_x(0.129);
    finish(m, first, v(0., -5.821, -329.), pose);
}

pub(super) fn build(m: &mut Mb, seed: u64) {
    let mut rng = Rng::new(seed ^ 0x1a17_e822);
    let start = m.verts.len();
    shrine(m, &mut rng);
    submarine(m, &mut rng);
    seabed(m, &mut rng);
    age(m, start);
    for w in &mut m.verts[start..] {
        if w.col[3] == 24. && w.sway[3] == 0. {
            w.sway[3] = if w.pos[2] < -320. { 0.82 } else { 0.71 };
        }
    }
}

// Fan-shaped colonies on the pressure band, and open red tube mouths in
// the sediment. All of these are attached in object space before listing.
fn growth(m: &mut Mb, rng: &mut Rng, p: V, size: f32) {
    let across = bearing(rng.range(0., TAU));
    let c = if rng.chance(0.38) { 0xc55240 } else { 0xe19c43 };
    for sign in [-1., 1.] {
        let side = across * sign;
        let a = p + Y * size * 0.22;
        let q = a + (Y * 0.54 + side * 0.64) * size;
        wire(m, &[p - Y * 0.046, a, q], size * 0.038, c);
        for i in 0..5 {
            let t = 0.13 + i as f32 * 0.209;
            let base = a.lerp(q, t);
            let tip = base + (Y * 0.68 + side * rng.sym() * 0.237) * size * rng.range(0.61, 1.03);
            wire(
                m,
                &[base, base.lerp(tip, 0.45) + side * size * 0.082, tip],
                size * 0.021,
                c,
            );
            for k in [-1., 1.] {
                let f = tip + (Y * 0.13 + side * 0.105 * k) * size;
                wire(m, &[tip, f], size * 0.018, c);
                bolt(m, f, Y, size * 0.023, LIME);
            }
        }
    }
}
fn tube_worms(m: &mut Mb, rng: &mut Rng, p: V, n: V, count: usize) {
    let a = n.any_orthonormal_vector();
    let b = n.cross(a);
    for _ in 0..count {
        let radial = a * rng.sym() + b * rng.sym();
        let q = p + radial * 0.133;
        let h = rng.range(0.091, 0.327);
        let r = rng.range(0.029, 0.073);
        let axis = (n + Y * 0.361 + radial * 0.431).normalize();
        turn(
            m,
            q,
            axis,
            &[
                (-0.079, r, AGED),
                (h * 0.26, r, 0x852b37),
                (h * 0.672, r * 0.73, 0xa33239),
                (h * 0.935, r * 1.152, 0xcd583a),
                (h, r, LIME),
                (h * 0.97, r * 0.653, AGED),
                (h * 0.67, r * 0.437, BLACK),
                (h * 0.309, 0.001, BLACK),
            ],
            8,
        );
    }
}
fn damage(m: &mut Mb, rng: &mut Rng) {
    for s in [-1., 1.] {
        let d = Z * s;
        // Curved enamel bands, side numerals, pressure release valves.
        let pod = v(-0.924, 1.192, s * 1.663);
        let tank = |x: f32, t: f32| pod + X * x + (d * t.cos() + Y * t.sin()) * 0.456;
        for j in 0..5 {
            let x = -1.419 + j as f32 * 0.124;
            loft(m, 2, 9, d, BLACK, |u, t| {
                tank(x + 0.121 * t - 0.066 * u, lerp(-0.486, 0.801, t))
            });
        }
        for i in 0..3 {
            let x = 1.072 + i as f32 * 0.178;
            loft(m, 2, 9, d, WHITE, |u, t| {
                tank(x + 0.098 * t + 0.069 * u, lerp(-0.861, 0.933, t))
            });
        }
        let mut stripe = |x0: f32, y0: f32, x1: f32, y1: f32| {
            let dir = glam::vec2(x1 - x0, y1 - y0).normalize();
            loft(m, 5, 2, d, WHITE, |t, u| {
                tank(
                    lerp(x0, x1, t) + dir.y * 0.091 * (u - 0.5),
                    (lerp(y0, y1, t) - dir.x * 0.091 * (u - 0.5)) / 0.456,
                )
            });
        };
        for (x0, y0, x1, y1) in [
            (-0.411, -0.199, -0.411, 0.192),
            (-0.411, 0.174, -0.135, 0.174),
            (-0.135, 0.194, -0.135, -0.189),
            (-0.133, -0.174, -0.411, -0.174),
            (0.036, 0.172, 0.363, 0.172),
            (0.339, 0.181, 0.117, -0.206),
        ] {
            stripe(x0, y0, x1, y1);
        }
        for (x, h) in [
            (-3.18, 0.51f32),
            (-2.65, 0.874),
            (-1.719, 1.174),
            (0.661, 1.112),
            (1.677, 0.039),
            (2.128, 0.57),
        ] {
            let axis = d * h.cos() + Y * h.sin();
            let p = v(x, HUB.y, 0.) + axis * if x > 1.8 { 1.836 } else { 1.721 };
            colonies(m, rng, p, axis, 10);
            if x < 0. || h < 0.43 {
                tube_worms(m, rng, p, axis, 6);
            }
        }
        for _ in 0..47 {
            let x = rng.range(-3.198, 2.053);
            let angle = rng.range(-0.069, 1.106);
            let w = rng.range(0.011, 0.081);
            let len = rng.range(0.047, 0.28);
            let r = if x > 1.896 { 1.856 } else { 1.725 };
            let streak = |u: f32, t: f32| {
                let a = angle - t * len;
                v(x + w * (u - 0.551) * (1.01 - t), HUB.y, 0.) + (d * a.cos() + Y * a.sin()) * r
            };
            loft(
                m,
                2,
                6,
                d,
                if rng.chance(0.714) { RUST } else { SCALE },
                streak,
            );
        }
        let p = v(-3.24, 3.14, s * 1.381);
        let q = v(-5.21, 2.527, s * 0.63);
        for j in 0..3 {
            let offset = Y * 0.073 * j as f32;
            curve(m, 18, 0.024, BLACK, |t| {
                p.lerp(q, t) - Y * (0.511 * (PI * t).sin()) + d * (0.537 * (PI * t).sin()) + offset
            });
        }
        let root = v(-2.591, 2.49, 1.681 * s);
        for j in 0..4 {
            let p = root + X * j as f32 * 0.154;
            let q = if j == 2 {
                v(0.142, 0.996, s * 2.003)
            } else {
                p - Y * (0.857 + 0.153 * j as f32) + X * 0.572 + d * 0.492
            };
            curve(m, 18, 0.025, if j == 0 { RUST } else { BLACK }, |t| {
                p.lerp(q, t) - Y * (0.242 * (PI * t).sin()) + d * 0.279 * (PI * t).sin()
            });
        }
        let hatch = v(-0.663, 4.41, 0.) + d * 0.69;
        colonies(m, rng, hatch, d, 11);
        tube_worms(m, rng, v(-4.119, 3.029, s * 1.867), Y, 8);
        let corner = HUB + d * 1.669 + Y * 0.765;
        colonies(m, rng, corner, (Y + d).normalize(), 11);
    }
    growth(m, rng, v(-3.372, 3.867, 0.126), 0.441);
    growth(m, rng, v(-1.698, 1.64, 1.653), 0.544);
    growth(m, rng, v(3.827, 0.994, 0.841), 0.467);
    // A twisted tubular rollbar above the aft instruments. One leg broke
    // away from its mounting at the point where the casing was peeled back.
    for x in [-3.117, -1.851] {
        let rail = |a: f32| v(x, 2.68, 0.) + Y * (2.034 * a.sin()) + Z * (1.891 * a.cos());
        curve(m, 31, 0.072, STEEL, |t| rail(t * PI));
        for j in 0..6 {
            let p = rail(0.218 + 0.51 * j as f32);
            drum(m, p - X * 0.064, p + X * 0.069, 0.105, RUST);
        }
        wire(
            m,
            &[rail(PI), v(x, 2.036, -1.967), v(x, 1.561, -1.746)],
            0.066,
            RUST,
        );
        let p = rail(0.);
        if x < -2. {
            wire(m, &[p, p - Y * 0.699, v(x, 1.437, 1.696)], 0.071, STEEL);
        } else {
            wire(
                m,
                &[p, p - Y * 0.276, p - Y * 0.477 + Z * 0.293],
                0.067,
                RUST,
            );
        }
    }
    for j in 0..6 {
        let a = 0.218 + j as f32 * 0.51;
        let p = v(-3.117, 2.68, 0.) + Y * (2.034 * a.sin()) + Z * (1.891 * a.cos());
        wire(
            m,
            &[p, p + X * 1.266],
            0.041,
            if j % 2 == 0 { YELLOW } else { IRON },
        );
    }
}

fn bank(m: &mut Mb, rng: &mut Rng, o: V, rx: f32, rz: f32, h: f32) {
    let first = m.verts.len();
    loft(m, 34, 9, Y, BASALT, |u, r| {
        let a = u * TAU;
        let t = (r + 0.002) * (1. + 0.127 * (a * 5. + o.x).sin() + 0.076 * (a * 11. + o.z).cos());
        o + v(
            rx * t * a.sin(),
            h * (1. - smoothstep(0.048, 1., r)) - 0.051,
            rz * t * a.cos(),
        )
    });
    for w in &mut m.verts[first..] {
        let n = fbm2(w.pos[0] * 1.41, w.pos[2] * 1.97, 3, 321);
        w.col[..3].copy_from_slice(&mix3(hex(0x352636), hex(0x885143), n));
        w.col[3] = SAND;
    }
    for j in 0..14 {
        let q = o + v(rng.sym() * rx, 0.041, rng.sym() * rz);
        let r = rng.range(0.057, 0.192);
        let first = m.verts.len();
        geology::rubble(m, q, v(1.211, 0.743, 1.07) * r, j + 931, 1);
        for w in &mut m.verts[first..] {
            w.col[..3].copy_from_slice(&hex(0x53434b));
            w.col[3] = 17.;
        }
    }
}

fn seabed(m: &mut Mb, rng: &mut Rng) {
    for (x, z, rx, rz, h) in [
        (-4.956, -308.146, 1.149, 1.01, 0.182),
        (-4.11, -309.421, 1.044, 1.263, 0.217),
        (-3.612, -308.217, 0.817, 0.796, 0.174),
        (-1.75, -328.99, 1.806, 1.417, 0.318),
        (1.22, -327.18, 1.447, 1.287, 0.314),
        (2.991, -324.788, 1.009, 1.198, 0.216),
        (-3.977, -329.773, 1.0, 1.031, 0.321),
        (-2.144, -331.687, 1.371, 1.571, 0.241),
    ] {
        bank(
            m,
            rng,
            v(x, if z < -320. { -5.75 } else { -5.2 }, z),
            rx,
            rz,
            h,
        );
    }
    for (x, z, s) in [
        (-5.704, -308.086, 0.571),
        (-4.071, -309.767, 0.593),
        (-3.501, -308.411, 0.413),
        (3.993, -324.427, 0.423),
        (1.181, -326.842, 0.714),
        (-1.997, -328.235, 0.631),
        (-3.196, -329.175, 1.064),
        (-4.836, -331.235, 0.614),
        (-0.867, -330.728, 0.701),
    ] {
        let p = v(x, if z < -320. { -5.75 } else { -5.2 }, z);
        tube_worms(m, rng, p, Y, 9);
        growth(m, rng, p, s);
    }
    // Fragments of the acrylic bubble lie on the forward edge of the bank.
    for _ in 0..16 {
        let p = v(rng.range(1.5, 4.361), -5.743, rng.range(-325.911, -324.14));
        let d = bearing(rng.range(0., TAU));
        let u = d.cross(Y);
        let len = rng.range(0.228, 0.711);
        let width = rng.range(0.08, 0.351);
        let q = [
            p + d * len,
            p + u * width + Y * 0.073,
            p - d * 0.086,
            p - u * width * 0.418 + Y * 0.018,
        ];
        panel(m, q, Y * 0.028, GLASS, 0.75);
        wire(m, &[q[0], q[1]], 0.008, STEEL);
    }
}

fn age(m: &mut Mb, start: usize) {
    let corroded = hex(0x724439);
    let salt = hex(0x5c7362);
    for w in &mut m.verts[start..] {
        let mat = w.col[3];
        if !(mat == 18. || mat == 10. || mat == 28. || mat == 20.) {
            continue;
        }
        let p = V::from(w.pos);
        let scale = fbm3(p * 4.179, 3, 772);
        let fleck = fbm2(p.x * 1.69 + p.z * 0.83, p.y * 1.59 - p.z * 0.117, 3, 5811);
        let wet = smoothstep(-2.116, -5.37, p.y);
        let patina = mix3(corroded, salt, if mat == 10. { 0.89 } else { scale });
        let wash = smoothstep(
            0.47,
            0.827,
            scale * 0.517 + fleck * 0.483 + 0.126 * wet - 0.053 * w.nrm[1],
        );
        for (i, c) in patina.into_iter().enumerate() {
            w.col[i] = lerp(w.col[i], c, wash * 0.847) * (0.694 + 0.436 * scale);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ember_shrine_and_civilian_submersible_are_grounded_and_clear() {
        let mut m = Mb {
            verts: vec![],
            idx: vec![],
        };
        build(&mut m, 7);
        let triangles = m.idx.len() / 3;
        eprintln!(
            "Ember relics {} vertices {triangles} triangles",
            m.verts.len()
        );
        assert!(triangles <= 500_000, "{triangles} triangles");
        assert!(m.idx.iter().all(|&j| (j as usize) < m.verts.len()));
        let mut lights = [0; 2];
        let mut foot = [false; 2];
        let mut tall = [false; 2];
        for w in &m.verts {
            let p = V::from(w.pos);
            let n = V::from(w.nrm);
            assert!(
                p.is_finite() && n.is_normalized(),
                "bad vertex {p:?} normal {n:?}"
            );
            assert!(w.col.iter().all(|v| v.is_finite()));
            let sub = p.z < -320.;
            let floor = if sub {
                assert!(
                    p.x.abs() < 9.5 && (p.z + 329.).abs() < 6.75,
                    "sub beyond pad {p:?}"
                );
                -5.75
            } else {
                assert!(
                    (p.x + 4.65).hypot(p.z + 308.7) < 3.35,
                    "shrine beyond pad {p:?}"
                );
                -5.2
            };
            let i = sub as usize;
            foot[i] |= p.y < floor;
            tall[i] |= p.y > floor + 4.5;
            if w.col[3] == 24. {
                assert!(w.sway[3] > 0.0 && w.sway[3] <= 1.);
                lights[i] += 1;
            }
        }
        assert!(foot == [true, true] && tall == [true, true] && lights.iter().all(|&n| n > 100));
    }
}
