//! Materials and swept profiles used only by the four new underwater sites.
//! Offsets are in world metres. No rigid prop is repeated as a whole mesh.
use super::*;
use crate::island::clearance;
use std::f32::consts::PI;

#[derive(Clone, Copy)]
struct Skin {
    style: f32,
    emission: f32,
    flex: f32,
}
const STONE: Skin = Skin {
    style: 22.,
    emission: 0.,
    flex: 0.,
};
const BRASS: Skin = Skin {
    style: 31.,
    ..STONE
};
const BONE: Skin = Skin {
    style: 30.,
    emission: 0.16,
    ..STONE
};
fn living(glow: f32, bend: f32) -> Skin {
    Skin {
        style: 0.,
        emission: glow,
        flex: bend,
    }
}
fn lantern(glow: f32, bend: f32) -> Skin {
    Skin {
        style: -1.,
        emission: glow,
        flex: bend,
    }
}
fn rgb(c: u32) -> Vec3 {
    vec3((c >> 16) as f32, ((c >> 8) & 255) as f32, (c & 255) as f32) / 255.
}
fn point(m: &mut Mesh, p: Vec3, n: Vec3, tone: Vec3, skin: Skin) {
    let n = n.normalize_or(Y);
    if skin.style > 0. {
        m.v(p, n, tone, 4.25, 0.97);
        m.motion([skin.style, 0., 0., skin.emission]);
    } else {
        m.v(p, n, tone, 6., 0.94);
        m.motion([
            skin.flex,
            if skin.style < 0. { 776. } else { 1.35 },
            0.27,
            skin.emission,
        ]);
    }
}
fn link(m: &mut Mesh, base: u32, n: u32) {
    for i in 0..n {
        let a = base + i;
        let b = base + (i + 1) % n;
        m.quad(a - n, b - n, b, a);
    }
}
fn drop(m: &mut Mesh, p: Vec3, up: Vec3, r: Vec3, ink: Vec3, skin: Skin, n: u32) {
    let up = up.normalize_or(Y);
    let a = up.any_orthonormal_vector();
    let b = up.cross(a);
    let rows = n / 2 + 1;
    for j in 0..=rows {
        let k = m.vtx.len() as u32;
        let t = (j as f32 / rows as f32 - 0.5) * PI;
        let (h, w) = t.sin_cos();
        for i in 0..n {
            let (s, c) = (TAU * i as f32 / n as f32).sin_cos();
            let pos = p + a * (r.x * w * c) + b * (r.z * w * s) + up * (h * r.y);
            let norm = a * (w * c / r.x) + b * (w * s / r.z) + up * (h / r.y);
            point(m, pos, norm, ink * (0.89 + 0.14 * h + 0.041 * s), skin);
        }
        if j > 0 {
            link(m, k, n)
        }
    }
}
// Parallel transport avoids snapping the light along ridges of curved ribs.
fn sweep(m: &mut Mesh, n: u32, steps: u32, skin: Skin, sample: impl Fn(f32) -> (Vec3, f32, Vec3)) {
    let mut last = None;
    for j in 0..=steps {
        let k = m.vtx.len() as u32;
        let t = j as f32 / steps as f32;
        let (p, r, c) = sample(t);
        let (lo, rl, _) = sample((t - 0.012).max(0.));
        let (hi, rh, _) = sample((t + 0.012).min(1.));
        let axis = (hi - lo).normalize_or(Y);
        let a = last.map_or_else(
            || axis.any_orthonormal_vector(),
            |v: Vec3| (v - axis * axis.dot(v)).normalize_or(axis.any_orthonormal_vector()),
        );
        last = Some(a);
        let b = axis.cross(a);
        let bevel = (rl - rh) / hi.distance(lo).max(0.00001);
        for i in 0..n {
            let (s, f) = (i as f32 * TAU / n as f32).sin_cos();
            let side = a * f + b * s;
            let mut paint = skin;
            paint.flex *= t * t;
            point(
                m,
                p + side * r,
                side + axis * bevel,
                c * (0.93 + 0.069 * f),
                paint,
            );
        }
        if j > 0 {
            link(m, k, n);
        }
        if j == 0 || j == steps {
            let face = m.vtx.len() as u32;
            point(m, p, if j == 0 { -axis } else { axis }, c, skin);
            for i in 0..n {
                m.tri(face, k + i, k + (i + 1) % n);
            }
        }
    }
}
fn limb(m: &mut Mesh, path: [Vec3; 3], r: [f32; 2], color: Vec3, skin: Skin) {
    let [a, b, c] = path;
    sweep(m, 10, 12, skin, |t| {
        (
            a.lerp(b, t).lerp(b.lerp(c, t), t),
            r[0] * (1. - t) + r[1] * t,
            color * (0.82 + 0.18 * t),
        )
    });
}
fn pebble(m: &mut Mesh, q: Vec3, r: f32, ink: Vec3, glow: f32) {
    drop(m, q, Y, vec3(1., 0.84, 1.) * r, ink, living(glow, 0.), 8);
}
// Fluted bivalves knitted into mussel banks and sessile feather worms.
fn vent_clump(m: &mut Mesh, p: Vec3, up: Vec3, r: f32, g: &mut Rng, cold: bool) {
    let a = up.any_orthonormal_vector();
    let b = up.cross(a);
    let base = if cold { rgb(0x324776) } else { rgb(0x775292) };
    let lip = if cold { rgb(0xf9c48b) } else { rgb(0x41dddc) };
    let plume = if cold { rgb(0xf4401a) } else { rgb(0xfc6f98) };
    let phase = g.range(0., TAU);
    for j in 0..15 {
        let t = j as f32 / 15.;
        let (s, c) = (phase + j as f32 * 2.39).sin_cos();
        let d = a * s + b * c;
        let size = g.range(0.17, 0.32) * (1. - t * 0.46) * r;
        let anchor = p + d * (t.sqrt() * r * 0.31);
        let dir = (up + d * g.range(0.14, 0.87)).normalize();
        let x = anchor + dir * size * 0.44;
        if j % 4 == 0 {
            let end = x + dir * size * 1.61;
            let top = end + dir * size * 0.35;
            limb(
                m,
                [anchor - up * 0.037, x + up * size * 0.46, end],
                [size * 0.139, size * 0.12],
                rgb(0xddbaa6),
                BONE,
            );
            for k in 0..7 {
                let (u, v) = (TAU * k as f32 / 7.).sin_cos();
                let radial = (a * u + b * v) * size;
                limb(
                    m,
                    [
                        end,
                        top + radial * 0.14,
                        top + radial * 0.44 + dir * size * 0.16,
                    ],
                    [0.083 * size, 0.012 * size],
                    plume,
                    living(0.49, 0.021),
                );
            }
        } else {
            let cross = d.cross(up);
            for f in [-1., 1.] {
                drop(
                    m,
                    x + cross * size * f * 0.061,
                    dir,
                    vec3(0.17, 0.65, 0.21) * size,
                    base.lerp(lip, g.range(0.03, 0.55)),
                    BONE,
                    8,
                );
            }
            drop(
                m,
                x + dir * size * 0.41,
                dir,
                vec3(0.16, 0.23, 0.18) * size,
                lip,
                living(0.24, 0.),
                8,
            );
        }
    }
}

