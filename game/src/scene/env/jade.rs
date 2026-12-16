//! The court occupies the end of a fractured limestone shelf. Its colonies
//! grow from actual points on the rock mesh, including the side facing away
//! from the opening, so the player can approach from either direction.
use super::*;
use glam::vec3 as v;

const LUME: f32 = 12.;
type Pigment = [f32; 3];
fn radial(a: f32) -> Vec3 {
    v(a.cos(), 0., a.sin())
}
fn bed(x: f32, z: f32) -> Vec3 {
    // The entrance meadows straddle the same transition as floors::grid.
    let mut h = if z < -78. { kelp_height(x,z) } else { court_height(x,z) };
    if z > -42. {
        let cove = floors::profile(crate::scene::Reef::Moonveil, x, z, floor_height(x, z));
        h = lerp(wreck::shoal(x, z, cove), h, smoothstep(32., 42., -z));
    }
    v(x, h, z)
}

// A stack of broken bedding planes. Dissolution cuts the sides more than
// the cap. Layers in the surface pigment follow the same displaced plane.
fn crag(m: &mut Mb, rng: &mut Rng, base: Vec3, axes: Vec3, detail: u32) -> Vec3 {
    let seed = rng.below(1_000_000) as u32;
    let (unit, faces) = icosphere(detail);
    let center = base + Vec3::Y * axes.y * 0.10;
    let yaw = Quat::from_rotation_y(rng.range(0., TAU));
    let lean = v(rng.sym() * 0.22, 0., rng.sym() * 0.17);
    let phase = rng.range(-4., 4.);
    let mut dyes = Vec::with_capacity(unit.len());
    let points: Vec<_> = unit
        .iter()
        .map(|&n| {
            let s = n.abs();
            let plane = (s.x.powf(3.3) + s.z.powf(3.3) + s.y.powf(3.3)).powf(-1. / 3.3);
            let q = n * v(1.6, 2.4, 1.6);
            let fissure = fbm3(q * 1.35, 3, seed) - 0.5;
            let chalk = fbm3(q * 3.5, 3, seed + 7);
            let lip = (n.y * 14.6 + phase + n.x * 1.5 + n.z * 0.88 + fissure * 2.).sin();
            let cut = smoothstep(-0.6, -1., lip) * (1. - s.y);
            let groove = 1. - smoothstep(0.008, 0.135, (n.x + 0.4 * n.y + 0.4 * fissure).abs());
            let relief = 1. + fissure * 0.34 + 0.21 * (chalk - 0.5) - 0.13 * cut - 0.08 * groove;
            let wet = smoothstep(0.19, 0.80, chalk + n.y * 0.20);
            let pale = mix3(hex(0x4b4443), hex(0xd6c199), wet);
            let dye = mix3(pale, hex(0x4b7857), 0.65 * smoothstep(0.05, 0.37, fissure));
            let rust = smoothstep(0.18, 0.31, -fissure + chalk * 0.13);
            dyes.push(mul3(
                mix3(dye, hex(0xae4932), rust * 0.83),
                (1. - 0.55 * cut - 0.51 * groove).max(0.26),
            ));
            let mut p=center + yaw * ((n * (plane * relief) + lean * n.y) * axes);
            // Roll the distant ridge over just short of the moving surface.
            if p.y > 3.8 {p.y=3.8+2.55*((p.y-3.8)/2.55).tanh();}
            p
        })
        .collect();
    let normals = smooth_normals(&points, &faces, center);
    let first = m.verts.len() as u32;
    let mut root = center;
    for (i, &p) in points.iter().enumerate() {
        if p.y > root.y {
            root = p;
        }
        m.v(
            p,
            normals[i],
            mul3(dyes[i], 0.62 + 0.55 * normals[i].y.max(0.)),
            ROCK,
            [0.; 4],
        );
    }
    for [a, b, c] in faces {
        m.tri(first + a, first + b, first + c);
    }
    root
}

