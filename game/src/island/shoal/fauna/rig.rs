//! Body stations and independent tarsal, flipper, eyelid, jaw and fin meshes.
//! +X points to the snout. All measurements normalized by total animal length.
use super::{Kind, Kind::*};
use crate::{
    fish::meshgen::{FishMesh, FishVertex},
    util::TAU,
};
use glam::{vec3 as v, Vec3 as V};
const X: V = V::X;
const Y: V = V::Y;
const Z: V = V::Z;
const HIDE: u8 = 0;
const CREAM: u8 = 1;
const NOSE: u8 = 2;
const IRIS: u8 = 3;
const PUPIL: u8 = 4;
const GLEAM: u8 = 5;
const HAIR: u8 = 6;
const LINE: u8 = 7;
const FIN: u8 = 8;
const FLIP: u8 = 9;
const CHEEK: u8 = 10;
const GUM: u8 = 12;
const TOOTH: u8 = 13;
const LAMP: u8 = 14;
const SHELL: u8 = 15;
const RIM: u8 = 16;
const ACCENT: u8 = 17;
const GILL: u8 = 18;
const PALE: u8 = 19;
const FORE: u8 = 1;
const HIND: u8 = 2;
const JAW: u8 = 3;
const LURE: u8 = 4;
const TENDRIL: u8 = 5;
const ZERO: u8 = 0;

pub(super) fn build(kind: Kind, coarse: bool) -> FishMesh {
    tier(kind, coarse, false)
}
pub(super) fn tier(kind: Kind, coarse: bool, tiny: bool) -> FishMesh {
    let mut a = Rig {
        kind,
        coarse,
        tiny,
        mesh: FishMesh {
            verts: vec![],
            idx: vec![],
            eye_uv: [0.; 4],
            radius: 0.,
        },
    };
    match kind {
        Otter | Seal => a.pinniped(kind == Otter),
        Sperm => a.cachalot(),
        Angler => a.deep(),
        Sword => a.billfish(),
        _ => a.chelonian(),
    }
    a.mesh
}

