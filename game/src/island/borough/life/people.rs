use super::*;

// Standard shoulder, hip and foot heights for the six normalized town meshes.
// Keep the existing character proportions and move their limbs in local space.
const STYLE: [(usize, f32, f32, f32); 6] = [
    (18, 0.99, 1.78, 0.56),
    (19, 0.94, 1.73, 0.46),
    (20, 1.10, 1.91, 0.63),
    (47, 0.79, 1.68, 0.45),
    (48, 1.04, 1.46, 0.51),
    (49, 1.17, 1.96, 1.26),
];
const LOOK: [usize; 17] = [0, 1, 2, 3, 4, 5, 3, 1, 4, 2, 0, 3, 1, 5, 2, 5, 4];
const CLOTH: [[f32; 3]; 17] = [
    [0.17, 0.53, 0.68],
    [0.31, 0.64, 0.35],
    [0.53, 0.25, 0.16],
    [0.80, 0.34, 0.19],
    [0.62, 0.46, 0.17],
    [0.64, 0.16, 0.11],
    [0.86, 0.75, 0.49],
    [0.28, 0.26, 0.76],
    [0.61, 0.21, 0.54],
    [0.46, 0.31, 0.14],
    [0.32, 0.51, 0.16],
    [0.79, 0.76, 0.55],
    [0.91, 0.72, 0.20],
    [0.49, 0.14, 0.29],
    [0.32, 0.34, 0.37],
    [0.18, 0.33, 0.54],
    [0.11, 0.61, 0.53],
];

// Retain source UV seams, smooth normals and uniform scale for close actors.
// Each entry is a local-space A-pose body with the sleeves closed inside
// the articulated shoulder sockets. The atlas layers follow STYLE order.
pub(super) fn portrait(m: &mut Mesh, layer: usize, height: f32) {
    type Body = (Vec<[f32; 8]>, Vec<u16>);
    static BODIES: std::sync::OnceLock<[Body; 6]> = std::sync::OnceLock::new();
    let bodies = BODIES.get_or_init(|| {
        let mut src = crate::artwork::bytes(6);
        std::array::from_fn(|_| {
            let n = u32::from_le_bytes(src[..4].try_into().unwrap()) as usize;
            let count = u32::from_le_bytes(src[4..8].try_into().unwrap()) as usize;
            let (v, rest) = src[8..].split_at(n * 32);
            let (i, rest) = rest.split_at(count * 2);
            src = rest;
            (
                v.chunks_exact(32)
                    .map(bytemuck::pod_read_unaligned::<[f32; 8]>)
                    .collect(),
                i.chunks_exact(2)
                    .map(bytemuck::pod_read_unaligned::<u16>)
                    .collect(),
            )
        })
    });
    let (vertices, indices) = &bodies[layer];
    let base = m.vtx.len() as u32;
    m.vtx.reserve(vertices.len());
    for &[x, y, z, a, b, c, u, v] in vertices {
        m.v(vec3(x, y, z) * height, vec3(a, b, c), Vec3::ONE, 112., 1.);
        m.motion([u, v, layer as f32, 0.]);
    }
    m.idx.extend(indices.iter().map(|&i| base + u32::from(i)));
}

#[cfg(test)]
#[test]
fn at_least_ten_distinct_resident_silhouettes() {
    let mut shapes = std::collections::BTreeSet::new();
    for (role, &layer) in LOOK.iter().enumerate() {
        let mut mesh = Mesh::default();
        wardrobe::dress(&mut mesh, role, layer, 1., Vec3::ONE, 0.);
        assert!(mesh.idx.iter().all(|&i| (i as usize) < mesh.vtx.len()));
        // Compare occupied space around the head and shoulders without
        // using colour, body scale, resident identity or the atlas.
        let silhouette: std::collections::BTreeSet<_> = mesh
            .vtx
            .iter()
            .map(|v| v.p.map(|p| (p * 125.).round() as i32))
            .collect();
        assert!(silhouette.len() > 80);
        shapes.insert(silhouette);
    }
    assert!(
        shapes.len() >= 10,
        "only {} distinct silhouettes",
        shapes.len()
    );
}

