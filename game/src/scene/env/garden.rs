//! Moonveil's cove uses one continuous, indexed garden for every view.
use super::*;
use crate::scene::Reef;
use std::ops::Range;
use Form::*;

mod opal;

const PLATE: f32 = 4.;
const FAN: f32 = 5.;
const POLYP: f32 = 14.;
const VASE: f32 = 15.;
const BRAIN: f32 = 16.;

#[derive(Clone, Copy)]
pub(crate) enum Form {
    Antler,
    Lace,
    Rose,
    Torch,
    Chimney,
    Chalice,
    Table,
    Plume,
    Dome,
}

#[derive(Clone, Copy)]
struct Colony {
    root: Vec3,
    size: f32,
    phase: f32,
    pigment: [f32; 3],
    tip: [f32; 3],
}
fn radial(a: f32) -> Vec3 {
    Vec3::new(a.cos(), 0., a.sin())
}

impl Colony {
    fn shade(self, light: f32, edge: f32) -> [f32; 3] {
        mix3(mul3(self.pigment, light), self.tip, edge)
    }

    // Plate normals come from the actual folds. Flatten the growth axis and
    // grow upward corallites for Acropora, scroll it up for Montipora.
    fn plate(self, mb: &mut Mb, rng: &mut Rng, table: bool) {
        let (s, p) = (self.size, self.root);
        let h = if table { 1.54 } else { 0.68 };
        tube(
            mb,
            &[
                p - Vec3::Y * 0.18,
                p + Vec3::Y * s * h * 0.4,
                p + Vec3::Y * s * h,
            ],
            &[s * 0.42, s * 0.29, s * 0.14],
            12,
            &|t| self.shade(0.08 + 0.2 * t, 0.),
            PLATE,
            &|_| [0.; 4],
            true,
        );
        let count = match (table, self.size < 0.92) {
            (true, true) => 3,
            (true, false) => 4,
            (false, true) => 6,
            (false, false) => 9,
        };
        for i in 0..count {
            let k = i as f32 / (count - 1) as f32;
            let phase = self.phase + 2.4 * i as f32;
            let out = radial(phase);
            let lift = if table {
                0.44 + 1.10 * k
            } else {
                0.12 + 0.56 * k
            };
            let tilt = if table {
                rng.range(-0.29, 0.24)
            } else {
                rng.range(0.16, 0.71) * (1. - k)
            };
            let q = Quat::from_axis_angle(out.cross(Vec3::Y), tilt) * Quat::from_rotation_x(0.12);
            let base = p + s * (out * if table { 0.38 } else { 0.16 } * (1. - k) + Vec3::Y * lift);
            let r = s * if table {
                rng.range(0.74, 1.12) * (1.08 - k * 0.32)
            } else {
                rng.range(0.79, 1.14) * (1. - k * 0.45)
            };
            let point = |a: f32, t: f32| {
                let cleft = (0.5 + 0.5 * (a * 3. + phase).cos()).powi(14);
                let lobe =
                    (a * 5. + phase).sin() * 0.114 + (a * 9. - phase).sin() * 0.062 - 0.16 * cleft;
                let radius = t
                    * (1.
                        + lobe
                        + 0.039 * (17. * a + phase).sin()
                        + 0.013 * (29. * a - 3. * phase).sin());
                let rib = 0.013 * (a * 27. + 0.4 * t).cos();
                let y = t
                    * (0.44 + 0.23 * t + t * (lobe * 1.2 + 0.042 * (14. * a + 3. * t).sin() + rib));
                base + q * (radial(a) * radius + Vec3::Y * y * if table { 0.21 } else { 1. }) * r
            };
            let n: u32 = if r < 0.58 {
                48
            } else if table {
                76
            } else {
                68
            };
            let start = mb.verts.len() as u32;
            for j in 0..=6 {
                let t = if j == 6 { 1. } else { 0.003 + 0.19 * j as f32 };
                for a in 0..n {
                    let theta = TAU * a as f32 / n as f32;
                    let normal = (point(theta + 0.01, t) - point(theta - 0.01, t))
                        .cross(point(theta, t + 0.004) - point(theta, t - 0.004))
                        .normalize();
                    let tone = (0.16 + 0.84 * t.sqrt())
                        * (0.87 + 0.13 * (t * 18. + 0.9 * (theta * 5.).cos()).cos());
                    let edge = smoothstep(0.90, 1., t);
                    mb.v(
                        point(theta, t),
                        normal,
                        self.shade(tone, 0.67 * edge),
                        PLATE,
                        [0., phase, 0., edge],
                    );
                    if j > 0 {
                        let l = start + (j - 1) * n + a;
                        let next = start + (j - 1) * n + (a + 1) % n;
                        mb.quad(l, next, next + n, l + n);
                    }
                }
            }
            if table {
                for j in 0..59 {
                    let a = phase + j as f32 * 2.4;
                    let root = point(a, rng.range(0.53, 0.99));
                    let bud = (Vec3::Y + radial(a) * 0.48) * s * rng.range(0.062, 0.158);
                    tube(
                        mb,
                        &[root - bud * 0.16, root + bud],
                        &[s * 0.046, s * 0.022],
                        4,
                        &|t| self.shade(0.73, t * 0.82),
                        FAN,
                        &|t| [0., phase, 0., t],
                        true,
                    );
                }
            }
        }
    }

