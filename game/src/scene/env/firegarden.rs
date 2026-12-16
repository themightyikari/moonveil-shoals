//! Ember. Filter feeders inhabit the lee of basalt ridges and the
//! mineral apron below the chimneys. All colours are linear at upload.
use super::*;
use glam::vec3 as v;

type Hue = [f32; 3];
const FLESH: f32 = 12.;
const FAN: f32 = 14.;
const PLUME: f32 = 15.;
const POLYP: f32 = 16.;
const NACRE: f32 = 17.;
const GOLDEN: f32 = 2.399963;

fn ray(a: f32) -> Vec3 {
    v(a.cos(), 0., a.sin())
}
fn quilt(m: &mut Mb, k: u32, j: usize, i: usize, width: u32) {
    if j > 0 && i > 0 {
        m.quad(k - width - 1, k - width, k, k - 1);
    }
}

// Compact top-down index of the terrace caps. Sample the actual triangles
// so roots follow any later changes in the rock silhouettes.
struct Caps(HashMap<(i32, i32), Vec<[u32; 3]>>);
impl Caps {
    fn new(m: &Mb) -> Self {
        let mut bins = HashMap::<(i32, i32), Vec<[u32; 3]>>::new();
        for t in m.idx.chunks_exact(3) {
            let first = &m.verts[t[0] as usize];
            if first.col[3] != ROCK || first.pos[2] > -265. {
                continue;
            }
            let a = Vec3::from(first.pos);
            let b = Vec3::from(m.verts[t[1] as usize].pos);
            let c = Vec3::from(m.verts[t[2] as usize].pos);
            let lo = a.min(b).min(c).floor();
            let hi = a.max(b).max(c).floor();
            if hi.x < -22. || lo.x > 24. || hi.z < -353. {
                continue;
            }
            for x in lo.x as i32..=hi.x as i32 {
                for z in lo.z as i32..=hi.z as i32 {
                    bins.entry((x, z)).or_default().push([t[0], t[1], t[2]]);
                }
            }
        }
        Self(bins)
    }
    fn root(&self, m: &Mb, x: f32, z: f32) -> Vec3 {
        let mut y = ember_height(x, z);
        if let Some(list) = self.0.get(&(x.floor() as i32, z.floor() as i32)) {
            for ids in list {
                let [a, b, c] = ids.map(|i| Vec3::from(m.verts[i as usize].pos));
                let u = b - a;
                let w = c - a;
                let det = u.x * w.z - w.x * u.z;
                if det.abs() < 0.000001 {
                    continue;
                }
                let s = ((x - a.x) * w.z - (z - a.z) * w.x) / det;
                let t = ((z - a.z) * u.x - (x - a.x) * u.z) / det;
                if s >= 0. && t >= 0. && s + t <= 1. {
                    y = y.max(a.y + u.y * s + w.y * t);
                }
            }
        }
        v(x, y, z)
    }
}

// An eightfold opening on the face of a branch. Four opposing pairs of
// tentacles alternate between the shadowed and the lit side of the plane.
fn floret(m: &mut Mb, p: Vec3, n: Vec3, r: f32, color: Hue, phase: f32) {
    let u = n.any_orthonormal_vector();
    let w = n.cross(u);
    let center = m.v(p, n, mul3(color, 0.21), POLYP, [0., 0., 0., 0.12]);
    for i in 0..8 {
        let a = phase + TAU * i as f32 / 8.;
        let side = u * a.cos() + w * a.sin();
        let d = n.cross(side);
        let nx = (n - 0.57 * side).normalize();
        let q = p + (side * 0.65 + n * 0.34) * r;
        let t = p + (side * 0.88 + n * (0.65 + 0.23 * (a * 3.).sin())) * r;
        let old = m.v(q + d * r * 0.23, nx, color, POLYP, [0., 0., 0., 0.72]);
        let _ = m.v(t, nx, hex(0xffe9b5), POLYP, [0., 0., 0., 1.]);
        let _ = m.v(q - d * r * 0.23, nx, color, POLYP, [0., 0., 0., 0.72]);
        m.quad(center, old, old + 1, old + 2);
    }
}

