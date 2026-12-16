//! The Lantern Forest occupies a drowned basalt terrace. The channel,
//! scour around the rocks and level ground under animals all use this bed.
use super::*;
use glam::vec3 as v;

const OCHRE: f32 = 17.;
const POLYP: f32 = 15.;
type Dye = [f32; 3];

pub(super) fn height(x: f32, z: f32) -> f32 {
    if z >= -78. {
        return court_height(x, z);
    }
    // Two currents cross the sill. The diversion around the vault leaves
    // ripples whose crests split, then rejoin on the lee side of the piers.
    let current = fbm2(0.086 * x, 0.083 * z, 4, 409) - 0.5;
    let sand = fbm2(0.41 * x + 0.08 * z, 0.31 * z, 3, 913) - 0.5;
    let bend = x + 2.3 * current + (z * 0.25 + 0.26).sin() * 1.4;
    let east = smoothstep(5.4, 0.42, bend.abs());
    let west = smoothstep(4.9, 0.77, (x + 11.63 + current * 2.1).abs());
    let apron = ((x.abs() - 5.8).powi(2) + 0.68 * (z + 114.).powi(2)).sqrt();
    let eddy = smoothstep(6.5, 1.9, apron);
    let phase = 5.25 * z
        + 0.84 * x
        + 3.2 * current
        + 1.6 * sand
        + 1.65 * (0.51 * x + 0.17 * z).sin()
        + eddy * 2.6 * (z + 114.) / (apron + 0.48);
    let fork = (0.72 * x - 0.43 * z + 4.5 * current).cos();
    let lip = lerp(
        phase.sin(),
        (phase + 1.48 * fork.sin() + 1.7).sin(),
        smoothstep(-0.33, 0.51, fork),
    );
    let ripple = (0.038 + 0.027 * east) * (lip + 0.23 * (2. * phase).cos());
    let ledge = 2.84 * smoothstep(15., 28., x.abs()) + 4.68 * smoothstep(131., 153., -z);
    let quay =
        smoothstep(120., 124., -z) * smoothstep(133., 129., -z) * smoothstep(12., 8., x.abs());
    let ring = smoothstep(2.05, 0.2, ((x + 4.).hypot(z + 108.) - 1.86).abs());
    let shoal = -5.21 + ledge - 0.56 * east - 0.41 * west
        + current * 1.27
        + sand * 0.31
        + 0.19 * (0.66 * bend + 0.57 * z + 3.25 * current).sin()
        + ripple
        - 0.28 * ring
        - 0.47 * smoothstep(1.94, 0.06, (apron - 2.42).abs());
    let shoal = lerp(shoal, -5.58 + 0.45 * current + 0.55 * ripple, 0.83 * quay);
    // A full triangle of margin beyond the claws also keeps interpolation
    // between irregular floor samples completely level under Moss.
    let terrace = (x - 3.).abs().max((z + 106.).abs());
    let local = lerp(-4.94, shoal, smoothstep(3.28, 4.9, terrace));
    if z <= -96. {
        local
    } else {
        lerp(court_height(x, z), local, smoothstep(78., 96., -z))
    }
}

fn bed(x: f32, z: f32) -> Vec3 {
    v(x, height(x, z), z)
}
fn radial(a: f32) -> Vec3 {
    v(a.sin(), 0., a.cos())
}
fn up(x: f32, z: f32) -> Vec3 {
    let dx = height(x - 0.065, z) - height(x + 0.065, z);
    let dz = height(x, z - 0.065) - height(x, z + 0.065);
    v(dx, 0.13, dz).normalize()
}

// Quartz veins, faults and patches of ochre share a world-space field.
// The joints continue over neighbouring faces and break the silhouettes.
fn fracture(p: Vec3, seed: u32) -> (f32, Dye) {
    let coarse = fbm3(p * 0.63, 3, seed) - 0.5;
    let grain = fbm3(p * 3.4, 3, seed + 17) - 0.5;
    let seam = (p.y * 3.4 + p.x * 0.54 - p.z * 0.36 + 1.3 * coarse)
        .sin()
        .abs();
    let cleft = (p.x * 1.72 + p.z * 0.87 + p.y * 0.32 + 3.2 * coarse)
        .sin()
        .abs();
    let split = smoothstep(0.24, 0.025, seam) + 0.74 * smoothstep(0.18, 0.012, cleft);
    let quartz = smoothstep(0.14, 0.016, (seam - 0.38 - grain * 0.5).abs());
    let copper = smoothstep(0.04, 0.28, coarse + 0.61 * grain);
    let stone = mix3(hex(0x272533), hex(0x928574), saturate(0.45 + grain * 1.7));
    let stone = mix3(stone, hex(0xb26835), copper * 0.72);
    let stone = mix3(stone, hex(0xb7b690), quartz * 0.46);
    (
        0.4 * coarse + 0.132 * grain - 0.105 * split + 0.02 * quartz,
        mul3(stone, (1. - 0.4 * split).max(0.3)),
    )
}

