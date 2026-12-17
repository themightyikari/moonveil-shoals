use super::*;
impl Yard<'_> {
    fn tunnel(&mut self) {
        // Faceted forged girders on upright shoes, with angled cross ties.
        let arc = |i: usize| {
            let a = PI * i as f32 / 12.;
            vec3(1.381 * a.cos(), 2.086 + 0.899 * a.sin(), 0.)
        };
        for s in [-1., 1.] {
            let foot = X * 1.38 * s;
            self.hewn(foot + Y * 0.214, vec3(0.432, 0.428, 0.666), BASALT);
            self.hewn(foot + Y * 0.462, vec3(0.44, 0.087, 0.694), CHALK);
            self.steel(foot + Y * 1.294, vec3(0.146, 1.592, 0.483), ANVIL);
            for t in [-1., 1.] {
                let o = foot + Z * t * 0.246;
                self.steel(o + Y * 1.306, vec3(0.203, 1.633, 0.087), STEEL);
                for j in 0..4 {
                    let y = 0.636 + 0.409 * j as f32;
                    self.steel(o + Y * y, vec3(0.288, 0.145, 0.141), ANVIL);
                    self.rivet(o + Y * y + Z * 0.068 * t, Z * t, 0.035)
                }
            }
            for j in 0..4 {
                let p = foot + Y * (0.579 + j as f32 * 0.368);
                self.metal(
                    p - X * s * 0.08 + Z * 0.221,
                    p - X * s * 0.08 - Z * 0.221 + Y * 0.366,
                    0.024,
                    BRASS,
                );
            }
        }
        for i in 0..12 {
            let a = arc(i);
            let b = arc(i + 1);
            self.strip(a, b, 0.474, 0.116, ANVIL);
            self.metal(a + Z * 0.239, b - Z * 0.239, 0.032, BRASS);
            for s in [-1., 1.] {
                let d = Z * 0.251 * s;
                self.strip(a + d, b + d, 0.089, 0.184, STEEL);
                let r = (b - a).normalize();
                self.strip(a + d - r * 0.07, a + d + r * 0.07, 0.131, 0.231, ANVIL);
                self.rivet(a + d + Z * 0.064 * s, Z * s, 0.041);
            }
        }
        for s in [-1., 1.] {
            let d = Z * 0.249 * s;
            self.steel(arc(6) + d, vec3(0.418, 0.427, 0.142), ANVIL);
            self.seal(arc(6) + d + Z * 0.069 * s, Z * s, 0.15);
        }
    }
    fn drip_collector(&mut self) {
        self.hewn(Y * 0.093, vec3(0.829, 0.186, 0.826), BASALT);
        self.pottery(
            O,
            &[
                (0.14, 0.312),
                (0.31, 0.433),
                (0.821, 0.476),
                (0.916, 0.171),
                (1.072, 0.131),
                (1.265, 0.535),
                (1.314, 0.533),
                (1.314, 0.467),
                (1.104, 0.093),
                (0.884, 0.091),
            ],
            GREEN,
        );
        self.rim(Y * 1.287, 0.554, 0.046, BRASS);
        self.band(Y * 0.223, 0.408, 0.067, ANVIL);
        self.band(Y * 0.81, 0.489, 0.052, BRASS);
        self.band(Y * 1.039, 0.158, 0.08, BRASS);
        for i in 0..10 {
            let n = span(1., i, 10);
            self.metal(n * 0.428 + Y * 0.257, n * 0.472 + Y * 0.793, 0.016, ANVIL);
            self.rivet(n * 0.488 + Y * 0.81, n, 0.018);
        }
        self.rim(Y * 0.449, 0.474, 0.033, BRASS);
        self.tube(
            vec3(0., 0.463, 0.431),
            vec3(0., 0.463, 0.555),
            0.056,
            0.036,
            BRASS,
            POLISHED,
            10,
        );
        self.metal(
            vec3(0.073, 0.545, 0.53),
            vec3(-0.073, 0.545, 0.53),
            0.019,
            COPPER,
        );
        self.metal(vec3(0., 0.54, 0.53), vec3(0., 0.442, 0.53), 0.018, COPPER);
        self.tube(Y * 1.093, Y * 1.096, 0.089, 0.089, AQUA, POLISHED, 12)
    }
    fn lantern(&mut self) {
        let o = vec3(0., 1.29, 0.17);
        // Hook stands in solid rock on its own foot. The lamp hangs on a
        // peened ring. Light origin matches the simulation's bulb position.
        self.hewn(vec3(0., 0.101, -0.103), vec3(0.501, 0.202, 0.491), BASALT);
        self.hewn(vec3(0., 0.234, -0.103), vec3(0.381, 0.113, 0.349), CHALK);
        self.post(0., -0.181, 0.262, 1.742, 0.104, WALNUT);
        for y in [0.326, 0.404, 1.069, 1.502, 1.692] {
            let a = vec3(0., y, -0.181);
            self.band(a, 0.084, 0.059, BRASS);
            self.rivet(a + Z * 0.078, Z, 0.023)
        }
        self.strip(
            vec3(0., 1.664, -0.212),
            vec3(0., 1.664, 0.251),
            0.062,
            0.067,
            ANVIL,
        );
        self.strip(
            vec3(0., 1.44, -0.17),
            vec3(0., 1.633, 0.078),
            0.045,
            0.048,
            BRASS,
        );
        self.loop_iron(o + Y * 0.311, Y * 0.081, X * 0.049, 0.012, BRASS, 14);
        let (light, mat) = if self.open {
            (GREEN * 0.17, POLISHED)
        } else {
            (LIGHT, BULB)
        };
        self.orb(o, vec3(0.118, 0.18, 0.118), light, mat);
        self.tube(
            o - Y * 0.23,
            o - Y * 0.161,
            0.057,
            0.164,
            BRASS,
            POLISHED,
            12,
        );
        self.tube(
            o + Y * 0.163,
            o + Y * 0.249,
            0.172,
            0.048,
            GREEN,
            POLISHED,
            12,
        );
        for y in [-0.156, 0.156] {
            self.band(o + Y * y, 0.169, 0.039, ANVIL);
            self.band(o + Y * (y * 1.13), 0.164, 0.015, BRASS);
        }
        for i in 0..8 {
            let d = span(1., i, 8);
            let a = o + d * 0.145 - Y * 0.16;
            let b = o + d * 0.173;
            let c = o + d * 0.145 + Y * 0.16;
            self.metal(a, b, 0.009, BRASS);
            self.metal(c, b, 0.009, BRASS);
            self.rivet(b, d, 0.012);
        }
        self.rim(o, 0.179, 0.016, ANVIL);
        self.seal(vec3(0., 0.238, 0.067), Z, 0.059);
    }
    fn marker(&mut self) {
        self.hewn(Y * 0.121, vec3(0.433, 0.242, 0.318), BASALT);
        self.hewn(Y * 0.475, vec3(0.27, 0.49, 0.244), BASALT * 1.36);
        self.hewn(Y * 0.956, vec3(0.749, 0.587, 0.215), CHALK);
        for s in [-1., 1.] {
            let p = Y * 0.952 + Z * s * 0.112;
            self.steel(p, vec3(0.681, 0.509, 0.018), ANVIL);
            for x in [-0.302, 0.302] {
                for y in [-0.211, 0.211] {
                    self.rivet(p + X * x + Y * y + Z * s * 0.012, Z * s, 0.018)
                }
            }
            let a = p + Z * s * 0.014;
            let b = a + X * 0.228;
            self.tube(a - X * 0.246, b, 0.03, 0.03, LIGHT * 0.68, BULB, 8);
            for y in [-0.146, 0.146] {
                self.tube(
                    b - X * 0.166 + Y * y,
                    b,
                    0.032,
                    0.032,
                    LIGHT * 0.68,
                    BULB,
                    8,
                )
            }
            self.seal(Y * 0.469 + Z * 0.12 * s, Z * s, 0.091);
        }
    }
    fn anchor(&mut self) {
        self.hewn(Y * 0.112, vec3(0.631, 0.224, 0.631), BASALT);
        self.steel(Y * 0.234, vec3(0.51, 0.049, 0.518), STEEL);
        self.band(Y * 0.281, 0.115, 0.079, BRASS);
        self.loop_iron(Y * 0.379, Y * 0.112, X * 0.176, 0.043, ANVIL, 20);
        for s in [-1., 1.] {
            for t in [-1., 1.] {
                self.rivet(vec3(s * 0.201, 0.258, t * 0.201), Y, 0.029)
            }
        }
        for i in 0..4 {
            self.loop_iron(
                Y * 0.281 + X * (i as f32 * 0.051 - 0.091) + Z * 0.121,
                Z * 0.101,
                Y * 0.083,
                0.018,
                TWINE,
                12,
            );
        }
    }
    fn landing(&mut self) {
        for j in 0..5 {
            self.bond(
                Y * 0.084 + Z * ((j as f32 - 2.) * 0.524),
                2.623,
                0.168,
                0.519,
                4,
                j % 2 == 0,
                BASALT * 1.37,
            );
        }
        for s in [-1., 1.] {
            self.steel(
                X * (s * 1.454) + Y * 0.094,
                vec3(0.286, 0.188, 3.196),
                ANVIL,
            );
            self.steel(
                Z * (s * 1.454) + Y * 0.094,
                vec3(2.622, 0.188, 0.286),
                ANVIL,
            );
            self.steel(
                Z * (s * 1.454) + Y * 0.189,
                vec3(2.627, 0.015, 0.054),
                CHALK,
            );
            self.steel(
                X * (s * 1.454) + Y * 0.189,
                vec3(0.054, 0.015, 2.623),
                CHALK,
            );
            for t in [-1., 1.] {
                let p = vec3(s * 1.452, 0.182, 1.452 * t);
                self.seal(p, Y, 0.101);
                for i in -2..=2 {
                    self.rivet(
                        vec3(i as f32 * 0.55, 0.186, s * (1.444 + 0.084 * t)),
                        Y,
                        0.023,
                    );
                    self.rivet(
                        vec3(s * (1.444 + 0.084 * t), 0.186, i as f32 * 0.55),
                        Y,
                        0.023,
                    );
                }
            }
        }
    }
    fn grating(&mut self, large: bool) {
        let w = if large { 1.6 } else { 0.8 };
        let a = w - 0.08;
        let n = if large { 15 } else { 9 };
        for s in [-1., 1.] {
            self.steel(Y * 0.097 + X * a * s, vec3(0.159, 0.194, w * 2.), STEEL);
            self.steel(
                Y * 0.097 + Z * a * s,
                vec3(2. * a - 0.16, 0.194, 0.159),
                STEEL,
            );
            for t in [-1., 1.] {
                self.rivet(vec3(a * t, 0.187, a * s), Y, 0.031);
                self.rivet(vec3(a * t * 0.78, 0.187, a * s), Y, 0.027);
                self.rivet(vec3(a * s, 0.187, a * t * 0.78), Y, 0.027);
            }
        }
        for j in 0..n {
            let v = (j as f32 - (n - 1) as f32 * 0.5) * ((a - 0.07) * 2. / (n as f32 + 1.));
            let w = if j % 4 == 3 { 0.078 } else { 0.044 };
            self.steel(
                Y * 0.119 + X * v,
                vec3(w, 0.144, 2. * a - 0.14),
                if j % 4 == 3 { STEEL } else { ANVIL },
            );
            if large || j % 2 == 1 {
                self.steel(
                    Y * 0.069 + Z * v,
                    vec3(2. * a - 0.14, 0.119, w),
                    ANVIL * 0.86,
                );
            }
        }
        if large {
            self.strip(vec3(-a, 0.036, -a), vec3(a, 0.036, a), 0.083, 0.065, BRASS);
            self.strip(vec3(-a, 0.036, a), vec3(a, 0.036, -a), 0.083, 0.065, BRASS);
        } else {
            self.steel(Y * 0.158, vec3(0.489, 0.051, 0.34), GREEN);
            self.seal(Y * 0.177, Y, 0.116)
        }
    }
    fn ladder(&mut self) {
        for s in [-1., 1.] {
            let p = X * (s * 0.473);
            self.chain(
                p + vec3(0., 0.059, -0.744),
                p + vec3(0., 3.141, 0.741),
                0.,
                0.113,
            );
            self.steel(
                p + vec3(0., 0.078, -0.733),
                vec3(0.151, 0.156, 0.134),
                ANVIL,
            );
            self.steel(p + vec3(0., 3.141, 0.734), vec3(0.151, 0.117, 0.132), ANVIL);
        }
        for j in 0..16 {
            let p = vec3(0., 0.165 + j as f32 * 0.2, -0.747 + j as f32 * 0.0996);
            self.board(
                p - X * 0.456,
                p + X * 0.456,
                0.096,
                0.07,
                if j % 3 == 0 { WOOD } else { WALNUT },
            );
            for s in [-1., 1.] {
                let top = p + X * (0.45 * s);
                self.steel(top, vec3(0.128, 0.069, 0.099), ANVIL);
                self.rivet(top - Z * 0.049, -Z, 0.024);
            }
        }
    }
    fn block_stair(&mut self) {
        for j in 0..10 {
            let y = 0.16 * j as f32;
            let p = Z * (-1.44 + 0.32 * j as f32);
            self.hewn(
                p + Y * (0.5 * y + 0.037),
                vec3(2.123, y + 0.074, 0.319),
                BASALT * 0.89,
            );
            self.bond(
                p + Y * (y + 0.117),
                2.154,
                0.086,
                0.318,
                2,
                j % 2 == 0,
                BASALT * 1.71,
            );
            self.steel(
                p + Y * (y + 0.126) - Z * 0.153,
                vec3(2.03, 0.027, 0.012),
                CHALK,
            );
            for s in [-1., 1.] {
                let q = p + X * (s * 1.018) + Y * (y + 0.117);
                self.steel(q, vec3(0.124, 0.086, 0.32), ANVIL);
                self.rivet(q - Z * 0.157, -Z, 0.020);
                self.rivet(q + X * 0.058 * s, X * s, 0.021);
            }
        }
    }
    fn niche(&mut self) {
        for i in 0..6 {
            let y = 0.18 + 0.36 * i as f32;
            self.bond(
                vec3(0., y, -0.556),
                2.795,
                0.36,
                0.368,
                4,
                i % 2 == 0,
                BASALT,
            );
            for t in [-1., 1.] {
                let p = X * 1.201 * t + Y * y;
                self.hewn(p - Z * 0.123, vec3(0.39, 0.36, 0.481), BASALT);
                self.hewn(p + Z * 0.418, vec3(0.39, 0.36, 0.597), BASALT * 1.13)
            }
        }
        self.hewn(Y * 2.351, vec3(2.8, 0.394, 1.478), BASALT);
        self.hewn(Y * 2.553, vec3(2.691, 0.079, 1.367), CHALK);
        self.steel(Y * 2.462 + Z * 0.714, vec3(2.774, 0.046, 0.046), BRASS);
        self.seal(Y * 2.341 + Z * 0.706, Z, 0.156);
        self.steel(
            Y * 1.262 - Z * 0.347,
            vec3(1.102, 1.342, 0.048),
            GREEN * 0.27,
        );
        self.seal(Y * 1.262 - Z * 0.318, Z, 0.431);
        for i in 0..12 {
            let (a, b) = (i as f32 * TAU / 12.).sin_cos();
            let d = X * a + Y * b;
            self.metal(
                Y * 1.262 - Z * 0.314 + d * 0.47,
                Y * 1.262 - Z * 0.314 + d * 0.536,
                0.016,
                BRASS,
            );
        }
        for s in [-1., 1.] {
            let p = vec3(1.201 * s, 1.475, 0.712);
            self.steel(p, vec3(0.257, 0.563, 0.048), GREEN);
            self.rivet(p + Y * 0.206 + Z * 0.021, Z, 0.025);
            self.rivet(p - Y * 0.206 + Z * 0.021, Z, 0.025);
            self.seal(p + Z * 0.011, Z, 0.121);
        }
    }
    pub(super) fn route_model(&mut self, k: usize) {
        match k {
            242 => self.tunnel(),
            243 => {
                self.hewn(Y * 0.163, vec3(0.416, 0.326, 0.381), BASALT);
                self.post(0., 0., 0.301, 2.51, 0.211, WALNUT);
                for s in [-1., 1.] {
                    self.board(
                        vec3(0.039 * s, 1.684, 0.),
                        vec3(0.611 * s, 2.429, 0.),
                        0.143,
                        0.146,
                        WOOD,
                    );
                    let p = vec3(0.534 * s, 2.485, 0.);
                    self.steel(p, vec3(0.126, 0.226, 0.276), ANVIL);
                    self.rivet(p + Z * 0.133, Z, 0.036);
                }
                self.board(
                    vec3(-0.759, 2.481, 0.),
                    vec3(0.759, 2.481, 0.),
                    0.251,
                    0.187,
                    WALNUT,
                );
                for y in [0.401, 1.659, 2.427] {
                    self.steel(Y * y, vec3(0.244, 0.169, 0.299), ANVIL);
                    self.rivet(Y * y + Z * 0.147, Z, 0.044);
                }
            }
            244 => self.drip_collector(),
            245 => self.lantern(),
            246 => self.marker(),
            247 => self.anchor(),
            248 => self.landing(),
            249 => self.ladder(),
            250 | 251 => self.grating(k == 250),
            252 => self.block_stair(),
            253 => self.niche(),
            _ => unreachable!(),
        }
    }
}