// Blue-green polyps sit along the fractures and some outermost twigs.
// Give each a small raised crown so it reads from above as well as below.
fn bud(m: &mut Mb, p: Vec3, r: f32, dye: Pigment, sway: [f32; 4]) {
    let first = m.verts.len() as u32;
    m.v(p + Vec3::Y * r * 1.36, Vec3::Y, dye, LUME, sway);
    m.v(p - Vec3::Y * r, -Vec3::Y, mul3(dye, 0.22), LUME, sway);
    for i in 0..5 {
        let n = radial(i as f32 * TAU / 5.);
        m.v(p + n * r, n, mul3(dye, 0.85), LUME, sway);
    }
    for i in 0..5 {
        let j = first + 2 + i;
        let k = first + 2 + (i + 1) % 5;
        m.tri(first, k, j);
        m.tri(first + 1, j, k);
    }
}

// A fan is built from tapered ribs, lateral pinnae and irregular bridges.
// All branches sample one spatial motion field so a twig follows its parent.
fn fan(m: &mut Mb, rng: &mut Rng, p: Vec3, size: f32, turn: f32, jade: bool, signature: bool) {
    let axis = radial(turn);
    let normal = axis.cross(Vec3::Y);
    let phase = rng.range(0., TAU);
    let lean = rng.range(-0.23, 0.24);
    let stem = if jade { hex(0x258b73) } else { hex(0xc4392a) };
    let main = if jade {
        mix3(hex(0x159f86), hex(0x3acb95), 0.5 + 0.5 * phase.sin())
    } else {
        mix3(hex(0xff3c27), hex(0xff7b32), rng.f32())
    };
    let edge = if jade { hex(0x8ffff1) } else { hex(0xffbe77) };
    let motion = |h: f32| [0.065 * size * saturate(h).powi(2), phase, 0.82, 0.];
    let b = m.verts.len();
    let neck = p + size * (Vec3::Y * 0.075 + normal * 0.009 - axis * 0.017);
    let trunk = p + Vec3::Y * size * 0.17 + axis * size * lean * 0.15;
    tube(
        m,
        &[p - Vec3::Y * size * 0.05, p, neck, trunk],
        &[0.032 * size, 0.034 * size, 0.024 * size, 0.018 * size],
        8,
        &|f| mix3(stem, main, 0.84 * f),
        CORAL,
        &|_| [0.; 4],
        true,
    );
    // A flared holdfast wraps the substrate. Narrow intertwined cords carry
    // the ridges up into the lower forks of the fan.
    for i in 0..9 {
        let a = phase + i as f32 * TAU / 9.;
        let dir = radial(a);
        let h = size * (0.066 + 0.028 * (3. * a).sin());
        let tint = 0.14 + 0.10 * (4. * a).cos();
        tube(
            m,
            &[
                p + dir * h - Vec3::Y * size * 0.048,
                p + dir * h * 0.81 + Vec3::Y * size * 0.004,
                neck + radial(a + 0.43) * size * 0.021,
                trunk + dir * size * 0.011,
            ],
            &[size * 0.016, size * 0.017, size * 0.009, size * 0.006],
            5,
            &|f| mix3(stem, edge, tint * (0.5 + f)),
            CORAL,
            &|_| [0.; 4],
            false,
        );
    }
    let ribs = if signature { 29 } else { 11 };
    let steps = if signature { 18 } else { 9 };
    let mut previous: Vec<Vec3> = Vec::new();
    for i in 0..ribs {
        let u = (i as f32 + 0.17 * rng.sym()) / (ribs - 1) as f32;
        let a = (u - 0.5) * 2.61 + lean;
        // A missing wedge and a shallow split at the other end of the fan.
        let gap = if signature {
            1. - 0.61 * smoothstep(0.095, 0., (u - 0.68).abs())
                - 0.26 * smoothstep(0.078, 0., (u - 0.24).abs())
        } else {
            1.
        };
        let length = size * rng.range(0.68, 0.84) * gap * (1. - 0.14 * a.sin().abs());
        let arm = axis * a.sin() + Vec3::Y * a.cos();
        let across = axis * a.cos() - Vec3::Y * a.sin();
        let mut path = Vec::new();
        let mut radii = Vec::new();
        let width = if signature { 0.011 } else { 0.016 };
        let wave = rng.range(0., TAU);
        for j in 0..=steps {
            let t = j as f32 / steps as f32;
            let bend = 0.079 * (phase + a * 6. + t * 4.1).sin() + 0.046 * (wave + 3.8 * t).cos();
            let flutter = 0.020 * (t * 11. + wave).sin() + 0.018 * rng.sym();
            let flow =
                normal * bend + across * flutter + Vec3::Y * (0.062 * t + 0.14 * a.sin().abs());
            let attach = neck.lerp(trunk, 1. - a.sin().abs().powi(2) * 0.89);
            let origin = attach.lerp(trunk, smoothstep(0., 0.43, t));
            path.push(origin + (arm + flow) * (t * length));
            radii.push(size * width * (1. - 0.78 * t));
        }
        tube(
            m,
            &path,
            &radii,
            5,
            &|f| mix3(main, edge, f * f * 0.79),
            CORAL,
            &|_| [0.; 4],
            true,
        );
        for j in 2..=steps {
            let t = j as f32 / steps as f32;
            let node = path[j];
            let rad = radii[j] * 0.65;
            let dye = mix3(main, edge, 0.54 * t * t);
            if !previous.is_empty() && rng.chance(if signature { 0.74 } else { 0.28 }) {
                let other = previous[j - 1 + rng.below(2)];
                if node.distance(other) < size * if signature { 0.151 } else { 0.19 } {
                    let mid = (node + other) * 0.5
                        + arm * size * 0.024
                        + normal * size * rng.sym() * 0.016;
                    tube(
                        m,
                        &[node, mid, other],
                        &[rad * 0.73, rad * 0.51, rad * 0.63],
                        3,
                        &|_| dye,
                        CORAL,
                        &|_| [0.; 4],
                        false,
                    );
                }
            }
            for side in [-1., 1.] {
                if rng.chance(0.18) {
                    continue;
                }
                let extent = size * rng.range(0.043, if signature { 0.099 } else { 0.142 });
                let lift = arm * 0.82 + normal * rng.sym() * 0.31 + Vec3::Y * 0.24;
                let mid = node + (lift * 0.26 + across * (0.46 * side)) * extent;
                let tip = mid + (lift * 0.57 + across * (0.22 * side)) * extent;
                tube(
                    m,
                    &[node, mid, tip],
                    &[rad, rad * 0.64, rad * 0.29],
                    4,
                    &|f| mix3(dye, edge, 0.41 * f),
                    CORAL,
                    &|_| [0.; 4],
                    true,
                );
                if signature {
                    let ray = mid + (lift * 0.25 - across * side * 0.245) * extent;
                    tube(
                        m,
                        &[mid, ray],
                        &[rad * 0.53, rad * 0.31],
                        3,
                        &|_| edge,
                        CORAL,
                        &|_| [0.; 4],
                        true,
                    );
                }
                if rng.chance(if jade { 0.45 } else { 0.12 }) {
                    bud(
                        m,
                        tip,
                        size * if signature { 0.0047 } else { 0.0103 },
                        if jade { hex(0x7bffdf) } else { hex(0xffbb68) },
                        [0.; 4],
                    );
                }
            }
        }
        previous = path;
    }
    for w in &mut m.verts[b..] {
        w.sway = motion((w.pos[1] - p.y) / size);
    }
}