pub(super) fn build(parent: &mut Mesh, s: Site, g: &mut Rng) {
    let mut out = Mesh::default();
    let m = &mut out;
    match s.kind {
        0 => chimneys(m, s, g),
        1 => twilight(m, s, g),
        2 => courtyard(m, s, g),
        _ => skeleton(m, s, g),
    }
    scavengers(m, s, g);
    let offset = parent.vtx.len() as u32;
    parent.idx.extend(m.idx.iter().map(|i| i + offset));
    parent.vtx.append(&mut m.vtx);
    parent.features.append(&mut m.features);
    parent.soft.append(&mut m.soft);
    parent.blocks.append(&mut m.blocks);
}

// A collapsed black smoker is an asymmetric shell. A failed section on
// the seaward side exposes concentric bands and the oxidized lining.
fn chimneys(m: &mut Mesh, s: Site, g: &mut Rng) {
    let mirror = if g.chance(0.5) { 1. } else { -1. };
    let ore = rgb(0x382e3c);
    let cream = rgb(0xf9dac1);
    let oxide = rgb(0xd26932);
    let sulfur = rgb(0xfbaa2b);
    let sulphide = rgb(0x31535d);
    let mut stacks = vec![
        (-1.31, 0.89, g.range(5.4, 6.52), 1.98),
        (1.76, -0.52, g.range(2.1, 3.2), 1.28),
        (2.54, 2.51, g.range(3.43, 4.51), 1.06),
        (-3.52, -1.26, 1.5, 0.84),
    ];
    if g.chance(0.52) {
        stacks.push((0.55, 3.51, 1.45, 0.74));
    }
    for (k, (x, z, h, r)) in stacks.into_iter().enumerate() {
        let root = s.floor(x * mirror, z) - Y * 0.57;
        let pitch = s.x * g.range(-0.13, 0.12) + s.z * g.range(0., 0.074);
        let phase = g.range(0., TAU);
        let face = g.sym() * 0.53 + 0.15;
        let err = if k == 0 { 0.44 } else { g.range(0.09, 0.38) };
        let column = |a: f32, t: f32, inner: bool| {
            let (sn, cs) = a.sin_cos();
            let d = s.x * sn - s.z * cs;
            let ridge = (a * 8. + phase + 2. * t).cos();
            let broken = ((a - face).cos().max(0.)).powi(9);
            let cut = err * broken + 0.042 * (3. * a + phase).cos() + 0.045 * (11. * a).sin();
            let u = t - (cut * t.powi(6));
            let height = (h + 0.57) * u;
            let neck = 0.67 + (1. - u).powi(3) * 0.47 + 0.12 * (u * 6.6 + phase).sin();
            let contour = neck
                + 0.037 * ridge
                + 0.061 * (12. * u + phase).cos()
                + 0.026 * (42. * u + 3. * a).sin();
            let w = r * (contour - if inner { 0.199 + 0.043 * ridge } else { 0. });
            let n = (d + Y * (0.19 + 0.19 * (13. * u).sin()) + s.x * 0.14 * (a * 7. - phase).sin())
                .normalize();
            let center = root + (Y + pitch) * height + d * w;
            let patina = 0.5 + 0.5 * (u * 22. + ridge * 0.68 + 2. * a.sin()).cos();
            let chalk = ((t - 0.76) / 0.24).max(0.);
            let c = if inner {
                oxide.lerp(ore, 0.37 + 0.54 * (1. - t))
            } else {
                ore.lerp(sulphide, patina * 0.66)
                    .lerp(oxide, patina.powi(4) * 0.68)
                    .lerp(cream, 0.11 + 0.77 * chalk)
            };
            (center, if inner { -n } else { n }, c)
        };
        let count = 42;
        let mut ends = [0; 2];
        for (idx, inner) in [false, true].into_iter().enumerate() {
            for j in 0..=24 {
                let t = j as f32 / 24.;
                let start = m.vtx.len() as u32;
                for i in 0..count {
                    let (p, n, c) = column(TAU * i as f32 / count as f32, t, inner);
                    point(m, p, n, c, STONE);
                }
                if j > 0 {
                    link(m, start, count)
                }
                ends[idx] = start;
            }
        }
        let [l, rim] = ends;
        for j in 0..count {
            let i = (j + 1) % count;
            m.quad(l + j, l + i, rim + i, rim + j);
            let (p, _, _) = column(TAU * j as f32 / count as f32, 1., false);
            drop(
                m,
                p,
                Y,
                vec3(0.073, 0.064, 0.09) * r,
                cream.lerp(sulfur, g.f32() * 0.79),
                BONE,
                8,
            );
        }
        for i in 0..39 {
            let a = g.range(0., TAU);
            let t = g.range(0.03, 0.90);
            let (p, n, _) = column(a, t, false);
            let w = r * g.range(0.054, 0.229);
            drop(
                m,
                p,
                Y,
                vec3(1.08, 0.54, 1.) * w,
                ore.lerp(if i % 3 == 0 { cream } else { oxide }, g.range(0.13, 0.67)),
                STONE,
                10,
            );
            if i % 9 == 0 {
                vent_clump(m, p + n * w * 0.86, n, 0.78, g, true);
            }
            if i % 4 == 0 {
                for j in 0..9 {
                    let (q, rad, _) = column(a + 0.036 * j as f32, t, false);
                    pebble(
                        m,
                        q + rad * 0.019,
                        0.035 + r * 0.016,
                        if i % 8 == 0 { sulfur } else { oxide },
                        0.34,
                    );
                }
            }
        }
    }
    // Oxide and white anhydrite splinters follow the drift under the stacks.
    for i in 0..82 {
        let x = g.sym() * 4.37;
        let z = 0.078 * x * x - 2.13 + 0.55 * x.sin() + g.sym().powi(3) * 1.28;
        let p = s.floor(x, z);
        let r = g.range(0.047, 0.29);
        if i % 8 == 0 {
            vent_clump(m, p, Y, g.range(0.83, 1.37), g, true);
        } else {
            drop(
                m,
                p,
                Y,
                vec3(1., 0.41, 0.92) * r,
                cream.lerp(oxide, g.f32().powi(2)),
                STONE,
                10,
            );
        }
    }
}