// The gorgonian's web is open geometry, including its crooked connecting
// veins. Thin secondary filaments alternate with round, forked main ribs.
// Both sides remain legible at grazing incidence.
fn lace(m: &mut Mb, p: Vec3, h: f32, angle: f32, phase: f32, kind: usize, close: bool) {
    let origin = m.verts.len();
    let axis = ray(angle);
    let front = axis.cross(Vec3::Y);
    let low = hex(0x611939);
    let red = hex([0xec3c32, 0xe73989, 0xf58232, 0xbd297f, 0xe34d51][kind % 5]);
    let glint = hex([0xffc85d, 0xff96b4, 0xffdd82, 0xff6ca9, 0xff9543][kind % 5]);
    let cols = if close { 49 } else { 29 };
    let rows = if close { 22 } else { 14 };
    let broad = 0.93 + 0.13 * phase.sin();
    let sweep = |u: f32, t: f32| {
        let b = 1.31 * u + 0.07 * (phase + 7. * u).sin();
        let cut = 0.11 * smoothstep(0.81, 1., (u * 10. + phase).cos());
        let height =
            (0.93 + 0.074 * (u * 8. + phase).sin() + 0.028 * (u * 26. - phase).cos() - cut) * t;
        let s = (1. - t) * 0.25 + t;
        let sway = 0.11 * (u * 5. + phase + 1.12 * t).sin() + 0.037 * (u * 13. + t * 4.6).sin();
        let vein = 0.011 * (u * 39. + t * 14.).sin() + 0.015 * (t * 11. + u * 12. + phase).cos();
        let x = broad * 0.87 * b.sin() * s.sqrt() + vein;
        let y = 0.79 * b.cos() + 0.17 + 0.081 * u * u + vein * 0.64;
        p + h * (Vec3::Y * 0.091 + height * (axis * x + Vec3::Y * y + front * sway))
    };
    let dye = |t: f32| {
        mix3(
            mix3(low, red, smoothstep(0., 0.6, t)),
            glint,
            0.76 * t.powi(4),
        )
    };
    let tube_radius = if close { 0.0083 } else { 0.013 };
    let point = |i: usize, j: usize| {
        let u = 2. * i as f32 / (cols - 1) as f32 - 1.;
        let t = j as f32 / (rows - 1) as f32;
        sweep(u, t)
    };
    let mut flowers = 0;
    let mut rng = Rng::new(phase.to_bits() as u64 ^ 3081);
    tube(
        m,
        &[p - Vec3::Y * 0.08 * h, p, p + Vec3::Y * 0.092 * h],
        &[0.055 * h, 0.036 * h, 0.024 * h],
        9,
        &|t| mix3(hex(0x3a2031), low, t),
        FAN,
        &|_| [0.; 4],
        true,
    );
    for i in 0..cols {
        let u = 2. * i as f32 / (cols - 1) as f32 - 1.;
        let normal = (front - axis * 0.32 * (u * 5. + phase).cos()).normalize();
        if i % 4 == 0 {
            let path: Vec<Vec3> = (0..rows).map(|j| point(i, j)).collect();
            let widths: Vec<f32> = (0..rows)
                .map(|j| {
                    let t = j as f32 / (rows - 1) as f32;
                    h * tube_radius * (1.49 - 1.12 * t + 0.09 * (t * 23. + u).cos())
                })
                .collect();
            tube(
                m,
                &path,
                &widths,
                if close { 6 } else { 5 },
                &dye,
                FAN,
                &|t| [0., 0., 0., 0.12 + 0.58 * t * t],
                true,
            );
        } else {
            for j in 0..rows {
                let q = point(i, j);
                let t = j as f32 / (rows - 1) as f32;
                let tangent = point(i, (j + 1).min(rows - 1)) - point(i, j.saturating_sub(1));
                let side = tangent.cross(normal).try_normalize().unwrap_or(axis);
                let radius = h * tube_radius * (0.57 + 0.18 * (j as f32 * 2.1 + u).cos());
                for (s, k) in [-1_f32, 0., 1.].into_iter().enumerate() {
                    let ridge = 1. - k.abs();
                    let col = mul3(dye(t), 0.72 + ridge * 0.41 + 0.09 * (u * 35.).sin());
                    let vertex = m.v(
                        q + radius * (side * k + normal * 0.57 * ridge),
                        (normal + side * k * 0.65).normalize(),
                        col,
                        FAN,
                        [0., 0., 0., (0.12 + 0.6 * t * t) * ridge],
                    );
                    quilt(m, vertex, j, s, 3);
                }
            }
        }
        if i > 0 {
            let mut j = 2 + (i % 3);
            while j + 1 < rows {
                let from = point(i - 1, j);
                let to = point(i, j + if rng.chance(0.57) { 1 } else { 0 });
                let q = from.lerp(to, 0.53) + Vec3::Y * h * rng.range(-0.013, 0.015);
                let t = j as f32 / (rows - 1) as f32;
                let side = (to - from).cross(normal).try_normalize().unwrap_or(Vec3::Y);
                for (k, at) in [from, q, to].into_iter().enumerate() {
                    for (s, sign) in [-1., 1.].into_iter().enumerate() {
                        let id = m.v(
                            at + side * sign * h * tube_radius * 0.51,
                            normal,
                            mix3(dye(t), glint, 0.17),
                            FAN,
                            [0., 0., 0., 0.28 + 0.44 * t * t],
                        );
                        quilt(m, id, k, s, 2);
                    }
                }
                if close && rng.chance(0.29) && flowers < 115 {
                    flowers += 1;
                    floret(m, q, normal, h * 0.013, glint, u * 17.);
                }
                j += if rng.chance(0.52) { 2 } else { 3 };
            }
        }
        if i % 2 == 0 {
            floret(m, point(i, rows - 1), normal, h * 0.018, glint, u);
        }
    }
    // One deformation field for the entire network keeps every joint
    // closed, even where a small side branch rejoins its neighbour.
    for vertex in &mut m.verts[origin..] {
        let q = Vec3::from(vertex.pos) - p;
        let t = saturate(q.length() / h);
        vertex.sway[0] = 0.076 * h * t * t * smoothstep(0.07, 0.22, q.y / h);
        vertex.sway[1] = phase;
        vertex.sway[2] = 0.58;
    }
}

