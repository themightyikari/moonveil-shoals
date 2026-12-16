//! Ember. A collapsed lava basin, fields of jointed basalt, and sulfide
//! towers rooted in the same black sand used by the diver and residents.
use super::*;
use glam::vec3 as v;

const ORE: f32 = 27.;
type Dye = [f32; 3];

fn lantern(x: f32, z: f32) -> f32 {
    (x + 4.65).hypot(z + 308.7) - 3.35
}
fn crab(x: f32, z: f32) -> f32 {
    (x - 4.2).hypot(z + 307.6) - 3.25
}
fn sub(x: f32, z: f32) -> f32 {
    (x.abs() - 9.5).max((z + 329.).abs() - 6.75)
}
fn clear(x: f32, z: f32) -> f32 {
    lantern(x, z).min(crab(x, z)).min(sub(x, z))
}

pub(super) fn height(x: f32, z: f32) -> f32 {
    if z >= -265. {
        return lagoon_height(x, z);
    }
    let north = z + 309.;
    let drift = fbm2(x * 0.087, north * 0.126, 4, 751) - 0.5;
    let sand = fbm2(x * 0.67, north * 0.49, 2, 1621) - 0.5;
    let ridge = 0.56 * x + 0.91 * north + 2.72 * drift;
    let a = 6.31 * north + 1.32 * x + ridge.sin() * 1.27 + 2.61 * sand + 3.93 * drift;
    let wash = a.sin() + 0.26 * (2. * a + 0.78).sin();
    let shelf = (x * 0.16 + north * 0.11).sin();
    let channel = smoothstep(4.57, 0.61, (x + 1.48 * drift + 0.98 * shelf).abs());
    let west = smoothstep(4.32, 0.79, (x + 12.5 + 1.33 * drift).abs());
    let sill = smoothstep(14.3, 29., x.abs()) * 3.84 + smoothstep(339., 362., -z) * 3.38;
    let magma = 0.33 * (0.47 * x - 0.22 * north + drift * 3.46).cos() + 0.16 * ridge.cos();
    let bed = -5.11 + 1.86 * drift + 0.27 * sand + 0.062 * wash + magma + sill
        - 0.62 * channel
        - 0.93 * west
        - 3.71 * smoothstep(369., 396., -z);
    let bed = lerp(-5.2, bed, smoothstep(0.34, 1.84, lantern(x, z)));
    let bed = lerp(-5.05, bed, smoothstep(0.34, 1.61, crab(x, z)));
    let bed = lerp(-5.75, bed, smoothstep(0.38, 1.76, sub(x, z)));
    if z <= -291. {
        bed
    } else {
        lerp(lagoon_height(x, z), bed, smoothstep(265., 291., -z))
    }
}
fn ground(x: f32, z: f32) -> Vec3 {
    v(x, height(x, z), z)
}
fn ray(a: f32) -> Vec3 {
    v(a.sin(), 0., a.cos())
}
fn ceiling(y: f32) -> f32 {
    if y > 5.36 {
        5.36 + 1.35 * ((y - 5.36) / 1.35).tanh()
    } else {
        y
    }
}

// Every exposed face has measured normals, including overhangs, tilted
// fracture planes and the inner lining of a vent. All seams wrap exactly.
pub(super) fn rings(
    m: &mut Mb,
    mat: f32,
    rows: usize,
    n: usize,
    f: impl Fn(usize, f32, f32) -> (Vec3, Dye, f32),
) {
    let k = m.verts.len();
    for j in 0..=rows {
        for i in 0..n {
            let (p, col, heat) = f(j, j as f32 / rows as f32, i as f32 * TAU / n as f32);
            m.v(p, Vec3::Y, col, mat, [0., 0., 0., heat]);
        }
    }
    let slot = |j: usize, i: usize| k + j * n + i % n;
    for j in 0..=rows {
        for i in 0..n {
            let pos = |j: usize, i: usize| Vec3::from(m.verts[slot(j, i)].pos);
            let along = pos(j, i + 1) - pos(j, i + n - 1);
            let rise = pos((j + 1).min(rows), i) - pos(j.saturating_sub(1), i);
            let normal = along.cross(rise).try_normalize().unwrap_or(Vec3::Y);
            let vert = &mut m.verts[slot(j, i)];
            vert.nrm = normal.to_array();
            if mat == ROCK {
                let ao = 0.57 + 0.57 * smoothstep(-0.51, 0.87, normal.y);
                for c in &mut vert.col[..3] {
                    *c *= ao;
                }
            }
            if j < rows {
                let a = slot(j, i) as u32;
                let b = slot(j, i + 1) as u32;
                m.quad(a, b, b + n as u32, a + n as u32);
            }
        }
    }
}

