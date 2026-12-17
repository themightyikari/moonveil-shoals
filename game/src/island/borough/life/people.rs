use super::*;
#[cfg(test)]
mod checks;
mod gait;
mod station;
mod tasks;
pub(crate) use station::fixtures;

// Shoulder rig and standing height in metres, in town atlas order.
const STYLE: [(usize, f32); 6] = [
    (18, 1.78),
    (19, 1.73),
    (20, 1.91),
    (47, 1.68),
    (48, 1.46),
    (49, 1.96),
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

// Head pivots measured relative to the boot origin on each portrait.
const NECK: [Vec3; 6] = [
    vec3(0.005, 0.785, -0.014),
    vec3(0.003, 0.777, -0.026),
    vec3(0.009, 0.769, -0.015),
    vec3(0.012, 0.775, -0.041),
    vec3(0.005, 0.738, -0.013),
    vec3(0.010, 0.776, -0.018),
];

// Store the bind weight in the spare fourth component of the cached
// vertex. The animation consumes it and clears it before upload.
fn bind_neck(m: &mut Mesh, layer: usize, fitting: bool) {
    let pivot = NECK[layer];
    for v in &mut m.vtx {
        let p = Vec3::from(v.p);
        let side = (p.x - pivot.x).abs();
        let base = [0.812, 0.797, 0.792, 0.796, 0.765, 0.793][layer];
        let edge = if layer == 4 { 0.851 } else { 0.889 };
        let shoulder = smooth((side - 0.055) / 0.043) * smooth((edge - p.y) / 0.041);
        // The sculpted beards extend over the apron straps and collar.
        let jaw = match layer {
            0 => smooth((p.z - 0.038) / 0.028) * smooth((p.y - 0.811) / 0.025),
            2 => smooth((p.z - 0.048) / 0.026) * smooth((p.y - 0.775) / 0.021),
            _ => 0.,
        } * smooth((0.069 - side) / 0.026);
        v.motion[3] = if fitting && layer == 5 {
            // The tip must follow the chin even below the neckline.
            1.
        } else {
            smooth((p.y - base) / 0.049).max(jaw) * (1. - shoulder)
        };
    }
}

// The two levels share one bind space, including the trimmed shoulders.
// Close portraits keep their UV seams. The distant bake uses vertex colours.
fn body(layer: usize, detailed: bool) -> &'static Mesh {
    use std::sync::OnceLock;
    static BODIES: [OnceLock<[Mesh; 6]>; 2] = [const { OnceLock::new() }; 2];
    let bodies = BODIES[detailed as usize].get_or_init(|| {
        let (mut src, stride) = if detailed {
            (crate::artwork::bytes(6), 32)
        } else {
            (crate::artwork::bytes(39), 36)
        };
        std::array::from_fn(|layer| {
            let n = u32::from_le_bytes(src[..4].try_into().unwrap()) as usize;
            let count = u32::from_le_bytes(src[4..8].try_into().unwrap()) as usize;
            let (vertices, rest) = src[8..].split_at(n * stride);
            let (indices, rest) = rest.split_at(count * 2);
            src = rest;
            let mut m = Mesh::default();
            m.vtx.reserve(n);
            for bytes in vertices.chunks_exact(stride) {
                let [x, y, z, a, b, c, u, v] =
                    bytemuck::pod_read_unaligned::<[f32; 8]>(&bytes[..32]);
                let mut p = vec3(x, y, z);
                let normal = vec3(a, b, c);
                if detailed {
                    // Fold the warden's projecting pole into its belt socket.
                    if layer == 5 && (0.53..0.59).contains(&y) && z < -0.098 {
                        p.z = -0.093;
                    }
                    m.v(p, normal, Vec3::ONE, 112., 1.);
                    m.motion([u, v, layer as f32, 0.]);
                } else {
                    let blue = f32::from_le_bytes(bytes[32..].try_into().unwrap());
                    m.v(p, normal, vec3(u, v, blue), 20.25, 1.);
                }
            }
            wardrobe::fit_coat(&mut m, layer, detailed);
            bind_neck(&mut m, layer, false);
            m.idx.extend(
                indices
                    .chunks_exact(2)
                    .map(|i| u32::from(u16::from_le_bytes(i.try_into().unwrap()))),
            );
            m
        })
    });
    &bodies[layer]
}

