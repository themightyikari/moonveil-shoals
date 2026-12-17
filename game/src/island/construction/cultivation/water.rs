//! Waterworks. Straight and corner channels share the same port heights.
//! Copper taps, open stave joints and painted clay lips stay visible up close.
use super::*;

impl Yard<'_> {
    pub(super) fn liquor(&mut self, p: Vec3, r: f32, c: Vec3) {
        self.metal(p - Y * 0.012, p, r, c);
        for i in 0..3 {
            let t = i as f32;
            let a = p + vec3(-0.51, 0.004, -0.27 + t * 0.17) * r;
            self.metal(
                a,
                a + X * r * (0.29 + 0.12 * t),
                r * 0.008,
                c.lerp(SHELL, 0.43),
            );
        }
    }

    pub(super) fn barrel(&mut self, p: Vec3, r: f32, h: f32, fill: f32, c: Vec3) {
        let axis = |v: f32| p + Y * h * v;
        for i in 0..16 {
            let dir = span(1., i, 16);
            let mut a = axis(0.) + dir * r * 0.88;
            let col = c * (0.86 + 0.21 * (i as f32 * 4.8).sin());
            let flank = Y.cross(dir) * r * 0.175;
            let mut prev = flank;
            for j in 1..=4 {
                let t = j as f32 * 0.25;
                let b = axis(t) + dir * r * (0.88 + 0.12 * (PI * t).sin());
                let edge = flank * (1. + 0.125 * (PI * t).sin());
                self.sheet(a - prev, a + prev, b + edge, b - edge, col, WOOD_GRAIN);
                self.sheet(
                    a + prev - dir * 0.04,
                    b + edge - dir * 0.04,
                    b + edge,
                    a + prev,
                    col * 0.57,
                    WOOD_GRAIN,
                );
                self.sheet(
                    a - prev - dir * 0.04,
                    b - edge - dir * 0.04,
                    b + edge - dir * 0.04,
                    a + prev - dir * 0.04,
                    col * 0.53,
                    WOOD_GRAIN,
                );
                a = b;
                prev = edge;
            }
            self.sheet(
                a + flank,
                a - flank,
                a - flank - dir * 0.04,
                a + flank - dir * 0.04,
                CANE,
                WOOD_GRAIN,
            )
        }
        for t in [0.068, 0.29, 0.73, 0.944] {
            let wide = r * (0.90 + 0.12 * (PI * t).sin());
            self.rim(axis(t), wide, h * 0.045, IRON);
            self.rim(axis(t + 0.017), wide + 0.003, 0.006, COPPER);
            for k in 0..8 {
                let v = span(wide, k, 8);
                self.metal(axis(t) + v * 0.96, axis(t) + v * 1.02, r * 0.029, COPPER)
            }
        }
        self.tube(
            axis(-0.12),
            axis(0.04),
            r * 0.83,
            r * 0.85,
            CHAR,
            WOOD_GRAIN,
            18,
        );
        if fill > 0.005 {
            let t = 0.061 + 0.86 * fill;
            self.liquor(axis(t), r * (0.829 + 0.12 * (PI * t).sin()), AQUA)
        }
    }

    pub(super) fn tap(&mut self, p: Vec3) {
        let elbow = p + Z * 0.134;
        self.metal(p - Z * 0.073, p + Z * 0.04, 0.071, IRON);
        self.metal(p, elbow, 0.032, COPPER);
        self.metal(elbow - Y * 0.075, elbow + Y * 0.032, 0.04, COPPER);
        self.metal(elbow, elbow + Y * 0.109, 0.017, IRON);
        self.metal(
            elbow + Y * 0.106 - X * 0.078,
            elbow + Y * 0.106 + X * 0.078,
            0.018,
            COPPER,
        );
        if self.water > 0.05 {
            self.orb(elbow - Y * 0.085, vec3(0.013, 0.019, 0.013), AQUA, POLISHED)
        }
    }

    pub(super) fn jar(&mut self, p: Vec3, r: f32, h: f32, c: Vec3, fill: f32, liquid: Vec3) {
        if r < 0.14 {
            // Thumb pots have no handles and a single slip stripe. Their
            // profile is deliberately simpler when used in groups on shelves.
            self.pottery(
                p,
                &[
                    (-h * 0.04, r * 0.62),
                    (0.48 * h, r),
                    (0.72 * h, r * 0.92),
                    (0.97 * h, 0.66 * r),
                    (h, r * 0.49),
                    (0.68 * h, r * 0.55),
                ],
                c,
            );
            self.rim(p + Y * h * 0.545, r * 1.015, h * 0.075, SHELL);
            self.tube(
                p + Y * h * 0.62,
                p + Y * h * (0.68 + 0.242 * fill),
                0.581 * r,
                0.583 * r,
                if fill < 0.2 { CHAR } else { liquid },
                BAKED,
                10,
            );
            return;
        }
        self.pottery(
            p,
            &[
                (-h * 0.03, r * 0.54),
                (0.09 * h, 0.67 * r),
                (0.37 * h, r * 0.98),
                (0.52 * h, r),
                (0.73 * h, r * 0.91),
                (0.91 * h, 0.66 * r),
                (0.94 * h, r * 0.72),
                (h, r * 0.72),
                (h, r * 0.59),
                (0.90 * h, r * 0.56),
                (0.65 * h, r * 0.79),
                (0.42 * h, 0.85 * r),
                (0.12 * h, 0.56 * r),
            ],
            c,
        );
        for (t, s, b) in [
            (0.545, 1., 0.088),
            (0.616, 0.974, 0.018),
            (0.965, 0.736, 0.042),
        ] {
            self.rim(
                p + Y * h * t,
                r * s,
                h * b,
                if t > 0.6 { SHELL } else { BLUE },
            )
        }
        // Paint a continuous angular vine around the widest belly.
        for j in 0..20 {
            let a = span(r * 1.006, j, 20);
            let b = span(r * 1.006, j + 1, 20);
            let dy = if j % 2 == 0 { 0.018 } else { -0.018 };
            let v = p + a + Y * h * (0.545 + dy);
            let w = p + b + Y * h * (0.545 - dy);
            let line = Y * h * 0.008;
            self.sheet(v - line, w - line, w + line, v + line, CANE, POLISHED)
        }
        for f in [-1., 1.] {
            let a = p + X * r * f * 0.73 + Y * h * 0.83;
            let b = a + X * r * f * 0.397;
            let d = b - Y * h * 0.22;
            self.rod(a, b, 0.083 * r, c * 0.88);
            self.rod(b, d, 0.083 * r, c * 0.88);
            self.rod(d, d - X * r * f * 0.24, 0.083 * r, c * 0.88);
        }
        self.tube(
            p,
            p + Y * h * 0.12,
            r * 0.55,
            r * 0.58,
            c * 0.215,
            BAKED,
            16,
        );
        if fill > 0.01 {
            let t = 0.142 + fill * 0.77;
            let radius = r * (0.55 + 0.30 * ((t - 0.12) * PI / 0.80).sin());
            self.liquor(p + Y * h * t, radius, liquid)
        }
    }

    fn collector(&mut self) {
        for s in [-1., 1.] {
            for t in [-1., 1.] {
                self.post(0.33 * s, 0.324 * t, -0.12, 1.50 - 0.08 * t, 0.059, WALNUT);
                self.lash(vec3(0.33 * s, 1.44 - 0.08 * t, 0.324 * t), 0.053);
            }
            let a = vec3(0.425 * s, 1.74, -0.45);
            let b = vec3(0., 1.48, -0.45);
            let v = vec3(0., -0.199, 0.90);
            for i in 0..9 {
                let u = i as f32 / 9.;
                let p = a.lerp(b, u);
                let q = a.lerp(b, u + 0.113);
                self.sheet(
                    p,
                    q,
                    q + v,
                    p + v,
                    if i % 3 == 0 { SHELL } else { BLUE },
                    ROPE,
                );
                self.tie(p, p + v, 0.007, TWINE);
            }
            self.rod(a, a + v, 0.031, WOOD);
            for j in [-1., 1.] {
                self.rod(
                    vec3(0.42 * s, 1.63 - j * 0.08, 0.324 * j),
                    vec3(0., 1.36 - j * 0.08, 0.324 * j),
                    0.023,
                    WOOD,
                )
            }
        }
        self.rod(vec3(0., 1.46, -0.454), vec3(0., 1.237, 0.46), 0.045, CANE);
        self.rod(vec3(0., 1.237, 0.46), vec3(0., 0.74, 0.17), 0.044, CANE);
        self.barrel(O, 0.344, 0.69, self.water, WALNUT);
        self.tap(vec3(0., 0.523, 0.334))
    }

    fn channel(&mut self, k: usize) {
        let exit = if k == 168 { X } else { Z };
        let input = Y * 0.354;
        let width = 0.118;
        let wet = self.water > 0.005;
        // Leave the shared centre open at split junctions.
        let run = |yard: &mut Self, d: Vec3, len: f32| {
            let n = Y.cross(d);
            let p = input + d * 0.122;
            let q = input + d * len;
            yard.board(p, q, width * 2., 0.048, WALNUT);
            for s in [-1., 1.] {
                let off = n * width * s + Y * 0.041;
                yard.rod(p + off, q + off, 0.043, CANE);
                for i in 0..4 {
                    let a = p.lerp(q, i as f32 * 0.28 + 0.07) + off;
                    yard.tie(
                        a - d * 0.017,
                        a + d * 0.017,
                        0.048,
                        if i == 0 || i == 3 { TWINE } else { WOOD },
                    );
                }
                if k != 171 {
                    let base = p.lerp(q, 0.66) + n * 0.117 * s;
                    yard.rod(base - Y * 0.531, base + Y * 0.069, 0.038, WOOD);
                    yard.lash(base + Y * 0.007, 0.045)
                }
            }
            if wet {
                let top = Y * (0.030 + 0.049 * yard.water);
                let start = yard.m.vtx.len();
                yard.sheet(
                    p + top - n * 0.098,
                    q + top - n * 0.098,
                    q + top + n * 0.098,
                    p + top + n * 0.098,
                    AQUA,
                    POLISHED,
                );
                // Store signed distance along the flow so the highlights pass
                // around corners in the direction of travel, even after rotation.
                let sign = if d.z < -0.5 { -1. } else { 1. };
                for (i, v) in yard.m.vtx[start..].iter_mut().enumerate() {
                    v.motion = [
                        sign * if i == 0 || i == 3 { 0.122 } else { len },
                        if i < 2 { -1. } else { 1. },
                        42.,
                        0.,
                    ];
                }
            }
        };
        self.board(input - X * 0.124, input + X * 0.124, 0.248, 0.048, WALNUT);
        run(self, -Z, 0.85);
        if k == 169 {
            run(self, -X, 0.85);
            run(self, X, 0.85)
        } else {
            run(self, exit, 0.85)
        }
        if k == 168 {
            self.rod(
                input - X * 0.11 - Z * 0.119 + Y * 0.04,
                input - X * 0.11 + Z * 0.11 + Y * 0.04,
                0.039,
                CANE,
            )
        }
        if k == 168 || k == 169 {
            self.rod(
                input + X * 0.11 + Z * 0.11 + Y * 0.04,
                input - X * 0.11 + Z * 0.11 + Y * 0.04,
                0.039,
                CANE,
            )
        }
        if wet {
            let h = input + Y * (0.030 + 0.049 * self.water);
            self.sheet(
                h - X * 0.127 - Z * 0.127,
                h - X * 0.127 + Z * 0.127,
                h + X * 0.127 + Z * 0.127,
                h + X * 0.127 - Z * 0.127,
                AQUA,
                POLISHED,
            )
        }
        match k {
            170 => {
                for s in [-1., 1.] {
                    self.post(s * 0.175, 0., -0.107, 0.84, 0.064, WALNUT);
                    self.lash(vec3(0.175 * s, 0.776, 0.), 0.053)
                }
                self.board(
                    vec3(-0.226, 0.798, 0.),
                    vec3(0.226, 0.798, 0.),
                    0.073,
                    0.058,
                    WOOD,
                );
                let bottom = if self.open { 0.532 } else { 0.371 };
                for i in 0..3 {
                    let p = Y * (bottom + 0.036 + i as f32 * 0.07);
                    self.board(
                        p - X * 0.14,
                        p + X * 0.14,
                        0.042,
                        0.068,
                        if i == 1 { BLUE } else { WOOD },
                    )
                }
                self.metal(Y * (bottom + 0.145), Y * (bottom + 0.451), 0.022, IRON);
                self.rod(
                    Y * (bottom + 0.451) - X * 0.147,
                    Y * (bottom + 0.451) + X * 0.147,
                    0.027,
                    COPPER,
                )
            }
            171 => {
                for j in 0..8 {
                    let z = j as f32 * 0.213 - 0.75;
                    for s in [-1., 1.] {
                        let at = vec3(s * 0.293, 0.012, z);
                        self.orb(
                            at,
                            vec3(0.224, 0.29 + 0.05 * (z * 17.).sin(), 0.178),
                            ROCK * (1. + 0.26 * s * z),
                            BAKED,
                        )
                    }
                }
                self.board(
                    vec3(0., 0.1, -0.836),
                    vec3(0., 0.1, 0.836),
                    0.246,
                    0.483,
                    CHAR,
                )
            }
            _ => {}
        }
    }

    pub(super) fn crate_box(&mut self, p: Vec3, x: f32, z: f32, h: f32, c: Vec3) {
        for f in [-1., 1.] {
            for g in [-1., 1.] {
                let a = p + vec3(x * f, 0., z * g);
                self.board(a - Y * 0.067, a + Y * (h + 0.03), 0.068, 0.068, WALNUT);
                self.lash(a + Y * (h - 0.041), 0.051)
            }
            for j in 0..4 {
                let at = p + Y * (j as f32 + 0.5) * h * 0.25;
                let tint = c * (0.88 + 0.058 * j as f32);
                self.board(
                    at + Z * z * f - X * x,
                    at + Z * z * f + X * x,
                    0.04,
                    0.236 * h,
                    tint,
                );
                self.board(
                    at + X * x * f - Z * z,
                    at + X * x * f + Z * z,
                    0.04,
                    0.236 * h,
                    tint,
                )
            }
        }
        self.board(p - X * x, p + X * x, z * 2., 0.045, WALNUT)
    }
    fn supplies(&mut self, k: usize) {
        let h = if k == 174 { 0.57 } else { 0.745 };
        self.crate_box(O, 0.56, 0.451, h, if k == 172 { WOOD } else { CANE });
        let top = Y * h;
        self.board(
            top - X * 0.55 - Y * 0.08,
            top + X * 0.55 - Y * 0.08,
            0.86,
            0.066,
            CHAR,
        );
        match k {
            172 => {
                for i in 0..32 {
                    let q = wheel(i as f32 * 2.399);
                    let r = (i % 7) as f32 * 0.052;
                    let p = top + q * vec3(r * 1.16, 0.0, r * 0.88) - Y * 0.044;
                    self.orb(
                        p,
                        vec3(0.128, 0.09, 0.104),
                        if i % 7 == 0 {
                            LEAF * 0.69
                        } else {
                            WALNUT * (0.52 + 0.26 * q.z)
                        },
                        BAKED,
                    )
                }
                self.board(
                    top - X * 0.54 + Z * 0.475 - Y * 0.198,
                    top + X * 0.54 + Z * 0.475 - Y * 0.52,
                    0.038,
                    0.111,
                    CANE,
                )
            }
            173 => {
                for j in 0..48 {
                    let p = top
                        + vec3(
                            0.051 * (j % 3) as f32 - 0.05,
                            0.071 * (j / 16) as f32 - 0.033,
                            (j % 16) as f32 * 0.045 - 0.353,
                        );
                    self.rod(
                        p - X * 0.42,
                        p + X * (0.381 + 0.031 * (j % 4) as f32),
                        0.037,
                        CANE * (0.61 + 0.053 * (j % 8) as f32),
                    )
                }
                for f in [-1., 1.] {
                    self.tie(
                        top + vec3(0.28 * f, 0.16, -0.44),
                        top + vec3(0.28 * f, 0.16, 0.44),
                        0.023,
                        TWINE,
                    )
                }
            }
            _ => {
                for j in 0..4 {
                    for i in 0..3 {
                        let a = top + vec3(0.25 * j as f32 - 0.375, -0.046, 0.26 * i as f32 - 0.26);
                        self.tube(a, a + Y * 0.13, 0.066, 0.108, CLAY, BAKED, 10);
                        self.tube(a + Y * 0.13, a + Y * 0.133, 0.088, 0.089, CHAR, BAKED, 10);
                        let b = a + Y * (0.204 + 0.037 * ((i + j) % 4) as f32);
                        self.rod(a, b, 0.009, LEAF);
                        self.orb(b + X * 0.04, vec3(0.067, 0.024, 0.046), LEAF, BAKED);
                        self.orb(
                            b - X * 0.04 + Y * 0.05,
                            vec3(0.058, 0.036, 0.041),
                            LIME,
                            BAKED,
                        )
                    }
                }
            }
        }
    }

    pub(super) fn irrigation(&mut self, k: usize) {
        match k {
            163 => {
                self.barrel(O, 0.434, 1.071, self.water, WOOD);
                self.tap(vec3(0., 0.523, 0.432))
            }
            164 => self.collector(),
            165 => {
                self.jar(O, 0.427, 1.029, CLAY, self.water, AQUA);
                self.tap(vec3(0., 0.523, 0.422));
            }
            166 => {
                self.pottery(
                    O,
                    &[
                        (-0.123, 0.27),
                        (0.149, 0.371),
                        (0.396, 0.448),
                        (0.466, 0.459),
                        (0.466, 0.388),
                        (0.332, 0.376),
                        (0.122, 0.29),
                    ],
                    vec3(0.40, 0.335, 0.22),
                );
                self.tube(Y * 0.066, Y * 0.123, 0.29, 0.31, CHAR, BAKED, 20);
                if self.water > 0.005 {
                    let v = self.water;
                    self.liquor(Y * (0.127 + 0.313 * v), 0.29 + 0.095 * v, AQUA)
                }
                self.rim(Y * 0.427, 0.458, 0.021, BLUE);
                self.tap(vec3(0., 0.463, 0.441))
            }
            167..=171 => self.channel(k),
            _ => self.supplies(k),
        }
    }
}