// A branching passage with a dark, eroded vault. The inner ribbon of
// photophores lights up where the swimmer or a school passes overhead.
fn twilight(m: &mut Mesh, s: Site, g: &mut Rng) {
    let stone = rgb(0x24224a);
    let violet_rock = Skin {
        emission: 0.22,
        ..BONE
    };
    let amethyst = rgb(0x692e8b);
    let violet = rgb(0xa970f2);
    let blue = rgb(0x159fdf);
    let pearl = rgb(0xc9fafa);
    let mirror = if g.chance(0.5) { 1. } else { -1. };
    let high = (0..15)
        .map(|i| {
            s.floor((i % 3) as f32 * 2.2 - 2.2, (i / 3) as f32 * 2. - 4.)
                .y
        })
        .fold(s.p.y, f32::max);
    let rise = (high - s.p.y) * 0.81;
    let phase = g.range(0., TAU);
    // Shift the roof from side to side to leave openings in the crown.
    for j in 0..8 {
        let z = j as f32 * 1.18 - 3.35;
        let shift = 0.32 * (0.71 * z + phase).sin() + 0.14 * z.max(0.) * mirror;
        let height = (rise + g.range(6.05, 6.99)).min(-s.p.y - 1.83);
        let run = 3.94 + g.range(0., 0.42) + 0.36 * (-0.37 * z).cos();
        for sign in [-1., 1.] {
            let edge = sign * run + shift;
            let toe = s.floor(edge, z) - Y * 0.92;
            let middle = s.local(shift + sign * run * 1.11, height * 0.94, z + g.sym() * 0.32);
            let gap = if j == 0 || j == 3 {
                g.range(1.39, 2.3)
            } else {
                g.range(-0.69, 0.63)
            };
            let cap = s.local(shift + sign * gap, height, z);
            let arch = |t: f32| {
                // Spend more of the arc on the crown; leave headroom
                // where the two sides would otherwise overlap.
                let (a, b) = (t * PI * 0.5).sin_cos();
                let column = toe.lerp(middle, a);
                let q = column.lerp(cap, 1. - b);
                q.with_y(toe.y + (cap.y - toe.y) * a)
            };
            let color = stone.lerp(amethyst, g.range(0., 0.49));
            sweep(m, 20, 29, violet_rock, |t| {
                let w = 0.81 + 0.22 * (15. * t + z).sin() + 0.82 * (1. - t).powi(6);
                (arch(t), w, color * (0.88 + 0.17 * (17. * t + phase).cos()))
            });
            for k in 0..11 {
                let t = g.range(0.08, 1.);
                let base = arch(t);
                let inward = -(s.x * sign * (1. - t) + Y * t).normalize();
                let h = g.range(0.39, 0.83);
                let b = base + inward * h * 0.57;
                drop(
                    m,
                    b,
                    inward,
                    vec3(1.15, 0.69, 1.22) * h,
                    stone.lerp(amethyst, g.range(0.12, 0.56)),
                    violet_rock,
                    12,
                );
                if k % 3 == 0 {
                    let side = base + inward * 0.79;
                    for layer in 0..3 {
                        let r = h * (0.73 - 0.15 * layer as f32);
                        let q = side + Y * (layer as f32 * 0.134);
                        let u = (Y + inward * 0.34 + s.z * 0.17).normalize();
                        let a = u.any_orthonormal_vector();
                        let b = a.cross(u);
                        for l in 0..=5 {
                            let start = m.vtx.len() as u32;
                            let f = l as f32 / 5.;
                            for v in 0..20 {
                                let t = TAU * v as f32 / 20.;
                                let ripple =
                                    0.047 * (t * 6. + phase).sin() + 0.028 * (t * 9.).cos();
                                let spoke = a * t.cos() + b * t.sin();
                                let d = r * (f * (1. + ripple));
                                let p = q + spoke * d + u * (f * f * (r * 0.37 + ripple));
                                point(
                                    m,
                                    p,
                                    u - spoke * 0.6 * f,
                                    amethyst.lerp(if k % 2 == 0 { violet } else { blue }, f * f),
                                    lantern(if l == 5 { 0.67 } else { 0.22 }, 0.),
                                );
                            }
                            if l > 0 {
                                link(m, start, 20);
                            }
                        }
                    }
                }
            }

            // A broken fringe of violet shelf fungus and reflective shell
            // picks out the front of the bank, even from outside the vault.
            if j == 0 || j == 3 || j == 6 {
                let mut strand =
                    Rng::new(world::mix(s.key ^ ((j as u64) << 8) ^ ((sign > 0.) as u64)));
                let count = if j == 0 { 6 } else { 3 };
                let mut previous: Option<Vec3> = None;
                for k in 0..count {
                    let t = 0.24 + 0.095 * k as f32 + strand.sym() * 0.032;
                    let v = arch(t);
                    let size = strand.range(0.49, 1.24);
                    let center = v - s.z * 0.61 - s.x * sign * 0.41;
                    let ink = if (j + k) % 3 == 0 { blue } else { violet };
                    // A broad off-axis plate grows from the face of the rock.
                    let edge = |a: f32, t: f32| {
                        let reach = 1. + 0.086 * (6. * a + phase).sin() + 0.044 * (9. * a).cos();
                        let arm = -s.z * a.cos() + s.x * a.sin();
                        let w = size * t * reach;
                        center
                            + arm * w
                            + Y * (size * t * t * (0.29 + 0.11 * (5. * a).sin())
                                - 0.14 * sign * t * a.sin())
                    };
                    for l in 0..=7 {
                        let u = l as f32 / 7.;
                        let start = m.vtx.len() as u32;
                        for i in 0..33 {
                            let a = i as f32 * TAU / 33.;
                            let arm = -s.z * a.cos() + s.x * a.sin();
                            let n = (Y - arm * u * 0.44).normalize();
                            let band = 0.84 + 0.14 * (31. * u + phase + 1.4 * a.sin()).sin();
                            point(
                                m,
                                edge(a, u),
                                n,
                                amethyst.lerp(ink, 0.19 + 0.79 * u * u) * band,
                                lantern(if l == 7 { 0.54 } else { 0.17 }, 0.),
                            );
                        }
                        if l > 0 {
                            link(m, start, 33);
                        }
                    }
                    sweep(m, 6, 37, lantern(0.57, 0.), |u| {
                        (edge(u * TAU, 1.), 0.018, ink.lerp(pearl, 0.26))
                    });
                    if let Some(prev) = previous {
                        let end = edge(0., 0.63);
                        let mid = (prev + end) * 0.5 - s.z * 0.33;
                        limb(m, [prev, mid, end], [0.029, 0.015], ink, lantern(0.45, 0.));
                    }
                    previous = Some(edge(0., 0.6));
                    if k % 2 == 0 {
                        for _ in 0..17 {
                            let q = edge(strand.range(-1.1, 1.1), strand.range(0.62, 1.));
                            let h = strand.range(0.045, 0.184);
                            let r = strand.range(0.012, 0.045);
                            drop(
                                m,
                                q + Y * 0.64 * h,
                                Y,
                                vec3(r, 0.76 * h, r),
                                ink.lerp(pearl, 0.52),
                                lantern(0.65, 0.011),
                                8,
                            );
                        }
                    }
                }
            }
            // Pendants remain fixed at the ceiling while the feeder threads
            // below each bulb trail in the current.
            for k in 0..6 {
                let seat = arch(g.range(0.54, 1.));
                let length = g.range(1.15, 2.37);
                let start = seat + s.z * g.sym() * 0.46 - Y * 0.43;
                let dir = Y * (-length) + s.x * g.sym() * 0.32;
                let thread = |t: f32| start + dir * t + s.z * 0.13 * (t * 4. + phase).sin();
                let c = if k % 2 == 0 { violet } else { blue };
                sweep(m, 6, 14, lantern(0.31, 0.), |t| {
                    (thread(t), 0.024 + 0.018 * (5. * t).cos().abs(), c)
                });
                for l in 0..6 {
                    let p = thread(0.4 + 0.12 * l as f32);
                    let r = if l == 5 { 0.105 } else { 0.041 };
                    drop(
                        m,
                        p,
                        Y,
                        vec3(r, 1.36 * r, r),
                        c.lerp(pearl, l as f32 * 0.135),
                        lantern(if l == 5 { 0.79 } else { 0.42 }, 0.),
                        8,
                    );
                }
                if k % 2 == 0 {
                    let p = thread(1.);
                    for l in -1..=1 {
                        limb(
                            m,
                            [
                                p,
                                p - Y * 0.21 + s.x * 0.06 * l as f32,
                                p - Y * 0.37 + s.z * 0.14,
                            ],
                            [0.018, 0.004],
                            c,
                            lantern(0.51, 0.082),
                        );
                    }
                }
            }
        }
    }
    // A low divider marks the fork and carries a moving trail of polyps.
    for j in 0..31 {
        let f = j as f32 / 30.;
        let x = (0.32 * (f * 7.).sin() - 0.81 * f) * mirror;
        let p = s.floor(x, 3.88 + 3.1 * f);
        let r = 0.15 + f * g.range(0.17, 0.56);
        drop(
            m,
            p,
            Y,
            vec3(0.81, 1.44, 1.) * r,
            stone.lerp(amethyst, g.range(0., 0.71)),
            violet_rock,
            10,
        );
        pebble(
            m,
            p + Y * r * 1.44,
            g.range(0.06, 0.17),
            if j % 2 == 0 { blue } else { violet },
            0.62,
        );
    }
}