// Hollow calcareous sponges. Roll the rim inward and shade the osculum
// separately, giving a dark interior from directly above.
fn sponge(m: &mut Mb, rng: &mut Rng, p: Vec3, size: f32) {
    let phase = rng.range(0., TAU);
    let shell = mix3(hex(0xfeaf55), hex(0xffebbf), rng.f32());
    for i in 0..7 {
        let a = phase + 2.39996 * i as f32;
        let dir = radial(a);
        let h = size * if i == 0 { 1. } else { rng.range(0.29, 0.83) };
        let base = p + dir * size * 0.036;
        let lean = if i == 0 { 0.066 } else { rng.range(0.27, 0.57) };
        let profile = [
            (-0.09, 0.13, 0.21),
            (0.21, 0.155, 0.42),
            (0.5, 0.13, 0.86),
            (0.83, 0.143, 0.92),
            (0.97, 0.17, 1.),
            (1., 0.136, 1.5),
            (0.98, 0.102, 0.70),
            (0.76, 0.084, 0.22),
            (0.56, 0.014, 0.03),
        ];
        let segments = 11;
        let first = m.verts.len() as u32;
        for (row, (t, r, value)) in profile.into_iter().enumerate() {
            for j in 0..segments {
                let b = j as f32 / segments as f32 * TAU;
                let axis = radial(b);
                let fold = (b * 5. + a + 2.32 * t).cos();
                let root =
                    base + (Vec3::Y * (t + 0.032 * t * (b * 3. + a).sin()) + dir * (lean * t)) * h;
                let n = match row {
                    5 => Vec3::Y - dir * lean,
                    6.. => -axis,
                    _ => axis,
                };
                let shade = value * (0.90 + 0.075 * fold + rng.sym() * 0.12);
                m.v(
                    root + axis * (r * h * (1. + 0.10 * fold)),
                    n.normalize(),
                    mul3(shell, shade),
                    CORAL,
                    [0.; 4],
                );
                if row > 0 {
                    let k = first + (row as u32 - 1) * segments + j;
                    let l = first + (row as u32 - 1) * segments + (j + 1) % segments;
                    m.quad(k, k + segments, l + segments, l);
                }
            }
        }
    }
}

