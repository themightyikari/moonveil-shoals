//! Relief is part of the rock itself. A strip has one tile owner and
//! uses neighbouring *survey* rings for its normals, even across a tile seam.
use super::*;
use crate::island::{botany, habitat};

fn color(c: u32) -> Vec3 {
    vec3((c >> 16) as f32, ((c >> 8) & 255) as f32, (c & 255) as f32) / 255.
}
#[derive(Clone, Copy)]
struct Palette {
    rock: Vec3,
    reef: Vec3,
    tip: Vec3,
    shell: Vec3,
    biome: usize,
}
impl Palette {
    fn new(p: Vec3, key: u64) -> Self {
        let biome = habitat::sample(p).dominant();
        let (stone, reef, tip, shell) = [
            (0x484165, 0x9a4ef8, 0x80fbea, 0xc4a4fe),
            (0x6c6258, 0xf85651, 0xffef99, 0xd6b987),
            (0x3b5853, 0x70bb7b, 0xe0ff96, 0xbcb57d),
            (0x533a48, 0xf25429, 0xffc253, 0xd38d54),
            (0x385262, 0x5e97fa, 0x86f4fe, 0xaaa4da),
            (0x353854, 0x308dd3, 0x52efd8, 0x987dcb),
            (0x625647, 0x32bab2, 0xe1fde1, 0xddbd7e),
        ][biome];
        let (polyp, rim, agate) = [
            (0x489fc9, 0x98ffbb, 0x58e8f3),
            (0xa04a8e, 0xff99e9, 0xc977ed),
            (0x9745c2, 0xc790ff, 0x8b9bff),
            (0xbf5556, 0xf5cb80, 0xe27690),
            (0x3686a8, 0xb1f4f5, 0x7c73f6),
            (0x4375ce, 0xe59eff, 0xff83eb),
        ][(world::mix(key) % 6) as usize];
        Self {
            rock: color(stone),
            reef: color(reef).lerp(color(polyp), 0.82),
            tip: color(tip).lerp(color(rim), 0.91),
            shell: color(shell).lerp(color(agate), 0.51),
            biome,
        }
    }
    fn pocket(mut self, phase: f32) -> Self {
        let tint = (0.5 + 0.5 * phase.cos()).powi(2);
        self.reef = self.reef.lerp(color(0x772e92), 0.71 * tint);
        self.tip = self.tip.lerp(color(0xffacd5), 0.81 * tint);
        self
    }
    fn stone(self, p: Vec3) -> Vec3 {
        let angle = p.x * 0.61 + p.z * 0.18;
        let seam = p.y * 2.17 + 0.36 * angle + 1.76 * (angle * 0.36).sin();
        let marbling = (0.5 + 0.5 * seam.cos()).powi(5);
        self.rock.lerp(self.shell, 0.17 * marbling) * (0.93 + 0.18 * (seam * 0.47).cos())
    }
}
fn owner(p: Vec3) -> (i32, i32) {
    ((p.x / 64.).floor() as i32, (p.z / 64.).floor() as i32)
}
fn grid(m: &mut Mesh, b: &Link, run: &Run, index: usize, last: usize, tint: Palette) {
    let rings = &run.rings;
    let edge = last + 1 == rings.len();
    for face in 0..2 {
        let first = m.vtx.len() as u32;
        for j in [index, last] {
            for i in 0..=WIDTH {
                let at = |k: usize, t: usize| rings[k].at(b.side, t, face);
                let p = at(j, i);
                let along = at((j + 1).min(rings.len() - 1), i) - at(j.saturating_sub(1), i);
                let across = at(j, (i + 1).min(WIDTH)) - at(j, i.saturating_sub(1));
                let n = along.cross(across).normalize_or(-Vec3::Y);
                let light = if face == 0 { 0.78 } else { 1.07 };
                m.v(
                    p,
                    if face == 0 { n } else { -n },
                    tint.stone(p) * light,
                    1.,
                    light.min(1.),
                );
            }
        }
        for i in 0..WIDTH as u32 {
            let a = first + i;
            let e = a + WIDTH as u32 + 1;
            if face == 0 {
                m.quad(a, e, e + 1, a + 1)
            } else {
                m.quad(a, a + 1, e + 1, e)
            }
        }
    }
    // Close both ends of the solid, leaving the vault itself open. These
    // rounded brows run along the actual scalloped outline of the ceiling.
    for terminal in [false, true] {
        if !(if terminal { edge } else { index == 0 }) {
            continue;
        }
        let k = if terminal { last } else { index };
        let normal = if terminal { b.axis } else { -b.axis };
        for row in 0..=5 {
            let t = row as f32 / 5.;
            for i in 0..=WIDTH {
                let p = rings[k].at(b.side, i, 0).lerp(rings[k].at(b.side, i, 1), t);
                let lift = 0.48 * (i as f32 * 1.96 + t * 9.2).sin();
                let n = (normal + Vec3::Y * (t - 0.4) + b.side * lift).normalize();
                let col = tint.stone(p) * (0.89 + 0.18 * t + 0.09 * lift);
                let v = m.v(p, n, col, 1., 0.76 + 0.23 * t);
                if row > 0 && i > 0 {
                    let a = v - WIDTH as u32 - 2;
                    if terminal {
                        m.quad(a, v - 1, v, a + 1)
                    } else {
                        m.quad(a, a + 1, v, v - 1)
                    }
                }
            }
        }
    }
    for i in [0, WIDTH] {
        let n = if i == 0 { -b.side } else { b.side };
        let a = m.vtx.len() as u32;
        for (k, face) in [(index, 0), (last, 0), (last, 1), (index, 1)] {
            let p = rings[k].at(b.side, i, face);
            m.v(p, n, tint.stone(p), 1., 0.71);
        }
        if i == 0 {
            m.quad(a, a + 3, a + 2, a + 1)
        } else {
            m.quad(a, a + 1, a + 2, a + 3)
        }
    }
}

