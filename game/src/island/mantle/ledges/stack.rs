//! Weathered reef stacks. Ledges share an irregular stone root instead of
//! stacking complete independent objects above one another. The plate that
//! survives on one side can be almost entirely worn away on the other.
use super::*;

// From the buried heel upwards: height in colony lengths, width, depth,
// reach from the anchor, tilt of the section normal, and local occlusion.
const SECTION: [[f32; 6]; 19] = [
    [-0.36, 0.21, 0.19, -0.031, -1.11, 0.32],
    [-0.31, 0.29, 0.28, 0.057, -0.48, 0.57],
    [-0.23, 0.41, 0.31, 0.134, -0.39, 0.62],
    [-0.20, 0.52, 0.35, 0.192, -0.94, 0.51],
    [-0.15, 0.61, 0.39, 0.209, -0.29, 0.74],
    [-0.12, 0.59, 0.39, 0.213, 0.44, 0.98],
    [-0.09, 0.52, 0.36, 0.186, 1.03, 0.90],
    [-0.061, 0.35, 0.21, 0.121, 0.83, 0.52],
    [0.029, 0.28, 0.19, 0.126, -0.31, 0.40],
    [0.056, 0.41, 0.29, 0.176, -1.09, 0.54],
    [0.089, 0.48, 0.34, 0.199, -0.24, 0.85],
    [0.121, 0.47, 0.33, 0.196, 0.61, 1.],
    [0.151, 0.39, 0.288, 0.187, 1.09, 0.91],
    [0.17, 0.23, 0.16, 0.157, 0.79, 0.57],
    [0.23, 0.185, 0.13, 0.153, -0.47, 0.48],
    [0.26, 0.31, 0.224, 0.204, -1.16, 0.61],
    [0.29, 0.39, 0.26, 0.209, -0.16, 0.76],
    [0.33, 0.362, 0.25, 0.201, 0.68, 1.],
    [0.36, 0.22, 0.145, 0.20, 1.27, 0.91],
];