fn seagrass(m: &mut Mb, rng: &mut Rng, p: Vec3, radius: f32, h: f32) {
    let shade = mix3(hex(0x196950), hex(0x608538), rng.f32());
    let warm = mix3(hex(0xbac768), hex(0x65d6a0), rng.f32());
    for _ in 0..35 {
        let dir = radial(rng.range(0., TAU));
        let q = p + dir * radius * rng.f32().sqrt();
        let root = bed(q.x, q.z) - Vec3::Y * 0.079;
        let phase = rng.range(0., TAU);
        let reach = h * rng.range(0.38, 1.2);
        let upright = Vec3::Y * reach;
        let lean = dir * reach * rng.range(0.08, 0.54);
        let mut path = [Vec3::ZERO; 8];
        for (j, point) in path.iter_mut().enumerate() {
            let f = j as f32 / 7.;
            *point = root
                + upright * f
                + lean * (f * f)
                + Vec3::X * (reach * f * (0.16 + 0.094 * (5.2 * f + phase).sin()));
        }
        let w = rng.range(0.029, 0.072);
        let turn = rng.sym() * 2.8;
        ribbon(
            m,
            &path,
            &|f| w * (1. - 0.92 * f.powi(4)),
            &|f| radial(phase + turn * f),
            &|f| mul3(mix3(shade, warm, f.powi(2) * 0.83), 0.43 + f * 0.72),
            &|f| [f * f * reach * 0.105, phase, 0.84, 0.],
        );
    }
}