fn peak(y: f32) -> f32 {
    if y > 4.5 {
        4.5 + 1.94 * ((y - 4.5) / 1.94).tanh()
    } else {
        y
    }
}

fn face_dye(p: Vec3, n: Vec3, dye: Dye) -> Dye {
    let slope = smoothstep(0.08, 0.85, n.y);
    let turf = smoothstep(0.42, 0.73, fbm2(0.7 * p.x, 0.72 * p.z, 2, 511));
    mul3(
        mix3(dye, hex(0x718137), turf * slope * 0.8),
        0.57 + 0.68 * slope,
    )
}

// Conchoidal blocks with differentially worn corners. Keep exposed faults
// on the facing side of a cliff while sinking the other side into the bank.
fn outcrop(m: &mut Mb, center: Vec3, r: Vec3, yaw: f32, level: u32) {
    let (unit, faces) = icosphere(level);
    let frame = Quat::from_rotation_y(yaw);
    let tilt = 0.126 * (1.35 * center.z + 0.41 * center.x).sin();
    let mut dyes = Vec::with_capacity(unit.len());
    let points: Vec<_> = unit
        .into_iter()
        .map(|d| {
            let a = d.abs();
            let plane = 1. / (a.x.powi(4) + a.y.powi(4) + a.z.powi(4)).sqrt().sqrt();
            let skew = v(tilt * d.y, -0.084 * d.x, 0.073 * d.y);
            let local = (d * plane + skew) * r;
            let (wear, dye) = fracture(center + frame * local, 774);
            let mut p = center + frame * (local * (1. + wear * 0.69));
            p.y = peak(p.y);
            dyes.push(dye);
            p
        })
        .collect();
    let start = m.verts.len() as u32;
    let normals = smooth_normals(&points, &faces, center);
    for ((p, n), dye) in points.into_iter().zip(normals).zip(dyes) {
        m.v(p, n, face_dye(p, n, dye), ROCK, [0.; 4]);
    }
    for [a, b, c] in faces {
        m.tri(start + a, start + b, start + c);
    }
}