// An eroded block with bevelled sides, chipped upper edge and dressed
// faces. Width and depth are local frame axes so the same tool cuts the
// lintels, pavement, individual voussoirs and fallen entablature.
fn slab(m: &mut Mesh, p: Vec3, axes: [Vec3; 3], half: Vec3, tint: Vec3, skin: Skin, key: f32) {
    let [x, y, z] = axes;
    let h = half;
    let bevel = 0.049f32.min(h.min_element() * 0.34);
    let profile = [
        (-h.y, bevel),
        (-h.y + bevel, 0.),
        (h.y - bevel, 0.),
        (h.y, bevel),
    ];
    let mut ends = [0; 2];
    for (k, (e, b)) in profile.into_iter().enumerate() {
        let start = m.vtx.len() as u32;
        let mut i = 0;
        for (a, c) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            let chip =
                bevel * (0.62 + 0.26 * (3.7 * key + 2.12 * i as f32 + k as f32 * 0.45).cos());
            for j in 0..2 {
                let dx = a * (h.x - b - if (j == 0) == (a * c > 0.) { 0. } else { chip });
                let dz = c * (h.z - b - if (j == 0) == (a * c > 0.) { chip } else { 0. });
                let n = if dx.abs() > h.x - b - chip * 0.4 {
                    x * a
                } else {
                    z * c
                };
                let normal = n + y
                    * (if k == 0 {
                        -1.
                    } else if k == 3 {
                        1.
                    } else {
                        0.
                    });
                let lift = if k == 3 { chip * 0.45 } else { 0. };
                point(
                    m,
                    p + x * dx + z * dz + y * (e - lift),
                    normal,
                    tint * (0.83 + k as f32 * 0.079),
                    skin,
                );
            }
            i += 1;
        }
        if k > 0 {
            link(m, start, 8);
        }
        if k == 0 || k == 3 {
            ends[usize::from(k == 3)] = start;
        }
    }
    for (j, start) in ends.into_iter().enumerate() {
        let face = m.vtx.len() as u32;
        let d = if j == 0 { -y } else { y };
        for k in 0..8 {
            let a = m.vtx[start as usize + k];
            point(m, a.p.into(), d, tint, skin);
        }
        for k in 1..7 {
            m.tri(face, face + k as u32, face + k as u32 + 1);
        }
    }
}