pub(super) fn grow(m: &mut Mesh, f: &Face, g: &mut Rng, biome: usize, stone: Vec3) {
    let q = f.scale;
    let first = m.vtx.len() as u32;
    let count = if q > 1.46 { 32u32 } else { 24 };
    let phase = g.f32() * TAU;
    let pitch = g.range(0.81, 1.11);
    let slide = g.sym() * 0.26;
    let fingers = 3. + g.below(4) as f32;
    let porcelain = match biome {
        3 => vec3(0.89, 0.39, 0.19),
        5 => vec3(0.53, 0.67, 0.89),
        2 => vec3(0.59, 0.68, 0.37),
        _ => vec3(0.79, 0.76, 0.68),
    };
    let chalk = stone.lerp(porcelain, 0.41);
    for (row, [y, width, depth, advance, tilt, shade]) in SECTION.iter().copied().enumerate() {
        let (lift, reach) = tilt.sin_cos();
        let tier = if row < 8 {
            0.
        } else if row < 14 {
            1.
        } else {
            2.
        };
        let ink = stone.lerp(chalk, ramp(0.23, 1., lift) * 0.92);
        let shift = y * slide;
        for k in 0..count {
            let theta = TAU * k as f32 / count as f32;
            let (a, b) = theta.sin_cos();
            let side = (2. * theta + phase).sin();
            let fold = (fingers * theta + 1.13 * phase - y * 0.61).cos();
            let curl = (theta * 9. + phase * 3.1 + y * 0.83).sin();
            let face = (theta + 1.72 * tier + phase).cos();
            let flake = (theta * 3. + phase + y * 3.23).sin();
            let width_bias = 0.91 + 0.093 * side + 0.081 * fold + 0.042 * curl;
            let undercut = ramp(0.29, 0.52, width);
            let retreat = 1. - 0.47 * undercut * ramp(0.21, 0.83, face);
            let edge = width_bias * retreat;
            let slope = 0.041 * side + 0.026 * flake + 0.014 * curl + 0.039 * fold;
            let toward = advance + depth * b * edge;
            let at = f.p
                + q * (f.n * toward + f.u * (a * width * edge + shift) + f.v * (y * pitch + slope));
            let lateral = (f.n * b + f.u * (a * depth / width)).normalize();
            let roll =
                (lateral * reach + f.v * lift + f.v.cross(lateral) * (0.13 * curl + 0.071 * fold))
                    .normalize();
            let algae = 0.42 * ramp(0.23, 0.85, 0.46 * fold + 0.35 * side - 0.29 * curl);
            let col = ink.lerp(f.base, algae) * (shade * (0.91 + 0.19 * flake + 0.079 * curl));
            let ix = m.v(at, roll, col, 1., shade);
            if row > 0 {
                let next = first + row as u32 * count + (k + 1) % count;
                m.quad(ix - count, next - count, next, ix);
            }
            if matches!(row, 5 | 11 | 17) && k % 2 == 0 && toward > 0.14 {
                let r = if row == 5 { 0.151 } else { 0.124 };
                m.block(at - lateral * q * r * 0.63, q * r);
            }
        }
    }
    let last = first + 18 * count;
    for k in 1..count - 1 {
        m.tri(first, first + k + 1, first + k);
        m.tri(last, last + k, last + k + 1);
    }
    for (height, r) in [(-0.19, 0.23), (0., 0.211), (0.16, 0.193), (0.30, 0.185)] {
        m.block(f.p + q * (f.n * 0.177 + f.v * height), q * r);
    }

    // Upper faces catch the light. Place the oldest fan on the top and
    // younger, spreading cabbage corals on alternating lower shoulders.
    let i = g.below(3);
    let (body, tip, lum) = tint(biome, i);
    let warm = match biome {
        3 => vec3(1., 0.68, 0.21),
        4 => vec3(1., 0.47, 0.49),
        5 => vec3(0.54, 0.96, 1.),
        2 => vec3(0.97, 0.79, 0.31),
        _ => vec3(0.97, 0.66, 0.71),
    };
    let source = Vec3::from(m.vtx[last as usize].p);
    let cap = Face {
        p: source,
        n: f.n,
        u: f.u,
        v: f.v,
        scale: q * g.range(0.35, 0.46),
        base: body.lerp(warm, 0.26),
        edge: tip.lerp(warm, 0.57),
        glow: lum * 0.96,
    };
    walls::tree(m, &cap, source, g);
    let sign = if g.chance(0.5) { 1i32 } else { -1 };
    for (row, shift) in [(6, sign), (12, -sign)] {
        let side = (count as i32 + shift * (count as i32 / 9 + g.below(3) as i32)) as u32 % count;
        let p = Vec3::from(m.vtx[(first + row * count + side) as usize].p);
        let n = (f.n * 0.72 + f.v * 0.84 + f.u * (shift as f32 * 0.31)).normalize();
        let u = f.v.cross(n).normalize();
        let twig = Face {
            p,
            n,
            u,
            v: n.cross(u),
            scale: q * g.range(0.143, 0.264),
            base: f.base,
            edge: f.edge,
            glow: f.glow * 0.85,
        };
        if row == 6 {
            twig.rosette(m, g, true);
        } else {
            twig.fronds(m, g, true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn planted_stacks_fit_bank_reservations_in_all_biomes() {
        let mut g = Rng::new(0x653335);
        for i in 0..91 {
            let n = vec3(g.sym(), g.range(-0.12, 0.78), 0.69).normalize();
            let u = Vec3::Y.cross(n).normalize();
            let p = vec3(g.sym() * 1023., -44., g.sym() * 1023.);
            let (base, edge, glow) = tint(i % 7, i % 3);
            let span = g.range(1.03, 3.4);
            let f = Face {
                p,
                n,
                u,
                v: n.cross(u),
                scale: (span * 0.90).min(1.78),
                base,
                edge,
                glow,
            };
            let mut m = Mesh::default();
            grow(&mut m, &f, &mut g, i % 7, base * 0.43);
            let bound = 1.17 * span + 0.15;
            assert!(m.idx.iter().all(|&ix| (ix as usize) < m.vtx.len()));
            assert!(m
                .vtx
                .iter()
                .all(|v| Vec3::from(v.p).distance(p) < bound && Vec3::from(v.n).is_normalized()));
            assert!(m.vtx.iter().any(|v| (Vec3::from(v.p) - p).dot(n) < -0.05));
            assert!(m
                .soft
                .iter()
                .chain(&m.blocks)
                .all(|&(a, r)| a.distance(p) + r <= bound));
        }
    }
}