// The arms of the feather star curl over at different angular speeds.
// Paired pinnules sweep backwards along each curve instead of forming
// fixed horizontal combs. A coordinated pulse moves the entire frond.
fn crinoid(m: &mut Mb, p: Vec3, h: f32, phase: f32, kind: usize) {
    let basal = hex(0x731646);
    let branch = hex([0xe34128, 0xc02d7f, 0xf2921e, 0xa1265e][kind % 4]);
    let tip = hex([0xffce64, 0xff96cd, 0xffe885, 0xff5336][kind % 4]);
    let pad = p + Vec3::Y * 0.12 * h;
    tube(
        m,
        &[p - Vec3::Y * 0.18 * h, p, pad],
        &[0.11 * h, 0.096 * h, 0.156 * h],
        8,
        &|t| mix3(basal, branch, 0.35 * t),
        PLUME,
        &|_| [0.; 4],
        true,
    );
    for i in 0..12 {
        let start = m.verts.len();
        let b = i as f32 * GOLDEN + phase;
        let dir = ray(b);
        let cross = dir.cross(Vec3::Y);
        let w = (i as f32 / 12.).sqrt();
        let r = h * (0.97 - 0.33 * w + 0.11 * (b * 3.43).sin());
        let hook = if i % 3 == 0 { 1.2 } else { 0.38 };
        let point = |t: f32| {
            let turn = hook * smoothstep(0.62, 1., t);
            let width = 0.92 * w * t + 0.12 * (t * 6.84 + b).sin() * t + 0.23 * t * turn;
            let rise = t * (1. - 0.39 * w) + 0.18 * (t * 4.2).sin() - 0.34 * t * turn * turn;
            pad + r
                * (dir * width
                    + Vec3::Y * rise
                    + cross * (0.22 * (t * 3.6 + b).cos() + turn * 0.15) * t)
        };
        let path: [Vec3; 17] = std::array::from_fn(|j| point(j as f32 / 16.));
        let widths: [f32; 17] = std::array::from_fn(|j| r * (0.034 - 0.026 * j as f32 / 16.));
        let dye = |t: f32| mix3(mix3(basal, branch, t.sqrt()), tip, t.powi(4));
        tube(
            m,
            &path,
            &widths,
            5,
            &dye,
            PLUME,
            &|t| [0., 0., 0., t * t],
            true,
        );
        for j in 2..16 {
            let t = j as f32 / 16.;
            let stem = path[j];
            let tangent = (path[j + 1] - path[j - 1]).normalize_or_zero();
            let side = cross.lerp(dir, t * 0.31).normalize();
            let normal = side.cross(tangent).try_normalize().unwrap_or(Vec3::Y);
            let size = r * (0.091 + 0.072 * (t * 3.6).sin());
            for sign in [-1., 1.] {
                let across = side * sign;
                let elbow = stem + size * (across * 0.56 + tangent * 0.22);
                let end = stem
                    + size * (across * 0.9 + tangent * (0.61 + 0.11 * b.sin()) + normal * 0.24);
                for (i, (pos, width, col, l)) in [
                    (stem, 0.018, dye(t), 0.05),
                    (elbow, 0.026, mix3(branch, tip, t), 0.44),
                    (end, 0.002, tip, 0.97),
                ]
                .into_iter()
                .enumerate()
                {
                    for (k, d) in [-1., 1.].into_iter().enumerate() {
                        let idx = m.v(
                            pos + tangent * r * width * d,
                            (normal + d * 0.43 * tangent).normalize(),
                            col,
                            PLUME,
                            [0., 0., 0., l],
                        );
                        quilt(m, idx, i, k, 2);
                    }
                }
            }
        }
        for q in &mut m.verts[start..] {
            let t = saturate((Vec3::from(q.pos) - pad).length() / r);
            q.sway[0] = r * 0.17 * t * t;
            q.sway[1] = phase + 0.51 * b.sin();
            q.sway[2] = 1.31 + 0.14 * b.cos();
        }
    }
}