pub(super) fn draw(m: &mut Mesh, c: Camera, h: &Home, actor: Pose) {
    let (id, w, height, d) = STYLE[LOOK[h.role]];
    let delta = (c.eye - actor.p).with_y(0.);
    let distance = c.eye.distance(actor.p);
    let sleep = actor.sleep;
    let walk = actor.walk;
    let work = actor.work;
    let turn = smooth((4. - delta.length()) / 1.8) * (1. - work) * (1. - walk) * (1. - sleep);
    let dir = actor
        .face
        .lerp(delta.normalize_or(actor.face), turn)
        .normalize_or(actor.face);
    let facing = Mat3::from_cols(Y.cross(dir), Y, dir)
        * Mat3::from_rotation_x(-sleep * std::f32::consts::FRAC_PI_2);
    let offset = m.vtx.len();
    let size = vec3(w, height, d);
    let detailed = distance <= 14.;
    let cloth = Vec3::from(CLOTH[h.role]);
    if detailed {
        portrait(m, LOOK[h.role], height);
        if h.role == 6 {
            for v in &mut m.vtx[offset..] {
                v.p = (wardrobe::under_cap(Vec3::from(v.p) / height) * height).into();
            }
        }
        wardrobe::dress(m, h.role, LOOK[h.role], height, cloth, c.t);
    } else {
        garrison::sites::resident_model(m, id, Vec3::ZERO, Vec3::Z, size, true, c.t);
    }
    let stride = (actor.phase * 5.64).sin() * walk;
    let breathe = (c.t * 2.33 + (h.id % 71) as f32).sin() * 0.011;
    let beat = c.t * (2.4 + (h.role % 4) as f32 * 0.55) + (h.id % 53) as f32 + h.role as f32;
    let pause = smooth(((beat * 0.22).sin() + 0.96) * 5.);
    let swing = (0.50 + 0.50 * beat.sin()) * pause;
    let stroke = if h.role == 2 { swing.powi(4) } else { swing } * work;
    let lean = Mat3::from_rotation_y(0.093 * stride + 0.126 * work * beat.cos() * pause)
        * Mat3::from_rotation_x((0.089 * work + 0.132 * stroke) * (1. - sleep))
        * Mat3::from_rotation_z(0.026 * (beat * 0.31).sin() * (1. - sleep) + 0.033 * stride);
    let hip = Y * (height * 0.47);
    let active = work > 0.43 && distance < 14.;
    let idle = (c.t * 1.92 + h.role as f32).sin() * (1. - work) + beat.cos() * work * pause;
    let greeting = turn * (0.5 + 0.5 * (c.t * 1.36 + h.role as f32).sin()).powi(2);
    let glance = (0.17 + 0.18 * work) * (beat * 0.36).sin() * (1. - turn) * (1. - sleep);
    let nod = Mat3::from_rotation_y(glance)
        * Mat3::from_rotation_x(0.14 * greeting + sleep * 0.475 + work * (0.183 + 0.085 * stroke));
    for v in &mut m.vtx[offset..] {
        let mut p = Vec3::from(v.p);
        let mut n = Vec3::from(v.n);
        let mut col = Vec3::from(v.col);
        if !detailed {
            limbs::tuck(id, &mut p, size, &mut col);
        }
        let u = p.y / height;
        let foot = smooth((0.44 - u) / 0.36);
        let torso = smooth((u - 0.36) / 0.21);
        let side = (p.x / w * 8.).clamp(-1., 1.);
        // The watchman's pole projects behind the mesh centre.
        if id == 49 && !detailed {
            p.z -= 0.337 * d;
        }
        p.z += stride * side * 0.205 * foot;
        p.y += (stride * side).max(0.) * foot * 0.077 + breathe * torso;
        let head = smooth((u - 0.754) / 0.070);
        let neck = Y * height * 0.767;
        p = p.lerp(neck + nod * (p - neck), head);
        n = n.lerp(nod * n, head);
        p = p.lerp(hip + lean * (p - hip), torso);
        n = n.lerp(lean * n, torso);
        // Bring arms in while resting and settle the body on the mattress.
        p.x *= 1. - sleep * (0.19 + foot * 0.31);
        p.z *= 1. - sleep * (0.6 - head * 0.55);
        p.z = p.z.max(-1.2 + sleep * 1.105);
        p.y *= 1. + sleep * (1.54 / height - 1.);
        let fabric = smooth((u - 0.36) / 0.11) * smooth((0.74 - u) / 0.10);
        let tint = Vec3::ONE.lerp(cloth * 0.86 + Vec3::splat(0.59), fabric);
        v.col = (col * tint).into();
        v.p = (actor.p + facing * p).into();
        v.n = (facing * n).normalize_or(Y).into();
    }

    let arms = limbs::Rig {
        id,
        role: h.role,
        origin: actor.p,
        frame: facing,
        height,
        lean,
        idle,
        greeting,
        stride,
        sleep,
        work,
        stroke,
        breath: breathe,
        cloth,
        near: distance < 9.,
    };
    let left = arms.draw(m, -1.);
    let hand = arms.draw(m, 1.);
    if active {
        match h.role {
            16 => {
                // Tilt a crystal in its setting as the right hand polishes it.
                let axes = facing * Mat3::from_rotation_z(0.26 + 0.40 * stroke);
                garrison::mineral(
                    m,
                    left + Y * 0.046,
                    axes,
                    vec3(0.034, 0.047, 0.034),
                    vec3(0.27, 1.66, 1.78),
                    110.,
                );
                let mut lap = crate::island::campart::Art {
                    m,
                    fine: distance < 6.,
                };
                lap.rod(hand, left + Y * 0.073, 0.009, vec3(0.64, 0.39, 0.11), 113.);
                lap.rod(
                    hand.lerp(left + Y * 0.073, 0.84),
                    left + Y * 0.073,
                    0.014,
                    vec3(0.92, 0.89, 0.72),
                    113.,
                );
            }
            2 => {
                let angle = 0.18 + 1.53 * stroke;
                let axes = facing
                    * Mat3::from_rotation_x(angle)
                    * Mat3::from_rotation_y(std::f32::consts::FRAC_PI_2);
                garrison::weapon(m, 4, hand, axes, 0.68, vec3(1.07, 0.96, 0.82));
            }
            6 => {
                let (a, b) = (left, hand);
                let mut pin = crate::island::campart::Art {
                    m: &mut *m,
                    fine: distance < 6.,
                };
                pin.rod(
                    a.lerp(b, -0.14),
                    a.lerp(b, 1.14),
                    0.021,
                    vec3(0.48, 0.22, 0.08),
                    20.25,
                );
                pin.rod(
                    a.lerp(b, 0.15),
                    a.lerp(b, 0.85),
                    0.065,
                    vec3(0.74, 0.48, 0.22),
                    20.25,
                );
            }
            7 => {
                let axes = facing * Mat3::from_rotation_x(0.27 + 0.44 * stroke);
                garrison::weapon(m, 1, hand, axes, 1.18, vec3(0.79, 0.82, 1.12));
                garrison::mineral(
                    m,
                    hand + axes.y_axis * 0.74,
                    axes,
                    Vec3::splat(0.039 + stroke * 0.02),
                    vec3(0.53, 0.92, 2.7),
                    110.,
                );
            }
            _ => chores::draw(m, h.role, facing, left, hand, stroke, cloth),
        }
    }
    if sleep > 0.98 {
        quilt(m, h, cloth, breathe);
    } else if sleep == 0. && !asleep(c.sky.hour) && distance < 23. {
        let halo = if h.stock && h.housed {
            vec3(0.27, 1.64, 1.07)
        } else {
            vec3(2.0, 0.72, 0.15)
        };
        let location = actor.p + Y * (height + 0.335 + 0.031 * beat.cos());
        garrison::mineral(
            m,
            location,
            Mat3::from_rotation_y(c.t),
            vec3(0.033, 0.076, 0.033),
            halo,
            110.,
        );
        if work > 0.65
            && matches!(h.role, 2 | 7 | 8)
            && distance < 12.
            && (h.role != 2 || stroke > 0.74)
        {
            for i in 0..5 {
                let a = i as f32 * 2.4;
                let t = (beat * 0.39 + a).rem_euclid(1.).min(0.999);
                let smith = h.role == 2;
                let bob = if smith {
                    0.23 * (t * 3.14).sin()
                } else {
                    0.35 * t
                };
                let p =
                    actor.p + Y * (1.01 + bob) + dir * 0.86 + vec3(a.cos(), 0., a.sin()) * 0.17 * t;
                let ink = if smith {
                    vec3(3.7, 0.95, 0.12)
                } else {
                    cloth * 2.9
                };
                garrison::mineral(
                    m,
                    p,
                    Mat3::IDENTITY,
                    Vec3::splat(0.014 * (1. - t)),
                    ink,
                    110.,
                );
            }
        }
    }
}

