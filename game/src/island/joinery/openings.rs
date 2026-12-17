use super::*;

impl Yard<'_> {
    pub(super) fn door(&mut self, t: usize, w: f32, open: bool) {
        let kind = [0, 5, 1, 2, 3, 5, 0, 7, 6, 9, 8][t];
        let trim = [
            OAK, OAK, TEAK, ASH, TEAK, ASH, OAK, BASALT, STONE, BASALT, IRON,
        ][t];
        let head = if t == 0 {
            2.02
        } else if t < 5 {
            2.12
        } else {
            2.24
        };
        // Stop infill behind the jamb. A flush end on the stone backing
        // otherwise fights the timber reveal when viewed down a street.
        let rough = w + 0.021;
        for s in [-1., 1.] {
            let l = if s < 0. { -BAY } else { rough };
            let r = if s < 0. { -rough } else { BAY };
            self.field(kind, l, r, 0., HIGH - 0.062);
            self.post((w + 0.087) * s, 0., 0., head, 0.174, 0.359, trim);
            for y in [0.136, head - 0.15] {
                self.slab((w + 0.115) * s, y, 0., 0.254, 0.18, 0.39, trim.lit(1.22))
            }
            if kind == 0 {
                self.bound_post(s * 1.51, HIGH)
            } else if t < 7 {
                self.post(s * 1.526, 0., 0., HIGH - 0.059, 0.131, 0.258, trim)
            }
            if t == 3 || t == 5 {
                for z in [-0.094, 0.094] {
                    self.rod(
                        vec3(s * 1.514, 0.34, z),
                        vec3(s * (w + 0.128), 0.862, z),
                        0.087,
                        trim,
                    );
                    self.rod(
                        vec3(s * 1.514, 1.966, z),
                        vec3(s * (w + 0.128), 1.444, z),
                        0.087,
                        trim,
                    );
                }
            }
        }
        self.field(kind, -rough, rough, head, HIGH - 0.054);
        self.rail(-w - 0.235, w + 0.235, head + 0.076, 0., 0.18, 0.376, trim);
        self.rail(-BAY, BAY, HIGH - 0.044, 0., 0.088, 0.402, trim.lit(1.24));
        if t == 4 || t == 5 || t == 8 {
            for s in [-1., 1.] {
                for j in -3..=3 {
                    let x = w * j as f32 * 0.29;
                    self.rivet(
                        vec3(x, head + 0.09, s * 0.192),
                        if j == 0 { 0.047 } else { 0.027 },
                        BRASS,
                    );
                }
            }
        }
        let pair = t >= 5 && t != 7;
        if t == 9 {
            // The grille parks above the jamb rather than disappearing.
            let y = if open { head + 0.02 } else { 0. };
            for i in -6..=6 {
                let x = i as f32 * 0.18;
                self.post(x, 0., y + 0.086, y + head, 0.076, 0.074, STEEL);
                for s in [-1., 1.] {
                    self.rod(
                        vec3(x + s * 0.042, y + 0.13, 0.),
                        vec3(x, y + 0.018, 0.),
                        0.034,
                        IRON,
                    )
                }
            }
            for i in 0..5 {
                let z = y + 0.252 + i as f32 * 0.469;
                self.rail(-w, w, z, 0., 0.076, 0.085, IRON);
                for j in -3..=3 {
                    self.rivet(vec3(j as f32 * 0.36, z, 0.043), 0.027, BRASS)
                }
            }
            return;
        }
        for sign in [-1., 1.] {
            if !pair && sign > 0. {
                continue;
            }
            // Rotate each complete leaf about the jamb so hinge straps, pegs,
            // handles and inside braces remain attached on either face.
            let width = if pair { w } else { 2. * w };
            let hinge = X * (sign * w) + Z * 0.088;
            let axis = if open { Z } else { -sign * X };
            let side = if open { X * sign } else { Z };
            let p = |x: f32, y: f32, z: f32| hinge + axis * x + Y * y + side * z;
            let tone = [PINE, JADE, TEAK, OAK, BLUE, RED, OAK, IRON, ASH, IRON, IRON][t];
            let cage = t == 7 || t == 10;
            let n = (width / if cage { 0.138 } else { 0.151 }).round() as usize;
            let step = (width - 0.014) / n as f32;
            for i in 0..n {
                let x = 0.007 + (i as f32 + 0.5) * step;
                let b = if t == 2 { 1.16 } else { head - 0.014 };
                self.stock(
                    p(x, 0.025, 0.),
                    p(x, b, 0.),
                    axis * if cage { 0.021 } else { step * 0.492 },
                    side * 0.041,
                    0.007,
                    tone,
                );
            }
            let top = head - 0.094;
            for x in [0.067, width - 0.067] {
                self.stock(
                    p(x, 0.024, 0.),
                    p(x, head - 0.011, 0.),
                    axis * 0.056,
                    side * 0.058,
                    0.011,
                    trim,
                )
            }
            for y in [0.102, 1.07, top] {
                self.stock(
                    p(0.009, y, 0.),
                    p(width - 0.009, y, 0.),
                    Y * 0.063,
                    side * 0.055,
                    0.011,
                    if cage { STEEL } else { trim },
                );
            }
            if t == 2 {
                let pitch = (width - 0.24) / 6.;
                for i in 1..6 {
                    let x = 0.12 + i as f32 * pitch;
                    self.rod(p(x, 1.08, 0.), p(x, top, 0.), 0.032, PINE);
                }
                for i in 1..4 {
                    let y = 1.08 + i as f32 * (top - 1.08) / 4.;
                    self.rod(p(0.12, y, 0.017), p(width - 0.12, y, 0.017), 0.032, PINE);
                }
            }
            if t == 4 || t == 5 {
                for y in [0.59, 1.57] {
                    let a = width * 0.5;
                    let rw = width * 0.306;
                    let rim = [
                        p(a - rw, y, 0.05),
                        p(a, y + 0.357, 0.05),
                        p(a + rw, y, 0.05),
                        p(a, y - 0.357, 0.05),
                    ];
                    for i in 0..4 {
                        self.rod(rim[i], rim[(i + 1) % 4], 0.042, BRASS)
                    }
                    self.stock(
                        p(a, y, 0.035),
                        p(a, y, 0.071),
                        axis * 0.085,
                        Y * 0.088,
                        0.063,
                        BRASS,
                    )
                }
            }
            if !cage && t != 2 {
                for j in 0..2 {
                    self.rod(
                        p(0.084, 0.15 + 0.96 * j as f32, -0.062),
                        p(width - 0.085, 1.04 + (top - 1.07) * j as f32, -0.062),
                        0.075,
                        trim,
                    )
                }
            }
            let fitting = if matches!(t, 2 | 4 | 5 | 7 | 10) {
                BRASS
            } else if matches!(t, 3 | 6 | 8) {
                STEEL
            } else {
                IRON
            };
            if t == 6 || t == 8 || t == 3 {
                let mid = width * 0.5;
                if t == 6 {
                    self.rod(
                        p(0.072, 0.151, 0.062),
                        p(width - 0.072, top - 0.088, 0.062),
                        0.094,
                        PINE,
                    )
                }
                if t == 8 {
                    // A cast iron rose at eye level and a heavy hammered ring.
                    self.stock(
                        p(mid, 1.586, 0.027),
                        p(mid, 1.586, 0.075),
                        axis * 0.22,
                        Y * 0.22,
                        0.125,
                        IRON,
                    );
                    for j in 0..8 {
                        let (sin, cos) = (j as f32 * TAU / 8.).sin_cos();
                        let a = mid + cos * 0.132;
                        let b = 1.586 + sin * 0.132;
                        self.boss(p(a, b, 0.077), side, 0.031, BRASS);
                    }
                    let circle = |i: usize| {
                        let (sin, cos) = (i as f32 * TAU / 12.).sin_cos();
                        p(mid + cos * 0.129, 1.431 + sin * 0.129, 0.104)
                    };
                    self.stock(
                        p(mid, 1.56, 0.06),
                        p(mid, 1.56, 0.114),
                        axis * 0.054,
                        Y * 0.053,
                        0.037,
                        BRASS,
                    );
                    for i in 0..12 {
                        self.rod(circle(i), circle(i + 1), 0.039, BRASS)
                    }
                }
                for y in [0.093, top] {
                    self.stock(
                        p(0.014, y, 0.056),
                        p(width - 0.014, y, 0.056),
                        Y * 0.049,
                        side * 0.013,
                        0.006,
                        IRON,
                    );
                    for j in 0..5 {
                        let x = width * (0.08 + j as f32 * 0.21);
                        self.boss(p(x, y, 0.071), side, 0.022, BRASS);
                    }
                }
            }
            for y in [0.255, top - 0.17] {
                self.stock(
                    p(0., y, 0.06),
                    p(width * 0.54, y, 0.06),
                    Y * 0.037,
                    side * 0.015,
                    0.006,
                    fitting,
                );
                for u in [0.053, 0.274, 0.462] {
                    self.boss(p(u * width, y, 0.077), side, 0.018, STEEL)
                }
            }
            for s in [-1., 1.] {
                let x = width - 0.151;
                self.stock(
                    p(x, 1.02, 0.04 * s),
                    p(x, 1.02, 0.073 * s),
                    Y * 0.119,
                    axis * 0.046,
                    0.028,
                    fitting,
                );
                self.stock(
                    p(x, 0.96, 0.092 * s),
                    p(x, 1.093, 0.092 * s),
                    side * 0.026,
                    axis * 0.021,
                    0.016,
                    BRASS,
                )
            }
        }
    }
    // The building pass is opaque. Set small, faceted lights into the
    // transom and tracery only, leaving the main sightlines open.
    fn light(&mut self, corners: [Vec3; 4]) {
        let centre = (corners[0] + corners[1] + corners[2] + corners[3]) * 0.25;
        for side in [-1., 1.] {
            let apex = centre + Z * (0.021 * side);
            let colours = [
                STEEL.lit(1.52),
                COPPER.lit(0.88),
                COPPER.lit(1.18),
                STEEL.lit(1.16),
            ];
            for i in 0..4 {
                let a = corners[i];
                let b = corners[(i + 1) % 4];
                let points = if side > 0. {
                    [a, b, apex]
                } else {
                    [b, a, apex]
                };
                self.face(points, colours[i], X, 0.);
            }
        }
    }

    fn arch_sash(&mut self, w: f32, top: f32, trim: Finish) {
        // A bentwood arch straddles the ironwork. The two faces join
        // inside the reveal, behind the applied jambs.
        let point = |i: usize, inset: f32| {
            let (s, c) = (PI * i as f32 / 10.).sin_cos();
            vec3(
                (w + 0.009 - inset) * c,
                top - 0.55 + (0.55 - inset) * s,
                -0.108,
            )
        };
        for i in 0..10 {
            self.prism(
                [
                    point(i, 0.),
                    point(i + 1, 0.),
                    point(i + 1, 0.065),
                    point(i, 0.065),
                ],
                Z * 0.216,
                trim,
            );
        }
    }

    pub(super) fn window(&mut self, t: usize) {
        let w = [0.63, 0.69, 0.75, 0.98, 1.00, 1.14, 0.476, 0.82, 0.77, 0.29][t];
        let top = if t == 7 { 2.26 } else { 2.03 };
        let low = if t == 7 {
            0.62
        } else if t == 9 {
            1.22
        } else {
            0.91
        };
        let kind = [0, 1, 3, 2, 4, 5, 7, 7, 8, 9][t];
        let trim = [
            OAK, TEAK, ASH, OAK, OAK, TEAK, MARBLE, MARBLE, STONE, BASALT,
        ][t];
        let cap = if t < 6 { HIGH - 0.077 } else { HIGH };
        let rough = w + 0.019;
        for s in [-1., 1.] {
            let (l, r) = if s > 0. { (rough, BAY) } else { (-BAY, -rough) };
            self.field(kind, l, r, 0., cap);
            self.post(s * (w + 0.059), 0., low, top, 0.118, 0.347, trim);
            if t == 0 {
                self.bound_post(s * 1.51, HIGH);
            } else if t < 6 {
                self.post(s * 1.526, 0., 0., cap, 0.147, 0.245, trim)
            }
            if t == 2 {
                let x = X * (s * (w + 0.059));
                self.inlay(x + Y * (low + 0.038), x + Y * (top - 0.038), 0.177, 2);
            }
        }
        self.field(kind, -rough, rough, 0., low);
        self.field(kind, -rough, rough, top, cap);
        self.rail(
            -w - 0.168,
            w + 0.168,
            low - 0.043,
            0.,
            0.094,
            0.391,
            trim.lit(1.24),
        );
        self.rail(-w - 0.125, w + 0.125, top + 0.043, 0., 0.11, 0.367, trim);
        if t < 6 {
            for y in [0.066, HIGH - 0.066] {
                self.rail(-BAY, BAY, y, 0., 0.132, 0.214, trim)
            }
        }
        if matches!(t, 0..=3 | 6 | 8) {
            // The return steps back from the jamb on both faces.
            let edge = match t {
                0 | 1 => PINE,
                2 => OAK,
                3 => ASH,
                _ => IRON,
            };
            for sign in [-1., 1.] {
                self.slab(
                    sign * (w - 0.016),
                    (top + low) * 0.5,
                    0.,
                    0.042,
                    top - low,
                    0.151,
                    edge,
                );
            }
            for y in [low + 0.02, top - 0.02] {
                self.slab(0., y, 0., w * 2., 0.048, 0.144, edge);
            }
        }
        match t {
            0 => self.bound_post(0., HIGH),
            1 => {
                for s in [-1., 1.] {
                    for i in 0..7 {
                        self.slab(
                            (w + 0.173 + i as f32 * 0.094) * s,
                            (low + top) * 0.5,
                            0.121,
                            0.091,
                            top - low,
                            0.054,
                            JADE,
                        )
                    }
                    for y in [low + 0.142, top - 0.142] {
                        self.slab(s * (w + 0.454), y, 0.159, 0.66, 0.065, 0.047, TEAK);
                        for x in [0.209, 0.698] {
                            self.rivet(vec3(s * (w + x), y, 0.184), 0.02, BRASS)
                        }
                    }
                }
            }
            2 | 4 => {
                if t == 2 {
                    self.arch_sash(w, top, trim);
                    self.inlay(
                        Y * (top + 0.043) - X * w,
                        Y * (top + 0.043) + X * w,
                        0.187,
                        3,
                    );
                }
                self.lattice(
                    -w,
                    w,
                    low,
                    top,
                    0.,
                    if t == 4 { 0.161 } else { 0.294 },
                    if t == 4 { TEAK } else { STEEL },
                )
            }
            5 => {
                // A shallow striped rain hood and contrasting scalloped edge.
                for i in 0..13 {
                    let x = (i as f32 - 6.) * 0.2;
                    let f = if i % 2 == 0 { CLOTH } else { RUSSET };
                    self.stock(
                        vec3(x, 2.27, 0.086),
                        vec3(x, 2.08, 0.334),
                        X * 0.1,
                        Y * 0.017,
                        0.,
                        f,
                    );
                    self.slab(x, 2.03, 0.334, 0.199, 0.116, 0.027, f);
                    self.rod(
                        vec3(x - 0.091, 1.982, 0.335),
                        vec3(x, 1.949, 0.335),
                        0.027,
                        f,
                    );
                    self.rod(
                        vec3(x + 0.091, 1.982, 0.335),
                        vec3(x, 1.949, 0.335),
                        0.027,
                        f,
                    )
                }
                self.rail(-1.34, 1.34, low - 0.094, 0.155, 0.064, 0.382, PINE);
            }
            6 => {
                self.post(0., 0., low, top, 0.058, 0.133, trim);
                for s in [-1., 1.] {
                    // Two fitted shoulders and the pointed lights beneath.
                    let peak = Y * top;
                    let corner = vec3(w * s, top - 0.411, 0.);
                    let band = 0.252;
                    let mut pane = [peak, corner, corner - Y * band, peak - Y * band];
                    if s > 0. {
                        pane.reverse();
                    }
                    self.light(pane);
                    self.prism(
                        [
                            peak + vec3(s * 0.003, 0.034, -0.129),
                            vec3(s * (w + 0.016), top + 0.034, -0.129),
                            corner + vec3(s * 0.016, 0.001, -0.129),
                            peak + vec3(s * 0.024, -0.014, -0.129),
                        ],
                        Z * 0.258,
                        trim.lit(0.91),
                    );
                    for q in [0., band] {
                        self.rod(
                            vec3(0., top - q, 0.),
                            vec3(w * s, top - q - 0.411, 0.),
                            0.084,
                            trim,
                        )
                    }
                }
            }
            7 => {
                let p = Y * ((top + low) * 0.5);
                self.circlet(p, 0.777, 0.107, 24, trim);
                self.circlet(p, 0.196, 0.06, 12, BRASS);
                for j in 0..8 {
                    let (s, c) = (j as f32 * TAU / 8.).sin_cos();
                    let v = vec3(c, s, 0.);
                    self.circlet(p + v * 0.486, 0.181, 0.044, 9, COPPER);
                    self.rod(p + v * 0.193, p + v * 0.318, 0.043, trim);
                    self.rod(p + v * 0.658, p + v * 0.74, 0.043, trim);
                }
            }
            9 => self.rail(-w - 0.058, w + 0.058, low + 0.26, 0., 0.043, 0.042, IRON),
            _ => {
                let n = if t == 3 { 4 } else { 3 };
                let bar = if t == 3 { 1.733 } else { 1.481 };
                if t == 3 {
                    for j in 0..n {
                        let x = -w + j as f32 * 2. * w / n as f32;
                        let next = x + 2. * w / n as f32;
                        self.light([
                            vec3(x, bar, 0.),
                            vec3(next, bar, 0.),
                            vec3(next, top, 0.),
                            vec3(x, top, 0.),
                        ]);
                    }
                    for side in [-1., 1.] {
                        for (sign, z) in [(-1., 0.079), (1., 0.105)] {
                            self.stock(
                                vec3(-sign * 1.458, 0.11, side * z),
                                vec3(sign * 1.093, low - 0.068, side * z),
                                Y * 0.049,
                                Z * 0.021,
                                0.008,
                                ASH,
                            );
                        }
                    }
                }
                for j in 1..n {
                    self.post(
                        -w + 2. * w * j as f32 / n as f32,
                        0.,
                        low,
                        top,
                        0.047,
                        0.058,
                        if t == 8 { IRON } else { OAK },
                    )
                }
                self.rail(
                    -w,
                    w,
                    bar,
                    0.,
                    0.066,
                    0.074,
                    if t == 8 { IRON } else { OAK },
                )
            }
        }
    }
}
