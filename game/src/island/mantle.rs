//! Growth attaches to the wet side of actual seabed triangles. Density is
//! measured per square metre of surface, including shelves and overhangs.
//! No camera, landmark, view direction or time is used to seed colonies.
use super::botany::ecology;
use super::*;
use crate::util::{smoothstep as ramp, vnoise2, Rng};
use std::f32::consts::TAU;
const NURSERY: u64 = 0x636f72616c5f6c69;
// Flow breaks around a stranded hull, leaving patchy lee pockets where
// even a sand channel can support young organisms. Avoid a uniform collar.
fn lee(p: Vec3, seed: u64) -> f32 {
    let d = super::discoveries::distance(p);
    if d >= 8.4 || d <= 0.1 {
        return 0.;
    }
    let clumps = vnoise2(0.43 * p.x + 0.24 * p.y, 0.31 * p.z, seed as u32 ^ 0x422a);
    (1. - ramp(2.1, 8.4, d)) * ramp(0.16, 0.76, clumps)
}
struct Face {
    p: Vec3,
    n: Vec3,
    u: Vec3,
    v: Vec3,
    scale: f32,
    base: Vec3,
    edge: Vec3,
    glow: f32,
}
fn tint(id: usize, k: usize) -> (Vec3, Vec3, f32) {
    let (a, b, g) = match id {
        0 => [
            (0x5c3bba, 0xe8a1fc, 0.68),
            (0x19629f, 0x56fffb, 0.75),
            (0x9c3d80, 0xffb2de, 0.49),
        ],
        1 => [
            (0xe04a32, 0xffdf95, 0.44),
            (0x148777, 0xa2ffdd, 0.49),
            (0xb54068, 0xffbadf, 0.57),
        ],
        2 => [
            (0x306a44, 0xc5e670, 0.15),
            (0x407a4a, 0xffcf65, 0.25),
            (0x854a2b, 0xff9761, 0.4),
        ],
        3 => [
            (0x992938, 0xff7041, 0.84),
            (0xb85828, 0xffc456, 0.89),
            (0x9d3659, 0xff7190, 0.67),
        ],
        4 => [
            (0x264ebb, 0x8eeafa, 0.55),
            (0x863d91, 0xed9adf, 0.42),
            (0x275e7b, 0x76edca, 0.43),
        ],
        5 => [
            (0x352478, 0x8abfff, 0.96),
            (0x23618d, 0x82fffc, 0.94),
            (0x7740b6, 0xf792ff, 0.9),
        ],
        _ => [
            (0xb0443e, 0xff9972, 0.47),
            (0x307669, 0x8affbc, 0.33),
            (0x985a2e, 0xfce7a5, 0.45),
        ],
    }[k];
    let rgb = |n: u32| vec3((n >> 16) as f32, ((n >> 8) & 255) as f32, (n & 255) as f32) / 255.;
    (rgb(a), rgb(b), g)
}
fn polyp(m: &mut Mesh, p: Vec3, n: Vec3, c: Vec3, w: f32, l: f32) -> u32 {
    let i = m.v(p, n, c, 9., 0.42 + 0.58 * w);
    m.motion([0., 0., 0., l]);
    i
}
// Flexible leaves retain the same palette and tip glow as the parent
// colony. Store a maximum excursion in metres for shore.wgsl. A polyp
// tucked into a crack should flex much less than a tall streaming frond.
fn soft_tissue(m: &mut Mesh, start: usize, root: Vec3) {
    for v in &mut m.vtx[start..] {
        let bend = ((v.aux - 0.42) / 0.58).clamp(0., 1.);
        let arm = (Vec3::from(v.p) - root).length().min(1.85);
        v.motion[0] = root.x;
        v.motion[1] = root.z;
        v.motion[2] = (arm * 0.26 * bend.sqrt()).max(0.0002);
        v.motion[3] *= 0.72;
    }
}

