//! Shoals land residents. Local units are metres with +X along the nose.
//! Vertex aux selects the coat. The joint and its bind points are stored
//! once with the model and re-used by every member of a herd.
use super::Species;
use crate::island::Mesh;
use glam::{vec3, Vec3};
use std::f32::consts::{PI, TAU};
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const FUR: f32 = 0.;
const PALE: f32 = 1.;
const HORN: f32 = 2.;
const WET: f32 = 3.;
const SHINE: f32 = 4.;
const SHELL: f32 = 5.;
const PLUME: f32 = 6.;
const SILK: f32 = 7.;
const SHADE: f32 = 8.;
const HOOF: f32 = 9.;
const SPOT: f32 = 10.;
const INK: u32 = 0x241d22;
const IVORY: u32 = 0xf7e8c8;
type Section = (Vec3, f32, f32, u32);
fn color(c: u32) -> Vec3 {
    vec3(
        ((c >> 16) & 255) as f32,
        ((c >> 8) & 255) as f32,
        (c & 255) as f32,
    ) / 255.
}
#[derive(Default)]
struct Animal {
    mesh: Mesh,
    tier: usize,
    part: f32,
    rig: [f32; 4],
}
impl Animal {
    fn joint(&mut self, part: f32, rig: [f32; 4]) {
        self.part = part;
        self.rig = rig;
    }
    fn node(&mut self, q: Vec3, n: Vec3, c: Vec3, mat: f32) -> u32 {
        let id = self.mesh.v(q, n, c, self.part, mat);
        self.mesh.motion(self.rig);
        id
    }
    // Parallel transport the basis round bent horns, ears and long tails.
    // A cross product over neighbouring contours accounts for taper and
    // changing ring axes. The end caps close the underside at oblique angles.
    fn sweep(&mut self, pts: &[Section], n: usize, mat: f32, belly: Option<u32>) {
        // Use the original skeletal stations even for the smallest outline.
        // This keeps the knees, horn points and neck rig on the same path.
        let n = [n, (n / 2).max(5), (n / 4).max(3)][self.tier];
        let first = self.mesh.vtx.len() as u32;
        let last = pts.len() - 1;
        let mut side = Z;
        let mut rows = Vec::with_capacity(pts.len());
        for (j, &(p, h, w, _)) in pts.iter().enumerate() {
            let tangent =
                (pts[(j + 1).min(last)].0 - pts[j.saturating_sub(1)].0).normalize_or_zero();
            let up = side.cross(tangent).try_normalize().unwrap_or(Y);
            side = tangent.cross(up).try_normalize().unwrap_or(Z);
            rows.push((p, up * h, side * w, tangent));
        }
        let radial = |k: usize, s: f32, c: f32| rows[k].0 + rows[k].1 * c + rows[k].2 * s;
        for (j, &(p, y, z, t)) in rows.iter().enumerate() {
            let coat = color(pts[j].3);
            for k in 0..n {
                let (s, c) = (k as f32 * TAU / n as f32).sin_cos();
                let q = radial(j, s, c);
                let d = radial((j + 1).min(last), s, c) - radial(j.saturating_sub(1), s, c);
                let mut normal = (z * c - y * s).cross(d).try_normalize().unwrap_or(t);
                if normal.dot(q - p) < 0. {
                    normal = -normal;
                }
                let ink = if let Some(white) = belly {
                    let a = ((-0.26 - normal.y) * 2.45).clamp(0., 1.);
                    coat.lerp(color(white), a * a * (3. - 2. * a))
                } else {
                    coat
                };
                self.node(q, normal, ink, mat);
                if j > 0 {
                    let l = first + ((j - 1) * n + k) as u32;
                    let r = first + ((j - 1) * n + (k + 1) % n) as u32;
                    self.mesh.quad(l, r, r + n as u32, l + n as u32);
                }
            }
        }
        for j in [0, last] {
            let sign = if j == 0 { -1. } else { 1. };
            let cap = self.node(pts[j].0, sign * rows[j].3, color(pts[j].3), mat);
            for k in 0..n {
                let l = first + (j * n + k) as u32;
                let r = first + (j * n + (k + 1) % n) as u32;
                if j == 0 {
                    self.mesh.tri(cap, r, l)
                } else {
                    self.mesh.tri(cap, l, r)
                }
            }
        }
    }
    fn form(&mut self, pts: &[(f32, f32, f32, f32, u32)], mat: f32, belly: Option<u32>) {
        let shape: Vec<_> = pts
            .iter()
            .map(|&(x, y, h, w, c)| (vec3(x, y, 0.), h, w, c))
            .collect();
        self.sweep(&shape, 24, mat, belly)
    }
    fn bead(&mut self, p: Vec3, r: Vec3, ink: u32, mat: f32) {
        if self.tier == 2 && r.max_element() < 0.016 && self.part != 7. {
            return;
        }
        let (n, m) = if r.max_element() > 0.025 {
            (12, [8, 5, 3][self.tier])
        } else {
            (9, [6, 4, 2][self.tier])
        };
        let mut ring = Vec::with_capacity(m + 1);
        for i in 0..=m {
            let (s, c) = (PI * (i as f32 / m as f32 - 0.5)).sin_cos();
            ring.push((p + X * s * r.x, r.y * c.max(0.01), r.z * c.max(0.01), ink));
        }
        self.sweep(&ring, n, mat, None)
    }
    fn stroke(&mut self, p: Vec3, q: Vec3, r: f32, k: f32, ink: u32, mat: f32) {
        // Pheasant toes are the entire foot joint, including in silhouette.
        if (self.tier > 0 && r.max(k) < 0.003) || (self.tier == 2 && r.max(k) < 0.01 && mat != HOOF)
        {
            return;
        }
        self.sweep(&[(p, r, r, ink), (q, k, k, ink)], 7, mat, None)
    }
    fn eye(&mut self, p: Vec3, d: f32, r: f32, iris: u32, slit: f32) {
        // Orbital rim, moist cornea, iris, pupil and an off-centre catchlight.
        let out = Z * d;
        self.part = 7.;
        let ball = p + out * r * 0.14;
        if self.tier > 0 {
            self.bead(ball, vec3(1.25, 0.81, 0.84) * r, INK, WET);
            if self.tier == 1 {
                self.bead(ball + out * r * 0.59, vec3(0.8, 0.62, 0.37) * r, iris, WET);
            }
            self.part = 2.;
            return;
        }
        // Almond lids taper under the brow and run into the tear duct.
        for side in [-1., 1.] {
            let arc: Vec<_> = (0..=12)
                .map(|i| {
                    let t = i as f32 / 12.;
                    let arch = (PI * t).sin();
                    let pt = p + r
                        * (X * (t * 3.2 - 1.6)
                            + Y * (side * 0.78 * arch - t * 0.32 + 0.18)
                            + out * (0.43 * arch));
                    (
                        pt,
                        r * (0.09 + 0.13 * arch),
                        r * 0.22,
                        if side > 0. { 0x291c16 } else { 0x483323 },
                    )
                })
                .collect();
            self.sweep(&arc, 7, PALE, None);
            if side > 0. && r > 0.014 {
                for (i, &(root, _, _, _)) in arc.iter().enumerate().take(11).skip(2) {
                    let tangent = (i as f32 - 6.) / 7.;
                    let tip = root
                        + r * (X * tangent * 0.24 + Y * (0.36 - 0.21 * tangent.abs()) + out * 0.65);
                    self.stroke(
                        root + out * r * 0.14,
                        tip,
                        r * 0.049,
                        r * 0.009,
                        0x271818,
                        PALE,
                    );
                }
            }
        }
        self.bead(p - 0.12 * r * Y, vec3(1.5, 0.91, 0.52) * r, 0x39281e, PALE);
        self.bead(ball, vec3(1.24, 0.81, 0.68) * r, INK, WET);
        self.bead(ball + out * r * 0.40, vec3(0.94, 0.74, 0.39) * r, iris, WET);
        self.bead(
            ball + out * r * 0.65,
            vec3(0.81 / slit.sqrt(), 0.61 * slit.sqrt(), 0.217) * r,
            0x12101b,
            WET,
        );
        self.bead(
            ball + (out * 0.83 + X * 0.24 + Y * 0.34) * r,
            Vec3::splat(0.133 * r),
            0xfff9da,
            SHINE,
        );
        self.part = 2.;
    }
    fn ears(&mut self, p: Vec3, delta: Vec3, d: f32, width: f32, coat: u32, lining: u32, tip: u32) {
        self.part = 3.;
        self.sweep(
            &[
                (p, width * 0.47, width * 0.5, coat),
                (p + delta * 0.24, width * 0.6, width * 0.90, coat),
                (
                    p + delta * 0.59 + X * width * 0.12,
                    width * 0.43,
                    width,
                    coat,
                ),
                (p + delta * 0.86, width * 0.29, width * 0.54, tip),
                (p + delta, width * 0.059, width * 0.082, tip),
            ],
            12,
            PALE,
            None,
        );
        let front = (X + Z * d * 0.25) * width;
        self.sweep(
            &[
                (
                    p + delta * 0.18 + front * 0.45,
                    width * 0.14,
                    width * 0.2,
                    0x593530,
                ),
                (
                    p + delta * 0.40 + front * 0.53,
                    width * 0.18,
                    width * 0.7,
                    lining,
                ),
                (
                    p + delta * 0.68 + front * 0.45,
                    width * 0.12,
                    width * 0.53,
                    lining,
                ),
                (
                    p + delta * 0.86 + front * 0.26,
                    width * 0.05,
                    width * 0.05,
                    coat,
                ),
            ],
            9,
            PALE,
            None,
        );
        self.part = 2.;
    }
    // Soften the joins where the shoulder and rear leg emerge from the
    // flank. Match the surrounding hide in both pigment and normal space.
    fn blend_skin(&mut self, kind: Species) {
        use Species::*;
        let (height, fore, aft) = match kind {
            Stag => (1., 0x63432d, 0x9e6f46),
            Doe => (0.9, 0x8e6041, 0xaa7950),
            Fawn => (0.59, 0xb16436, 0xb6733c),
            Ibex => (0.735, 0x806449, 0xa78460),
            Fox => (0.345, 0xb05024, 0xb05024),
            Hare => (0.18, 0xc28952, 0xb08055),
            _ => return,
        };
        for vertex in &mut self.mesh.vtx {
            let p = Vec3::from(vertex.p);
            let mut n = Vec3::from(vertex.n);
            let mut c = Vec3::from(vertex.col);
            let joint = vertex.mat;
            let y = p.y / height;
            let side = p.z.signum();
            if joint == 10. || joint == 13. {
                let rel = (p.y / vertex.motion[1]).clamp(0., 1.);
                let w = ((rel - 0.62) * 3.9).clamp(0., 1.);
                let neck = joint == 13.;
                let skin = color(if neck { fore } else { aft });
                c = c.lerp(skin, w);
                let edge =
                    vec3(if neck { 0.33 } else { -0.32 }, (y - 0.88) * 2.65, side).normalize();
                n = n.lerp(edge, w * 0.88).normalize_or_zero();
                // Embed the moving joint in the body wall rather than
                // exposing the end of a cylinder on the rib cage.
                vertex.p[2] *= 1. - 0.16 * ((rel - 0.8) * 5.).clamp(0., 1.);
            }
            if joint == 1. {
                let w = ((1.12 - y) * 4.).clamp(0., 1.) * (p.z.abs() / height * 8.).min(1.);
                n = n
                    .lerp(vec3(0.27, (y - 0.86) * 1.9, side).normalize(), w * 0.79)
                    .normalize_or_zero();
                c = c.lerp(color(fore), w * 0.87);
            }
            if n.length_squared() > 0.9 {
                vertex.n = n.into();
            }
            vertex.col = c.into();
        }
    }
    // Hair cards are seeded on the skin by triangle area. Bind inherited
    // from the parent triangle keeps the fringe attached as the neck turns.
    fn guard_hairs(&mut self, kind: Species) {
        use Species::*;
        if self.tier > 0 || matches!(kind, Tortoise | Pheasant) {
            return;
        }
        let mut rng = crate::util::Rng::new(0x5A17E + kind as u64);
        let (density, size) = match kind {
            Fox => (3850., 0.027),
            Hare => (6500., 0.018),
            Fawn => (2080., 0.022),
            _ => (980., 0.031),
        };
        let original = self.mesh.idx.len();
        for i in (0..original).step_by(3) {
            let [a, b, c] = [i, i + 1, i + 2].map(|j| self.mesh.vtx[self.mesh.idx[j] as usize]);
            if a.mat >= 20. || !(a.aux == FUR || a.aux == SPOT || a.aux == PALE) || a.mat == 7. {
                continue;
            }
            let [p, q, r] = [a, b, c].map(|v| Vec3::from(v.p));
            let leg = a.mat >= 10.;
            let n = (((q - p).cross(r - p)).length() * density * if leg { 0.24 } else { 0.5 }
                + rng.f32()) as usize;
            let face = a.mat == 2. || a.mat == 3. || a.mat == 6.;
            let brush = a.mat == 4. && kind == Fox;
            let mane = a.mat == 1. && matches!(kind, Stag | Ibex | Fox);
            self.joint(a.mat, a.motion);
            for _ in 0..n {
                let u = rng.f32().sqrt();
                let v = rng.f32() * u;
                let bary = |x: Vec3, y: Vec3, z: Vec3| x * (1. - u) + y * (u - v) + z * v;
                let root = bary(p, q, r);
                let normal = bary(a.n.into(), b.n.into(), c.n.into()).normalize_or_zero();
                if normal.length_squared() < 0.8 {
                    continue;
                }
                let long = if brush {
                    2.0
                } else if mane {
                    1.45
                } else if face || leg {
                    0.40
                } else {
                    0.84
                };
                let len = size * long * rng.range(0.57, 1.42);
                let flow = if leg {
                    -Y
                } else if brush {
                    -X + Y * 0.14
                } else if a.mat == 1. {
                    -Y - X * 0.29
                } else if a.mat == 3. {
                    Y
                } else {
                    -X - Y * 0.46
                };
                let fibers = flow - normal * flow.dot(normal);
                let spread = normal.cross(fibers).try_normalize().unwrap_or(Z);
                let tip = root
                    + (fibers * 0.91
                        + spread * (0.23 * rng.sym())
                        + normal * rng.range(0.24, 0.60))
                        * len;
                let width = spread * len * 0.124;
                let anchor = root - normal * len * 0.09;
                let ink = bary(a.col.into(), b.col.into(), c.col.into()) * rng.range(0.80, 1.14);
                let n = (normal + fibers * 0.16).normalize_or_zero();
                // Raised guard hairs curl out from the undercoat. A darker
                // root and split taper follow the joint through every pose.
                let j = self.node(anchor - width, n, ink * 0.88, a.aux);
                self.node(anchor + width, n, ink * 0.88, a.aux);
                if mane || brush {
                    let mid = anchor.lerp(tip, 0.53) + normal * len * 0.19;
                    let edge = (n + spread * 0.27).normalize_or_zero();
                    self.node(mid + width * 0.78, edge, ink, a.aux);
                    self.node(mid - width * 0.78, n, ink * 1.03, a.aux);
                    self.node(tip, n, ink * 1.11, a.aux);
                    self.mesh.quad(j, j + 1, j + 2, j + 3);
                    self.mesh.tri(j + 3, j + 2, j + 4);
                } else {
                    self.node(tip, n, ink * 1.10, a.aux);
                    self.mesh.tri(j, j + 1, j + 2);
                }
            }
        }
    }
    fn shadow(&mut self, rx: f32, rz: f32, x: f32) {
        self.joint(9., [0.; 4]);
        // A single landing patch catches the overlapping shadows from the
        // neck, trunk and tail. Subdivision folds it over the feet.
        let (rows, cols) = [(14, 18), (8, 10), (3, 4)][self.tier];
        for row in 0..=rows {
            for col in 0..=cols {
                let q = vec3(
                    x + rx * (col as f32 * 2. / cols as f32 - 1.) * 2.65,
                    0.,
                    rz * (row as f32 * 2. / rows as f32 - 1.) * 4.6,
                );
                let i = self.node(q, Y, Vec3::ZERO, SHADE);
                if col > 0 && row > 0 {
                    self.mesh.quad(i - cols - 2, i - 1, i, i - cols - 1);
                }
            }
        }
    }
}