// Old colonnade fragments flanking the street. One side has tipped into
// the sand. Fresh growth breaks along the flutes and coping joints.
fn wings(m: &mut Mesh, s: Site) {
    let mut g = Rng::new(world::mix(s.key ^ 0x57_696e6773));
    let rock = rgb(0x897765);
    let ivory = rgb(0xddc788);
    let bronze = rgb(0xcb813b);
    let turquoise = rgb(0x43786f);
    let axes = [s.x, Y, s.z];
    let high = if g.chance(0.5) { 1. } else { -1. };
    for side in [-1., 1.] {
        let tint = if side == high {
            rgb(0xde7233)
        } else {
            rgb(0x96c169)
        };
        let x = side * g.range(3.19, 3.91);
        for i in 0..3 {
            let z = -1.66 - i as f32 * 1.46;
            let foot = s.floor(x, z);
            let h = if side == high && i == 1 {
                g.range(2.64, 3.96)
            } else {
                g.range(0.75, 1.94)
            };
            let drift = s.x * (side * 0.17) + s.z * g.sym() * 0.15;
            let width = g.range(0.31, 0.435);
            let pedestal = foot - Y * 0.15;
            slab(
                m,
                pedestal,
                axes,
                vec3(0.638, 0.366, 0.602),
                rock,
                STONE,
                g.f32(),
            );
            slab(
                m,
                pedestal + Y * 0.42,
                axes,
                vec3(0.57, 0.089, 0.524),
                ivory,
                STONE,
                g.f32(),
            );
            // A custom fluted drum, interrupted at an uneven break.
            let axis = (Y + drift * 0.44).normalize();
            let a = axis.cross(s.z).normalize();
            let b = a.cross(axis);
            let origin = foot + Y * 0.20;
            let phase = g.range(0., TAU);
            let mut ring = 0;
            for row in 0..=14 {
                let t = row as f32 / 14.;
                let k = m.vtx.len() as u32;
                let shell = rock.lerp(ivory, 0.72 - 0.24 * t);
                for j in 0..48 {
                    let q = j as f32 * TAU / 48.;
                    let (sn, cs) = q.sin_cos();
                    let flute = (q * 12.).cos();
                    let r = width * (1.06 + 0.061 * flute + 0.12 * (t * 6.4).cos());
                    let radial = a * cs + b * sn;
                    let cut = 0.12 * (q + phase).sin()
                        + 0.073 * (4. * q + phase).sin()
                        + 0.032 * (11. * q).cos();
                    let p = origin + axis * (h * t + cut * t.powi(6)) + radial * r;
                    point(
                        m,
                        p,
                        radial + (a * (-sn) + b * cs) * (q * 12.).sin() * 0.46,
                        shell * (0.84 + 0.14 * flute),
                        STONE,
                    );
                }
                if row > 0 {
                    link(m, k, 48);
                }
                ring = k;
            }
            let center = m.vtx.len() as u32;
            point(m, origin + axis * (h - 0.09), axis, rock, STONE);
            for k in 0..48 {
                m.tri(center, ring + k, ring + (k + 1) % 48);
            }
            for t in [0.05, 0.18, 0.83] {
                let p = origin + axis * h * t;
                let mat = if i == 1 && t > 0.8 { BRASS } else { STONE };
                let c = if i == 1 && t > 0.8 { bronze } else { ivory };
                sweep(m, 10, 38, mat, |u| {
                    (
                        p + (a * (u * TAU).cos() + b * (u * TAU).sin()) * width * 1.14,
                        0.045,
                        c,
                    )
                });
            }
            // Epiphytes and small tangles on the silhouette.
            let side = s.x * side;
            for k in 0..13 {
                let q = origin + axis * (h * g.range(0.14, 0.81)) - s.z * width * 0.98;
                let arm = side * g.range(-0.23, 0.35) + Y * g.range(0.12, 0.48) - s.z * 0.17;
                let start = if k % 3 == 0 {
                    q
                } else {
                    seat(foot + side * g.range(-0.86, 0.91) - s.z * 0.59)
                };
                let tip = start + arm * if k % 3 == 0 { 1. } else { 1.9 };
                let mid = start + Y * arm.y * 0.61 - s.z * 0.18;
                let c = turquoise.lerp(tint, g.f32());
                limb(m, [start, mid, tip], [0.022, 0.007], c, living(0.13, 0.023));
                for j in 0..6 {
                    let u = (j as f32 + 1.) / 7.;
                    let p = start.lerp(mid, u).lerp(mid.lerp(tip, u), u);
                    let axis = Y + side * (if j % 2 == 0 { -0.74 } else { 1.13 }) - s.z * 0.76;
                    drop(
                        m,
                        p + axis * 0.046,
                        axis,
                        vec3(0.034, 0.123, 0.025),
                        c.lerp(tint, u),
                        living(0.208, 0.),
                        8,
                    );
                }
            }
        }
        // Broken drums lie on their sides. Ribbed ends and detached blocks
        // lead the eye to the buried wall even when most paving is obscured.
        let hinge = s.floor(side * 2.54, -3.68);
        let axis = (s.z + s.x * side * 0.42 + Y * 0.31).normalize();
        for k in 0..3 {
            let p = hinge + axis * ((k as f32 - 1.) * 0.511);
            let base = seat(p) + Y * (0.12 + 0.08 * k as f32);
            sweep(m, 24, 7, STONE, |t| {
                let rib = 0.29 + 0.023 * (t * TAU).cos();
                (base + axis * (t - 0.5) * 0.487, rib, ivory.lerp(rock, t))
            });
            if k == 0 {
                drop(
                    m,
                    base - axis * 0.257,
                    axis,
                    vec3(0.095, 0.045, 0.095),
                    turquoise,
                    BRASS,
                    10,
                );
            }
        }
        let upper = s.floor(side * 3.81, -0.46).y;
        for k in 0..4 {
            let p = s.floor(side * (2.72 + k as f32 * 0.79), -0.49);
            let layers = if side == high { 4 } else { 2 };
            let top = (upper + 0.67 * layers as f32 - 0.19 * k as f32).max(p.y + 0.47);
            for j in 0..=((top - p.y + 0.37) / 0.492).ceil() as usize {
                let base = p.with_y(top - j as f32 * 0.492);
                slab(
                    m,
                    base,
                    axes,
                    vec3(0.385, 0.241, 0.469),
                    rock.lerp(ivory, g.range(0.14, 0.69)),
                    STONE,
                    g.f32(),
                );
            }
            let crest = p.with_y(top);
            slab(
                m,
                crest + Y * 0.278,
                axes,
                vec3(0.402, 0.056, 0.529),
                ivory,
                STONE,
                g.f32(),
            );
        }
        for _ in 0..16 {
            let x = side * g.range(1.21, 5.12);
            let z = g.range(-5.23, -1.48);
            let p = s.floor(x, z);
            let angle = g.sym() * 0.48;
            let f = s.z * angle.cos() + s.x * angle.sin();
            let block = [Y.cross(f), Y, f];
            let half = vec3(
                g.range(0.21, 0.53),
                g.range(0.16, 0.38),
                g.range(0.25, 0.41),
            );
            slab(
                m,
                p - Y * (half.y * g.range(0.07, 0.69)),
                block,
                half,
                rock.lerp(turquoise, g.f32()),
                STONE,
                g.f32(),
            );
        }
    }
}

