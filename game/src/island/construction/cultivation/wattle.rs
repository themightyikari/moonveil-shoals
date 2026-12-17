use super::*;

impl Yard<'_> {
    fn weave(&mut self, k: usize) {
        let gate = k == 177;
        let height = size(k).y - 0.106;
        let screen = k == 180;
        let wall = k == 181;
        let swing = gate && self.open;
        let span = if gate { 0.663 } else { 0.781 };
        let hinge = -X * span;
        let across = if swing { Z } else { X };
        let front = across.cross(Y);
        let at = |x: f32, y: f32, z: f32| hinge + across * (x + span) + Y * y + front * z;
        for x in [-0.772, 0.772] {
            self.rod(
                vec3(x, -0.22, 0.),
                vec3(x, height + 0.061, 0.),
                0.061,
                WALNUT,
            );
            self.tube(
                vec3(x, height + 0.06, 0.),
                vec3(x, height + 0.105, 0.),
                0.064,
                0.024,
                CANE,
                WOOD_GRAIN,
                8,
            );
            for t in [0.16, 0.88] {
                self.lash(vec3(x, height * t, 0.), 0.072)
            }
        }
        let low = if gate { 0.088 } else { 0.012 };
        if gate {
            for t in [0.145, 0.866] {
                self.metal(
                    vec3(-0.796, height * t, 0.),
                    vec3(-0.657, height * t, 0.),
                    0.045,
                    IRON,
                );
                self.metal(
                    hinge + Y * (height * t - 0.058),
                    hinge + Y * (height * t + 0.058),
                    0.067,
                    COPPER,
                );
            }
            for x in [-span, span] {
                self.rod(at(x, low, 0.), at(x, height, 0.), 0.051, WOOD);
                self.lash(at(x, height - 0.1, 0.), 0.066)
            }
            self.board(
                at(-span, low, -0.062),
                at(span, height, -0.062),
                0.056,
                0.071,
                WOOD,
            );
            self.metal(
                at(span - 0.219, 0.706, 0.095),
                at(span + 0.107, 0.706, 0.095),
                0.025,
                IRON,
            );
            self.metal(
                at(span - 0.194, 0.706, 0.066),
                at(span - 0.194, 0.706, 0.148),
                0.032,
                COPPER,
            );
            self.rod(
                at(span - 0.19, 0.706, 0.146),
                at(span - 0.055, 0.706, 0.146),
                0.025,
                CANE,
            )
        }
        for y in [low, height] {
            self.rod(at(-span, y, 0.), at(span, y, 0.), 0.036, WOOD);
        }
        if wall {
            for i in 0..15 {
                let x = i as f32 * 0.102 - 0.715;
                let top = height + 0.047 + 0.033 * (23. * x).sin();
                self.board(
                    at(x, -0.147, 0.),
                    at(x, top, 0.),
                    0.098,
                    0.049,
                    if i % 3 == 1 { WALNUT } else { WOOD },
                );
            }
            self.rod(at(-span, 0.24, 0.054), at(span, 0.24, 0.054), 0.025, CANE);
            return;
        }
        if k == 182 {
            for v in [1., -1.] {
                for i in -4..=4 {
                    let x = i as f32 * 0.334;
                    let y0 = (-span - x).max(-height * 0.5);
                    let y1 = (span - x).min(height * 0.5);
                    self.tie(
                        at(x + y0, height * 0.5 + y0 * v, v * 0.017),
                        at(x + y1, height * 0.5 + y1 * v, v * 0.017),
                        0.013,
                        TWINE,
                    )
                }
            }
            for i in 0..4 {
                let x = 0.41 * i as f32 - 0.613;
                self.lash(at(x, height, 0.), 0.044)
            }
            return;
        }
        for i in 1..8 {
            let x = span * (i as f32 * 0.25 - 1.);
            self.rod(
                at(x, low - 0.04, 0.),
                at(x, height + 0.027, 0.),
                0.026,
                WALNUT,
            );
        }
        // Paired reeds weave alternately around each stake. A coloured
        // border crossing the ends makes even an open gate easy to read.
        let rows = if screen {
            19
        } else if k == 175 {
            8
        } else {
            14
        };
        for i in 0..rows {
            let y = low + (height - low) * (i as f32 + 0.5) / rows as f32;
            let r = if screen { 0.027 } else { 0.031 };
            let tone = match i {
                _ if gate && (i == 1 || i == rows - 2) => BLUE,
                _ if screen && i % 4 == 2 => CLAY,
                _ => CANE * (0.71 + 0.23 * (i as f32 * 4.81).sin()),
            };
            let point = |j: usize| {
                at(
                    span * (j as f32 * 0.25 - 1.),
                    y + 0.007 * (j as f32 + 2. * y).cos(),
                    if (i + j) % 2 == 0 { 0.047 } else { -0.047 },
                )
            };
            for j in 0..8 {
                let a = point(j);
                let b = point(j + 1);
                self.tube(a, b, r, r * 0.96, tone, WOOD_GRAIN, 5)
            }
        }
    }

    fn hoop(&mut self) {
        for i in 0..5 {
            let z = i as f32 * 0.371 - 0.742;
            let bend = |j: usize| {
                let a = PI * j as f32 / 12.;
                vec3(0.74 * a.cos(), 0.32 + 0.953 * a.sin(), z)
            };
            for x in [-0.74, 0.74] {
                self.rod(vec3(x, -0.127, z), vec3(x, 0.33, z), 0.036, WALNUT);
                self.lash(vec3(x, 0.292, z), 0.047)
            }
            for j in 0..12 {
                let p = bend(j);
                self.rod(p, bend(j + 1), 0.024, CANE);
                if i == 0 && j % 3 == 0 {
                    self.rod(p, p + Z * 1.49, 0.016, WOOD)
                }
                if i < 4 {
                    // Fine mesh skirt over the arch, open ends.
                    let n = bend(j + 1);
                    let run = Z * 0.371;
                    self.tie(p, n + run, 0.005, TWINE);
                    self.tie(n, p + run, 0.005, TWINE);
                }
            }
        }
    }

    fn canopy(&mut self) {
        let ridge = |x: f32, z: f32| vec3(x, 1.828 + 0.112 * x + 0.218 * x * x + 0.041 * z * z, z);
        for s in [-1., 1.] {
            let start = ridge(0.744 * s, -0.745);
            let end = ridge(0.744 * s, 0.745);
            self.rod(start, end, 0.039, WALNUT);
            for p in [start, end] {
                self.rod(p.with_y(-0.191), p + Y * 0.061, 0.043, WALNUT);
                self.lash(p - Y * 0.032, 0.055);
                self.rod(p - Y * 0.358, p - X * 0.311 * s - Y * 0.095, 0.032, WOOD)
            }
        }
        for i in 0..12 {
            let x = i as f32 * 0.124 - 0.744;
            let tone = if matches!(i, 0 | 3 | 8 | 11) {
                BLUE
            } else {
                CANE.lerp(SHELL, 0.72)
            };
            self.sheet(
                ridge(x, -0.744),
                ridge(x, 0.744),
                ridge(x + 0.124, 0.744),
                ridge(x + 0.124, -0.744),
                tone,
                ROPE,
            );
            for s in [-1., 1.] {
                let p = ridge(x, s * 0.744);
                let q = ridge(x + 0.124, s * 0.744);
                self.tie(p, q, 0.014, TWINE);
                self.sheet(p, q, q - Y * 0.065, p - Y * 0.065, tone * 0.87, ROPE);
                for j in 0..3 {
                    let a = p.lerp(q, (j as f32 + 0.5) / 3.) - Y * 0.056;
                    self.tie(a, a - Y * (0.099 + 0.025 * (j as f32)), 0.008, TWINE)
                }
            }
        }
    }

    fn apiary(&mut self) {
        for s in [-1., 1.] {
            for t in [-1., 1.] {
                self.post(0.266 * s, 0.248 * t, -0.136, 0.363, 0.056, WOOD)
            }
            self.rod(
                vec3(0.396 * s, 0.288, 0.),
                vec3(0.396 * s, 1.108, 0.),
                0.039,
                WALNUT,
            );
            self.lash(vec3(0.396 * s, 1.054, 0.), 0.048);
            let a = vec3(0.487 * s, 1.024, -0.423);
            let b = vec3(0., 1.416, -0.423);
            for j in 0..6 {
                let q = a.lerp(b, j as f32 / 6.);
                let v = b - a;
                self.sheet(
                    q,
                    q + Z * 0.846,
                    q + Z * 0.846 + v * 0.185,
                    q + v * 0.185,
                    CANE * (0.85 + 0.19 * (j as f32).sin()),
                    WOOD_GRAIN,
                );
                self.rod(q, q + Z * 0.846, 0.014, TWINE)
            }
        }
        self.rod(
            vec3(0., 1.404, -0.452),
            vec3(0., 1.404, 0.452),
            0.039,
            WALNUT,
        );
        self.board(
            vec3(-0.429, 0.346, 0.),
            vec3(0.429, 0.346, 0.),
            0.692,
            0.066,
            WOOD,
        );
        for i in 0..14 {
            let t = i as f32 / 13.;
            let r = 0.32 * (1. - 0.73 * t * t).sqrt();
            let a = Y * (0.38 + 0.047 * i as f32);
            self.tube(
                a,
                a + Y * 0.044,
                r,
                r * 0.998,
                CANE * (0.92 + 0.21 * (i as f32 * 5.).sin()),
                ROPE,
                16,
            );
            self.rim(a + Y * 0.026, r + 0.002, 0.009, TWINE)
        }
        self.orb(Y * 0.988, vec3(0.208, 0.135, 0.208), CANE, ROPE);
        self.orb(
            vec3(0., 0.462, 0.317),
            vec3(0.094, 0.057, 0.018),
            CHAR,
            BAKED,
        );
        self.board(
            vec3(-0.142, 0.408, 0.374),
            vec3(0.142, 0.408, 0.374),
            0.136,
            0.032,
            WOOD,
        );
        for i in 0..5 {
            let x = (i as f32 - 2.) * 0.095;
            self.tie(vec3(x, 0.399, -0.323), vec3(x, 1., -0.162), 0.009, TWINE)
        }
    }

    pub(super) fn enclosure(&mut self, k: usize) {
        match k {
            178 => self.hoop(),
            179 => self.canopy(),
            183 => self.apiary(),
            184 => {
                let h = Y * 0.212;
                for f in [-1., 1.] {
                    for g in [-1., 1.] {
                        self.post(0.611 * f, 0.181 * g, -0.131, 0.291, 0.101, WALNUT)
                    }
                }
                self.crate_box(h, 0.73, 0.269, 0.306, WOOD);
                self.tap(vec3(0., 0.475, 0.306));
                if self.water > 0.005 {
                    let p = h + Y * (0.026 + 0.261 * self.water);
                    self.sheet(
                        p - X * 0.72 - Z * 0.25,
                        p - X * 0.72 + Z * 0.25,
                        p + X * 0.72 + Z * 0.25,
                        p + X * 0.72 - Z * 0.25,
                        AQUA,
                        POLISHED,
                    )
                }
            }
            _ => self.weave(k),
        }
    }
}