// Stifle and carpus differ between front and rear. The feet are separate
// bind groups so they remain level while the shank swings through the arc.
impl Animal {
    fn legs(&mut self, kind: Species) {
        use Species::*;
        for front in [false, true] {
            if front && matches!(kind, Pheasant) {
                continue;
            }
            let (xh, yh, offset, z, w, coat, lower): (f32, f32, f32, f32, f32, u32, u32) =
                match (kind, front) {
                    (Fox, false) => (-0.223, 0.318, 0.074, 0.067, 0.076, 0xcc5422, 0x422630),
                    (Fox, true) => (0.207, 0.313, -0.047, 0.070, 0.057, 0xc95524, 0x341f24),
                    (Hare, false) => (-0.099, 0.172, 0.063, 0.068, 0.076, 0xb88152, 0xbf9267),
                    (Hare, true) => (0.084, 0.136, -0.039, 0.049, 0.031, 0xca9360, 0xe8c296),
                    (Ibex, false) => (-0.33, 0.702, 0.137, 0.113, 0.137, 0x76563d, 0x40342c),
                    (Ibex, true) => (0.287, 0.687, -0.043, 0.114, 0.113, 0x74533e, 0x433128),
                    (Tortoise, false) => (-0.234, 0.124, 0.058, 0.147, 0.044, 0x82734a, 0x726240),
                    (Tortoise, true) => (0.216, 0.142, -0.068, 0.194, 0.049, 0x897548, 0x675137),
                    (Pheasant, _) => (-0.014, 0.192, -0.041, 0.047, 0.037, 0x965523, 0xb2815a),
                    (_, false) => (-0.403, 0.914, 0.161, 0.121, 0.152, 0x895735, 0x825337),
                    (_, true) => (0.356, 0.907, -0.058, 0.132, 0.108, 0x815137, 0x926239),
                };
            for d in [-1., 1.] {
                let family = if front { 13. } else { 10. };
                let hip = vec3(xh, yh, z * d);
                let hoofed = matches!(kind, Stag | Doe | Fawn | Ibex);
                let joint_height = if hoofed && !front { 0.625 } else { 0.536 };
                let knee = vec3(xh + offset, yh * joint_height, z * d * 1.04);
                let foot = vec3(xh, yh * 0.105, z * d * 1.08);
                let rig = [hip.x, hip.y, knee.x, knee.y];
                let mid = hip.lerp(knee, 0.47);
                let pastern =
                    foot.lerp(knee, 0.19) - X * if hoofed && !front { offset * 0.26 } else { 0. };
                let bird = matches!(kind, Pheasant);
                let web = matches!(kind, Tortoise);
                let cannon = if bird {
                    w * 0.177
                } else if web {
                    w * 0.84
                } else {
                    (w * 0.34).min(yh * 0.046)
                };
                let thick = if front { 0.82 } else { 0.91 };
                self.joint(family, rig);
                self.sweep(
                    &[
                        (hip + Y * w * 0.59, w * 0.44, w * 0.29, coat),
                        (hip, w, w * 0.64, coat),
                        (hip.lerp(mid, 0.46), w * 1.08, w * 0.62, coat),
                        (mid, w * thick, w * 0.54, coat),
                        (knee.lerp(mid, 0.48), w * 0.52, w * 0.4, coat),
                        (knee, cannon * 1.46, cannon * 1.22, lower),
                        (knee - Y * cannon, cannon * 0.64, cannon * 0.71, lower),
                    ],
                    12,
                    if web { SHELL } else { FUR },
                    None,
                );
                if web {
                    for i in 1..6 {
                        for j in 0..4 {
                            let u = (i as f32 - 0.26 * (j % 2) as f32) / 6.;
                            let a = (j as f32 - 1.5) * 0.56;
                            let q = hip.lerp(knee, u)
                                + vec3(a.sin() * w * 0.78, 0., a.cos() * w * d * 0.62);
                            self.bead(
                                q,
                                vec3(0.011, 0.009, 0.008),
                                if (i + j) % 2 == 0 { 0x9b8451 } else { 0x72633b },
                                SHELL,
                            );
                        }
                    }
                }
                self.joint(family + 1., rig);
                // Fold back to the hock. The long cannon then descends nearly
                // vertically to the pastern rather than forming a bow.
                let bend = if hoofed && !front {
                    -offset * 0.76
                } else if front {
                    -offset * 0.23
                } else {
                    -offset * 0.3
                };
                self.sweep(
                    &[
                        (knee + Y * cannon * 0.93, cannon * 0.72, cannon, lower),
                        (knee, cannon * 1.48, cannon * 1.22, lower),
                        (
                            knee.lerp(pastern, 0.41) + X * bend,
                            cannon * 1.19,
                            cannon * 1.01,
                            lower,
                        ),
                        (pastern, cannon * 0.84, cannon * 0.86, lower),
                        (foot, cannon * 1.13, cannon * 0.95, lower),
                        (foot - Y * cannon * 0.4, cannon * 0.78, cannon * 0.79, lower),
                    ],
                    10,
                    if bird {
                        HOOF
                    } else if web {
                        SHELL
                    } else {
                        FUR
                    },
                    None,
                );
                self.joint(family + 2., rig);
                let base = foot.with_y(0.);
                match kind {
                    Pheasant => {
                        for i in -1..=1 {
                            self.stroke(
                                foot,
                                base + vec3(0.072, 0.006, 0.033 * i as f32),
                                0.009,
                                0.0025,
                                lower,
                                HOOF,
                            );
                        }
                        self.stroke(
                            foot,
                            base + vec3(-0.038, 0.006, 0.),
                            0.008,
                            0.003,
                            lower,
                            HOOF,
                        );
                    }
                    Hare | Fox | Tortoise => {
                        let len = if matches!(kind, Hare) && !front {
                            0.09
                        } else if web {
                            0.057
                        } else {
                            0.042
                        };
                        let h = (foot.y * 0.74).max(0.016);
                        let width = if web { 0.047 } else { 0.023 };
                        let center = base + vec3(len * 0.27, h, 0.);
                        self.bead(center, vec3(len, h, width), lower, FUR);
                        for k in -1..=1 {
                            let toe = center + vec3(len * 0.77, -h * 0.27, k as f32 * width * 0.48);
                            self.bead(
                                toe,
                                vec3(0.017, h * 0.69, width * 0.41),
                                if web { 0x6a5736 } else { lower },
                                HOOF,
                            );
                            if web {
                                self.stroke(
                                    toe,
                                    toe + X * 0.031 - Y * 0.006,
                                    0.009,
                                    0.001,
                                    IVORY,
                                    HORN,
                                );
                            }
                        }
                    }
                    _ => {
                        let h = foot.y;
                        let ankle = base + vec3(0.003, h, 0.);
                        self.bead(ankle, vec3(h * 0.46, h * 0.49, h * 0.42), lower, FUR);
                        for split in [-1., 1.] {
                            let z = split * h * 0.19;
                            self.sweep(
                                &[
                                    (
                                        base + vec3(-0.19 * h, h * 0.89, z),
                                        0.24 * h,
                                        0.12 * h,
                                        lower,
                                    ),
                                    (base + vec3(0., h * 0.51, z), 0.46 * h, 0.20 * h, 0x503835),
                                    (base + vec3(0.26 * h, h * 0.23, z), 0.46 * h, 0.195 * h, INK),
                                    (
                                        base + vec3(0.34 * h, h * 0.04, z),
                                        0.39 * h,
                                        0.16 * h,
                                        0x312329,
                                    ),
                                ],
                                10,
                                HOOF,
                                None,
                            );
                        }
                    }
                }
            }
        }
    }
}