    // Branching staghorn skeleton with tapered terminal buds.
    fn fork(self, mb: &mut Mb, rng: &mut Rng, p: Vec3, d: Vec3, len: f32, depth: u32) {
        let bend = radial(rng.range(0., TAU)) * 0.19;
        let end = p + (d + bend).normalize() * len;
        let mid = p + (d + bend * 0.48).normalize() * len * 0.5;
        let r = self.size * (0.027 + 0.019 * depth as f32);
        let tip = |t: f32| if depth == 0 { t * t } else { 0. };
        tube(
            mb,
            &[p, mid, end],
            &[r * 1.24, r, r * 0.72],
            8,
            &|t| self.shade((1.1 - 0.16 * depth as f32) + t * 0.13, tip(t) * 0.95),
            FAN,
            &|t| [0., self.phase, 0.65, tip(t)],
            depth == 0,
        );
        if depth == 0 {
            // Tiny terminal buds each have their own tapered stalk.
            let side = d.any_orthonormal_vector();
            for sign in [-1., 1.] {
                let bud = end + (side * sign * 1.42 + d * 1.9) * r;
                tube(
                    mb,
                    &[end - d * r, bud, bud + d * r],
                    &[r * 0.53, r * 0.69, r * 0.28],
                    5,
                    &|t| self.shade(0.75 + t * 0.67, t),
                    FAN,
                    &|t| [0., self.phase, 0.65, t],
                    true,
                );
            }
            return;
        }
        for j in 0..(2 + (depth >= 2) as i32) {
            let spread = radial(j as f32 * 2.21 + rng.sym() * 0.9 + self.phase + depth as f32)
                * rng.range(0.55, 1.19)
                + Vec3::Y * 0.32;
            let next = (d + bend * 0.6 + spread).normalize();
            let distance = len * rng.range(0.63, 0.84);
            self.fork(mb, rng, end, next, distance, depth - 1);
        }
    }

    fn branches(self, mb: &mut Mb, rng: &mut Rng) {
        for i in 0..if self.size < 0.92 { 4 } else { 6 } {
            let d =
                (Vec3::Y + radial(self.phase + i as f32 * 2.4) * rng.range(0., 1.29)).normalize();
            let len = self.size * rng.range(0.77, 1.06) * 0.82;
            self.fork(mb, rng, self.root, d, len, 3)
        }
    }

    // A plume grows from one flexible whip. Paired pinnules follow its
    // curvature and catch the light at alternating angles.
    fn plumes(self, mb: &mut Mb, rng: &mut Rng) {
        let s = self.size;
        for j in 0..if s < 0.92 { 4 } else { 6 } {
            let out = radial(self.phase + j as f32 * 2.4);
            let h = rng.range(1.3, 2.9) * s;
            let side = radial(self.phase.cos() * 0.65 + 0.42 * j as f32);
            let path = |t: f32| {
                self.root
                    + h * (Vec3::Y * t + out * (0.47 * t - 0.17 * t * t) + Vec3::X * 0.12 * t * t)
            };
            let sway = |t: f32| [0.18 * t, self.phase, 0.73, t.powi(8)];
            let points: [Vec3; 13] = std::array::from_fn(|i| path(i as f32 / 12.));
            let radii: [f32; 13] = std::array::from_fn(|i| s * (0.06 - i as f32 * 0.0037));
            tube(
                mb,
                &points,
                &radii,
                6,
                &|t| self.shade(0.22 + t * 0.79, t.powi(8)),
                FAN,
                &sway,
                true,
            );
            for i in 2..19 {
                for sign in [-1., 1.] {
                    let t = (i as f32 + 0.15 * sign) / 19.;
                    let p = path(t);
                    let turn = self.phase + sign * 0.34 + 11. * t;
                    let v = (side * sign + Vec3::Y * (0.21 + t))
                        * h
                        * (0.037 + 0.15 * (PI * t).sin())
                        * rng.range(0.68, 1.07);
                    let alt = side.cross(Vec3::Y);
                    let point = |u: f32| {
                        p + u * v
                            + Vec3::Y * h * u * u * 0.041
                            + u * h * alt * (0.053 * (turn + u * 1.85).sin())
                    };
                    let tips = mul3(self.tip, 0.57 + 0.34 * (t * 12. + self.phase).sin().abs());
                    tube(
                        mb,
                        &[
                            p,
                            point(0.19),
                            point(0.46),
                            point(0.72),
                            point(0.88),
                            point(1.),
                        ],
                        &[
                            s * 0.013,
                            s * 0.024,
                            s * 0.025,
                            s * 0.016,
                            s * 0.021,
                            s * 0.005,
                        ],
                        6,
                        &|u| mix3(mul3(self.pigment, 0.32 + 0.47 * t), tips, u.powi(4) * 0.76),
                        POLYP,
                        &|u| [sway(t)[0] + 0.045 * u * u, self.phase, 0.73, u.powi(4)],
                        true,
                    );
                }
            }
        }
    }