struct Rig {
    kind: Kind,
    coarse: bool,
    tiny: bool,
    mesh: FishMesh,
}
impl Rig {
    // Wrap successive rings, preserving winding against the derived normals.
    fn link(&mut self, first: usize, steps: usize, sides: usize) {
        for j in 0..steps {
            for i in 0..sides {
                let a = first + j * sides + i;
                let b = first + j * sides + (i + 1) % sides;
                let c = a + sides;
                let d = b + sides;
                let p = |i: usize| V::from(self.mesh.verts[i].pos);
                let n = V::from(self.mesh.verts[a].nrm);
                let order = if (p(b) - p(a)).cross(p(c) - p(a)).dot(n) >= 0. {
                    [a, b, c, b, d, c]
                } else {
                    [a, c, b, b, c, d]
                };
                self.mesh.idx.extend(order.map(|x| x as u32));
            }
        }
    }
    fn point(&mut self, pos: V, n: V, mat: u8, group: u8, t: f32) {
        self.mesh.radius = self.mesh.radius.max(pos.length());
        self.mesh.verts.push(FishVertex {
            pos: pos.to_array(),
            nrm: n.try_normalize().unwrap_or(Y).to_array(),
            uv: [mat as f32, t],
            part: 16. + self.kind as u8 as f32,
            flex: group as f32,
            aux: pos.to_array(),
        });
    }
    fn ball(&mut self, o: V, r: V, m: u8, g: u8) {
        let small = r.max_element() < 0.041;
        let n = if self.tiny {
            if small {
                4
            } else {
                6
            }
        } else if self.coarse {
            if small {
                6
            } else {
                10
            }
        } else if small {
            14
        } else {
            26
        };
        let steps = n / 2;
        let first = self.mesh.verts.len();
        for j in 0..=steps {
            let t = j as f32 / steps as f32;
            let (a, b) = (t * TAU * 0.5).sin_cos();
            for i in 0..n {
                let (s, c) = (TAU * i as f32 / n as f32).sin_cos();
                let q = v(b, a * c, a * s);
                self.point(o + q * r, q / r, m, g, t);
            }
        }
        self.link(first, steps, n);
    }
    // A Catmull-Rom spine with independent radii. First axis follows the
    // cross-product of the tangent with a fixed guide, second is orthogonal.
    fn sweep(&mut self, p: &[[f32; 5]], axis: V, mat: u8, g: u8, n: usize) {
        let steps = if self.coarse {
            1
        } else if n >= 20 {
            5
        } else if n >= 10 {
            3
        } else {
            2
        };
        let sides = if self.tiny {
            (n / 5).max(3)
        } else if self.coarse {
            (n / 3).max(5)
        } else {
            n
        };
        let rows = steps * (p.len() - 1);
        let first = self.mesh.verts.len();
        let row = |j: usize| {
            let k = (j / steps).min(p.len() - 2);
            let t = (j - k * steps) as f32 / steps as f32;
            let f = |a: usize| {
                let [a, b, c, d] = [
                    p[k.saturating_sub(1)][a],
                    p[k][a],
                    p[k + 1][a],
                    p[(k + 2).min(p.len() - 1)][a],
                ];
                b + 0.5
                    * t
                    * ((c - a) + t * ((2. * a - 5. * b + 4. * c - d) + t * (3. * (b - c) + d - a)))
            };
            (v(f(0), f(1), f(2)), f(3).max(0.00006), f(4).max(0.00006))
        };
        for j in 0..=rows {
            let (o, u, w) = row(j);
            let (left, a, b) = row(j.saturating_sub(1));
            let (right, c, d) = row((j + 1).min(rows));
            let tan = (right - left).try_normalize().unwrap_or(X);
            let major = tan
                .cross(axis)
                .try_normalize()
                .unwrap_or_else(|| tan.any_orthonormal_vector());
            let minor = major.cross(tan);
            for i in 0..sides {
                let (s, h) = (TAU * i as f32 / sides as f32).sin_cos();
                let pt = o + major * (u * h) + minor * (w * s);
                let h1 = right - left + major * ((c - a) * h) + minor * ((d - b) * s);
                let h2 = major * (-u * s) + minor * (w * h);
                self.point(pt, h1.cross(h2), mat, g, j as f32 / rows as f32);
            }
        }
        self.link(first, rows, sides);
    }
    fn tube(&mut self, p: &[V], r: f32, end: f32, m: u8, g: u8) {
        let axis = (p[p.len() - 1] - p[0]).normalize().any_orthonormal_vector();
        let list = p
            .iter()
            .enumerate()
            .map(|(j, b)| {
                let t = j as f32 / (p.len() - 1) as f32;
                let w = r + (end - r) * t;
                [b.x, b.y, b.z, w, w]
            })
            .collect::<Vec<_>>();
        self.sweep(&list, axis, m, g, 7);
    }
    fn eye(&mut self, center: V, out: V, r: f32) {
        let n = out.normalize();
        self.ball(center - n * r * 0.21, V::splat(r * 1.19), NOSE, ZERO);
        self.ball(center + n * r * 0.22, V::splat(r * 0.95), IRIS, ZERO);
        self.ball(center + n * r * 0.63, V::splat(r * 0.71), PUPIL, ZERO);
        if !self.coarse {
            self.ball(
                center + n * r * 1.24 + Y * r * 0.28 + X * r * 0.067,
                V::splat(r * 0.112),
                GLEAM,
                ZERO,
            );
        }
    }

