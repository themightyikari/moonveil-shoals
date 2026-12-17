//! Carpentry for the second set of plans. Wall leaves are drawn in their
//! parked positions, with the same walk-through opening as the edge test.
//! The roof courses and the rafters share a continuous height function.
use super::*;
use std::f32::consts::TAU;

const EDGE: f32 = 1.52;
const TEAK: Vec3 = Vec3::new(0.22, 0.069, 0.026);
const JADE: Vec3 = Vec3::new(0.052, 0.196, 0.153);
const BRONZE: Vec3 = Vec3::new(0.64, 0.305, 0.073);
const LIME: Vec3 = Vec3::new(0.751, 0.563, 0.303);
const OXIDE: Vec3 = Vec3::new(0.47, 0.109, 0.041);

impl Yard<'_> {
    pub(super) fn joinery(&mut self) {
        match self.b.kind {
            55..=66 => self.openings(),
            67..=81 => self.nipa(),
            94..=101 => self.carpentry(),
            _ => unreachable!("unexpected joinery plan"),
        }
    }
    fn rod(&mut self, a: Vec3, b: Vec3, d: f32, tint: Vec3, mat: f32) {
        let hint = if (b - a).normalize_or_zero().y.abs() > 0.95 {
            self.b.side()
        } else {
            Vec3::Y
        };
        self.member(a, b, d, d, hint, tint, mat, d * 0.29)
    }
    fn batten(&mut self, x: f32, z: f32, from: f32, to: f32, width: f32, depth: f32, col: Vec3) {
        self.member(
            self.at(x, from, z),
            self.at(x, to, z),
            width,
            depth,
            self.b.side(),
            col,
            OAK,
            0.007,
        )
    }
    fn face_boards(&mut self, l: f32, r: f32, b: f32, t: f32, z: f32, col: Vec3) {
        let n = ((r - l) / 0.176).round().max(1.) as i32;
        let pitch = (r - l) / n as f32;
        for j in 0..n {
            let x = l + (j as f32 + 0.5) * pitch;
            self.batten(x, z, b, t, pitch - 0.004, 0.065, col);
        }
    }
    fn ring(
        &mut self,
        center: Vec3,
        x: Vec3,
        y: Vec3,
        radius: f32,
        width: f32,
        count: i32,
        col: Vec3,
        mat: f32,
    ) {
        let p = |k: i32| {
            let (s, c) = (k as f32 * TAU / count as f32).sin_cos();
            center + (x * c + y * s) * radius
        };
        for i in 0..count {
            let a = p(i);
            let b = p(i + 1);
            let extra = (b - a).normalize_or_zero() * (width * 1.7 / count as f32);
            self.rod(a - extra, b + extra, width, col, mat)
        }
    }
    fn shutter(&mut self, center: f32, z: f32, width: f32, base: f32, top: f32, side: f32) {
        let l = center - width * 0.5;
        let r = center + width * 0.5;
        self.face_boards(l, r, base, top, z, JADE);
        for y in [base + 0.106, top - 0.106] {
            self.run(l, r, y, z + 0.045, 0.046, 0.092, END);
            for x in [l + 0.061, r - 0.061] {
                self.peg(self.at(x, y, z + 0.07), self.b.side(), 0.029)
            }
        }
        self.beam(
            self.at(center - side * width * 0.44, base + 0.14, z + 0.042),
            self.at(center + side * width * 0.44, top - 0.14, z + 0.042),
            0.039,
            0.071,
            END,
        );
        let p = self.at(center - width * 0.36 * side, (base + top) * 0.5, z + 0.081);
        self.rod(
            p - Vec3::Y * 0.088,
            p + Vec3::Y * 0.088,
            0.031,
            BRONZE,
            IRON,
        );
        for s in [-1., 1.] {
            let a = p + Vec3::Y * 0.078 * s;
            self.rod(a - self.b.side() * 0.058, a, 0.027, METAL, IRON);
        }
    }
    fn blades(&mut self, l: f32, r: f32, b: f32, t: f32, n: i32) {
        let h = (t - b) / n as f32;
        for k in 0..n {
            let p = self.at(0., b + h * (0.5 + k as f32), EDGE);
            let up = Vec3::Y + self.b.side() * 0.73;
            self.member(
                p + self.b.right() * l,
                p + self.b.right() * r,
                0.137,
                0.028,
                up,
                END,
                OAK,
                0.006,
            )
        }
    }
    fn openings(&mut self) {
        let k = self.b.kind;
        let z = EDGE;
        let face = self.b.side();
        let right = self.b.right();
        for s in [-1., 1.] {
            self.upright(1.485 * s, z, 0., HIGH, 0.152, FRAME);
            for y in [0.11, 2.31] {
                let p = self.at(1.485 * s, y, z);
                self.rod(p - Vec3::Y * 0.036, p + Vec3::Y * 0.036, 0.182, METAL, IRON);
                self.peg(p + face * 0.091, face, 0.036);
            }
        }
        self.run(-1.596, 1.596, 2.426, z, 0.168, 0.148, TEAK);
        let (l, r, b, t) = match k {
            55 | 61 => (-0.72, 0.72, 0., 2.134),
            56 => (-0.065, 1.247, 0.983, 2.057),
            57 => (-0.697, 0.697, 0.869, 2.096),
            58 => (-0.595, 0.595, 0.719, 1.909),
            59 => (-0.492, 1.365, 0.787, 2.182),
            60 => (-1.023, 1.023, 0.942, 1.924),
            62 => (-1.139, 1.139, 1.624, 2.206),
            63 | 64 => (-1.352, 1.352, 0.177, 2.188),
            65 => (-0.10, 1.34, 0., 2.134),
            _ => (-1.37, 0.281, 0.649, 2.141),
        };
        let board = if k == 66 || k == 62 {
            PLANK.lerp(JADE, 0.39)
        } else {
            PLANK
        };
        if l > -1.364 {
            self.face_boards(-1.43, l, 0.003, 2.352, z, board)
        }
        if r < 1.364 {
            self.face_boards(r, 1.43, 0.003, 2.352, z, board)
        }
        if b > 0. {
            self.face_boards(l, r, 0.003, b, z, board);
            self.run(-1.428, 1.428, 0.064, z, 0.112, 0.119, TEAK);
            self.run(l - 0.106, r + 0.106, b - 0.034, z, 0.223, 0.083, END);
        }
        self.face_boards(l, r, t, 2.352, z, board);
        self.run(l - 0.12, r + 0.12, t + 0.052, z, 0.134, 0.105, FRAME);
        for x in [l - 0.05, r + 0.05] {
            self.upright(x, z, b, t, 0.099, TEAK);
            self.peg(self.at(x, t - 0.063, z + 0.05), face, 0.033)
        }
        match k {
            55 | 56 | 57 | 61 => {
                // Parallel pockets, a travelling shutter and two hinged leaves.
                if k == 56 {
                    self.shutter(
                        if self.b.toggled { 0.591 } else { -0.765 },
                        z + 0.16,
                        1.306,
                        b,
                        t,
                        1.,
                    );
                } else {
                    for s in [-1., 1.] {
                        let top = if k == 61 { 1.088 } else { t };
                        self.shutter(
                            if self.b.toggled { 0.35 * s } else { 1.078 * s },
                            z + 0.154,
                            0.688,
                            b + 0.024,
                            top,
                            -s,
                        );
                        if k == 57 || k == 61 {
                            for y in [b + 0.161, top - 0.168] {
                                let p = self.at(0.72 * s, y, z + 0.155);
                                self.rod(
                                    p - Vec3::Y * 0.102,
                                    p + Vec3::Y * 0.102,
                                    0.048,
                                    METAL,
                                    IRON,
                                );
                                self.rod(p - face * 0.149, p, 0.036, BRONZE, IRON);
                            }
                        }
                    }
                }
                if k == 55 || k == 56 {
                    let track = self.at(0., t + 0.093, z + 0.157);
                    self.rod(
                        track - right * 1.515,
                        track + right * 1.515,
                        0.054,
                        METAL,
                        IRON,
                    );
                    for x in [-1.321, -0.881, 0.881, 1.321] {
                        let p = track + right * x;
                        self.rod(p - face * 0.114, p, 0.051, FRAME, OAK);
                        if x < 0. || k == 55 {
                            self.rod(
                                p - Vec3::Y * 0.153,
                                p + Vec3::Y * 0.029,
                                0.037,
                                BRONZE,
                                IRON,
                            )
                        }
                    }
                }
            }
            58 => {
                // A true circular cutout. The joined staves meet the outside
                // of a two-sided brass rim at the height of each chord.
                for j in 0..24 {
                    let x = (j as f32 + 0.5) / 24. * (r - l) + l;
                    let dy = (0.278 - x * x).max(0.).sqrt();
                    if dy == 0. {
                        self.batten(x, z, b, t, 0.049, 0.064, TEAK)
                    } else {
                        self.batten(x, z, b, 1.314 - dy, 0.049, 0.064, TEAK);
                        self.batten(x, z, 1.314 + dy, t, 0.049, 0.064, TEAK)
                    }
                }
                let p = self.at(0., 1.314, z);
                self.ring(p, right, Vec3::Y, 0.514, 0.123, 28, FRAME, OAK);
                for s in [-1., 1.] {
                    let c = p + face * s * 0.069;
                    self.ring(c, right, Vec3::Y, 0.483, 0.049, 28, BRONZE, IRON);
                    for j in 0..12 {
                        let (sin, cos) = (TAU * (j as f32 + 0.5) / 12.).sin_cos();
                        self.peg(c + (right * sin + Vec3::Y * cos) * 0.553, face * s, 0.028)
                    }
                }
            }
            59 => {
                self.upright(0.839, z, b, t, 0.064, FRAME);
                self.run(l, r, 1.814, z, 0.075, 0.071, FRAME);
                for i in 1..7 {
                    self.upright(l + (r - l) * i as f32 / 7., z, 1.832, t, 0.034, END)
                }
                for x in [l + 0.127, 1.161] {
                    self.beam(
                        self.at(x, b - 0.34, z),
                        self.at(x, b - 0.081, z + 0.223),
                        0.074,
                        0.071,
                        FRAME,
                    )
                }
                self.run(
                    l - 0.063,
                    r + 0.062,
                    b - 0.024,
                    z + 0.195,
                    0.257,
                    0.064,
                    JADE,
                );
            }
            60 => {
                // A hinged awning with stays above an outward serving board.
                self.run(
                    l - 0.107,
                    r + 0.107,
                    b - 0.022,
                    z + 0.287,
                    0.472,
                    0.067,
                    END,
                );
                self.run(
                    l - 0.124,
                    r + 0.124,
                    b - 0.031,
                    z + 0.523,
                    0.038,
                    0.093,
                    TEAK,
                );
                for j in 0..12 {
                    let x = l + (j as f32 + 0.5) * (r - l) / 12.;
                    self.beam(
                        self.at(x, t + 0.112, z + 0.079),
                        self.at(x, t - 0.081, z + 0.751),
                        (r - l) / 12. - 0.003,
                        0.061,
                        if j % 2 == 0 { OXIDE } else { LIME },
                    );
                }
                for s in [-1., 1.] {
                    self.beam(
                        self.at(s * 0.87, b - 0.394, z),
                        self.at(s * 0.87, b - 0.076, z + 0.451),
                        0.068,
                        0.077,
                        FRAME,
                    );
                    self.beam(
                        self.at(s * 0.985, t - 0.482, z + 0.031),
                        self.at(s * 0.985, t - 0.123, z + 0.69),
                        0.044,
                        0.055,
                        FRAME,
                    );
                }
            }
            62 | 66 => {
                let split = if k == 62 { 0. } else { -0.846 };
                self.upright(split, z, b, t, 0.075, TEAK);
                self.blades(l, r, b, t, if k == 62 { 5 } else { 13 });
                if k == 66 {
                    self.run(l, r, 1.362, z, 0.169, 0.071, FRAME);
                    self.upright(0.825, z, 0.098, 2.339, 0.106, FRAME)
                }
            }
            63 | 64 => {
                if k == 63 {
                    for j in 0..46 {
                        let x = l + (j as f32 + 0.5) * (r - l) / 46.;
                        let p = self.at(x, b, z);
                        let color = if j % 5 == 0 { ROPE } else { REED };
                        self.rod(p, p + Vec3::Y * (t - b), 0.059, color, CORD);
                    }
                    for j in 0..5 {
                        let p = self.at(0., b + 0.12 + (j as f32) * 0.437, z + 0.036);
                        for dy in [-0.012, 0.012] {
                            let o = p + Vec3::Y * dy;
                            self.rod(o + right * l, o + right * r, 0.019, TEAK, CORD)
                        }
                    }
                } else {
                    // Two interleaved layers, trimmed at the battens rather than
                    // repeating a square lattice outside the edge frame.
                    for s in [-1., 1.] {
                        for i in -11..=11 {
                            let mid = (t + b) * 0.5 + i as f32 * 0.195;
                            let x0 = (b - mid).max(l);
                            let x1 = (t - mid).min(r);
                            if x1 - x0 < 0.06 {
                                continue;
                            }
                            self.member(
                                self.at(s * x0, mid + x0, z + s * 0.016),
                                self.at(s * x1, mid + x1, z + s * 0.016),
                                0.029,
                                0.115,
                                Vec3::Y,
                                if i % 4 == 0 { JADE } else { LIME },
                                CORD,
                                0.006,
                            )
                        }
                    }
                }
                self.upright(0., z, 0.12, 2.355, 0.105, FRAME);
                self.run(-1.433, 1.433, 1.066, z, 0.128, 0.094, FRAME);
            }
            65 => {
                self.run(-1.406, l, 0.09, z, 0.106, 0.137, FRAME);
                self.beam(
                    self.at(-1.395, 0.134, z + 0.058),
                    self.at(l - 0.095, t, z + 0.058),
                    0.053,
                    0.104,
                    FRAME,
                );
                let p = self.at(-0.779, 1.159, z + 0.112);
                for s in [-1., 1.] {
                    for d in [-1., 1.] {
                        self.rod(
                            p + right * (0.361 * s),
                            p + Vec3::Y * (0.512 * d),
                            0.055,
                            JADE,
                            OAK,
                        )
                    }
                }
            }
            _ => {}
        }
    }

    // Four independent heights let the cut courses cross a hip or a valley
    // without leaving a gap in the thin roof seen from inside a dwelling.
    fn bundle(&mut self, top: [Vec3; 4], color: Vec3) {
        let [a, b, c, d] = top;
        let [e, f, g, h] = top.map(|p| p - Vec3::Y * 0.076);
        let seed = self.rand() * 8.;
        for (i, quad) in [
            [a, b, c, d],
            [h, g, f, e],
            [a, e, f, b],
            [b, f, g, c],
            [c, g, h, d],
            [d, h, e, a],
        ]
        .into_iter()
        .enumerate()
        {
            let [q, r, s, t] = quad;
            let normal = (r - q).cross(t - q).normalize();
            let first = self.m.vtx.len() as u32;
            let tone = if i == 0 {
                color
            } else if i == 1 {
                color * 0.58
            } else {
                color * 0.72
            };
            let y = q.distance(r);
            let x = q.distance(t);
            for (pt, u, v) in [(q, 0., 0.), (r, 0., y), (s, x, y), (t, x, 0.)] {
                self.m.v(pt, normal, tone, 4.25, 0.96);
                self.m.motion([CORD, 64. + seed + u, v + seed * 0.16, seed]);
            }
            self.m.quad(first, first + 1, first + 2, first + 3)
        }
    }
    fn nipa(&mut self) {
        let k = self.b.kind;
        let side = self.b.side();
        let right = self.b.right();
        let ridge = match k {
            67 => 0.27,
            68 => 1.063,
            71 => 0.894,
            _ => 1.641,
        };
        let height = |x: f32, z: f32| {
            let u = x.abs() / 1.64;
            let v = z.abs() / 1.64;
            let rise = match k {
                67 | 68 => {
                    (1. - u.max((z.abs() - ridge) / (1.64 - ridge)))
                        * if k == 67 { 1.127 } else { 0.901 }
                }
                69 => 0.626 * (x - 0.238 * z).abs(),
                70 => 0.439 * (1.64 - x.max(z)),
                71 => ((1. - u) * 1.137).min(1.137 - (z.abs() - ridge) * 0.84),
                72 => (1. - u) * 1.09,
                73 => (1. - u) * 0.98,
                74 => (1. - u) * 0.79,
                75 | 76 => (1. - u) * 1.086,
                77 => {
                    if x < 0.32 {
                        (x + 1.64) * 0.374
                    } else {
                        0.733 - (x - 0.32) * 0.226
                    }
                }
                78 => 0.313 * (1.64 - x),
                79 => 0.937 * (1. - u).powi(2) + 0.292 * u * u * v * v,
                81 => (1. - u) * 0.853 + 0.026 * (1.64 - z),
                _ => (1. - u) * 0.853,
            };
            HIGH + 0.093 + rise
        };
        let surface = |yard: &Self, x: f32, z: f32, h: f32| yard.at(x, height(x, z) + h, z);
        for z in [-1.353, 1.353] {
            for sign in [-1., 1.] {
                let x = sign * 1.352;
                let post = height(x, z) - 0.147;
                self.upright(x, z, 0.002, post, 0.136, FRAME);
                self.beam(
                    self.at(x, 2.001, z),
                    self.at(sign * 0.94, 2.435, z),
                    0.087,
                    0.081,
                    TEAK,
                );
                for j in 0..3 {
                    let p = self.at(x, 2.226 + 0.031 * j as f32, z);
                    self.member(p, p + Vec3::Y * 0.029, 0.17, 0.17, side, ROPE, CORD, 0.026)
                }
            }
            self.run(-1.473, 1.473, HIGH - 0.065, z, 0.143, 0.129, FRAME)
        }
        // Drag each rafter down under its own strip. Extra joints on corners
        // prevent a straight timber from piercing a swept or concave pitch.
        for z in [-1.583, -1.353, -0.51, 0.51, 1.353, 1.583] {
            let divisions = if matches!(k, 67..=71 | 79) { 10 } else { 2 };
            for i in 0..divisions {
                let a = 1.64 * (2. * i as f32 / divisions as f32 - 1.);
                let b = 1.64 * (2. * (i + 1) as f32 / divisions as f32 - 1.);
                if k == 73 && divisions == 2 {
                    let sign = (a + b).signum();
                    self.beam(
                        surface(self, sign * 0.272, z, -0.129),
                        surface(self, sign * 1.69, z, -0.129),
                        0.093,
                        0.108,
                        TEAK,
                    );
                } else {
                    self.beam(
                        surface(self, a, z, -0.139),
                        surface(self, b, z, -0.139),
                        0.093,
                        0.108,
                        TEAK,
                    )
                }
            }
        }
        for row in -6..6 {
            let xa = row as f32 * 1.64 / 6.;
            let xb = (row + 1) as f32 * 1.64 / 6.;
            if k == 73 && (-1..1).contains(&row) {
                continue;
            }
            for n in -10..10 {
                if (75..=76).contains(&k) && (1..5).contains(&row) && (-3..3).contains(&n) {
                    continue;
                }
                let za = n as f32 * 0.164;
                let zb = (n + 1) as f32 * 0.164;
                let variance = self.rand() * 0.016;
                let right_drains = height(xa, za) > height(xb, za);
                let eave = 0.011 + self.rand() * 0.036;
                let (x0, x1, h0, h1) = if right_drains {
                    (xa, xb + eave, 0.001, 0.043)
                } else {
                    (xa - eave, xb, 0.043, 0.001)
                };
                let top = [
                    surface(self, x0, za, variance + h0),
                    surface(self, x0, zb, variance + h0),
                    surface(self, x1, zb, variance + h1),
                    surface(self, x1, za, variance + h1),
                ];
                let tone = match k {
                    67 | 79 => REED.lerp(JADE, 0.39),
                    69 | 71 | 76 => REED.lerp(OXIDE, 0.33),
                    78 | 80 => REED.lerp(LIME, 0.38),
                    _ => REED,
                } * (0.86 + self.rand() * 0.22);
                self.bundle(top, tone);
                // Tucked reed stems break up the ends of each exposed fan.
                if matches!(row, -6 | 5) || n == -10 || n == 9 {
                    let start = top[0].lerp(top[1], 0.35) + Vec3::Y * 0.005;
                    let end = top[3].lerp(top[2], 0.52) + Vec3::Y * 0.005;
                    self.rod(start, end, 0.017, tone * 1.16, CORD)
                }
            }
        }
        let peak = if k == 77 { 0.32 } else { 0. };
        if !matches!(k, 69 | 70 | 73 | 78) {
            let a = surface(self, peak, -ridge, 0.051);
            let b = surface(self, peak, ridge, 0.051);
            self.beam(a - side * 0.08, b + side * 0.08, 0.207, 0.145, TEAK);
            for i in -3..=3 {
                let p = a.lerp(b, 0.50 + i as f32 * 0.151);
                self.member(
                    p - side * 0.027,
                    p + side * 0.027,
                    0.237,
                    0.179,
                    Vec3::Y,
                    ROPE,
                    CORD,
                    0.033,
                )
            }
        }
        match k {
            67 | 68 | 71 => {
                for sign in [-1., 1.] {
                    let start = surface(self, 0., sign * ridge, 0.047);
                    let spread = if k == 71 { 0.904 } else { 1.64 };
                    for x in [-spread, spread] {
                        let p = surface(self, x, sign * 1.64, 0.059);
                        self.beam(start, p, 0.132, 0.103, END)
                    }
                    if k == 71 {
                        self.run(
                            -spread,
                            spread,
                            height(0., 1.64) - 0.075,
                            sign * 1.646,
                            0.143,
                            0.092,
                            TEAK,
                        );
                    }
                }
            }
            69 => {
                let p = surface(self, -0.392, -1.648, 0.042);
                let q = surface(self, 0.392, 1.648, 0.042);
                self.beam(p, q, 0.194, 0.054, JADE);
                for s in [-1., 1.] {
                    let off = Vec3::Y * 0.068 + right * s * 0.097;
                    self.beam(p + off, q + off, 0.049, 0.121, FRAME);
                }
            }
            70 => {
                let a = surface(self, -1.648, -1.648, 0.061);
                let b = surface(self, 1.648, 1.648, 0.061);
                self.beam(a, b, 0.202, 0.147, END);
                for i in 0..6 {
                    let p = a.lerp(b, 0.03 + i as f32 * 0.186);
                    let axis = (b - a).normalize();
                    self.member(
                        p - axis * 0.033,
                        p + axis * 0.033,
                        0.224,
                        0.177,
                        Vec3::Y,
                        ROPE,
                        CORD,
                        0.02,
                    )
                }
            }
            72 => {
                let apex = surface(self, 0., 1.649, -0.159);
                self.run(-1.539, 1.539, HIGH - 0.032, 1.62, 0.15, 0.142, TEAK);
                for i in -3..=3 {
                    self.beam(
                        apex,
                        self.at(i as f32 * 0.393, HIGH + 0.011, 1.621),
                        0.068,
                        0.089,
                        END,
                    )
                }
                self.ring(
                    apex + side * 0.058,
                    right,
                    Vec3::Y,
                    0.154,
                    0.059,
                    16,
                    JADE,
                    OAK,
                );
                self.rod(apex - side * 0.082, apex + side * 0.14, 0.11, BRONZE, IRON)
            }
            73 => {
                let y = height(0., 0.) + 0.263;
                for s in [-1., 1.] {
                    for z in [-1.391, 0., 1.391] {
                        self.upright(s * 0.311, z, height(0.311, z) - 0.08, y - 0.1, 0.084, FRAME)
                    }
                    for i in -8..=8 {
                        let z = i as f32 * 0.194;
                        self.member(
                            self.at(0., y, z),
                            self.at(s * 0.53, y - 0.146, z),
                            0.191,
                            0.103,
                            Vec3::Y,
                            LIME,
                            CORD,
                            0.015,
                        )
                    }
                }
                self.beam(
                    self.at(0., y + 0.04, -1.708),
                    self.at(0., y + 0.04, 1.708),
                    0.169,
                    0.116,
                    FRAME,
                )
            }
            74 => {
                for x in [-1., 1.] {
                    for i in -3..=3 {
                        let z = i as f32 * 0.484;
                        let tip = surface(self, x * 1.936, z, -0.149);
                        self.beam(surface(self, x * 1.08, z, -0.149), tip, 0.122, 0.137, END);
                        self.rod(
                            tip - right * x * 0.048,
                            tip + right * x * 0.036,
                            0.151,
                            JADE,
                            OAK,
                        );
                        self.peg(tip + right * x * 0.037, right * x, 0.036);
                    }
                }
            }
            75 | 76 => {
                let lo = 1.64 / 6.;
                let hi = 5. * lo;
                let head = height(lo, 0.);
                let sill = height(hi, 0.);
                for z in [-0.504, 0.504] {
                    self.beam(
                        surface(self, lo, z, 0.036),
                        surface(self, hi, z, 0.036),
                        0.099,
                        0.096,
                        TEAK,
                    );
                }
                for x in [lo, hi] {
                    self.beam(
                        surface(self, x, -0.564, 0.046),
                        surface(self, x, 0.564, 0.046),
                        0.126,
                        0.122,
                        FRAME,
                    );
                }
                if k == 75 {
                    for i in -3..=3 {
                        let z = i as f32 * 0.146;
                        self.beam(
                            self.at(lo, head + 0.119, z),
                            self.at(hi, head + 0.285, z),
                            0.141,
                            0.06,
                            JADE,
                        );
                    }
                    for s in [-1., 1.] {
                        self.rod(
                            self.at(hi - 0.314, sill + 0.271, s * 0.499),
                            self.at(hi - 0.199, head + 0.24, s * 0.499),
                            0.045,
                            METAL,
                            IRON,
                        );
                    }
                } else {
                    for s in [-1., 1.] {
                        self.upright(hi, s * 0.482, sill, head + 0.092, 0.082, TEAK);
                        for n in 0..6 {
                            let x = lo + (hi - lo) * (n as f32 + 0.5) / 6.;
                            self.batten(
                                x,
                                0.489 * s,
                                height(x, 0.),
                                head + 0.054,
                                0.179,
                                0.061,
                                PLANK,
                            )
                        }
                        for i in 0..6 {
                            let x = lo - 0.011 + i as f32 * 0.222;
                            self.member(
                                self.at(x, head + 0.393, 0.),
                                self.at(x, head + 0.062, s * 0.642),
                                0.22,
                                0.09,
                                Vec3::Y,
                                REED,
                                CORD,
                                0.017,
                            )
                        }
                    }
                    self.upright(hi, 0., sill, head + 0.368, 0.076, FRAME);
                    self.beam(
                        self.at(hi, head, -0.541),
                        self.at(hi, head, 0.541),
                        0.088,
                        0.093,
                        FRAME,
                    );
                    self.beam(
                        self.at(hi, sill + 0.361, -0.503),
                        self.at(hi, sill + 0.361, 0.503),
                        0.048,
                        0.051,
                        END,
                    );
                }
            }
            77 => {
                for i in -10..10 {
                    let z = 0.164 * (i as f32 + 0.5);
                    self.member(
                        surface(self, 1.471, z, 0.033),
                        surface(self, 2.032, z, 0.026),
                        0.163,
                        0.109,
                        Vec3::Y,
                        LIME,
                        CORD,
                        0.025,
                    )
                }
                for z in [-1.35, 1.35] {
                    self.beam(
                        self.at(1.35, 2.039, z),
                        self.at(1.916, 2.707, z),
                        0.09,
                        0.119,
                        FRAME,
                    )
                }
                self.beam(
                    self.at(1.955, 2.702, -1.657),
                    self.at(1.955, 2.702, 1.657),
                    0.117,
                    0.119,
                    JADE,
                )
            }
            78 => {
                for sign in [-1., 1.] {
                    for i in 0..15 {
                        let x = -1.531 + 0.197 * i as f32;
                        self.batten(
                            x,
                            sign * 1.561,
                            HIGH - 0.075,
                            height(x, 0.) - 0.125,
                            0.192,
                            0.073,
                            PLANK,
                        )
                    }
                }
                self.beam(
                    surface(self, -1.647, -1.681, -0.071),
                    surface(self, -1.647, 1.681, -0.071),
                    0.131,
                    0.214,
                    TEAK,
                )
            }
            79 => {
                for s in [-1., 1.] {
                    for j in -6..6 {
                        let at = |t: i32| surface(self, 1.64 * (t as f32) / 6., 1.644 * s, 0.);
                        self.beam(at(j), at(j + 1), 0.118, 0.139, JADE)
                    }
                    for x in [-1.64, 1.64] {
                        let p = surface(self, x, s * 1.64, 0.);
                        self.rod(p, p + Vec3::Y * 0.205, 0.078, TEAK, OAK);
                        self.rod(
                            p + Vec3::Y * 0.163,
                            p + Vec3::Y * 0.227,
                            0.092,
                            BRONZE,
                            IRON,
                        )
                    }
                }
            }
            80 | 81 => {
                for sign in [-1., 1.] {
                    let x = 1.718 * sign;
                    for (offset, h, w, tall) in [
                        (0., -0.125, 0.211, 0.036),
                        (-0.09, -0.059, 0.036, 0.128),
                        (0.09, -0.059, 0.036, 0.128),
                    ] {
                        let shift = right * offset;
                        self.beam(
                            surface(self, sign * 1.64, -1.675, h) + shift + right * 0.078 * sign,
                            surface(self, sign * 1.64, 1.675, h) + shift + right * 0.078 * sign,
                            w,
                            tall,
                            JADE,
                        )
                    }
                    for i in -2..=2 {
                        let z = i as f32 * 0.73;
                        let start = self.at(x, height(sign * 1.64, z) - 0.16, z);
                        self.rod(
                            start - right * 0.32 * sign,
                            start + right * 0.103 * sign,
                            0.042,
                            METAL,
                            IRON,
                        )
                    }
                    if k == 81 {
                        let pipe = self.at(x, 0., 1.381);
                        self.rod(
                            pipe + Vec3::Y * 0.24,
                            pipe + Vec3::Y * 2.49,
                            0.153,
                            END,
                            OAK,
                        );
                        for y in [0.364, 1.098, 1.947, 2.292] {
                            let at = pipe + Vec3::Y * y;
                            self.rod(
                                at - Vec3::Y * 0.034,
                                at + Vec3::Y * 0.034,
                                0.173,
                                METAL,
                                IRON,
                            );
                            self.rod(at - right * 0.361 * sign, at, 0.054, FRAME, OAK)
                        }
                        self.rod(
                            pipe + Vec3::Y * 0.294,
                            pipe + side * 0.371 + Vec3::Y * 0.103,
                            0.151,
                            TEAK,
                            OAK,
                        )
                    }
                }
            }
            _ => {}
        }
    }

    fn joiner_bench(&mut self, h: f32, paint: Vec3) {
        for x in [-0.694, 0.694] {
            self.beam(
                self.at(x, h - 0.152, -0.427),
                self.at(x, h - 0.152, 0.427),
                0.122,
                0.114,
                FRAME,
            );
            for z in [-0.323, 0.323] {
                self.upright(x, z, 0.003, h - 0.077, 0.118, FRAME);
                let p = self.at(x, 0.086, z);
                self.rod(p - Vec3::Y * 0.059, p + Vec3::Y * 0.048, 0.161, paint, OAK);
                self.beam(
                    self.at(x, h - 0.4, z),
                    self.at(0.57 * x, h - 0.167, z),
                    0.054,
                    0.061,
                    PLANK,
                );
            }
        }
        for z in [-0.334, 0.334] {
            self.run(-0.744, 0.744, h - 0.153, z, 0.065, 0.113, paint);
            self.run(-0.746, 0.746, 0.164, z, 0.078, 0.062, TEAK);
        }
        for i in -2..=2 {
            let z = i as f32 * 0.17;
            self.run(-0.872, 0.872, h - 0.048, z, 0.168, 0.093, END);
            for x in [-0.708, 0.708] {
                self.peg(self.at(x, h, z), Vec3::Y, 0.027)
            }
        }
    }
    // Turned shafts have separate collars, a visible helical thread and a
    // sliding handle. Run rightwards on a vise and vertically on a press.
    fn screw(&mut self, base: Vec3, dir: Vec3, lever: Vec3, length: f32, r: f32) {
        let other = dir.cross(lever);
        let end = base + dir * length;
        self.rod(base, end, r * 1.74, METAL, IRON);
        let mut prev = base + lever * r;
        for n in 1..=43 {
            let u = n as f32 / 43.;
            let (s, c) = (u * TAU * 5.).sin_cos();
            let next = base + dir * (length * 0.83 * u) + (lever * c + other * s) * r;
            self.rod(prev, next, r * 0.338, BRONZE, IRON);
            prev = next;
        }
        self.rod(end - dir * 0.069, end, 2.74 * r, TEAK, OAK);
        let pivot = end - dir * 0.035;
        let a = pivot - lever * 0.13;
        let b = pivot + lever * 0.183;
        self.rod(a, b, r * 0.79, END, OAK);
        for p in [a, b] {
            self.rod(p - lever * 0.013, p + lever * 0.013, r * 1.37, BRONZE, IRON)
        }
    }
    fn carpentry(&mut self) {
        let k = self.b.kind;
        let right = self.b.right();
        let side = self.b.side();
        let up = Vec3::Y;
        match k {
            94 | 95 => {
                // Splayed trestles. The saw cradle has a barked log resting
                // in both forks, the buck has a loose ladder of squared stock.
                let cradle = k == 94;
                let h = if cradle { 1.034 } else { 1.185 };
                for x in [-0.526, 0.526] {
                    for s in [-1., 1.] {
                        let a = self.at(x + s * 0.058, 0.029, 0.399 * s);
                        let b = self.at(x + s * 0.058, h, -0.258 * s);
                        self.beam(a, b, 0.109, 0.097, if cradle { PLANK } else { JADE });
                    }
                    let p = self.at(x, h * 0.607, 0.);
                    self.rod(p - right * 0.139, p + right * 0.139, 0.064, METAL, IRON);
                    for j in -2..=2 {
                        let pos = p + up * j as f32 * 0.021;
                        self.member(
                            pos - up * 0.01,
                            pos + up * 0.01,
                            0.242,
                            0.161,
                            side,
                            ROPE,
                            CORD,
                            0.027,
                        )
                    }
                }
                for s in [-1., 1.] {
                    self.run(-0.676, 0.676, 0.258, 0.29 * s, 0.074, 0.092, FRAME);
                    if !cradle {
                        self.upright(0.53 * s, -0.278, 0.98, 1.302, 0.092, END);
                        self.run(-0.764, 0.764, 1.094, s * 0.186, 0.082, 0.092, TEAK)
                    }
                }
                if cradle {
                    let center = self.at(0., 0.937, 0.);
                    self.rod(
                        center - right * 0.854,
                        center + right * 0.831,
                        0.282,
                        TEAK,
                        OAK,
                    );
                    for i in 0..13 {
                        let (s, c) = (i as f32 * TAU / 13.).sin_cos();
                        let p = center + (up * s + side * c) * 0.139;
                        self.rod(p - right * 0.841, p + right * 0.814, 0.022, FRAME, OAK)
                    }
                    for d in [-1., 1.] {
                        let p = center + right * if d < 0. { -0.854 } else { 0.831 };
                        self.rod(p, p + right * d * 0.007, 0.233, END, OAK);
                        self.ring(
                            p + right * d * 0.008,
                            up,
                            side,
                            0.074,
                            0.009,
                            12,
                            PLANK,
                            OAK,
                        )
                    }
                    // A shallow kerf between the two cradles.
                    self.member(
                        center + up * 0.132,
                        center + up * 0.147,
                        0.017,
                        0.118,
                        side,
                        METAL,
                        IRON,
                        0.003,
                    )
                } else {
                    for n in 0..4 {
                        self.run(
                            -0.823 + 0.032 * n as f32,
                            0.834,
                            1.175,
                            -0.133 + n as f32 * 0.096,
                            0.091,
                            0.068,
                            END,
                        )
                    }
                    self.beam(
                        self.at(-0.517, 0.307, -0.26),
                        self.at(0.543, 0.692, 0.034),
                        0.053,
                        0.097,
                        PLANK,
                    )
                }
            }
            96 => {
                self.joiner_bench(0.641, JADE);
                for x in [-0.646, 0.646] {
                    self.upright(x, 0., 0.634, 1.455, 0.153, TEAK);
                    self.beam(
                        self.at(x, 0.652, -0.275),
                        self.at(x, 1.03, 0.),
                        0.062,
                        0.08,
                        FRAME,
                    );
                    self.beam(
                        self.at(x, 0.652, 0.275),
                        self.at(x, 1.03, 0.),
                        0.062,
                        0.08,
                        FRAME,
                    );
                    let p = self.at(x, 1.306, 0.);
                    self.rod(p - up * 0.022, p + up * 0.022, 0.19, METAL, IRON)
                }
                self.run(-0.811, 0.811, 1.389, 0., 0.188, 0.128, PLANK);
                for n in 0..3 {
                    self.run(
                        -0.521,
                        0.543,
                        0.679 + n as f32 * 0.078,
                        0.,
                        0.449,
                        0.072,
                        PLANK,
                    )
                }
                self.run(-0.542, 0.542, 0.943, 0., 0.491, 0.137, JADE);
                for x in [-0.29, 0.29] {
                    let base = self.at(x, 1.013, 0.);
                    self.rod(base, base + up * 0.036, 0.184, BRONZE, IRON);
                    self.screw(
                        base + up * 0.031,
                        up,
                        (right + side * 0.48).normalize(),
                        0.581,
                        0.048,
                    )
                }
            }
            97 => {
                self.joiner_bench(0.597, OXIDE);
                // Copper-lined steam chest, binding hoops and a bent outlet.
                for s in [-1., 1.] {
                    self.run(-0.715, 0.715, 0.957, s * 0.216, 0.079, 0.571, TEAK);
                    for i in 0..5 {
                        self.run(
                            -0.716,
                            0.717,
                            0.694 + 0.114 * i as f32,
                            s * 0.264,
                            0.041,
                            0.109,
                            PLANK,
                        )
                    }
                    for n in 0..4 {
                        self.batten(
                            0.668 * s,
                            0.219 - 0.145 * n as f32,
                            0.61,
                            1.234,
                            0.104,
                            0.14,
                            END,
                        );
                    }
                    self.run(-0.761, 0.761, 1.257, s * 0.153, 0.302, 0.061, END);
                }
                for x in [-0.534, 0.533] {
                    for sign in [-1., 1.] {
                        self.member(
                            self.at(x, 0.638, sign * 0.289),
                            self.at(x, 1.288, sign * 0.289),
                            0.071,
                            0.016,
                            side,
                            BRONZE,
                            IRON,
                            0.004,
                        );
                        self.peg(self.at(x, 1.212, sign * 0.298), side * sign, 0.027)
                    }
                    self.member(
                        self.at(x, 1.29, -0.297),
                        self.at(x, 1.29, 0.297),
                        0.075,
                        0.014,
                        up,
                        BRONZE,
                        IRON,
                        0.004,
                    )
                }
                self.run(-0.745, 0.745, 0.636, 0., 0.61, 0.082, FRAME);
                let p = self.at(0.192, 1.266, -0.049);
                self.rod(p, p + up * 0.141, 0.09, BRONZE, IRON);
                let mut a = p + up * 0.134;
                for n in 1..=7 {
                    let (s, c) = (n as f32 * TAU / 28.).sin_cos();
                    let b = p + up * (0.134 + 0.089 * s) + right * 0.089 * (1. - c);
                    self.rod(a, b, 0.084, BRONZE, IRON);
                    a = b;
                }
                self.rod(a, a + right * 0.098, 0.082, BRONZE, IRON);
                self.rod(a + right * 0.098, a + right * 0.106, 0.061, METAL, IRON);
            }
            98 => {
                self.joiner_bench(0.834, FRAME);
                for x in [-0.342, 0.198] {
                    self.batten(x, 0.082, 0.828, 1.187, 0.173, 0.428, TEAK);
                    self.beam(
                        self.at(x, 1.185, -0.156),
                        self.at(x, 1.185, 0.317),
                        0.187,
                        0.047,
                        JADE,
                    );
                    let p = self.at(x, 1.078, 0.299);
                    self.peg(p, side, 0.033);
                }
                for i in 0..3 {
                    self.run(
                        -0.535,
                        0.493,
                        0.909,
                        0.236 - i as f32 * 0.158,
                        0.056,
                        0.065,
                        PLANK,
                    )
                }
                self.screw(self.at(0.243, 1.064, 0.102), right, side, 0.535, 0.049);
                self.batten(-0.217, -0.067, 0.934, 1.241, 0.068, 0.318, END);
                self.run(-0.709, -0.562, 0.864, 0., 0.682, 0.062, END)
            }
            99 => {
                // Solid grindstone with separate rim, bronze hub, offset crank
                // and cooling trough. Each face has its own hard edge.
                let c = self.at(0., 0.935, 0.049);
                let radius = 0.478;
                for z in [-0.148, 0.245] {
                    for s in [-1., 1.] {
                        self.beam(
                            self.at(s * 0.552, 0.036, z),
                            self.at(0., 0.973, z),
                            0.109,
                            0.109,
                            FRAME,
                        );
                    }
                    self.run(-0.52, 0.52, 0.243, z, 0.086, 0.13, PLANK);
                    self.run(-0.176, 0.176, 0.94, z, 0.11, 0.142, JADE);
                }
                for x in [-0.459, 0.459] {
                    self.beam(
                        self.at(x, 0.083, -0.304),
                        self.at(x, 0.083, 0.352),
                        0.172,
                        0.166,
                        TEAK,
                    )
                }
                let gray = Vec3::new(0.315, 0.312, 0.256);
                let segment = |i: i32| {
                    let (s, c) = (TAU * i as f32 / 32.).sin_cos();
                    right * c + up * s
                };
                for i in 0..32 {
                    let a = segment(i);
                    let b = segment(i + 1);
                    let p = c + a * radius;
                    let q = c + b * radius;
                    let normal = (a + b).normalize();
                    let first = self.m.vtx.len() as u32;
                    for v in [
                        p - side * 0.098,
                        q - side * 0.098,
                        q + side * 0.098,
                        p + side * 0.098,
                    ] {
                        self.m.v(v, normal, gray * 1.21, 4.25, 0.94);
                        self.m.motion([IRON, 64. + v.dot(side), v.y, v.x])
                    }
                    self.m.quad(first, first + 1, first + 2, first + 3);
                    for sign in [-1., 1.] {
                        let base = self.m.vtx.len() as u32;
                        for v in [c, p, q] {
                            self.m
                                .v(v + side * sign * 0.098, side * sign, gray, 4.25, 0.94);
                            self.m.motion([IRON, 64. + v.dot(right), v.y, v.x])
                        }
                        if sign > 0. {
                            self.m.tri(base, base + 1, base + 2)
                        } else {
                            self.m.tri(base, base + 2, base + 1)
                        }
                    }
                }
                self.rod(c - side * 0.282, c + side * 0.312, 0.089, BRONZE, IRON);
                let axle = c + side * 0.298;
                let crank = axle - right * 0.161 - up * 0.171;
                self.rod(axle, crank, 0.042, METAL, IRON);
                self.rod(crank, crank + side * 0.107, 0.054, END, OAK);
                self.run(-0.591, 0.591, 0.331, 0.039, 0.342, 0.066, JADE);
                for z in [-0.133, 0.214] {
                    self.run(-0.589, 0.589, 0.397, z, 0.046, 0.179, JADE);
                }
            }
            100 => {
                self.joiner_bench(0.718, JADE);
                for s in [-1., 1.] {
                    self.upright(s * 0.742, -0.324, 0.698, 1.943, 0.103, FRAME)
                }
                for i in 0..7 {
                    self.run(
                        -0.717,
                        0.717,
                        0.841 + 0.153 * i as f32,
                        -0.341,
                        0.059,
                        0.147,
                        PLANK,
                    )
                }
                self.run(-0.861, 0.861, 1.885, -0.297, 0.232, 0.102, JADE);
                for n in 0..8 {
                    let x = -0.606 + n as f32 * 0.171;
                    let p = self.at(x, 1.721, -0.316);
                    self.rod(p, p + side * 0.167 + up * 0.027, 0.032, END, OAK);
                    let hook = p + side * 0.095;
                    let bottom = hook - up * (0.425 + 0.091 * (n % 3) as f32);
                    self.ring(hook - up * 0.038, right, up, 0.049, 0.014, 9, ROPE, CORD);
                    self.rod(hook - up * 0.074, bottom, 0.042, TEAK, OAK);
                    self.rod(bottom + up * 0.063, bottom, 0.052, BRONZE, IRON);
                    if n % 2 == 0 {
                        self.member(
                            bottom,
                            bottom - up * 0.131,
                            0.058 + 0.009 * n as f32,
                            0.018,
                            side,
                            METAL,
                            IRON,
                            0.006,
                        )
                    } else {
                        self.rod(
                            bottom - right * 0.078,
                            bottom + right * 0.078,
                            0.093,
                            if n == 5 { BRONZE } else { FRAME },
                            OAK,
                        )
                    }
                }
                for j in 0..5 {
                    self.run(
                        -0.59,
                        -0.041 + 0.07 * j as f32,
                        0.766,
                        0.013 + j as f32 * 0.06,
                        0.047,
                        0.079,
                        PLANK,
                    )
                }
            }
            101 => {
                self.joiner_bench(0.764, OXIDE);
                for s in [-1., 1.] {
                    self.beam(
                        self.at(s * 0.789, 0.798, -0.41),
                        self.at(s * 0.789, 0.798, 0.41),
                        0.077,
                        0.071,
                        TEAK,
                    );
                    for z in [-0.304, 0.304] {
                        self.upright(s * 0.786, z, 0.828, 0.906, 0.048, BRONZE)
                    }
                }
                for i in 0..6 {
                    self.run(
                        -0.567,
                        0.584,
                        0.808,
                        -0.286 + 0.105 * i as f32,
                        0.102,
                        0.084,
                        PLANK,
                    );
                }
                for x in [-0.416, 0.416] {
                    self.beam(
                        self.at(x, 0.887, -0.368),
                        self.at(x, 0.887, 0.306),
                        0.088,
                        0.076,
                        END,
                    );
                    for z in [-0.274, 0.226] {
                        self.peg(self.at(x, 0.925, z), up, 0.023)
                    }
                }
                let p = self.at(0.034, 0.881, -0.012);
                self.ring(p, right, side, 0.141, 0.037, 17, ROPE, CORD);
                self.ring(p + up * 0.029, right, side, 0.139, 0.037, 17, ROPE, CORD);
                self.rod(
                    p + side * 0.14,
                    p + side * 0.274 + right * 0.217,
                    0.032,
                    ROPE,
                    CORD,
                );
            }
            _ => unreachable!(),
        }
    }
}