// The vault is one continuous ring of stone swept from below the sand on
// one side to below the sand on the other. Its two faces and soffit have
// different erosion, with the softer beds scalloped by the current.
fn vault(m: &mut Mb) {
    const COURSES: usize = 258;
    const RING: usize = 152;
    let first = m.verts.len();
    for j in 0..=COURSES {
        let a = (j as f32 / COURSES as f32 - 0.5) * 3.68;
        let (s, c) = a.sin_cos();
        let center = v(
            5.91 * s + 0.31 * (a * 3.).cos(),
            -4.78 + 9.03 * c + 0.39 * (a * 4.8).sin(),
            -114.23 + 0.46 * (a * 3.32).sin(),
        );
        let out = v(
            9.03 * s - 1.87 * (a * 4.8).cos(),
            5.91 * c - 0.93 * (a * 3.).sin(),
            0.,
        )
        .normalize();
        let wide = 1.61 + 0.54 * s * s + 0.15 * (8.3 * a).sin();
        let deep = 1.95 + 0.44 * (3.8 * a + 0.5).cos() + 0.11 * (11.2 * a).cos();
        for i in 0..RING {
            let b = i as f32 * TAU / RING as f32;
            let (z, r) = b.sin_cos();
            let edge = out * wide * r + Vec3::Z * z * deep;
            let surface = center + edge;
            let (wear, dye) = fracture(surface, 774);
            let overhang =
                (b * 3. + a * 6.3 + 0.6).cos() * 0.085 + (b * 6. - a * 7.8).sin() * 0.049;
            let mut p = center + edge * (1. + overhang + wear * 0.94);
            // Keep the underside of the vault high enough for a diver at the
            // top of the passage, including the volume of the near plane.
            if p.x < -8.0 {
                p.x = -8.0 - 0.58 * ((-8.0 - p.x) / 0.58).tanh();
            }
            let opening = smoothstep(4.12, 2.62, p.x.abs()) * smoothstep(-1.8, 0.4, p.y);
            let roof = 2.32 + 0.15 * (1.85 * p.x + 0.64 * p.z).sin();
            p.y = peak(lerp(p.y, p.y.max(roof), opening));
            m.v(p, edge.normalize(), dye, ROCK, [0.; 4]);
        }
    }
    let slot = |j: usize, i: usize| first + j * RING + i % RING;
    let pos = |m: &Mb, j: usize, i: usize| Vec3::from(m.verts[slot(j, i)].pos);
    for j in 0..=COURSES {
        for i in 0..RING {
            let k = slot(j, i);
            let tangent = pos(m, j, i + 1) - pos(m, j, i + RING - 1);
            let through = pos(m, (j + 1).min(COURSES), i) - pos(m, j.saturating_sub(1), i);
            let outward = Vec3::from(m.verts[k].nrm);
            let mut n = tangent.cross(through).try_normalize().unwrap_or(outward);
            if n.dot(outward) < 0. {
                n = -n;
            }
            let vertex = &mut m.verts[k];
            let col = face_dye(
                Vec3::from(vertex.pos),
                n,
                [vertex.col[0], vertex.col[1], vertex.col[2]],
            );
            vertex.col[..3].copy_from_slice(&col);
            vertex.nrm = n.to_array();
            if j > 0 {
                m.quad(
                    slot(j - 1, i) as u32,
                    slot(j - 1, i + 1) as u32,
                    slot(j, i + 1) as u32,
                    k as u32,
                );
            }
        }
    }
}

fn rim(m: &mut Mb, rng: &mut Rng) {
    // The continuous sea wall turns well beyond the stern; low shoulder
    // rocks in front of it preserve a second, nearer scale for parallax.
    for i in 0..36 {
        let (x, z, forward) = if i < 26 {
            let side = if i < 13 { -1. } else { 1. };
            let x = if side < 0. { -22.2 } else { 23.96 };
            (
                x + rng.sym() * 0.55,
                -82.2 - (i % 13) as f32 * 4.3 + rng.sym() * 0.71,
                Vec3::X * -side,
            )
        } else {
            (
                // The outer banks peel apart here, leaving a wide blue-water
                // channel. Keep the random sequence of the original ledges.
                if i < 31 { -23.6 } else { 25.3 },
                -138.6 - ((i-26)%5) as f32 * 3.2 + rng.sym() * 0.84,
                Vec3::Z,
            )
        };
        let h = rng.range(4.8, 10.9);
        let r = rng.range(3.48, 4.42);
        let p = bed(x, z) - Vec3::Y * rng.range(0.35, 1.58);
        outcrop(m, p, v(r, h, r * 0.93), rng.sym() * 0.23, 4);
        for j in 0..3 {
            let side = forward.cross(Vec3::Y);
            let q = p + forward * rng.range(2.1, 4.3) + side * (j as f32 - 1.) * 1.91;
            let scale = rng.range(1.12, 2.17);
            let h = rng.range(1.7, h * 0.81);
            outcrop(
                m,
                bed(q.x, q.z),
                v(scale, h, scale * 0.81),
                rng.sym() * 0.64,
                3,
            );
        }
    }
}

