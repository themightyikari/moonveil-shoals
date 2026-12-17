//! The stations have distinct working silhouettes. A drawn hide is laced
//! through eyelets, dyed yarn runs over rollers, and greenware is thrown
//! on a second wheel beneath the potter's bench.
use super::*;
const HIDE: Vec3 = Vec3::new(0.63, 0.291, 0.095);
const INDIGO: Vec3 = Vec3::new(0.082, 0.122, 0.359);

impl Yard<'_> {
    fn shelf(&mut self, y: f32, x: f32, z: f32, c: Vec3) {
        for i in 0..4 {
            let p = vec3(0., y, (i as f32 - 1.5) * z * 0.5);
            self.board(
                p - X * x,
                p + X * x,
                z * 0.49,
                0.061,
                c * (0.793 + 0.078 * i as f32),
            )
        }
    }
    fn bench(&mut self, h: f32) {
        for x in [-0.585, 0.585] {
            for z in [-0.282, 0.282] {
                self.post(x, z, -0.067, h - 0.021, 0.096, WALNUT);
                self.lash(vec3(x, h - 0.125, z), 0.073)
            }
            self.board(
                vec3(x, 0.189, -0.323),
                vec3(x, 0.189, 0.323),
                0.063,
                0.084,
                WOOD,
            );
            self.board(
                vec3(x, h - 0.068, -0.323),
                vec3(x, h - 0.068, 0.323),
                0.063,
                0.074,
                WOOD,
            );
        }
        self.board(
            vec3(-0.643, 0.184, 0.),
            vec3(0.643, 0.184, 0.),
            0.056,
            0.072,
            WALNUT,
        );
        self.shelf(h - 0.031, 0.714, 0.378, WOOD)
    }
    fn rack(&mut self, h: f32) {
        for x in [-0.664, 0.664] {
            self.board(
                vec3(x, 0.079, -0.383),
                vec3(x, 0.079, 0.383),
                0.091,
                0.173,
                WALNUT,
            );
            self.post(x, 0., 0., h, 0.072, WOOD);
            for f in [-1., 1.] {
                self.rod(vec3(x, 0.11, 0.31 * f), vec3(x, 0.533, 0.), 0.027, CANE);
            }
            self.lash(vec3(x, h - 0.103, 0.), 0.067)
        }
        self.rod(
            vec3(-0.753, h - 0.073, 0.),
            vec3(0.753, h - 0.073, 0.),
            0.041,
            WALNUT,
        )
    }
    fn hide_rack(&mut self) {
        self.rack(1.56);
        self.rod(vec3(-0.72, 0.22, 0.), vec3(0.72, 0.22, 0.), 0.037, WALNUT);
        let center = Y * 0.846 + Z * 0.056;
        let first = self.vertex(center, Z, HIDE * 0.63, BAKED, O);
        let n = 40;
        let ring = |i: usize| {
            let a = i as f32 * TAU / n as f32;
            let reach =
                0.406 - 0.090 * (a * 4.).cos() + 0.036 * (a * 8.).cos() + 0.024 * (a * 19.).sin();
            let d = X * a.sin() + Y * a.cos();
            center + vec3(1.14, 1.23, 0.96) * d * reach + Z * (0.014 * (13. * a).sin())
        };
        for j in 0..n {
            let p = ring(j);
            let d = p - center;
            self.vertex(
                p,
                (Z + d * 0.27).normalize(),
                HIDE.lerp(SHELL, 0.33 + 0.28 * d.x),
                BAKED,
                O,
            );
        }
        for j in 0..n {
            self.m.tri(
                first,
                first + 1 + ((j + 1) % n) as u32,
                first + 1 + j as u32,
            );
            let p = ring(j);
            self.tie(p, ring((j + 1) % n), 0.007, WALNUT);
            if j % 2 == 0 {
                let d = p - center;
                let at = (center + d * (0.626 / d.x.abs().max(d.y.abs()))).with_z(0.);
                self.tie(p, at, 0.009, TWINE);
                self.metal(p, p + Z * 0.015, 0.016, COPPER)
            }
        }
    }
    fn scraper(&mut self) {
        self.bench(0.668);
        for i in 0..4 {
            let z = (i as f32 - 1.5) * 0.121;
            self.tube(
                vec3(-0.512, 0.708, z),
                vec3(0.421, 0.708, z),
                0.066,
                0.06,
                WALNUT,
                WOOD_GRAIN,
                9,
            )
        }
        for i in 0..14 {
            let x = (i as f32 - 7.) * 0.068;
            let h = 0.819 - 0.374 * x * x;
            let a = vec3(x, h, -0.244);
            let b = a + X * 0.069 - Y * (x * 0.05);
            self.sheet(
                a,
                a + Z * 0.474,
                b + Z * 0.474,
                b,
                HIDE * (0.87 + 0.18 * (x * 21.).cos()),
                BAKED,
            )
        }
        self.metal(
            vec3(-0.228, 0.852, -0.181),
            vec3(-0.073, 0.852, 0.182),
            0.034,
            IRON,
        );
        for f in [-1., 1.] {
            let p = vec3(-0.15 + 0.078 * f, 0.85, 0.181 * f);
            self.rod(p, p + vec3(0.076, 0.109, 0.062 * f), 0.022, CANE)
        }
        for j in 0..3 {
            let a = vec3(0.575, 0.736 + 0.115 * j as f32, -0.262);
            self.tube(
                a,
                a + Z * 0.52,
                0.059,
                0.059,
                HIDE * (0.79 + 0.106 * j as f32),
                BAKED,
                12,
            );
            self.tie(a + Z * 0.222, a + Z * 0.268, 0.062, TWINE)
        }
    }
    fn coir(&mut self) {
        self.bench(0.688);
        let root = vec3(-0.228, 0.737, 0.);
        self.board(root - Z * 0.27, root + Z * 0.27, 0.379, 0.102, WALNUT);
        for i in 0..6 {
            for j in 0..4 {
                let pt = root + vec3(0.056 * i as f32 - 0.14, 0.039, 0.107 * j as f32 - 0.161);
                self.tube(
                    pt,
                    pt + vec3(0.039, 0.276, 0.013),
                    0.016,
                    0.003,
                    IRON,
                    POLISHED,
                    6,
                );
            }
        }
        for j in 0..19 {
            let q = root + Z * (j as f32 * 0.019 - 0.17);
            let b = q + Y * (0.156 + 0.064 * (j as f32 * 3.61).cos());
            let c = CANE * (0.91 + 0.18 * (j as f32 * 2.3).sin());
            self.tie(q - X * 0.348 + Y * 0.041, b, 0.013, c);
            self.tie(b, q + X * 0.417 + Y * 0.085, 0.011, c);
        }
        for j in 0..3 {
            self.orb(
                vec3(0.408, 0.823, j as f32 * 0.242 - 0.223),
                vec3(0.174, 0.132, 0.116),
                WALNUT * (0.84 + 0.22 * j as f32),
                ROPE,
            )
        }
    }
    fn spindle(&mut self) {
        self.bench(0.442);
        let center = vec3(-0.211, 0.885, 0.083);
        self.post(-0.211, -0.126, 0.44, 0.96, 0.089, WALNUT);
        self.metal(center - Z * 0.249, center + Z * 0.143, 0.036, COPPER);
        for j in 0..32 {
            let point = |i: usize| {
                let a = i as f32 * TAU / 32.;
                center + X * 0.388 * a.cos() + Y * 0.388 * a.sin()
            };
            let a = point(j);
            let b = point(j + 1);
            self.rod(a, b, 0.032, WOOD);
            self.tie(a + Z * 0.034, b + Z * 0.034, 0.012, TWINE);
            if j % 4 == 0 {
                self.rod(center, a, 0.017, CANE)
            }
        }
        self.post(0.435, -0.096, 0.442, 1.186, 0.076, WOOD);
        self.rod(
            vec3(0.435, 1.03, -0.171),
            vec3(0.435, 1.03, 0.233),
            0.025,
            COPPER,
        );
        let bob = vec3(0.435, 1.03, 0.116);
        self.tie(bob - Z * 0.113, bob + Z * 0.11, 0.096, SHELL);
        for z in [-0.118, 0.114] {
            let p = bob + Z * z;
            self.metal(p, p + Z * 0.017, 0.115, COPPER);
        }
        for s in [-1., 1.] {
            self.tie(
                center + Y * 0.387 * s + Z * 0.034,
                bob + Y * 0.096 * s,
                0.007,
                TWINE,
            )
        }
        self.metal(
            center + Z * 0.117,
            center + Z * 0.117 - Y * 0.121,
            0.024,
            IRON,
        );
        self.rod(
            center + Z * 0.117 - Y * 0.121,
            center + Z * 0.236 - Y * 0.121,
            0.027,
            CANE,
        )
    }
    fn cloth(&mut self, net: bool) {
        self.rack(1.39);
        let p = Y * 0.296;
        self.rod(p - X * 0.71, p + X * 0.71, 0.048, WOOD);
        if net {
            for f in [-1., 1.] {
                for j in -6..=6 {
                    let x = j as f32 * 0.15;
                    let a = (-0.55 - x).max(-0.501);
                    let b = (0.55 - x).min(0.501);
                    self.tie(
                        vec3(x + a, 0.806 + a * f, 0.009 * f),
                        vec3(x + b, 0.806 + b * f, 0.009 * f),
                        0.009,
                        TWINE,
                    )
                }
            }
            for s in [-1., 1.] {
                self.tie(
                    vec3(0.55 * s, 0.298, 0.),
                    vec3(0.55 * s, 1.32, 0.),
                    0.014,
                    TWINE,
                )
            }
            for i in 0..9 {
                let q = vec3((i as f32 - 4.) * 0.13, 0.194, 0.);
                self.tie(q, q + Y * 0.13, 0.009, TWINE);
                self.orb(q, vec3(0.042, 0.069, 0.042), ROCK, BAKED)
            }
        } else {
            for j in 0..31 {
                let x = j as f32 * 0.031 - 0.465;
                let c = if j % 3 == 0 { TWINE } else { SHELL };
                self.tie(vec3(x, 0.31, 0.044), vec3(x, 1.32, 0.), 0.007, c)
            }
            for j in 0..14 {
                let p = vec3(0., 0.299 + j as f32 * 0.039, 0.052);
                let c = match j % 6 {
                    0 => CLAY,
                    1 => SHELL,
                    2 => BLUE,
                    _ => INDIGO,
                };
                self.sheet(
                    p - X * 0.487,
                    p + X * 0.487,
                    p + X * 0.487 + Y * 0.041,
                    p - X * 0.487 + Y * 0.041,
                    c,
                    ROPE,
                );
            }
            self.rod(
                vec3(-0.635, 0.87, 0.048),
                vec3(0.635, 0.87, 0.048),
                0.032,
                CANE,
            );
            self.tie(
                vec3(-0.489, 0.291, 0.),
                vec3(0.489, 0.291, 0.),
                0.083,
                INDIGO,
            );
            for i in 0..8 {
                let p = vec3((i as f32 - 3.5) * 0.12, 0.682, 0.064);
                self.sheet(
                    p - X * 0.051,
                    p + Y * 0.051,
                    p + X * 0.051,
                    p - Y * 0.051,
                    CANE,
                    ROPE,
                )
            }
        }
    }
    fn chest(&mut self) {
        self.crate_box(O, 0.61, 0.318, 0.518, WALNUT);
        self.board(
            vec3(-0.609, 0.477, 0.),
            vec3(0.609, 0.477, 0.),
            0.60,
            0.061,
            WOOD,
        );
        for j in 0..4 {
            let c = [CLAY, INDIGO, SHELL, BLUE][j];
            let p = vec3((j as f32 - 1.5) * 0.249, 0.541, 0.071);
            self.rod(p - Y * 0.053, p + Y * 0.236, 0.022, WOOD);
            self.tube(p, p + Y * 0.192, 0.091, 0.069, c, ROPE, 14);
            self.rim(p + Y * 0.064, 0.088, 0.013, CANE);
        }
        for f in [-1., 1.] {
            let p = vec3(f * 0.447, 0.244, 0.344);
            self.board(p - Y * 0.235, p + Y * 0.278, 0.087, 0.014, CHAR);
            for t in [-0.116, 0.168] {
                self.metal(p + Y * t, p + Y * t + Z * 0.026, 0.022, COPPER)
            }
        }
        self.metal(
            vec3(0., 0.417, 0.324),
            vec3(0., 0.417, 0.381),
            0.063,
            COPPER,
        )
    }

    fn vat(&mut self, dye: bool) {
        let a = -X * 0.263;
        self.barrel(a, 0.384, 0.713, 0.86, WALNUT);
        self.liquor(a + Y * 0.604, 0.339, if dye { INDIGO } else { HIDE * 0.34 });
        self.rod(a + Y * 0.53, a + vec3(-0.229, 0.89, 0.238), 0.026, CANE);
        if dye {
            self.post(0.198, -0.31, -0.058, 1.22, 0.064, WOOD);
            self.post(0.692, -0.31, -0.058, 1.22, 0.064, WOOD);
            self.rod(
                vec3(0.13, 1.152, -0.31),
                vec3(0.745, 1.152, -0.31),
                0.032,
                CANE,
            );
            for i in 0..3 {
                let p = vec3(0.308 + 0.139 * i as f32, 1.163, -0.31);
                let c = [BLUE, CLAY, INDIGO][i];
                self.sheet(
                    p - X * 0.064,
                    p + X * 0.064,
                    p + X * 0.064 - Y * 0.709 + Z * 0.084,
                    p - X * 0.064 - Y * 0.714 + Z * 0.084,
                    c,
                    ROPE,
                )
            }
            self.jar(vec3(0.446, 0., 0.165), 0.194, 0.345, CLAY, 0.689, INDIGO)
        } else {
            let p = vec3(0.368, 0., 0.);
            self.crate_box(p, 0.227, 0.318, 0.41, WOOD);
            for j in 0..6 {
                let q = p + vec3(
                    (j % 2) as f32 * 0.183 - 0.089,
                    0.47 + 0.159 * (j / 2) as f32,
                    -0.266,
                );
                self.tube(q, q + Z * 0.52, 0.081, 0.076, HIDE, BAKED, 11);
                self.tie(q + Z * 0.19, q + Z * 0.24, 0.088, TWINE)
            }
        }
    }

    fn potter(&mut self) {
        let station = -X * 0.289;
        self.tube(
            station - Y * 0.07,
            station + Y * 0.576,
            0.105,
            0.074,
            WALNUT,
            WOOD_GRAIN,
            11,
        );
        for t in [0.212, 0.559] {
            self.tube(
                station + Y * t,
                station + Y * (t + 0.039),
                0.357,
                0.349,
                WOOD,
                WOOD_GRAIN,
                22,
            );
            self.rim(station + Y * (t + 0.019), 0.36, 0.021, COPPER)
        }
        self.jar(station + Y * 0.611, 0.151, 0.347, CLAY, 0., AQUA);
        let q = X * 0.377;
        self.crate_box(q, 0.22, 0.334, 0.435, CANE);
        self.board(
            q + Y * 0.393 - X * 0.21,
            q + Y * 0.393 + X * 0.21,
            0.61,
            0.061,
            WALNUT,
        );
        self.orb(
            q + Y * 0.441 + Z * 0.16,
            vec3(0.143, 0.103, 0.114),
            CLAY,
            BAKED,
        );
        self.jar(q + Y * 0.426 - Z * 0.102, 0.116, 0.239, SHELL, 0.69, AQUA);
    }
    pub(super) fn craft(&mut self, k: usize) {
        match k {
            185 => self.hide_rack(),
            186 | 193 => self.vat(k == 193),
            187 => self.scraper(),
            188 => self.coir(),
            189 => self.spindle(),
            190 | 191 => self.cloth(k == 191),
            192 => self.chest(),
            _ => self.potter(),
        }
    }
    fn mortar(&mut self) {
        self.bench(0.61);
        let p = vec3(-0.221, 0.61, 0.);
        self.pottery(
            p,
            &[
                (0., 0.163),
                (0.083, 0.162),
                (0.107, 0.126),
                (0.317, 0.279),
                (0.352, 0.279),
                (0.352, 0.224),
                (0.254, 0.196),
                (0.148, 0.073),
            ],
            ROCK * 0.737,
        );
        self.rim(p + Y * 0.307, 0.278, 0.016, COPPER);
        self.tube(p + Y * 0.131, p + Y * 0.182, 0.08, 0.104, CHAR, BAKED, 16);
        let b = p + vec3(-0.227, 0.552, 0.116);
        self.tube(p + Y * 0.177, b, 0.068, 0.041, WOOD, WOOD_GRAIN, 12);
        self.orb(b, Vec3::splat(0.053), CANE, WOOD_GRAIN);
        for j in 0..8 {
            let a = span(0.088, j, 8);
            self.orb(
                p + a + Y * 0.208,
                Vec3::splat(0.034),
                if j % 3 == 0 { RED } else { LEAF },
                POLISHED,
            )
        }
        self.jar(vec3(0.393, 0.617, -0.094), 0.156, 0.252, CLAY, 0.72, YOLK);
        for i in 0..5 {
            let a = vec3(0.307 + 0.065 * i as f32, 0.641, 0.169);
            self.tube(
                a,
                a + vec3(-0.093, 0.005, 0.151),
                0.02,
                0.004,
                RED,
                POLISHED,
                6,
            )
        }
    }
    fn press(&mut self) {
        self.bench(0.463);
        let root = Y * 0.486 - X * 0.138;
        for s in [-1., 1.] {
            let a = root + X * 0.357 * s;
            self.board(a - Y * 0.058, a + Y * 0.752, 0.089, 0.087, WALNUT);
            self.lash(a + Y * 0.652, 0.066)
        }
        self.board(
            root - X * 0.451 + Y * 0.701,
            root + X * 0.451 + Y * 0.701,
            0.154,
            0.087,
            WOOD,
        );
        self.barrel(root, 0.282, 0.326, 0.19, CANE);
        let screw = root + Y * 0.401;
        self.tube(
            screw - Y * 0.044,
            screw + Y * 0.502,
            0.058,
            0.054,
            WALNUT,
            WOOD_GRAIN,
            11,
        );
        for j in 0..13 {
            self.rim(screw + Y * (j as f32 * 0.033), 0.065, 0.012, COPPER)
        }
        self.tube(
            screw - Y * 0.086,
            screw - Y * 0.023,
            0.228,
            0.23,
            WOOD,
            WOOD_GRAIN,
            19,
        );
        let handle = root + Y * 0.844;
        self.rod(handle - X * 0.281, handle + X * 0.282, 0.027, WOOD);
        for f in [-1., 1.] {
            self.orb(handle + X * 0.277 * f, Vec3::splat(0.043), CANE, WOOD_GRAIN)
        }
        for j in 0..2 {
            let q = vec3(0.475, 0.584, j as f32 * 0.317 - 0.149);
            self.orb(q, vec3(0.136, 0.119, 0.142), WALNUT, ROPE);
            self.tube(
                q + Y * 0.046,
                q + Y * 0.065,
                0.125,
                0.122,
                SHELL,
                POLISHED,
                14,
            );
        }
    }

    fn herbs(&mut self) {
        self.rack(1.551);
        for j in 0..6 {
            let pt = vec3(
                -0.488 + 0.194 * j as f32,
                1.322 - (j % 3) as f32 * 0.104,
                0.,
            );
            self.tie(pt, pt.with_y(1.525), 0.012, TWINE);
            for i in 0..6 {
                let d = wheel(i as f32 * 2.396);
                let tip = pt + d * 0.09 - Y * (0.199 + 0.131 * d.x.abs());
                self.rod(pt, tip, 0.007, LEAF);
                if j % 2 == 0 {
                    self.orb(
                        tip,
                        vec3(0.041, 0.077, 0.041),
                        RED.lerp(CLAY, 0.31 * d.x.abs()),
                        BAKED,
                    );
                } else {
                    self.orb(
                        tip,
                        vec3(0.047, 0.123, 0.055),
                        LEAF.lerp(LIME, 0.36 + 0.33 * d.x),
                        BAKED,
                    )
                }
            }
            self.lash(pt - Y * 0.05, 0.026)
        }
        self.shelf(0.31, 0.618, 0.312, WALNUT);
        for j in 0..4 {
            let p = vec3(-0.412 + j as f32 * 0.26, 0.348, 0.);
            self.jar(
                p,
                0.105,
                0.17,
                CLAY,
                0.747,
                if j % 2 == 0 { LEAF } else { YOLK },
            )
        }
    }

    fn oven(&mut self) {
        self.bench(0.434);
        let p = vec3(-0.149, 0.454, -0.038);
        self.tube(p - Y * 0.021, p + Y * 0.095, 0.389, 0.396, ROCK, BAKED, 22);
        self.pottery(
            p,
            &[
                (0.072, 0.393),
                (0.291, 0.391),
                (0.461, 0.334),
                (0.573, 0.221),
                (0.601, 0.082),
            ],
            CLAY,
        );
        self.rim(p + Y * 0.207, 0.397, 0.018, SHELL);
        let axis = p + Y * 0.507;
        self.tube(axis, axis + Y * 0.361, 0.125, 0.091, CLAY, BAKED, 16);
        self.rim(axis + Y * 0.316, 0.104, 0.041, COPPER);
        self.metal(axis + Y * 0.356, axis + Y * 0.362, 0.079, CHAR);
        let door = p + Z * 0.423 + Y * 0.228;
        // The arch has its own reveal, raised keystone and charcoal bed.
        for i in 0..12 {
            let arch =
                |j: f32| door + X * (PI * j / 12.).cos() * 0.22 + Y * (PI * j / 12.).sin() * 0.223;
            let a = arch(i as f32);
            let b = arch(i as f32 + 0.995);
            let a0 = door.lerp(a, 0.746) - Z * 0.027;
            let b0 = door.lerp(b, 0.746) - Z * 0.027;
            self.sheet(a0, a, b, b0, ROCK.lerp(CANE, 0.24 * (i % 2) as f32), BAKED);
            self.sheet(a, b, b - Z * 0.304, a - Z * 0.304, ROCK * 0.62, BAKED);
            self.sheet(
                a0,
                b0,
                b0.with_y(door.y - 0.108),
                a0.with_y(door.y - 0.108),
                CHAR * 0.12,
                BAKED,
            )
        }
        for s in [-1., 1.] {
            let q = door + X * s * 0.191;
            self.board(q - Y * 0.108 - Z * 0.04, q - Z * 0.04, 0.066, 0.069, WALNUT)
        }
        self.board(
            door - X * 0.293 - Y * 0.136 - Z * 0.036,
            door + X * 0.293 - Y * 0.136 - Z * 0.036,
            0.105,
            0.041,
            CHAR,
        );
        for j in 0..7 {
            let q = door + X * (j as f32 - 3.) * 0.039 - Y * 0.086 - Z * 0.018;
            self.orb(q, vec3(0.03, 0.021, 0.019), vec3(0.79, 0.117, 0.015), 109.)
        }
        for i in 0..3 {
            self.loaf(vec3(0.476, 0.519, i as f32 * 0.227 - 0.225))
        }
    }

    fn pit(&mut self) {
        for j in 0..15 {
            let a = j as f32 * TAU / 15.;
            let q = vec3(0.561 * a.cos(), 0.052, 0.286 * a.sin());
            self.orb(
                q,
                vec3(0.158, 0.166 + 0.038 * (j as f32).sin(), 0.125),
                ROCK * (0.84 + 0.21 * a.cos()),
                BAKED,
            )
        }
        for i in 0..7 {
            for j in 0..3 {
                let pt = vec3(i as f32 * 0.138 - 0.414, 0.131, j as f32 * 0.123 - 0.123);
                self.orb(pt, vec3(0.1, 0.084, 0.097), vec3(0.911, 0.105, 0.016), 109.);
            }
        }
        for i in 0..9 {
            let x = i as f32 * 0.117 - 0.46;
            self.rod(vec3(x, 0.276, -0.338), vec3(x, 0.276, 0.338), 0.027, CANE)
        }
        let base = Y * 0.301;
        self.tube(base, base + Y * 0.177, 0.216, 0.228, CLAY, BAKED, 18);
        self.rim(base + Y * 0.165, 0.237, 0.023, IRON);
        self.tube(
            base + Y * 0.163,
            base + Y * 0.221,
            0.233,
            0.11,
            WOOD,
            WOOD_GRAIN,
            18,
        );
        self.metal(base + Y * 0.21, base + Y * 0.263, 0.051, COPPER)
    }
    fn loaf(&mut self, p: Vec3) {
        self.orb(p, vec3(0.158, 0.084, 0.091), CANE, BAKED);
        for i in [-1., 0., 1.] {
            let a = p + Y * (0.081 - 0.014 * i * i) + X * 0.066 * i;
            let d = X * 0.019 + Z * 0.041;
            self.tie(a - d, a + d, 0.008, SHELL)
        }
    }
    fn mill(&mut self) {
        self.bench(0.647);
        let p = Y * 0.646 - X * 0.134;
        for i in 0..2 {
            let q = p + Y * 0.153 * i as f32;
            self.tube(
                q,
                q + Y * 0.147,
                0.351,
                0.334,
                ROCK * (0.74 + 0.34 * i as f32),
                BAKED,
                27,
            );
            self.rim(q + Y * 0.052, 0.353, 0.019, IRON)
        }
        self.metal(p + Y * 0.293, p + Y * 0.308, 0.083, IRON);
        let h = p + Y * 0.311 + Z * 0.244;
        self.rod(h - Y * 0.041, h + Y * 0.148, 0.039, CANE);
        self.orb(h + Y * 0.137, Vec3::splat(0.044), WOOD, WOOD_GRAIN);
        self.jar(vec3(0.442, 0.649, -0.027), 0.178, 0.294, CLAY, 0.674, SHELL)
    }

    fn brine(&mut self) {
        for i in 0..2 {
            let a = vec3(-0.321 + 0.718 * i as f32, 0., 0.);
            let r = 0.313 - 0.088 * i as f32;
            let h = 0.816 - 0.214 * i as f32;
            self.jar(a, r, h, if i == 0 { BLUE } else { CLAY }, 0.907, AQUA);
            let b = a + Y * h;
            self.tube(b, b + Y * 0.028, r * 0.82, r * 0.824, CANE, WOOD_GRAIN, 20);
            self.rim(b + Y * 0.036, r * 0.82, 0.028, TWINE);
            self.orb(b + Y * 0.061, vec3(0.062, 0.048, 0.062), COPPER, POLISHED)
        }
    }

    fn storage(&mut self, k: usize) {
        let curing = k == 203;
        let fruit = k == 197;
        let h = if curing { 1.641 } else { 1.492 };
        for s in [-1., 1.] {
            for t in [-1., 1.] {
                self.post(0.644 * s, 0.318 * t, -0.109, h, 0.069, WALNUT);
                self.lash(vec3(0.644 * s, h - 0.117, 0.318 * t), 0.051)
            }
            if curing {
                for i in 0..5 {
                    let a = vec3(0.629 * s, 0., 0.131 * i as f32 - 0.262);
                    self.board(a, a + Y * h, 0.047, 0.13, WOOD * (0.87 + 0.036 * i as f32))
                }
            }
        }
        if curing {
            self.board(
                vec3(-0.636, 0.842, -0.295),
                vec3(0.636, 0.842, -0.295),
                0.041,
                1.59,
                CHAR,
            );
            self.shelf(0.24, 0.655, 0.327, WOOD);
            self.shelf(h, 0.704, 0.372, WOOD);
            for j in 0..3 {
                let at = Y * (1.477 - 0.419 * j as f32);
                self.rod(at - X * 0.624, at + X * 0.624, 0.024, IRON);
                for i in 0..6 {
                    let pos = at + X * (i as f32 * 0.18 - 0.451);
                    self.tie(pos, pos - Y * 0.087, 0.012, TWINE);
                    self.orb(
                        pos - Y * 0.185,
                        vec3(0.064, 0.134, 0.051),
                        vec3(0.399, 0.071, 0.043) * (1. + 0.18 * (i as f32).cos()),
                        BAKED,
                    )
                }
            }
            for i in 0..3 {
                let a = vec3(0.266 + i as f32 * 0.148, 0.93, 0.313);
                self.board(a - Y * 0.674, a + Y * 0.674, 0.145, 0.041, WOOD * 0.84)
            }
            self.metal(
                vec3(0.281, 0.883, 0.31),
                vec3(0.281, 0.883, 0.386),
                0.046,
                COPPER,
            )
        } else {
            for j in 0..4 {
                let y = 0.161 + j as f32 * 0.366;
                self.shelf(y, 0.653, 0.319, if fruit { CANE } else { WOOD });
                if fruit {
                    for i in 0..11 {
                        let p = vec3(
                            (i % 6) as f32 * 0.194 - 0.481,
                            y + 0.056,
                            if i < 6 { -0.132 } else { 0.132 },
                        );
                        self.tube(
                            p,
                            p + Y * 0.037,
                            0.082,
                            0.079,
                            if j % 2 == 0 { YOLK } else { RED },
                            BAKED,
                            10,
                        );
                        self.metal(
                            p + Y * 0.036,
                            p + Y * 0.041,
                            0.043,
                            if j % 2 == 0 { SHELL } else { CLAY },
                        );
                    }
                } else if j == 1 {
                    for i in 0..3 {
                        self.loaf(vec3(0.366 * (i as f32 - 1.), y + 0.107, 0.085))
                    }
                } else {
                    for i in 0..4 {
                        let p = vec3(
                            i as f32 * 0.279 - 0.415,
                            y + 0.035,
                            if i % 2 == 0 { 0.088 } else { -0.091 },
                        );
                        self.jar(
                            p,
                            0.117,
                            0.22,
                            match (i + j) % 3 {
                                0 => BLUE,
                                1 => SHELL,
                                _ => CLAY,
                            },
                            0.1,
                            AQUA,
                        );
                        self.tube(
                            p + Y * 0.22,
                            p + Y * 0.247,
                            0.078,
                            0.082,
                            CANE,
                            WOOD_GRAIN,
                            12,
                        )
                    }
                }
            }
        }
    }
    pub(super) fn kitchen(&mut self, k: usize) {
        match k {
            195 => self.mortar(),
            196 => self.press(),
            198 => self.pit(),
            199 => self.herbs(),
            200 => self.oven(),
            201 => self.brine(),
            202 => self.mill(),
            _ => self.storage(k),
        }
    }
}