// Mineral deposits reach across a handful of broken columns at a time.
// Their geometry follows the actual basalt, including chipped edges.
fn seam(m: &mut Mb, k: usize, n: usize, row: usize, seed: f32) {
    let first = m.verts.len() as u32;
    let length = n * 3 / 4;
    for i in 0..=length {
        let t = i as f32 / length as f32;
        let index = (i + (seed.abs() * 12.) as usize) % n;
        let a = TAU * t + seed;
        let y = 1.72 + 0.81 * (2. * a).sin() + 0.48 * (7. * a).cos() + 0.31 * (23. * a).sin();
        let w = 0.12 * (0.76 + 0.24 * (a * 11.).cos()) * (PI * t).sin();
        for j in 0..3 {
            let h = y + (j as f32 - 1.) * w;
            let idx = k + (row + h.floor() as usize) * n + index;
            let a = &m.verts[idx];
            let b = &m.verts[idx + n];
            let p = Vec3::from(a.pos).lerp(Vec3::from(b.pos), h.fract());
            let norm = Vec3::from(a.nrm)
                .lerp(Vec3::from(b.nrm), h.fract())
                .normalize_or_zero();
            let norm = norm.try_normalize().unwrap_or(Vec3::Z);
            let hue = if j == 1 { 0xff953a } else { 0x884127 };
            let g = if j == 1 {
                0.38 * (PI * t).sin().max(0.)
            } else {
                0.02
            };
            m.v(p + norm * 0.012, norm, hex(hue), ORE, [0., 0., 0., g]);
            if i > 0 && j > 0 {
                let c = first + (i * 3 + j) as u32;
                m.quad(c - 4, c - 1, c, c - 3);
            }
        }
    }
}

struct Stratum {
    x: f32,
    z: f32,
    rx: f32,
    rz: f32,
    top: f32,
}
fn basalt(m: &mut Mb, b: Stratum, seed: f32, n: usize, slab: bool) {
    let Stratum { x, z, rx, rz, top } = b;
    let y = height(x, z).min(top - 0.21) - 0.89;
    let size = (rx.min(rz) * 0.86).clamp(0.21, 1.86);
    let count = if seed.cos() > 0.4 {
        5.
    } else if seed.sin() > 0.39 {
        7.
    } else {
        6.
    };
    let angle = TAU / count;
    let tilt = 0.19 * seed.sin();
    let rows = if n >= 48 {
        23
    } else if n >= 30 {
        16
    } else {
        12
    };
    let k = m.verts.len();
    rings(m, ROCK, rows, n, |_, u, a| {
        let d = ray(a);
        let edge = (a + seed).rem_euclid(angle) - angle * 0.5;
        let facets = (angle * 0.5).cos() / edge.cos();
        let notch = smoothstep(0.071, 0., (a * 2. + seed + u * 0.24).sin().abs());
        let neck = (0.39 + 0.15 * seed.cos()) + 0.051 * (3. * a + seed).cos();
        let cut = smoothstep(0.18, 0.03, (u - neck).abs());
        let f = 0.056 * (a * 3. + seed + 0.93 * u).sin() + 0.041 * (a * 7. - seed).cos();
        let cap = smoothstep(0.82, 1., u);
        let plinth = 0.13 * smoothstep(0.36, 0., u);
        let radius =
            (0.93 + f - 0.072 * notch + plinth - cut * if slab { 0.28 } else { 0.111 }) * facets;
        let radius = radius * (1. - cap * 0.998);
        let t = 1. - (1. - u).powf(1.71);
        let sweep = v(
            rx * (d.x * radius + tilt * t),
            0.,
            rz * (d.z * radius + 0.17 * seed.cos() * t),
        );
        let dent = 0.27 * (a + seed).cos() + 0.13 * (2. * a + 0.67 * seed).sin() - notch * 0.112;
        let step = smoothstep(0.46, 0.63, (a * 3. - seed).sin()) * 0.132;
        let mut p = v(x, lerp(y, top, t) + size * radius * (dent - step), z) + sweep;
        let stain = fbm3(p * 0.81, 3, 2131) - 0.5;
        let grit = fbm3(p * 3.74, 2, 888) - 0.5;
        let split = smoothstep(
            0.12,
            0.019,
            (p.y * 3.62 + 1.2 * stain + 0.73 * p.x + 0.86 * p.z)
                .sin()
                .abs(),
        );
        let chip = smoothstep(-0.12, -0.36, grit + 0.62 * stain);
        let slip = (0.174 * stain + 0.103 * grit - 0.091 * chip - 0.058 * split) * size;
        p += d * slip * radius;
        p.y = ceiling(p.y + (0.11 * grit + 0.17 * stain) * size);
        for (i, c, w) in [(0, x, rx), (2, z, rz)] {
            let h = (p[i] - c) / w;
            if h.abs() > 0.84 {
                p[i] = c + h.signum() * w * (0.84 + 0.16 * ((h.abs() - 0.84) / 0.16).tanh());
            }
        }
        if u == 0. {
            p.y = p.y.min(height(p.x, p.z) - 0.72);
        }
        let rock = mix3(
            hex(0x151728),
            hex(0x675369),
            saturate(0.51 + 1.16 * grit + 0.35 * stain),
        );
        let iron = smoothstep(0.13, 0.36, stain - 0.39 * grit);
        let rock = mix3(rock, hex(0x9d432e), iron * 0.82);
        let salt = smoothstep(0.33, 0.48, grit - 0.32 * stain);
        let rock = mix3(rock, hex(0xe9ab76), salt * 0.65);
        (
            p,
            mul3(
                rock,
                (1. - 0.44 * cut - 0.31 * chip - 0.32 * split - 0.24 * notch).max(0.25),
            ),
            0.,
        )
    });
    if n >= 48 && seed.cos() > -0.68 && z < -287. {
        seam(m, k, n, 12, seed);
    }
}