fn islands(m: &mut Mb, rng: &mut Rng) {
    // Radius is the footprint of the whole stack. Two isolated flanking
    // stacks cup the cave and blur the edge where it meets the sand.
    for (x, z, width, h) in [
        (-5.8, -88., 2., 2.93),
        (7., -89., 2.3, 2.61),
        (14., -95., 2.8, 4.8),
        (-7.5, -93., 1.4, 1.47),
        (9.4, -101., 2.1, 2.52),
        (-8.5, -102., 0.93, 1.52),
        (13., -110., 2.6, 3.14),
        (-6.4, -119.5, 1.8, 2.61),
        (10.2, -119.5, 1.8, 2.86),
        (15., -128., 2.6, 4.76),
        (-6.46, -114., 1.73, 4.73),
        (6.95, -114.4, 2.22, 5.38),
        (-6.7, -133.3, 1.71, 2.97),
        (5.3, -134., 2.15, 3.3),
    ] {
        let k = m.verts.len();
        let r = width * 0.62;
        outcrop(m, bed(x, z), v(r, h, r * 0.77), rng.sym(), 4);
        let offset = rng.range(0., TAU);
        for j in 0..7 {
            let dir = radial(offset + j as f32 * TAU / 7.);
            let size = rng.range(0.19, 0.42);
            let q = bed(x, z) + dir * (width * (1. - size) * 0.86);
            let r = width * size;
            outcrop(
                m,
                bed(q.x, q.z),
                v(r, h * size * rng.range(0.65, 1.57), r * 0.84),
                rng.sym(),
                3,
            );
        }
        // Avoid a lip over the throughway on a steep outward-leaning chip.
        for vertex in &mut m.verts[k..] {
            let dx = vertex.pos[0] - x;
            let dz = vertex.pos[2] - z;
            let d = dx.hypot(dz);
            if d > width * 0.78 {
                let radius = width * (0.78 + 0.22 * ((d / width - 0.78) / 0.22).tanh());
                vertex.pos[0] = x + dx * radius / d;
                vertex.pos[2] = z + dz * radius / d;
            }
        }
    }
}

// Gravel carried in arcs by the undertow. In section individual fragments
// have a polished cap above a deep, dark, buried edge.
fn gravel(m: &mut Mb, rng: &mut Rng) {
    let templates = [icosphere(0), icosphere(1)];
    let minerals = [
        0xb59259, 0xd1bd8e, 0x395052, 0xab603c, 0x58523d, 0x9c9c69, 0x626271,
    ];
    for _ in 0..396 {
        let x0 = rng.range(-17., 18.8);
        let z0 = rng.range(-134.6, -80.9);
        let turn = rng.range(-0.78, 0.78);
        let grain = rng.range(0.061, 0.238);
        for j in 0..11 {
            let u = rng.sym() * 1.83;
            let x = x0 + u;
            let z = z0 + u * turn + 0.33 * u * u + rng.sym() * 0.33;
            if ((-7.1..6.3).contains(&x) && (-111.3..-103.).contains(&z))
                || ((-9.0..11.).contains(&x) && (-130.0..-122.).contains(&z))
                || (x + 5.).hypot(z + 99.4) < 0.88
            {
                continue;
            }
            let main = j == 0;
            let s = grain * if main { 1.4 } else { rng.range(0.13, 0.67) };
            let r = v(s, s * rng.range(0.3, 0.76), s * rng.range(0.36, 0.91));
            let p = bed(x, z) - Vec3::Y * s * 0.041;
            let q = Quat::from_rotation_arc(Vec3::Y, up(x, z))
                * Quat::from_rotation_y(turn + rng.sym());
            let (verts, tris) = &templates[usize::from(main)];
            let dye = hex(minerals[rng.below(minerals.len())]);
            let k = m.verts.len() as u32;
            for &d in verts {
                let n = q * (d / r).normalize();
                let a = p + q * (d * r * rng.range(0.86, 1.14));
                m.v(a, n, mul3(dye, 0.63 + 0.45 * d.y), OCHRE, [0.; 4]);
            }
            for &[a, b, c] in tris {
                m.tri(k + a, k + b, k + c);
            }
        }
    }
}

