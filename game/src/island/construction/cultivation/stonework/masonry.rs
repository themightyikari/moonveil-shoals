use super::*;

impl Yard<'_> {
    // Trapezoidal masonry with an inset front trapezoid and an exposed bevel.
    // points wind counterclockwise in the plane perpendicular to the depth.
    pub(super) fn wedge(&mut self, q: [Vec3; 4], depth: Vec3, c: Vec3) {
        let mid = (q[0] + q[1] + q[2] + q[3]) * 0.25;
        let inner = depth - depth.normalize() * 0.019;
        for i in 0..4 {
            let j = (i + 1) % 4;
            let a = q[i];
            let b = q[j];
            let x = a.lerp(mid, 0.085);
            let y = b.lerp(mid, 0.085);
            self.sheet(a - inner, b - inner, b + inner, a + inner, c * 0.84, BAKED);
            self.sheet(a + inner, b + inner, y + depth, x + depth, c * 1.12, BAKED);
            self.sheet(b - inner, a - inner, x - depth, y - depth, c * 1.08, BAKED);
        }
        let [a, b, d, e] = q.map(|v| v.lerp(mid, 0.085));
        self.sheet(a + depth, b + depth, d + depth, e + depth, c, BAKED);
        self.sheet(e - depth, d - depth, b - depth, a - depth, c, BAKED);
    }
    pub(super) fn spring(
        &mut self,
        p: Vec3,
        u: Vec3,
        v: Vec3,
        w: Vec3,
        r: f32,
        h: f32,
        thick: f32,
        angle: f32,
        count: usize,
        c: Vec3,
    ) {
        for i in 0..count {
            let da = angle / count as f32;
            let a = da * (i as f32 + 0.004);
            let b = a + da * 0.992;
            let key = count % 2 == 1 && i == count / 2 && angle > 2.;
            let corner = |f: f32, o: f32| p + u * (f.cos() * (r + o)) + v * (f.sin() * (h + o));
            let depth = if key { w * 1.085 } else { w };
            let outer = thick + if key { 0.034 } else { 0. };
            let inner = if key { -0.055 } else { 0. };
            let tint = if key {
                CHALK
            } else {
                c * (1. + 0.115 * (i as f32 * 2.64 + self.seed).sin())
            };
            self.wedge(
                [
                    corner(a, inner),
                    corner(a, outer),
                    corner(b, outer),
                    corner(b, inner),
                ],
                depth,
                tint,
            );
        }
    }
    pub(super) fn bond(
        &mut self,
        p: Vec3,
        width: f32,
        height: f32,
        d: f32,
        blocks: usize,
        split: bool,
        c: Vec3,
    ) {
        if blocks > 1 {
            self.billet(
                p,
                vec3(width - 0.045, height - 0.04, d - 0.052),
                c * 0.46,
                0.006,
                BAKED,
            );
        }
        let w = width / blocks as f32;
        for i in 0..blocks + split as usize {
            let left = (i as f32 - if split { 0.5 } else { 0. }) * w;
            let a = left.max(0.);
            let b = (left + w).min(width);
            self.hewn(
                p + X * ((a + b - width) * 0.5),
                vec3(b - a - 0.004, height, d),
                c,
            );
        }
    }
    fn column_foot(&mut self, p: Vec3, flip: bool) {
        let y = if flip { -1. } else { 1. };
        let q = |h: f32| p + Y * if flip { 0.4 - h } else { h };
        self.hewn(q(0.082), vec3(1., 0.164, 1.), BASALT);
        self.billet(q(0.19), vec3(0.905, 0.05, 0.905), CHALK, 0.012, BAKED);
        self.tube(q(0.209), q(0.315), 0.444, 0.364, BASALT * 1.2, BAKED, 16);
        self.band(q(0.324), 0.389, 0.035, BRASS);
        self.band(q(0.363), 0.368, 0.074, GREEN);
        for i in 0..10 {
            self.rivet(q(0.36) + span(0.365, i, 10), span(1., i, 10), 0.021);
        }
        if y < 0. {
            for s in [-1., 1.] {
                for t in [-1., 1.] {
                    let a = q(0.16) + vec3(0.33 * s, 0., 0.33 * t);
                    self.tube(a, a - Y * 0.19, 0.112, 0.029, CHALK, BAKED, 6);
                }
            }
        }
    }
    pub(super) fn masonry(&mut self, k: usize) {
        match k {
            205..=207 => {
                let width = if k == 207 { 3.2 } else { 1.6 };
                if k == 205 {
                    self.hewn(Y * 0.174, vec3(1.51, 0.34, 1.51), BASALT * 0.7);
                    for i in 0..2 {
                        let y = 0.098 + i as f32 * 0.184;
                        for s in [-1., 1.] {
                            self.bond(vec3(0., y, 0.66 * s), 1.6, 0.184, 0.28, 4, i == 0, BASALT);
                            for j in -1..=1 {
                                self.hewn(
                                    vec3(0.64 * s, y, 0.347 * j as f32),
                                    vec3(0.31, 0.18, 0.346),
                                    BASALT,
                                );
                            }
                        }
                    }
                    self.hewn(Y * 0.362, vec3(1.55, 0.076, 1.55), BASALT * 1.49)
                } else {
                    self.bond(
                        Y * 0.087,
                        width,
                        0.174,
                        1.6,
                        if k == 207 { 4 } else { 2 },
                        false,
                        BASALT,
                    );
                    self.hewn(Y * 0.191, vec3(width - 0.045, 0.045, 1.53), CHALK);
                    for s in [-1., 1.] {
                        self.bond(
                            Y * 0.306 + Z * (s * 0.396),
                            width - 0.05,
                            0.188,
                            0.787,
                            if k == 207 { 4 } else { 2 },
                            s > 0.,
                            BASALT * 1.43,
                        );
                    }
                }
            }
            208 | 209 => {
                let n = if k == 208 { 2 } else { 4 };
                let w = n as f32 * 0.8;
                for i in 0..3 {
                    self.bond(
                        Y * ((i as f32 + 0.5) * 0.267),
                        w,
                        0.266,
                        0.58,
                        n,
                        i == 1,
                        BASALT,
                    );
                }
                for s in [-1., 1.] {
                    self.seal(Y * 0.401 + Z * (s * 0.281), Z * s, 0.104);
                }
            }
            210 => {
                for j in 0..3 {
                    let y = Y * ((j as f32 + 0.5) * 0.266);
                    let on = j == 1;
                    self.bond(
                        y + Z * 0.51 - X * if on { 0.29 } else { 0. },
                        if on { 1.02 } else { 1.6 },
                        0.266,
                        0.58,
                        2,
                        on,
                        BASALT,
                    );
                    for s in [-1., 1.] {
                        let d = if on { 0.8 } else { 0.51 };
                        self.hewn(
                            y + X * 0.51 + Z * ((s + 2.) * d * 0.5 - 0.8),
                            vec3(0.58, 0.266, d),
                            BASALT * 1.3,
                        );
                    }
                }
            }
            211 => {
                for j in 0..3 {
                    self.spring(
                        vec3(-0.8, (j as f32 + 0.5) * 0.266, -0.8),
                        X,
                        Z,
                        -Y * 0.133,
                        1.02,
                        1.02,
                        0.58,
                        PI * 0.5,
                        6 + j % 2,
                        BASALT,
                    );
                }
            }
            212 => {
                for i in 0..5 {
                    self.bond(
                        Y * ((i as f32 + 0.5) * 0.28),
                        3.2,
                        0.28,
                        0.96 - i as f32 * 0.09,
                        4,
                        i % 2 == 0,
                        BASALT,
                    )
                }
                self.bond(Y * 1.5, 3.2, 0.2, 0.69, 4, false, CHALK);
                for x in [-1.15, 0., 1.15] {
                    for z in [-1., 1.] {
                        self.seal(vec3(x, 0.98, 0.345 * z), Z * z, 0.125)
                    }
                }
            }
            213 => {
                self.hewn(Y * 0.057, vec3(1.6, 0.114, 0.72), CHALK);
                self.hewn(Y * 0.155, vec3(1.48, 0.09, 0.6), BASALT * 1.35);
                for s in [-1., 1.] {
                    self.steel(Y * 0.11 + Z * (0.328 * s), vec3(1.477, 0.027, 0.036), BRASS);
                }
            }
            214 => {
                for j in 0..5 {
                    let a = Y * (0.48 * j as f32);
                    self.tube(
                        a,
                        a + Y * 0.48,
                        0.311,
                        0.307,
                        BASALT * (1. + 0.135 * (j as f32 * 1.8).sin()),
                        BAKED,
                        24,
                    );
                    for l in 0..12 {
                        let t = span(0.3, l, 12);
                        self.tube(
                            a + t + Y * 0.01,
                            a + t + Y * 0.47,
                            0.029,
                            0.027,
                            BASALT * 1.56,
                            BAKED,
                            6,
                        );
                    }
                    self.band(a + Y * 0.018, 0.327, 0.033, CHALK)
                }
                for y in [0.14, 2.26] {
                    self.band(Y * y, 0.341, 0.11, GREEN);
                    for t in [-0.063, 0.063] {
                        self.band(Y * (y + t), 0.356, 0.031, BRASS)
                    }
                }
            }
            215 | 216 => self.column_foot(O, k == 216),
            217 => {
                self.bond(Y * 0.21, 0.94, 0.42, 0.71, 1, false, BASALT);
                self.hewn(Y * 0.45, vec3(0.96, 0.09, 0.8), CHALK);
                self.wedge(
                    [
                        vec3(-0.41, 0.495, 0.),
                        vec3(0.39, 0.495, 0.),
                        vec3(0.47, 0.663, 0.),
                        vec3(-0.36, 0.8, 0.),
                    ],
                    Z * 0.35,
                    BASALT * 1.32,
                );
                self.seal(Y * 0.225 + Z * 0.35, Z, 0.131);
            }
            218 => {
                self.wedge(
                    [
                        O - X * 0.18,
                        X * 0.18,
                        X * 0.34 + Y * 0.55,
                        Y * 0.55 - X * 0.34,
                    ],
                    Z * 0.36,
                    CHALK,
                );
                for s in [-1., 1.] {
                    self.seal(Y * 0.31 + Z * (s * 0.36), Z * s, 0.177)
                }
            }
            219 => {
                for s in [-1., 1.] {
                    let x = X * 1.371 * s;
                    for i in 0..5 {
                        self.hewn(
                            x + Y * ((i as f32 + 0.5) * 0.379),
                            vec3(0.454, 0.379, 0.61),
                            BASALT,
                        )
                    }
                    for t in [0.105, 1.86] {
                        self.hewn(x + Y * t, vec3(0.456, 0.156, 0.72), CHALK);
                        self.steel(x + Y * (t + 0.101), vec3(0.43, 0.045, 0.64), BRASS);
                    }
                    for t in [-1., 1.] {
                        self.seal(x + Z * (t * 0.3) + Y * 0.948, Z * t, 0.145)
                    }
                }
                self.spring(
                    Y * 1.931,
                    X,
                    Y,
                    Z * 0.334,
                    1.146,
                    0.848,
                    0.386,
                    PI,
                    13,
                    BASALT * 1.27,
                );
                for s in [-1., 1.] {
                    self.seal(Y * 2.97 + Z * (s * 0.362), Z * s, 0.117)
                }
            }
            _ => unreachable!(),
        }
    }
}