fn fittings(role: usize, detailed: bool) -> &'static Mesh {
    use std::sync::OnceLock;
    static FITTINGS: [OnceLock<Mesh>; LOOK.len() * 2] = [const { OnceLock::new() }; LOOK.len() * 2];
    FITTINGS[role * 2 + detailed as usize].get_or_init(|| {
        let mut m = Mesh::default();
        wardrobe::dress(
            &mut m,
            body(LOOK[role], detailed),
            role,
            CLOTH[role].into(),
            detailed,
        );
        bind_neck(&mut m, LOOK[role], true);
        m
    })
}

fn append(m: &mut Mesh, mesh: &Mesh, height: f32) {
    let base = m.vtx.len() as u32;
    m.vtx.extend(mesh.vtx.iter().copied().map(|mut v| {
        v.p = (Vec3::from(v.p) * height).into();
        v
    }));
    m.idx.extend(mesh.idx.iter().map(|&i| base + i));
}

#[cfg(test)]
pub(super) fn portrait(m: &mut Mesh, layer: usize, height: f32) {
    append(m, body(layer, true), height);
}

#[cfg(test)]
#[test]
fn at_least_ten_distinct_resident_silhouettes() {
    let mut shapes = std::collections::BTreeSet::new();
    for (role, &layer) in LOOK.iter().enumerate() {
        let mut mesh = Mesh::default();
        portrait(&mut mesh, layer, 1.);
        append(&mut mesh, fittings(role, true), 1.);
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
    render(m, c, h.role, Some(h), actor);
}

pub(in crate::island) fn legacy_merchant(
    m: &mut Mesh,
    c: Camera,
    role: usize,
    p: Vec3,
    face: Vec3,
) {
    // Pre-borough markets have permanent stalls and no dedicated beds.
    // Put the tools aside as a customer approaches the counter.
    let phase = c.t + (p.x * 0.51 + p.z * 0.38).rem_euclid(13.);
    let t = phase.rem_euclid(13.);
    let work = smooth((t - 0.8) / 0.8)
        * smooth((9. - t) / 0.8)
        * smooth((c.eye.distance(p + Y) - 1.9) / 1.6);
    let actor = Pose {
        p,
        face,
        phase,
        work,
        work_t: t,
        ..Default::default()
    };
    render(m, c, role, None, actor);
}

fn render(m: &mut Mesh, c: Camera, role: usize, home: Option<&Home>, actor: Pose) {
    let layer = LOOK[role];
    let (id, height) = STYLE[layer];
    let delta = (c.eye - actor.p).with_y(0.);
    let distance = c.eye.distance(actor.p);
    let sleep = actor.sleep;
    let walk = actor.walk;
    let work = actor.work;
    let trade = actor.trade;
    let idle_weight = (1. - work) * (1. - walk) * (1. - sleep) * (1. - trade);
    // A visitor catches the resident's eye. Leave both soles planted instead
    // of rotating the whole mesh around its centre as the camera passes.
    let dir = actor.face;
    let eye = delta.normalize_or(dir);
    let turn =
        smooth((4. - delta.length()) / 1.8) * smooth((dir.dot(eye) + 0.36) / 0.5) * idle_weight;
    let gaze = Y.cross(dir).dot(eye).atan2(dir.dot(eye)) * turn;
    let facing = Mat3::from_cols(Y.cross(dir), Y, dir)
        * Mat3::from_rotation_x(-sleep * std::f32::consts::FRAC_PI_2);
    let offset = m.vtx.len();
    let detailed = distance <= 14.;
    let cloth = Vec3::from(CLOTH[role]);
    append(m, body(layer, detailed), height);
    if matches!(role, 6 | 11) {
        for v in &mut m.vtx[offset..] {
            v.p = (wardrobe::under_cap(Vec3::from(v.p) / height) * height).into();
        }
    }
    append(m, fittings(role, detailed), height);
    let pivot = home.map_or(0., |h| {
        let angle = h.face.cross(dir).y.atan2(h.face.dot(dir));
        (angle / std::f32::consts::FRAC_PI_2).rem_euclid(1.)
    });
    let gait = gait::Gait::new(m, offset, height, actor.stride, walk, pivot);
    let stride = gait.swing;
    // The old smith has no anvil outside the house. Hone a blade by hand.
    let job = if home.is_none() && role == 2 { 5 } else { role };
    let task = tasks::Task::new(job, &actor);
    let breathe = (actor.phase * 1.78).sin() * 0.011;
    let beat = actor.phase * (2.4 + (role % 4) as f32 * 0.55);
    let pause = smooth(((beat * 0.22).sin() + 0.96) * 5.);
    let stroke = task.effort((0.50 + 0.50 * beat.sin()) * pause) * work.max(trade);
    let idle = (actor.phase * 1.92).sin() * idle_weight + beat.cos() * work * pause;
    let greeting = turn * smooth(((actor.phase * 0.88).sin() - 0.23) * 1.35);
    let twist = match job {
        2 => 0.19 * work - 0.268 * stroke,
        6 => 0.024 * idle,
        _ => 0.126 * idle,
    };
    let lean = Mat3::from_rotation_y(0.143 * stride + twist * work + 0.32 * gaze)
        * Mat3::from_rotation_x(0.047 * walk + 0.113 * work + 0.147 * stroke + 0.117 * trade)
        * Mat3::from_rotation_z(0.027 * idle + 0.037 * stride);
    let hip = Y * (height * 0.47) + gait.hips;
    let glance =
        0.57 * gaze + (0.201 * idle_weight + 0.07 * walk) * (beat * 0.36).sin() * (1. - turn);
    let nod = Mat3::from_rotation_y(glance + sleep * 0.32)
        * Mat3::from_rotation_x(0.14 * greeting + sleep * 0.26 + work * 0.183 + 0.105 * stroke);
    let neck = NECK[layer] * height + gait.hips;
    for v in &mut m.vtx[offset..] {
        let u = v.p[1] / height;
        let (mut p, mut n) = gait.skin(Vec3::from(v.p), Vec3::from(v.n), u, height);
        let foot = smooth((0.44 - u) / 0.36);
        let torso = smooth((u - 0.36) / 0.21);
        p.y += breathe * torso * (1. - sleep);
        let head = v.motion[3];
        v.motion[3] = 0.;
        p = p.lerp(neck + nod * (p - neck), head);
        n = n.lerp(nod * n, head);
        p = p.lerp(hip + lean * (p - hip), torso);
        n = n.lerp(lean * n, torso);
        // Bring arms in while resting and settle the body on the mattress.
        if sleep > 0. {
            let scale = vec3(
                1. - sleep * (0.19 + foot * 0.31),
                1. + sleep * (1.54 / height - 1.),
                1. - sleep * (0.6 - head * 0.55),
            );
            p *= scale;
            n /= scale;
            p.z += sleep * breathe * torso * (1. - head);
            p.z = p.z.max(-1.2 + sleep * 1.105);
        }
        let fabric = smooth((u - 0.36) / 0.11) * smooth((0.74 - u) / 0.10);
        let tint = Vec3::ONE.lerp(cloth * 0.86 + Vec3::splat(0.59), fabric);
        v.col = (Vec3::from(v.col) * tint).into();
        v.p = (actor.p + facing * p).into();
        v.n = (facing * n).normalize_or(Y).into();
    }

    let arms = limbs::Rig {
        action: limbs::Action {
            hips: gait.hips,
            trade,
            grips: task.grips(),
        },
        id,
        role: job,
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
    if arms.action.grips.is_some() && work.max(trade) > 0.42 {
        task.draw(m, &arms, left, hand);
    } else if work > 0.43 {
        match job {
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
            _ => chores::draw(m, job, facing, left, hand, stroke, cloth, arms.near),
        }
    }
    if let Some(h) = home.filter(|_| sleep > 0.48) {
        quilt(m, h, cloth, breathe, smooth((sleep - 0.48) / 0.48));
    } else if home.is_none() || (sleep == 0. && !asleep(c.sky.hour) && distance < 23.) {
        let halo = if home.is_none_or(|h| h.stock && h.housed) {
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
        if work > 0.65 && matches!(role, 7 | 8) && distance < 12. {
            for i in 0..5 {
                let a = i as f32 * 2.4;
                let t = (beat * 0.39 + a).rem_euclid(1.).min(0.999);
                let bob = 0.35 * t;
                let p =
                    actor.p + Y * (1.01 + bob) + dir * 0.86 + vec3(a.cos(), 0., a.sin()) * 0.17 * t;
                let ink = cloth * 2.9;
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

fn quilt(m: &mut Mesh, h: &Home, dye: Vec3, breathe: f32, cover: f32) {
    let face = bed_face(h);
    let right = Y.cross(face);
    let rows = [
        -0.396, -0.365, -0.343, -0.30, -0.235, -0.126, 0., 0.117, 0.264, 0.407, 0.53, 0.62, 0.723,
        0.834, 0.879, 0.943,
    ];
    let mut last = 0;
    for (r, z) in rows.into_iter().enumerate() {
        let z = z + (0.943 - z) * (1. - cover) * 0.83;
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
