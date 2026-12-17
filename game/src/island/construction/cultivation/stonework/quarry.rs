use super::*;
impl Yard<'_> {
    pub(super) fn rack_base(&mut self, w: f32, h: f32, d: f32) {
        for s in [-1., 1.] {
            for t in [-1., 1.] {
                let a = vec3(s * (w - 0.097), 0., t * (d - 0.091));
                self.board(a, a + Y * h, 0.115, 0.115, WALNUT);
                self.steel(a + Y * 0.071, vec3(0.131, 0.135, 0.132), ANVIL);
                self.rivet(a + Y * 0.081 + t * Z * 0.064, t * Z, 0.026);
            }
            self.board(
                vec3(-w, h - 0.121, d * s * 0.78),
                vec3(w, h - 0.121, d * s * 0.78),
                0.095,
                0.126,
                WOOD,
            );
            self.board(
                vec3((w - 0.094) * s, h - 0.24, -d + 0.1),
                vec3((w - 0.094) * s, h - 0.24, d - 0.1),
                0.089,
                0.083,
                WOOD,
            );
            for x in [w - 0.095, -w + 0.095] {
                self.rivet(vec3(x, h - 0.126, s * (d * 0.78 + 0.046)), Z * s, 0.034);
            }
        }
        for j in 0..5 {
            let p = Y * (h - 0.038) + Z * (d * 0.4 * (j as f32 - 2.));
            self.board(
                p - X * w,
                p + X * w,
                d * 0.4 - 0.005,
                0.075,
                WOOD * (0.9 + 0.09 * (j as f32 * 3.7).cos()),
            );
        }
    }
    fn scree_bed(&mut self, p: Vec3, sx: f32, sz: f32, n: usize, hot: bool) {
        for i in 0..n {
            let phase = i as f32 * 2.39996 + self.seed;
            let (a, b) = phase.sin_cos();
            let k = (i as f32 / n as f32).sqrt();
            let radius = 0.088 + 0.036 * (phase * 5.).sin();
            let q = p + vec3(a * k * sx, 0.085 * (1. - k * k), b * k * sz);
            let hot = hot && i % 3 != 0;
            let color = if hot {
                FIRE * (1.29 - 0.89 * k)
            } else if i % 5 == 0 {
                COPPER
            } else if i % 9 == 0 {
                STEEL
            } else {
                BASALT * (0.49 + 0.15 * b)
            };
            let d = vec3(a, 0.27 * b, b).normalize();
            let x = Y.cross(d).normalize();
            self.chamfer(
                q,
                [x, d.cross(x), d],
                vec3(2.06, 1.61, 1.8) * radius,
                color,
                0.57 * radius,
                if hot { EMBER } else { BAKED },
            )
        }
    }
    fn furnace(&mut self) {
        self.tube(O, Y * 0.16, 0.907, 0.89, BASALT, BAKED, 20);
        // Firebrick courses step inwards to form a real throat. The lower
        // courses leave the mouth open and follow the arch of its eyebrow.
        for j in 0..9 {
            let p = Y * (0.246 + j as f32 * 0.171);
            let radius = 0.863 - (j as f32 - 4.).max(0.) * 0.083;
            for i in 0..16 {
                let a = TAU * (i as f32 + 0.5 * (j % 2) as f32) / 16.;
                let point = |t: f32, r: f32| vec3(t.sin() * r, 0., t.cos() * r) + p;
                if a.cos() > 0.72 && (j < 3 || (j == 3 && a.cos() > 0.91)) {
                    continue;
                }
                let x = a + 0.192;
                let y = a - 0.192;
                let inner = radius - 0.179;
                let c = if j == 0 || j == 6 {
                    BASALT
                } else if j == 4 {
                    CHALK * 0.73
                } else {
                    CLAY * (0.82 + 0.26 * (a * 11. + j as f32 * 1.21).cos())
                };
                self.wedge(
                    [
                        point(x, inner),
                        point(x, radius),
                        point(y, radius),
                        point(y, inner),
                    ],
                    Y * 0.0855,
                    c,
                )
            }
        }
        self.spring(
            vec3(0., 0.459, 0.694),
            X,
            Y,
            Z * 0.143,
            0.372,
            0.326,
            0.149,
            PI,
            9,
            CHALK,
        );
        for s in [-1., 1.] {
            self.hewn(
                vec3(s * 0.454, 0.302, 0.665),
                vec3(0.164, 0.298, 0.332),
                CHALK,
            );
        }
        self.hewn(Y * 0.139 + Z * 0.53, vec3(0.811, 0.103, 0.63), BLACK);
        self.scree_bed(Y * 0.231 + Z * 0.484, 0.251, 0.196, 17, true);
        for i in 0..7 {
            let p = vec3(0.091 * (i as f32 - 3.), 0.26, 0.605);
            self.tube(
                p,
                p + Y * (0.16 + 0.118 * (i as f32 * 3.33).sin()) - Z * 0.055,
                0.065,
                0.008,
                FIRE * 1.5,
                EMBER,
                7,
            );
            self.metal(
                p - Y * 0.064 + Z * 0.176,
                p + Y * 0.213 + Z * 0.176,
                0.019,
                ANVIL,
            );
        }
        self.metal(
            vec3(-0.37, 0.408, 0.786),
            vec3(0.37, 0.408, 0.786),
            0.021,
            STEEL,
        );
        self.pottery(
            O,
            &[
                (1.663, 0.535),
                (1.84, 0.4),
                (1.95, 0.369),
                (2.14, 0.344),
                (2.15, 0.446),
                (2.25, 0.45),
                (2.25, 0.275),
                (1.56, 0.253),
            ],
            BASALT * 1.38,
        );
        self.band(Y * 1.881, 0.41, 0.046, BRASS);
        self.rim(Y * 0.821, 0.89, 0.086, ANVIL);
        self.rim(Y * 1.372, 0.654, 0.059, ANVIL);
        self.seal(Y * 1.097 + Z * 0.814, Z, 0.132);
    }
    pub(super) fn wheelset(&mut self, p: Vec3, r: f32, n: Vec3, wooden: bool) {
        let (x, y) = Self::frame(n);
        self.loop_iron(
            p,
            x * r,
            y * r,
            r * 0.086,
            if wooden { WALNUT } else { STEEL },
            20,
        );
        self.loop_iron(p, x * r * 1.064, y * r * 1.064, r * 0.046, ANVIL, 20);
        for i in 0..4 {
            let (a, b) = (PI * i as f32 * 0.25).sin_cos();
            let t = (x * a + y * b) * r;
            if wooden {
                self.board(p - t, p + t, 0.047, 0.047, WOOD)
            } else {
                self.metal(p - t, p + t, r * 0.058, STEEL)
            }
        }
        self.tube(
            p - n * 0.037,
            p + n * 0.04,
            r * 0.27,
            r * 0.22,
            ANVIL,
            POLISHED,
            10,
        );
        self.rivet(p + n * 0.04, n, r * 0.161);
    }
    fn saw(&mut self) {
        self.rack_base(0.852, 0.774, 0.498);
        for s in [-1., 1.] {
            let p = X * 0.753 * s;
            self.post(p.x, 0., 0.77, 1.471, 0.094, WALNUT);
            self.board(p + Y * 1.436, p + Y * 1.436 - Z * 0.38, 0.09, 0.094, WALNUT);
            self.steel(p + Y * 1.172, vec3(0.152, 0.219, 0.142), ANVIL);
            self.board(p + Y * 0.776 + Z * 0.425, p + Y * 1.226, 0.071, 0.081, WOOD);
        }
        self.board(
            vec3(-0.866, 1.445, -0.372),
            vec3(0.866, 1.445, -0.372),
            0.116,
            0.103,
            WOOD,
        );
        self.metal(vec3(-1.084, 1.18, 0.), vec3(1.051, 1.18, 0.), 0.042, ANVIL);
        self.wheelset(vec3(1.003, 1.18, 0.), 0.251, X, false);
        self.metal(vec3(-1.04, 1.18, 0.), vec3(-1.04, 0.98, 0.), 0.031, STEEL);
        self.rod(vec3(-1.04, 0.98, 0.), vec3(-1.145, 0.98, 0.), 0.045, WOOD);
        let p = Y * 1.18;
        self.tube(
            p - X * 0.022,
            p + X * 0.022,
            0.298,
            0.298,
            STEEL,
            POLISHED,
            32,
        );
        for i in 0..24 {
            let (a, b) = (TAU * i as f32 / 24.).sin_cos();
            let t = Y * a + Z * b;
            let d = Z * a - Y * b;
            self.chamfer(
                p + t * 0.298,
                [X, t, d],
                vec3(0.051, 0.062, 0.059),
                CHALK,
                0.006,
                POLISHED,
            )
        }
        self.tube(
            p - X * 0.05,
            p + X * 0.05,
            0.174,
            0.174,
            ANVIL,
            POLISHED,
            24,
        );
        self.tube(p - X * 0.06, p + X * 0.06, 0.12, 0.12, BRASS, POLISHED, 12);
        for s in [-1., 1.] {
            self.hewn(
                vec3(s * 0.293, 0.843, 0.215),
                vec3(0.536, 0.138, 0.396),
                BASALT * 1.29,
            );
            self.steel(
                vec3(s * 0.623, 0.805, 0.119),
                vec3(0.06, 0.066, 0.681),
                ANVIL,
            );
        }
    }
    fn hoist(&mut self) {
        for s in [-1., 1.] {
            let x = s * 1.103;
            let foot = X * x;
            self.board(
                foot - Z * 0.76 + Y * 0.097,
                foot + Z * 0.76 + Y * 0.097,
                0.26,
                0.19,
                WALNUT,
            );
            self.post(x, 0., 0.16, 2.34, 0.192, WOOD);
            self.steel(foot + Y * 0.33, vec3(0.214, 0.214, 0.215), ANVIL);
            for t in [-1., 1.] {
                self.board(
                    foot + Y * 0.19 + Z * (0.64 * t),
                    foot + Y * 1.121,
                    0.112,
                    0.112,
                    WALNUT,
                );
                self.board(
                    foot + Y * 1.74 + Z * (0.082 * t),
                    foot - X * s * 0.495 + Y * 2.317 + Z * (0.082 * t),
                    0.089,
                    0.093,
                    WALNUT,
                );
                self.rivet(foot + Y * 0.119 + Z * (0.762 * t), Z * t, 0.063);
            }
            self.steel(foot + Y * 2.325, vec3(0.228, 0.27, 0.232), ANVIL);
            self.seal(foot + Y * 2.342 + Z * 0.121, Z, 0.091);
        }
        self.board(
            vec3(-1.32, 2.366, 0.),
            vec3(1.32, 2.366, 0.),
            0.19,
            0.227,
            WOOD,
        );
        self.steel(Y * 2.239, vec3(2.024, 0.069, 0.132), ANVIL);
        let p = X * 0.144 + Y * 2.129;
        self.steel(p, vec3(0.465, 0.198, 0.226), ANVIL);
        for s in [-1., 1.] {
            self.wheelset(p + Z * (s * 0.152), 0.117, Z * s, false)
        }
        self.chain(p - Y * 0.095, p - Y * 0.965, 0.0, 0.107);
        self.chain(
            p - X * 0.173 - Y * 0.095,
            p - Y * 1.67 - X * 0.173,
            0.0,
            0.088,
        );
        self.loop_iron(p - Y * 1.074, X * 0.068, Y * 0.116, 0.021, BRASS, 12);
        for s in [-1., 1.] {
            self.tie(p - Y * 1.173, p - Y * 1.604 + s * X * 0.436, 0.019, TWINE);
            self.loop_iron(
                p - Y * 1.637 + s * X * 0.436,
                X * 0.055,
                Y * 0.071,
                0.014,
                ANVIL,
                10,
            );
        }
        self.board(
            p - Y * 1.72 - X * 0.509,
            p - Y * 1.72 + X * 0.509,
            0.335,
            0.082,
            WALNUT,
        );
        self.hewn(p - Y * 1.573, vec3(0.568, 0.21, 0.292), BASALT * 1.45);
        self.metal(vec3(1.139, 1.22, 0.), vec3(1.21, 1.22, 0.), 0.055, STEEL);
        self.wheelset(vec3(1.243, 1.22, 0.), 0.368, X, true);
    }
    pub(super) fn quarry(&mut self, k: usize) {
        match k {
            220 => {
                for s in [-1., 1.] {
                    for t in [-1., 1.] {
                        let a = vec3(s * 0.62, 0.047, t * 0.487);
                        let b = vec3(a.x, 0.918, -a.z);
                        self.board(a, b, 0.121, 0.116, WOOD);
                        self.steel(a + Y * 0.057, vec3(0.123, 0.158, 0.171), ANVIL)
                    }
                    let a = X * 0.62 * s + Y * 0.458;
                    self.tube(
                        a - X * 0.088,
                        a + X * 0.084,
                        0.086,
                        0.086,
                        ANVIL,
                        POLISHED,
                        10,
                    );
                    self.rivet(a + X * 0.081 * s, X * s, 0.052);
                    for j in 0..3 {
                        let p =
                            Y * (0.501 + j as f32 * 0.14) + Z * ((0.062 + j as f32 * 0.153) * s);
                        self.board(p - X * 0.93, p + X * 0.93, 0.131, 0.095, WALNUT);
                    }
                }
                self.hewn(Y * 0.852, vec3(1.014, 0.475, 0.499), BASALT * 1.37);
                for x in [-0.314, 0.314] {
                    self.loop_iron(X * x + Y * 0.754, Y * 0.325, Z * 0.309, 0.017, BRASS, 14);
                }
            }
            221 => self.saw(),
            222 => self.furnace(),
            223 => {
                for s in [-1., 1.] {
                    for t in [-1., 1.] {
                        self.post(0.823 * s, 0.421 * t, 0.003, 1.591, 0.089, WALNUT);
                        self.steel(
                            vec3(0.823 * s, 0.098, 0.421 * t),
                            vec3(0.106, 0.182, 0.106),
                            ANVIL,
                        )
                    }
                }
                for layer in 0..4 {
                    let y = 0.238 + layer as f32 * 0.363;
                    for j in -2..=2 {
                        let p = vec3(0., y, j as f32 * 0.176);
                        self.board(p - X * 0.904, p + X * 0.904, 0.165, 0.079, WOOD)
                    }
                    for j in -2..=2 {
                        for s in [-1., 1.] {
                            if (j + 2 + layer * 7) % 6 == 0 && s > 0. {
                                continue;
                            }
                            let p = vec3(j as f32 * 0.289, y + 0.113, 0.184 * s);
                            self.hewn(
                                p,
                                vec3(0.266, 0.14, 0.335),
                                CLAY * (0.83 + layer as f32 * 0.07),
                            )
                        }
                    }
                }
            }
            224 => self.hoist(),
            225 | 226 => {
                let cart = k == 226;
                let y = if cart { 0.563 } else { 0.245 };
                let a = if cart { 0.556 } else { 0.783 };
                if cart {
                    self.metal(vec3(0., 0.268, -0.49), vec3(0., 0.268, 0.49), 0.042, ANVIL);
                    for s in [-1., 1.] {
                        self.wheelset(vec3(0., 0.268, 0.491 * s), 0.239, Z * s, true);
                        self.steel(vec3(0., 0.37, s * 0.24), vec3(0.118, 0.306, 0.132), ANVIL);
                        self.steel(
                            vec3(0.586, 0.465, s * 0.213),
                            vec3(0.065, 0.102, 0.099),
                            BRASS,
                        );
                        self.board(
                            vec3(-0.412, 0.025, s * 0.246),
                            vec3(-0.219, 0.44, s * 0.212),
                            0.067,
                            0.074,
                            WALNUT,
                        );
                        self.rod(
                            vec3(0.727, 0.465, s * 0.213),
                            vec3(0.954, 0.465, s * 0.213),
                            0.06,
                            WALNUT,
                        );
                        self.board(
                            vec3(-0.431, 0.468, 0.213 * s),
                            vec3(0.949, 0.468, 0.213 * s),
                            0.084,
                            0.082,
                            WOOD,
                        )
                    }
                } else {
                    self.rack_base(0.828, 0.343, 0.512);
                }
                let p = Y * y;
                self.steel(p, vec3(a * 2., 0.094, 0.698), ANVIL);
                for s in [-1., 1.] {
                    let d = Z * (s * 0.395);
                    let x = X * (s * a * 0.951);
                    for i in 0..4 {
                        let q = p + Y * (0.102 + i as f32 * 0.142);
                        self.board(
                            q + d - X * a,
                            q + d + X * a,
                            0.064,
                            0.135,
                            WOOD * (0.83 + 0.055 * i as f32),
                        );
                        self.board(q + x - Z * 0.39, q + x + Z * 0.39, 0.071, 0.135, WALNUT);
                    }
                    self.steel(p + Y * 0.622 + d, vec3(2. * a + 0.08, 0.059, 0.112), ANVIL);
                    for t in [-1., 1.] {
                        let b = p + d * 1.101 + X * (a * t * 0.71);
                        self.steel(b + Y * 0.319, vec3(0.078, 0.626, 0.035), ANVIL);
                        for h in [0.089, 0.532] {
                            self.rivet(b + Y * h + Z * 0.015 * s, Z * s, 0.024)
                        }
                    }
                }
                self.hewn(p + Y * 0.442, vec3(1.73 * a, 0.144, 0.581), BLACK);
                self.scree_bed(p + Y * 0.512, a - 0.193, 0.231, 31, false);
            }
            227 => {
                self.rack_base(0.805, 0.826, 0.449);
                for i in -1..=1 {
                    let p = Y * 0.893 + X * i as f32 * 0.509;
                    for s in [-1., 1.] {
                        self.board(
                            p - X * 0.238 + Z * 0.367 * s,
                            p + X * 0.238 + Z * 0.367 * s,
                            0.049,
                            0.133,
                            WALNUT,
                        );
                        self.board(
                            p - Z * 0.379 + X * 0.223 * s,
                            p + Z * 0.379 + X * 0.223 * s,
                            0.055,
                            0.129,
                            WALNUT,
                        );
                    }
                    for j in 0..9 {
                        self.metal(
                            p + X * 0.18 + Z * ((j as f32 - 4.) * 0.075),
                            p - X * 0.18 + Z * ((j as f32 - 4.) * 0.075),
                            0.01,
                            STEEL,
                        )
                    }
                    for j in -1..=1 {
                        self.orb(
                            p + Z * (0.19 * j as f32) + Y * 0.054,
                            vec3(0.12, 0.075, 0.083),
                            [CHALK, BASALT, COPPER][(i + 1) as usize],
                            BAKED,
                        )
                    }
                }
            }
            228 => {
                for s in [-1., 1.] {
                    self.hewn(vec3(0.61 * s, 0.171, 0.), vec3(0.248, 0.342, 0.623), BASALT);
                    self.hewn(
                        vec3(0., 0.496, 0.335 * s),
                        vec3(1.739, 0.39, 0.133),
                        BASALT * 1.25,
                    );
                    self.hewn(
                        vec3(0.803 * s, 0.496, 0.),
                        vec3(0.13, 0.39, 0.544),
                        BASALT * 0.94,
                    );
                    self.steel(vec3(0.61 * s, 0.369, 0.), vec3(0.096, 0.076, 0.817), ANVIL);
                }
                self.hewn(Y * 0.41, vec3(1.514, 0.147, 0.56), BLACK);
                self.scree_bed(Y * 0.508, 0.612, 0.168, 26, true)
            }
            229 => {
                self.pottery(
                    O,
                    &[
                        (0., 0.457),
                        (0.13, 0.499),
                        (0.87, 0.549),
                        (1.064, 0.61),
                        (1.064, 0.533),
                        (0.23, 0.44),
                    ],
                    GREEN,
                );
                for y in [0.112, 0.65, 0.96] {
                    self.rim(Y * y, 0.49 + 0.111 * y, 0.05, BRASS)
                }
                self.band(Y * 0.903, 0.515, 0.024, AQUA * 0.61);
                for s in [-1., 1.] {
                    self.loop_iron(
                        vec3(0.552 * s, 0.761, 0.),
                        Y * 0.136,
                        X * 0.088,
                        0.029,
                        BRASS,
                        12,
                    )
                }
                self.strip(
                    vec3(-0.31, 0.689, 0.),
                    vec3(0.258, 1.052, 0.249),
                    0.061,
                    0.052,
                    STEEL,
                );
            }
            _ => unreachable!(),
        }
    }
}