impl Face {
    // Folds of laminar coral, opening toward the water. The near edge is
    // anchored below the rock skin. Petals share a dark sheltered throat.
    fn rosette(&self, m: &mut Mesh, g: &mut Rng, layered: bool) {
        let lobes = 4. + g.below(5) as f32;
        // Even a small fold carries as many as eight large lobes. Use
        // enough samples around the lip to keep the rolled edge rounded.
        let count = if self.scale > 0.97 {
            48
        } else if self.scale > 0.49 {
            38
        } else {
            28
        };
        let base = self.p - self.n * 0.065;
        let phase = g.f32() * TAU;
        let shelf = self.n.y < 0.69 && (!layered || self.n.y > -0.98);
        let q = self.scale;
        let t = if shelf {
            (self.n * 0.33 + Vec3::Y).normalize_or_zero()
        } else {
            self.n
        };
        let u = if shelf {
            self.n.cross(t).normalize_or_zero()
        } else {
            self.u
        };
        let v = t.cross(u);
        let tiers = if layered {
            1 + g.below(if q > 0.91 { 4 } else { 3 })
        } else if q > 0.8 {
            3
        } else {
            2
        };
        let loft = if layered { g.range(0.60, 1.04) } else { 1. };
        let roll = if layered { g.range(0.13, 0.32) } else { 0.19 };
        for layer in 0..tiers {
            let a = layer as f32;
            let size = q * (1. - 0.22 * a) * if layered { g.range(0.79, 1.02) } else { 1. };
            let first = m.vtx.len() as u32;
            let center = base + self.n * q * (0.25 + 0.025 * a) + t * q * (a * 0.156) * loft;
            let twist = phase + a * 1.57;
            // The outer edge curls back below the growing tip, so a colony
            // seen from below has a shaded lip with a narrow luminous seam.
            for row in 0..6 {
                let r = [0.046, 0.28, 0.66, 0.92, 1., 0.974][row];
                for k in 0..count {
                    let ang = k as f32 * TAU / count as f32;
                    let radial = u * ang.cos()
                        + v * ang.sin()
                            * if layered {
                                0.87 + 0.13 * (phase + a).cos()
                            } else {
                                1.
                            };
                    let ripple = (lobes * ang + phase + a * 0.63).sin();
                    let fine = ((lobes + 3.) * ang + twist).cos();
                    let rib = (ang * 7. + twist + 0.32 * ripple).cos();
                    let wide =
                        0.61 + 0.067 * ripple + 0.087 * (3. * ang - a + phase).sin() + 0.022 * fine;
                    let edge = [0., 0., 0.01, 0.04, 0.061, 0.025][row];
                    let stem = if shelf {
                        self.n * size * 0.165
                    } else {
                        Vec3::ZERO
                    };
                    let p = if row == 0 {
                        base + radial * size * r
                    } else {
                        center
                            + stem
                            + size
                                * r
                                * (radial * wide
                                    + t * (roll * r
                                        + 0.068 * ripple
                                        + 0.101 * (ang * 2. + a).cos()
                                        + 0.027 * fine
                                        + edge))
                    };
                    let n = (t * [1., 1., 1., 0.85, 0.08, -0.63][row]
                        + radial * ([-0.48, -0.37, -0.29, -0.19, 1., 0.64][row] + 0.15 * ripple)
                        + t.cross(radial) * (0.23 * rib + 0.09 * fine))
                        .normalize_or_zero();
                    let w = [0., 0.25, 0.56, 0.81, 1., 0.62][row];
                    let factor = [0., 0.02, 0.07, 0.29, 1., 0.37][row];
                    let c = self.base.lerp(self.edge, factor) * (0.53 + 0.49 * w + 0.084 * rib);
                    let index = polyp(
                        m,
                        p,
                        n,
                        c,
                        w,
                        self.glow * [0., 0.03, 0.08, 0.29, 0.92, 0.31][row] * (0.87 + 0.13 * fine),
                    );
                    if row > 0 {
                        let next = first + row as u32 * count + (k + 1) % count;
                        m.quad(index - count, next - count, next, index);
                    }
                }
            }
        }
        // Sample the actual lip. A sphere the radius of a whole plate
        // blocked the water above and below the thin growing edge.
        let top = m.vtx.len();
        for layer in 0..tiers {
            let ring = top - (layer + 1) * 6 * count as usize;
            let rim = ring + 4 * count as usize;
            for arm in 0..8 {
                let p = Vec3::from(m.vtx[rim + arm * count as usize / 8].p);
                m.block(p, 0.145 * q);
                if arm % 2 == 0 {
                    m.block(base.lerp(p, 0.55), 0.164 * q);
                }
            }
        }
    }
    // A burrowing sponge with a pinched base, rolled lip and dark inner wall.
    fn chimneys(&self, m: &mut Mesh, g: &mut Rng) {
        let count = if self.scale > 0.93 {
            19
        } else if self.scale > 0.47 {
            14
        } else {
            10
        };
        for k in 0..(3 + g.below(3)) {
            let yaw = k as f32 * 2.4;
            let radial = self.u * yaw.sin() + self.v * yaw.cos();
            let width = g.range(0.095, 0.204) * self.scale;
            let root = self.p - self.n * 0.064;
            let along =
                (self.n * 0.86 + radial * (k as f32 * 0.145) + Vec3::Y * 0.24).normalize_or_zero();
            let x = along.any_orthonormal_vector();
            let z = x.cross(along);
            let len = g.range(0.42, 1.08) * self.scale;
            let start = m.vtx.len() as u32;
            // An asymmetric barrel, folded rim and deep lumen. The darker
            // return inside the mouth retains its color when the lip glows.
            for row in 0..8 {
                let w = [0., 0.23, 0.51, 0.82, 0.96, 1., 0.95, 0.66][row];
                let r = width * [0.32, 0.63, 1., 0.94, 0.91, 0.77, 0.63, 0.43][row];
                let color = self
                    .base
                    .lerp(self.edge, [0., 0.04, 0.09, 0.21, 0.59, 1., 0.32, 0.][row])
                    * [0.37, 0.72, 1., 1., 0.98, 1., 0.71, 0.14][row];
                let center = root
                    + along * len * w
                    + radial * (w * width * 0.66)
                    + x * (w * (1. - w) * width * yaw.cos() * 0.85);
                for d in 0..count {
                    let a = d as f32 * TAU / count as f32;
                    let n = x * a.cos() + z * a.sin();
                    let fold = (3. * a + yaw + 0.47 * w).sin();
                    let flute = (7. * a - yaw + 0.83 * w).cos();
                    let h = width * w * (0.16 * (a * 2. + yaw).sin() + 0.041 * flute);
                    let p = center + n * r * (1. + 0.087 * fold + 0.027 * flute) + along * h;
                    let normal = (n * [1., 1., 1., 1., 0.81, 0., -0.93, -1.][row]
                        + along * [-0.35, -0.18, 0., 0.13, 0.52, 1., 0.48, 0.11][row]
                        + n.cross(along) * (0.2 * fold + 0.1 * flute))
                        .normalize();
                    let index = polyp(
                        m,
                        p,
                        normal,
                        color * (1. + 0.065 * fold + 0.041 * flute),
                        w,
                        self.glow * [0., 0.02, 0.06, 0.19, 0.47, 0.92, 0.21, 0.][row],
                    );
                    if row > 0 {
                        let next = start + row as u32 * count + (d + 1) % count;
                        m.quad(index - count, next - count, next, index);
                    }
                }
                if matches!(row, 1 | 2 | 3 | 5) {
                    m.block(center, r.hypot(len * 0.12));
                }
            }
            for d in 1..count - 1 {
                m.tri(
                    start + 7 * count,
                    start + 7 * count + d,
                    start + 7 * count + d + 1,
                );
            }
        }
    }
    // Staggered pinnate fronds along curved midribs. A different clump of
    // fronds grows in each crevice, shorter on the exposed shoulder.
    fn fronds(&self, m: &mut Mesh, g: &mut Rng, fan: bool) {
        let q = self.scale;
        let root = self.p - self.n * 0.072;
        let start_leaf = m.vtx.len();
        let count = if fan { 11 } else { 6 };
        for k in 0..count {
            let t = k as f32 / (count - 1) as f32 * 2. - 1.;
            let ang = if fan {
                t * 1.15 + 0.051 * (k as f32 * 4.27).sin()
            } else {
                2.4 * k as f32
            };
            let len = q * if fan {
                (1. - t.abs() * 0.23) * g.range(0.87, 1.15)
            } else {
                g.range(0.32, 1.)
            };
            let along = if fan {
                let bow = (k as f32 * 2.4).cos() * 0.23;
                (self.n * ang.cos() + self.u * ang.sin() + self.v * bow).normalize()
            } else {
                self.n * 0.78 + (self.u * ang.sin() + self.v * ang.cos()) * g.range(0.23, 0.84)
            };
            let side = if fan {
                self.u * ang.cos() - self.n * ang.sin()
            } else {
                self.u * ang.cos() - self.v * ang.sin()
            };
            let normal = side.cross(along).normalize_or_zero();
            let hook = if fan {
                0.23 * (3.7 * k as f32).cos()
            } else {
                0.
            };
            let start = m.vtx.len() as u32;
            let col = self.base.lerp(self.edge, g.range(0., 0.3));
            let mut prev = root;
            let mut spine = start;
            let seg = if fan {
                6
            } else if len > 0.50 {
                8
            } else {
                5
            };
            for step in 0..=seg {
                let a = step as f32 / seg as f32;
                let w = len
                    * if fan {
                        0.025 * (1.15 - a)
                    } else {
                        0.006 + 0.108 * (3.128 * a).sin().powf(0.65)
                    };
                let p = root
                    + along * len * a
                    + len * (Vec3::Y * 0.15 + normal * (0.14 + hook * a)) * a * a
                    + side * (0.033 * q * a * (a * 8. + ang * 4.).sin());
                let c = col.lerp(self.edge, 0.71 * a.powi(4)) * (0.54 + 0.42 * a);
                let glow = self.glow * (0.09 + 0.9 * a.powi(5));
                let axis = (side + normal * (a * 0.32 * (a * 4. + ang).sin())).normalize_or_zero();
                for sign in [-1f32, 0., 1.] {
                    let ridge = 1. - sign.abs();
                    polyp(
                        m,
                        p + axis * w * sign + normal * (w * 0.32 * ridge),
                        (normal + axis * sign * 0.67).normalize_or_zero(),
                        c * (0.85 + 0.15 * ridge),
                        a,
                        glow * (0.65 + 0.35 * ridge),
                    );
                }
                let idx = m.vtx.len() as u32 - 3;
                // A branch inserts two pairs of vertices after the midrib.
                // Keep the spine index rather than joining to a leaf tip.
                if step > 0 {
                    m.quad(spine, spine + 1, idx + 1, idx);
                    m.quad(spine + 1, spine + 2, idx + 2, idx + 1);
                }
                if fan && step >= 2 {
                    // Attach each pinna at its own node. Bending them into
                    // the central stalk yielded a solid triangular sheet
                    // when several undisturbed leaves faced the viewer.
                    for sign in [-1., 1.] {
                        let spread =
                            q * (if step < seg {
                                g.range(0.075, 0.134)
                            } else {
                                0.058
                            }) * (1.28 - 0.41 * a);
                        let shoulder = prev;
                        let d = (p - prev).normalize_or_zero();
                        let ix = spine + if sign > 0. { 2 } else { 0 };
                        for bias in [0.76, 1.75] {
                            let tangent = (d * bias + axis * sign).normalize_or_zero();
                            let twist = sign * (3. * ang + a * 5.).cos();
                            let face = (normal + tangent * (twist * 0.36)).normalize_or_zero();
                            let cross = face.cross(tangent).normalize_or_zero();
                            let mid = shoulder + (tangent * 0.73 + axis * sign * 0.18) * spread;
                            let end = shoulder
                                + (tangent * 1.19 + d * 0.49 + normal * (twist * 0.46)) * spread;
                            let edge = m.vtx.len() as u32;
                            for flank in [-1., 1.] {
                                polyp(
                                    m,
                                    mid + cross * (spread * 0.24 * flank),
                                    (face + cross * (0.47 * flank)).normalize_or_zero(),
                                    c.lerp(self.edge, 0.38),
                                    a,
                                    glow * 0.92,
                                );
                            }
                            polyp(
                                m,
                                end,
                                face,
                                self.edge,
                                (a + 0.079).min(1.),
                                self.glow * (0.22 + a * 0.64),
                            );
                            m.tri(ix, edge, edge + 1);
                            m.tri(edge, edge + 2, edge + 1);
                        }
                    }
                }
                if step == seg || step == seg / 2 || step == 1 {
                    m.soft_block((p + prev) * 0.5, 0.211 * len + 0.021);
                }
                spine = idx;
                prev = p;
            }
            debug_assert!(m.vtx.len() > start as usize);
        }
        soft_tissue(m, start_leaf, root);
    }
}
// Dense, low relief on upper reef lips. Each holdfast is buried under a
// triangle, so even an undercut can carry a colony without a pedestal.
fn velvet(m: &mut Mesh, f: Face, mut g: Rng) {
    let first = m.vtx.len();
    let root = f.p - f.n * 0.045;
    let size = f.scale;
    let ivory = f.edge.lerp(vec3(1., 0.98, 0.74), 0.14);
    let roll = g.range(0.28, 0.95);
    let petals = if g.chance(0.4) { 7 } else { 5 };
    for d in 0..petals {
        let a = TAU * d as f32 / petals as f32 + g.range(-0.24, 0.24);
        let side = f.u * a.sin() + f.v * a.cos();
        let axis = f.n.cross(side);
        let s = size * g.range(0.62, 1.04);
        let normal = (f.n * 0.64 - side * 0.76).normalize();
        let tip = root + (f.n * (0.38 + roll * 0.36) + side * 0.55) * s;
        let mid = root + (f.n * 0.31 + side * 0.26) * s;
        let color = f.base.lerp(ivory, g.range(0.12, 0.44));
        let idx = polyp(m, root, normal, f.base * 0.39, 0.15, 0.);
        for sign in [-1., 1.] {
            polyp(
                m,
                mid + axis * (sign * s * 0.163),
                normal + axis * sign * 0.31,
                color,
                0.68,
                f.glow * 0.19,
            );
        }
        for sign in [-1., 1.] {
            polyp(
                m,
                tip + axis * (sign * s * 0.238),
                normal + axis * sign * 0.52,
                color.lerp(ivory, 0.29),
                0.86,
                f.glow * 0.49,
            );
        }
        polyp(
            m,
            tip + side * s * 0.18 + f.n * (s * 0.128),
            normal,
            ivory,
            0.98,
            f.glow * 0.85,
        );
        m.tri(idx, idx + 1, idx + 2);
        m.quad(idx + 1, idx + 2, idx + 4, idx + 3);
        m.tri(idx + 3, idx + 4, idx + 5);
    }
    soft_tissue(m, first, root);
    m.block(root + f.n * (size * 0.43), size * 0.837);
}
// Little broadleaf stands with a curled axis and folded blades. Leaves
// overlap at their holdfast and fan toward the local current as they age.
fn blades(m: &mut Mesh, f: Face, mut g: Rng) {
    let start_leaf = m.vtx.len();
    let root = f.p - f.n * (0.032f32.min(f.scale * 0.16));
    let curl = g.range(-0.55, 0.62);
    let lean = g.range(0.04, 0.26);
    let lank = g.chance(0.52);
    let cnt = if lank { 5 + g.below(4) } else { 3 + g.below(4) };
    let phase = g.f32() * TAU;
    let across = f.u * phase.sin() + f.v * phase.cos();
    let rows = if f.scale > 0.69 {
        8
    } else if f.scale > 0.36 {
        5
    } else {
        3
    };
    for j in 0..cnt {
        let a = phase + 2.399963 * j as f32 + g.sym() * 0.42;
        let along = f.u * a.cos() + f.v * a.sin();
        let side = f.n.cross(along);
        let size = f.scale * g.range(0.51, 1.);
        let width = size
            * if lank {
                g.range(0.057, 0.112)
            } else {
                g.range(0.104, 0.227)
            };
        let run = g.range(0.20, 0.49);
        let lift = g.range(0.55, 0.85) - run * 0.19;
        let ink = f.base.lerp(f.edge, g.range(0., 0.21));
        for k in 0..=rows {
            let t = k as f32 / rows as f32;
            let bend = t * t;
            let dir = (along * run + f.n * lift + across * lean).clamp_length_max(0.85);
            let pos = root
                + size
                    * (dir * t + along * (0.12 * bend) - f.n * (curl * 0.23 * bend)
                        + side * (0.074 * t * (5.8 * t + a).sin()));
            let axis = (side + f.n * curl * t).normalize_or_zero();
            let face =
                (f.n * (run + 0.44 * t) - along * (lift - curl * t * 0.35)).normalize_or_zero();
            let w = width
                * (0.057
                    + (3.12 * t)
                        .sin()
                        .max(0.)
                        .powf(if lank { 0.92 } else { 0.53 }));
            let c = ink.lerp(f.edge, 0.69 * t.powi(3)) * (0.38 + 0.52 * t.sqrt());
            let glow = f.glow * t.powi(4);
            let first = m.vtx.len() as u32;
            for b in [-1f32, 0., 1.] {
                let edge = b.abs();
                let v = pos + axis * (w * b) + face * (w * edge * 0.33);
                let norm = (face - axis * (b * 0.65)).normalize_or_zero();
                polyp(
                    m,
                    v,
                    norm,
                    c * (1. - 0.17 * edge),
                    t,
                    glow * (0.93 - 0.34 * edge),
                );
            }
            if k > 0 {
                m.quad(first - 3, first - 2, first + 1, first);
                m.quad(first - 2, first - 1, first + 2, first + 1);
            }
        }
    }
    soft_tissue(m, start_leaf, root);
    m.soft_block(root + f.n * (0.39 * f.scale), 0.70 * f.scale);
}

