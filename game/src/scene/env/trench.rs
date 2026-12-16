//! The drowned cathedral. A low channel winds between steep sheets of
//! blue schist. The last opening in the wall exposes a hollow geode.
use super::caldera::rings;
use super::*;
use glam::vec3 as v;
const ICE: f32 = 29.;
type Hue = [f32; 3];

fn relic(x: f32, z: f32) -> f32 {
    (x + 4.65).hypot(z + 388.7) - 3.35
}
fn lobster(x: f32, z: f32) -> f32 {
    (x - 4.2).hypot(z + 387.6) - 3.25
}
fn whale(x: f32, z: f32) -> f32 {
    (x.abs() - 10.1).max((z + 410.).abs() - 6.5)
}
pub(super) fn height(x: f32, z: f32) -> f32 {
    if z >= -339. {
        return ember_height(x, z);
    }
    let u = z + 390.;
    let shear = fbm2(x * 0.085 - u * 0.056, u * 0.102 + x * 0.064, 4, 746) - 0.5;
    let silt = fbm2(x * 0.42, u * 0.36, 3, 78) - 0.5;
    let bend = x + 2.7 * shear + 1.54 * (u * 0.16).sin();
    let pass = smoothstep(6., 0.75, (bend + 12.).abs()) * smoothstep(389., 376., -z);
    let narrows = smoothstep(4.8, 0.93, bend.abs());
    let wave = 4.91 * u + 1.02 * x + 4.81 * shear + 0.66 * silt + 1.87 * (0.72 * x + 0.3 * u).sin();
    let drift = 0.083 * (wave.sin() + 0.31 * (wave * 2.23).cos());
    let cliff = 2.41 * smoothstep(14., 29., x.abs()) + 1.9 * smoothstep(425., 447., -z);
    let steps = (1.43 * silt + 0.69 * x + 0.36 * u).cos();
    let pool = -5.42 - 0.72 * narrows - 0.84 * pass
        + 2.14 * shear
        + 0.47 * silt
        + 0.39 * steps
        + drift
        + cliff
        - 7. * smoothstep(447., 470., -z);
    let y = lerp(-5.25, pool, smoothstep(0.35, 1.98, relic(x, z)));
    let y = lerp(-5.15, y, smoothstep(0.35, 1.74, lobster(x, z)));
    let y = lerp(-5.90, y, smoothstep(0.36, 1.81, whale(x, z)));
    if z <= -373. {
        y
    } else {
        lerp(ember_height(x, z), y, smoothstep(339., 373., -z))
    }
}
fn radial(a: f32) -> Vec3 {
    v(a.sin(), 0., a.cos())
}
fn bottom(x: f32, z: f32) -> Vec3 {
    v(x, height(x, z), z)
}
fn peak(h: f32) -> f32 {
    if h > 5.12 {
        5.12 + 1.61 * ((h - 5.12) / 1.61).tanh()
    } else {
        h
    }
}

// The angle of the bedding continues across the buttresses. Narrow
// veinlets of lavender mica follow it before disappearing under silt.
fn schist(p: Vec3) -> (f32, Hue) {
    let a = fbm3(p * 0.61, 3, 693) - 0.5;
    let b = fbm3(p * 3.86, 2, 873) - 0.5;
    let fold = (p.x * 2.19 - p.y * 1.84 + p.z * 0.78 + 3.71 * a).sin();
    let seam = smoothstep(0.21, 0.033, fold.abs());
    let rake = (p.x * 4.7 + p.z * 1.34 + p.y * 0.52 + 2.31 * a).sin();
    let split = smoothstep(0.83, 1., rake);
    let frost = smoothstep(0.27, 0.57, b + 0.54 * a + 0.27 * fold);
    let pigment = mix3(
        hex(0x18152d),
        hex(0x394f72),
        saturate(0.53 + 1.21 * a + 0.95 * b),
    );
    let pigment = mix3(pigment, hex(0x928ab5), seam * 0.54);
    let pigment = mix3(pigment, hex(0x5bafbe), frost * 0.71);
    (
        0.47 * a + 0.126 * b - 0.091 * split + 0.047 * seam,
        mul3(pigment, 1. - 0.34 * split),
    )
}