// A single continuous skin runs from the central disc to five independently
// curved arms. Each ring follows the actual sand, including curled-up tips.
fn ochre_star(m: &mut Mb, x: f32, z: f32, size: f32, turn: f32, dye: u32) {
    const N: usize = 160;
    let rows = [
        0.014, 0.12, 0.23, 0.35, 0.48, 0.61, 0.73, 0.83, 0.90, 0.957, 0.995, 1.,
    ];
    let start = m.verts.len();
    let base = hex(dye);
    for (j, &t) in rows.iter().enumerate() {
        for i in 0..N {
            let arm = (i / 32) as f32;
            let u = (i % 32) as f32 / 16. - 1.;
            let angle = PI * 0.2 * u * (0.4 + 0.6 * u.abs());
            let crest = (0.5 + 0.5 * (angle * 5.).cos()).powf(1.3);
            let radius = 0.218 + 0.78 / (1. + 12. * (1. - crest)).powf(0.95);
            let yaw = turn
                + arm * TAU / 5.
                + angle
                + 0.139 * (arm * 1.74 + turn).sin() * (t * radius).powi(2);
            let length = (1. + 0.092 * (2.78 * arm + turn).sin() * crest) * t * radius;
            let p = radial(yaw) * size * length;
            let relief = 0.19 * (1. - t * t).sqrt() * (1. - 0.28 * t)
                + 0.022 * crest
                + 0.019 * (33. * angle).cos() * t * (1. - t);
            let salt =
                0.46 + 0.28 * (58. * angle + 19. * t).sin() + 0.12 * (75. * t + 3.7 * arm).cos();
            let center = bed(x + p.x, z + p.z);
            let y = size * (relief + 0.024 * salt - 0.064 * smoothstep(0.94, 1., t));
            let point = center + Vec3::Y * y;
            let n = up(point.x, point.z);
            let col = mix3(base, hex(0xffdf96), smoothstep(0.59, 0.91, salt) * 0.53);
            m.v(
                point,
                n,
                mul3(col, 0.64 + 0.48 * crest + 0.14 * salt),
                OCHRE,
                [0.; 4],
            );
            if j > 0 {
                let k = (start + (j - 1) * N) as u32;
                let a = k + i as u32;
                let b = k + ((i + 1) % N) as u32;
                m.quad(a, a + N as u32, b + N as u32, b);
            }
        }
    }
    let cap = m.v(
        bed(x, z) + Vec3::Y * size * 0.222,
        Vec3::Y,
        base,
        OCHRE,
        [0.; 4],
    );
    for i in 0..N {
        m.tri(cap, (start + i) as u32, (start + (i + 1) % N) as u32);
    }
    let (unit, faces) = icosphere(0);
    for j in 1..rows.len() {
        for i in 0..N {
            let p = |j: usize, i: usize| Vec3::from(m.verts[start + j * N + i % N].pos);
            let along = p((j + 1).min(rows.len() - 1), i) - p(j - 1, i);
            let across = p(j, i + 1) - p(j, i + N - 1);
            let n = along.cross(across).try_normalize().unwrap_or(Vec3::Y);
            let point = p(j, i);
            m.verts[start + j * N + i].nrm = n.to_array();
            if j > 8 || !matches!(i % 32, 12 | 16 | 20) {
                continue;
            }
            let r = size * (0.032 - 0.015 * rows[j]);
            let k = m.verts.len() as u32;
            let glow = if i % 32 == 16 { 0.83 } else { 0.2 };
            for &d in &unit {
                m.v(point + d * r, d, hex(0xffc772), POLYP, [0., 0., 0., glow]);
            }
            for &[a, b, c] in &faces {
                m.tri(k + a, k + b, k + c);
            }
        }
    }
}

// A fleshy crown with two curling rings of tentacles. The base is anchored
// to the rock while the tips flex and catch the honey-coloured glow.
fn anemone(m: &mut Mb, rng: &mut Rng, root: Vec3, n: Vec3, r: f32) {
    let q = Quat::from_rotation_arc(Vec3::Y, n);
    let phase = rng.range(0., TAU);
    let pigment = hex([0xff753d, 0xffbf64, 0xfda193, 0xf2e1a0][rng.below(4)]);
    let foot = root - n * 0.17 * r;
    let k = m.verts.len() as u32;
    for (j, (radius, h, shade)) in [
        (0.75, 0., 0x551437),
        (0.65, 0.37, 0xb32d25),
        (0.82, 0.62, 0xef6729),
        (0.69, 0.77, 0xe89d59),
        (0.25, 0.76, 0x8f311c),
        (0.002, 0.66, 0x410e22),
    ]
    .into_iter()
    .enumerate()
    {
        for i in 0..24 {
            let a = i as f32 * TAU / 24.;
            let d = radial(a);
            let w = radius * (1. + 0.062 * (7. * a + phase).sin());
            let normal = if j > 2 { Vec3::Y } else { d };
            m.v(
                foot + q * (d * w + Vec3::Y * h) * r,
                q * normal,
                hex(shade),
                POLYP,
                [0.; 4],
            );
            if j > 0 {
                let b = k + (j as u32 - 1) * 24;
                let c = b + (i + 1) % 24;
                m.quad(b + i, c, c + 24, b + i + 24);
            }
        }
    }
    for i in 0..33 {
        let inner = i >= 20;
        let a = if inner {
            (i as f32 - 19.7) * TAU / 13.
        } else {
            i as f32 * TAU / 20.
        };
        let d = radial(a + phase);
        let v = d.cross(Vec3::Y);
        let h = rng.range(0.66, 1.31);
        let curl = rng.range(-0.4, 0.4);
        let spread = if inner { 0.32 } else { 0.67 };
        let mut path = [Vec3::ZERO; 8];
        for (j, p) in path.iter_mut().enumerate() {
            let t = j as f32 / 7.;
            let reach = spread * (1. + 0.8 * t + 0.26 * (PI * t).sin());
            let delta =
                d * reach + v * curl * t * t + Vec3::Y * (0.61 + h * t * (1. - 0.34 * spread * t));
            *p = foot + q * delta * r;
        }
        let radii = [0.11, 0.102, 0.096, 0.083, 0.068, 0.059, 0.068, 0.031].map(|w| r * w);
        tube(
            m,
            &path,
            &radii,
            7,
            &|t| mix3(hex(0xb23d27), pigment, 0.27 + 0.73 * t),
            POLYP,
            &|t| [r * 0.14 * t * t, phase + 0.41 * a, 1.25 + 0.09 * h, t * t],
            true,
        );
    }
}