// Small calcareous tubes gather along fractures on rock that is too
// steep or exposed for a full coral head. The ridges and dark apertures
// are geometry, so the relief stays visible when viewed from the side.
fn crust(m: &mut Mesh, p: Vec3, n: Vec3, id: usize, g: &mut Rng) {
    let u = n.any_orthonormal_vector();
    let v = n.cross(u);
    let (pigment, lip, glow) = tint(id, g.below(3));
    let shell = pigment.lerp(vec3(0.76, 0.71, 0.56), g.range(0.24, 0.57));
    let span = g.range(0.072, 0.167);
    let count = 3 + g.below(6);
    let phase = g.f32() * TAU;
    for k in 0..count {
        let theta = phase + k as f32 * 2.399963;
        let side = u * theta.cos() + v * theta.sin();
        let radial = (k as f32).sqrt();
        let r = span * g.range(0.65, 1.1) / (1. + radial * 0.4);
        let root = p - n * (0.047 + 0.12 * span);
        let reach = (n * g.range(1.04, 1.97) + side * radial * 0.72) * span;
        let count = 9u32;
        for row in 0..4 {
            let t = [0., 0.60, 1., 0.76][row];
            let center = root + reach * t;
            let width = r * [0.78, 1., 0.64, 0.33][row];
            let col = [
                shell * 0.39,
                shell,
                shell.lerp(lip, 0.52) * 0.83,
                pigment * 0.14,
            ][row];
            let start = m.vtx.len() as u32;
            for j in 0..count {
                let a = j as f32 * TAU / count as f32;
                let dir = u * a.cos() + v * a.sin();
                let pos = center + dir * width + n * (0.14 * width * (3. * a + theta).sin());
                let normal = if row == 3 {
                    -dir
                } else {
                    (dir + n * t).normalize()
                };
                let i = polyp(
                    m,
                    pos,
                    normal,
                    col,
                    t,
                    if row == 2 { glow * 0.29 } else { 0. },
                );
                if row > 0 {
                    let next = start + (j + 1) % count;
                    m.quad(i - count, next - count, next, i);
                }
            }
            if row == 3 {
                for j in 1..count - 1 {
                    m.tri(start, start + j, start + j + 1);
                }
            }
        }
    }
}