// The tips are scarlet branchial plumes. The chalk-white tubes
// remain fixed while twin lobes unfurl in the thermal current.
fn worms(m: &mut Mb, bed: &Caps, p: Vec3, h: f32, a: f32) {
    let dark = hex(0x5b3439);
    let white = hex(0xffefd1);
    let carmine = hex(0xb40829);
    let flare = hex(0xff4834);
    for i in 0..13 {
        let b = a + i as f32 * GOLDEN;
        let d = ray(b);
        let u = (i as f32 / 13.).sqrt();
        let q = p + d * h * 0.36 * u;
        let on_vent = [
            (9.6, -317., 1.06),
            (11.83, -315.42, 0.71),
            (8.68, -318.62, 0.75),
            (10.82, -319.37, 0.88),
        ]
        .into_iter()
        .any(|(x, z, r)| (q.x - x).hypot(q.z - z) < r);
        if on_vent {
            continue;
        }
        let root = bed.root(m, q.x, q.z);
        if root.y > p.y + h * 0.71 || root.y > 0. {
            continue;
        }
        let size = h * (1. - 0.45 * u + 0.22 * (b * 6.91).cos());
        let thick = h * (0.049 + 0.014 * (b * 8.62).cos());
        let axis = |t: f32| {
            let s = t * (0.23 * u + 0.048 * (5.31 * t + b).sin());
            root + size
                * (Vec3::Y * (t - 0.11) + d * s + Vec3::X * (0.043 * t * (b + t * 7.3).cos()))
        };
        let path = [0., 0.26, 0.47, 0.59, 0.62, 0.74, 0.83, 0.86, 0.93, 0.96, 1.].map(axis);
        let widths = [
            1.41, 1.13, 1., 1.08, 0.94, 0.88, 0.97, 0.84, 0.78, 0.995, 0.93,
        ]
        .map(|w| w * thick);
        let color = |t: f32| {
            mul3(
                mix3(dark, white, smoothstep(0., 0.45, t)),
                0.89 + 0.09 * (t * 31. + b).sin(),
            )
        };
        tube(m, &path, &widths, 7, &color, CORAL, &|_| [0.; 4], true);
        let base = axis(0.974);
        let plume = h * (0.29 + 0.076 * (b * 3.09).sin());
        for k in 0..10 {
            let angle = b + k as f32 * GOLDEN;
            let out = ray(angle);
            let along = out.cross(Vec3::Y);
            let len = plume * (0.81 + 0.16 * (angle * 2.7).cos());
            for j in 0..6 {
                let t = j as f32 / 5.;
                let flare_angle = 0.24 * t * (0.72 + 0.28 * angle.cos()) + 0.049 * (t * 4.).sin();
                let center = base + (Vec3::Y * t + out * flare_angle + d * 0.18 * t * t) * len;
                let dye = mix3(carmine, flare, t.powi(3));
                let width = thick * (0.29 + 0.26 * (t * 4.).sin());
                for (s, sign) in [-1., 1.].into_iter().enumerate() {
                    let n = (out + Vec3::Y * t * 0.4 + along * 0.42 * sign).normalize();
                    let id = m.v(
                        center + along * sign * width,
                        n,
                        dye,
                        PLUME,
                        [len * 0.51 * t * t, b, 1.77, t.powi(3)],
                    );
                    quilt(m, id, j, s, 2);
                }
            }
        }
    }
}

