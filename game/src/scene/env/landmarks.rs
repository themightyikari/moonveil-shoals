//! Foreground pieces. Keep every detail in object space until the final
//! transform, then anchor it on the same triangles used by the ray pass.
use super::*;
mod queen;
use crate::scene::Reef;
use glam::vec3 as v;
pub(super) const BRASS: f32 = 20.;
const TIMBER: f32 = 21.;
const STONE: f32 = 22.;
const GLASS: f32 = 23.;
const LIGHT: f32 = 24.;
const ROPE: f32 = 25.;
const FABRIC: f32 = 26.;
const IRON: f32 = 27.;
const GOLD: u32 = 0xe3a449;
const IVORY: u32 = 0xffebc8;
const DARK: u32 = 0x262334;
const JADE: u32 = 0x49ae96;
pub(super) fn origin(r: Reef) -> (f32, f32, f32, f32) {
    [
        (-2.42, 0.25, 0.34, 1.24),
        (-2.06, -0.13, 0.45, 1.13),
        (-2.54, 0.28, 0.06, 1.1),
        (-2.43, 0.2, 0.25, 1.13),
        (-1.97, -0.56, 0.43, 1.14),
        (-2.63, 0.56, 0.21, 0.99),
        (-2.06, -0.44, 0.29, 1.03),
    ][r as usize]
}
pub(super) struct Model<'a> {
    pub mb: &'a mut Mb,
    pub mat: f32,
}
impl Model<'_> {
    pub fn ball(&mut self, p: Vec3, r: Vec3, c: u32) {
        self.oval(p, r, Quat::IDENTITY, c, 2)
    }
    pub fn oval(&mut self, p: Vec3, r: Vec3, q: Quat, c: u32, level: u32) {
        let (dirs, f) = icosphere(level);
        let k = self.mb.verts.len() as u32;
        for d in dirs {
            let n = q * (d / r).normalize();
            self.mb.v(
                p + q * (r * d),
                n,
                mul3(hex(c), 0.88 + 0.12 * d.y),
                self.mat,
                [0.; 4],
            );
        }
        for [a, b, c] in f {
            self.mb.tri(k + a, k + b, k + c)
        }
    }
    pub fn line(&mut self, path: &[Vec3], r: &[f32], c: u32, n: u32) {
        tube(
            self.mb,
            path,
            r,
            n,
            &|t| mul3(hex(c), 0.86 + 0.14 * t),
            self.mat,
            &|_| [0.; 4],
            true,
        )
    }
    pub fn rod(&mut self, a: Vec3, b: Vec3, r: f32, c: u32) {
        self.line(&[a, b], &[r, r], c, 10)
    }
    pub fn curve(&mut self, n: usize, f: impl Fn(f32) -> Vec3, r: f32, c: u32) {
        let pts: Vec<_> = (0..=n).map(|i| f(i as f32 / n as f32)).collect();
        self.line(&pts, &vec![r; n + 1], c, 8);
    }
    fn ring(&mut self, p: Vec3, q: Quat, r: f32, w: f32, c: u32) {
        self.curve(
            72,
            |t| p + q * v((TAU * t).cos() * r, (TAU * t).sin() * r, 0.),
            w,
            c,
        );
    }
    fn face(&mut self, points: [Vec3; 4], c: u32) {
        let k = self.mb.verts.len() as u32;
        let n = (points[1] - points[0])
            .cross(points[3] - points[0])
            .try_normalize()
            .unwrap_or(Vec3::Y);
        for p in points {
            self.mb.v(p, n, hex(c), self.mat, [0.; 4]);
        }
        self.mb.quad(k, k + 1, k + 2, k + 3)
    }
    pub(super) fn block(&mut self, p: Vec3, r: Vec3, c: u32) {
        for (n, a, b) in [
            (Vec3::Z, Vec3::X, Vec3::Y),
            (Vec3::Y, Vec3::Z, Vec3::X),
            (Vec3::X, Vec3::Y, Vec3::Z),
        ] {
            for s in [-1., 1.] {
                let q = p + n * s * r;
                let u = a * r * s;
                let w = b * r;
                self.face([q - u - w, q + u - w, q + u + w, q - u + w], c)
            }
        }
    }
    // Turn a machined or forged profile. The denser rim catches a narrow
    // highlight even when seen nearly end-on in the resident camera.
    fn turned(
        &mut self,
        q: Quat,
        center: Vec3,
        rows: &[(f32, f32)],
        metal: impl Fn(usize, f32) -> [f32; 3],
    ) {
        let n = 96u32;
        let k = self.mb.verts.len() as u32;
        for (j, &(radius, y)) in rows.iter().enumerate() {
            let (a, b) = rows[j.saturating_sub(1)];
            let (c, d) = rows[(j + 1).min(rows.len() - 1)];
            for i in 0..n {
                let t = i as f32 * TAU / n as f32;
                let axis = v(t.sin(), 0., t.cos());
                let p = center + q * (axis * radius + Vec3::Y * y);
                let normal = q * (axis * (d - b) - Vec3::Y * (c - a)).normalize();
                self.mb.v(p, normal, metal(j, t), self.mat, [0.; 4]);
                if j > 0 {
                    let a = k + (j as u32 - 1) * n;
                    let b = a + (i + 1) % n;
                    self.mb.quad(a + i, b, b + n, a + i + n);
                }
            }
        }
    }

    fn strap(&mut self, p: Vec3, q: Quat, r: f32, depth: f32, c: u32) {
        let row = [
            (r, -depth),
            (r + 0.014, -depth * 0.7),
            (r + 0.014, depth * 0.7),
            (r, depth),
            (r - 0.063, depth),
            (r - 0.071, 0.011),
            (r - 0.071, -0.011),
            (r - 0.063, -depth),
            (r, -depth),
        ];
        self.turned(q * Quat::from_rotation_x(PI * 0.5), p, &row, |i, a| {
            let tone = if i == 4 || i == 5 || i == 7 { 0.58 } else { 1. };
            mul3(
                hex(c),
                tone * (0.84 + 0.12 * (4. * a).cos() + 0.08 * (9. * a).sin()),
            )
        })
    }
    fn chair(&mut self) {
        self.mat = TIMBER;
        for s in [-1., 1.] {
            let x = s * 0.89;
            self.rod(v(x, -0.23, 0.86), v(x, 2.16, -0.81), 0.075, 0xdcac77);
            self.rod(
                v(x * 1.08, -0.22, -0.91),
                v(x * 1.08, 1.03, 0.8),
                0.071,
                IVORY,
            );
            self.rod(v(x, 0.29, 0.44), v(x, 0.08, -0.53), 0.042, 0x955e40);
            self.rod(v(x, 1.26, -0.23), v(x, 1.25, 0.78), 0.069, 0xdb9e64);
            self.rod(v(x, 0.72, 0.41), v(x, 1.23, 0.67), 0.045, 0xcd9462);
            self.mat = BRASS;
            self.ball(v(x * 1.12, 0.6, 0.26), Vec3::splat(0.092), GOLD);
            self.mat = TIMBER;
        }
        for (y, z) in [(2.11, -0.774), (1., 0.76), (0.07, -0.54)] {
            self.rod(v(-0.97, y, z), v(0.97, y, z), 0.074, 0xc58b54);
        }
        self.mat = FABRIC;
        // Surface sag and the long folded ends of the sling are shared
        // by the stripes, piping, seams and threads of the worn canvas.
        let pt = |x: f32, t: f32| {
            let strain = (t * PI).sin();
            let seam = (x * 22. + t * 3.8).cos() * 0.009 + (x * 37. - t * 5.5).sin() * 0.006;
            v(
                x,
                2.148
                    - 1.103 * t
                    - (0.664 - 0.194 * x * x) * strain
                    - 0.014 * (x * 11. + t * 4.).sin() * strain,
                -0.78 + 1.54 * t - 0.133 * (TAU * t).sin() + (seam - 0.068 * (1. - x * x)) * strain,
            )
        };
        let n = 54u32;
        for i in 0..11 {
            let color = if i % 2 == 0 {
                hex(0xdb3b31)
            } else {
                hex(IVORY)
            };
            let k = self.mb.verts.len() as u32;
            for j in 0..=n {
                let t = j as f32 / n as f32;
                for b in 0..=8 {
                    let x = -0.825 + 0.15 * (i as f32 + b as f32 / 8.);
                    let p = pt(x, t);
                    let u = pt(x + 0.002, t) - pt(x - 0.002, t);
                    let d = pt(x, t + 0.002) - pt(x, t - 0.002);
                    let normal = d.cross(u).normalize();
                    let weave = if (b + j) % 2 == 0 { 0.86 } else { 1. };
                    let wear = fbm3(p * 5., 3, 65);
                    let c = mix3(color, hex(0xbdb38a), 0.57 * smoothstep(0.5, 0.86, wear));
                    self.mb.v(p, normal, mul3(c, weave), FABRIC, [0.; 4]);
                    if b > 0 && j > 0 {
                        let a = k + (j - 1) * 9 + b - 1;
                        self.mb.quad(a, a + 9, a + 10, a + 1);
                    }
                }
            }
        }
        for s in [-1., 1.] {
            self.curve(42, |t| pt(s * 0.829, t), 0.019, 0xc7a15e);
            for j in 0..18 {
                let a = j as f32 / 18.;
                let up = v(0., 0.005, 0.009);
                self.rod(
                    pt(0.798 * s, a) + up,
                    pt(0.798 * s, a + 0.028) + up,
                    0.006,
                    IVORY,
                );
            }
            self.mat = BRASS;
            let pivot = v(0.987 * s, 0.605, 0.261);
            self.rod(pivot, pivot + v(0.071 * s, 0., 0.), 0.074, 0x5a553f);
            self.rod(
                pivot + v(0.066 * s, 0., 0.),
                pivot + v(0.081 * s, 0., 0.),
                0.057,
                0xb48644,
            );
            self.rod(
                pivot + v(0.067 * s, 0., 0.),
                pivot + v(0.091 * s, 0., 0.),
                0.029,
                0x61483b,
            );
            for (y, z) in [(2.11, -0.774), (1., 0.76), (0.07, -0.54)] {
                self.rod(v(0.85 * s, y, z), v(0.894 * s, y, z), 0.081, 0xad8144);
            }
            self.mat = FABRIC;
        }
        for (t, dt) in [(0.058, 0.016), (0.938, 0.018)] {
            self.curve(
                64,
                |u| pt(1.64 * u - 0.82, t) + v(0., 0.007, 0.008),
                0.008,
                0xe1bea3,
            );
            self.curve(
                64,
                |u| pt(1.64 * u - 0.82, t + dt) + v(0., 0.007, 0.008),
                0.006,
                0xd9b28e,
            );
        }
    }
    fn bell(&mut self) {
        self.mat = BRASS;
        let p = v(0., 0.76, 0.62);
        let q = Quat::from_rotation_x(-1.12);
        let f = |y| p + q * (Vec3::Y * y);
        let profile = [
            (0.77, 0.08),
            (0.88, 0.0),
            (0.94, 0.07),
            (0.94, 0.15),
            (0.8, 0.23),
            (0.65, 0.54),
            (0.53, 1.18),
            (0.45, 1.44),
            (0.21, 1.57),
            (0.05, 1.59),
            (0.05, 1.43),
            (0.35, 1.32),
            (0.44, 1.1),
            (0.56, 0.48),
            (0.77, 0.08),
        ];
        self.turned(q, p, &profile, |i, a| {
            let copper = if i > 9 { 0x562b19 } else { 0xb67237 };
            let ox = fbm3(v(a.cos(), i as f32 * 0.136, a.sin()) * 4., 3, 68);
            let verdigris = smoothstep(0.44, 0.71, ox) * if i > 9 { 0.21 } else { 0.79 };
            mul3(
                mix3(hex(copper), hex(0x29635a), verdigris),
                0.88 + 0.074 * (a * 18.).sin(),
            )
        });
        for (r, h) in [
            (0.943, 0.13),
            (0.679, 0.5),
            (0.55, 1.14),
            (0.534, 1.21),
            (0.593, 0.918),
            (0.613, 0.861),
        ] {
            self.ring(
                f(h),
                q * Quat::from_rotation_x(PI * 0.5),
                r,
                0.019,
                if h < 0.2 { JADE } else { GOLD },
            );
        }
        // The thick bronze lip rolls back into the dark inner flare.
        self.turned(
            q,
            p,
            &[
                (0.926, 0.069),
                (0.945, 0.042),
                (0.931, 0.009),
                (0.891, -0.018),
                (0.819, -0.012),
                (0.79, 0.026),
                (0.788, 0.070),
            ],
            |i, a| {
                mul3(
                    hex(if i == 1 || i == 3 { GOLD } else { 0x835729 }),
                    0.83 + 0.14 * (a * 7.).sin(),
                )
            },
        );
        self.ring(f(1.68), Quat::IDENTITY, 0.21, 0.072, GOLD);
        self.mat = IRON;
        self.rod(f(1.3), p - v(0., 0.34, 0.02), 0.059, 0x553429);
        self.mat = BRASS;
        let d = p - v(0., 0.33, 0.02);
        self.oval(d, v(0.181, 0.217, 0.181), Quat::IDENTITY, 0xb07a45, 3);
        self.rod(d, d - v(0., 0.218, 0.), 0.071, 0x754022);
        self.mat = STONE;
        // Clusters of acorn barnacles with a recessed centre.
        for j in 0..21 {
            let a = 1.36 + 0.173 * (j as f32 * 3.53).cos() + 0.52 * (j % 3) as f32;
            let n = v(a.cos(), 0., a.sin());
            let h = 0.17 + 0.157 * (j as f32 * 1.53).sin().abs();
            let center = f(h) + q * n * (0.99 - 0.77 * (h - 0.057));
            let k = 0.026 + 0.038 * (j as f32 * 4.19).cos().abs();
            self.line(
                &[center - q * n * k, center, center + q * n * k],
                &[k, k * 0.92, k * 0.66],
                0xdecca2,
                9,
            );
            self.rod(
                center + q * n * k,
                center + q * n * (k + 0.006),
                k * 0.44,
                0x442e22,
            );
        }
    }
    pub(super) fn sphere(&mut self) {
        self.mat = BRASS;
        let p = v(0., 1.31, 0.);
        self.turned(
            Quat::IDENTITY,
            Vec3::ZERO,
            &[
                (0.66, -0.125),
                (0.683, 0.034),
                (0.642, 0.079),
                (0.562, 0.085),
                (0.55, 0.139),
                (0.482, 0.166),
                (0.386, 0.211),
                (0.335, 0.278),
                (0.287, 0.326),
                (0.141, 0.402),
                (0.095, 0.436),
                (0.094, 0.579),
                (0.116, 0.621),
                (0.001, 0.654),
            ],
            |i, a| {
                mul3(
                    hex(if [3, 5, 7, 9, 10].contains(&i) {
                        0x726341
                    } else {
                        0xc48d48
                    }),
                    0.84 + 0.13 * (a * 30.).cos(),
                )
            },
        );
        for (y, r) in [
            (0.066, 0.654),
            (0.113, 0.558),
            (0.178, 0.455),
            (0.310, 0.304),
        ] {
            self.ring(Vec3::Y * y, Quat::from_rotation_x(PI * 0.5), r, 0.017, GOLD)
        }
        for (i, (yaw, tilt, roll, r)) in [
            (0., 0., 0., 1.),
            (0.91, 0.24, 0.36, 0.9),
            (-0.76, 0.07, 0.44, 0.81),
            (0.2, 1.24, -0.34, 1.02),
            (0.1, 0.99, 0.51, 1.08),
        ]
        .into_iter()
        .enumerate()
        {
            let q = Quat::from_rotation_z(roll)
                * Quat::from_rotation_y(yaw)
                * Quat::from_rotation_x(tilt);
            let band = |a: f32, d: f32| p + q * v(d * a.cos(), d * a.sin(), 0.);
            self.strap(
                p,
                q,
                r,
                0.021,
                if i == 1 || i == 3 { 0xcc9844 } else { 0xb28748 },
            );
            if i == 0 || i > 2 {
                self.ring(p, q, r - 0.067, 0.009, 0xe7b35c);
                for j in 0..48 {
                    let a = j as f32 * TAU / 48.;
                    self.rod(
                        band(a, r - if j % 4 == 0 { 0.066 } else { 0.027 }) + q * Vec3::Z * 0.022,
                        band(a, r) + q * Vec3::Z * 0.022,
                        0.007,
                        if j % 4 == 0 { IVORY } else { 0x955824 },
                    );
                }
            }
        }
        self.ring(v(0., 2.45, 0.), Quat::IDENTITY, 0.11, 0.029, GOLD);
        self.rod(p - Vec3::Y, p + Vec3::Y, 0.014, IVORY);
        self.mat = LIGHT;
        self.oval(p, Vec3::splat(0.263), Quat::IDENTITY, 0xffedbe, 3);
        for j in 0..6 {
            let a = TAU * j as f32 / 6.;
            self.ball(
                p + v(a.cos(), a.sin(), 0.21) * 0.956,
                Vec3::splat(0.048),
                0x81ebff,
            );
        }
    }
    fn camera(&mut self) {
        let p = v(0., 1.28, 0.);
        self.mat = TIMBER;
        self.block(p, v(0.78, 0.49, 0.47), 0xffae20);
        self.mat = IRON;
        for i in 0..3 {
            let a = TAU * i as f32 / 3. + 0.41;
            let d = v(a.cos(), 0., a.sin());
            let end = d * 1.02;
            self.rod(p + d * 0.46, end, 0.082, 0xb7c3b8);
            self.rod(p + d * 0.46, p * 0.51 + d * 0.735, 0.115, DARK);
            self.ball(end, v(0.22, 0.116, 0.22), 0x526377);
        }
        for x in [-0.73, 0.73] {
            for z in [-0.48, 0.48] {
                self.rod(p + v(x, -0.56, z), p + v(x, 0.52, z), 0.064, 0x465358);
            }
            self.rod(p + v(x, 0.49, -0.51), p + v(x, 0.49, 0.51), 0.068, 0xdce6d4);
        }
        let lens = p + v(0., 0., 0.608);
        let facing = Quat::from_rotation_x(PI * 0.5);
        let place = |r: f32, z: f32, a: f32| lens + v(r * a.cos(), r * a.sin(), z);
        self.turned(
            facing,
            lens,
            &[
                (0.383, -0.235),
                (0.444, -0.129),
                (0.451, -0.069),
                (0.419, 0.021),
                (0.419, 0.106),
                (0.397, 0.126),
                (0.343, 0.126),
                (0.334, 0.103),
                (0.329, 0.05),
                (0.316, 0.038),
                (0.297, 0.017),
                (0.234, 0.014),
                (0.183, 0.014),
                (0.002, 0.014),
            ],
            |i, _| {
                hex(if i == 5 || i == 6 {
                    0x82969b
                } else if i == 9 || i == 11 {
                    0x384156
                } else {
                    0x191d26
                })
            },
        );
        self.ring(
            lens + Vec3::Z * 0.056,
            Quat::IDENTITY,
            0.433,
            0.012,
            0xcccbaf,
        );
        self.ring(
            lens + Vec3::Z * 0.028,
            Quat::IDENTITY,
            0.336,
            0.021,
            0xae8844,
        );
        for i in 0..18 {
            let a = i as f32 * TAU / 18.;
            self.rod(
                place(0.381, 0.119, a),
                place(0.381, 0.144, a),
                0.019,
                0xb1bbc0,
            );
            self.rod(
                place(0.381, 0.145, a - 0.031),
                place(0.381, 0.145, a + 0.031),
                0.005,
                0x383a40,
            );
        }
        // Hand grip, corner guards, service panel and ventilation slots.
        self.rod(
            p + v(-0.49, 0.681, -0.16),
            p + v(0.24, 0.681, -0.16),
            0.049,
            0x526174,
        );
        for x in [-0.49, 0.24] {
            self.rod(
                p + v(x, 0.48, -0.16),
                p + v(x, 0.68, -0.16),
                0.051,
                0x414b59,
            );
        }
        for j in 0..5 {
            let y = j as f32 * 0.055;
            self.block(
                p + v(-0.561, 0.075 + y, 0.474),
                v(0.088, 0.015, 0.011),
                0x282639,
            );
        }
        self.block(
            p + v(0.572, -0.105, 0.474),
            v(0.081, 0.183, 0.014),
            0x374253,
        );
        self.rod(
            p + v(0.572, -0.003, 0.48),
            p + v(0.572, -0.003, 0.502),
            0.053,
            0x9c8a7a,
        );
        for j in 0..3 {
            let y = -0.092 - j as f32 * 0.072;
            self.mat = if j == 1 { LIGHT } else { IRON };
            self.ball(
                p + v(0.572, y, 0.505),
                Vec3::splat(0.023),
                if j == 1 { 0x68efff } else { 0xdc9c4a },
            );
        }
        self.mat = IRON;
        self.rod(
            p + v(0.38, 0.49, 0.),
            p + v(0.38, 0.869, 0.),
            0.05,
            0x47414a,
        );
        self.rod(
            p + v(0.38, 0.79, 0.),
            p + v(0.38, 0.838, 0.),
            0.118,
            0x587278,
        );
        self.mat = GLASS;
        self.oval(
            lens + Vec3::Z * 0.044,
            v(0.323, 0.323, 0.093),
            Quat::IDENTITY,
            0x08384b,
            4,
        );
        self.mat = LIGHT;
        self.oval(
            p + v(0.38, 0.94, 0.),
            v(0.092, 0.15, 0.092),
            Quat::IDENTITY,
            0x55c6f1,
            3,
        );
    }
    fn ring_buoy(&mut self) {
        let p = v(0., 0.87, 0.);
        let circle = |a: f32, r: f32| p + v(a.cos() * r, a.sin() * r, 0.);
        self.mat = FABRIC;
        for i in 0..8 {
            let a = TAU * i as f32 / 8. - 0.48;
            let mut points = Vec::new();
            let mut widths = Vec::new();
            for j in 0..=29 {
                let t = j as f32 / 29.;
                let theta = a + t * PI * 0.25;
                let bevel = smoothstep(0., 0.076, t.min(1. - t));
                let radius = if i % 2 == 1 { 0.246 } else { 0.235 };
                points.push(circle(theta, 0.872));
                widths.push(radius + 0.005 * (theta * 18.).cos() * bevel - 0.016 * (1. - bevel));
            }
            tube(
                self.mb,
                &points,
                &widths,
                32,
                &|t| {
                    let c = hex(if i % 2 == 1 { 0xc43027 } else { 0xfff2d0 });
                    let dye =
                        0.74 + 0.15 * smoothstep(0., 0.107, t.min(1. - t)) + 0.09 * (t * 18.).sin();
                    mul3(c, dye)
                },
                FABRIC,
                &|_| [0.; 4],
                false,
            );
            let n = v(a.cos(), a.sin(), 0.);
            let q = Quat::from_rotation_arc(Vec3::Z, v(-a.sin(), a.cos(), 0.));
            self.ring(p + n * 0.872, q, 0.239, 0.009, 0xbaa57a);
            self.ring(
                p + n * 0.872 + v(-n.y, n.x, 0.) * 0.027,
                q,
                0.246,
                0.005,
                0xdeb484,
            );
        }
        self.mat = ROPE;
        for j in 0..3 {
            self.curve(
                140,
                |t| {
                    let a = t * TAU;
                    let b = 37. * a + TAU * j as f32 / 3.;
                    circle(a, 1.22 + 0.079 * (4. * a).cos() + 0.017 * b.cos())
                        + Vec3::Z * (0.034 + 0.017 * b.sin())
                },
                0.026,
                0xc2a16b,
            );
        }
        for j in 0..4 {
            let a = 0.65 + j as f32 * PI * 0.5;
            self.rod(circle(a, 0.94), circle(a, 1.175), 0.068, 0xa88759);
        }
    }
    fn float(&mut self) {
        let p = v(0., 0.84, 0.);
        self.mat = GLASS;
        self.oval(p, Vec3::splat(0.947), Quat::IDENTITY, 0x55e4a0, 4);
        self.mat = ROPE;
        for i in 0..10 {
            let a = TAU * i as f32 / 10.;
            let pt = |t: f32, sign: f32| {
                let b = t * PI;
                let x = a + sign * b;
                p + v(x.cos() * b.sin(), b.cos(), x.sin() * b.sin()) * 0.966
            };
            for s in [-1., 1.] {
                let rope = |t: f32, j: f32| {
                    let b = TAU * 27. * t + PI * j;
                    let p0 = pt(t, s);
                    let n = (p0 - p).normalize();
                    let side = n.cross(pt(t + 0.001, s) - pt(t - 0.001, s)).normalize();
                    p0 + 0.011 * (n * b.cos() + side * b.sin()) + n * 0.009
                };
                for j in 0..2 {
                    self.curve(
                        107,
                        |t| rope(t, j as f32),
                        0.021,
                        if j == 0 { 0xad7c4a } else { 0xd7b276 },
                    );
                }
            }
            for j in 1..10 {
                let b = pt(j as f32 * 0.1, 1.);
                let n = (b - p).normalize();
                self.oval(
                    b + n * 0.018,
                    v(0.046, 0.042, 0.067),
                    Quat::from_rotation_arc(Vec3::Z, n),
                    0xa48652,
                    1,
                );
            }
        }
        for (y, r) in [(0.944, 0.119), (0.982, 0.087), (1.013, 0.065)] {
            self.ring(
                p + v(0., y, 0.),
                Quat::from_rotation_x(PI * 0.5),
                r,
                0.036,
                0xb68245,
            );
        }
        self.ring(
            p + v(0.0, 1.096, 0.),
            Quat::IDENTITY,
            0.167,
            0.062,
            0xe4c079,
        );
    }

    fn queen(&mut self) {
        queen::build(self.mb);
    }
}
pub(super) fn build(bed: floors::Bed, mb: &mut Mb, r: Reef) {
    let (x, z, yaw, radius) = origin(r);
    let (ground, up) = bed.anchor(mb, x, z, radius * 0.76);
    let start = mb.verts.len();
    let mut m = Model { mb, mat: STONE };
    match r {
        Reef::Lagoon => m.chair(),
        Reef::Ember => m.bell(),
        Reef::Moonveil => m.sphere(),
        Reef::Abyss => m.camera(),
        Reef::Pacific => m.ring_buoy(),
        Reef::Kelp => m.float(),
        Reef::Ruins => m.queen(),
    }
    let rot = Quat::from_rotation_arc(Vec3::Y, up)
        * Quat::from_rotation_y(yaw)
        * Quat::from_rotation_z([-0.08, 0.18, -0.09, 0.089, -0.21, 0.16, -0.17][r as usize]);
    for a in &mut mb.verts[start..] {
        a.pos = (ground + rot * Vec3::from(a.pos)).to_array();
        a.nrm = (rot * Vec3::from(a.nrm)).normalize_or_zero().to_array();
    }
}