pub fn fill(m: &mut Mesh, i: i32, j: i32, flora: &Mesh) {
    let seed = world::active().seed;
    let zoned = world::active().generator >= 5;
    let mut sampler = Rng::new(world::key(seed, NURSERY, i, j, 0));
    let schools = clearance::orbits(flora);
    let border_route = super::botany::border_routes(i, j);
    let mut index = 0;
    let mut seen = 0;
    let mut anchors = Vec::with_capacity(1940);
    let mut under = Vec::new();
    let mut low = Rng::new(world::key(seed, NURSERY ^ 0xb2, i, j, 0));
    let mut low_count = 0;
    let mut debris = Rng::new(world::key(seed, NURSERY ^ 0x6c65646765, i, j, 0));
    let mut fragments = 0;
    let mut reefs = ledges::Garden::new(seed, i, j);
    let mut pacific = pinnacles::Nursery::new(seed, i, j);
    let mut vents = vents::Field::new(seed, i, j);
    // A separate stream keeps a shell in one eddy from changing the
    // larger colony or the school swimming above the next one.
    let mut drift = Rng::new(world::key(seed, NURSERY ^ 0xd741, i, j, 0));
    terrain::visit_faces(i, j, |[a, b, c], n| {
        if a.y.min(b.y).min(c.y) > -0.58 || n.length_squared() < 0.85 {
            return;
        }
        let area = (b - a).cross(c - a).length() * 0.5;
        let wall = 1. - n.y.max(0.);
        if zoned {
            if super::hollows::gap((a + b + c) / 3.) < 0.48 {
                return;
            }
            reefs.sow([a, b, c], n, area);
            pacific.sow([a, b, c], n, area);
            vents.sow([a, b, c], n, area);
        }
        // Supplement tall gardens with small colonies in the cracks.
        let elevation = if a.y > -34. { 1.0 } else { 0.37 };
        let shoots = (area * (0.69 + wall * 0.46) * elevation + low.f32()).min(16.) as usize;
        for _ in 0..shoots {
            let p = a.lerp(b.lerp(c, low.f32()), low.f32().sqrt());
            if !(-115.0..-1.19).contains(&p.y) {
                continue;
            }
            let patch = vnoise2(
                (p.x - p.y * 0.47) * 0.25,
                (p.z + p.y * 0.85) * 0.29,
                seed as u32 ^ 0x6d61,
            );
            // Low crevice pockets gather shell hash. Exposed walls instead
            // break into roughly horizontal flakes following the joint set.
            if zoned
                && fragments < 670
                && patch > 0.48
                && debris.chance((patch - 0.43) * (0.69 + wall * 0.81))
                && !clearance::reserved(p, 0.30)
                && !super::discoveries::bed_reserved(p, 0.30)
                && !schools.iter().any(|o| o.overlaps(p, 0.32))
            {
                lithic::deposit(m, p, n, [a, b, c], debris.next_u64());
                fragments += 1;
            }
            let colony = zoned.then(|| {
                let env = habitat::sample(p + n * 0.4);
                (env.dominant(), ecology::grove(seed, p, n, &env))
            });
            if let Some((biome, field)) = colony {
                if field.cover < 0.55 && p.y > -31. {
                    let free = |q: Vec3| {
                        !clearance::reserved(q, 0.50)
                            && !super::discoveries::bed_reserved(q, 0.50)
                            && !schools.iter().any(|o| o.overlaps(q, 0.55))
                    };
                    if n.y < 0.80
                        && patch > 0.51
                        && drift.chance(0.19)
                        && free(p)
                        && terrain::safe(p + n * 0.34)
                    {
                        crust(m, p, n, biome, &mut drift);
                    } else if n.y > 0.91 && p.y > -13. && patch > 0.50 && drift.chance(0.047) {
                        let heading = field.flow + drift.sym() * 0.41;
                        let flow = vec3(heading.cos(), 0., heading.sin());
                        for k in 0..1 + drift.below(4) {
                            let b =
                                p + flow * (k as f32 * 0.46) + n.cross(flow) * drift.sym() * 0.41;
                            // A drift may reach a neighbour's water column.
                            // Only this tile's courses have been checked here.
                            if (b.x / 64.).floor() as i32 != i
                                || (b.z / 64.).floor() as i32 != j
                                || b.x.abs().max(b.z.abs()) > 1023.
                            {
                                continue;
                            }
                            let (q, up) = terrain::bed_contact(b.x, b.z);
                            if up.y > 0.88 && (q.y - p.y).abs() < 0.39 && q.y < -0.85 && free(q) {
                                super::botany::tidepool(m, q, up, biome, &mut drift);
                            }
                        }
                    }
                }
                // Small nursery plants form clustered halos at the outcrop
                // edge and taper to bare sediment along current channels.
                let pocket = lee(p, seed);
                let keep = (field.cover * field.cover * (0.53 + 0.67 * patch)).max(pocket * 0.95);
                let bank = ecology::settlement(seed, p);
                if patch + 0.45 * pocket < 0.28 || !low.chance(keep * (0.18 + 1.68 * bank)) {
                    continue;
                }
            } else if patch < 0.35 || !low.chance(0.31 + 0.69 * patch) {
                continue;
            }
            let scale = if let Some((_, field)) = colony {
                (0.13 + 0.94 * low.f32().powf(1.75)) * (0.48 + field.age * 0.61)
            } else {
                low.range(0.28, 0.84) * (0.74 + patch * 0.47)
            };
            let center = p + n * scale * 0.43;
            let r = scale * 0.93 + 0.08;
            if clearance::reserved(center, r)
                || (zoned && super::discoveries::bed_reserved(center, r))
                || schools.iter().any(|o| o.overlaps(center, r))
                || (zoned && border_route(center, r))
                || !terrain::safe(p + n * 0.335)
            {
                continue;
            }
            let (base, edge, glow) = if let Some((id, field)) = colony {
                let tone = if low.chance(0.87) {
                    field.tone
                } else {
                    low.below(3)
                };
                let (c, t, g) = tint(id, tone);
                (
                    c * low.range(0.74, 1.05),
                    t,
                    g * field.glow * low.range(0.34, 0.87),
                )
            } else {
                let id = habitat::sample(p + n * 0.4).dominant();
                tint(id, if patch > 0.69 { 2 } else { low.below(2) })
            };
            let u = n.any_orthonormal_vector();
            let f = Face {
                p,
                n,
                u,
                v: n.cross(u),
                scale,
                base,
                edge,
                glow: glow * 0.82,
            };
            low_count += 1;
            let entry = (
                f,
                Rng::new(world::key(seed, NURSERY ^ 0x27, i, j, low_count as u64)),
            );
            if under.len() < 2850 {
                under.push(entry);
            } else {
                let k = low.below(low_count);
                if k < under.len() {
                    under[k] = entry
                }
            }
        }
        let fecundity = if zoned {
            0.58 + 1.14 * ecology::settlement(seed, (a + b + c) / 3.)
        } else {
            1.
        };
        let expected = area * (0.37 + 0.075 * wall) * fecundity;
        let count = (expected + sampler.f32()).min(24.) as usize;
        for _ in 0..count {
            index += 1;
            let mut g = Rng::new(world::key(seed, NURSERY, i, j, index));
            let u = g.f32().sqrt();
            let p = a * (1. - u) + b.lerp(c, g.f32()) * u;
            if p.y > -0.65 || p.y < -120. {
                continue;
            }
            let pattern = vnoise2(
                (p.x + p.y * 0.74) / 5.6,
                (p.z - p.y * 0.56) / 4.6,
                seed as u32 ^ 0x617a,
            );
            let colony = zoned.then(|| {
                let env = habitat::sample(p + n * 0.52);
                (env.dominant(), ecology::grove(seed, p, n, &env))
            });
            let pocket = if zoned { lee(p, seed) } else { 0. };
            let crest = if zoned {
                let ridge = vnoise2(0.127 * p.x + 0.074 * p.z, p.z * 0.146, seed as u32 ^ 0x87ad);
                (1. - ramp(9., 18., -p.y)) * ramp(-0.12, 0.36, n.y) * ramp(0.16, 0.68, ridge)
            } else {
                0.
            };
            // Joint lines on a wall are coherent over several metres.
            // Fine substrate follows the nearest sheltered crack, while
            // the exposed faces between colonies carry only low growth.
            let joint = if zoned && wall > 0.14 {
                let vein = vnoise2(
                    p.x * 0.35 - p.z * 0.13 + p.y * 0.17,
                    p.z * 0.31 + p.x * 0.19 + p.y * 0.42,
                    seed as u32 ^ 0x539e,
                );
                ramp(0.14, 0.76, wall) * (ramp(0.26, 0.69, pattern * 0.62 + vein * 0.38) - 0.51)
            } else {
                0.
            };
            if let Some((_, field)) = colony {
                // Compress seedlings near mature faces. Leave open sand as
                // connected channels rather than peppering every gap.
                let bank = ecology::settlement(seed, p);
                if !g.chance(
                    (0.14 + 1.57 * bank + 0.29 * wall)
                        * (field.cover
                            * (0.38 + 0.72 * field.canopy + 0.09 * wall)
                            * (1. + joint * 1.16))
                            .max(joint * 0.57)
                            .max(pocket * 0.88)
                            // The exposed slope supports taller growth. Loose
                            // sand on the flat crown stays open between patches.
                            .max(crest * (0.065 + 0.385 * ramp(0.065, 0.31, wall))),
                ) {
                    continue;
                }
            } else if !g.chance(0.32 + pattern * 0.98 + wall * 0.28) {
                continue;
            }
            let scale = if let Some((_, field)) = colony {
                (0.24 + 1.25 * g.f32().powf(1.51))
                    * (0.57 + 0.92 * field.age + 0.16 * wall + 0.36 * joint)
            } else {
                g.range(0.48, 1.37) * (0.74 + 0.64 * pattern + 0.17 * wall)
            }
            .min(1.47)
            .min((-p.y - 0.49) * 0.65);
            if scale < 0.18 {
                continue;
            }
            let center = p + n * (0.44 * scale);
            let r = scale * 1.01;
            if clearance::reserved(center, r)
                || (zoned && super::discoveries::bed_reserved(center, r))
                || schools.iter().any(|o| o.overlaps(center, r + 0.09))
                || (zoned && border_route(center, r + 0.09))
            {
                continue;
            }
            if !terrain::safe(p + n * (0.37 + scale * 0.095)) {
                continue;
            }
            let (base, edge, glow, theta) = if let Some((biome, field)) = colony {
                let (c, t, l) = tint(
                    biome,
                    if g.chance(0.78) {
                        field.tone
                    } else {
                        g.below(3)
                    },
                );
                (
                    c * g.range(0.75, 1.05),
                    t,
                    l * field.glow,
                    field.flow + g.sym() * 0.51,
                )
            } else {
                let biome = habitat::sample(p + n * 0.52).dominant();
                let (c, t, l) = tint(biome, g.below(3));
                (c, t, l, g.f32() * TAU)
            };
            let e = n.any_orthonormal_vector();
            let u = e * theta.cos() + n.cross(e) * theta.sin();
            let f = Face {
                p,
                n,
                u,
                v: n.cross(u),
                scale,
                base,
                edge,
                glow: glow * g.range(0.64, 1.11),
            };
            let dice = if let Some((biome, field)) = colony {
                // Nearby polyps inherit the parent's form. Occasional new
                // settlers share the same ledge without exactly repeating it.
                if g.chance(0.74) {
                    let shift = [0.10, 0.43, 0.30, 0.85, 0.50, 0.19, 0.69][biome];
                    (field.family + shift + 0.22 * joint + (0.10 + 0.13 * wall) * g.sym())
                        .rem_euclid(1.)
                } else {
                    g.f32()
                }
            } else {
                g.f32()
            };
            seen += 1;
            let entry = (f, g, dice, wall, colony, pocket, crest);
            if anchors.len() < 1872 {
                anchors.push(entry);
            } else {
                let k = sampler.below(seen);
                if k < anchors.len() {
                    anchors[k] = entry;
                }
            }
        }
    });
    // Compete for the same illuminated space as the tall botany layer.
    // Keep the separate RNG streams: skipping a crowded holdfast must
    // not change the siblings on the next bed.
    let mut crowns = ledges::Occupied::default();
    let mut feeding = ledges::Occupied::default();
    let mut reserved = 0..0;
    if zoned {
        for &(p, r) in flora.blocks.iter().chain(&flora.soft) {
            if r > 0.19 {
                crowns.mark(p, r * 0.84);
            }
        }
        pacific.grow(m, &mut crowns, &schools, &border_route);
        // Reserve a complete vent field before small colonies can occupy the
        // narrow seam beside its first chimney. The understory grows last.
        let head = m.vtx.len();
        let hard = m.blocks.len();
        vents.grow(m, flora, &schools, &border_route);
        for v in &m.vtx[head..] {
            if v.mat == 21.125 {
                m.features
                    .push((Vec3::from(v.p), Vec3::from(v.n), v.aux, 7));
            }
        }
        for &(p, r) in &m.blocks[hard..] {
            crowns.mark(p, r);
        }
        families::grow(m, &mut crowns, i, j, &schools, &border_route);
        let first = m.soft.len();
        for (q, scale, angle) in super::botany::benthic::clearings(i, j) {
            let (p, up) = terrain::bed_contact(q.x, q.z);
            if up.y < 0.64 || !(-121. ..-1.07).contains(&p.y) {
                continue;
            }
            let mid = p + up * (scale * 0.36);
            let r = if matches!(habitat::sample(mid).dominant(), 0 | 4 | 6) {
                2.42 * scale
            } else {
                2.01 * scale
            };
            if feeding.intersects(mid, r + 0.87)
                || crowns.intersects(mid, r)
                || schools.iter().any(|o| o.overlaps(mid, r))
                || !clearance::resident_clear(mid, r)
                || clearance::reserved(mid, r)
                || super::discoveries::reserved(mid, r)
                || super::botany::benthic::check_run(p, up, scale, angle).is_none()
            {
                continue;
            }
            feeding.mark(mid, r + 0.15);
            m.soft_block(mid, r + 0.15);
            if m.soft.len() - first >= 23 {
                break;
            }
        }
        reserved = first..m.soft.len();
    }
    for (f, g) in under {
        if zoned {
            let point = f.p + f.n * f.scale * 0.33;
            if feeding.intersects(point, 0.72 * f.scale) {
                continue;
            }
            if f.scale > 0.28 && crowns.intersects(point, 0.14 * f.scale) {
                continue;
            }
            if f.scale > 0.43 {
                crowns.mark(point, 0.18 * f.scale);
            }
            blades(m, f, g)
        } else {
            velvet(m, f, g);
        }
    }
    // Keep or discard the complete colony. Trimming just its collider
    // leaves a visible tip in the path with no corresponding protection.
    let clear_tip = |m: &mut Mesh, [at, idx, hard, soft]: [usize; 4]| {
        let hit = zoned
            && m.blocks[hard..]
                .iter()
                .chain(&m.soft[soft..])
                .any(|&(p, r)| border_route(p, r) || schools.iter().any(|o| o.overlaps(p, r)));
        if hit {
            m.vtx.truncate(at);
            m.idx.truncate(idx);
            m.blocks.truncate(hard);
            m.soft.truncate(soft);
        }
        !hit
    };
    // Competition between coral colonies is strongest on the richest
    // shelves. Scale the recruitment probability with the available
    // population before settlement, so there is no cutoff across the tile.
    let recruits = (161. / (anchors.len() as f32).max(1.)).min(1.);
    'settle: for (mut f, mut g, dice, wall, colony, pocket, crest) in anchors {
        if zoned {
            let p = f.p + f.n * f.scale * 0.34;
            if feeding.intersects(p, 0.77 * f.scale) {
                continue;
            }
            if crowns.intersects(p, 0.21 * f.scale) {
                // Keep a low understorey beside a large neighbour. Use
                // the original, larger safety margin for the swim lanes.
                if f.scale < 0.39 || crowns.intersects(f.p, 0.082) {
                    continue;
                }
                f.scale *= 0.46;
            }
        }
        let before = [m.vtx.len(), m.idx.len(), m.blocks.len(), m.soft.len()];
        let scale = f.scale;
        if let Some((biome, grove)) = colony {
            // Established fans break the silhouette of the drop-off. Use
            // authentic Cove forms at irregular intervals, including on
            // sloped rock, and reserve their entire reach before growing.
            if f.n.y > -0.29
                && g.chance(
                    0.010 + 0.017 * grove.age + 0.008 * wall + 0.16 * pocket + 0.135 * crest,
                )
            {
                let span = (g.range(1.08, 2.74) * (0.69 + grove.age * 0.51) * (1. - pocket * 0.4))
                    .min(2.47)
                    .min((-f.p.y - 0.89) * 0.85);
                // At a shallow lip, smaller colonies can fit under a passing
                // school or between the rocks even when the full fan cannot.
                for span in [
                    span,
                    if crest > 0.12 || pocket > 0.15 {
                        span * 0.56
                    } else {
                        0.
                    },
                ] {
                    let center = f.p + f.n * 0.39 * span;
                    let r = 1.13 * span + 0.24;
                    if span > 0.65
                        && !crowns.intersects(center, span * 0.31)
                        && !feeding.intersects(center, r)
                        && !clearance::reserved(center, r)
                        && !schools.iter().any(|o| o.overlaps(center, r))
                        && !border_route(center, r)
                        && !super::discoveries::bed_reserved(center, r)
                        && terrain::safe(center)
                        && terrain::safe(f.p + f.n * span * 0.79)
                    {
                        // In deep water keep broad hard tables below the
                        // soft fans. They otherwise project almost two
                        // metres into the narrow passage along a wall.
                        // Keep the original reserved margin for the fish.
                        let shade = ramp(34., 78., -f.p.y);
                        let face = ramp(0.80, 0.31, f.n.y);
                        // Water motion limits the height of large colonies
                        // on a surf-exposed crest.
                        let wash = ramp(11., 3., -f.p.y) * ramp(0.55, 0.94, f.n.y);
                        let reach = span * (1. - 0.46 * shade * face - 0.21 * wash);
                        super::botany::ledge(m, biome, f.p, f.n, reach, grove, &mut g);
                        if clear_tip(m, before) {
                            crowns.mark(center, reach * 0.48);
                            continue 'settle;
                        }
                    }
                }
            }
        }
        let crown = f.p + f.n * f.scale * 0.41;
        if let Some((id, field)) = colony {
            // Sheltered slopes grow fleshy sun cups. The upright fans are
            // exposed to moving water. Use an independent strain key so
            // changing one species cannot reshuffle other colonies.
            let mut strain = Rng::new(world::mix(
                seed ^ ((f.p.x.to_bits() as u64) << 32)
                    ^ f.p.y.to_bits() as u64
                    ^ ((f.p.z.to_bits() as u64) << 13),
            ));
            let shelter = 0.12 + 0.34 * field.age + 0.16 * field.cover + 0.12 * wall;
            if scale >= 0.228
                && strain.chance(recruits * (shelter + 0.31 * ramp(0.27, 1.05, scale)))
                && !crowns.intersects(crown, 0.29 * scale)
                && !feeding.intersects(crown, 0.90 * scale)
                && terrain::safe(f.p + f.n * scale * 0.84)
            {
                let kind = coral::species(id, dice, &mut strain);
                coral::plant(m, &f, id, kind, &mut strain);
                // A diver can swim through the softer tips. The animal
                // avoidance envelope includes their full sweep.
                m.soft_block(crown, scale * 0.90);
                m.block(
                    f.p + f.n * scale * 0.20,
                    scale * if kind == 4 { 0.39 } else { 0.21 },
                );
                if clear_tip(m, before) {
                    coral::publish(m, &f, id, kind);
                    crowns.mark(crown, scale * 0.52);
                    continue 'settle;
                }
            }
        }
        if dice
            < if zoned {
                0.17 - wall * 0.064
            } else {
                0.28 + wall * 0.12
            }
        {
            f.rosette(m, &mut g, zoned);
        } else if dice < if zoned { 0.36 } else { 0.47 } {
            // Tall barrels prefer sheltered, upright substrates.
            // Strongly inclined colonies remain squat and keep their
            // mouths on the rock side of the passing fans.
            let mut barrel = f;
            if zoned {
                let wash = ramp(13., 3., -barrel.p.y);
                let exposed = wash.max(ramp(0.69, 0.24, barrel.n.y));
                let height = 0.98 - 0.35 * exposed;
                if barrel.scale > height {
                    barrel.scale = height + (barrel.scale - height) * 0.23;
                }
            }
            barrel.chimneys(m, &mut g);
        } else {
            f.fronds(
                m,
                &mut g,
                dice > if zoned { 0.71 - wall * 0.138 } else { 0.845 } && scale > 0.51,
            );
        }
        if clear_tip(m, before) && zoned {
            crowns.mark(crown, scale * 0.35);
        }
    }
    if zoned {
        reefs.grow(m, flora, &schools, &border_route);
        vegetation::grow(m, &mut crowns, i, j, &schools, &border_route);
        // The broad search volumes are for settlement only. Each walker
        // has to pass the final detailed flora and footing tests itself.
        m.soft.drain(reserved);
    }
}
mod coral;
mod families;
mod ledges;
mod pinnacles;
mod vegetation;
mod vents;