    fn pinniped(&mut self, otter: bool) {
        if otter {
            // A slender neck, raised shoulders, broad paired rear feet and
            // flattened rudder. Forepaws stay tucked close to the chest.
            self.sweep(
                &[
                    [0.428, 0.051, 0., 0.012, 0.013],
                    [0.381, 0.048, 0., 0.084, 0.08],
                    [0.31, 0.031, 0., 0.072, 0.064],
                    [0.266, 0.018, 0., 0.069, 0.066],
                    [0.21, 0.003, 0., 0.079, 0.084],
                    [0.088, -0.001, 0., 0.093, 0.091],
                    [-0.064, 0., 0., 0.086, 0.083],
                    [-0.167, -0.001, 0., 0.068, 0.062],
                    [-0.224, 0., 0., 0.041, 0.032],
                    [-0.305, -0.004, 0., 0.032, 0.024],
                    [-0.411, -0.006, 0., 0.021, 0.015],
                    [-0.50, 0.006, 0., 0.002, 0.002],
                ],
                Y,
                HIDE,
                ZERO,
                40,
            );
        } else {
            self.sweep(
                &[
                    [0.45, 0.046, 0., 0.036, 0.034],
                    [0.39, 0.041, 0., 0.087, 0.082],
                    [0.294, 0.028, 0., 0.083, 0.08],
                    [0.208, 0.014, 0., 0.106, 0.103],
                    [0.095, 0.008, 0., 0.129, 0.126],
                    [-0.027, 0.013, 0., 0.128, 0.123],
                    [-0.153, 0.01, 0., 0.096, 0.095],
                    [-0.256, 0.003, 0., 0.058, 0.056],
                    [-0.335, 0., 0., 0.037, 0.031],
                    [-0.4, -0.002, 0., 0.008, 0.008],
                ],
                Y,
                HIDE,
                ZERO,
                46,
            );
        }
        let tint = if otter { CHEEK } else { HIDE };
        self.ball(v(0.374, 0.055, 0.), v(0.097, 0.089, 0.093), tint, ZERO);
        self.ball(v(0.439, 0.024, 0.), v(0.056, 0.027, 0.047), CREAM, ZERO);
        for s in [-1., 1.] {
            let z = Z * s;
            self.ball(
                v(0.456, 0.048, s * 0.026),
                v(0.038, 0.028, 0.032),
                CREAM,
                ZERO,
            );
            self.eye(
                v(0.435, 0.083, s * 0.059),
                v(0.65, 0.07, s * 0.81),
                if otter { 0.014 } else { 0.019 },
            );
            if otter {
                self.ball(
                    v(0.326, 0.092, s * 0.068),
                    v(0.018, 0.022, 0.013),
                    HIDE,
                    ZERO,
                );
                self.ball(
                    v(0.33, 0.093, s * 0.075),
                    v(0.011, 0.016, 0.007),
                    NOSE,
                    ZERO,
                );
            }
            // Curved whisker fans, not a texture across the face.
            self.tube(
                &[
                    v(0.484, 0.03, 0.),
                    v(0.476, 0.028, s * 0.02),
                    v(0.459, 0.025, s * 0.046),
                    v(0.427, 0.034, s * 0.053),
                ],
                0.0025,
                0.0012,
                LINE,
                ZERO,
            );
            if !self.coarse {
                for k in 0..10 {
                    let f = k as f32 / 9.;
                    let root = v(0.463 + 0.014 * (k % 2) as f32, 0.034 + f * 0.024, s * 0.044);
                    self.tube(
                        &[
                            root,
                            root + v(0.019, f * 0.007, s * 0.021),
                            root + v(0.014 - f * 0.019, f * 0.013 - 0.012, s * 0.041),
                            root + v(
                                0.013 - f * 0.069,
                                f * 0.024 - 0.034,
                                s * (0.056 + f * 0.038),
                            ),
                        ],
                        0.00127,
                        0.00026,
                        HAIR,
                        ZERO,
                    );
                }
            }
            if otter {
                self.sweep(
                    &[
                        [0.218, -0.02, s * 0.047, 0.032, 0.024],
                        [0.188, -0.048, s * 0.082, 0.026, 0.024],
                        [0.143, -0.067, s * 0.096, 0.025, 0.022],
                        [0.159, -0.096, s * 0.079, 0.018, 0.017],
                        [0.205, -0.101, s * 0.049, 0.021, 0.013],
                        [0.226, -0.1, s * 0.046, 0.007, 0.006],
                    ],
                    Z,
                    FLIP,
                    FORE,
                    16,
                );
                self.ball(
                    v(0.207, -0.098, s * 0.052),
                    v(0.029, 0.016, 0.02),
                    FLIP,
                    FORE,
                );
                for toe in -2..=2 {
                    self.ball(
                        v(0.225, -0.099, s * (0.054 + toe as f32 * 0.0067)),
                        v(0.013, 0.009, 0.0041),
                        NOSE,
                        FORE,
                    );
                }
            } else {
                self.sweep(
                    &[
                        [0.189, -0.034, s * 0.072, 0.048, 0.025],
                        [0.158, -0.069, s * 0.112, 0.052, 0.021],
                        [0.093, -0.096, s * 0.161, 0.043, 0.014],
                        [0.025, -0.107, s * 0.182, 0.027, 0.008],
                        [-0.023, -0.109, s * 0.196, 0.003, 0.002],
                    ],
                    Y,
                    FLIP,
                    FORE,
                    20,
                );
            }
            let skip = if otter { 0.078 } else { 0. };
            self.sweep(
                &[
                    [-0.277 + skip, -0.004, s * 0.017, 0.032, 0.026],
                    [-0.345 + skip, -0.009, s * 0.039, 0.032, 0.018],
                    [-0.42 + skip, -0.01, s * 0.056, 0.043, 0.012],
                    [-0.476 + skip, -0.004, s * 0.072, 0.038, 0.007],
                    [-0.503 + skip, 0.002, s * 0.075, 0.004, 0.001],
                ],
                Y,
                FLIP,
                HIND,
                18,
            );
            if !self.coarse {
                for j in -2..=2 {
                    let t = j as f32;
                    let end =
                        v(-0.505 + skip + 0.007 * (2. - t), 0.002, 0.) + z * (0.074 + 0.016 * t);
                    self.tube(
                        &[
                            v(-0.392 + skip, -0.002, s * (0.052 + 0.009 * t)),
                            v(-0.45 + skip, 0.002, s * (0.067 + 0.014 * t)),
                            end,
                        ],
                        0.006,
                        0.002,
                        FLIP,
                        HIND,
                    );
                }
            }
        }
        self.ball(v(0.482, 0.064, 0.), v(0.018, 0.015, 0.024), NOSE, ZERO);
        for s in [-1., 1.] {
            self.ball(
                v(0.497, 0.065, s * 0.01),
                v(0.004, 0.004, 0.006),
                LINE,
                ZERO,
            );
        }
    }