// The pointed opening is a continuous, twisted ribbon of stone. Pointed
// shoulders lean together above the strait, widening again on the far side.
fn gate(m: &mut Mb) {
    rings(m, ROCK, 162, 72, |_, t, a| {
        let arc = (t - 0.5) * 3.92;
        let (s, c) = arc.sin_cos();
        let shoulder = (s * s + 0.007).sqrt();
        let center = v(
            -12. + 5.17 * s + 0.22 * (arc * 3.93).cos(),
            -4.58 + 9.65 * c - 2.71 * shoulder + 0.14 * (arc * 7.).cos(),
            -361. + 0.81 * (arc * 2.61).sin() + 0.49 * s,
        );
        let out = v(
            9.65 * s + 2.71 * s * c / shoulder + 0.98 * (arc * 7.).sin(),
            5.17 * c - 0.86 * (arc * 3.93).sin(),
            0.,
        )
        .normalize();
        let (f, l) = a.sin_cos();
        let shell = 1.39 + 0.65 * s * s + 0.24 * (8. * arc).sin();
        let throat = 1.96 + 0.46 * (5.27 * arc).cos() + 0.39 * s;
        let delta = out * l * shell + Vec3::Z * f * throat;
        let lip = 0.091 * (a * 5. + arc * 6.).cos() + 0.076 * (a * 8. - arc * 11.).sin();
        let (slip, hue) = schist(center + delta);
        let mut p = center + delta * (1. + lip + 0.76 * slip);
        let headroom = smoothstep(3.66, 2.57, (p.x + 12.).abs());
        let roof = 2.63 + 0.21 * (1.6 * p.x - p.z).sin();
        p.y = peak(lerp(p.y, p.y.max(roof), headroom));
        if t == 0. || t == 1. {
            p.y = p.y.min(height(p.x, p.z) - 0.86);
        }
        (p, hue, 0.)
    });
}

fn fin(m: &mut Mb, x: f32, z: f32, rx: f32, rz: f32, top: f32, n: usize) {
    let phase = x * 0.72 + z * 0.62;
    let foot = height(x, z).min(top - 0.09) - 1.2;
    let h = top - foot;
    let facet = smoothstep(2.75, 8.14, h);
    let scale = (0.73 * rx.min(rz)).clamp(0.24, 2.11);
    let rows = if n > 50 {
        23
    } else if n > 25 {
        17
    } else {
        11
    };
    rings(m, ROCK, rows, n, |_, u, a| {
        let t = 1. - (1. - u).powf(1.42);
        let shore = (a * 4. + phase).sin();
        let cut = smoothstep(0.19, 0.91, (u * 16.9 + phase + 0.83 * shore).sin());
        let rim = smoothstep(0.81, 1., u);
        let d = radial(a);
        let planes = (d.x.abs().powi(5) + d.z.abs().powi(5)).powf(-0.2);
        let shape =
            0.77 + 0.11 * (a * 3. + phase).sin() + 0.053 * (a * 8. + u * 2.3).cos() - 0.138 * cut;
        let cross = shape * planes * (1. - rim * 0.999) * (1. - 0.42 * t * facet);
        let tilt = facet * t * (0.31 * phase.cos() + 0.19);
        let ribs = 0.11 * (a * 7. + phase).sin() + 0.086 * (a * 3. - phase).cos();
        let shear = 0.12 * d.z + 0.51 * facet * (a + phase).cos() + ribs;
        let p = v(
            x + rx * (d.x * cross + tilt),
            foot + h * t + scale * cross * shear,
            z + rz * (d.z * cross + 0.18 * t * phase.sin() + 0.19 * cross * d.x),
        );
        let (slip, hue) = schist(p);
        let mut p = p + slip * scale * (d * cross + Vec3::Y * 0.21);
        for (i, c, w) in [(0, x, rx), (2, z, rz)] {
            let delta = (p[i] - c) / w;
            if delta.abs() > 0.77 {
                p[i] =
                    c + w * delta.signum() * (0.77 + 0.23 * ((delta.abs() - 0.77) / 0.23).tanh());
            }
        }
        p.y = peak(p.y);
        if u == 0. {
            p.y = p.y.min(height(p.x, p.z) - 0.75);
        }
        (p, mul3(hue, 1. - 0.37 * cut), 0.)
    });
}
fn ridge(m: &mut Mb, x: f32, z: f32, rx: f32, rz: f32, h: f32, level: usize) {
    let (n, w, count) = match level {
        2 => (70, 34, 5),
        1 => (48, 22, 4),
        _ => (28, 15, 3),
    };
    fin(m, x, z, rx, rz, h, n);
    let base = height(x, z);
    for i in 0..count {
        let a = x * 0.82 + z * 0.14 + 2.38 * i as f32;
        let d = radial(a);
        let k = 0.33 + 0.098 * (2.7 * a).cos();
        let crest = lerp(base, h, 0.64 + 0.33 * (a * 1.61).sin());
        fin(
            m,
            x + (1. - k) * rx * d.x,
            z + (1. - k) * rz * d.z,
            rx * k,
            rz * k,
            crest,
            w,
        );
    }
}