impl Animal {
    fn rack(&mut self, d: f32) {
        let p = |x, y, z| vec3(x, y, z * d);
        let bark = 0x513b28;
        let ochre = 0x86654b;
        let end = 0xd3bf97;
        let main = [
            (p(0.702, 1.55, 0.054), 0.036, 0.034, bark),
            (p(0.683, 1.64, 0.095), 0.028, 0.026, bark),
            (p(0.606, 1.75, 0.154), 0.025, 0.023, ochre),
            (p(0.51, 1.848, 0.201), 0.022, 0.021, ochre),
            (p(0.494, 1.956, 0.249), 0.018, 0.017, ochre),
            (p(0.545, 2.027, 0.27), 0.014, 0.013, ochre),
            (p(0.633, 2.088, 0.308), 0.009, 0.008, end),
            (p(0.677, 2.138, 0.305), 0.002, 0.002, end),
        ];
        self.sweep(&main, 12, HORN, None);
        self.bead(
            p(0.697, 1.621, 0.088),
            vec3(0.044, 0.028, 0.037),
            0x63472c,
            HORN,
        );
        for (start, mid, tip, width) in [
            (1, p(0.79, 1.704, 0.129), p(0.863, 1.765, 0.15), 0.021),
            (2, p(0.739, 1.85, 0.216), p(0.782, 1.945, 0.227), 0.019),
            (3, p(0.644, 1.92, 0.245), p(0.715, 2.012, 0.258), 0.016),
            (4, p(0.433, 2.052, 0.291), p(0.451, 2.127, 0.306), 0.014),
            (5, p(0.528, 2.098, 0.26), p(0.558, 2.174, 0.249), 0.012),
        ] {
            self.sweep(
                &[
                    (main[start].0, width, width, ochre),
                    (mid, width * 0.61, width * 0.65, ochre),
                    (tip, 0.0018, 0.0018, end),
                ],
                9,
                HORN,
                None,
            );
        }
    }
    fn ibex_horn(&mut self, d: f32) {
        let mut arc = Vec::new();
        let count = [36, 17, 10][self.tier];
        for k in 0..count {
            let t = k as f32 / (count - 1) as f32;
            let a = -0.14 + t * 2.35;
            let p = vec3(
                0.344 + 0.39 * a.cos(),
                1.626 + 0.414 * a.sin(),
                d * (0.061 + 0.232 * t),
            );
            let r = (0.066 - 0.063 * t) * if k % 2 == 0 { 1.08 } else { 0.96 };
            arc.push((p, r, r * 0.82, if k % 2 == 0 { 0xa18466 } else { 0x796148 }));
        }
        self.sweep(&arc, 12, HORN, None)
    }
    fn ungulate(&mut self, kind: Species) {
        use Species::*;
        let goat = matches!(kind, Ibex);
        let fawn = matches!(kind, Fawn);
        let (back, chest, flank) = if goat {
            (0x47362e, 0x806449, 0xa78460)
        } else if fawn {
            (0x863e20, 0xb16436, 0xb6733c)
        } else if matches!(kind, Doe) {
            (0x614432, 0x8e6041, 0xaa7950)
        } else {
            (0x452e25, 0x62422e, 0x9e6f46)
        };
        let spot = if fawn { SPOT } else { FUR };
        self.form(
            &[
                (-0.615, 0.922, 0.022, 0.026, IVORY),
                (-0.586, 0.916, 0.133, 0.123, 0xe4bf8a),
                (-0.52, 0.909, 0.187, 0.181, flank),
                (-0.411, 0.898, 0.221, 0.208, flank),
                (-0.283, 0.888, 0.211, 0.177, flank),
                (-0.14, 0.852, 0.224, 0.17, flank),
                (0.044, 0.848, 0.252, 0.189, flank),
                (0.198, 0.857, 0.265, 0.193, chest),
                (0.317, 0.887, 0.259, 0.191, chest),
                (0.425, 0.888, 0.242, 0.17, chest),
                (0.501, 0.892, 0.155, 0.137, chest),
                (0.53, 0.914, 0.073, 0.061, chest),
            ],
            spot,
            Some(0xeecca1),
        );
        self.sweep(
            &[
                (vec3(-0.49, 1.085, 0.), 0.017, 0.07, back),
                (vec3(-0.415, 1.115, 0.), 0.011, 0.05, back),
                (vec3(-0.27, 1.091, 0.), 0.017, 0.034, back),
                (vec3(-0.08, 1.076, 0.), 0.011, 0.028, back),
                (vec3(0.153, 1.103, 0.), 0.019, 0.043, back),
                (vec3(0.34, 1.132, 0.), 0.025, 0.06, back),
            ],
            10,
            FUR,
            None,
        );
        let rig = [0.338, 0.8, 0.682, 1.416];
        self.joint(1., rig);
        let mane = if goat {
            0.21
        } else if matches!(kind, Stag) {
            0.189
        } else {
            0.157
        };
        self.form(
            &[
                (0.321, 0.931, mane, 0.154, chest),
                (0.387, 1.006, mane * 1.15, 0.182, chest),
                (0.472, 1.092, mane * 1.03, 0.153, chest),
                (0.526, 1.203, mane * 0.87, 0.13, back),
                (0.603, 1.329, 0.122, 0.093, back),
                (0.68, 1.427, 0.113, 0.094, chest),
                (0.731, 1.493, 0.082, 0.071, chest),
            ],
            FUR,
            Some(0xe1b687),
        );
        // Guard hairs trace the front edge of the neck.
        if goat || matches!(kind, Stag) {
            for j in 0..10 {
                let s = j as f32 / 9.;
                self.stroke(
                    vec3(
                        0.502 + 0.191 * s,
                        1.015 + 0.314 * s,
                        0.013 * (j as f32 * 3.).sin(),
                    ),
                    vec3(0.578 + 0.12 * s, 0.842 + 0.389 * s, 0.),
                    0.064 - 0.023 * s,
                    0.004,
                    back,
                    FUR,
                );
            }
        }
        self.joint(2., rig);
        self.form(
            &[
                (0.595, 1.48, 0.051, 0.053, back),
                (0.646, 1.495, 0.102, 0.092, chest),
                (0.72, 1.497, 0.127, 0.114, chest),
                (0.781, 1.482, 0.121, 0.108, flank),
                (0.843, 1.458, 0.094, 0.087, chest),
                (0.92, 1.407, 0.072, 0.065, chest),
                (0.988, 1.376, 0.063, 0.061, 0xae754b),
                (1.022, 1.373, 0.043, 0.052, 0x663c27),
            ],
            FUR,
            Some(IVORY),
        );
        self.bead(vec3(1.02, 1.385, 0.), vec3(0.039, 0.033, 0.058), INK, WET);
        for d in [-1., 1.] {
            self.sweep(
                &[
                    (vec3(0.692, 1.504, 0.101 * d), 0.003, 0.003, back),
                    (vec3(0.760, 1.535, 0.106 * d), 0.015, 0.009, chest),
                    (vec3(0.793, 1.534, 0.101 * d), 0.011, 0.008, 0xd0b995),
                    (vec3(0.837, 1.500, 0.083 * d), 0.005, 0.003, back),
                ],
                10,
                FUR,
                None,
            );
            self.sweep(
                &[
                    (vec3(0.784, 1.501, 0.103 * d), 0.016, 0.008, 0x35261f),
                    (vec3(0.828, 1.472, 0.092 * d), 0.014, 0.006, 0x563124),
                    (vec3(0.878, 1.444, 0.076 * d), 0.004, 0.003, chest),
                ],
                10,
                FUR,
                None,
            );
            for j in 0..5 {
                let t = j as f32 / 4.;
                self.stroke(
                    vec3(0.979 + t * 0.023, 1.368 + t * 0.018, d * 0.052),
                    vec3(
                        0.927 + t * 0.095,
                        1.332 + t * 0.041,
                        d * (0.135 - 0.036 * t),
                    ),
                    0.0013,
                    0.00025,
                    0xbd9871,
                    PALE,
                );
            }
            self.eye(
                vec3(0.789, 1.51, 0.105 * d),
                d,
                0.022,
                if goat { 0xb8864b } else { 0x5d351e },
                if goat { 0.5 } else { 0.88 },
            );
            self.bead(
                vec3(1.042, 1.385, 0.031 * d),
                vec3(0.014, 0.012, 0.013),
                0x160e15,
                WET,
            );
            self.stroke(
                vec3(0.938, 1.356, 0.054 * d),
                vec3(1.017, 1.353, 0.052 * d),
                0.006,
                0.003,
                INK,
                PALE,
            );
            self.ears(
                vec3(0.677, 1.541, 0.075 * d),
                vec3(-0.118, 0.107, 0.163 * d),
                d,
                0.061,
                chest,
                0xf1baa3,
                back,
            );
            if matches!(kind, Stag) {
                self.rack(d);
            }
            if goat {
                self.ibex_horn(d);
            }
        }
        self.part = 6.;
        self.bead(
            vec3(0.931, 1.335, 0.),
            vec3(0.094, 0.03, 0.048),
            IVORY,
            PALE,
        );
        if goat {
            for k in -2..=2 {
                self.stroke(
                    vec3(0.92, 1.343, k as f32 * 0.015),
                    vec3(0.865, 1.101 + 0.03 * (k as f32).abs(), k as f32 * 0.009),
                    0.038,
                    0.001,
                    0x4f3b2a,
                    FUR,
                );
            }
        }
        self.joint(4., [-0.548, 1.01, 0.189, 0.]);
        self.form(
            &[
                (-0.545, 1.01, 0.04, 0.051, back),
                (-0.63, 0.972, 0.049, 0.065, back),
                (-0.685, 0.896, 0.035, 0.047, IVORY),
                (-0.688, 0.833, 0.006, 0.008, IVORY),
            ],
            FUR,
            Some(IVORY),
        );
        // Bind every limb before applying the allometric transformation.
        // Ibex have their own leg lengths and horn/body proportions.
        if !goat {
            self.legs(kind);
        }
        // Fawns have a relatively larger face and shorter torso.
        let scale = match kind {
            Doe => vec3(0.91, 0.9, 0.92),
            Fawn => vec3(0.57, 0.59, 0.61),
            Ibex => vec3(0.793, 0.735, 0.985),
            _ => Vec3::ONE,
        };
        for v in &mut self.mesh.vtx {
            let mut p = Vec3::from(v.p);
            if fawn && (v.mat == 2. || v.mat == 3. || v.mat == 6.) {
                let q = vec3(0.709, 1.48, 0.);
                p = q + (p - q) * 1.14;
            }
            v.p = (p * scale).into();
            v.n = (Vec3::from(v.n) / scale).normalize_or_zero().into();
            v.motion[0] *= scale.x;
            v.motion[1] *= scale.y;
            v.motion[2] *= scale.x;
            v.motion[3] *= scale.y;
        }
    }
}