    fn billfish(&mut self) {
        // Flattened, continuous rostrum above a much shorter lower jaw.
        self.sweep(
            &[
                [0.515, 0.018, 0., 0.001, 0.001],
                [0.451, 0.017, 0., 0.006, 0.0025],
                [0.27, 0.011, 0., 0.011, 0.005],
                [0.187, 0.008, 0., 0.014, 0.008],
                [0.136, 0.006, 0., 0.021, 0.014],
                [0.093, 0.006, 0., 0.031, 0.027],
                [0.049, 0.003, 0., 0.04, 0.04],
                [-0.025, 0.003, 0., 0.048, 0.052],
                [-0.115, 0.002, 0., 0.047, 0.054],
                [-0.205, 0.003, 0., 0.032, 0.041],
                [-0.305, 0.002, 0., 0.018, 0.025],
                [-0.359, 0., 0., 0.012, 0.014],
                [-0.404, 0., 0., 0.005, 0.007],
            ],
            Y,
            HIDE,
            ZERO,
            46,
        );
        self.sweep(
            &[
                [0.187, 0.002, 0., 0.001, 0.001],
                [0.13, -0.008, 0., 0.016, 0.006],
                [0.082, -0.018, 0., 0.024, 0.009],
                [0.024, -0.02, 0., 0.03, 0.017],
            ],
            Y,
            PALE,
            JAW,
            16,
        );
        self.sweep(
            &[
                [0.028, 0.035, 0., 0.062, 0.008],
                [0.019, 0.063, 0., 0.042, 0.007],
                [-0.012, 0.101, 0., 0.024, 0.005],
                [-0.048, 0.135, 0., 0.012, 0.003],
                [-0.088, 0.159, 0., 0.0005, 0.0004],
            ],
            Z,
            FIN,
            ZERO,
            22,
        );
        for s in [-1., 1.] {
            self.sweep(
                &[
                    [-0.403, 0., 0., 0.032, 0.01],
                    [-0.402, 0.034 * s, 0., 0.024, 0.007],
                    [-0.424, 0.089 * s, 0., 0.017, 0.005],
                    [-0.46, 0.14 * s, 0., 0.01, 0.003],
                    [-0.497, 0.174 * s, 0., 0.0007, 0.0006],
                ],
                Z,
                FIN,
                ZERO,
                22,
            );
            self.sweep(
                &[
                    [-0.294, 0.017 * s, 0., 0.022, 0.003],
                    [-0.315, 0.034 * s, 0., 0.009, 0.002],
                    [-0.347, 0.042 * s, 0., 0.0005, 0.0005],
                ],
                Z,
                FIN,
                ZERO,
                14,
            );
            self.sweep(
                &[
                    [0.004, -0.01, s * 0.027, 0.023, 0.008],
                    [-0.028, -0.033, s * 0.066, 0.02, 0.007],
                    [-0.087, -0.051, s * 0.102, 0.012, 0.005],
                    [-0.169, -0.062, s * 0.14, 0.001, 0.0005],
                ],
                Y,
                FLIP,
                FORE,
                16,
            );
            self.eye(v(0.074, 0.014, s * 0.031), v(0.19, 0., s), 0.0108);
            self.tube(
                &[
                    v(0.16, 0.002, s * 0.015),
                    v(0.115, -0.003, s * 0.024),
                    v(0.066, -0.006, s * 0.037),
                    v(0.048, -0.003, s * 0.04),
                ],
                0.001,
                0.0014,
                LINE,
                ZERO,
            );
            self.tube(
                &[
                    v(0.034, 0.021, s * 0.039),
                    v(0.022, 0.01, s * 0.045),
                    v(0.018, -0.011, s * 0.044),
                    v(0.031, -0.026, s * 0.036),
                ],
                0.0014,
                0.0022,
                GILL,
                ZERO,
            );
            self.ball(
                v(-0.353, 0.0, s * 0.011),
                v(0.045, 0.0018, 0.006),
                ACCENT,
                ZERO,
            );
        }
        self.sweep(
            &[
                [-0.194, -0.025, 0., 0.027, 0.005],
                [-0.208, -0.058, 0., 0.016, 0.003],
                [-0.246, -0.079, 0., 0.001, 0.0004],
            ],
            Z,
            FIN,
            ZERO,
            16,
        );
    }