    // Hollow calices with a rolled rim, radial ribs and recessed throat.
    // The same growth surface carries the tentacle crown in Moonveil.
    fn polyps(self, mb: &mut Mb, rng: &mut Rng, form: Form) {
        let s = self.size;
        let (count, width, height, flare) = match form {
            Torch => (if s < 0.95 { 5 } else { 7 }, 0.23, 1.42, 1.03),
            Chalice => (5, 0.36, 1.68, 1.42),
            _ => (if s < 0.92 { 7 } else { 11 }, 0.178, 2.16, 0.85),
        };
        for j in 0..count {
            let angle = self.phase + j as f32 * 2.4;
            let k = (j as f32 / count as f32).sqrt();
            let out = radial(angle);
            let h = s * height * (1. - k * 0.46) * rng.range(0.79, 1.24);
            let r = s * width * rng.range(0.8, 1.21);
            let foot = self.root + out * s * 0.28 * k;
            let tilt = Quat::from_axis_angle(Vec3::Y.cross(out), k * rng.range(0.3, 0.66))
                * Quat::from_rotation_x(0.16);
            let pos = |a: f32, v: f32, d: f32| {
                let ribs = (5. * a + angle + 0.67 * v).sin();
                let corrugation = (3. * a + angle * 0.6).sin();
                let groove = 0.037 * (13. * a + angle + 0.61 * v).sin()
                    + 0.017 * (23. * a - angle - v * 2.).cos();
                let ring =
                    radial(a) * r * d * (1. + 0.097 * ribs + 0.044 * corrugation + groove * v);
                let irregularity = r * v * v * (0.12 * ribs + 0.22 * corrugation);
                foot + tilt * (ring + Vec3::Y * (h * v + irregularity) + out * s * 0.13 * k * v * v)
            };
            let profile = [
                (-0.13, 0.58, 0.084, 0.),
                (0.24, 0.68, 0.24, 0.),
                (0.58, 0.81, 0.49, 0.),
                (0.84, 0.91 * flare, 0.78, 0.08),
                (0.96, 1.09 * flare, 1., 0.27),
                (1., 1.04 * flare, 1., 1.),
                (0.99, 0.86 * flare, 0.72, 0.46),
                (0.91, 0.73 * flare, 0.18, 0.04),
                (0.63, 0.42, 0.018, 0.),
                (0.54, 0.01, 0.006, 0.),
            ];
            let n = if matches!(form, Chalice) { 57 } else { 36 };
            let first = mb.verts.len() as u32;
            for (i, &(v, d, tone, edge)) in profile.iter().enumerate() {
                let prev = profile[i.saturating_sub(1)];
                let next = profile[(i + 1).min(profile.len() - 1)];
                for a in 0..n {
                    let theta = TAU * a as f32 / n as f32;
                    let tangent = pos(theta + 0.01, v, d) - pos(theta - 0.01, v, d);
                    let normal = (pos(theta, next.0, next.1) - pos(theta, prev.0, prev.1))
                        .cross(tangent)
                        .normalize();
                    mb.v(
                        pos(theta, v, d),
                        normal,
                        self.shade(tone, 0.73 * edge),
                        VASE,
                        [0., angle, 0., edge],
                    );
                    if i != 0 {
                        let l = first + (i as u32 - 1) * n + a;
                        let r = first + (i as u32 - 1) * n + (a + 1) % n;
                        mb.quad(l, l + n, r + n, r);
                    }
                }
            }
            if matches!(form, Torch) {
                let arms = if s < 0.95 { 23 } else { 36 };
                for i in 0..arms {
                    let a = angle + TAU * i as f32 / arms as f32;
                    let p = pos(a, 0.97, 0.94);
                    let limb = tilt
                        * (Vec3::Y * rng.range(0.72, 1.52) + radial(a) * rng.range(0.79, 1.34))
                        * r;
                    let curl = tilt * (radial(a + 0.55) * r * 0.48 - Vec3::Y * r * 0.33);
                    let path = |t: f32| p + limb * t + curl * t * t;
                    tube(
                        mb,
                        &[path(0.), path(0.37), path(0.73), path(0.91), path(1.)],
                        &[r * 0.086, r * 0.098, r * 0.081, r * 0.145, r * 0.094],
                        5,
                        &|t| self.shade(0.63 + 0.54 * t, smoothstep(0.55, 1., t)),
                        POLYP,
                        &|t| {
                            [
                                0.38 * t * t * s,
                                angle + a * 0.72,
                                1.22,
                                smoothstep(0.54, 0.91, t),
                            ]
                        },
                        true,
                    )
                }
            }
        }
    }