fn pools(m: &mut Mb, rng: &mut Rng, arch: std::ops::Range<usize>) {
    for (j, (x, z, r)) in [
        (-5., -99.4, 0.675),
        (-5.89, -98.87, 0.37),
        (-4., -100.53, 0.43),
        (4.6, -99.4, 0.56),
        (2.6, -101.6, 0.44),
        (-3.7, -93.7, 0.52),
        (-7.67, -107.1, 0.61),
        (7.14, -106.28, 0.55),
        (2.95, -113.4, 0.58),
        (-1.51, -116.18, 0.51),
        (-8.91, -118.2, 0.32),
        (7.62, -120.86, 0.42),
        (0.3, -121.1, 0.48),
        (-3.2, -131.9, 0.58),
        (3.5, -132.46, 0.48),
    ]
    .into_iter()
    .enumerate()
    {
        let tone = [0xe75916, 0xd44519, 0x962755, 0xf89024][j % 4];
        ochre_star(m, x, z, r, rng.range(0., TAU), tone);
    }
    // Anemones grow just above the gravel around the small bars.
    for (x, z, r) in [
        (-5.98, -100.07, 0.29),
        (-4.82, -100.78, 0.24),
        (-3.96, -99.42, 0.18),
        (5.35, -99.92, 0.32),
        (6.5, -104.33, 0.26),
        (-2.68, -92.26, 0.35),
        (-7.65, -108.75, 0.23),
        (2.62, -114.37, 0.25),
        (-3.25, -116.51, 0.26),
        (-2.23, -121.51, 0.27),
        (6.47, -120.84, 0.23),
        (-8.17, -132.44, 0.4),
    ] {
        for i in 0..2 {
            let x = x + i as f32 * r * 1.35;
            let z = z + i as f32 * r * 0.55;
            anemone(m, rng, bed(x, z), up(x, z), r * (1. - 0.37 * i as f32));
        }
    }
    // Pick exposed parts of the actual cave surface. Colonies on both
    // faces and the inner walls continue round the lip on the return swim.
    for side in [-1., 1.] {
        for j in 0..17 {
            let a = if j % 3 == 0 { -1. } else { 1. };
            let target = v(
                side * rng.range(3.34, 6.89),
                rng.range(-3.6, 3.42),
                -114. + a * 2.78,
            );
            let best = m.verts[arch.clone()]
                .iter()
                .step_by(3)
                .filter(|p| p.pos[0].abs() > 3.26 && p.nrm[2] * a > 0.15)
                .min_by(|u, v| {
                    Vec3::from(u.pos)
                        .distance_squared(target)
                        .total_cmp(&Vec3::from(v.pos).distance_squared(target))
                })
                .unwrap();
            let p = Vec3::from(best.pos);
            let n = Vec3::from(best.nrm);
            let size = rng.range(0.109, 0.245);
            anemone(m, rng, p, n, size);
        }
    }
}