fn quilt(m: &mut Mesh, h: &Home, dye: Vec3, breathe: f32) {
    let face = bed_face(h);
    let right = Y.cross(face);
    let rows = [
        -0.396, -0.365, -0.343, -0.30, -0.235, -0.126, 0., 0.117, 0.264, 0.407, 0.53, 0.62, 0.723,
        0.834, 0.879, 0.943,
    ];
    let mut last = 0;
    for (r, z) in rows.into_iter().enumerate() {
        let start = m.vtx.len() as u32;
        for j in 0..25 {
            let x = (j as f32 - 12.) / 12.;
            let rise = smooth(1.37 - x.abs() * 1.34);
            let hem = smooth((0.943 - z) / 0.145);
            let wave = (z * 16. + x * 5.).sin() * 0.009 + (x * 19. - z * 3.).sin() * 0.009;
            let y = 0.688 + (0.235 - z * 0.045 + breathe * (0.76 - z) + wave) * rise * hem;
            let p = h.bed + Y * y + face * z + right * (x * 0.628);
            let color = if r == 2 || j == 1 || j == 23 {
                vec3(0.83, 0.56, 0.22)
            } else if r < 2 {
                vec3(0.83, 0.76, 0.58)
            } else {
                dye.lerp(vec3(0.086, 0.253, 0.39), 0.70)
                    * if (r / 3 + j / 3) % 2 == 0 { 0.93 } else { 1.04 }
            };
            m.v(
                p,
                (Y + right * x * 0.58 + face * (1. - hem)).normalize(),
                color,
                113.,
                1.,
            );
            if r > 0 && j > 0 {
                let j = j as u32;
                m.quad(last + j - 1, start + j - 1, start + j, last + j);
            }
        }
        last = start;
    }
}