    // Broad, encrusting foot where a colony meets the sand. Follow the
    // local sediment slope instead of cutting the attachment off flat.
    fn holdfast(self, mb: &mut Mb, wide: bool) {
        let up = floor_normal(self.root.x, self.root.z);
        let base = self.root + Vec3::Y * 0.069;
        let width = self.size * if wide { 0.64 } else { 0.45 };
        let start = mb.verts.len() as u32;
        let n = 28;
        for (i, (r, y)) in [(1., -0.12), (0.84, 0.11), (0.54, 0.2), (0.04, 0.29)]
            .into_iter()
            .enumerate()
        {
            for j in 0..n {
                let a = j as f32 * TAU / n as f32;
                let out = radial(a);
                let fold =
                    0.77 + 0.18 * (3. * a + self.phase).cos() + 0.16 * (5. * a - self.phase).sin();
                let dir = out - Vec3::Y * (out.dot(up) / up.y);
                let p = base + (dir * r + Vec3::Y * y) * fold * width;
                let normal = (out * (r * r) + up * (1. - r * r)).normalize();
                mb.v(
                    p,
                    normal,
                    self.shade(0.025 + i as f32 * 0.073 * fold, 0.),
                    BRAIN,
                    [0., self.phase, 0., 0.],
                );
                if i > 0 {
                    let l = start + (i as u32 - 1) * n + j;
                    let r = start + (i as u32 - 1) * n + (j + 1) % n;
                    mb.quad(l, l + n, r + n, r);
                }
            }
        }
    }

    // The brain coral mesh follows winding valleys, so the darker grooves
    // stay sharp under the changing light even at a low triangle count.
    fn mound(self, mb: &mut Mb, rng: &mut Rng) {
        for j in 0..if self.size < 0.86 { 2 } else { 3 } {
            let (radius, offset) = if j == 0 {
                (1., Vec3::ZERO)
            } else {
                (
                    rng.range(0.31, 0.58),
                    radial(self.phase + j as f32 * 2.3) * 0.86,
                )
            };
            let center = self.root + self.size * (offset + Vec3::Y * 0.16);
            let phase = rng.range(0., TAU);
            let (rings, n) = if j == 0 { (29, 88) } else { (16, 48) };
            let point = |x: f32, y: f32| {
                let theta = x * TAU / n as f32;
                let bend = (theta * 3. + phase).cos();
                let wave = 0.44 * (theta * 5. + phase).sin() + 0.65 * bend;
                let t = y / rings as f32;
                let lat = lerp(-0.58, PI * 0.5 - 0.003, t) + 0.14 * wave * (PI * t).sin();
                let a = theta + 0.18 * (lat * 6. + phase + 0.58 * wave).sin();
                let d = radial(a) * lat.cos() + Vec3::Y * lat.sin();
                let trail = (3. * theta + lat * 7.3 + 1.6 * wave).sin();
                let seam = (x * PI * 0.5 + 2.1 * trail + 0.69 * (lat * 7. + phase).sin())
                    .sin()
                    .abs();
                let ridge = lerp(
                    0.24 + 0.76 * seam + 0.21 * bend,
                    0.65,
                    smoothstep(0.84, 1., t),
                );
                let p = center
                    + d * Vec3::new(1., 0.74, 0.89) * radius * self.size * (0.97 + 0.072 * ridge);
                (p, ridge)
            };
            let start = mb.verts.len() as u32;
            for i in 0..=rings {
                for b in 0..n {
                    let (x, y) = (b as f32, i as f32);
                    let (p, ridge) = point(x, y);
                    let normal = if i == rings {
                        Vec3::Y
                    } else {
                        (point(x, y + 0.05).0 - point(x, y - 0.05).0)
                            .cross(point(x + 0.1, y).0 - point(x - 0.1, y).0)
                            .normalize()
                    };
                    let color = self.shade(0.12 + 0.81 * ridge, 0.19 * ridge);
                    mb.v(p, normal, color, BRAIN, [0., phase, 0., ridge * 0.44]);
                    if i > 0 {
                        let l = start + (i - 1) * n + b;
                        let r = start + (i - 1) * n + (b + 1) % n;
                        mb.quad(l, l + n, r + n, r);
                    }
                }
            }
        }
    }

