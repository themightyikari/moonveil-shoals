use super::*;
impl Yard<'_> {
    fn bellows(&mut self) {
        // A pair of teardrop boards, with an accordion membrane on the
        // outside and a single-way inlet flap on the top leaf.
        let point = |i: usize, t: f32, k: f32| {
            let (a, b) = (TAU * i as f32 / 24.).sin_cos();
            let q = vec3(
                0.53 * a * k,
                0.761 + 0.344 * t + 0.195 * a * t,
                0.348 * b * (1. + 0.36 * a) * k,
            );
            q - X * 0.04
        };
        for i in 0..24 {
            let j = i + 1;
            for r in 0..8 {
                let a = r as f32 * 0.125;
                let b = a + 0.125;
                let up = r % 2 == 0;
                let k = if up { 1. } else { 1.098 };
                let l = if up { 1.098 } else { 1. };
                let c = if up { CLAY * 0.6 } else { WALNUT * 0.56 };
                self.sheet(
                    point(i, a, k),
                    point(j, a, k),
                    point(j, b, l),
                    point(i, b, l),
                    c,
                    BAKED,
                );
            }
            for t in [0., 1.] {
                let a = point(i, t, 1.09);
                let b = point(j, t, 1.09);
                let lip = Y * (2. * t - 1.) * 0.05;
                if t > 0. {
                    self.sheet(a, b, b + lip, a + lip, WOOD, WOOD_GRAIN);
                } else {
                    self.sheet(b, a, a + lip, b + lip, WOOD, WOOD_GRAIN);
                }
                let n = vec3(-t * 0.195 / 0.53, 1., 0.).normalize() * (2. * t - 1.);
                let k = self.vertex(a + lip, n, WOOD, WOOD_GRAIN, a);
                self.vertex(b + lip, n, WOOD, WOOD_GRAIN, b);
                self.vertex(
                    vec3(-0.04, 0.761 + 0.344 * t, 0.) + lip,
                    n,
                    WOOD,
                    WOOD_GRAIN,
                    O,
                );
                if t > 0. {
                    self.m.tri(k, k + 1, k + 2)
                } else {
                    self.m.tri(k, k + 2, k + 1)
                }
                if i % 2 == 0 {
                    self.rivet(a + lip, n, 0.017)
                }
            }
        }
        self.tube(
            vec3(-0.9, 0.838, 0.),
            vec3(-0.531, 0.838, 0.),
            0.042,
            0.099,
            BRASS,
            POLISHED,
            12,
        );
        self.tube(
            vec3(-0.916, 0.838, 0.),
            vec3(-0.88, 0.838, 0.),
            0.029,
            0.028,
            BLACK,
            BAKED,
            12,
        );
        self.board(
            vec3(0.39, 1.233, 0.),
            vec3(0.901, 1.323, 0.),
            0.097,
            0.057,
            WOOD,
        );
        self.board(
            vec3(0.39, 0.749, 0.),
            vec3(0.901, 0.749, 0.),
            0.097,
            0.066,
            WOOD,
        );
        self.seal(vec3(0.08, 1.20, 0.), vec3(-0.37, 1., 0.).normalize(), 0.121);
        self.rack_base(0.644, 0.723, 0.421);
    }
    fn swage(&mut self) {
        self.tube(O, Y * 0.57, 0.415, 0.382, WALNUT, WOOD_GRAIN, 15);
        for y in [0.105, 0.453] {
            self.band(Y * y, 0.424 - 0.051 * y, 0.072, ANVIL);
            for l in 0..7 {
                self.rivet(Y * y + span(0.42 - 0.05 * y, l, 7), span(1., l, 7), 0.024)
            }
        }
        self.steel(Y * 0.69, vec3(1.043, 0.254, 0.744), ANVIL);
        for j in -2..=2 {
            let x = j as f32 * 0.202;
            self.steel(vec3(x, 0.845, 0.116), vec3(0.189, 0.11, 0.501), STEEL);
            let r = 0.055 - 0.014 * (j as f32);
            let p = vec3(x, 0.835, -0.129);
            let n = if j % 2 == 0 { 4 } else { 12 };
            for i in 0..n {
                let o = p + Z * (-0.12);
                let a = span(1., i, n);
                let b = span(1., i + 1, n);
                self.sheet(
                    o + a * r,
                    o + a * 0.099,
                    o + b * 0.099,
                    o + b * r,
                    STEEL,
                    POLISHED,
                );
                self.sheet(
                    o + a * r,
                    o + b * r,
                    o + b * r - Y * 0.044,
                    o + a * r - Y * 0.044,
                    BLACK,
                    POLISHED,
                );
            }
            self.tube(
                vec3(x, 0.786, 0.346),
                vec3(x, 0.786, 0.38),
                r,
                r * 0.889,
                BLACK,
                POLISHED,
                n,
            )
        }
    }
    fn rivet_press(&mut self) {
        self.rack_base(0.705, 0.758, 0.569);
        self.steel(Y * 0.812, vec3(1.216, 0.13, 0.753), ANVIL);
        for s in [-1., 1.] {
            let x = X * 0.48 * s;
            self.tube(
                x + Y * 0.832,
                x + Y * 1.438,
                0.094,
                0.073,
                STEEL,
                POLISHED,
                12,
            );
            for y in [0.923, 1.301] {
                self.band(x + Y * y, 0.109, 0.079, BRASS)
            }
        }
        self.steel(Y * 1.428, vec3(1.142, 0.188, 0.411), ANVIL);
        self.tube(Y * 1.084, Y * 1.776, 0.064, 0.064, STEEL, POLISHED, 16);
        for i in 0..12 {
            self.band(Y * (1.116 + i as f32 * 0.051), 0.079, 0.019, BRASS)
        }
        self.band(Y * 1.105, 0.164, 0.081, ANVIL);
        self.band(Y * 1.017, 0.051, 0.097, STEEL);
        self.band(Y * 0.905, 0.186, 0.069, BRASS);
        self.tube(Y * 0.931, Y * 0.974, 0.033, 0.028, COPPER, POLISHED, 8);
        self.wheelset(Y * 1.741, 0.451, Y, false);
        self.rod(vec3(0.345, 1.709, 0.), vec3(0.345, 1.831, 0.), 0.049, WOOD);
        self.seal(vec3(0., 1.428, 0.204), Z, 0.092)
    }
    fn casting(&mut self) {
        self.rack_base(0.914, 0.704, 0.498);
        self.hewn(Y * 0.753, vec3(1.751, 0.121, 0.922), CHALK);
        for s in [-1., 1.] {
            self.hewn(
                vec3(0., 0.851, s * 0.397),
                vec3(1.762, 0.154, 0.121),
                BASALT,
            );
            self.hewn(
                vec3(s * 0.817, 0.851, 0.),
                vec3(0.129, 0.154, 0.684),
                BASALT,
            );
            self.billet(
                vec3(0., 0.819, s * 0.181),
                vec3(1.377, 0.026, 0.249),
                BLACK,
                0.008,
                BAKED,
            );
            for j in -2..=2 {
                let x = j as f32 * 0.262;
                let p = vec3(x, 0.844, s * 0.182);
                self.billet(
                    p,
                    vec3(0.216, 0.046, 0.202),
                    if j == 2 { BRASS } else { FIRE },
                    0.021,
                    if j == 2 { POLISHED } else { EMBER },
                );
                if j != 2 {
                    self.billet(
                        X * x + Y * 0.833,
                        vec3(0.069, 0.023, 0.209),
                        FIRE,
                        0.007,
                        EMBER,
                    );
                }
            }
        }
        self.billet(
            Y * 0.841 - X * 0.107,
            vec3(1.11, 0.022, 0.061),
            FIRE,
            0.007,
            EMBER,
        )
    }
    fn molds(&mut self) {
        for s in [-1., 1.] {
            for t in [-1., 1.] {
                self.post(s * 0.821, t * 0.321, 0., 1.592, 0.091, WALNUT);
                self.steel(
                    vec3(s * 0.821, 0.094, t * 0.321),
                    vec3(0.106, 0.183, 0.114),
                    ANVIL,
                )
            }
            self.board(
                vec3(s * 0.766, 0.208, -0.302),
                vec3(-s * 0.766, 1.498, -0.302),
                0.062,
                0.081,
                WOOD,
            )
        }
        for y in [0.163, 0.626, 1.091, 1.546] {
            self.board(vec3(-0.873, y, 0.), vec3(0.873, y, 0.), 0.731, 0.078, WOOD);
            if y > 1.3 {
                continue;
            }
            for j in -2..=2 {
                let p = vec3(j as f32 * 0.293, y + 0.216, 0.057);
                self.hewn(
                    p,
                    vec3(0.245, 0.348, 0.155),
                    if j % 2 == 0 { CLAY } else { CHALK },
                );
                let o = p + Z * 0.078;
                if j % 2 == 0 {
                    self.tube(
                        o,
                        o + Z * 0.008,
                        0.089,
                        0.089,
                        BLACK,
                        BAKED,
                        if j == 0 { 4 } else { 12 },
                    );
                    self.rivet(o + Z * 0.013, Z, 0.031);
                } else {
                    self.steel(o, vec3(0.115, 0.202, 0.02), ANVIL);
                }
                self.steel(o + Y * 0.109, vec3(0.033, 0.111, 0.013), BLACK)
            }
            self.metal(
                vec3(-0.821, y + 0.116, 0.238),
                vec3(0.821, y + 0.116, 0.238),
                0.018,
                BRASS,
            );
        }
    }
    fn counter_gate(&mut self) {
        // Hinged slats retract into a rolling shutter in the head of the
        // frame, leaving the entire opening clear when the weights descend.
        for s in [-1., 1.] {
            let p = X * (s * 1.327);
            self.hewn(p + Y * 0.188, vec3(0.536, 0.376, 0.723), BASALT * 1.24);
            self.hewn(p + Y * 1.462, vec3(0.382, 2.195, 0.379), BASALT);
            for t in [-1., 1.] {
                let z = t * Z;
                let x = p + z * 0.204;
                self.steel(x + Y * 1.486, vec3(0.377, 2.239, 0.071), GREEN * 0.7);
                for v in [-1., 1.] {
                    self.metal(
                        x + X * 0.121 * v + Y * 0.387 + z * 0.048,
                        x + X * 0.121 * v + Y * 2.595 + z * 0.048,
                        0.019,
                        BRASS,
                    );
                }
                let y = if self.open { 0.71 } else { 2.05 };
                self.hewn(
                    x + z * 0.074 + Y * y,
                    vec3(0.185, 0.579, 0.167),
                    BASALT * 1.81,
                );
                for r in [-0.189, 0.189] {
                    self.steel(
                        x + z * 0.074 + Y * (y + r),
                        vec3(0.191, 0.061, 0.181),
                        BRASS,
                    )
                }
                self.chain(
                    p + z * 0.276 + Y * (y + 0.286),
                    p + z * 0.276 + Y * 2.718,
                    0.,
                    0.079,
                );
                self.seal(p + z * 0.322 + Y * 2.871, z, 0.183);
            }
        }
        self.hewn(Y * 2.871, vec3(3.18, 0.627, 0.64), BASALT);
        self.steel(Y * 2.589, vec3(3.172, 0.064, 0.684), BRASS);
        self.tube(
            vec3(-1.09, 2.547, 0.),
            vec3(1.09, 2.547, 0.),
            0.232,
            0.232,
            WALNUT,
            WOOD_GRAIN,
            16,
        );
        for j in -2..=2 {
            let p = X * 0.442 * j as f32 + Y * 2.545;
            self.tube(
                p - X * 0.042,
                p + X * 0.042,
                0.239,
                0.239,
                STEEL,
                POLISHED,
                16,
            )
        }
        self.seal(Y * 2.88 + Z * 0.318, Z, 0.236);
        if self.open {
            return;
        }
        for j in 0..10 {
            let p = vec3(0., 0.129 + j as f32 * 0.244, 0.);
            self.board(
                p - X * 1.147,
                p + X * 1.147,
                0.163,
                0.238,
                if j % 2 == 0 { WOOD } else { WALNUT * 1.52 },
            );
            for t in [-1., 1.] {
                for s in [-1., 1.] {
                    self.steel(
                        p + X * 0.811 * s + Z * 0.09 * t,
                        vec3(0.132, 0.243, 0.041),
                        ANVIL,
                    );
                    self.rivet(p + X * 0.811 * s + Z * 0.11 * t, Z * t, 0.036);
                }
            }
        }
        for t in [-1., 1.] {
            self.seal(Y * 1.32 + Z * 0.086 * t, Z * t, 0.226);
            self.loop_iron(
                Y * 1.157 + Z * 0.163 * t,
                X * 0.122,
                Y * 0.153,
                0.027,
                BRASS,
                16,
            )
        }
    }
    pub(super) fn fittings(&mut self, k: usize) {
        match k {
            230 => self.bellows(),
            231 => self.swage(),
            232 => self.rivet_press(),
            233 => self.casting(),
            234 => self.molds(),
            235 => {
                self.steel(Y * 0.55, vec3(0.203, 1.1, 0.037), ANVIL);
                for y in [0.106, 0.549, 0.994] {
                    self.steel(Y * y, vec3(0.286, 0.128, 0.043), STEEL);
                    self.rivet(Y * y + Z * 0.02, Z, 0.043);
                }
                for y in [0.299, 0.789] {
                    self.seal(Y * y + Z * 0.017, Z, 0.074)
                }
            }
            236 => {
                self.steel(Y * 0.044, vec3(0.573, 0.088, 0.573), ANVIL);
                for s in [-1., 1.] {
                    self.steel(X * (s * 0.182) + Y * 0.286, vec3(0.04, 0.399, 0.401), STEEL);
                    self.steel(Z * (s * 0.182) + Y * 0.286, vec3(0.323, 0.399, 0.04), STEEL);
                    for y in [0.151, 0.416] {
                        for t in [-1., 1.] {
                            self.rivet(vec3(t * 0.127, y, s * 0.202), Z * s, 0.032);
                            self.rivet(vec3(s * 0.202, y, t * 0.127), X * s, 0.032);
                        }
                    }
                }
            }
            237 => {
                self.steel(vec3(0., 0.2, -0.213), vec3(0.496, 0.399, 0.055), STEEL);
                self.steel(vec3(-0.213, 0.2, 0.), vec3(0.055, 0.399, 0.496), ANVIL);
                self.metal(
                    vec3(-0.204, 0.049, 0.203),
                    vec3(0.201, 0.049, -0.203),
                    0.035,
                    BRASS,
                );
                for y in [0.087, 0.30] {
                    self.rivet(vec3(0.114, y, -0.187), Z, 0.041);
                    self.rivet(vec3(-0.187, y, 0.114), X, 0.041);
                }
            }
            238 => {
                self.steel(Y * 0.18, vec3(3.198, 0.27, 0.109), ANVIL);
                for s in [-1., 1.] {
                    self.steel(Y * (0.18 + s * 0.154), vec3(3.193, 0.052, 0.41), STEEL);
                    for j in -3..=3 {
                        let p = vec3(j as f32 * 0.451, 0.18, s * 0.092);
                        self.steel(p, vec3(0.244, 0.258, 0.094), ANVIL * 0.62);
                        self.rivet(p + Z * 0.046 * s, Z * s, 0.058);
                    }
                }
            }
            239 => {
                for i in -1..=1 {
                    let p = X * (i as f32 * 1.499);
                    self.tube(p, p + Y * 1.024, 0.066, 0.041, ANVIL, POLISHED, 10);
                    self.band(p + Y * 0.09, 0.094, 0.171, STEEL);
                    self.band(p + Y * 1.017, 0.065, 0.113, BRASS);
                    if i > 0 {
                        continue;
                    }
                    for h in [0.561, 0.959] {
                        self.chain(p + Y * h, p + X * 1.499 + Y * h, 0.159, 0.132)
                    }
                }
            }
            240 => self.counter_gate(),
            241 => {
                self.hewn(Y * 0.31, vec3(0.9, 0.62, 0.9), BASALT);
                self.pottery(
                    O,
                    &[
                        (0.61, 0.437),
                        (0.973, 0.282),
                        (2.234, 0.287),
                        (2.234, 0.234),
                        (0.648, 0.212),
                    ],
                    ANVIL,
                );
                for y in [1., 1.59, 2.206] {
                    self.rim(Y * y, 0.31, 0.087, BRASS)
                }
                self.tube(Y * 2.281, Y * 2.393, 0.417, 0.056, GREEN, POLISHED, 12);
                for i in 0..4 {
                    let p = span(0.261, i, 4);
                    self.metal(p + Y * 2.165, p + Y * 2.311, 0.015, ANVIL)
                }
                self.seal(Y * 0.34 + Z * 0.442, Z, 0.149)
            }
            _ => unreachable!(),
        }
    }
}