    fn cachalot(&mut self) {
        // Blunt asymmetric head, low jaw, followed by a contoured chest. No
        // tall dolphin dorsal fin. The post-hump crenulations follow the spine.
        self.sweep(
            &[
                [0.495, 0.042, 0., 0.012, 0.024],
                [0.49, 0.042, 0., 0.033, 0.057],
                [0.476, 0.044, 0., 0.057, 0.073],
                [0.439, 0.045, 0., 0.068, 0.079],
                [0.364, 0.044, 0., 0.073, 0.084],
                [0.277, 0.039, 0., 0.077, 0.087],
                [0.207, 0.029, 0., 0.082, 0.087],
                [0.157, 0.01, 0., 0.089, 0.093],
                [0.066, 0.004, 0., 0.094, 0.101],
                [-0.044, 0., 0., 0.09, 0.094],
                [-0.154, 0.002, 0., 0.072, 0.08],
                [-0.265, 0.004, 0., 0.05, 0.058],
                [-0.353, 0.001, 0., 0.026, 0.036],
                [-0.42, -0.003, 0., 0.021, 0.023],
                [-0.477, -0.001, 0., 0.011, 0.005],
            ],
            Y,
            HIDE,
            ZERO,
            54,
        );
        self.sweep(
            &[
                [0.449, -0.039, 0., 0.003, 0.004],
                [0.425, -0.044, 0., 0.022, 0.013],
                [0.355, -0.05, 0., 0.027, 0.018],
                [0.264, -0.052, 0., 0.036, 0.024],
                [0.183, -0.045, 0., 0.056, 0.036],
                [0.099, -0.061, 0., 0.04, 0.021],
            ],
            Y,
            CREAM,
            JAW,
            28,
        );
        self.ball(v(0.431, 0.12, -0.026), v(0.013, 0.006, 0.009), NOSE, ZERO);
        self.sweep(
            &[
                [-0.143, 0.064, 0., 0.061, 0.026],
                [-0.168, 0.088, 0., 0.037, 0.015],
                [-0.187, 0.102, 0., 0.02, 0.008],
                [-0.203, 0.103, 0., 0.003, 0.002],
            ],
            Z,
            HIDE,
            ZERO,
            22,
        );
        for i in 0..7 {
            let f = i as f32 / 6.;
            self.ball(
                v(-0.219 - 0.145 * f, 0.066 - 0.034 * f, 0.),
                v(0.021 - 0.01 * f, 0.015 - 0.008 * f, 0.013 - 0.006 * f),
                HIDE,
                ZERO,
            );
        }
        for s in [-1., 1.] {
            self.eye(v(0.194, -0.016, s * 0.073), v(0.02, -0.22, s), 0.0058);
            self.tube(
                &[
                    v(0.427, -0.038, s * 0.017),
                    v(0.355, -0.04, s * 0.023),
                    v(0.269, -0.043, s * 0.032),
                    v(0.211, -0.046, s * 0.034),
                ],
                0.0024,
                0.0013,
                GUM,
                JAW,
            );
            if !self.coarse {
                for k in 0..15 {
                    let t = k as f32 / 14.;
                    let p = v(
                        0.416 - 0.185 * t,
                        -0.037 - 0.009 * t,
                        s * (0.018 + 0.017 * t),
                    );
                    self.tube(&[p, p + Y * 0.005], 0.00195, 0.0003, TOOTH, JAW);
                }
            }
            self.sweep(
                &[
                    [0.143, -0.021, s * 0.057, 0.029, 0.018],
                    [0.117, -0.051, s * 0.085, 0.042, 0.013],
                    [0.064, -0.085, s * 0.103, 0.038, 0.011],
                    [0.016, -0.103, s * 0.124, 0.019, 0.006],
                    [0.003, -0.105, s * 0.133, 0.001, 0.001],
                ],
                Y,
                FLIP,
                FORE,
                20,
            );
            self.sweep(
                &[
                    [-0.441, -0.001, 0., 0.038, 0.017],
                    [-0.44, 0.002, s * 0.033, 0.048, 0.014],
                    [-0.456, 0.003, s * 0.078, 0.047, 0.009],
                    [-0.484, 0.009, s * 0.124, 0.032, 0.006],
                    [-0.519, 0.021, s * 0.157, 0.002, 0.001],
                ],
                Y,
                FIN,
                ZERO,
                26,
            );
        }
    }