fn canyon(m: &mut Mb) {
    gate(m);
    for (x, z, rx, rz, y) in [
        (-7.35, -381.4, 2.03, 1.96, -3.26),
        (7.61, -381.82, 1.92, 2.06, -3.21),
        (-9.65, -388.3, 1.37, 3.11, -2.22),
        (9.46, -387.86, 1.73, 3.28, -2.53),
        (-7.34, -396.53, 2.61, 3.24, -2.16),
        (5.32, -398.1, 1.86, 2.65, -3.27),
        (-17.96, -360.5, 2.96, 4.28, 3.87),
        (-5.31, -362.7, 3.58, 3.72, 4.86),
        (11.32, -397.84, 3.04, 3.35, 0.47),
        (10.01, -396.56, 2.04, 2.11, -2.96),
    ] {
        ridge(m, x, z, rx, rz, y, 2);
    }
    for (x, z, rx, rz, h) in [
        (-5.66, -347.4, 3.4, 5.2, 1.28),
        (-3.17, -370.61, 5.64, 3.71, 0.61),
        (6.51, -368.12, 4.91, 6.22, 3.37),
        (-13.85, -383.91, 2.64, 3.12, 1.81),
        (14.74, -384.66, 3.31, 3.98, 1.37),
        (-13.22, -395.13, 2.66, 5.29, 3.78),
        (13.11, -400.26, 2.66, 4.17, 4.92),
        (-14.19, -406.42, 3.48, 4.79, 1.04),
        (14.67, -414.9, 3.75, 5.23, 0.91),
        (-13.34, -417.81, 2.77, 3.11, -1.37),
    ] {
        ridge(m, x, z, rx, rz, h, 1);
    }
    for side in [-1., 1.] {
        for j in 0..13 {
            let t = j as f32;
            let x = side * (20.63 + 1.29 * (t * 1.94).cos());
            let z = -352.31 - 5.96 * t + 1.89 * side;
            ridge(
                m,
                x,
                z,
                4.57,
                6.31,
                2.69 + 3.13 * (t * 2.23 + side).sin(),
                1,
            );
            ridge(
                m,
                x + 9.21 * side,
                z - 2.61,
                7.75,
                7.38,
                5. + 2.52 * (t * 1.73).cos(),
                0,
            );
        }
    }
    for i in 0..14 {
        let t = i as f32;
        let x = -35. + 5.36 * t;
        let z = -435.3 - 2.39 * (1.8 * t).cos();
        ridge(m, x, z, 4.12, 4.61, 1.78 + 3.36 * (t * 1.35).cos(), 0);
        ridge(
            m,
            x + 2.31,
            z - 12.77,
            8.74,
            7.4,
            4.2 + 2.85 * (t * 1.71).cos(),
            0,
        );
    }
}