    // An anastomosing fan. Primary rays fork from one holdfast, cross veins
    // bridge adjacent rays at alternating distances, leaving actual openings.
    fn lattice(self, mb: &mut Mb, rng: &mut Rng) {
        let side = radial(self.phase.sin() * 0.39);
        let front = side.cross(Vec3::Y);
        let s = self.size;
        let a = self.phase;
        let r = self.root;
        let envelope = |u: f32, t: f32| {
            let theta =
                u * 1.19 + 0.051 * (u * 8. + a).sin() + 0.032 * t * (13. * u + a + 6. * t).sin();
            let lobe = 0.92
                + 0.1 * (u * 6. + a).sin()
                + 0.048 * (17. * u + a).sin()
                + 0.015 * (u * 48.).cos();
            let radius = t * (1.95 + 0.44 * t) * lobe;
            let crown = u.abs().powi(2) * t * t * 0.21;
            let depth = t * (0.18 * (u * 6.9 + a + t).sin() + 0.038 * (u * 17. - a + 4. * t).sin())
                - 0.16 * t * t;
            r + s
                * (Vec3::Y * (0.11 + 0.35 * t + radius * theta.cos() - crown)
                    + side * (0.13 * t * t + radius * theta.sin() * 0.89)
                    + front * depth)
        };
        let sway = |p: Vec3, tip: f32| [0.059 * (p.y - r.y).max(0.), a, 0.65, tip];
        tube(
            mb,
            &[
                r - Vec3::Y * 0.15,
                r + Vec3::Y * s * 0.12,
                envelope(0., 0.08),
            ],
            &[s * 0.14, s * 0.117, s * 0.064],
            10,
            &|t| self.shade(0.19 + 0.37 * t, 0.),
            FAN,
            &|_| [0.; 4],
            true,
        );
        let rays = if s < 0.8 { 21 } else { 31 };
        let bands = if s < 0.8 { 15 } else { 21 };
        let mut previous = vec![Vec3::ZERO; bands + 1];
        for k in 0..rays {
            let u = 2. * k as f32 / (rays - 1) as f32 - 1.;
            let major = k % 5 == 0;
            let mut path = Vec::new();
            let mut radii = Vec::new();
            for j in 0..=bands {
                let t = (j as f32
                    + if j == 0 || j == bands {
                        0.
                    } else {
                        rng.sym() * 0.28
                    })
                    / bands as f32;
                let delta = if j == 0 {
                    0.
                } else {
                    rng.sym() * 0.46 / rays as f32
                };
                let p = envelope(u + delta, t);
                let w = if major { 0.033 } else { 0.017 };
                path.push(p);
                radii.push(s * ((1. - t) * w + 0.0075));
            }
            tube(
                mb,
                &path,
                &radii,
                6,
                &|t| self.shade(0.42 + 0.54 * t, 0.52 * smoothstep(0.73, 1., t)),
                FAN,
                &|t| {
                    sway(
                        path[(t * (path.len() - 1) as f32).round() as usize],
                        smoothstep(0.68, 1., t),
                    )
                },
                true,
            );
            if k > 0 {
                for j in 4..=bands {
                    if (k + j) % 2 == 0 && j < bands || rng.chance(0.09) {
                        continue;
                    }
                    let t = j as f32 / bands as f32;
                    let p = path[j];
                    let q = previous[j];
                    let mid = p.lerp(q, 0.48) + Vec3::Y * (s * 0.031 * (k as f32 + j as f32).sin());
                    tube(
                        mb,
                        &[p, mid, q],
                        &[s * 0.014, s * 0.009, s * 0.014],
                        4,
                        &|_| self.shade(0.49 + t * 0.46, t.powi(4) * 0.64),
                        FAN,
                        &|f| sway(p.lerp(q, f), t.powi(4)),
                        false,
                    );
                }
            }
            previous = path;
        }
    }
    // Small patches of exposed skeleton, newly settled buds and living
    // extensions occupy separate levels of the same colony.
    fn recruits(self, mb: &mut Mb, rng: &mut Rng) {
        let s = self.size;
        for i in 0..13 {
            let a = self.phase + 2.4 * i as f32;
            let dir = radial(a);
            let q = self.root + dir * rng.range(0.29, 0.69) * s;
            let up = Vec3::Y + dir * 0.61;
            let h = s * rng.range(0.20, 0.62);
            let stem = q + up * h;
            let dead = i % 7 == 3;
            let tint = if dead { hex(0xb49974) } else { self.pigment };
            let tip = if dead { hex(0xded0ad) } else { self.tip };
            tube(
                mb,
                &[
                    q - Vec3::Y * 0.23,
                    q.lerp(stem, 0.3),
                    stem,
                    stem + up * s * 0.038,
                ],
                &[s * 0.091, s * 0.072, s * 0.041, s * 0.025],
                7,
                &|t| mix3(mul3(tint, 0.39 + 0.62 * t), tip, t.powi(5) * 0.89),
                FAN,
                &|t| [0., 0., 0., if dead { 0. } else { t * t }],
                true,
            );
            for sign in [-1., 1.] {
                let from = q.lerp(stem, 0.72);
                let to = from + (up + dir.cross(Vec3::Y) * sign) * s * 0.093;
                tube(
                    mb,
                    &[from, to, to + Vec3::Y * s * 0.058],
                    &[0.034 * s, 0.033 * s, 0.022 * s],
                    5,
                    &|t| mix3(tint, tip, t * 0.75),
                    FAN,
                    &|t| [0., 0., 0., if dead { 0. } else { t * t }],
                    true,
                );
            }
        }
    }