// Ruffled cups recur in attached stair-step nests. Rim coral transitions
// from a maroon basal crust to vivid orange where adjoining folds part.
fn cups(m: &mut Mb, rng: &mut Rng, p: Vec3, radius: f32) {
    let phase = rng.range(0., TAU);
    let lip = mix3(hex(0xffb15e), hex(0xff6c63), rng.f32());
    for tier in 0..5 {
        let dir = radial(phase + tier as f32 * 2.39996);
        let height = tier as f32 * 0.132;
        let r = radius * rng.range(0.57, 0.86) * (1. - height * 0.58);
        let center = p + dir * radius * 0.22;
        let rings = 6;
        let steps = 25;
        let start = m.verts.len() as u32;
        for i in 0..rings {
            let t = i as f32 / (rings - 1) as f32;
            for j in 0..steps {
                let a = j as f32 / steps as f32 * TAU;
                let wave = 0.106 * (a * 4. + phase).cos() + 0.046 * (a * 10. + height).sin();
                let d = radial(a);
                let rise = 0.33 * t * t + 0.12 * dir.dot(d) * t + wave * t * t;
                let pt =
                    center + d * r * t * (0.86 + wave) + Vec3::Y * (rise * r + height * radius);
                let col = mix3(
                    mix3(hex(0x50142c), hex(0xc33728), t),
                    lip,
                    smoothstep(0.79, 1., t),
                );
                let n = (Vec3::Y - d * t * (0.75 + 0.4 * wave) - dir * 0.12).normalize();
                m.v(pt, n, mul3(col, 0.94 + wave), CORAL, [0.; 4]);
                if i > 0 {
                    let k = start + (i - 1) * steps + j;
                    let l = start + (i - 1) * steps + (j + 1) % steps;
                    if i == 1 {
                        m.tri(k, l + steps, k + steps);
                    } else {
                        m.quad(k, l, l + steps, k + steps);
                    }
                }
            }
        }
    }
    tube(
        m,
        &[p - Vec3::Y * radius * 0.21, p + Vec3::Y * radius * 0.61],
        &[radius * 0.39, radius * 0.29],
        8,
        &|_| hex(0x853c26),
        CORAL,
        &|_| [0.; 4],
        true,
    );
}

fn flower(m: &mut Mb, rng: &mut Rng, p: Vec3, r: f32) {
    let phase = rng.range(0., TAU);
    let base = hex(0x532f58);
    let tip = mix3(hex(0xff8d65), hex(0xffe2ae), rng.f32());
    let center = p + Vec3::Y * r * 0.14;
    tube(
        m,
        &[p - Vec3::Y * r * 0.24, center, center + Vec3::Y * r * 0.14],
        &[r * 0.50, r * 0.62, r * 0.49],
        12,
        &|f| mix3(base, tip, f * 0.38),
        CORAL,
        &|_| [0.; 4],
        true,
    );
    for i in 0..46 {
        let d = i as f32 / 46.;
        let a = i as f32 * 2.39996 + phase;
        let dir = radial(a);
        let q = center + dir * r * 0.46 * d;
        let lift = r * rng.range(0.65, 1.44) * (1. - d * 0.53);
        let pull = radial(a + 1.4) * r * rng.sym() * 0.17;
        let w = r * rng.range(0.042, 0.082);
        let path = [
            q,
            q + Vec3::Y * lift * 0.39 + dir * (r * d * 0.32),
            q + Vec3::Y * lift * 0.87 + dir * (r * d * 0.47) + pull,
            q + Vec3::Y * lift + dir * (r * d * 0.52) + pull * 0.68,
        ];
        let sw = |f: f32| [lift * 0.24 * f * f, phase + 0.48 * a.sin(), 0.91, 0.];
        tube(
            m,
            &path,
            &[w * 0.86, w * 0.71, w * 0.55, w * 0.69],
            5,
            &|t| mix3(base, tip, 0.24 + t * 0.76),
            CORAL,
            &sw,
            true,
        );
        if i % 3 == 1 {
            bud(m, path[3], w * 0.92, hex(0xffcb98), sw(1.));
        }
    }
}