fn courtyard(m: &mut Mesh, s: Site, g: &mut Rng) {
    wings(m, s);
    let dressed = rgb(0xb7ad90);
    let older = rgb(0x817868);
    let water = rgb(0x518b73);
    let gilt = rgb(0xd89b46);
    let stone = rgb(0x594e46);
    let scarlet = rgb(0xe66d38);
    let axes = [s.x, Y, s.z];
    let bed = s.p.y;
    let crown = (0..=12)
        .map(|j| s.floor((j % 3) as f32 * 1.45 - 1.45, (j / 3) as f32 - 2.).y)
        .fold(bed, f32::max)
        .min(bed + 1.61);
    let point_at = |x, y, z| s.local(x, y + crown - bed, z);
    let radius = 2.02;
    // A single surviving arch. The two springers rise from different silt
    // levels, with pieces of the neighbouring arch buried across the court.
    for sign in [-1., 1.] {
        let x = sign * radius;
        let low = s.floor(x, 0.).y;
        let n = (((crown + 2.59 - low) / 0.47).ceil() as i32).max(6) + 1;
        for j in 0..n {
            let y = 2.59 - (j as f32 + 0.5) * 0.478;
            let w = if j == 0 || j + 1 == n { 0.58 } else { 0.43 };
            let base = point_at(x + g.sym() * 0.022, y, 0.);
            slab(
                m,
                base,
                axes,
                vec3(w, 0.236, w + 0.093),
                dressed.lerp(older, g.f32()),
                STONE,
                g.f32(),
            );
            if j == 0 || j == 1 {
                slab(
                    m,
                    base + Y * 0.16,
                    axes,
                    vec3(w + 0.06, 0.046, w + 0.16),
                    dressed,
                    STONE,
                    g.f32(),
                );
            }
            if j == 1 {
                for k in -2..=2 {
                    drop(
                        m,
                        base - s.z * 0.54 + s.x * (k as f32 * 0.136),
                        s.z,
                        vec3(0.048, 0.056, 0.048),
                        gilt,
                        BRASS,
                        10,
                    );
                }
            }
        }
        for side in [-1., 1.] {
            // Slender columns engaged into the surviving jamb.
            let bottom = point_at(x + side * 0.245, 0., -0.55).with_y(low - 0.4);
            let h = crown + 2.11 - bottom.y;
            sweep(m, 16, 30, STONE, |t| {
                let band = (t * PI * 4.).sin().abs().powi(22);
                (
                    bottom + Y * t * h,
                    0.121 + 0.017 * band + 0.073 * (1. - t).powi(16),
                    older.lerp(dressed, t),
                )
            });
        }
        // The east and west wings have different surviving lengths and heights.
        let height = if sign < 0. { 5 } else { 3 };
        for i in 0..4 {
            let tx = sign * (3.04 + i as f32 * 0.84);
            let p = s.floor(tx, 0.32);
            let n = (height - i + g.below(3) as i32).max(1);
            for j in 0..n {
                let half = vec3(0.405, 0.232, 0.38);
                let color = older.lerp(water, g.f32() * 0.52);
                slab(
                    m,
                    p + Y * (j as f32 * 0.47 - 0.21) + s.z * g.sym() * 0.075,
                    axes,
                    half,
                    color,
                    STONE,
                    g.f32(),
                );
            }
        }
    }
    let joints = 17;
    for k in 0..joints {
        let t = PI * (k as f32 + 0.5) / joints as f32;
        let (h, w) = t.sin_cos();
        let radial = s.x * w + Y * h;
        let across = s.x * h - Y * w;
        let hero = k == joints / 2;
        let p = point_at(0., 2.57, 0.) + radial * radius;
        slab(
            m,
            p,
            [across, radial, s.z],
            vec3(
                0.185,
                if hero { 0.511 } else { 0.351 },
                if hero { 0.65 } else { 0.503 },
            ),
            dressed.lerp(older, g.f32()),
            STONE,
            g.f32(),
        );
        for side in [-1., 1.] {
            let side_axis = s.z * side;
            let base = p + side_axis * if hero { 0.65 } else { 0.505 };
            let trim = base + radial * 0.227;
            slab(
                m,
                trim,
                [across, radial, s.z],
                vec3(0.183, 0.067, 0.045),
                if k % 2 == 0 { water } else { dressed },
                STONE,
                g.f32(),
            );
            if hero {
                drop(m, base, s.z, vec3(0.164, 0.077, 0.164), gilt, BRASS, 18);
                for j in 0..8 {
                    let (sin, cos) = (TAU * j as f32 / 8.).sin_cos();
                    let rosette = (across * cos + radial * sin) * 0.106;
                    drop(
                        m,
                        base + rosette + side_axis * 0.09,
                        s.z,
                        vec3(0.032, 0.018, 0.032),
                        water,
                        BRASS,
                        8,
                    );
                }
            }
        }
    }
    // Gaps between the cracked paving stones follow actual sediment levels.
    for i in -4..=4 {
        for j in -4..=6 {
            let x = i as f32 * 0.983 + 0.14 * (j as f32 * 0.71).sin();
            let z = j as f32 * 0.89;
            let silt = (0.715 * x + 0.31 * z).cos();
            if g.f32() < 0.26 + 0.29 * silt {
                continue;
            }
            let (ground, n) = terrain::bed_contact(s.local(x, 0., z).x, s.local(x, 0., z).z);
            let across = n.cross(s.z).normalize_or(s.x);
            let along = across.cross(n);
            let y = 0.177 + silt * 0.087;
            slab(
                m,
                ground - n * y,
                [across, n, along],
                vec3(0.467, 0.21, 0.421),
                older.lerp(dressed, g.f32()),
                STONE,
                g.f32(),
            );
        }
    }
    // Low foundations enclose a broken floor mosaic beyond the doorway.
    let pivot = s.local(0., 0., 3.04);
    for k in 0..41 {
        if k % 9 == 0 || g.chance(0.18) {
            continue;
        }
        let (si, co) = (TAU * k as f32 / 41.).sin_cos();
        let d = s.x * co + s.z * si;
        let p = seat(pivot + d * 1.82);
        let r = Y.cross(d);
        slab(
            m,
            p + Y * 0.082,
            [r, Y, d],
            vec3(0.133, 0.078, 0.155),
            if k % 3 == 0 { water } else { stone },
            STONE,
            g.f32(),
        );
        if k % 4 == 0 {
            drop(
                m,
                p + Y * 0.162,
                Y,
                vec3(0.046, 0.011, 0.046),
                gilt,
                BRASS,
                8,
            );
        }
    }
    for side in [-1., 1.] {
        for i in 0..5 {
            let p = s.floor(side * (4.32 + g.sym() * 0.22), 0.85 + i as f32 * 0.97);
            let height = if i == 3 && side > 0. {
                3.12
            } else {
                g.range(0.55, 1.72)
            };
            sweep(m, 24, 17, STONE, |t| {
                let radius = 0.295 + 0.11 * (1. - t).powi(14) + 0.049 * (t * 12.).cos();
                (
                    p + Y * (height * t - 0.31),
                    radius,
                    dressed.lerp(stone, t * 0.61),
                )
            });
        }
        // A hanging red fan curls around each outer pillar.
        for i in 0..4 {
            let p = s.floor(side * (2.76 + g.sym() * 0.55), g.range(-1.92, -0.87));
            let h = g.range(0.63, 1.26);
            for j in -5..=5 {
                let d = j as f32 * 0.15;
                let tip = p + Y * (h * (1. - d * d * 0.54)) + s.x * d * h + s.z * i as f32 * 0.05;
                limb(
                    m,
                    [p, p + Y * (h * 0.52) + s.x * d * 0.32, tip],
                    [0.034, 0.006],
                    scarlet,
                    living(0.23, 0.026),
                );
                for sign in [-1., 1.] {
                    let b = p.lerp(tip, 0.67);
                    limb(
                        m,
                        [b, b + Y * 0.17, tip + s.x * sign * 0.086],
                        [0.012, 0.005],
                        gilt,
                        living(0.18, 0.017),
                    );
                }
            }
        }
    }
}