impl Animal {
    fn fox(&mut self) {
        let red = 0xb05024;
        let rust = 0x763821;
        let white = 0xf4e1bf;
        self.form(
            &[
                (-0.363, 0.344, 0.034, 0.034, rust),
                (-0.32, 0.336, 0.091, 0.072, red),
                (-0.226, 0.325, 0.125, 0.106, red),
                (-0.117, 0.316, 0.11, 0.088, 0xbd5e26),
                (-0.012, 0.304, 0.113, 0.094, 0xce6931),
                (0.114, 0.298, 0.126, 0.105, 0xd67432),
                (0.224, 0.316, 0.142, 0.114, red),
                (0.303, 0.34, 0.109, 0.094, red),
                (0.34, 0.37, 0.051, 0.061, rust),
            ],
            FUR,
            Some(white),
        );
        self.joint(4., [-0.283, 0.352, 0.586, 0.]);
        self.form(
            &[
                (-0.296, 0.377, 0.027, 0.04, rust),
                (-0.415, 0.331, 0.081, 0.079, rust),
                (-0.519, 0.256, 0.089, 0.087, red),
                (-0.593, 0.21, 0.102, 0.091, 0xeb7824),
                (-0.659, 0.192, 0.108, 0.087, 0xb8491a),
                (-0.727, 0.198, 0.089, 0.077, 0xc65e2e),
                (-0.752, 0.206, 0.078, 0.071, white),
                (-0.81, 0.235, 0.051, 0.052, white),
                (-0.87, 0.273, 0.008, 0.012, white),
            ],
            FUR,
            None,
        );
        let rig = [0.198, 0.289, 0.361, 0.446];
        self.joint(1., rig);
        self.form(
            &[
                (0.174, 0.312, 0.105, 0.088, red),
                (0.262, 0.357, 0.149, 0.122, red),
                (0.313, 0.401, 0.126, 0.121, rust),
                (0.362, 0.455, 0.102, 0.095, red),
                (0.404, 0.476, 0.071, 0.067, red),
            ],
            FUR,
            Some(white),
        );
        for k in -3..=3 {
            let z = k as f32 * 0.019;
            self.stroke(
                vec3(0.389 - z.abs(), 0.394, z),
                vec3(0.289 - z.abs(), 0.211 + z.abs() * 0.52, z),
                0.046,
                0.002,
                white,
                PALE,
            )
        }
        self.part = 2.;
        self.form(
            &[
                (0.301, 0.484, 0.042, 0.048, rust),
                (0.34, 0.495, 0.079, 0.09, rust),
                (0.389, 0.495, 0.096, 0.104, red),
                (0.425, 0.487, 0.092, 0.099, 0xeb6521),
                (0.469, 0.48, 0.068, 0.076, 0xef7424),
                (0.499, 0.462, 0.05, 0.054, red),
                (0.544, 0.448, 0.041, 0.043, red),
                (0.597, 0.441, 0.024, 0.029, white),
            ],
            FUR,
            Some(white),
        );
        for d in [-1., 1.] {
            // Angular white cheeks, black tear stripe, whiskers and high ears.
            self.sweep(
                &[
                    (vec3(0.509, 0.444, 0.041 * d), 0.017, 0.017, white),
                    (vec3(0.415, 0.455, 0.078 * d), 0.033, 0.025, white),
                    (vec3(0.351, 0.465, 0.095 * d), 0.028, 0.024, white),
                    (vec3(0.301, 0.445, 0.12 * d), 0.001, 0.002, white),
                ],
                12,
                PALE,
                None,
            );
            self.bead(
                vec3(0.439, 0.517, 0.078 * d),
                vec3(0.034, 0.008, 0.012),
                0xc88752,
                PALE,
            );
            self.eye(vec3(0.45, 0.5, 0.083 * d), d, 0.016, 0xb57928, 1.48);
            self.stroke(
                vec3(0.462, 0.493, 0.083 * d),
                vec3(0.522, 0.451, 0.054 * d),
                0.011,
                0.001,
                0x411e1b,
                PALE,
            );
            self.stroke(
                vec3(0.538, 0.429, 0.033 * d),
                vec3(0.595, 0.426, 0.02 * d),
                0.004,
                0.003,
                INK,
                PALE,
            );
            for j in 0..3 {
                self.stroke(
                    vec3(0.55, 0.444 - j as f32 * 0.005, 0.032 * d),
                    vec3(0.495, 0.46 - j as f32 * 0.014, 0.11 * d),
                    0.0011,
                    0.0002,
                    white,
                    PALE,
                );
            }
            self.ears(
                vec3(0.378, 0.556, 0.058 * d),
                vec3(-0.042, 0.129, 0.044 * d),
                d,
                0.05,
                0x552d29,
                0xf5cbb3,
                INK,
            );
        }
        self.bead(vec3(0.592, 0.449, 0.), vec3(0.027, 0.021, 0.029), INK, WET);
        self.part = 6.;
        self.bead(
            vec3(0.517, 0.414, 0.),
            vec3(0.07, 0.018, 0.038),
            white,
            PALE,
        );
    }
    fn hare(&mut self) {
        let buff = 0x956a48;
        let chest = 0xba8152;
        self.form(
            &[
                (-0.233, 0.183, 0.032, 0.043, IVORY),
                (-0.187, 0.181, 0.102, 0.082, 0x765337),
                (-0.133, 0.176, 0.127, 0.108, buff),
                (-0.064, 0.173, 0.119, 0.099, buff),
                (0.01, 0.158, 0.093, 0.087, chest),
                (0.08, 0.163, 0.095, 0.075, chest),
                (0.138, 0.18, 0.067, 0.055, chest),
            ],
            FUR,
            Some(IVORY),
        );
        self.joint(4., [-0.202, 0.166, 0.082, 0.]);
        self.bead(
            vec3(-0.237, 0.165, 0.),
            vec3(0.049, 0.044, 0.043),
            IVORY,
            PALE,
        );
        self.joint(1., [0.054, 0.158, 0.124, 0.254]);
        self.form(
            &[
                (0.032, 0.173, 0.063, 0.063, buff),
                (0.084, 0.226, 0.079, 0.075, buff),
                (0.146, 0.271, 0.068, 0.066, chest),
            ],
            FUR,
            Some(IVORY),
        );
        self.part = 2.;
        self.form(
            &[
                (0.071, 0.277, 0.036, 0.046, buff),
                (0.115, 0.291, 0.076, 0.065, buff),
                (0.164, 0.293, 0.082, 0.073, 0xb27546),
                (0.219, 0.288, 0.06, 0.058, chest),
                (0.267, 0.273, 0.036, 0.038, chest),
                (0.282, 0.273, 0.022, 0.024, IVORY),
            ],
            FUR,
            Some(IVORY),
        );
        for d in [-1., 1.] {
            self.bead(
                vec3(0.187, 0.309, 0.059 * d),
                vec3(0.034, 0.026, 0.017),
                0x986b48,
                PALE,
            );
            self.eye(vec3(0.189, 0.31, 0.063 * d), d, 0.018, 0x6e3c1a, 1.);
            self.bead(
                vec3(0.251, 0.258, 0.022 * d),
                vec3(0.032, 0.024, 0.026),
                IVORY,
                PALE,
            );
            for k in -1..=1 {
                self.stroke(
                    vec3(0.255, 0.258, 0.041 * d),
                    vec3(0.216, 0.251 + k as f32 * 0.018, 0.128 * d),
                    0.0012,
                    0.0002,
                    IVORY,
                    PALE,
                );
            }
            self.ears(
                vec3(0.121, 0.346, 0.033 * d),
                vec3(-0.117, 0.204, 0.031 * d),
                d,
                0.039,
                0x9d6439,
                0xf8b496,
                0x473336,
            );
        }
        self.bead(
            vec3(0.282, 0.272, 0.),
            vec3(0.013, 0.011, 0.014),
            0x79493b,
            WET,
        );
    }
}