// A prominent slab is surrounded by a partial fan of columns. Adjacent
// cooling joints follow a similar axis, with independent cap elevations.
fn bank(m: &mut Mb, x: f32, z: f32, rx: f32, rz: f32, top: f32, quality: usize) {
    let phase = x * 0.72 + z * 0.133;
    let h = (top - height(x, z)).max(0.38);
    let (main, side, count) = match quality {
        2 => (66, 30, 7),
        1 => (48, 22, 5),
        _ => (28, 16, 3),
    };
    basalt(
        m,
        Stratum {
            x,
            z,
            rx: rx * 0.88,
            rz: rz * 0.89,
            top,
        },
        phase,
        main,
        true,
    );
    for i in 0..count {
        let u = phase + i as f32 * TAU / (count + 1) as f32;
        let dir = ray(u);
        let q = 0.27 + 0.081 * (phase + u * 3.).sin();
        let cap = top - h * (0.41 + 0.28 * (u * 3.74).cos());
        let p = Stratum {
            x: x + dir.x * rx * (1. - q),
            z: z + dir.z * rz * (1. - q),
            rx: q * rx,
            rz: q * rz,
            top: cap,
        };
        basalt(m, p, phase + 0.43 * (i as f32).cos(), side, false);
    }
}

fn ridges(m: &mut Mb) {
    for (x, z, rx, rz, y) in [
        (-7.8, -301.3, 1.87, 1.98, -3.24),
        (6.8, -301.6, 2.09, 2.01, -3.18),
        (-8.9, -308.8, 0.75, 2.91, -2.79),
        (9.72, -307.8, 1.73, 2.66, -2.46),
        (-7.45, -316.2, 2.22, 2.6, -2.82),
        (5.97, -318., 1.69, 1.81, -3.79),
    ] {
        bank(m, x, z, rx, rz, y, 2);
    }
    for (x, z, rx, rz, y) in [
        (-6.9, -285., 3.24, 4.11, -0.91),
        (7.46, -288.1, 3.5, 3.49, -1.31),
        (-11.22, -292.4, 4.23, 4.94, 0.93),
        (11.91, -295.52, 4.4, 3.81, 1.36),
        (14.61, -313.2, 1.82, 4.29, -0.85),
        (13.67, -322.63, 3.11, 2.88, -1.17),
        (12.64, -330.22, 2.61, 3.9, -1.94),
        (-7.44, -340.03, 2.91, 3.41, -2.82),
    ] {
        bank(m, x, z, rx, rz, y, 1);
    }
    for side in [-1., 1.] {
        for i in 0..12 {
            let t = i as f32;
            let x = side * (19.78 + 0.86 * (1.77 * t).sin());
            let z = -280.3 - 5.66 * t + 2.38 * side;
            let y = 0.26 + 3.37 * (t * 1.61 + side).cos() + 0.64 * (t * 2.3).sin();
            bank(m, x, z, 3.61, 5.02, y, 1);
            bank(
                m,
                x + side * 6.79,
                z - 4.32,
                6.74,
                6.48,
                2.78 + 3.27 * (t * 1.91 + side).cos(),
                0,
            );
        }
    }
    // The western strait opens toward the pointed arch in the Abyss.
    // Keep the nearer ridgeline to frame the research sub from Ember.
    for j in 0..13 {
        let t = j as f32;
        let x = -33. + t * 5.37;
        if (-21. ..-3.).contains(&x) {
            continue;
        }
        let z = -358. - 4.21 * (t * 0.78).cos();
        let h = 1.27 + 4.47 * (t * 1.38).sin() - 1.92 * smoothstep(9., 0., x.abs());
        bank(m, x, z, 4.61 + 1.17 * (t * 2.26).cos(), 6.57, h, 0);
        // Narrow cooling joints stand proud of the older collapsed wall.
        // Keep the centre a saddle so the sub reads against open water.
        if x.abs() > 5. {
            for i in 0..2 {
                let phase = 3.29 * t + i as f32;
                let shoulder = Stratum {
                    x: x + 1.89 * phase.cos(),
                    z: z + 3.68 + phase.sin(),
                    rx: 1.17 + 0.44 * (phase * 1.93).sin(),
                    rz: 2.13 + 0.51 * phase.cos(),
                    top: h + 1.75 + 1.62 * (2.48 * phase).cos(),
                };
                basalt(m, shoulder, phase, 19, false);
            }
        }
    }
}