fn rib(
    m: &mut Mesh,
    rocks: &mut Vec<(Vec3, f32)>,
    root: Vec3,
    run: Vec3,
    w: f32,
    tint: Palette,
    g: &mut Rng,
) {
    let spine = run.normalize();
    let side = spine.any_orthonormal_vector();
    let radial = side.cross(spine);
    let h = run.length();
    let phase = g.range(0., TAU);
    let folds = g.below(4) as f32 + 3.;
    let curve = radial * w * g.sym() * 0.58;
    let width = |t: f32| {
        w * (1. - 0.81 * t).powf(1.43)
            * (0.97 + 0.18 * (t * 12. + phase).cos() + 0.19 * (t * 6.2).cos())
    };
    let axis = |t: f32| {
        root + run * t + (curve + side * w * 0.21 * (t * 8.9 + phase).sin()) * (4. * t * (1. - t))
    };
    let n = if w > 0.29 { 14 } else { 10 };
    let rows = if h > 1.8 { 12 } else { 7 };
    for j in 0..=rows {
        let t = j as f32 / rows as f32;
        for k in 0..=n {
            let a = k as f32 * TAU / n as f32;
            let d = side * a.cos() + radial * a.sin();
            let flute = a * folds + phase + t * 2.5;
            let ridge = 0.83 + 0.12 * flute.cos() + 0.061 * (t * 17. + a * 3.).cos();
            let radius = if j == rows { 0.003 } else { width(t) * ridge };
            let p = axis(t) + d * radius;
            let along = radial * a.cos() - side * a.sin();
            let nrm = (d + along * (flute.sin() * 0.33) + spine * (w / h)).normalize();
            let band = 0.54 + 0.39 * t + 0.07 * (t * 15.3 + a).cos();
            let i = m.v(
                p,
                nrm,
                tint.rock.lerp(tint.shell, band),
                if w > 0.29 { 1. } else { 96. },
                0.58 + 0.41 * t,
            );
            if w <= 0.29 {
                m.motion([a.cos(), a.sin(), t, -5.]);
            }
            if j > 0 && k > 0 {
                let prev = i - n - 2;
                m.quad(prev, i - 1, i, prev + 1);
            }
        }
    }
    if w > 0.13 {
        let count = (h / (w * 0.78).max(0.17)).ceil().min(19.) as usize;
        for k in 0..=count {
            let t = k as f32 / count as f32;
            rocks.push((axis(t), width(t).max(0.075)));
        }
    }
}