impl Animal {
    fn tortoise(&mut self) {
        self.bead(
            vec3(-0.024, 0.151, 0.),
            vec3(0.344, 0.1, 0.238),
            0x84613d,
            SHELL,
        );
        // Plate boundaries are the shared bisectors of the vertebral,
        // costal and marginal scutes. This keeps the dome sealed and gives
        // neighbouring plates a continuous seam around their curved rims.
        use glam::{vec2, Vec2};
        let mut seeds: Vec<Vec2> = vec![];
        for i in -2..=2 {
            seeds.push(vec2(i as f32 * 0.332, 0.021 * (i as f32 * 2.4).cos()));
        }
        for d in [-1., 1.] {
            for i in 0..4 {
                let u = (i as f32 - 1.5) * 0.362;
                seeds.push(vec2(u, d * (0.539 - 0.39 * u * u)));
            }
        }
        let rim = |a: f32| vec2(a.cos(), a.sin());
        for i in 0..24 {
            seeds.push(rim(TAU * (i as f32 + 0.37) / 24.) * 0.932);
        }
        let surface = |p: Vec2| {
            let r = p.length_squared();
            let h = (1. - 0.967 * r).max(0.001).sqrt();
            let q = vec3(-0.023 + 0.364 * p.x, 0.082 + 0.267 * h, 0.258 * p.y);
            let n = vec3(p.x * 0.71, h * 1.05, p.y).normalize_or_zero();
            (q, n)
        };
        // The bottom of the marginal row curls inward to the plastron.
        let edge = self.mesh.vtx.len() as u32;
        let sections = [96, 48, 24][self.tier];
        for i in 0..=sections {
            let r = rim(TAU * i as f32 / sections as f32);
            let (q, n) = surface(r);
            self.node(q, n, color(0x392618), SHELL);
            self.node(
                q - X * r.x * 0.042 - Z * r.y * 0.041 - Y * 0.045,
                (n - Y * 1.8).normalize(),
                color(0x755736),
                SHELL,
            );
            if i > 0 {
                let j = edge + 2 * i;
                self.mesh.quad(j - 2, j - 1, j + 1, j);
            }
        }
        for (tile, &site) in seeds.iter().enumerate() {
            let mut outline: Vec<_> = (0..sections)
                .map(|i| rim(TAU * i as f32 / sections as f32))
                .collect();
            for &other in &seeds {
                if site == other {
                    continue;
                }
                let mid = (site + other) * 0.5;
                let side = |p: Vec2| (p - mid).dot(other - site);
                let mut points = Vec::new();
                for k in 0..outline.len() {
                    let p = outline[k];
                    let q = outline[(k + 1) % outline.len()];
                    let (dp, dq) = (side(p), side(q));
                    if dp <= 0. {
                        points.push(p);
                    }
                    if (dp <= 0.) != (dq <= 0.) {
                        points.push(p.lerp(q, dp / (dp - dq)));
                    }
                }
                outline = points;
            }
            let mut rim = Vec::new();
            for k in 0..outline.len() {
                let p = outline[k];
                let q = outline[(k + 1) % outline.len()];
                let count = (p.distance(q) * [21., 8., 3.][self.tier]).ceil().max(1.) as usize;
                for j in 0..count {
                    rim.push(p.lerp(q, j as f32 / count as f32));
                }
            }
            let first = self.mesh.vtx.len() as u32;
            let w = rim.len() as u32;
            let honey = [0x867347, 0xb78b47, 0x926733, 0xaf8b52][tile % 4];
            let peak = if tile < 13 { 0.025 } else { 0.013 };
            let rings = [
                (1., 0., 0x221e17),
                (0.963, 0.14, 0x403622),
                (0.89, 0.38, 0x68533a),
                (0.8, 0.51, 0x42351f),
                (0.74, 0.58, 0x55422c),
                (0.58, 0.74, 0x392c20),
                (0.51, 0.78, 0x5e4c31),
                (0.44, 0.84, 0x54442f),
                (0.29, 0.94, honey),
                (0.18, 0.98, 0x80633b),
                (0.04, 1., honey),
            ];
            let step = [1, 3, 7][self.tier];
            for (j, &(scale, rise, c)) in rings.iter().step_by(step).enumerate() {
                for (k, &corner) in rim.iter().enumerate() {
                    let uv = site.lerp(corner, scale);
                    let (q, n) = surface(uv);
                    let delta = (corner - site).normalize_or_zero();
                    let ridged = (n + vec3(delta.x, 0., delta.y) * (scale * scale * 0.32))
                        .normalize_or_zero();
                    let star =
                        ((delta.x.atan2(delta.y) * 7. + tile as f32).cos() * 0.5 + 0.5).powi(7);
                    let dye = color(c).lerp(color(honey), star * 0.63 * rise);
                    // Rigid shell vertices have no animated bind points. Carry
                    // their own plate coordinates for growth rings instead.
                    self.joint(0., [delta.x * scale, delta.y * scale, scale, 1.]);
                    self.node(q + n * (peak * rise), ridged, dye, SHELL);
                    if j > 0 {
                        let l = first + w * j as u32;
                        let a = l + k as u32;
                        let b = l + (k as u32 + 1) % w;
                        self.mesh.quad(a - w, b - w, b, a);
                    }
                }
            }
            let (q, n) = surface(site);
            self.joint(0., [0., 0., 0., 1.]);
            let end = self.node(q + n * peak, n, color(honey), SHELL);
            for j in 0..w {
                self.mesh.tri(end, end - w + j, end - w + (j + 1) % w);
            }
        }
        self.joint(4., [-0.316, 0.115, 0.141, 0.]);
        self.stroke(
            vec3(-0.311, 0.115, 0.),
            vec3(-0.453, 0.063, 0.),
            0.027,
            0.002,
            0x83562f,
            SHELL,
        );
        self.joint(1., [0.236, 0.167, 0.373, 0.195]);
        self.form(
            &[
                (0.22, 0.151, 0.055, 0.055, 0x473f2d),
                (0.31, 0.164, 0.044, 0.051, 0x565134),
                (0.386, 0.198, 0.049, 0.04, 0x715e37),
            ],
            SHELL,
            Some(0xdeb964),
        );
        self.part = 2.;
        self.form(
            &[
                (0.332, 0.202, 0.035, 0.04, 0x585134),
                (0.377, 0.213, 0.064, 0.062, 0x6b623f),
                (0.436, 0.218, 0.059, 0.057, 0x8c7645),
                (0.475, 0.208, 0.044, 0.047, 0x8b774a),
                (0.501, 0.203, 0.019, 0.029, 0xaf945c),
            ],
            SHELL,
            Some(0xa08354),
        );
        for d in [-1., 1.] {
            self.eye(vec3(0.444, 0.23, 0.048 * d), d, 0.012, 0x995e26, 1.);
            self.stroke(
                vec3(0.427, 0.198, 0.055 * d),
                vec3(0.493, 0.192, 0.035 * d),
                0.004,
                0.002,
                INK,
                WET,
            );
            self.bead(vec3(0.489, 0.22, 0.022 * d), Vec3::splat(0.004), INK, WET);
            for k in 0..4 {
                let x = 0.369 + k as f32 * 0.016;
                self.bead(
                    vec3(x, 0.221 + 0.016 * (k as f32 * 3.).sin(), d * 0.06),
                    vec3(0.007, 0.009, 0.004),
                    0x9c874e,
                    HORN,
                );
            }
        }
    }
    fn pheasant(&mut self) {
        self.form(
            &[
                (-0.256, 0.231, 0.029, 0.042, 0x58301a),
                (-0.131, 0.233, 0.073, 0.085, 0xac622c),
                (0.008, 0.219, 0.106, 0.099, 0xc26822),
                (0.106, 0.227, 0.097, 0.082, 0xce6931),
                (0.171, 0.251, 0.047, 0.036, 0xb54e1c),
            ],
            PLUME,
            Some(0x773924),
        );
        self.joint(4., [-0.204, 0.253, 0.512, 0.]);
        for k in -4..=4 {
            if self.tier == 2 && k % 2 != 0 {
                continue;
            }
            let s = k as f32 * 0.25;
            let n = [38, 15, 7][self.tier];
            let len = 0.632 - 0.302 * s.abs();
            let arc: Vec<_> = (0..=n)
                .map(|j| {
                    let t = j as f32 / n as f32;
                    let ink = [0x674730, 0x9b723f, 0xb7975d, 0x382630][j % 4];
                    (
                        vec3(
                            -0.159 - t * len,
                            0.251 + 0.028 * t - 0.102 * t * t - 0.017 * s.abs(),
                            s * (0.043 + 0.033 * t),
                        ),
                        0.008,
                        0.023 * (1. - 0.81 * t * t),
                        ink,
                    )
                })
                .collect();
            self.sweep(&arc, 7, PLUME, None);
        }
        self.joint(5., [0.114, 0.265, 0.298, 0.]);
        for d in [-1., 1.] {
            for j in 0..9 {
                let f = j as f32 / 8.;
                self.sweep(
                    &[
                        (vec3(0.109, 0.255, 0.061 * d), 0.009, 0.008, 0xdc8d4e),
                        (
                            vec3(0.018, 0.188 + f * 0.109, (0.099 - 0.017 * f) * d),
                            0.022,
                            0.011,
                            0xc47131,
                        ),
                        (
                            vec3(-0.092, 0.189 + 0.112 * f, (0.105 - 0.051 * f) * d),
                            0.024,
                            0.012,
                            0xa15928,
                        ),
                        (
                            vec3(-0.199, 0.195 + 0.096 * f, (0.075 - 0.044 * f) * d),
                            0.016,
                            0.008,
                            0x844c31,
                        ),
                        (
                            vec3(-0.268 + 0.057 * f, 0.232 + 0.047 * f, 0.043 * d),
                            0.003,
                            0.003,
                            0xf7de9e,
                        ),
                    ],
                    8,
                    PLUME,
                    None,
                )
            }
        }
        // The overlapping rows of coverts have their own dark tips and
        // pale shaft. They travel with the wing rather than the rib cage.
        for d in [-1., 1.] {
            for row in (0..4).step_by([1, 2, 4][self.tier]) {
                if self.tier == 2 {
                    continue;
                }
                let f = row as f32 / 3.;
                for j in 0..8 {
                    let t = j as f32 / 7.;
                    let x = 0.092 - 0.026 * j as f32 - 0.014 * f;
                    let y = 0.213 + f * 0.081 + 0.011 * t;
                    let z = d * (0.089 + 0.018 * (PI * t).sin() - f * f * 0.038);
                    let p = vec3(x, y, z);
                    let shaft = vec3(
                        -0.056 - 0.017 * t,
                        -0.023 + 0.014 * t,
                        d * (0.006 - 0.014 * t),
                    );
                    let ink = [0x6a4834, 0xad6a36, 0x704433, 0xab8052][(j + row) % 4];
                    self.sweep(
                        &[
                            (p, 0.004, 0.002, 0x35271e),
                            (p + shaft * 0.40 + Z * (d * 0.009), 0.016, 0.006, ink),
                            (p + shaft * 0.72 + Z * (d * 0.011), 0.015, 0.006, ink),
                            (p + shaft * 0.92 + Z * (d * 0.013), 0.010, 0.005, 0x34241e),
                            (p + shaft + Z * (d * 0.014), 0.003, 0.001, 0xdab579),
                        ],
                        9,
                        PLUME,
                        None,
                    );
                    self.stroke(
                        p + Z * d * 0.009,
                        p + shaft * 0.92 + Z * d * 0.018,
                        0.0015,
                        0.0004,
                        0xca9a64,
                        PLUME,
                    );
                }
            }
        }
        self.joint(1., [0.069, 0.224, 0.158, 0.394]);
        self.form(
            &[
                (0.062, 0.234, 0.081, 0.074, 0x9d4828),
                (0.118, 0.287, 0.072, 0.069, 0x8c3922),
                (0.135, 0.326, 0.061, 0.06, 0xc25526),
                (0.146, 0.334, 0.057, 0.059, 0xfff4cc),
                (0.152, 0.353, 0.052, 0.057, IVORY),
                (0.157, 0.359, 0.052, 0.053, 0x0e4742),
                (0.172, 0.412, 0.042, 0.047, 0x124552),
            ],
            SILK,
            None,
        );
        self.part = 2.;
        self.bead(
            vec3(0.193, 0.416, 0.),
            vec3(0.069, 0.059, 0.055),
            0x113e39,
            SILK,
        );
        self.form(
            &[
                (0.232, 0.41, 0.021, 0.03, 0xe5b259),
                (0.274, 0.41, 0.018, 0.023, IVORY),
                (0.309, 0.401, 0.002, 0.001, 0x9d7539),
            ],
            HOOF,
            None,
        );
        for d in [-1., 1.] {
            self.sweep(
                &[
                    (vec3(0.178, 0.439, 0.032 * d), 0.018, 0.015, 0x175536),
                    (vec3(0.136, 0.473, 0.044 * d), 0.01, 0.012, 0x124151),
                    (vec3(0.092, 0.485, 0.061 * d), 0.001, 0.002, 0x1b2736),
                ],
                8,
                SILK,
                None,
            );
            self.bead(
                vec3(0.196, 0.409, 0.049 * d),
                vec3(0.039, 0.033, 0.012),
                0x9c1f12,
                PALE,
            );
            self.bead(
                vec3(0.215, 0.392, 0.054 * d),
                vec3(0.021, 0.026, 0.006),
                0xab1412,
                PALE,
            );
            self.eye(vec3(0.21, 0.423, 0.058 * d), d, 0.009, 0xf9c438, 1.);
        }
    }
}
pub(super) fn build(kind: Species, tier: usize) -> Mesh {
    use Species::*;
    let mut a = Animal {
        tier,
        ..Animal::default()
    };
    match kind {
        Stag | Doe | Fawn | Ibex => a.ungulate(kind),
        Fox => a.fox(),
        Hare => a.hare(),
        Pheasant => a.pheasant(),
        Tortoise => a.tortoise(),
    }
    if !matches!(kind, Stag | Doe | Fawn) {
        a.legs(kind);
    }
    let (rx, rz, x) = match kind {
        Stag => (0.862, 0.422, 0.028),
        Doe => (0.791, 0.383, 0.032),
        Fawn => (0.531, 0.231, 0.016),
        Fox => (0.581, 0.253, -0.067),
        Hare => (0.341, 0.172, 0.),
        Ibex => (0.751, 0.383, 0.),
        Pheasant => (0.329, 0.181, -0.062),
        Tortoise => (0.452, 0.323, 0.),
    };
    a.blend_skin(kind);
    a.guard_hairs(kind);
    a.shadow(rx, rz, x);
    a.mesh
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn land_levels_reduce_cost_without_losing_joints_or_shadow_split() {
        for kind in super::super::KINDS {
            let mut prior = usize::MAX;
            for tier in 0..3 {
                let mesh = build(kind, tier);
                let split = mesh
                    .idx
                    .iter()
                    .position(|&i| mesh.vtx[i as usize].mat == 9.)
                    .unwrap();
                eprintln!(
                    "Land {kind:?} tier {tier} body {} shade {} triangles",
                    split / 3,
                    (mesh.idx.len() - split) / 3
                );
                assert!(split > 0 && split < prior, "{kind:?} tier {tier}");
                assert_eq!(split % 3, 0);
                prior = split;
                assert!(mesh.idx[split..]
                    .iter()
                    .all(|&i| mesh.vtx[i as usize].mat == 9.));
                for j in [0., 1., 2., 4., 7., 10., 11., 12.] {
                    assert!(
                        mesh.vtx.iter().any(|v| v.mat == j),
                        "{kind:?} lost {j} at {tier}"
                    );
                }
                for v in &mesh.vtx {
                    assert!(Vec3::from(v.n).is_normalized() && Vec3::from(v.p).is_finite());
                }
            }
        }
    }
    #[test]
    fn land_residents_have_valid_meshes_and_named_bind_groups() {
        use Species::*;
        for k in [Stag, Doe, Fawn, Fox, Hare, Ibex, Tortoise, Pheasant] {
            let m = build(k, 0);
            assert!(
                m.vtx.len() < 65_536 && m.vtx.len() > 5_000,
                "{k:?} mesh has {} vertices",
                m.vtx.len()
            );
            assert!(m.vtx.iter().filter(|v| v.mat == 9.).count() > 200);
            assert!(m.vtx.iter().any(|v| v.mat == 7.));
            assert!(m.idx.len() % 3 == 0 && m.idx.iter().all(|&i| (i as usize) < m.vtx.len()));
            for v in &m.vtx {
                assert!(Vec3::from(v.p).is_finite() && Vec3::from(v.n).is_normalized());
                assert!(v.motion.iter().all(|n| n.is_finite()));
            }
            if matches!(k, Stag | Doe | Fawn | Ibex) {
                let back = m
                    .vtx
                    .iter()
                    .filter(|v| v.mat == 0.)
                    .map(|v| v.p[1])
                    .fold(0., f32::max);
                let hip = m.vtx.iter().find(|v| v.mat == 10.).unwrap().motion[1];
                assert!(
                    (0.72..0.9).contains(&(hip / back)),
                    "{k:?} has an unmatched hip and torso"
                );
            }
            for joint in [0., 1., 2., 4., 9., 10., 11., 12.] {
                assert!(m.vtx.iter().any(|v| v.mat == joint));
            }
        }
    }
}
