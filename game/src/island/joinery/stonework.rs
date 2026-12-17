use super::*;

impl Yard<'_> {
    // Offset alternate courses and keep the thin, recessed mortar continuous
    // across both faces. The random variation is stable for the plan.
    pub(super) fn courses(&mut self, l: f32, r: f32, b: f32, t: f32, depth: f32, kind: usize) {
        let (f, w, h) = match kind {
            6 => (STONE, 0.61, 0.32),
            7 => (MARBLE, 0.805, 0.418),
            8 => (BRICK, 0.385, 0.181),
            _ => (BASALT, 0.715, 0.39),
        };
        self.slab(
            (l + r) * 0.5,
            (t + b) * 0.5,
            0.,
            r - l,
            t - b,
            depth - 0.064,
            MORTAR,
        );
        let rows = ((t - b) / h).round().max(1.) as usize;
        let h = (t - b) / rows as f32;
        for j in 0..rows {
            let y = b + h * (j as f32 + 0.5);
            let mut left = l;
            while left < r - 0.018 {
                let variation = if kind == 6 {
                    0.66 + 0.65 * self.rand()
                } else {
                    1.
                };
                let pitch = w * variation * if left == l && j % 2 == 0 { 0.51 } else { 1. };
                let right = if r - left <= pitch + 0.11 {
                    r
                } else {
                    left + pitch
                };
                let col = f.lit(0.85 + 0.28 * self.rand());
                let d = depth
                    + if kind == 6 {
                        (self.rand() - 0.3) * 0.053
                    } else {
                        0.011 * self.rand()
                    };
                // Mortar hides the back of each stone. Build the two exposed
                // faces and their bevels, including irregular chipped corners
                // on fieldstone and a much finer arris on dressed limestone.
                let corners = [(1., 1.), (-1., 1.), (-1., -1.), (1., -1.)];
                let px = (right - left) * 0.5 - 0.003;
                let py = h * 0.5 - 0.003;
                let center = X * (left + right) * 0.5 + Y * y;
                let bevel = corners.map(|_| {
                    if kind == 6 {
                        0.012 + 0.029 * self.rand()
                    } else if kind == 8 {
                        0.006
                    } else {
                        0.010
                    }
                });
                for s in [-1., 1.] {
                    let point = |j: usize, cut: f32, z: f32| {
                        let (x, y) = corners[j];
                        center + vec3(s * x * (px - cut), y * (py - cut), s * z)
                    };
                    let ids = [0, 1, 2, 3];
                    let face = ids.map(|j| point(j, bevel[j], d * 0.5));
                    let base = ids.map(|j| point(j, 0., depth * 0.5 - 0.033));
                    self.panel(face, col);
                    for j in 0..4 {
                        let k = (j + 1) % 4;
                        self.panel([base[j], base[k], face[k], face[j]], col.lit(0.945))
                    }
                }
                left = right;
            }
        }
    }

    // A swept circular section. Changes of radius form collars, capitals and
    // plinths. Alternate radii create deep longitudinal fluting.
    fn shaft(&mut self, at: Vec3, rings: &[(f32, f32)], n: usize, fluting: f32, f: Finish) {
        for pair in rings.windows(2) {
            let pos = |j: usize, i: usize| {
                let (s, c) = (i as f32 * TAU / n as f32).sin_cos();
                let (y, r) = pair[j];
                let k = if i % 2 == 0 { r } else { r * (1. - fluting) };
                at + vec3(c * k, y, s * k)
            };
            for i in 0..n {
                self.panel([pos(0, i), pos(1, i), pos(1, i + 1), pos(0, i + 1)], f)
            }
        }
    }
    pub(super) fn pillar(&mut self, t: usize) {
        let f = [
            OAK, TEAK, ASH, REED, STONE, BRICK, MARBLE, MARBLE, BASALT, STONE, STEEL,
        ][t];
        let ring = match t {
            1 | 2 | 8 | 10 => BRASS,
            3 => OAK,
            4 | 5 | 9 => STONE,
            _ => f.lit(1.18),
        };
        for y in [0.065, 2.435] {
            self.slab(0., y, 0., 0.632, 0.13, 0.632, f);
        }
        for y in [0.154, 2.346] {
            self.slab(0., y, 0., 0.574, 0.054, 0.574, ring);
        }
        match t {
            0..=2 => {
                self.post(0., 0., 0.163, 2.334, 0.353, 0.353, f);
                for y in [0.24, 0.34, 2.16, 2.26] {
                    self.slab(0., y, 0., 0.42, 0.072, 0.42, ring);
                    for s in [-1., 1.] {
                        self.rivet(vec3(0., y, s * 0.211), 0.028, IRON)
                    }
                }
                if t != 0 {
                    for s in [-1., 1.] {
                        for x in [-0.128, 0.128] {
                            self.post(x, s * 0.176, 0.37, 2.13, 0.033, 0.027, ring)
                        }
                        for y in [0.71, 1.76] {
                            for d in [-1., 1.] {
                                for a in [-1., 1.] {
                                    self.rod(
                                        vec3(0., y + d * 0.181, s * 0.177),
                                        vec3(a * 0.098, y, s * 0.177),
                                        0.029,
                                        ring,
                                    );
                                }
                            }
                        }
                    }
                }
            }
            3 => {
                for j in 0..10 {
                    let (s, c) = (j as f32 * TAU / 10.).sin_cos();
                    self.post(c * 0.178, s * 0.178, 0.176, 2.33, 0.108, 0.108, REED)
                }
                for y in [0.226, 0.319, 1.255, 2.172, 2.265] {
                    self.shaft(
                        O,
                        &[
                            (y - 0.036, 0.222),
                            (y - 0.023, 0.248),
                            (y + 0.023, 0.248),
                            (y + 0.036, 0.222),
                        ],
                        12,
                        0.,
                        ring,
                    )
                }
            }
            4 | 5 => self.courses(
                -0.235,
                0.235,
                0.176,
                2.328,
                0.464,
                if t == 4 { 6 } else { 8 },
            ),
            _ => {
                let sides = match t {
                    6 => 32,
                    8 => 8,
                    _ => 16,
                };
                let flute = if t == 6 { 0.113 } else { 0. };
                self.shaft(
                    O,
                    &[
                        (0.176, 0.281),
                        (0.254, 0.273),
                        (0.335, 0.211),
                        (0.918, 0.217),
                        (2.107, 0.174),
                        (2.166, 0.204),
                        (2.275, 0.27),
                        (2.337, 0.27),
                    ],
                    sides,
                    flute,
                    f,
                );
                for y in [0.344, 2.102] {
                    self.shaft(
                        O,
                        &[
                            (y - 0.041, 0.182),
                            (y - 0.023, 0.246),
                            (y + 0.023, 0.246),
                            (y + 0.041, 0.172),
                        ],
                        16,
                        0.,
                        ring,
                    )
                }
                if t == 9 || t == 10 {
                    for i in 0..6 {
                        let (s, c) = (i as f32 * TAU / 6.).sin_cos();
                        self.post(
                            0.19 * c,
                            0.19 * s,
                            0.253,
                            2.28,
                            if t == 9 { 0.139 } else { 0.045 },
                            if t == 9 { 0.139 } else { 0.045 },
                            f.lit(1.09),
                        );
                    }
                }
            }
        }
    }
    pub(super) fn beam(&mut self, t: usize, w: f32) {
        let f = [
            OAK, OAK, TEAK, TEAK, ASH, STONE, BASALT, MARBLE, MARBLE, REED, IRON,
        ][t];
        if t == 10 {
            self.slab(0., 0.12, 0., w * 2., 0.218, 0.048, STEEL);
            for y in [0.02, 0.22] {
                self.rail(-w, w, y, 0., 0.04, 0.28, f)
            }
        } else if t == 9 {
            for z in [-0.085, 0., 0.085] {
                for y in [0.069, 0.171] {
                    self.rail(-w, w, y, z, 0.102, 0.088, REED)
                }
            }
        } else {
            self.rail(-w, w, 0.12, 0., 0.23, 0.216, f);
        }
        if matches!(t, 5..=8) {
            for y in [0.031, 0.198] {
                self.rail(0.011 - w, w - 0.011, y, 0., 0.056, 0.272, f.lit(1.12));
            }
            if t == 7 {
                self.rail(0.011 - w, w - 0.011, 0.112, 0., 0.031, 0.245, BRASS)
            } else if t == 6 || t == 8 {
                for i in 0..10 {
                    self.slab(
                        -w + (i as f32 + 0.5) * w * 0.2,
                        0.123,
                        0.,
                        w * 0.12,
                        0.09,
                        0.242,
                        f.lit(1.36),
                    )
                }
            }
        } else {
            let band = match t {
                0 | 1 | 10 => IRON,
                9 => OAK,
                _ => BRASS,
            };
            for s in [-1., 1.] {
                let x = s * (w - 0.143);
                self.slab(x, 0.12, 0., 0.077, 0.24, 0.261, band);
                for side in [-1., 1.] {
                    self.rivet(vec3(x, 0.12, side * 0.129), 0.018, STEEL);
                }
            }
        }
    }
    pub(super) fn arcade(&mut self, t: usize, w: f32) {
        let f = [
            OAK, TEAK, MARBLE, BRICK, MARBLE, BASALT, MARBLE, TEAK, STONE, BRICK,
        ][t];
        let trim = match t {
            1 => JADE,
            3 | 7 => STONE,
            5 => SLATE,
            6 => BRASS,
            _ => f.lit(1.13),
        };
        let h = 2.012;
        let gap = BAY - w;
        for s in [-1., 1.] {
            let x = s * (BAY + w) * 0.5;
            if t == 1 {
                let span = gap * 0.374;
                for dx in [-span, span] {
                    self.post(x + dx, 0., 0., h, 0.104, 0.309, f)
                }
                self.lattice(x - span, x + span, 0.192, h - 0.142, 0., 0.212, trim);
            } else if t == 0 || t == 7 {
                self.post(x, s * 0.095, 0., h, gap * 0.45, 0.151, f);
                self.post(x, -s * 0.095, 0., h, gap * 0.45, 0.151, f);
                for y in [0.297, 1.783] {
                    self.slab(x, y, 0., gap * 0.529, 0.091, 0.362, trim);
                    for d in [-1., 1.] {
                        self.rivet(vec3(x, y, d * 0.184), 0.025, BRASS)
                    }
                }
            } else if t == 4 || t == 6 {
                self.shaft(
                    X * x,
                    &[(0.136, 0.259), (0.305, 0.207), (1.844, 0.18), (h, 0.25)],
                    16,
                    0.116,
                    f,
                );
            } else {
                let a = (gap - 0.035) * 0.5;
                self.courses(
                    x - a,
                    x + a,
                    0.,
                    h,
                    0.365,
                    match t {
                        3 | 9 => 8,
                        5 => 9,
                        8 => 6,
                        _ => 7,
                    },
                )
            }
            for (y, thick) in [(0.102, 0.204), (1.885, 0.075), (1.984, 0.118)] {
                self.slab(x, y, 0., gap, thick, 0.446, trim);
            }
            // The stone above each springer runs all the way out to the
            // outer face. A recessed backing closes the joints between blocks.
            self.slab(x, 2.235, 0., gap - 0.024, 0.412, 0.335, f.lit(0.82));
            self.slab(x, 2.081, 0., gap - 0.046, 0.061, 0.365, f);
            for z in [-0.171, 0.171] {
                self.rivet(vec3(s * (BAY - 0.084), 2.201, z), 0.052, trim)
            }
        }
        // Each tapered voussoir ends at the lintel. The centre stone
        // projects beyond the others and surrounds the crown.
        let n = if t == 9 { 17 } else { 13 };
        let shape = |q: f32| {
            if t == 4 || t == 6 {
                1. - q.abs().powf(1.28)
            } else {
                (1. - q * q).max(0.).sqrt()
            }
        };
        for i in 0..n {
            let l = (i as f32 + 0.009) * 2. / n as f32 - 1.;
            let r = (i as f32 + 0.991) * 2. / n as f32 - 1.;
            let d = if i == n / 2 { 0.222 } else { 0.186 };
            let a = |q: f32| vec3(q * w, h + shape(q) * 0.284, -d);
            let b = |q: f32| vec3(q * BAY, 2.461, -d);
            let col = if i == n / 2 {
                trim
            } else {
                f.lit(0.91 + self.rand() * 0.17)
            };
            self.prism([a(l), a(r), b(r), b(l)], Z * (2. * d), col);
            for s in [-1., 1.] {
                let u = Z * (d + s * (d + 0.006));
                self.rod(a(l) + u, a(r) + u, 0.032, trim)
            }
        }
        for d in [-1., 1.] {
            self.rivet(
                vec3(0., 2.362, d * 0.224),
                0.059,
                if t == 5 || t == 6 { BRASS } else { f.lit(0.81) },
            );
        }
        self.rail(-BAY, BAY, 2.459, 0., 0.082, 0.424, trim);
    }
    pub(super) fn defence(&mut self, t: usize, h: f32) {
        match t {
            0..=2 => {
                let k = [7, 8, 9][t];
                let cap = [STONE, BRICK, BASALT][t];
                self.courses(-BAY, BAY, 0., 0.716, 0.356, k);
                // Stop the projecting trim just short of the exposed end.
                // A flush return would share a plane with the mortar core.
                self.rail(-BAY + 0.012, BAY - 0.012, 0.727, 0., 0.089, 0.413, cap);
                let n = if t == 2 { 3 } else { 4 };
                let pitch = 3.2 / n as f32;
                for i in 0..n {
                    let x = -BAY + (i as f32 + 0.5) * pitch;
                    self.courses(x - pitch * 0.303, x + pitch * 0.303, 0.761, 1.174, 0.344, k);
                    self.slab(x, 1.222, 0., pitch * 0.691, 0.096, 0.412, cap);
                }
            }
            3..=6 => {
                let shape = [6, 7, 9, 0][t - 3];
                self.field(shape, -BAY, BAY, 0., 1.012);
                self.field(shape, -BAY, BAY, 2.041, HIGH);
                if t == 4 {
                    for s in [-1., 1.] {
                        let a = |l: f32, r: f32| if s > 0. { (l, r) } else { (-r, -l) };
                        for (b, top, x) in [
                            (1.012, 1.578, 0.134),
                            (1.578, 1.777, 0.512),
                            (1.777, 2.041, 0.134),
                        ] {
                            let (l, r) = a(x, BAY);
                            self.field(shape, l, r, b, top);
                        }
                    }
                } else {
                    let n = [1, 1, 2, 3][t - 3];
                    let pitch = 3.2 / n as f32;
                    let mut l = -BAY;
                    for i in 0..n {
                        let x = -BAY + (i as f32 + 0.5) * pitch;
                        self.field(shape, l, x - 0.114, 1.012, 2.041);
                        l = x + 0.114;
                    }
                    self.field(shape, l, BAY, 1.012, 2.041);
                }
                for y in [0.968, 2.087] {
                    self.rail(
                        -BAY + 0.012,
                        BAY - 0.012,
                        y,
                        0.,
                        0.081,
                        0.365,
                        if t == 6 { OAK } else { STONE },
                    )
                }
            }
            7 => {
                for i in 0..17 {
                    let x = (i as f32 - 8.) * 0.188;
                    self.post(x, 0., 0., 1.485, 0.179, 0.197, OAK)
                }
                for y in [0.28, 1.19] {
                    self.rail(-BAY, BAY, y, 0., 0.129, 0.264, IRON);
                    for i in -4..=4 {
                        self.rivet(vec3(i as f32 * 0.376, y, 0.134), 0.037, BRASS)
                    }
                }
            }
            8 => {
                self.slab(0., 0.478, 0., 3.198, 0.164, 0.407, MARBLE);
                for i in -3..=3 {
                    for j in 0..3 {
                        self.slab(
                            i as f32 * 0.461,
                            0.068 + j as f32 * 0.134,
                            j as f32 * 0.046 - 0.095,
                            0.201,
                            0.135,
                            0.207 + j as f32 * 0.086,
                            STONE,
                        )
                    }
                }
            }
            _ => {
                for y in [0.083, h - 0.083] {
                    self.rail(-BAY, BAY, y, 0., 0.166, 0.375, MARBLE)
                }
                for i in -4..=4 {
                    self.shaft(
                        X * (i as f32 * 0.351),
                        &[
                            (0.14, 0.132),
                            (0.25, 0.098),
                            (0.37, 0.11),
                            (0.63, 0.058),
                            (0.87, 0.081),
                            (0.97, 0.123),
                        ],
                        8,
                        0.,
                        MARBLE,
                    )
                }
            }
        }
    }
}