// Tiered cup colonies grow out of the lower lip and ceiling. Mouth, gill
// curtain and pearl rim are distinct surfaces, all in local cap coordinates.
fn cup(m: &mut Mesh, root: Vec3, n: Vec3, size: f32, phase: f32, tint: Palette) {
    let u = n.any_orthonormal_vector();
    let w = n.cross(u);
    let rings = [
        (0.032, -0.14),
        (0.14, 0.41),
        (0.52, 0.53),
        (0.67, 0.78),
        (0.64, 0.88),
        (0.47, 0.79),
        (0.13, 0.61),
        (0.006, 0.58),
    ];
    let count = if size > 0.37 { 23 } else { 14 };
    for (j, &(r, h)) in rings.iter().enumerate() {
        let t = j as f32 / (rings.len() - 1) as f32;
        for i in 0..=count {
            let a = TAU * i as f32 / count as f32;
            let spoke = u * a.cos() + w * a.sin();
            let fold = 0.071 * (a * 6. + phase).sin() + 0.112 * (a * 3. - phase).cos();
            let p = root + size * (n * (h + fold * r) + spoke * r * (1. + fold) + u * 0.13 * t);
            let edge = j == 3 || j == 4;
            let normal = if j < 3 {
                spoke - n * 0.57
            } else if edge {
                n + spoke * 0.27
            } else {
                n - spoke * 0.43
            };
            let color = if edge {
                tint.tip
            } else {
                tint.rock.lerp(tint.reef, (0.47 + t * 0.53).min(1.))
            };
            let id = m.v(p, normal.normalize(), color, 98., 0.54 + t * 0.43);
            m.motion([r * a.cos(), r * a.sin(), t, -3.]);
            if j > 0 && i > 0 {
                let prev = id - count - 2;
                m.quad(prev, prev + 1, id, id - 1);
            }
        }
    }
}

// Small draping fronds use the same current and vein shading as cave flora.
fn blade(m: &mut Mesh, root: Vec3, reach: Vec3, tint: Palette, phase: f32) {
    let d = reach.normalize();
    let side = d.any_orthonormal_vector();
    let n = side.cross(d);
    for j in 0..=12 {
        let t = j as f32 / 12.;
        let wave = phase + t * 4.31;
        let bend = n * wave.sin() + side * wave.cos();
        let p = root + t * reach + bend * (0.092 * t);
        let width = (t * 3.1415927).sin().max(0.).sqrt() * 0.049 + 0.004;
        for k in -1..=1 {
            let x = k as f32;
            let q = p
                + side * ((x * width) * (1. + 0.16 * (t * 29. + phase).cos()))
                + n * (width * 0.41 * (1. - x.abs()));
            let ink = tint.reef.lerp(tint.tip, t * t * 0.81);
            let i = m.v(
                q,
                (n + side * (x * 0.44)).normalize(),
                ink,
                94.,
                1.6 + 0.4 * x,
            );
            m.motion([root.x, root.y, root.z, t]);
            if j > 0 && k > -1 {
                m.quad(i - 4, i - 3, i, i - 1);
            }
        }
    }
}

fn bloom(m: &mut Mesh, p: Vec3, n: Vec3, g: &mut Rng, tint: Palette, size: f32) {
    let u = n.any_orthonormal_vector();
    let w = n.cross(u);
    let phase = g.range(0., TAU);
    for j in 0..(3 + g.below(5)) {
        let a = j as f32 * 2.399963 + phase;
        let d = u * a.cos() + w * a.sin();
        let q = p + d * size * 0.093 - n * 0.061;
        let dir = (n + d * (0.27 + 0.12 * j as f32)).normalize();
        let height = if j == 0 {
            size
        } else {
            size * g.range(0.31, 0.81)
        };
        cup(m, q, dir, height, a, tint);
        if g.chance(0.53) {
            let extent = g.range(0.63, 1.56);
            blade(m, q, dir * (extent * size), tint, a);
        }
    }
}