// Whale fall lying on its sternum. Each vertebra follows a softly curved
// height profile, while the ends of the costal arches sink into real silt.
fn skeleton(m: &mut Mesh, s: Site, g: &mut Rng) {
    let ivory = rgb(0xefe4c9);
    let patina = rgb(0x659ca2);
    let shadow = rgb(0x564254);
    let worn = rgb(0xba9d73);
    let bone = Skin {
        emission: 0.25,
        ..BONE
    };
    let wave = g.range(-0.14, 0.14);
    let slide = g.range(-0.22, 0.14);
    let path = |x: f32| 0.044 * x * x * wave * 5. + slide * x;
    let smooth = |x: f32| {
        let z = path(x);
        let hint = s.floor(x, z);
        let lo = s.floor(x - 0.59, path(x - 0.59));
        let hi = s.floor(x + 0.59, path(x + 0.59));
        hint.with_y(0.5 * hint.y + 0.25 * (hi.y + lo.y))
    };
    let profile = |x: f32| smooth(x) + Y * (0.29 + 1.54 * (-0.104 * (x + 0.68).powi(2)).exp());
    let skull = profile(-2.56) - Y * 0.48;
    let snout = s.floor(-6.19, path(-6.19)) + Y * 0.26;
    // Occipital condyles, zygomatic arches and long split rostrum.
    drop(m, skull, s.x, vec3(0.69, 0.891, 0.63), ivory, bone, 24);
    for f in [-1., 1.] {
        let side = s.z * f;
        let beak = snout + side * 0.14;
        let brow = skull + side * 0.59 - Y * 0.04;
        let jaw = s.floor(-2.16, path(-2.16) + 0.57 * f) + Y * 0.21;
        let dark = brow + side * 0.049;
        drop(m, dark, side, vec3(0.28, 0.164, 0.22), shadow, BONE, 14);
        let rim = |t: f32| brow + Y * (t.sin() * 0.25) - s.x * (0.338 * t.cos()) + side * 0.14;
        sweep(m, 10, 30, bone, |t| {
            (rim(t * TAU), 0.11 + 0.039 * (TAU * t).sin(), ivory)
        });
        limb(
            m,
            [brow + Y * 0.22, brow + side * 0.44 - s.x * 0.74, beak],
            [0.245, 0.064],
            ivory,
            bone,
        );
        limb(
            m,
            [
                jaw,
                jaw + side * 1.11 - s.x * 1.76 - Y * 0.22,
                beak - Y * 0.102,
            ],
            [0.157, 0.057],
            worn,
            bone,
        );
        limb(
            m,
            [skull + Y * 0.4, skull + Y * 0.532 - s.x * 0.85, beak],
            [0.211, 0.079],
            ivory,
            bone,
        );
        // Broad shoulder blade, flattened obliquely toward the sediment.
        let shoulder = s.floor(-1.62, path(-1.62) + f * 1.66) + Y * 0.38;
        let broad = (side + Y * 0.74).normalize();
        drop(m, shoulder, broad, vec3(0.67, 0.107, 0.56), worn, bone, 16);
        limb(
            m,
            [
                shoulder - Y * 0.4,
                shoulder + side * 0.25,
                shoulder + Y * 0.62 - s.x * 0.21,
            ],
            [0.123, 0.041],
            ivory,
            bone,
        );
        limb(
            m,
            [
                shoulder - Y * 0.14,
                shoulder + side * 0.62,
                shoulder + side * 1.38 - Y * 0.14,
            ],
            [0.17, 0.088],
            ivory,
            bone,
        );
        // Digits of the pectoral flipper fan out, partly buried.
        for j in 0..4 {
            let begin = shoulder + side * 1.37 - Y * 0.14;
            let end = seat(begin + side * 0.94 + s.x * (0.37 * j as f32 - 0.26)) + Y * 0.047;
            for i in 0..4 {
                let a = begin.lerp(end, i as f32 / 4.);
                let b = begin.lerp(end, (i + 1) as f32 / 4.);
                drop(
                    m,
                    a.lerp(b, 0.46),
                    b - a,
                    vec3(0.055, a.distance(b) * 0.47, 0.055),
                    ivory,
                    BONE,
                    8,
                );
            }
        }
    }
    for j in 0..26 {
        let u = j as f32 / 25.;
        let x = -1.91 + 8.68 * u - 0.83 * u * u;
        let spine = profile(x);
        let radius = 0.249 * (1. - u * u * 0.71);
        let tangent = (profile(x + 0.12) - profile(x - 0.12)).normalize_or(s.x);
        let color = ivory.lerp(patina, g.range(0.02, 0.43));
        drop(
            m,
            spine,
            tangent,
            vec3(radius, 0.143 - 0.026 * u, radius),
            color,
            bone,
            14,
        );
        for sign in [-1., 1.] {
            let side = s.z * sign;
            drop(
                m,
                spine + tangent * sign * (0.101 - 0.013 * u),
                tangent,
                vec3(1.16 * radius, 0.06, 1.16 * radius),
                ivory,
                bone,
                12,
            );
            let arm = spine + side * radius * 2.03;
            limb(
                m,
                [spine, spine + side * radius * 0.78 + Y * 0.1, arm],
                [radius * 0.55, radius * 0.23],
                color,
                bone,
            );
            if j < 12 {
                let width = 1.05 + 0.37 * (j as f32 * 0.39).sin();
                let end = s.floor(x + 0.35, path(x) + sign * width * 0.68) - Y * 0.21;
                let broken = (j > 1 && g.chance(0.16)) || (j == 7 && sign < 0.);
                let extent = if broken { g.range(0.46, 0.8) } else { 1. };
                let rib = |t: f32| {
                    let f = t * extent;
                    let bow = side * (PI * f).sin() * width * 0.63;
                    arm.lerp(end, f) + bow + s.x * (0.17 * f) + Y * (0.24 * (TAU * f * 0.67).sin())
                };
                sweep(m, 12, 20, bone, |t| {
                    (
                        rib(t),
                        0.088 - 0.041 * t + 0.014 * (t * 7.).cos(),
                        ivory.lerp(worn, t * 0.55),
                    )
                });
                if g.chance(0.6) {
                    let a = rib(g.range(0.12, 0.65));
                    marrow(m, a, side, g);
                }
            }
        }
        let high = spine + Y * radius * (2.23 + 1.13 * (u * PI).sin()) + s.x * 0.124;
        limb(
            m,
            [spine, spine + Y * radius * 1.57, high],
            [radius * 0.58, radius * 0.19],
            color,
            bone,
        );
        if j % 3 == 0 {
            marrow(m, high, Y, g);
        }
    }
    for i in 0..31 {
        let x = g.range(-5.24, 5.14);
        let z = g.range(1.61, 2.29) * (if i % 3 == 0 { -1. } else { 1. }) + path(x);
        let p = s.floor(x, z);
        if i % 4 == 0 {
            vent_clump(m, p, Y, g.range(0.7, 1.31), g, false);
        } else {
            marrow(m, p, Y, g);
        }
    }
}
// Colony of paired, branchial plumes among pale bacteria on the bone.
fn marrow(m: &mut Mesh, p: Vec3, n: Vec3, g: &mut Rng) {
    let a = n.any_orthonormal_vector();
    let b = n.cross(a);
    let crimson = rgb(0xfb4056);
    let tip = rgb(0xeb85a4);
    for j in 0..11 {
        let (u, v) = (j as f32 * 2.39).sin_cos();
        let radial = a * u + b * v;
        let start = p + radial * g.range(0.018, 0.134);
        let reach = g.range(0.07, 0.196);
        let axis = (n + radial * 0.54 + Y * 0.83).normalize();
        let point = start + axis * reach;
        drop(
            m,
            start,
            axis,
            vec3(0.038, 0.067, 0.038),
            rgb(0x9bfced),
            living(0.4, 0.),
            6,
        );
        sweep(m, 5, 4, living(0.22, 0.013), |t| {
            (start.lerp(point, t), 0.014, crimson)
        });
        for f in [-1., 1.] {
            drop(
                m,
                point + radial * f * 0.024,
                axis + radial * f * 0.52,
                vec3(0.016, 0.057, 0.016),
                tip,
                living(0.56, 0.016),
                6,
            );
        }
    }
}