// Broken geodes. The concentric chalcedony lining turns into sharply
// faceted violet crystals, with a cool light concentrated at their tips.
fn prism(m: &mut Mb, base: Vec3, axis: Vec3, r: f32, a: f32, power: f32) {
    let q = Quat::from_rotation_arc(Vec3::Y, axis.normalize());
    let rings = [
        (-0.13, 0.87),
        (0.14, 1.),
        (0.68, 0.91),
        (0.77, 0.84),
        (1., 0.001),
    ];
    let dye = if a.sin() > 0.24 {
        hex(0x62ceff)
    } else {
        hex(0xa87bfa)
    };
    for side in 0..6 {
        let point = |j: usize, i: usize| {
            let (t, w) = rings[j];
            base + axis * t + q * radial(a + i as f32 * TAU / 6.) * r * w
        };
        let k = m.verts.len() as u32;
        for j in 0..rings.len() {
            let edge = point(j, side + 1) - point(j, side);
            let up = point((j + 1).min(4), side) - point(j.saturating_sub(1), side);
            let n = edge.cross(up).try_normalize().unwrap_or(axis.normalize());
            let value = 0.68 + 0.32 * (a + side as f32 * 1.53).cos();
            for i in 0..2 {
                let s = [0., 0.21, 0.62, 0.76, 1.][j] * value;
                let hue = mix3(hex(0x241845), dye, s);
                let hue = mix3(hue, hex(0xbefbff), smoothstep(0.66, 1., s));
                m.v(point(j, side + i), n, hue, ICE, [0., 0., 0., s * power]);
            }
            if j > 0 {
                let t = k + 2 * j as u32;
                m.quad(t - 2, t - 1, t + 1, t);
            }
        }
    }
}
fn geode(m: &mut Mb, center: Vec3, look: Vec3, r: f32, seed: f32) {
    let facing = look.normalize();
    let x = Vec3::Y.cross(facing).normalize();
    let y = facing.cross(x);
    let edge = |a: f32| x * a.sin() + y * (1.17 * a.cos());
    let cut = |t: f32, a: f32| {
        let wave =
            (3. * a + seed).cos() * 0.13 + 0.096 * (7. * a).sin() + 0.036 * (a * 13. + seed).cos();
        let shell = smoothstep(0.73, 1., t);
        let lip = 0.034 * (t * 57. + 3. * a).sin();
        let width = t * (1. + wave) * (1. - 0.31 * shell);
        let depth = 0.71 * t * t + wave * t + lip - 1.85 * shell;
        center + r * (edge(a) * width + facing * depth)
    };
    rings(m, ROCK, 52, 112, |_, t, a| {
        let p = cut(0.001 + 0.999 * t, a);
        let (noise, col) = schist(p);
        let striation = 0.43 + 0.29 * (t * 74. + 1.8 * (5. * a).sin()).sin() + noise;
        let lining = mix3(hex(0x281540), hex(0x7461c6), saturate(striation));
        (
            p + noise * facing * 0.22,
            mix3(lining, col, smoothstep(0.59, 0.74, t)),
            0.,
        )
    });
    for i in 0..146 {
        let t = i as f32;
        let a = t * 2.39996 + seed;
        let ring = 0.69 * ((t + 0.3) / 146.).sqrt();
        let w = 0.22 + 0.13 * (t * 1.93).cos();
        let dir =
            (facing * (1. - ring * 0.79) - edge(a) * (ring + 0.18 * (t * 1.35).cos())).normalize();
        prism(
            m,
            cut(ring, a) - 0.04 * r * facing,
            dir * w * r,
            r * (0.077 + 0.034 * (t * 2.61).cos()),
            a,
            0.87,
        );
    }
}
// At the end of the shelf the sand grid stretches. Set the chips on the
// rendered sand triangles, so even the smallest pieces keep contact.
fn beach(m: &Mb, x: f32, z: f32) -> (Vec3, Vec3) {
    if let Some(floor) = m.idx.get(..floors::SURFACE as usize) {
        // Widen the search at both ends for the floor's jittered rows.
        let mut lo = 0;
        let mut hi = floor.len() / 3;
        while lo < hi {
            let mid = (lo + hi) / 2;
            if m.verts[floor[mid * 3] as usize].pos[2] < z - 1.55 {
                lo = mid + 1
            } else {
                hi = mid
            }
        }
        for tri in floor[lo * 3..].chunks_exact(3) {
            let vertex = |i: usize| Vec3::from(m.verts[tri[i] as usize].pos);
            let p = vertex(0);
            if p.z > z + 1.55 {
                break;
            }
            if (p.x - x).abs() > 1.4 {
                continue;
            }
            let (u, w) = (vertex(1) - p, vertex(2) - p);
            let a = v(x, 0., z) - p;
            let n = u.cross(w);
            let (s, t) = (a.cross(w).y / n.y, u.cross(a).y / n.y);
            if s.min(t) >= -0.0001 && s + t <= 1.0001 {
                return (p + u * s + w * t, n.normalize() * n.y.signum());
            }
        }
    }
    (bottom(x, z), Vec3::Y)
}