// The four main chimney mouths are fixed landmarks. Each tube is a
// porous mineral crust grown around a curved vent with smaller satellites.
const SMOKERS: [(f32, f32, f32, f32); 4] = [
    (9.6, -317., 0.39, 1.06),
    (11.83, -315.42, -1.58, 0.71),
    (8.68, -318.62, -2.56, 0.75),
    (10.82, -319.37, -0.83, 0.88),
];
fn pipe(m: &mut Mb, foot: Vec3, lip: Vec3, w: f32, phase: f32, main: bool) {
    let axis = |u: f32| {
        let bias = ray(phase) * 0.134 + ray(phase * 1.93 + u * 3.9) * 0.157;
        foot.lerp(lip, u) + w * bias * (u * PI).sin()
    };
    let section = |u: f32, a: f32| {
        let d = ray(a);
        let ring = 0.55 + 0.38 * (a * 4.).sin();
        let line = u * TAU * (4.31 + phase.sin()) + 0.81 * (2. * a + phase).cos();
        let crust = 0.094 * (line.sin() * 0.5 + 0.5).powi(4);
        let neck = 0.114 * smoothstep(0.037, 0., (u - 0.94).abs());
        let seam = 0.082 * (a * 4. + phase + u * 2.7).sin() + 0.047 * (a * 9. - u * 1.6).sin();
        let radius = 0.34 + 0.67 * (1. - u).powf(2.65) + neck + crust + seam;
        let ridges = 0.11 * (a * 3. + phase).sin() + 0.056 * (a * 6. + phase).cos();
        let p = axis(u) + w * (d * radius + Vec3::Y * ridges * u * u);
        let q = fbm3(p * 3.4, 3, 6817) - 0.5;
        let r = radius + 0.125 * q;
        let crust = crust + 0.18 * q + 0.04 * ring;
        (p + w * d * (r - radius), crust, q)
    };
    let (rows, n) = if main { (59, 54) } else { (24, 20) };
    rings(m, ROCK, rows, n, |_, u, a| {
        let (mut p, salt, grain) = section(u, a);
        if main && u == 0. {
            p.y = p.y.min(height(p.x, p.z) - 0.49);
        }
        let hue = mix3(
            hex(0x1d1827),
            hex(0x964432),
            saturate(0.37 + grain + 0.21 * u),
        );
        let sulfur = mix3(hex(0xe29042), hex(0xf4dcae), smoothstep(0.05, 0.26, grain));
        let rind = smoothstep(0.051, 0.129, salt + 0.074 * smoothstep(0.83, 0.99, u));
        (p, mix3(hue, sulfur, rind), 0.)
    });
    // Roll back into a dark central hole. The stained collar is bright
    // only where a thin, irregular section of mineral has broken away.
    rings(m, ORE, 9, n, |_, t, a| {
        let (rim, salt, _) = section(1., a);
        let r = 1. - 0.58 * smoothstep(0., 0.53, t) - 0.41 * smoothstep(0.85, 1., t);
        let mut p = lip + (rim - lip) * r;
        p.y += w * (0.039 * (t * TAU).sin() - 0.71 * smoothstep(0.42, 1., t));
        let warmth = smoothstep(0.07, 0.39, t) * smoothstep(0.94, 0.53, t);
        let c = mix3(hex(0xe47825), hex(0xffebae), warmth);
        let c = mix3(c, hex(0x371323), smoothstep(0.54, 0.96, t));
        let heat = saturate((0.04 + warmth * (0.77 + salt)) * if main { 1. } else { 0.49 });
        (p, c, heat)
    });
}
fn vents(m: &mut Mb) {
    for (j, (x, z, h, w)) in SMOKERS.into_iter().enumerate() {
        let p = ground(x, z) - Vec3::Y * 0.46;
        let top = v(x, h, z);
        let phase = 1.73 * j as f32 + 0.48;
        pipe(m, p, top, w, phase, true);
        for i in 0..6 {
            let a = phase + 2.42 * i as f32;
            let t = 0.09 + 0.112 * i as f32;
            let d = ray(a);
            let foot = p.lerp(top, t) + d * w * 0.29;
            let lip = p.lerp(top, t + 0.237 + 0.068 * (a * 2.).sin()) + d * w * (0.88 - 0.19 * t);
            pipe(m, foot, lip, w * (0.37 - 0.13 * t), a, false);
        }
    }
}