    fn grow(self, mb: &mut Mb, rng: &mut Rng, form: Form) {
        if !matches!(form, Dome) {
            self.holdfast(mb, !matches!(form, Antler | Lace | Plume));
        }
        match form {
            Antler => {
                self.branches(mb, rng);
                self.recruits(mb, rng);
            }
            Lace => self.lattice(mb, rng),
            Table | Rose => self.plate(mb, rng, matches!(form, Table)),
            Torch | Chimney | Chalice => self.polyps(mb, rng, form),
            Plume => self.plumes(mb, rng),
            Dome => self.mound(mb, rng),
        }
    }
}

/// Build individual specimens from the same geometry, flex weights and
/// colours used by Cove. The island attaches these local-space meshes
/// directly to its own terrain, without constructing the full Cove route.
#[derive(Clone, Copy)]
pub(crate) enum Specimen {
    Colony(Form),
    Veil,
    Leaf,
    Jewel,
    Pen,
    Bell,
    Scallop,
    Turban,
    Dollar,
    Rock(Reef, bool),
}

pub(crate) fn island_specimen(
    what: Specimen,
    seed: u64,
    base: u32,
    tip: u32,
) -> (Vec<SceneVertex>, Vec<u32>) {
    let mut mb = Mb {
        verts: Vec::new(),
        idx: Vec::new(),
    };
    let mut rng = Rng::new(seed);
    let phase = rng.range(0., TAU);
    let rose = rng.chance(0.5);
    let p = Vec3::ZERO;
    match what {
        Specimen::Colony(form) => Colony {
            root: p,
            size: 0.84,
            phase,
            pigment: hex(base),
            tip: hex(tip),
        }
        .grow(&mut mb, &mut rng, form),
        Specimen::Veil => opal::veil(&mut mb, &mut rng, p, 2.4, rose),
        Specimen::Leaf => opal::leaves(&mut mb, &mut rng, p, 1., rose),
        Specimen::Jewel => opal::jewel(&mut mb, &mut rng, p, 0.68, rose),
        Specimen::Pen => nightgarden::quill(&mut mb, p, 1.85, phase, rng.below(4)),
        Specimen::Bell => nightgarden::umbrella(&mut mb, p, 1.28, phase, true),
        Specimen::Scallop => atoll::fan_shell(&mut mb, p, Quat::IDENTITY, 1., rose),
        Specimen::Turban => atoll::top_shell(&mut mb, p, Quat::IDENTITY, 1.),
        Specimen::Dollar => {
            atoll::dollar_at(&mut mb, 0., 0., 1., phase, |x, z| Vec3::new(x, 0., z))
        }
        Specimen::Rock(reef, near) => geology::weathered_body(
            &mut mb,
            p,
            Vec3::ONE,
            reef,
            (seed as u32) & 0x7fff_ffff,
            if near { 4 } else { 3 },
        ),
    }
    (mb.verts, mb.idx)
}

// First five colonies are full-height shelters, the next three are low
// shelters and the final pair are the old sponge collision volumes. These
// are also used by the cleaner and fish hiding AI, independently of color.
const REFUGES: [(f32, f32, f32); 10] = [
    (-6.9, -4.3, 0.85),
    (5.6, -8.2, 0.7),
    (11., -4.4, 0.75),
    (-11.5, -3.6, 0.65),
    (-1.2, -11.5, 0.8),
    (6.6, -5.4, 0.95),
    (-4.3, -9.8, 0.75),
    (13.5, -3.6, 0.6),
    (9.9, -5.2, 1.),
    (-9.3, -8.8, 1.),
];

pub(super) fn refuges(obstacles: &mut Vec<Obstacle>) {
    for (i, (x, z, s)) in REFUGES.into_iter().enumerate() {
        let (h, r) = match i {
            0..=4 => (1.2 * s - 0.1, 1.5 * s),
            5..=7 => (s * 0.1, 1.05 * s),
            _ => (0.9, 1.1),
        };
        obstacles.push(Obstacle {
            pos: Vec3::new(x, floor_height(x, z) + h, z),
            r,
            coral: i < 8,
        });
    }
}