// The old headland continues into two ridges at different angles. A tall
// stack on the west side leans into the crown. The east ridge has sheared
// into shorter beds. Both trail off into the sand on either side of the
// arch so that the wall also reads as one formation from behind the tug.
fn headland(m: &mut Mb, rng: &mut Rng) {
    let start = m.verts.len();
    for (i, (x, z, y, r, turn, roll)) in [
        (-7.05, -114.91, 7.86, v(1.92, 1., 2.54), -0.27, -0.14),
        (-6.55, -112.86, 5.44, v(1.5, 1., 1.56), -0.41, 0.09),
        (-7.71, -112.28, 3.38, v(1.63, 1., 1.93), 0.26, 0.13),
        (-6.82, -116.71, 4.26, v(1.83, 1., 1.89), 0.19, -0.13),
        (7.63, -114.92, 6.12, v(2.43, 1., 2.56), -0.29, 0.12),
        (9.18, -113.47, 4.62, v(1.74, 1., 2.3), 0.81, 0.23),
        (10.88, -112.36, 2.79, v(2.44, 1., 1.45), -0.43, 0.21),
        (8.07, -117.18, 3.62, v(2.24, 1., 1.58), -0.41, 0.18),
        (7.94, -111.93, 2.54, v(1.91, 1., 1.29), -0.59, -0.07),
        // Broken pieces of the sloping roof project out of the arch.
        (-5.58, -114.5, 2.34, v(2.26, 1.57, 1.81), 0.52, 0.51),
        (-3.23, -114.98, 4.45, v(2.15, 1.31, 1.69), 0.29, 0.36),
        (4.53, -114.7, 2.67, v(2.38, 1.55, 1.52), -0.32, -0.26),
        // Fallen ledges at the waterline become tide pools.
        (-4.95, -111.96, 1.45, v(1.58, 1., 1.51), 0.56, 0.18),
        (-3.74, -111.8, 0.81, v(1.04, 1., 0.86), 0.33, -0.25),
        (5.42, -112.7, 2.54, v(1.69, 1., 1.5), -0.52, 0.26),
        (4.82, -111.37, 1.34, v(1.89, 1., 1.05), 0.21, -0.22),
        (6.84, -111.6, 1.05, v(1.41, 1., 1.56), -0.36, 0.15),
        (4.66, -116.31, 1.68, v(1.76, 1., 1.34), 0.54, 0.14),
        (-4.32, -116.92, 1.11, v(1.24, 1., 1.75), -0.18, 0.36),
    ]
    .into_iter()
    .enumerate()
    {
        let roof = (9..12).contains(&i);
        let p = if roof {
            v(x, y, z)
        } else {
            bed(x, z) - Vec3::Y * 0.14
        };
        let axes = if roof { r } else { v(r.x, y, r.z) };
        let k = m.verts.len();
        outcrop(m, p, axes, turn, if i < 16 { 4 } else { 3 });
        let q = Quat::from_rotation_z(roll);
        for a in &mut m.verts[k..] {
            a.pos = (p + q * (Vec3::from(a.pos) - p)).to_array();
            a.nrm = (q * Vec3::from(a.nrm)).to_array();
        }
        if !roof {
            for j in 0..4 {
                let a = j as f32 * 1.49 + rng.sym() * 0.31;
                let toe = bed(x + r.x * a.cos(), z + r.z * a.sin());
                let scale = rng.range(0.33, 0.65);
                outcrop(
                    m,
                    toe,
                    v(scale, scale * rng.range(0.47, 1.47), scale * 1.12),
                    a,
                    2,
                );
            }
        }
        // Keep the original throat clear, including the west drift lane
        // and both approach views. Round the rock away from the opening.
        for a in &mut m.verts[k..] {
            let mut p = Vec3::from(a.pos);
            let margin = 2.97 + 0.41 * smoothstep(-4.1, -3., p.y);
            if p.x.abs() < margin + 0.48 && p.y < 3.71 {
                let d = margin + 0.48 - p.x.abs();
                let inner = p.x.signum() * (margin + 0.48 - 0.48 * (d / 0.48).tanh());
                p.x = lerp(p.x, inner, smoothstep(3.71, 2.51, p.y));
            }
            if p.x < -8.0 {
                p.x = -8. - 0.58 * ((-8. - p.x) / 0.58).tanh();
            }
            let shore =
                -111.82 + 0.18 * (p.x * 1.6 + p.y * 2.3).sin() + 0.11 * (p.x * 4.1 - p.y).cos();
            if p.z > shore {
                p.z = shore + 0.57 * ((p.z - shore) / 0.57).tanh();
            }
            p.y = peak(p.y);
            a.pos = p.to_array();
        }
    }
    let end = m.verts.len();
    // Find the upward or outward surface closest to a point in the water.
    // This keeps both large crowns and the shell beds attached to the
    // exposed hull of the rock, including on the sloping front ledges.
    let surface = |m: &Mb, target: Vec3| {
        let best = m.verts[start..end]
            .iter()
            .filter(|a| a.nrm[1] > -0.06 && a.pos[0].abs() > 3.38)
            .min_by(|a, b| {
                Vec3::from(a.pos)
                    .distance_squared(target)
                    .total_cmp(&Vec3::from(b.pos).distance_squared(target))
            })
            .unwrap();
        (Vec3::from(best.pos), Vec3::from(best.nrm))
    };
    for (x, y, z, r) in [
        (-7.8, 0.31, -109.8, 0.34),
        (-6.11, 1.92, -110.31, 0.32),
        (-4.2, -3.02, -110.25, 0.265),
        (-5.77, -2.99, -111.03, 0.38),
        (4.3, -3.42, -110.12, 0.36),
        (5.24, -1.88, -109.91, 0.31),
        (7.04, -2.73, -110.28, 0.44),
        (8.15, 0.34, -110.83, 0.39),
        (10.22, -1.77, -109.86, 0.34),
        (5.38, -2.62, -119.16, 0.31),
        (-5.8, -2.9, -118.94, 0.26),
    ] {
        for j in 0..2 {
            let anchor = v(x + j as f32 * 0.46, y, z);
            let (p, n) = surface(m, anchor);
            let axis = (n * 0.65 + Vec3::Y * 0.58).normalize();
            anemone(m, rng, p, axis, r * (1. - 0.31 * j as f32));
        }
        let (p, _) = surface(m, v(x, y, z));
        for j in 0..14 {
            let offset = v(rng.sym() * 0.48, 0.34 + rng.sym() * 0.14, rng.sym() * 0.42);
            let (point, n) = surface(m, p + offset);
            let size = rng.range(0.038, 0.108);
            let q = Quat::from_rotation_arc(Vec3::Y, n) * Quat::from_rotation_y(rng.sym() * 1.3);
            let hue = [0x3c393f, 0x6d4c43, 0x46415a, 0x907664][j % 4];
            landmarks::Model { mb: m, mat: OCHRE }.oval(
                point + n * size * 0.24,
                v(size * 0.47, size * 0.62, size * 1.27),
                q,
                hue,
                1,
            );
        }
    }
    for (x, z, r, hue) in [
        (3.22, -110.15, 0.56, 0xea741e),
        (4.26, -110.37, 0.42, 0xa93358),
        (6.7, -110.26, 0.49, 0xfba540),
        (-2.71, -111.32, 0.43, 0xf26520),
    ] {
        ochre_star(m, x, z, r, rng.range(0., TAU), hue);
    }
}

