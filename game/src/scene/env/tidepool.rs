//! Tropical Lagoon. Light-catching colonies climb the limestone on each
//! bank. All moving parts share their parent's root and the current field
//! in scenery_position, including the beads on the Caulerpa runners.
use super::*;
use glam::vec3 as v;

type Color = [f32; 3];
const GLASS: f32 = 12.;
const PLATE: f32 = 14.;
const TENDRIL: f32 = 15.;
const BUD: f32 = 16.;
const GOLDEN: f32 = 2.399963;

fn ray(a: f32) -> Vec3 {
    v(a.cos(), 0., a.sin())
}
fn sew(m: &mut Mb, k: u32, j: u32, i: u32, width: u32) {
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
            if first.col[3] != ROCK || first.pos[2] > -203. {
                continue;
            }
            let a = Vec3::from(first.pos);
            let b = Vec3::from(m.verts[t[1] as usize].pos);
            let c = Vec3::from(m.verts[t[2] as usize].pos);
            let lo = a.min(b).min(c).floor();
            let hi = a.max(b).max(c).floor();
            if hi.x < -22. || lo.x > 24. || hi.z < -274. {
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
        let mut y = lagoon_height(x, z);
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

// Colour variants use contrasting feet, tentacles and inflated end bulbs.
fn tissue(id: usize) -> [Color; 3] {
    [
        [0x731849, 0xee3857, 0xffb940],
        [0x133e55, 0x19baa6, 0xffe995],
        [0x95393c, 0xf28f2e, 0xffe391],
        [0x632657, 0xeb6190, 0xffd3b2],
        [0x2b2967, 0x5d95ba, 0x52efc7],
    ][id % 5]
        .map(hex)
}

// A bulb-tip anemone. The folded rim of a shallow muscular disc turns back
// into a dark central slit. Long tentacles ring the perimeter and shorter
// ones nestle between them towards the mouth.
fn sunburst(m: &mut Mb, p: Vec3, r: f32, kind: usize, a: f32, hero: bool) {
    let [base, body, tip] = tissue(kind);
    let slope = ray(a) * 0.142;
    let bed = |u: f32, b: f32| {
        let d = ray(b);
        let fold = (b * 6. + a).cos() + 0.42 * (b * 11. - a).sin();
        let width = u * (0.95 + 0.068 * fold);
        let y = 0.37 + 0.12 * u + u * u * (0.106 * fold + d.dot(slope));
        p + (d * width + Vec3::Y * y) * r
    };
    let n = if hero { 56 } else { 24 };
    for j in 0..=n {
        let b = j as f32 * TAU / n as f32;
        let d = ray(b);
        let rim = bed(1., b);
        let dark = mul3(base, 0.39);
        let vein = 0.73 + 0.21 * (b * 19. + a).cos();
        let slit = p + Vec3::Y * r * 0.357 + (d * ray(0.) * 0.128 + d * Vec3::Z * 0.042) * r;
        for (i, (q, normal, tint)) in [
            (p + (d * 0.39 - Vec3::Y * 0.27) * r, d, dark),
            (p + (d * 0.46 + Vec3::Y * 0.15) * r, d, base),
            (rim - (d * 0.12 + Vec3::Y * 0.13) * r, d, body),
            (rim - Vec3::Y * r * 0.05, d, body),
            (rim, Vec3::Y, mix3(body, tip, 0.64)),
            (bed(0.72, b), Vec3::Y, base),
            (bed(0.32, b), Vec3::Y, body),
            (slit + Vec3::Y * r * 0.073, Vec3::Y, tip),
            (slit, -d, dark),
            (p + Vec3::Y * 0.31 * r, Vec3::Y, dark),
        ]
        .into_iter()
        .enumerate()
        {
            let k = m.v(q, normal, mul3(tint, vein), TENDRIL, [0., 0., 0., 0.02]);
            sew(m, k, j, i as u32, 10);
        }
    }
    // Different growth forms share a common disc. Long waving tips,
    // blunt amber bulbs and narrow pink fingers have distinct silhouettes.
    let (reach, diameter, curl, bulb_scale) = [
        (1.07, 0.91, 0.84, 1.19),
        (1.43, 0.68, 1.49, 0.51),
        (0.81, 1.14, 0.67, 1.14),
        (1.19, 0.81, 1.34, 0.71),
        (0.97, 0.88, 1.1, 1.04),
    ][kind % 5];
    let count = if hero { 102 } else { 42 };
    for j in 0..count {
        let q = j as f32;
        let b = GOLDEN * q + a;
        let u = (0.045 + 0.94 * (q + 0.5) / count as f32).sqrt();
        let radial = ray(b);
        let cross = ray(b + TAU * 0.25);
        let root = bed(u, b);
        let length =
            r * reach * (0.42 + 0.27 * u + 0.16 * (q * 9.74).cos() + 0.096 * (b * 3.1).sin());
        let thick =
            r * diameter * if hero { 0.062 } else { 0.096 } * (1. + 0.17 * (q * 6.84).sin());
        let c = a + q * 9.333;
        let sway = a + 0.24 * q.sin() + 0.58 * u * b.cos();
        let speed = 1.43 + 0.09 * c.sin();
        let curve = |t: f32| {
            let hook = 0.21 * t.powi(3) * (c * 4.94).sin();
            let bend = curl * (0.14 * t * t + 0.21 * t * (c + t * 4.58).sin() + hook);
            let spread = 0.67 * u * u * t - 0.095 * t * t + (3.1 * t + c).cos() * 0.07 * t;
            root + length * (radial * spread + cross * bend + Vec3::Y * (t - 0.04))
        };
        let shaft = mix3(body, tip, 0.09 + 0.075 * c.cos());
        let bead = bulb_scale * (0.87 + 0.19 * (c * 3.71).cos());
        let bulb = mix3(tip, hex(0xfff8df), 0.15 + 0.13 * c.sin());
        let shade = |t: f32| {
            let belt = smoothstep(0.55, 0.69, t) * (1. - smoothstep(0.69, 0.79, t));
            let ring = mix3(shaft, base, 0.3 * belt);
            let color = mix3(
                mix3(base, ring, smoothstep(0., 0.51, t)),
                bulb,
                smoothstep(0.72, 0.90, t),
            );
            let pin = smoothstep(0.91, 0.99, t);
            mix3(
                color,
                mix3(hex(0xffefdb), body, 0.3 + 0.27 * c.cos()),
                pin * 0.69,
            )
        };
        let motion = |t: f32| [length * 0.27 * t * t, sway, speed, t.powi(4)];
        if hero {
            let path = [
                0., 0.15, 0.35, 0.52, 0.65, 0.72, 0.79, 0.87, 0.93, 0.977, 1.,
            ]
            .map(curve);
            let radii = [
                1.31,
                1.04,
                0.78,
                0.64,
                0.57,
                0.55,
                0.53 + 0.22 * bead,
                0.42 + 0.69 * bead,
                0.31 + 0.77 * bead,
                0.16 + 0.57 * bead,
                0.18,
            ]
            .map(|w| w * thick);
            tube(m, &path, &radii, 7, &shade, TENDRIL, &motion, true);
        } else {
            let path = [0., 0.27, 0.54, 0.7, 0.89, 1.].map(curve);
            let radii = [1.2, 0.79, 0.56, 0.52, 0.31 + 0.69 * bead, 0.21].map(|w| w * thick);
            tube(m, &path, &radii, 5, &shade, TENDRIL, &motion, true);
        }
    }
}

// Thin, folded Turbinaria dishes. A lower rolled skirt catches the grazing
// light and each small calyx has an ivory margin and a recessed centre.
fn rosette(m: &mut Mb, p: Vec3, r: f32, a: f32, kind: usize) {
    let color = hex([0x7854be, 0xb9489c, 0x6d66ce, 0x9657d9][kind % 4]);
    let rim = mix3(color, hex(0xffbeea), 0.88);
    let center = p + Vec3::Y * 0.22 * r;
    let petal = |b: f32, u: f32| {
        let fold = (b * 6. + a).sin() + 0.36 * (b * 13. - a).cos();
        let width = u * (0.94 + 0.112 * fold + 0.08 * (b * 3. + a).cos());
        let cup = 0.31 * u.powi(3) + 0.125 * fold * u * u + 0.17 * (b + a).cos() * u;
        center + (ray(b) * width + Vec3::Y * cup) * r
    };
    let deep = mul3(color, 0.27);
    for j in 0..=48 {
        let b = j as f32 * TAU / 48.;
        let wave = 0.86 + 0.15 * (b * 17. + a).cos();
        let rim_pos = petal(b, 1.);
        for (i, (q, n, c, g)) in [
            (p + (0.16 * ray(b) - 0.22 * Vec3::Y) * r, ray(b), deep, 0.),
            (
                center + r * (0.27 * ray(b) - Vec3::Y * 0.16),
                ray(b),
                deep,
                0.,
            ),
            (petal(b, 0.82) - Vec3::Y * r * 0.069, -Vec3::Y, color, 0.12),
            (rim_pos - Vec3::Y * r * 0.026, ray(b), rim, 0.78),
            (rim_pos, Vec3::Y, rim, 1.),
            (petal(b, 0.85), Vec3::Y, color, 0.24),
            (petal(b, 0.61), Vec3::Y, color, 0.04),
            (petal(b, 0.33), Vec3::Y, deep, 0.),
            (center, Vec3::Y, deep, 0.),
        ]
        .into_iter()
        .enumerate()
        {
            let k = m.v(q, n, mul3(c, wave), PLATE, [0., 0., 0., g]);
            sew(m, k, j, i as u32, 9);
        }
    }
    let gold = mix3(rim, hex(0xffefbc), 0.72);
    for j in 0..46 {
        let b = a + GOLDEN * j as f32;
        let u = 0.2 + 0.7 * ((j as f32 + 0.31) / 46.).sqrt();
        let q = petal(b, u);
        let axis = (Vec3::Y + ray(b) * 0.36).normalize();
        let edge = axis.any_orthonormal_vector();
        let side = axis.cross(edge);
        let h = 0.078 * r * (1. + 0.34 * b.sin());
        for i in 0..=5 {
            let t = i as f32 * TAU / 5.;
            let d = edge * t.cos() + side * t.sin();
            for (s, (amount, height, shade, tint, light)) in [
                (0.043, -0.035, d, color, 0.),
                (0.035, h / r, axis, gold, 0.9),
                (0., 0.022, axis, deep, 0.07),
            ]
            .into_iter()
            .enumerate()
            {
                let k = m.v(
                    q + (amount * d + height * axis) * r,
                    shade,
                    tint,
                    BUD,
                    [0., 0., 0., light],
                );
                sew(m, k, i, s as u32, 3);
            }
        }
    }
}

// Sea grapes grow from a clump of curved runners. Feed all vertices of a
// bead the displacement of its node to keep its attachment under current.
fn caulerpa(m: &mut Mb, p: Vec3, h: f32, a: f32) {
    let deep = hex(0x075657);
    let celery = hex(0x86df53);
    let mint = hex(0xb2ffd2);
    for s in 0..4 {
        let b = a + s as f32 * GOLDEN;
        let d = ray(b);
        let side = ray(b + TAU * 0.25);
        let size = h * (0.81 + 0.18 * b.sin());
        let axis = |t: f32| {
            p + size
                * (Vec3::Y * (t - 0.087)
                    + t * t * d * 0.47
                    + t * side * 0.166 * (b + t * 3.3).sin())
        };
        let state = |t: f32| [0.136 * size * t * t, a, 1.09, 0.07];
        let path: [Vec3; 9] = std::array::from_fn(|j| axis(j as f32 / 8.));
        tube(
            m,
            &path,
            &[0.015 * size; 9],
            5,
            &|t| mix3(deep, celery, t),
            GLASS,
            &state,
            true,
        );
        for j in 0..17 {
            let t = 0.16 + 0.84 * j as f32 / 16.;
            let dir = ray(b + j as f32 * GOLDEN);
            let r = size * (0.049 + 0.009 * (a + 6.9 * j as f32).sin()) * (1. - 0.47 * t.powi(5));
            let q = axis(t) + r * (dir * 0.81 + Vec3::Y * 0.15);
            let base = mix3(deep, celery, t * 0.84);
            let [w, phase, pace, _] = state(t);
            for i in 0..=6 {
                let n = ray(i as f32 * TAU / 6.);
                for (u, (v, shade, edge)) in [
                    (-1., deep, 0.02),
                    (-0.36, base, 0.18),
                    (0.51, celery, 0.44),
                    (1., mint, 0.88),
                ]
                .into_iter()
                .enumerate()
                {
                    let normal = Vec3::Y * v + n * (1_f32 - v * v).sqrt();
                    let k = m.v(q + r * normal, normal, shade, GLASS, [w, phase, pace, edge]);
                    sew(m, k, i, u as u32, 4);
                }
            }
        }
    }
}

// Broad blades with a pale central keel. Each taper is only a few
// centimetres wide. Grass on a sloping ledge roots blade by blade.
fn meadow(m: &mut Mb, cap: &Caps, x: f32, z: f32, size: f32, a: f32) {
    let moss = hex(0x074d48);
    let leaf = mix3(hex(0x63c763), hex(0xcdc456), 0.48 + 0.45 * a.sin());
    for j in 0..36 {
        let phase = j as f32 * GOLDEN + a;
        let dir = ray(phase);
        let shift = dir * size * 0.73 * ((j as f32 + 0.23) / 36.).sqrt();
        let root = cap.root(m, x + shift.x, z + shift.z) - Vec3::Y * 0.076;
        let h = size * (0.78 + 0.36 * (phase * 3.69).cos());
        let width = size * (0.047 + 0.012 * phase.sin());
        let b = a + 0.59 * phase.sin();
        for i in 0..8 {
            let t = i as f32 / 7.;
            let sway = 0.083 * (b + 5.8 * t).sin();
            let middle = root
                + (Vec3::Y * (t - 0.27 * t.powi(3))
                    + dir * 0.47 * t * t
                    + Vec3::X * (0.21 * t + t * sway))
                    * h;
            let side = ray(phase + t * 1.46);
            let n = side.cross(Vec3::Y);
            let tint = mix3(moss, leaf, t);
            for (k, f) in [-1_f32, 0., 1.].into_iter().enumerate() {
                let ridge = 1. - f.abs();
                let q = middle + (side * f + n * ridge * 0.30) * width * (1. - 0.94 * t.powi(4));
                let normal = (n + side * f * 0.4 + Vec3::Y * 0.43 * t).normalize();
                let c = mul3(tint, 0.86 + 0.33 * ridge + 0.16 * phase.cos());
                let at = m.v(q, normal, c, PLANT, [h * 0.33 * t * t, b, 0.994, 0.]);
                sew(m, at, i, k as u32, 3);
            }
        }
    }
}

// A cluster of tunicates with ivory siphons. Roots, lower boughs and
// the shallow sand apron all carry these thumb-sized colonies.
fn sea_squirts(m: &mut Mb, p: Vec3, d: Vec3, a: f32, r: f32) {
    let blood = hex(0x7e2149);
    let skin = mix3(hex(0xef5834), hex(0xda5ca4), 0.5 + 0.48 * a.sin());
    let ivory = hex(0xffdd94);
    for n in 0..6 {
        let b = a + n as f32 * GOLDEN;
        let side = ray(b);
        let dir = (Vec3::Y * 0.94 + side * 0.53 + d).normalize();
        let u = dir.any_orthonormal_vector();
        let w = dir.cross(u);
        let base = p + r * (side * 0.12 + 0.19 * d);
        let h = (0.66 + 0.30 * (b * 2.73).cos()) * r;
        for j in 0..=7 {
            let f = TAU * j as f32 / 7.;
            let radial = u * f.cos() + w * f.sin();
            let fold = 1. + 0.117 * (3. * f + a).cos();
            for (i, (t, width, normal, tint, glow)) in [
                (-0.23, 0.18, radial, blood, 0.04),
                (0.48, 0.214, radial, skin, 0.17),
                (0.86, 0.157, radial, skin, 0.25),
                (1., 0.146, dir, ivory, 0.91),
                (0.95, 0.079, dir, blood, 0.18),
                (0.62, 0., -radial, mul3(blood, 0.19), 0.),
            ]
            .into_iter()
            .enumerate()
            {
                let q = base + dir * (t * h) + radial * (width * r * fold);
                let k = m.v(q, normal, tint, BUD, [0., 0., 0., glow]);
                sew(m, k, j, i as u32, 6);
            }
        }
    }
}

// Submerged prop roots fork at many heights, each supported by a tapered
// trunk that continues above the surface. Fluting and overlapping folds
// in the bark leave shadows down the length of the trunk.
fn mangrove(m: &mut Mb, cap: &Caps, x: f32, z: f32, seed: f32) {
    let shadow = hex(0x2a1a27);
    let bark = hex(0x9c6041);
    let moss = hex(0x356b50);
    let size = 0.96 + 0.24 * seed.cos();
    let inward = -x.signum();
    let slope = v(inward * 0.42, 0., 0.36 * seed.cos());
    let crown = v(x, 8.65, z);
    let floor = cap.root(m, x, z).y.min(3.12) - 0.61;
    let spine = |t: f32| {
        let y = lerp(8.65, floor, t);
        let lean = 0.37 * (t * 6. + seed).sin() + 0.89 * t;
        v(x, y, z) + slope * lean + ray(seed + 1.18 * t) * t * t * 0.84
    };
    let trunk_radius =
        |t: f32| size * (0.49 + 0.15 * t + 0.61 * t.powi(4) + 0.077 * (t * 10. + seed).cos());
    for j in 0..=27 {
        let t = j as f32 / 27.;
        let p = spine(t);
        for i in 0..=32 {
            let a = TAU * i as f32 / 32.;
            let n = ray(a);
            let s = ray(a + TAU * 0.25);
            let groove = (a * 7. + t * 3.61 + seed).sin();
            let joint = (a * 13. + t * 2.61 - seed).cos();
            let ridge = (a * 4. - t * 2.2).cos();
            let q =
                p + n * trunk_radius(t) * (0.93 + 0.17 * groove + 0.071 * joint + 0.27 * ridge * t);
            let fleck = fbm3(q * 1.83, 3, 174);
            let bark_color = mix3(
                shadow,
                bark,
                saturate(0.41 + 0.17 * groove + 0.32 * joint + 0.19 * ridge),
            );
            let color = mix3(bark_color, moss, smoothstep(0.47, 0.72, fleck + 0.15 * t));
            let normal = (n + s * (0.73 * groove + 0.29 * joint) + Vec3::Y * t * 0.38).normalize();
            let k = m.v(q, normal, mul3(color, 0.58 + 0.67 * fleck), CORAL, [0.; 4]);
            sew(m, k, j, i, 33);
        }
    }
    let root_count = 5 + (seed * 1.6) as usize % 3;
    for i in 0..root_count {
        let a = i as f32 * GOLDEN + seed;
        let spread = v(inward * (1.98 + 1.79 * a.sin()), 0., 3.72 * a.cos()) * size;
        let tip = crown + spread;
        let foot = cap.root(m, tip.x, tip.z) - Vec3::Y * 0.34;
        let start = 0.26 + 0.38 * (0.5 + 0.5 * (a * 2.31 + seed).cos());
        let trunk = spine(start);
        let arm = foot - trunk;
        let d = ray(a + 1.79);
        let shoulder = trunk + arm * 0.34 + d * 0.76 + Vec3::Y * (0.66 + 0.38 * a.cos());
        let knee = trunk + arm * 0.78 + d * 0.37 + Vec3::Y * (0.72 + 0.81 * a.sin());
        let bend = |t: f32| {
            let u = 1. - t;
            let buckle = 0.13 * (a + 8. * t).cos() + 0.087 * (5. * a + 18. * t).sin();
            trunk * u * u * u
                + shoulder * 3. * u * u * t
                + knee * 3. * u * t * t
                + foot * t * t * t
                + ray(a) * buckle
        };
        let path: [Vec3; 19] = std::array::from_fn(|j| bend(j as f32 / 18.));
        let widths: [f32; 19] = std::array::from_fn(|j| {
            let t = j as f32 / 18.;
            (0.33 - 0.26 * t + 0.043 * (t * 15. + a).sin() + 0.147 * t.powi(7)) * size
        });
        let paint = |t: f32| {
            let warm = mix3(shadow, bark, 0.46 + 0.22 * (t * 24. + a).sin());
            mix3(warm, moss, 0.67 * smoothstep(0.47, 0.92, t))
        };
        tube(m, &path, &widths, 9, &paint, CORAL, &|_| [0.; 4], true);
        // Small, encrusting colonies collect on the lee side of elbows.
        let site = 9 + i % 6;
        let side = v(inward, 0., 0.);
        sea_squirts(
            m,
            path[site] + side * widths[site] * 0.72,
            side,
            a,
            0.43 * size,
        );
        if i % 2 == 0 {
            sea_squirts(m, foot + Vec3::Y * 0.32, ray(a), a + 1.48, 0.51 * size);
        }
        for j in 0..5 {
            let b = j as f32 * GOLDEN + seed;
            let origin = path[4 + j * 2];
            let d = ray(a + b);
            let end = origin + d * (1.47 + 0.83 * b.cos());
            let target = if j == 1 {
                origin - Vec3::Y * (0.89 + 0.43 * b.sin()) + d * 0.29
            } else {
                cap.root(m, end.x, end.z) - Vec3::Y * 0.32
            };
            let curve: [Vec3; 10] = std::array::from_fn(|k| {
                let t = k as f32 / 9.;
                let arch = 4. * t * (1. - t);
                origin.lerp(target, t)
                    + arch * (d * (0.42 + 0.16 * (t * 11. + b).sin()) + Vec3::Y * 0.31)
            });
            let w = [
                0.139, 0.118, 0.099, 0.083, 0.069, 0.046, 0.042, 0.039, 0.033, 0.025,
            ];
            tube(m, &curve, &w, 5, &paint, CORAL, &|_| [0.; 4], true);
            for k in 0..2 {
                let q = curve[4 + 2 * k];
                let adj = ray(b + k as f32 * 3.36);
                let target = q + (adj * 0.32 - Vec3::Y) * (0.69 + 0.46 * (a + 2. * b).sin());
                let fork = [q, q + adj * 0.22, q.lerp(target, 0.59) + d * 0.21, target];
                tube(
                    m,
                    &fork,
                    &[0.046, 0.028, 0.016, 0.006],
                    4,
                    &paint,
                    CORAL,
                    &|_| [0.; 4],
                    true,
                );
            }
        }
    }
}

// The projected extents are part of the layout, not a distance cull.
// Gently taper only the last few centimetres of a branch that could lean
// into a reserved lane under the strongest cross-current.
fn reserve(m: &mut Mb, start: usize, x: f32, z: f32) {
    fn soften(t: f32, lo: f32, hi: f32) -> f32 {
        let d = 0.29;
        if t < lo + d {
            lo + d * d / (lo + 2. * d - t)
        } else if t > hi - d {
            hi - d * d / (t - hi + 2. * d)
        } else {
            t
        }
    }
    let (left, right, back, front): (f32, f32, f32, f32) = if x < -10. {
        (-23., -9.38, -269., -206.)
    } else if x > 12.7 {
        (12.79, 23., -269., -206.)
    } else if z < -256.5 {
        (-11.4, 12.5, -269., -257.1)
    } else if z < -243.5 {
        (-13., -9.36, -257.12, -242.6)
    } else if z < -236. {
        if x < 0. {
            (-13., -3.22, -243.15, -236.24)
        } else {
            (3.17, 7.05, -243.15, -236.24)
        }
    } else if z < -229.6 {
        if x < 0. {
            (-13., -7.65, -236.35, -229.18)
        } else {
            (7.52, 13.8, -234.68, -229.18)
        }
    } else if x < 0. {
        (-14., -3.21, -229.44, -206.)
    } else {
        (3.18, 14., -228.64, -206.)
    };
    for a in &mut m.verts[start..] {
        let w = a.sway[0];
        let eye = smoothstep(-226.79, -227.79, a.pos[2]);
        let min_x = if x > 0. && z > -229. {
            left.max(3.18 + 1.11 * eye)
        } else {
            left
        };
        a.pos[0] = soften(a.pos[0], min_x + w * 0.68, right - w * 2.08);
        a.pos[2] = soften(a.pos[2], back + w * 0.30, front - w * 0.30);
    }
}

// Flourishing leathery lobes meet in a cupped cushion at the inner
// edge of each front shelf. These low colonies are the transition from
// sparse beach grasses into the taller anemone crowns.
fn cushion(m: &mut Mb, p: Vec3, r: f32, a: f32) {
    let wine = hex(0x751e55);
    let rust = hex(0xce6a40);
    let green = hex(0x328876);
    let yellow = hex(0xffbb58);
    for j in 0..=72 {
        let b = j as f32 * TAU / 72.;
        let dir = ray(b);
        for (i, (u, y, t)) in [
            (0.48, -0.38, 0.08),
            (0.54, -0.02, 0.17),
            (0.69, 0.08, 0.23),
            (0.84, 0.16, 0.39),
            (0.79, 0.24, 0.28),
            (0.83, 0.31, 0.62),
            (0.93, 0.39, 0.72),
            (0.8, 0.45, 0.89),
            (0.67, 0.38, 0.41),
            (0.59, 0.28, 0.52),
            (0.41, 0.27, 0.21),
            (0., 0.27, 0.08),
        ]
        .into_iter()
        .enumerate()
        {
            let lobe = (b * 11. + a + y * 2.).sin();
            let curl = (b * 5. + a - y * 2.).cos();
            let pore = (b * 23. - y * 24. + a).sin();
            let width = u * (1. + 0.09 * lobe + 0.089 * curl + 0.038 * pore);
            let pos = p + (dir * width + Vec3::Y * (y + u * (0.087 * curl + 0.036 * pore))) * r;
            let n = (dir + Vec3::Y * (2. * t - 0.76) + ray(b + 1.57) * 0.29 * lobe).normalize();
            let pigment = mix3(
                mix3(wine, rust, t),
                green,
                smoothstep(-0.47, 0.34, curl + 0.55 * lobe),
            );
            let pale = smoothstep(0.69, 0.92, t + 0.13 * pore);
            let color = mix3(mul3(pigment, 0.73 + 0.22 * pore), yellow, pale);
            let k = m.v(pos, n, color, PLATE, [0., 0., 0., 0.36 * pale]);
            sew(m, k, j, i as u32, 12);
        }
    }
}

// Coin-shaped Halimeda segments grow end to end. Veins fold the plates
// slightly towards the light. Each stack bends as a single blade.
fn coins(m: &mut Mb, p: Vec3, r: f32, a: f32) {
    let stem = hex(0x175655);
    let jade = hex(0x84c54b);
    let edge = hex(0xc4ebb5);
    for i in 0..6 {
        let b = a + GOLDEN * i as f32;
        let dir = ray(b);
        let h = r * (0.81 + 0.25 * (b * 3.14).sin());
        let stalk = |t: f32| p + h * (Vec3::Y * (t - 0.054) + dir * (0.25 * t + 0.33 * t * t));
        for j in 0..6 {
            let t = j as f32 / 6.;
            let n = ray(b + 0.44 + 0.75 * t);
            let side = n.cross(Vec3::Y);
            let point = |u: f32| stalk(t + u / 6.);
            let mid = point(0.54) + n * h * 0.041;
            let color = mix3(stem, jade, 0.31 + 0.63 * t);
            let sway = |u: f32| [h * 0.19 * (t + u / 6.).powi(2), a, 1.08, 0.11];
            let k = m.v(mid, n, color, PLANT, sway(0.54));
            for v in 0..=10 {
                let angle = TAU * v as f32 / 10.;
                let u = 0.47 + 0.59 * angle.cos();
                let w = (0.088 + 0.048 * u) * angle.sin();
                let q = point(u) + side * w * h;
                let norm = (n + side * w * 4.).normalize();
                let c = mix3(color, edge, saturate((u - 0.66) * 1.96));
                let qid = m.v(q, norm, c, PLANT, sway(u));
                if v > 0 {
                    m.tri(k, qid - 1, qid);
                }
            }
        }
    }
}

fn shallows(m: &mut Mb, cap: &Caps) {
    for (i, (x, z, r)) in [
        (-3.61, -229.23, 0.68),
        (-3.84, -229.05, 0.78),
        (-4.09, -228.91, 0.82),
        (4.45, -228.38, 0.86),
        (4.68, -228.04, 0.93),
        (5.26, -227.86, 0.88),
        (-7.96, -230.86, 0.83),
        (-7.94, -231.41, 0.78),
        (7.87, -231.33, 0.73),
        (7.91, -233.67, 0.64),
        (-5.17, -237.86, 0.86),
        (-4.84, -238.14, 0.55),
        (4.58, -237.76, 0.68),
        (4.31, -237.41, 0.61),
        (-5.86, -225.52, 0.57),
        (-5.42, -226.62, 0.55),
        (6.41, -226.84, 0.79),
        (8.28, -227.17, 0.47),
        (-4.81, -215.89, 0.73),
        (-5.06, -215.41, 0.86),
        (4.89, -215.02, 0.81),
        (4.44, -215.71, 0.64),
        (-6.27, -238.94, 0.72),
        (6.19, -237.62, 0.84),
        (12.98, -247.87, 0.72),
        (-11.86, -243.74, 0.66),
        (-12.7, -225.27, 0.98),
    ]
    .into_iter()
    .enumerate()
    {
        let first = m.verts.len();
        let phase = i as f32 * GOLDEN;
        let root = cap.root(m, x, z);
        let side = ray(phase);
        coins(m, root, r, phase);
        let foot = cap.root(m, x + 0.23 * side.x, z + 0.23 * side.z);
        sea_squirts(m, foot, side, phase, r * 0.53);
        reserve(m, first, x, z);
    }
}

pub(super) fn build(m: &mut Mb, seed: u64) {
    let cap = Caps::new(m);
    let mut rng = Rng::new(seed ^ 0xb2a691);
    let begin = m.idx.len();

    // Stilt roots continue into the distance on each bank. Keep open
    // windows between them so the shafts remain visible under the trees.
    for (x, z) in [
        (-15.9, -213.4),
        (16.41, -217.81),
        (-15.75, -225.2),
        (17.9, -224.17),
        (-15.36, -237.72),
        (16.52, -234.18),
        (-16.87, -250.14),
        (17.71, -244.82),
        (-15.3, -262.36),
        (16.92, -260.11),
    ] {
        let start = m.verts.len();
        mangrove(m, &cap, x, z, rng.range(0., TAU));
        reserve(m, start, x, z);
    }

    // Main gardens form two loose arcs rather than a regular line. Where
    // the inner shelves tail off, a soft coral cushion replaces bare rock.
    let crowns = [
        (-6.97, -226.46, 0.93, 0),
        (7.08, -226.54, 1.14, 1),
        (-9.38, -233.2, 1.17, 2),
        (9.64, -232.31, 1.09, 3),
        (-7.37, -239.24, 1.37, 1),
        (6.19, -238.98, 1.09, 0),
        (-4.96, -228.42, 1.07, 3),
        (5.14, -228.13, 1.18, 2),
        (-6.11, -217.96, 1.22, 4),
        (5.28, -216.34, 1.35, 0),
        (-11.55, -245.27, 1.59, 3),
        (13.9, -245.3, 1.36, 1),
        (-12.85, -255.3, 1.45, 2),
        (12.9, -253.46, 1.31, 4),
    ];
    for (i, (x, z, size, kind)) in crowns.into_iter().enumerate() {
        let start = m.verts.len();
        let a = rng.range(0., TAU);
        let p = cap.root(m, x, z);
        if p.y > 4.51 {
            continue;
        }
        let forward = if x < 0. { 0.41 } else { 2.63 };
        let face = ray(forward);
        let tangent = face.cross(Vec3::Y);
        let mut foot = p;
        if i >= 6 {
            cushion(m, p, size * 1.41, a);
            foot.y += size * 0.32;
        }
        sunburst(m, foot, size, kind, a, true);
        for sign in [-1., 1.] {
            let site = p + size * (tangent * 1.48 * sign + 0.37 * face);
            let root = cap.root(m, site.x, site.z);
            let tint = if sign > 0. { kind + 2 } else { kind + 1 };
            sunburst(m, root, size * rng.range(0.42, 0.64), tint, a + sign, false);
        }
        // Plates face toward open water, tucked under the outer crown.
        for j in 0..3 {
            let b = forward + (j as f32 - 1.) * 0.65;
            let f = p + ray(b) * size * (1.04 + 0.19 * (a + b).cos());
            let root = cap.root(m, f.x, f.z);
            rosette(m, root, size * (0.63 + 0.18 * (b + a).sin()), a + b, i + j);
        }
        let trailing = p - size * (0.88 * face + 0.83 * tangent);
        let root = cap.root(m, trailing.x, trailing.z);
        caulerpa(m, root, size * 1.66, a);
        reserve(m, start, x, z);
    }

    // Pockets of yellow, mint and shrimp-pink polyp heads grow between
    // taller colonies. Each cluster follows the true bed independently.
    let pockets = [
        (-5.92, -225.43, 0.56),
        (-7.18, -227.81, 0.64),
        (-8.66, -225.88, 0.72),
        (-5.47, -227.87, 0.71),
        (5.96, -226.76, 0.72),
        (7.16, -225.21, 0.55),
        (6.53, -227.61, 0.81),
        (8.91, -226.64, 0.66),
        (-8.57, -231.17, 0.86),
        (-8.98, -234.96, 0.83),
        (9.28, -230.74, 0.73),
        (8.57, -233.69, 0.77),
        (-5.61, -238.55, 0.86),
        (-6.78, -237.86, 0.75),
        (-8.97, -238.28, 0.97),
        (5.63, -237.46, 0.69),
        (4.43, -238.81, 0.57),
        (6.52, -240.36, 0.52),
        (-13.84, -221.48, 1.25),
        (13.73, -224.64, 1.36),
        (-13.48, -231.11, 1.26),
        (14.73, -230.8, 1.12),
        (-11.48, -241.27, 1.25),
        (13.13, -241.34, 0.81),
        (-13.73, -247.57, 1.23),
        (14.66, -249.56, 1.13),
        (-10.73, -252.58, 0.92),
        (13.27, -256.16, 0.89),
        (-7.58, -259.84, 1.23),
        (-4.27, -261.62, 1.22),
        (1.73, -260.61, 1.46),
        (7.47, -259.25, 1.41),
        (-8.12, -211.9, 1.08),
        (8.64, -211.61, 1.37),
        (-9.46, -218.24, 1.37),
        (10.26, -215.97, 1.14),
    ];
    for (i, (x, z, r)) in pockets.into_iter().enumerate() {
        let start = m.verts.len();
        let p = cap.root(m, x, z);
        if p.y > 4.94 {
            continue;
        }
        let a = rng.range(0., TAU);
        sunburst(m, p, r, i * 3, a, false);
        let q = p + ray(a) * r;
        let foot = cap.root(m, q.x, q.z);
        rosette(m, foot, 0.72 * r, a, i + 1);
        if i % 2 == 0 {
            let q = p - ray(a) * (1.14 * r);
            let foot = cap.root(m, q.x, q.z);
            caulerpa(m, foot, r * 1.25, a + 1.19);
        }
        reserve(m, start, x, z);
    }

    // Grass follows the slopes back to the pale sand. Longer eelgrass in
    // the distance and smaller blades in front keep the aisle readable.
    for (x, z, r, _) in crowns {
        for j in 0..5 {
            let b = j as f32 * GOLDEN + x;
            let w = rng.range(1.08, 2.29) * r;
            let at = m.verts.len();
            let size = rng.range(0.57, 1.12) * r;
            meadow(m, &cap, x + b.cos() * w, z + b.sin() * w, size, b);
            reserve(m, at, x, z);
        }
    }
    for (x, z, r) in pockets {
        let at = m.verts.len();
        let b = rng.range(0., TAU);
        meadow(m, &cap, x + 0.63 * b.sin(), z + 0.61 * b.cos(), 1.21 * r, b);
        reserve(m, at, x, z);
    }
    for side in [-1., 1.] {
        for j in 0..15 {
            let x = side * rng.range(13.71, 16.48);
            let z = -210.7 - j as f32 * 3.83;
            let at = m.verts.len();
            meadow(m, &cap, x, z, rng.range(1.23, 1.95), z * 0.77);
            reserve(m, at, x, z);
        }
    }
    shallows(m, &cap);
    debug_assert!((m.idx.len() - begin) / 3 <= 942_000);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tidepool_keeps_the_strait_and_tide_arch_clear_in_full_current() {
        let mut m = Mb {
            verts: vec![],
            idx: vec![],
        };
        build(&mut m, 41);
        assert!(m.idx.len() / 3 <= 942_000);
        assert!(m.idx.iter().all(|&i| (i as usize) < m.verts.len()));
        for a in &m.verts {
            let p = Vec3::from(a.pos);
            assert!(p.is_finite() && Vec3::from(a.nrm).is_normalized());
            let w = a.sway[0];
            let x0 = p.x - 0.68 * w;
            let x1 = p.x + 2.08 * w;
            let z0 = p.z - 0.30 * w;
            let z1 = p.z + 0.30 * w;
            assert!(z1 < -244. || x1 < -2.7 || x0 > 2.7, "strait {p:?}");
            assert!(
                z1 < -254. || z0 > -236. || x1 < 7.4 || x0 > 12.4,
                "arch {p:?}"
            );
            assert!(
                z1 < -256.5 || z0 > -243.5 || x1 < -9. || x0 > 9.,
                "boat {p:?}"
            );
            for (x, z) in [(-4.3_f32, -232.8_f32), (4.1, -232.)] {
                let distance = (x - x.clamp(x0, x1)).hypot(z - z.clamp(z0, z1));
                assert!(distance > 3., "reserved shore {p:?}");
            }
        }
    }
}