struct Bed {
    forms: [Form; 10],
    colors: [u32; 5],
    tip: u32,
    // The terraces behind the foreground and the front edge alternate
    // distinct silhouettes. Each reef has its own negative space.
    sides: [Form; 4],
    front: [Form; 5],
    drift: f32,
}

fn habitat(reef: Reef) -> Bed {
    match reef {
        Reef::Lagoon => Bed {
            forms: [
                Antler, Antler, Antler, Lace, Antler, Dome, Rose, Dome, Chalice, Antler,
            ],
            colors: [0xff7057, 0xffb449, 0xf15581, 0x37ceb1, 0xf99f75],
            tip: 0xffefb6,
            sides: [Antler, Lace, Antler, Rose],
            front: [Rose, Dome, Antler, Rose, Chalice],
            drift: -0.34,
        },
        Reef::Ember => Bed {
            forms: [
                Lace, Chimney, Antler, Lace, Antler, Rose, Dome, Rose, Chimney, Chimney,
            ],
            colors: [0xe83329, 0xff7830, 0xd12b51, 0xfda52c, 0xb8262f],
            tip: 0xffd47a,
            sides: [Lace, Lace, Antler, Chimney],
            front: [Chimney, Rose, Chimney, Antler, Dome],
            drift: 0.51,
        },
        Reef::Moonveil => Bed {
            forms: [
                Torch, Lace, Torch, Lace, Torch, Rose, Rose, Dome, Plume, Torch,
            ],
            colors: [0x9566ff, 0xea32af, 0x18c4be, 0xfc518f, 0x8e44bd],
            tip: 0x84fffb,
            sides: [Lace, Torch, Lace, Plume],
            front: [Rose, Torch, Rose, Torch, Chalice],
            drift: -0.08,
        },
        Reef::Abyss => Bed {
            forms: [
                Plume, Chimney, Chimney, Plume, Chimney, Torch, Dome, Torch, Chimney, Plume,
            ],
            colors: [0x206ba9, 0x24889b, 0x4d54cc, 0x713cc9, 0x129ccb],
            tip: 0x5dfff9,
            sides: [Chimney, Plume, Chimney, Plume],
            front: [Plume, Chimney, Torch, Chimney, Dome],
            drift: 0.64,
        },
        Reef::Pacific => Bed {
            forms: [
                Table, Antler, Table, Antler, Table, Dome, Rose, Dome, Antler, Table,
            ],
            colors: [0xef8473, 0xefa24b, 0xf35682, 0xf4a9ad, 0xe67846],
            tip: 0xffefe0,
            sides: [Table, Antler, Table, Table],
            front: [Table, Dome, Antler, Rose, Antler],
            drift: -0.42,
        },
        Reef::Kelp => Bed {
            forms: [
                Plume, Plume, Chalice, Plume, Plume, Dome, Dome, Dome, Chalice, Plume,
            ],
            colors: [0xebb64a, 0xf4d191, 0xb6bc4c, 0xff7f47, 0x989b37],
            tip: 0xffefbf,
            sides: [Plume, Chalice, Plume, Dome],
            front: [Dome, Plume, Chalice, Dome, Plume],
            drift: 0.21,
        },
        Reef::Ruins => Bed {
            forms: [
                Chalice, Antler, Lace, Chalice, Chalice, Rose, Dome, Dome, Lace, Chalice,
            ],
            colors: [0xeb7551, 0xc55743, 0x70c6a4, 0xd29758, 0x4ba993],
            tip: 0xffdc9c,
            sides: [Lace, Chalice, Lace, Chalice],
            front: [Chalice, Dome, Chalice, Rose, Lace],
            drift: -0.26,
        },
    }
}