    fn deep(&mut self) {
        // The two dental arcades nest on the outer edge of a recessed palate.
        // The esca and its thin filament are animated with the same transfer.
        self.sweep(
            &[
                [0.317, 0.024, 0., 0.04, 0.077],
                [0.25, 0.031, 0., 0.161, 0.153],
                [0.107, 0.022, 0., 0.214, 0.205],
                [-0.043, 0.008, 0., 0.186, 0.187],
                [-0.151, -0.003, 0., 0.117, 0.122],
                [-0.237, -0.021, 0., 0.058, 0.072],
                [-0.317, -0.012, 0., 0.028, 0.042],
                [-0.37, -0.005, 0., 0.012, 0.018],
            ],
            Y,
            HIDE,
            ZERO,
            54,
        );
        self.sweep(
            &[
                [-0.305, -0.016, 0., 0.043, 0.018],
                [-0.368, -0.009, 0., 0.089, 0.013],
                [-0.441, 0.008, 0., 0.135, 0.009],
                [-0.484, 0.015, 0., 0.107, 0.005],
                [-0.506, 0.017, 0., 0.004, 0.001],
            ],
            Z,
            FIN,
            ZERO,
            26,
        );
        self.sweep(
            &[
                [-0.087, 0.134, 0., 0.057, 0.018],
                [-0.129, 0.185, 0., 0.054, 0.009],
                [-0.184, 0.195, 0., 0.018, 0.005],
                [-0.216, 0.201, 0., 0.001, 0.001],
            ],
            Z,
            FIN,
            ZERO,
            18,
        );
        self.ball(v(0.298, -0.021, 0.), v(0.077, 0.134, 0.173), GUM, ZERO);
        self.sweep(
            &[
                [0.415, -0.105, 0., 0.012, 0.013],
                [0.391, -0.122, 0., 0.109, 0.039],
                [0.306, -0.135, 0., 0.172, 0.062],
                [0.189, -0.113, 0., 0.194, 0.082],
                [0.066, -0.116, 0., 0.133, 0.065],
            ],
            Y,
            HIDE,
            JAW,
            36,
        );
        for sign in [-1., 1.] {
            let top = |t: f32| {
                v(
                    0.374 - 0.143 * t * t,
                    0.111 - 0.158 * t.powi(2),
                    sign * 0.184 * t,
                )
            };
            let low = |t: f32| {
                v(
                    0.412 - 0.181 * t * t,
                    -0.093 + 0.041 * t * t,
                    sign * 0.184 * t,
                )
            };
            for g in [ZERO, JAW] {
                let row = (0..=14)
                    .map(|j| {
                        let t = j as f32 / 14.;
                        if g == ZERO {
                            top(t)
                        } else {
                            low(t)
                        }
                    })
                    .collect::<Vec<_>>();
                self.tube(&row, 0.018, 0.014, HIDE, g);
            }
            for k in 0..13 {
                let t = (k as f32 + 0.33) / 13.;
                let b = top(t);
                let q = low((t + 0.032).min(0.986));
                let len = (1. - t * t) * (0.052 + 0.034 * (k as f32 * 5.6).cos().abs());
                self.tube(
                    &[
                        b,
                        b + v(0.003, -len * 0.64, -0.004 * sign),
                        b + v(-0.016, -len, -0.008 * sign),
                    ],
                    0.006,
                    0.0006,
                    TOOTH,
                    ZERO,
                );
                self.tube(
                    &[
                        q,
                        q + v(-0.003, len * 0.62, -sign * 0.004),
                        q + v(-0.023, len * 1.1, -sign * 0.009),
                    ],
                    0.0053,
                    0.00045,
                    TOOTH,
                    JAW,
                );
            }
            self.eye(
                v(0.239, 0.116, sign * 0.131),
                v(0.66, 0.18, sign * 0.75),
                0.037,
            );
            self.sweep(
                &[
                    [0.08, 0.008, 0.165 * sign, 0.054, 0.03],
                    [-0.015, -0.063, 0.234 * sign, 0.087, 0.017],
                    [-0.101, -0.121, 0.273 * sign, 0.071, 0.009],
                    [-0.163, -0.163, 0.294 * sign, 0.004, 0.001],
                ],
                Y,
                FLIP,
                FORE,
                20,
            );
            if !self.coarse {
                for i in 0..9 {
                    let t = i as f32 / 8.;
                    let a = v(0.213 - 0.266 * t, -0.156, 0.08 * sign);
                    self.tube(
                        &[
                            a,
                            a + v(0.002, -0.064, 0.018 * sign),
                            a + v(-0.019, -0.112 + 0.03 * (23. * t).cos(), 0.027 * sign),
                        ],
                        0.005,
                        0.001,
                        HIDE,
                        TENDRIL,
                    );
                }
            }
        }
        let lure = v(0.442, 0.316, 0.);
        self.tube(
            &[
                v(0.144, 0.18, 0.),
                v(0.163, 0.349, 0.),
                v(0.245, 0.434, 0.),
                v(0.366, 0.432, 0.),
                v(0.424, 0.39, 0.),
                lure,
            ],
            0.013,
            0.005,
            HIDE,
            LURE,
        );
        self.ball(lure, v(0.029, 0.038, 0.029), LAMP, LURE);
    }