pub(super) fn build(m: &mut Mb, seed: u64) {
    let mut rng = Rng::new(seed ^ 0x4a7102);
    let first = m.verts.len();
    vault(m);
    let arch = first..m.verts.len();
    rim(m, &mut rng);
    islands(m, &mut rng);
    gravel(m, &mut rng);
    pools(m, &mut rng, arch);
    headland(m, &mut rng);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forest_basalt_respects_the_tunnel_sill_and_resident() {
        for i in -17..=19 {
            let x = i as f32;
            assert_eq!(height(x, -78.), court_height(x, -78.));
            assert!((height(x, -78.001) - court_height(x, -78.)).abs() < 0.01);
        }
        for i in 0..=60 {
            for j in 0..=60 {
                assert_eq!(height(i as f32 * 0.1, -109. + j as f32 * 0.1), -4.94);
            }
        }
        let mut m = Mb {
            verts: Vec::new(),
            idx: Vec::new(),
        };
        build(&mut m, 7);
        eprintln!(
            "Kelp terrain: {} vertices, {} triangles",
            m.verts.len(),
            m.idx.len() / 3
        );
        assert!(m.verts.len() <= 650_000);
        assert!(m.idx.iter().all(|&i| (i as usize) < m.verts.len()));
        for vertex in &m.verts {
            let p = Vec3::from(vertex.pos);
            assert!(p.is_finite() && p.y < crate::scene::SURFACE_Y);
            assert!(Vec3::from(vertex.nrm).is_normalized());
            if (-133.0..=-84.).contains(&p.z) && (-2.4..=1.3).contains(&p.y) {
                assert!(
                    p.x.abs() > 2. && (p.x + 11.5).abs() > 2.,
                    "blocked channel at {p:?}"
                );
            }
        }
    }
}