pub(super) fn populate(mb: &mut Mb, seed: u64) -> [Range<u32>; 7] {
    // Baked occlusion belongs only to the common footprints, never to
    // the offset colonies whose silhouettes differ between gardens.
    for v in mb.verts.iter_mut().filter(|v| v.col[3] == SAND) {
        for (x, z, s) in REFUGES {
            let d2 = (x - v.pos[0]).powi(2) + (z - v.pos[2]).powi(2);
            if d2 < 5. * s * s {
                v.sway[3] = v.sway[3].max((-d2 / (0.79 * s * s)).exp());
            }
        }
    }
    let reef = Reef::Moonveil;
    let range = {
        let bed = habitat(reef);
        let mut rng = Rng::new(seed ^ (0x539de8 + reef as u64 * 77551));
        let start = mb.idx.len() as u32;
        let mut plant = |x: f32, z: f32, s: f32, form: Form, i: usize| {
            let phase = rng.range(0., TAU);
            let ground = super::floors::profile(reef, x, z, floor_height(x, z));
            let root = Vec3::new(x, ground - 0.075, z);
            let c = bed.colors[(i + reef as usize) % bed.colors.len()];
            let pigment = mul3(hex(c), rng.range(0.79, 1.14));
            Colony {
                root,
                size: s,
                phase,
                pigment,
                tip: hex(
                    if reef == Reef::Moonveil && (c == 0xea32af || c == 0xfc518f) {
                        0xff8cb2
                    } else {
                        bed.tip
                    },
                ),
            }
            .grow(mb, &mut rng, form);
        };
        for (i, (x, z, s)) in REFUGES.into_iter().enumerate() {
            plant(x, z, s * if i < 5 { 1.18 } else { 1. }, bed.forms[i], i);
        }
        for (i, (x, z, s)) in [
            (-9.2, -3.7, 1.52),
            (8.1, -4.5, 1.24),
            (11.88, -5.42, 1.28),
            (-12.68, -5.48, 1.26),
            (-5.38, -9.1, 0.84),
            (4.83, -11.24, 0.83),
        ]
        .into_iter()
        .enumerate()
        {
            plant(
                x + bed.drift,
                z + bed.drift * x.signum(),
                s,
                bed.sides[i % 4],
                2 * i + 3,
            );
        }
        for (i, (x, z, s)) in [
            (-8.42, -0.98, 1.26),
            (-6.94, -0.36, 0.65),
            (-6.02, -1.85, 0.75),
            (-9.87, -2.49, 0.97),
            (-4.92, -5.97, 0.65),
            (7.18, -1.21, 0.87),
            (8.68, -0.93, 1.33),
            (6.18, -2.38, 0.53),
            (10.02, -2.65, 1.03),
            (2.75, -7.43, 0.54),
            (-1.91, -8.48, 0.47),
        ]
        .into_iter()
        .enumerate()
        {
            let d = bed.drift * (i as f32 * 1.91).cos();
            let form = bed.front[(i + (i / 5) * 3) % 5];
            let phase = i as f32 * 2.637 + reef as u32 as f32 * 1.649;
            let mass = 0.94 + 0.24 * phase.sin();
            plant(
                x + d + 0.21 * phase.cos(),
                z - d * 0.72 + 0.35 * (phase * 2.).sin(),
                s * mass,
                form,
                3 * i + 1,
            );
        }
        if reef == Reef::Moonveil {
            opal::fringe(mb, seed);
            opal::outer(mb, seed);
        }
        start..mb.idx.len() as u32
    };
    std::array::from_fn(|_| range.clone())
}

#[test]
fn garden_geometry_is_bounded_and_finite() {
    let scene = super::build(7);
    assert!(
        scene.floor_indices < scene.static_indices && scene.static_indices < scene.bare_indices
    );
    let first_vertex = scene.idx[..scene.bare_indices as usize]
        .iter()
        .max()
        .copied()
        .unwrap()
        + 1;
    let reef = Reef::Moonveil;
    let garden = &scene.gardens[reef as usize];
    assert!(scene.gardens.iter().all(|r| r == garden));
    {
        assert_eq!(garden.start, scene.bare_indices);
        let ids = &scene.idx[garden.start as usize..garden.end as usize];
        assert_eq!(ids.len() % 3, 0);
        assert_eq!(ids.iter().min().copied(), Some(first_vertex));
        let end = ids.iter().max().unwrap() + 1;
        let vertices = &scene.verts[first_vertex as usize..end as usize];
        eprintln!(
            "{reef:?}: {} vertices / {} triangles",
            vertices.len(),
            ids.len() / 3
        );
        assert!(vertices.len() < 1_750_000 && ids.len() / 3 < 3_200_000);
        for v in vertices {
            assert!(matches!(v.col[3], PLATE | FAN | POLYP | VASE | BRAIN));
            assert!(Vec3::from(v.pos).is_finite() && Vec3::from(v.nrm).is_normalized());
            assert!((0.0..=1.0).contains(&v.sway[3]));
        }
        for (x, z, s) in REFUGES {
            assert!(vertices
                .iter()
                .any(|v| (v.pos[0] - x).abs() < s && (v.pos[2] - z).abs() < s));
        }
        // Check each side of the camera, including the former empty corner
        // behind the wall, plus the far side of the arch.
        for (x, z) in [
            (-15., 7.),
            (15., -4.),
            (0., 20.),
            (16., 19.),
            (-16., -34.),
            (10., -31.),
        ] {
            assert!(vertices
                .iter()
                .any(|v| (v.pos[0] - x).hypot(v.pos[2] - z) < 2.));
        }
        assert_eq!(end as usize, scene.verts.len());
    }
    assert_eq!(garden.end as usize, scene.idx.len());
    let bytes = (scene.verts.len() - first_vertex as usize) * std::mem::size_of::<SceneVertex>()
        + garden.len() * 4;
    eprintln!("Moonveil cove garden: {} KiB", bytes / 1024);
    assert!(bytes < 168 * 1024 * 1024);
}