// Nodules on silted ledges. Encrusting pearls use the same animation
// contract as the bright cave organisms in the coastal grottoes.
fn cobble(m: &mut Mesh, p: Vec3, n: Vec3, r: f32, tint: Palette, phase: f32, pearl: bool) {
    let rows = if pearl { 5 } else { 8 };
    let count = if pearl { 8 } else { 14 };
    let u = n.any_orthonormal_vector();
    let v = n.cross(u);
    for j in 0..=rows {
        let a = TAU * 0.5 * j as f32 / rows as f32;
        for i in 0..=count {
            let b = TAU * i as f32 / count as f32;
            let side = u * b.cos() + v * b.sin();
            let dir = n * a.cos() + side * a.sin();
            let fold = 0.75 * (b * 3. + phase).cos() + 0.31 * (b * 7. + phase + a * 4.).sin();
            let f = if pearl {
                1.
            } else {
                1. + 0.19 * a.sin() * fold
            };
            let q = p + dir * (r * f);
            let ink = if pearl {
                tint.tip.lerp(tint.reef, 0.41 - 0.36 * a.cos())
            } else {
                tint.rock.lerp(tint.shell, 0.19 + 0.16 * fold)
            };
            let id = m.v(
                q,
                dir,
                ink,
                if pearl { 95. } else { 1. },
                0.68 + 0.25 * a.cos(),
            );
            if i > 0 && j > 0 {
                let prev = id - count - 2;
                m.quad(prev, id - 1, id, prev + 1);
            }
        }
    }
}
fn skirt(
    m: &mut Mesh,
    rocks: &mut Vec<(Vec3, f32)>,
    q: Vec3,
    normal: Vec3,
    tint: Palette,
    g: &mut Rng,
) {
    let r = g.range(0.28, 0.81);
    let facing = normal.any_orthonormal_vector();
    let across = normal.cross(facing);
    let phase = g.range(0., TAU);
    for i in 0..(5 + g.below(5)) {
        let t = i as f32;
        let angle = t * 2.399963 + phase;
        let dir = facing * angle.cos() + across * angle.sin();
        let w = if i == 0 { r } else { r * g.range(0.18, 0.52) };
        // Keep the outer stones attached to the parent nodule even when
        // a steep ledge turns away underneath the cluster.
        let p = q + dir * r * (0.35 * t.sqrt()) - normal * w * 0.15;
        cobble(m, p, normal, w, tint, angle, false);
        if w > 0.16 {
            rocks.push((p, w));
        }
        if i == 0 && g.chance(0.63) {
            for j in 0..(4 + g.below(7)) {
                let tilt = 2.399963 * j as f32;
                let d = (normal
                    + (facing * tilt.cos() + across * tilt.sin()) * (0.21 * (j as f32).sqrt()))
                .normalize();
                let x = g.range(0.07, 0.19);
                cobble(m, p + d * (w * 0.95), d, w * x, tint, tilt, true);
            }
        }
    }
}
// Broken sheets of overhanging stone shield the outer face. The inner
// edge of each rim beds into the arch, while the raised lip carries cups.
fn overhang(
    m: &mut Mesh,
    ring: &Ring,
    b: &Link,
    normal: Vec3,
    tint: Palette,
    rocks: &mut Vec<(Vec3, f32)>,
    g: &mut Rng,
) {
    for layer in 0..3 {
        let (lo, hi) = match layer {
            0 => (1, 15),
            1 => (2 + g.below(4), 14),
            _ => (2, 10 + g.below(5)),
        };
        let count = (hi - lo) * 3;
        let a0 = g.range(0., TAU);
        let height = 0.13 + layer as f32 * 0.28;
        let rim = [
            (-0.12, -0.64),
            (0.34, -0.53),
            (0.83, -0.34),
            (1., 0.11),
            (0.77, 0.37),
            (0.32, 0.67),
            (-0.13, 0.77),
        ];
        for j in 0..=count {
            let u = j as f32 / count as f32;
            let s = j as f32 / 3.;
            let k = lo + s.floor() as usize;
            let edge = |face| {
                ring.at(b.side, k, face)
                    .lerp(ring.at(b.side, k + 1, face), s.fract())
            };
            let q = edge(0).lerp(edge(1), height + 0.053 * (a0 + 0.88 * s).sin());
            let w = (0.47 + 0.19 * (a0 + s * 1.59).sin() + 0.14 * (s * 4.7).cos())
                * ramp(0., 0.086, u.min(1. - u));
            let h = 0.11 + w * 0.69;
            let center = q + Vec3::Y * (0.14 * (s * 2.7 - a0).cos());
            for (i, &(x, y)) in rim.iter().enumerate() {
                let p = center + normal * (w * x) + Vec3::Y * (y * h);
                let n = (normal * (0.27 + x)
                    + Vec3::Y * (1.95 * y)
                    + b.side * (0.27 * (s * 1.7).cos()))
                .normalize();
                let v = m.v(
                    p,
                    n,
                    tint.stone(p).lerp(tint.shell, 0.09 * x + 0.13 * y + 0.1),
                    1.,
                    0.76 + y * 0.15,
                );
                if i > 0 && j > 0 {
                    let prev = v - rim.len() as u32 - 1;
                    if normal.dot(b.axis) > 0. {
                        m.quad(prev, prev + 1, v, v - 1)
                    } else {
                        m.quad(prev, v - 1, v, prev + 1)
                    }
                }
            }
            if w > 0.15 {
                rocks.push((center + normal * w * 0.43, h * 0.61));
                if j % 4 == 1 && g.chance(0.58) {
                    let dir = (normal + Vec3::Y * 0.78).normalize();
                    let arm = g.range(0.33, 0.67);
                    bloom(
                        m,
                        center + normal * w * 0.75 + Vec3::Y * h * 0.31,
                        dir,
                        g,
                        tint,
                        arm,
                    );
                }
            }
        }
    }
}
pub(super) fn draw(m: &mut Mesh, n: &Network, i: i32, j: i32, coarse: bool) -> Vec<(Vec3, f32)> {
    let mut rocks = Vec::new();
    let tile = (i, j);
    let lo = vec3(i as f32 * 64., 0., j as f32 * 64.);
    let hi = lo + 64.;
    for b in &n.links {
        if (b.a.max(b.b) + PAD).xz().cmplt(lo.xz()).any()
            || (b.a.min(b.b) - PAD).xz().cmpgt(hi.xz()).any()
        {
            continue;
        }
        // Keep the mineral seams continuous across tile and habitat boundaries.
        let palette = Palette::new(b.point(b.length * 0.5), b.key);
        for (r, run) in b.runs.iter().enumerate() {
            if coarse {
                // Merge up to four consecutive strips. Keep all arch samples
                // and end each batch at the exact ring shared with its next
                // tile, even if the adjacent tile is already fully detailed.
                let mut k = 0;
                while k + 1 < run.rings.len() {
                    if owner(run.rings[k].profile.center) != tile {
                        k += 1;
                        continue;
                    }
                    let mut last = k + 1;
                    while last < k + 4
                        && last + 1 < run.rings.len()
                        && owner(run.rings[last].profile.center) == tile
                    {
                        last += 1;
                    }
                    grid(m, b, run, k, last, palette);
                    k = last;
                }
                continue;
            }
            for (k, ring) in run.rings.iter().enumerate() {
                let f = ring.profile;
                if owner(f.center) != tile {
                    continue;
                }
                if k + 1 < run.rings.len() {
                    grid(m, b, run, k, k + 1, palette);
                }
                let mut g = Rng::new(world::mix(b.key ^ ((r as u64) << 32) ^ k as u64));
                let end = k == 0 || k + 1 == run.rings.len();
                let outward = if k == 0 { -b.axis } else { b.axis };
                let palette = palette.pocket(b.phase + 0.38 * k as f32 + 1.79 * r as f32);
                let mut growth = Rng::new(world::mix(
                    b.key ^ ((r as u64) << 32) ^ k as u64 ^ 0x946546837,
                ));
                if end || growth.chance(0.13) {
                    let x = 3 + growth.below(10);
                    let crown = ring.at(b.side, x, 1);
                    let slope = ring.at(b.side, x + 1, 1) - ring.at(b.side, x - 1, 1);
                    let axis = slope.cross(b.axis).normalize();
                    let grove = botany::ecology::grove(
                        world::active().seed,
                        crown,
                        axis,
                        &habitat::sample(crown),
                    );
                    botany::ledge(
                        m,
                        palette.biome,
                        crown,
                        axis,
                        growth.range(0.73, 1.41),
                        grove,
                        &mut growth,
                    );
                }
                if end {
                    let mut accents =
                        Rng::new(world::mix(b.key ^ ((r as u64) << 41) ^ k as u64 ^ 0xa9c));
                    overhang(m, ring, b, outward, palette, &mut rocks, &mut accents);
                    // Mineral curtains frame each mouth. Preserve at least
                    // two metres around the centreline for the swimmer.
                    for x in 1..WIDTH {
                        let width = g.range(0.137, 0.51);
                        let root = ring.at(b.side, x, 0);
                        let away = x.abs_diff(WIDTH / 2);
                        let length = if away < 4 {
                            g.range(0.36, 1.16)
                        } else {
                            g.range(0.64, 2.61)
                        };
                        let p = root + Vec3::Y * (0.26 + width) - outward * 0.063;
                        rib(
                            m,
                            &mut rocks,
                            p,
                            -Vec3::Y * (length + 0.39) + outward * (0.26 * g.sym()),
                            width,
                            palette,
                            &mut g,
                        );
                        if away > 2 && away < 7 && g.chance(0.73) {
                            bloom(
                                m,
                                root + Vec3::Y * 0.47,
                                (outward - Vec3::Y * 0.29).normalize(),
                                &mut g,
                                palette,
                                0.74,
                            );
                        }
                    }
                }
                let influence = (0.47 * (k as f32 * 0.39 + b.phase).sin() + 0.53).clamp(0., 1.);
                for s in [-1., 1.] {
                    let side = s * b.side;
                    let x = if s > 0. { 12 } else { 4 };
                    let root = ring.at(b.side, x, 0);
                    if !end && g.chance(0.2 + 0.43 * influence) {
                        let w = g.range(0.13, 0.38);
                        let drop = g.range(0.44, 2.4);
                        rib(
                            m,
                            &mut rocks,
                            root + Vec3::Y * 0.34,
                            -Vec3::Y * drop - side * 0.23,
                            w,
                            palette,
                            &mut g,
                        );
                        if g.chance(0.54) {
                            bloom(
                                m,
                                root,
                                (-Vec3::Y - side * 0.73).normalize(),
                                &mut g,
                                palette,
                                0.53,
                            );
                        }
                    }
                    let at = f.center + side * (f.width * g.range(0.51, 0.68));
                    let (floor, normal) = terrain::bed_contact(at.x, at.z);
                    if (floor.y - f.center.y).abs() > 4.6 {
                        continue;
                    }
                    if end || growth.chance(0.17 + 0.51 * influence) {
                        let base = f.center + side * f.width * growth.range(0.37, 0.54);
                        let (base, normal) = terrain::bed_contact(base.x, base.z);
                        skirt(m, &mut rocks, base, normal, palette, &mut growth);
                    }
                    if !end && g.chance(0.15 + 0.32 * influence) {
                        let h = g.range(0.42, 0.93);
                        bloom(m, floor, normal, &mut g, palette, h);
                    }
                    if end || (k % 7 == 2 && g.chance(0.41)) {
                        let grove = botany::ecology::grove(
                            world::active().seed,
                            floor,
                            normal,
                            &habitat::sample(floor),
                        );
                        botany::ledge(
                            m,
                            palette.biome,
                            floor,
                            normal,
                            g.range(0.63, 1.14),
                            grove,
                            &mut g,
                        );
                    }
                    // A few standing columns connect the actual ceiling and
                    // floor. Their bases disappear into the rock shoulders.
                    if !end && g.chance(0.081) {
                        let base = terrain::bed_contact(root.x, root.z).0 - Vec3::Y * 0.31;
                        if root.y - base.y > 1.4 {
                            let height = root + Vec3::Y * 0.2 - base;
                            let w = g.range(0.62, 0.93);
                            rib(m, &mut rocks, base, height, w, palette, &mut g);
                            rib(
                                m,
                                &mut rocks,
                                root + Vec3::Y * 0.23,
                                -height * 0.91,
                                w * 1.27,
                                palette,
                                &mut g,
                            );
                        }
                    }
                }
            }
        }
    }
    rocks
}