// Local colonies use the same articulation and visual memory as the
// ordinary bottom dwellers. Their rigid feet must sit on the full terrain,
// and their entire walking envelope must clear the ribs, arch and aprons.
fn scavengers(m: &mut Mesh, s: Site, g: &mut Rng) {
    let id = BAND[s.kind];
    let mut taken = clearance::build(m);
    let limit = [6, 3, 3, 9][s.kind];
    let mut count = 0;
    for i in 0..136 {
        let x = g.range(-4.55, 4.55);
        let z = if s.kind == 2 {
            g.range(-5.66, -4.56)
        } else if s.kind == 3 {
            g.range(-3.58, -2.27)
        } else {
            g.range(-4.64, -1.54)
        };
        let candidate = s.local(x, 0., z);
        let (p, n) = terrain::bed_contact(candidate.x, candidate.z);
        if n.y < 0.77 {
            continue;
        }
        let size = if i < 47 {
            g.range(0.31, 0.48)
        } else {
            g.range(0.188, 0.31)
        };
        let r = botany::benthic::guard(id) * size;
        let q = p + Y * size * 0.34;
        if !taken.clear(q, r) {
            continue;
        }
        let heading = s.z + if x > 0. { -s.x } else { s.x } * 0.29;
        let angle = heading.z.atan2(heading.x);
        let Some(frame) = botany::benthic::check_run(p, n, size, angle) else {
            continue;
        };
        let start = m.vtx.len();
        botany::benthic::animal(m, id, world::mix(s.key ^ i));
        let axis = frame.x_axis;
        let clock = (s.key.wrapping_add((count / 2) as u64 * 29) & 255) as u32;
        let role = (count % 2 + 1) as u32;
        let cells = ((p + Vec3::splat(1024.)) * 32.).round();
        let xyz = cells * 256. + (axis * 127.).round() + Vec3::splat(127.);
        let w = ((clock * 8 + role) * 1024) as f32 + (size * 1024.).floor();
        let motion = xyz.extend(w).to_array();
        let color = if id == 5 {
            vec3(1.24, 1.36, 1.84)
        } else {
            vec3(1.19, 1.09, 1.06)
        };
        for v in &mut m.vtx[start..] {
            v.p = (p + frame * Vec3::from(v.p) * size).into();
            v.n = (frame * Vec3::from(v.n)).into();
            v.col = (Vec3::from(v.col) * color).into();
            v.motion = motion;
        }
        m.features.push((p, frame.z_axis, size, 1790 + id));
        m.soft_block(q, r);
        taken.add_soft_blocks(&[(q, r)]);
        count += 1;
        if count == limit {
            break;
        }
    }
    if std::env::var_os("MOONVEIL_SITES17").is_some() {
        eprintln!("Hollow scavengers {} {} key {}", s.kind, count, s.key);
    }
}