// One fracture is built as two heaved obsidian plates enclosing a narrow
// glowing mineral vein. Width, heat and height vary together. The outer
// rows disappear under the rippled sand even where the bed is sloping.
fn fault(m: &mut Mb, start: Vec3, end: Vec3, w: f32, seed: f32) {
    let d = (end - start).normalize();
    let cross = d.cross(Vec3::Y);
    let len = start.distance(end);
    let steps = (len * 13.).ceil() as u32;
    let point = |t: f32| {
        let x = seed + len * t;
        let broad = 0.68 * (0.89 * x).sin() + 0.24 * (1.81 * x).cos();
        let drift =
            0.14 * (4.28 * x + 1.91).sin() + 0.079 * (9.31 * x).sin() + 0.054 * (17.37 * x).cos();
        start.lerp(end, t) + cross * (broad + drift) * (PI * t).sin() * w
    };
    // Split the luminous centre from the banks at a shared edge. The
    // glass uses the rock shader and receives the same shadows as the bed.
    let cuts: [f32; 15] = [
        -0.43, -0.28, -0.187, -0.132, -0.095, -0.058, -0.025, 0., 0.025, 0.058, 0.095, 0.132,
        0.187, 0.28, 0.43,
    ];
    let relief = [
        -0.14, -0.047, 0.036, 0.073, 0.109, 0.051, 0.038, 0.027, 0.038, 0.051, 0.109, 0.073, 0.036,
        -0.047, -0.14,
    ];
    let rind = [
        0x483338, 0x63443a, 0x412839, 0x6a2832, 0x9e4238, 0x68222a, 0xd4491c, 0xffc25a,
    ];
    for (lo, hi, mat) in [(0, 5, ROCK), (5, 9, ORE), (9, 14, ROCK)] {
        let k = m.verts.len();
        let stride = hi - lo + 1;
        for j in 0..=steps as usize {
            let t = j as f32 / steps as f32;
            let p = point(t);
            let taper = smoothstep(0., 0.11, t)
                * smoothstep(1., 0.89, t)
                * smoothstep(0.04, 0.71, clear(p.x, p.z));
            let a = seed + t * len;
            let cooled = smoothstep(0.59, 1.13, (4.41 * a).sin() + 0.32 * (11.7 * a).cos());
            let strength = taper
                * (0.71 + 0.18 * (6.9 * a).cos() + 0.09 * (29.34 * a).sin())
                * (1. - 0.98 * cooled);
            for i in lo..=hi {
                let d = cuts[i];
                let side = d.signum();
                let crust = smoothstep(0.045, 0.15, d.abs());
                let slip = (a * 8.3 + side * 3.74).sin() + 0.53 * (a * 19.3 + side * 1.32).cos();
                let width = 0.12
                    + taper
                        * (0.59 + strength * 0.6 - 0.46 * cooled + crust * (0.16 * slip + 0.14));
                let q = p + cross * d * w * width;
                let chip = 0.78 * slip + 0.36 * (a * 18.5 + i as f32 * 1.35).sin();
                let y = lerp(
                    -0.16,
                    relief[i] * w * (1. + 0.32 * crust * chip) - 0.077 * cooled + 0.013,
                    taper,
                );
                let r = ground(q.x, q.z) + Vec3::Y * y;
                let heat = if mat == ORE {
                    smoothstep(0.061, 0., d.abs()) * strength
                } else {
                    0.
                };
                let col = mul3(hex(rind[i.min(14 - i)]), 0.96 + 0.21 * chip);
                m.v(r, Vec3::Y, col, mat, [0., 0., 0., heat]);
            }
        }
        for j in 0..=steps as usize {
            for i in 0..stride {
                let pos = |j: usize, i: usize| Vec3::from(m.verts[k + j * stride + i].pos);
                let along = pos((j + 1).min(steps as usize), i) - pos(j.saturating_sub(1), i);
                let across = pos(j, (i + 1).min(stride - 1)) - pos(j, i.saturating_sub(1));
                let normal = across.cross(along).try_normalize().unwrap_or(Vec3::Y);
                let b = k + j * stride + i;
                m.verts[b].nrm = normal.to_array();
                if i > 0 && j > 0 {
                    let last = b as u32;
                    let prev = (b - stride) as u32;
                    m.quad(prev - 1, prev, last, last - 1);
                }
            }
        }
    }
}
fn rifts(m: &mut Mb) {
    for (x, z, u, w, a) in [
        (-6.8, -299.2, -1.7, -302.8, 0.97),
        (-1.7, -302.8, 4.41, -302.13, 1.04),
        (-1.7, -302.8, -0.22, -305.67, 0.73),
        (1.86, -302.22, 4.89, -299.6, 0.48),
        (-9.66, -313.11, -3.73, -313.64, 0.84),
        (-3.73, -313.64, 4.23, -315.7, 1.13),
        (4.23, -315.7, 10.11, -317.04, 1.24),
        (-3.73, -313.64, -0.41, -319.16, 0.67),
        (10.03, -311.76, 10.72, -319.58, 1.04),
        (-12.06, -316.55, -12.56, -329.41, 0.81),
        (-14.63, -329.93, -10.67, -338.76, 0.86),
        (-4.86, -337.47, 4.63, -341.02, 1.2),
        (1.83, -338.55, 5.42, -337.78, 0.46),
        (-8.11, -288.63, -1.26, -294.98, 0.73),
    ] {
        fault(m, v(x, 0., z), v(u, 0., w), a, 1.934 * x);
    }
}