// Eddy tails of thin schist flakes, polished mineral pebbles and small
// nacre deposits. Clear breaks separate the curved bars of shingle.
fn strand(m: &mut Mb, seed: u64) {
    let mut rng = Rng::new(seed ^ 0x2387317);
    let (pts, idx) = icosphere(0);
    for (i, (x, z, w, dir)) in [
        (-1.31, -385.37, 1.36, 1.3),
        (0.78, -386.24, 1.24, 0.38),
        (-0.41, -384.53, 0.86, 1.1),
        (1.68, -384.79, 1.42, 2.01),
        (-2.51, -386.62, 1.06, 1.98),
        (-0.64, -388.53, 2.53, 0.18),
        (0.48, -390.77, 1.77, 0.32),
        (2.16, -391.39, 1.41, 2.29),
        (-3.42, -392.53, 2.14, 1.13),
        (0.93, -396.61, 2.83, 2.),
        (-1.4, -399.16, 2.12, 0.68),
        (7.13, -392.04, 1.69, 2.67),
        (-9.78, -363.74, 1.51, 0.53),
        (-13.9, -357.26, 1.34, 0.28),
    ]
    .into_iter()
    .enumerate()
    {
        let axis = radial(dir);
        let side = axis.cross(Vec3::Y);
        for j in 0..124 {
            let t = rng.sym();
            let phase = i as f32 * 1.93;
            let r = (6.75 * t + phase).sin();
            let offset = axis * (t * w)
                + side * (0.27 * (t * 4.3 + phase).sin() + rng.sym() * (0.31 + 0.2 * r));
            let (x, z) = (x + offset.x, z + offset.z);
            if relic(x, z) < -0.94 || lobster(x, z) < -0.66 || r < -0.84 {
                continue;
            }
            let (p, n) = beach(m, x, z);
            let a = dir + rng.sym() * 1.4;
            let q = Quat::from_rotation_arc(Vec3::Y, n) * Quat::from_rotation_y(a);
            let size = (0.016 + 0.111 * rng.f32().powi(3)) * (1. - 0.52 * t.abs());
            if j % 29 == 0 {
                // Splinters caught on the lee side of a larger broken crystal.
                for s in [-1., 0., 1.] {
                    let d = q * v(0.41 * s, 1., 0.28);
                    prism(
                        m,
                        p + q * Vec3::X * s * 0.052,
                        d * (0.13 - 0.053 * s.abs()),
                        0.037,
                        a + s,
                        0.47,
                    );
                }
                continue;
            }
            let pearl = j % 6 == 0;
            let hue = if pearl {
                mix3(hex(0xa2cbd1), hex(0xf6cded), rng.f32())
            } else if j % 3 == 0 {
                mix3(hex(0x5952ab), hex(0x53b3ba), rng.f32())
            } else {
                mix3(hex(0x171432), hex(0x687297), rng.f32())
            };
            let scale = if pearl {
                Vec3::splat(size.min(0.061))
            } else {
                v(
                    size,
                    size * rng.range(0.29, 0.71),
                    size * rng.range(0.4, 0.88),
                )
            };
            let start = m.verts.len() as u32;
            for &d in &pts {
                let grain = if pearl { 1. } else { rng.range(0.77, 1.31) };
                let shine = saturate(d.y * 0.72 + d.x * 0.51);
                let c = mul3(hue, 0.67 + 0.48 * d.y + 0.41 * shine.powi(4));
                m.v(
                    p + q * (d * scale * grain) + n * scale.y * 0.21,
                    q * (d / scale).normalize(),
                    c,
                    if pearl { ICE } else { ROCK },
                    [0., 0., 0., if pearl { 0.23 * shine } else { 0. }],
                );
            }
            for &[a, b, c] in &idx {
                m.tri(start + a, start + b, start + c);
            }
        }
    }
}
fn opal(m: &mut Mb, seed: u64) {
    geode(m, v(9.57, -1.48, -396.27), v(-0.65, 0.18, 0.76), 1.71, 2.82);
    geode(
        m,
        v(11.94, -2.66, -395.72),
        v(-0.38, 0.59, 0.68),
        0.83,
        0.13,
    );
    geode(
        m,
        v(-6.76, -1.42, -360.01),
        v(-0.51, 0.16, 0.81),
        0.94,
        3.62,
    );
    let mut rng = Rng::new(seed ^ 0x931722);
    let (points, indices) = icosphere(0);
    for i in 0..184 {
        let x = rng.range(-16., 17.5);
        let z = rng.range(-424., -355.);
        if relic(x, z).min(lobster(x, z)).min(whale(x, z)) < 0.71 {
            continue;
        }
        for j in 0..11 {
            let (p, _) = beach(m, x + rng.sym() * 0.69, z + rng.sym() * 0.68);
            if i % 5 == 0 && j < 7 {
                let a = rng.range(0., TAU);
                let w = rng.range(0.14, 0.58);
                prism(m, p, (Vec3::Y + radial(a) * 0.42) * w, 0.24 * w, a, 0.59);
            } else {
                let w = rng.range(0.033, 0.17);
                let axes = v(w, 0.49 * w, 0.86 * w);
                let k = m.verts.len() as u32;
                let c = mix3(hex(0x281a44), hex(0x5d6986), rng.f32());
                for &d in &points {
                    m.v(
                        p + d * axes * rng.range(0.78, 1.28),
                        (d / axes).normalize(),
                        mul3(c, 0.72 + 0.27 * d.y),
                        ROCK,
                        [0.; 4],
                    );
                }
                for &[a, b, c] in &indices {
                    m.tri(k + a, k + b, k + c);
                }
            }
        }
    }
}
pub(super) fn build(m: &mut Mb, seed: u64) {
    canyon(m);
    opal(m, seed);
    strand(m, seed);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn abyss_pass_is_clear_and_whale_bed_level() {
        for x in -17..=19 {
            let x = x as f32;
            assert_eq!(height(x, -339.), ember_height(x, -339.));
            assert!((height(x, -339.001) - height(x, -339.)).abs() < 0.01);
        }
        for i in -42..=42 {
            for j in -1668..=-1536 {
                let (x, z) = (i as f32 * 0.25, j as f32 * 0.25);
                if relic(x, z) <= 0. {
                    assert_eq!(height(x, z), -5.25);
                }
                if lobster(x, z) <= 0. {
                    assert_eq!(height(x, z), -5.15);
                }
                if whale(x, z) <= 0. {
                    assert_eq!(height(x, z), -5.9);
                }
            }
        }
        let mut m = Mb {
            verts: Vec::new(),
            idx: Vec::new(),
        };
        build(&mut m, 7);
        eprintln!(
            "Abyss {} vertices {} triangles",
            m.verts.len(),
            m.idx.len() / 3
        );
        assert!(m.idx.len() / 3 < 480_000);
        for w in m.verts {
            let p = Vec3::from(w.pos);
            assert!(p.is_finite() && p.y < crate::scene::SURFACE_Y);
            assert!(Vec3::from(w.nrm).is_normalized());
            if (-2.5..=1.5).contains(&p.y) {
                assert!(p.z < -378. || (p.x + 12.).abs() > 2.4, "strait {p:?}");
                assert!(
                    (p.z + 377.).abs() > 2. || !(-14. ..=2.).contains(&p.x),
                    "crossing {p:?}"
                );
                assert!(
                    !(-401. ..=-375.).contains(&p.z) || p.x.abs() > 2.7,
                    "middle {p:?}"
                );
                assert!((p.z + 422.).abs() > 2. || p.x.abs() > 11., "back {p:?}");
            }
        }
    }
}