    fn chelonian(&mut self) {
        let leather = self.kind == Leatherback;
        let hawk = self.kind == Hawksbill;
        let w = if leather {
            0.208
        } else if hawk {
            0.224
        } else {
            0.255
        };
        let back = if leather { -0.453 } else { -0.39 };
        let shell = |a: f32, t: f32| {
            let (s, c) = a.sin_cos();
            let rr = 1. - 0.076 * (1. - c) * 0.5;
            let ridge = if leather {
                // Keels run the length of the carapace. Evaluating across
                // the actual width keeps the crown continuous at t = 0.
                1. + 0.052 * (10.5 * s * t * rr).cos().powi(8)
            } else {
                1.
            };
            let lip = if hawk {
                1. + 0.035 * (25. * a).cos() * t.powi(6)
            } else {
                1.
            };
            let x = (0.275 + back) * 0.5 + (0.275 - back) * 0.5 * c * t * lip;
            let z = w * s * t * rr * lip;
            let y = 0.178 * (1. - t * t).max(0.).powf(0.69) * ridge + 0.008 * c * t - 0.03;
            v(x, y, z)
        };
        let first = self.mesh.verts.len();
        let steps = if self.tiny {
            5
        } else if self.coarse {
            9
        } else {
            31
        };
        let sides = if self.tiny {
            15
        } else if self.coarse {
            31
        } else {
            112
        };
        for j in 0..=steps {
            let t = (j as f32 / steps as f32).max(0.0001);
            for i in 0..sides {
                let a = i as f32 * TAU / sides as f32;
                let u = shell(a + 0.002, t) - shell(a - 0.002, t);
                let h = shell(a, (t + 0.001).min(1.)) - shell(a, t - 0.001);
                self.point(shell(a, t), u.cross(h), SHELL, ZERO, t);
            }
        }
        self.link(first, steps, sides);
        self.ball(
            v((0.275 + back) * 0.5, -0.033, 0.),
            v((0.275 - back) * 0.49, 0.062, w * 0.935),
            CREAM,
            ZERO,
        );
        let edge = (0..=sides)
            .map(|i| shell(TAU * i as f32 / sides as f32, 0.993))
            .collect::<Vec<_>>();
        self.tube(&edge, 0.011, 0.011, RIM, ZERO);
        // Neck, brow and hooked upper beak.
        self.sweep(
            &[
                [0.463, 0.041, 0., 0.014, 0.011],
                [0.411, 0.032, 0., 0.055, 0.056],
                [0.352, 0.007, 0., 0.048, 0.041],
                [0.273, -0.015, 0., 0.035, 0.037],
                [0.183, -0.018, 0., 0.067, 0.051],
            ],
            Y,
            HIDE,
            ZERO,
            28,
        );
        self.ball(v(0.408, 0.031, 0.), v(0.077, 0.059, 0.064), HIDE, ZERO);
        let snout = if hawk { 0.515 } else { 0.498 };
        self.sweep(
            &[
                [snout, if hawk { -0.01 } else { 0.017 }, 0., 0.003, 0.004],
                [0.487, 0.029, 0., 0.024, 0.019],
                [0.455, 0.034, 0., 0.043, 0.031],
                [0.422, 0.032, 0., 0.053, 0.039],
            ],
            Y,
            PALE,
            ZERO,
            18,
        );
        self.ball(v(0.444, 0.004, 0.), v(0.047, 0.024, 0.042), CREAM, JAW);
        self.tube(
            &[
                v(back + 0.07, -0.053, 0.),
                v(back - 0.014, -0.044, 0.),
                v(back - 0.062, -0.042, 0.),
            ],
            0.019,
            0.002,
            HIDE,
            ZERO,
        );
        for s in [-1., 1.] {
            self.eye(v(0.442, 0.042, s * 0.054), v(0.28, 0.07, s), 0.0127);
            self.ball(
                v(0.48, 0.044, s * 0.012),
                v(0.005, 0.004, 0.003),
                NOSE,
                ZERO,
            );
            self.tube(
                &[
                    v(0.49, 0.016, 0.),
                    v(0.478, 0.013, s * 0.033),
                    v(0.45, 0.009, s * 0.044),
                    v(0.419, 0.008, s * 0.059),
                ],
                0.002,
                0.0015,
                LINE,
                JAW,
            );
            let reach = if leather {
                1.22
            } else if hawk {
                0.94
            } else {
                1.
            };
            self.sweep(
                &[
                    [0.19, -0.029, s * 0.064, 0.05, 0.03],
                    [0.211, -0.059, s * 0.141, 0.068, 0.031],
                    [0.21, -0.086, s * 0.228, 0.078, 0.021],
                    [0.172, -0.092, s * 0.31 * reach, 0.074, 0.015],
                    [0.092, -0.081, s * 0.409 * reach, 0.059, 0.012],
                    [-0.011, -0.068, s * 0.483 * reach, 0.031, 0.008],
                    [-0.081, -0.061, s * 0.512 * reach, 0.001, 0.001],
                ],
                Y,
                FLIP,
                FORE,
                26,
            );
            self.sweep(
                &[
                    [-0.23, -0.052, s * 0.087, 0.042, 0.024],
                    [-0.282, -0.063, s * 0.154, 0.062, 0.016],
                    [-0.353, -0.081, s * 0.191, 0.05, 0.012],
                    [-0.404, -0.083, s * 0.208, 0.023, 0.006],
                    [-0.434, -0.075, s * 0.225, 0.002, 0.001],
                ],
                Y,
                FLIP,
                HIND,
                16,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn swim_envelopes_and_meshes_agree() {
        for k in super::super::ALL {
            let mut count = usize::MAX;
            for level in 0..3 {
                let m = tier(k, level > 0, level == 2);
                assert!(m.idx.len() < count);
                count = m.idx.len();
                assert!(m.radius <= k.radius(), "{k:?} {}", m.radius);
                assert!(m.idx.len() > 550 && m.idx.len() % 3 == 0);
                assert!(m
                    .verts
                    .iter()
                    .all(|v| V::from(v.pos).is_finite() && V::from(v.nrm).is_normalized()));
                for f in m.idx.chunks_exact(3) {
                    let [a, b, c] = [0, 1, 2].map(|i| m.verts[f[i] as usize]);
                    assert!(a.uv[0] == b.uv[0] && a.uv[0] == c.uv[0]);
                    assert!(a.flex == b.flex && a.flex == c.flex);
                }
                eprintln!(
                    "{k:?} lod {level}: {} triangles, bound {:0.3}",
                    m.idx.len() / 3,
                    m.radius
                );
            }
        }
    }
}