fn crystal(m: &mut Mb, p: Vec3, dir: Vec3, w: f32, seed: f32) {
    let q = Quat::from_rotation_arc(Vec3::Y, dir.normalize());
    let axes = [
        (-0.12, 0.89),
        (0.18, 1.),
        (0.72, 0.8),
        (0.81, 0.57),
        (1., 0.001),
    ];
    rings(m, ORE, 4, 6, |j, _, a| {
        let (h, r) = axes[j];
        let shift = if j == 2 { 0.094 * (a + seed).sin() } else { 0. };
        let v = p + dir * (h + shift) + q * ray(a) * w * r;
        let shade = 0.84 + 0.16 * (a * 2.7 + seed).cos();
        let c = mix3(hex(0x4f262b), hex(0xffb44d), saturate(h * shade + shift));
        (v, c, 0.35 * h.max(0.) * shade)
    });
}
fn scree(m: &mut Mb, seed: u64) {
    let mut rng = Rng::new(seed ^ 0xc35f12);
    let sharp = icosphere(0);
    let worn = icosphere(1);
    let palette = [
        0x191720, 0x363246, 0x453038, 0x672d24, 0x53363d, 0x8b5744, 0x231f2d,
    ];
    for i in 0..186 {
        let (x, z) = if i < 32 {
            let (x, z, _, w) = SMOKERS[i % 4];
            let d = ray(rng.range(0., TAU)) * w * rng.range(0.91, 1.86);
            (x + d.x, z + d.z)
        } else if i < 44 {
            (rng.range(-3.72, 3.13), rng.range(-303.11, -300.88))
        } else {
            (rng.range(-16., 18.), rng.range(-343., -283.))
        };
        if clear(x, z) < 0.43 {
            continue;
        }
        let p = ground(x, z);
        if i < 32 || i % 4 == 1 {
            let scale = rng.range(0.21, 0.55);
            for j in 0..8 {
                let d = ray(j as f32 * 2.41 + rng.sym() * 0.19);
                let h = scale * rng.range(0.42, 1.24);
                let dir = (Vec3::Y + d * rng.range(0.08, 0.95)) * h;
                let root = p + d * scale * rng.range(0.06, 0.38);
                let p = ground(root.x, root.z);
                crystal(m, p, dir, h * rng.range(0.18, 0.31), rng.sym() * PI);
            }
        }
        for j in 0..16 {
            let d = ray(rng.range(0., TAU)) * rng.range(0.04, 1.43);
            let x = x + d.x;
            let z = z + d.z;
            if clear(x, z) < 0.28 {
                continue;
            }
            let p = ground(x, z);
            let r = if j == 0 {
                rng.range(0.14, 0.46)
            } else {
                rng.range(0.024, 0.147)
            };
            let rot =
                Quat::from_rotation_y(rng.range(0., TAU)) * Quat::from_rotation_z(rng.sym() * 0.37);
            let scale = v(r, r * rng.range(0.31, 0.72), r * rng.range(0.51, 1.64));
            let hue = hex(palette[rng.below(palette.len())]);
            let start = m.verts.len() as u32;
            let (verts, idx) = if j == 0 { &worn } else { &sharp };
            for &q in verts {
                let pt = p + rot * (q * scale) * rng.range(0.71, 1.14);
                let c = mul3(hue, 0.87 + 0.26 * q.y + 0.19 * rng.sym());
                m.v(pt, rot * (q / scale).normalize(), c, ROCK, [0.; 4]);
            }
            for &[a, b, c] in idx {
                m.tri(start + a, start + b, start + c);
            }
        }
    }
}
pub(super) fn build(m: &mut Mb, seed: u64) {
    ridges(m);
    vents(m);
    rifts(m);
    scree(m, seed);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ember_faults_and_vents_clear_the_swims_and_pads() {
        for i in -17..=19 {
            let x = i as f32;
            assert_eq!(height(x, -265.), lagoon_height(x, -265.));
            assert!((height(x, -265.001) - height(x, -265.)).abs() < 0.01);
        }
        for i in -44..=44 {
            for j in -1344..=-1215 {
                let (x, z) = (i as f32 * 0.25, j as f32 * 0.25);
                if lantern(x, z) <= 0. {
                    assert_eq!(height(x, z), -5.2);
                }
                if crab(x, z) <= 0. {
                    assert_eq!(height(x, z), -5.05);
                }
                if sub(x, z) <= 0. {
                    assert_eq!(height(x, z), -5.75);
                }
            }
        }
        let mut m = Mb {
            verts: Vec::new(),
            idx: Vec::new(),
        };
        build(&mut m, 7);
        eprintln!(
            "Ember {} vertices, {} triangles",
            m.verts.len(),
            m.idx.len() / 3
        );
        assert!(m.idx.len() / 3 < 540_000);
        assert!(m.idx.iter().all(|&i| (i as usize) < m.verts.len()));
        for w in &m.verts {
            let p = Vec3::from(w.pos);
            assert!(p.is_finite() && p.y < crate::scene::SURFACE_Y);
            assert!(Vec3::from(w.nrm).is_normalized());
            if w.col[3] == ORE {
                assert!((0. ..=1.).contains(&w.sway[3]));
            }
            if p.y >= -2. {
                assert!(p.z < -322. || p.x.abs() > 3., "passage {p:?}");
                assert!(
                    p.z > -305. || p.z < -345. || (p.x + 12.5).abs() > 2.,
                    "west swim {p:?}"
                );
            }
        }
        for (x, z, y, _) in SMOKERS {
            let p = v(x, y, z);
            assert!(m.verts.iter().any(|a| a.col[3] == ORE
                && a.sway[3] > 0.43
                && Vec3::from(a.pos).distance(p) < 0.46));
        }
    }
}