fn walls(m: &mut Mb, rng: &mut Rng) {
    // Uneven limestone benches, with breaks that reveal a second skyline.
    for side in [-1., 1.] {
        for j in 0..16 {
            let z = -38. - 3.43 * j as f32 + rng.sym() * 1.4;
            let x = side * (24. + 2.6 * (z * 0.28).sin() + rng.sym() * 2.) + 1.;
            let height = rng.range(3.5, 9.7) + 1.28 * (z * 0.44).sin();
            let r = v(rng.range(3.6, 6.4), height, rng.range(3.9, 6.2));
            crag(
                m,
                rng,
                bed(x, z) - Vec3::Y * 0.64,
                r,
                if j % 3 == 1 { 4 } else { 3 },
            );
            let h = rng.range(7., 13.);
            crag(m, rng, bed(x + side * 7., z - 2.5), v(7.1, h, 5.4), 3);
            let base = bed(x - side * 4., z + 1.8);
            let h = rng.range(1.2, 4.);
            let top = crag(m, rng, base, v(3.6, h, 2.93), 3);
            if j % 2 == 1 {
                cups(m, rng, top, 1.08);
            }
        }
    }
    for j in 0..16 {
        let x = -34. + j as f32 * 4.41;
        // The old backdrop crossed the swim channel. Consume the same
        // per-rock seeds so opening the centre leaves the gardens untouched.
        if x.abs() < 19. {
            for _ in 0..13 { rng.f32(); }
            continue;
        }
        let z = -91. + 3.2 * (x * 0.27).sin() + rng.sym() * 1.68;
        let axes = v(5.6, rng.range(4.7, 11.), 5.6);
        crag(m, rng, bed(x, z), axes, 3);
        let h = rng.range(1., 3.7);
        crag(m, rng, bed(x - 1., z + 4.), v(3.8, h, 3.5), 3);
    }
}