// Each black mussel has a swollen blue valve, a pale open lip and fine
// amber growth bands. The lips catch the blue water at grazing angles.
fn mussels(m: &mut Mb, bed: &Caps, p: Vec3, r: f32, a: f32) {
    let ink = hex(0x11142b);
    let bronze = hex(0xc17631);
    let star = hex(0x87d7dd);
    for i in 0..15 {
        let b = i as f32 * GOLDEN + a;
        let q = p + ray(b) * r * (i as f32 / 15.).sqrt();
        let shell = bed.root(m, q.x, q.z);
        if (shell.y - p.y).abs() > 0.74 * r {
            continue;
        }
        let root = shell - Vec3::Y * r * 0.042;
        let axis = (Vec3::Y + ray(b) * 0.79 + Vec3::Z * 0.23).normalize();
        let u = ray(b + TAU * 0.25);
        let side = axis.cross(u).normalize();
        let len = r * (0.37 + 0.13 * (a + b * 3.).sin());
        let teal = mix3(hex(0x1f5871), hex(0x393f8d), 0.49 + 0.46 * b.cos());
        for j in 0..11 {
            let t = j as f32 / 10.;
            let w = (0.001 + (0.99 * PI * t).sin()).sqrt() * (0.27 + 0.31 * t);
            let band = 0.71 + 0.24 * (t * 24. + b).cos();
            for i in 0..=10 {
                let phi = TAU * i as f32 / 10.;
                let (s, c) = phi.sin_cos();
                let bulge = (u * c * 0.68 + side * s * 0.42) * w;
                let pos = root + len * (axis * t + bulge + side * 0.11 * t * t);
                let normal = (u * c + side * s + axis * (1.9 * t - 0.86)).normalize();
                let lip = smoothstep(0.72, 1., s.abs()) * t;
                let color = mix3(
                    mix3(ink, teal, t),
                    mix3(star, bronze, 0.36 + 0.31 * b.sin()),
                    lip,
                );
                let k = m.v(pos, normal, mul3(color, band), NACRE, [0.; 4]);
                quilt(m, k, j, i, 11);
            }
        }
    }
}

// Orange barrel sponges hug the quieter edges of each colony. Raised
// ribs run down into a dark cavity under a rolled, scalloped lip.
fn chimneys(m: &mut Mb, bed: &Caps, p: Vec3, r: f32, a: f32) {
    let shade = hex(0x53183c);
    let rim = hex(0xffcc6c);
    for j in 0..6 {
        let b = a + GOLDEN * j as f32;
        let d = ray(b);
        let q = p + d * (j as f32 / 6.).sqrt() * r * 0.41;
        let root = bed.root(m, q.x, q.z);
        if (root.y - p.y).abs() > 0.88 * r {
            continue;
        }
        let skin = mix3(hex(0xec3c37), hex(0xe57823), 0.5 + 0.48 * b.cos());
        let axis = (Vec3::Y + d * 0.43).normalize();
        let side = d.cross(Vec3::Y);
        let u = axis.cross(side);
        let height = r * (0.74 + 0.27 * (b * 4.1).sin());
        for i in 0..=16 {
            let f = TAU * i as f32 / 16.;
            let n = side * f.cos() + u * f.sin();
            let notch = (f * 7. + b).sin();
            let lift = 0.052 * notch + 0.065 * (f * 3. + b).cos();
            let lip = 1. + lift;
            for (k, (level, width, normal, hue, glow)) in [
                (-0.19, 0.17, n, shade, 0.),
                (0.17, 0.21, n, shade, 0.),
                (0.37, 0.23, n, skin, 0.12),
                (0.59, 0.18, n, skin, 0.17),
                (0.79 + lift, 0.15, n, skin, 0.22),
                (lip - 0.05, 0.192, n, skin, 0.47),
                (lip, 0.181, axis, rim, 0.98),
                (lip, 0.146, axis, rim, 0.81),
                (lip - 0.06, 0.138, -n, skin, 0.25),
                (0.57, 0.071, -n, shade, 0.),
                (0.38, 0., -n, mul3(shade, 0.23), 0.),
            ]
            .into_iter()
            .enumerate()
            {
                let q = root + axis * height * level + n * r * width * (1. + 0.13 * notch);
                let id = m.v(
                    q,
                    normal,
                    mul3(hue, 0.76 + 0.23 * notch),
                    FLESH,
                    [0., 0., 0., glow],
                );
                quilt(m, id, i, k, 11);
            }
        }
    }
}

// Limits include maximum flow along each horizontal axis. A soft bend
// is applied to projecting branches only; roots stay in their own plot.
// Separate the two front pockets from the rock lantern and Cinder's pad.
#[derive(Clone, Copy)]
struct Plot {
    x0: f32,
    x1: f32,
    z0: f32,
    z1: f32,
}
impl Plot {
    fn at(x: f32, z: f32) -> Self {
        let (x0, x1, z0, z1) = if x < -14.5 {
            (-23., -14.91, -345., -267.)
        } else if x > 12.9 {
            (13.02, 23., -345., -267.)
        } else if z < -335.75 {
            (-9.98, 13.1, -345., -336.31)
        } else if z < -322.25 {
            (9.87, 14.9, -336., -321.96)
        } else if z < -312.2 {
            if x < 0. {
                (-10., -3.33, -321.88, -312.42)
            } else if x < 7.91 {
                (3.32, 7.65, -321.88, -314.65)
            } else {
                (7.92, 12.86, -321.88, -313.7)
            }
        } else if z < -304.7 {
            if x < 0. {
                (-10., -8.22, -312.41, -304.71)
            } else {
                (7.72, 13.36, -312.41, -304.71)
            }
        } else if x < 0. {
            (-10., -3.41, -304.85, -267.)
        } else {
            (3.47, 14.2, -304., -267.)
        };
        Self { x0, x1, z0, z1 }
    }
    fn left(self, z: f32) -> f32 {
        if self.x0 < 0. {
            return self.x0;
        }
        let extra = smoothstep(-300.37, -302.35, z) * smoothstep(-305.61, -304.61, z);
        self.x0.max(3.47 + 1.02 * extra)
    }
    fn site(self, m: &Mb, bed: &Caps, target: Vec3, margin: f32) -> Vec3 {
        let z = target.z.clamp(self.z0 + margin, self.z1 - margin);
        let x = target.x.clamp(self.left(z) + margin, self.x1 - margin);
        bed.root(m, x, z)
    }
    fn settle(self, m: &mut Mb, first: usize) {
        fn bend(t: f32, lo: f32, hi: f32) -> f32 {
            let d = 0.24;
            if t < lo + d {
                lo + d * d / (lo + 2. * d - t)
            } else if t > hi - d {
                hi - d * d / (t - hi + 2. * d)
            } else {
                t
            }
        }
        for q in &mut m.verts[first..] {
            let w = q.sway[0];
            let left = self.left(q.pos[2]);
            q.pos[0] = bend(q.pos[0], left + 0.68 * w, self.x1 - 2.08 * w);
            q.pos[2] = bend(q.pos[2], self.z0 + 0.3 * w, self.z1 - 0.3 * w);
        }
    }
}