// Small separate islands leave open water along the sight lines toward the
// statue and wreck. The fan next to the arch grows from a fluted drum.
pub(super) fn build(m: &mut Mb) {
    let start = m.verts.len();
    let mut rng = Rng::new(6139262);
    walls(m, &mut rng);
    let column = bed(-14.84, -57.2) + Vec3::Y * 0.80;
    fan(m, &mut rng, column, 3.35, -0.25, true, true);
    // x, z, rock radius, fan height, yaw. Large silhouettes alternate with
    // low gardens and submerged rubble to preserve changing sight lines.
    let islands = [
        (-13., -41., 1.94, 2.73, 0.41),
        (-6., -39., 1.4, 1.96, 0.12),
        (0.75, -42., 1.03, 1.95, 0.25),
        (13.4, -41.7, 1.54, 2.58, -0.56),
        (-15.6, -48.2, 1.95, 2.73, 0.63),
        (-8.6, -47.8, 1.42, 1.64, 0.23),
        (-3.3, -49.3, 0.89, 2.15, -0.52),
        (8.9, -48.4, 1.34, 2.16, -0.34),
        (14.4, -46.2, 1.85, 2.22, -0.94),
        (15.9, -52.9, 1.57, 2.6, -0.37),
        (-12.6, -53., 1.29, 2., 0.2),
        (10.1, -54., 1.15, 2.06, 0.75),
        (-8.6, -54., 1.07, 2.08, -0.72),
        (14., -58.9, 1.77, 2.64, -0.46),
        (-6.9, -58.1, 0.87, 1.28, 0.42),
        (1.3, -58.35, 0.81, 1.06, 0.36),
        (7.1, -58.65, 0.76, 1.35, -0.61),
        (-15.8, -63.7, 1.21, 1.92, 0.39),
        (13.54, -63., 1.36, 2.36, -0.76),
        (-8.25, -66.21, 0.87, 1.25, -0.28),
        (-14.6, -68., 1.58, 2.51, 1.4),
        (15.78, -67.1, 1.02, 1.84, -0.72),
        (-9.86, -71., 1.22, 2.12, 1.54),
        (-14.5, -74.86, 1.74, 2.32, 0.62),
        (17., -74., 0.89, 1.86, 1.6),
        (-8.4, -76.23, 1.12, 1.67, 0.27),
        (-1., -78.87, 1.03, 1.61, 0.77),
        (6.16, -79.07, 1.3, 1.71, 0.46),
        (13.94, -78.52, 1.36, 2.35, -1.31),
        (-12.56, -81., 1.67, 2.8, 0.95),
    ];
    for (i, (x, z, r, h, a)) in islands.into_iter().enumerate() {
        let center = bed(x, z);
        let axes = v(r, r * rng.range(0.48, 1.06), r * rng.range(0.66, 1.24));
        let crown = crag(m, &mut rng, center, axes, 3);
        fan(m, &mut rng, crown, h, a, i % 5 == 2 || i % 7 == 0, false);
        let phase = rng.range(0., TAU);
        for k in 0..7 {
            let d = radial(phase + k as f32 * 2.39996);
            let reach = if k < 4 {
                r * rng.range(0.79, 1.24)
            } else {
                r * rng.range(1.21, 1.78)
            };
            let q = center + d * reach;
            let radius = r * rng.range(0.25, 0.65);
            let axes = v(radius, radius * rng.range(0.52, 1.32), radius * 0.83);
            let b = bed(q.x, q.z);
            let rock_start = m.verts.len();
            let cap = crag(m, &mut rng, b, axes, 2);
            match k {
                0 | 2 => cups(m, &mut rng, cap, radius * 1.12),
                1 => sponge(m, &mut rng, cap, radius * 1.42),
                3 => flower(m, &mut rng, cap, radius * 0.67),
                4 if i % 3 == 1 => fan(m, &mut rng, cap, h * 0.61, a - 0.98, true, false),
                _ => {
                    // Trace luminous polyps along a seam on this exact rock.
                    let rock_end = m.verts.len();
                    for j in rock_start..rock_end {
                        let surface = m.verts[j];
                        let pt = Vec3::from(surface.pos);
                        let n = Vec3::from(surface.nrm);
                        let q = (pt - b) / axes;
                        if n.y < 0.02 || (q.x + 0.46 * q.z + 0.22 * (q.z * 6.).sin()).abs() > 0.25 {
                            continue;
                        }
                        let r = radius * (0.045 + 0.023 * (j as f32 * 4.9).sin());
                        bud(m, pt + n * r * 0.25, r, hex(0x53eab8), [0.; 4]);
                    }
                }
            }
            if k == 3 || k == 5 {
                seagrass(m, &mut rng, b, r * 0.79, r * 0.76);
            }
        }
    }
    // Vermilion colonies flank the first approach to the causeway. Keep
    // both below the head, with gaps between the fans and the paving.
    for (x, z, side) in [(-6.8, -52.4, -1.), (8.3, -51.5, 1.)] {
        let root = crag(m, &mut rng, bed(x, z), v(0.66, 0.72, 0.87), 3);
        fan(m, &mut rng, root, 1.96, side * 0.75, false, false);
        let rim = crag(
            m,
            &mut rng,
            bed(x - 0.64 * side, z - 0.2),
            v(0.44, 0.31, 0.52),
            2,
        );
        cups(m, &mut rng, rim, 0.76);
        let foot = crag(
            m,
            &mut rng,
            bed(x - 0.45 * side, z + 0.58),
            v(0.47, 0.37, 0.44),
            2,
        );
        flower(m, &mut rng, foot, 0.41);
        seagrass(m, &mut rng, bed(x, z + 0.85), 0.67, 0.62);
    }
    // Low meadows root in sediment pockets away from the masonry.
    for (x, z) in [
        (-1., -45.),
        (10.5, -46.),
        (-7.7, -50.),
        (11., -55.),
        (8.9, -56.),
        (1., -60.),
        (-4.4, -61.),
        (-14., -64.),
        (12., -65.),
        (-8., -72.),
        (14., -79.),
        (2., -80.),
    ] {
        for j in 0..4 {
            let p = bed(x + 0.6 * rng.sym(), z + 0.75 * rng.sym());
            seagrass(m, &mut rng, p, 0.71, 0.42 + 0.093 * j as f32);
        }
    }
    debug_assert!(m.verts.len() - start < 530_000);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn jade_gardens_have_valid_geometry() {
        let mut m = Mb {
            verts: Vec::new(),
            idx: Vec::new(),
        };
        build(&mut m);
        eprintln!("Jade gardens and limestone: {} vertices", m.verts.len());
        assert!(m.verts.len() < 530_000);
        assert!(m.idx.iter().all(|&i| (i as usize) < m.verts.len()));
        assert!(m
            .verts
            .iter()
            .all(|w| Vec3::from(w.pos).is_finite() && Vec3::from(w.nrm).is_normalized()));
        assert!(m.verts.iter().filter(|w| w.col[3] == LUME).count() > 5000);
    }
}