// Small fans and tubeworm thickets line the edge of the lava shelf.
// Each colony grows independently from the finished rock triangles.
pub(super) fn build(m: &mut Mb, seed: u64) {
    let bed = Caps::new(m);
    let first = m.idx.len();
    let mut rng = Rng::new(seed ^ 0xc92de7);
    // Tall fans present their broad face at the entrance and turn side
    // on towards the smokers, keeping the mantle of each chimney legible.
    let crowns = [
        (-7.77, -301.46, 3.78, 0.67),
        (6.91, -301.69, 3.32, 0.43),
        (-8.99, -308.78, 3.16, -1.36),
        (9.51, -307.59, 3.82, 0.97),
        (-7.44, -316.33, 3.91, -0.51),
        (5.89, -318.28, 2.41, 0.42),
        (-5.52, -303.89, 3.19, -0.61),
        (5.37, -303.45, 3.54, 0.63),
        (-6.51, -285.67, 2.81, -0.51),
        (7.28, -288.43, 3.07, 0.79),
        (-9.24, -294.49, 3.08, -1.13),
        (10.98, -294.84, 3.76, 1.27),
        (14.73, -313.23, 3.91, 0.32),
        (13.66, -322.39, 3.65, 1.21),
        (12.29, -330.28, 4.02, 1.04),
        (-7.57, -340.12, 3.47, -0.69),
    ];
    for (i, (x, z, h, turn)) in crowns.into_iter().enumerate() {
        let plot = Plot::at(x, z);
        let start = m.verts.len();
        let p = bed.root(m, x, z);
        let a = rng.range(0., TAU);
        let side = ray(turn);
        let face = side.cross(Vec3::Y);
        let s = h * 0.31;
        lace(m, p, h, turn, a, i, true);
        let offset = if i % 3 == 0 { -1. } else { 1. };
        let q = plot.site(m, &bed, p + s * (side * offset * 1.31 - face * 0.46), 0.47);
        lace(m, q, h * 0.59, turn - 0.97 * offset, a + 1.26, i + 2, false);
        let q = plot.site(m, &bed, p + s * (face * 0.53 - side * offset * 0.64), 0.56);
        crinoid(m, q, s * 1.27, a + 0.72, i + 3);
        let q = plot.site(m, &bed, p + s * (face * 0.66 + side * offset * 0.73), 0.51);
        chimneys(m, &bed, q, s * 0.78, a);
        let q = plot.site(m, &bed, p + s * (face * 1.05 + side * 0.11), 0.69);
        mussels(m, &bed, q, s * 0.54, a + 0.33);
        plot.settle(m, start);
    }

    let flanks = [
        (-7.26, -271.48, 0.72),
        (5.54, -273.17, 0.87),
        (-7.59, -277.73, 1.23),
        (8.77, -279.68, 1.36),
        (-5.18, -282.67, 0.91),
        (6.11, -285.69, 1.28),
        (-8.21, -287.61, 1.39),
        (8.73, -289.23, 1.65),
        (-5.64, -291.51, 1.04),
        (5.83, -292.32, 1.24),
        (-8.29, -293.47, 1.21),
        (9.44, -296.36, 1.62),
        (-6.88, -300.94, 1.24),
        (5.83, -302.56, 0.91),
        (-8.72, -306.47, 1.08),
        (8.96, -305.94, 1.24),
        (-9.21, -310.93, 1.16),
        (8.98, -309.67, 1.43),
        (-8.66, -314.85, 1.37),
        (6.69, -319.82, 1.05),
        (-5.79, -315.68, 1.46),
        (-7.79, -317.85, 1.16),
        (10.92, -322.76, 1.19),
        (11.76, -327.35, 1.18),
        (12.29, -332.27, 1.16),
        (7.28, -338.74, 1.31),
        (2.06, -340.06, 1.22),
        (-5.84, -339.15, 0.96),
        (-15.97, -295.72, 1.04),
        (14.14, -298.31, 1.21),
        (-16.21, -303.82, 1.42),
        (15.07, -306.26, 1.51),
        (-16.6, -312.31, 1.62),
        (15.48, -317.61, 1.46),
        (-15.94, -321.09, 1.43),
        (-16.35, -327.48, 1.74),
        (-15.96, -333.28, 1.62),
        (15.34, -336.07, 1.37),
    ];
    for (i, (x, z, r)) in flanks.into_iter().enumerate() {
        let plot = Plot::at(x, z);
        let start = m.verts.len();
        let p = bed.root(m, x, z);
        let a = rng.range(0., TAU);
        let b = if x.abs() > 13. {
            1.24 + rng.sym() * 0.53
        } else {
            0.78 * x.signum() + 0.26 * a.sin()
        };
        if p.y > 3.75 {
            continue;
        }
        if i % 3 != 0 || z > -290. {
            lace(m, p, r * 1.63, b, a, i + 1, false);
        }
        let q = plot.site(m, &bed, p + ray(b) * r * 0.51, 0.58);
        if i % 2 == 0 {
            crinoid(m, q, r * 0.97, a + 0.51, i);
        } else {
            chimneys(m, &bed, q, r * 0.76, a);
        }
        let q = plot.site(m, &bed, p - ray(b + 0.65) * r * 0.59, 0.72);
        if i % 3 == 1 {
            mussels(m, &bed, q, r * 0.49, a + 1.47);
        } else {
            worms(m, &bed, q, r * 0.85, a + 1.75);
        }
        plot.settle(m, start);
    }

    // The lip is hottest. Leave it bare and keep tubes on the cooler
    // edges of the four plumes, with an unoccupied approach from the NW.
    let fringe = [
        (8.51, -315.84, 1.02),
        (9.23, -315.33, 1.21),
        (10.31, -315.78, 0.93),
        (10.88, -316.33, 1.07),
        (11.55, -316.71, 1.22),
        (11.32, -317.84, 0.89),
        (9.83, -318.58, 0.74),
        (9.15, -319.81, 0.82),
        (10.08, -320.38, 0.9),
        (11.73, -320.14, 0.93),
        (12.26, -318.77, 0.86),
        (10.72, -314.61, 0.72),
        (8.43, -314.67, 0.67),
        (9.45, -314.38, 0.76),
        (-5.23, -313.28, 0.76),
        (-6.52, -313.69, 1.17),
        (-8.81, -313.56, 0.82),
        (5.17, -316.84, 1.05),
        (6.62, -316.32, 0.82),
        (-8.82, -317.79, 1.02),
        (-4.35, -304.14, 0.74),
        (-4.58, -303.88, 0.91),
        (5.16, -303.36, 0.93),
        (5.64, -303.25, 0.76),
        (-7.17, -302.33, 0.71),
        (-6.41, -301.66, 0.86),
    ];
    for (i, (x, z, r)) in fringe.into_iter().enumerate() {
        let start = m.verts.len();
        let plot = Plot::at(x, z);
        let a = rng.range(0., TAU);
        let p = bed.root(m, x, z);
        worms(m, &bed, p, r, a);
        if i % 2 == 0 {
            let q = plot.site(m, &bed, p + 0.42 * ray(a), 0.59);
            mussels(m, &bed, q, r * 0.51, a + 1.07);
        }
        plot.settle(m, start);
    }
    debug_assert!((m.idx.len() - first) / 3 < 790_000);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn firelace_gardens_leave_both_corridors_and_all_three_pads_open() {
        let mut m = Mb {
            verts: vec![],
            idx: vec![],
        };
        build(&mut m, 7);
        eprintln!("Ember gardens: {} triangles", m.idx.len() / 3);
        assert!(m.idx.len() / 3 < 790_000);
        assert!(m.idx.iter().all(|&i| (i as usize) < m.verts.len()));
        for q in m.verts {
            let p = Vec3::from(q.pos);
            assert!(p.is_finite() && Vec3::from(q.nrm).is_normalized());
            let w = q.sway[0];
            let left = p.x - w * 0.68;
            let right = p.x + w * 2.08;
            let back = p.z - w * 0.3;
            let front = p.z + w * 0.3;
            assert!(front < -322. || left > 3. || right < -3., "strait {p:?}");
            assert!(
                back > -305. || front < -345. || right < -14.5 || left > -10.5,
                "west {p:?}"
            );
            assert!(
                back > -322.25 || front < -335.75 || right < -9.5 || left > 9.5,
                "wreck {p:?}"
            );
            for (x, z, r) in [(-4.65_f32, -308.7_f32, 3.35), (4.2, -307.6, 3.25)] {
                let dist = (x - x.clamp(left, right)).hypot(z - z.clamp(back, front));
                assert!(dist > r, "display pad {p:?}");
            }
        }
    }
}
