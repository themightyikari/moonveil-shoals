//! Curved leaves keep tissue coordinates in the land shader. The petiole
//! stays attached as wind curls the tip. Stress brings down the tip and
//! dries the outer blades before the heart of a plant loses its colour.
use super::*;

#[derive(Clone, Copy)]
enum Shape {
    Heart,
    Fig,
    Round,
    Paddle,
    Ribbon,
    Petal,
}
use Shape::*;

impl Yard<'_> {
    fn blade(&mut self, root: Vec3, stem: Vec3, r: f32, lift: f32, c: Vec3, shape: Shape) {
        let length = stem.length();
        let forward = stem.normalize();
        let side = Y.cross(forward).normalize();
        let normal = forward.cross(side);
        let tissue = match shape {
            Petal => 3.,
            Ribbon => 2.,
            _ => 4.,
        };
        let (rows, cols) = match shape {
            Fig => (14, 5),
            Paddle => (13, 5),
            Heart | Round => (9, 5),
            Ribbon => (6, 3),
            Petal => (5, 3),
        };
        let start = self.m.vtx.len() as u32;
        let stress = 1. - self.h;
        let droop = Y * length * stress * 0.37;
        let curl = Y * lift;
        for j in 0..=rows {
            let t = j as f32 / rows as f32;
            let wave = (PI * t).sin().max(0.);
            let s = ((t + self.seed) * 7.7).sin();
            let mid = root + stem * t + curl * (4. * t * (1. - t)) - droop * t * t
                + side * r * 0.09 * s * wave;
            let bent = (stem + curl * (4. - 8. * t) - droop * (2. * t)).normalize();
            let up = bent.cross(side);
            let width = r * 0.014
                + r * match shape {
                    Heart => wave.powf(0.56) * (1.42 - t),
                    Fig => wave.powf(0.58) * if j >= 3 && j % 2 == 0 { 0.51 } else { 1. },
                    Paddle => wave.powf(0.38),
                    Round => wave.sqrt(),
                    Ribbon => (1. - t * t) * (0.57 + 0.52 * wave),
                    Petal => wave.powf(0.56) * (0.39 + 1.03 * t),
                };
            for i in 0..cols {
                let u = 2. * i as f32 / (cols - 1) as f32 - 1.;
                let edge = u.abs();
                let slit = matches!(shape, Paddle)
                    && i != cols / 2
                    && j > 3
                    && (j + if u < 0. { 1 } else { 0 }) % 5 == 2;
                let spread = if slit && edge > 0.9 { 0.34 } else { 1. };
                let notch = if matches!(shape, Heart) {
                    r * 1.38 * edge * (1. - t).powi(4) * wave.sqrt()
                } else {
                    0.
                };
                let cup = if matches!(shape, Petal | Ribbon) {
                    0.37
                } else {
                    0.21
                };
                let fold = width * (edge * cup + u * s * 0.22 + 0.036 * (8. * t - 2. * u).sin());
                let point = mid + side * (u * width * spread) + up * fold - forward * notch;
                let n = (up - side * (cup * u + 0.22 * s) + normal * 0.16).normalize_or_zero();
                let fade = (stress * (0.38 + 0.45 * edge + 0.36 * t)).min(1.);
                let col = c.lerp(vec3(0.60, 0.294, 0.041), fade)
                    * (0.72 + 0.39 * t + 0.09 * edge + 0.13 * s);
                let aux = (0.24 + 0.51 * length).min(0.9) * t;
                self.m
                    .v(self.p + self.axis(point), self.axis(n), col, 5., aux);
                self.m.motion([u, t, tissue, -7.]);
                if i > 0 && j > 0 {
                    let k = start + j * cols + i;
                    self.m.quad(k - cols - 1, k - 1, k, k - cols);
                }
            }
        }
    }

    fn fruit(&mut self, p: Vec3, sz: Vec3, c: Vec3) {
        let ripeness = ((self.g - 0.61) * 2.56).clamp(0., 1.);
        let radius = 0.27 + 0.73 * ripeness;
        self.orb(p, sz * radius, LEAF.lerp(c, ripeness), POLISHED)
    }

    fn flower(&mut self, p: Vec3, s: f32, c: Vec3) {
        for j in 0..6 {
            self.blade(
                p,
                (span(0.9, j, 6) + Y * 0.36) * s,
                s * 0.42,
                s * 0.22,
                c,
                Petal,
            )
        }
        self.orb(p + Y * s * 0.16, Vec3::splat(s * 0.26), YOLK, POLISHED)
    }

    fn soil(&mut self, kind: usize) -> Vec3 {
        let base = vec3(0.267, 0.124, 0.041) * (1. - 0.44 * self.water);
        let pot = match kind {
            158 => 0.32,
            162 => 0.46,
            _ => 0.,
        };
        if pot > 0. {
            let h = pot;
            self.pottery(
                O,
                &[
                    (-0.09, 0.67 * h),
                    (0.75 * h, 0.97 * h),
                    (0.82 * h, 1.04 * h),
                    (h, 1.05 * h),
                    (h, 0.91 * h),
                    (0.71 * h, 0.77 * h),
                ],
                CLAY,
            );
            self.rim(Y * (h * 0.70), h * 0.98, h * 0.12, BLUE);
            self.rim(Y * (h * 0.88), h * 1.048, h * 0.03, SHELL);
            self.tube(
                Y * (h * 0.73),
                Y * (h * 0.92),
                0.81 * h,
                0.895 * h,
                base,
                BAKED,
                20,
            );
            return Y * h * 0.91;
        }
        let raised = if kind == 151 { 0.235 } else { 0.12 };
        // A knuckled shoulder settles into the bank around each seedling.
        // Keep enough buried skirt for small cross-slopes on dry land.
        let n = 22;
        let top = self.vertex(Y * raised, Y, base * 0.74, BAKED, O);
        for (j, (r, h, up)) in [
            (0.263, raised * 0.97, 0.93),
            (0.419, raised * 0.79, 0.76),
            (0.564, raised * 0.42, 0.56),
            (0.611, 0.015, 0.37),
            (0.572, -0.192, 0.03),
        ]
        .into_iter()
        .enumerate()
        {
            let start = self.m.vtx.len() as u32;
            for i in 0..n {
                let theta = i as f32 * TAU / n as f32 + self.seed;
                let d = wheel(theta);
                let wobble = (17.4 * theta + j as f32 * 0.73).sin();
                let p = d * r * (1. + 0.033 * wobble + 0.033 * (theta * 4.).sin())
                    + Y * (h + 0.013 * wobble);
                let normal = (d * (1. - up) + Y * (up + 0.067 * wobble)).normalize();
                self.vertex(
                    p,
                    normal,
                    base * (0.86 + 0.26 * wobble + 0.14 * up),
                    BAKED,
                    O,
                );
            }
            for i in 0..n as u32 {
                let a = start + i;
                let b = start + (i + 1) % n as u32;
                if j == 0 {
                    self.m.tri(top, a, b)
                } else {
                    self.m.quad(a - n as u32, a, b, b - n as u32)
                }
            }
        }
        for j in 0..23 {
            let q = wheel(j as f32 * 2.40 + self.seed);
            let r = 0.31 + 0.27 * (j % 8) as f32 / 7.;
            let at = q * r + Y * (raised * (1. - (r / 0.63).powi(2)).max(0.01).sqrt() - 0.005);
            if j % 3 == 0 {
                self.orb(
                    at,
                    vec3(0.063, 0.043, 0.059),
                    base * (0.8 + 0.4 * q.x.abs()),
                    BAKED,
                )
            } else {
                self.rod(
                    at - X * 0.04,
                    at + q * 0.08 + Y * 0.008,
                    0.009,
                    TWINE * 0.72,
                )
            }
        }
        Y * raised * 0.95
    }

    pub(super) fn crop(&mut self, k: usize) {
        let p = self.soil(k);
        let g = 0.18 + 0.82 * self.g.sqrt();
        let age = self.g;
        let ripe = age > 0.64;
        let count = |n: usize| (3. + age * (n - 3) as f32).round() as usize;
        let dir = |j: usize, off: f32| wheel(j as f32 * 2.39996 + off);
        match k {
            151 => {
                for j in 0..count(7) {
                    let v = dir(j, self.seed);
                    let mut foot = p;
                    for i in 0..3 {
                        let q = p
                            + v * ((i + 1) as f32 * 0.137 * g)
                            + Y * (0.085 - 0.04 * i as f32) * g;
                        self.rod(foot, q, 0.013 * g, vec3(0.33, 0.079, 0.047));
                        let r = (v + Y.cross(v) * if i == 1 { 1.2 } else { -1.2 }).normalize();
                        self.blade(
                            q,
                            (r * 0.18 + Y * (0.11 + 0.09 * v.x)) * g,
                            0.093 * g,
                            0.054 * g,
                            LEAF.lerp(LIME, 0.2 + 0.17 * v.z),
                            Heart,
                        );
                        foot = q;
                    }
                    if ripe && j < 2 {
                        self.flower(foot, 0.061, vec3(0.85, 0.47, 0.74));
                    }
                }
                if ripe {
                    for j in 0..3 {
                        self.orb(
                            p + vec3(j as f32 * 0.117 - 0.1, -0.069, 0.31),
                            vec3(0.066, 0.055, 0.11),
                            vec3(0.55, 0.115, 0.072),
                            BAKED,
                        )
                    }
                }
            }
            152 => {
                for j in 0..count(9) {
                    let q = dir(j, self.seed);
                    let mut tip = p + (q * 0.26 + Y * (0.58 + 0.25 * q.x)) * g;
                    if j == 0 {
                        tip = p + Y * g * 0.91
                    }
                    self.tube(
                        p + q * 0.04,
                        tip,
                        0.028 * g,
                        0.011 * g,
                        LEAF * 0.78,
                        WOOD_GRAIN,
                        6,
                    );
                    self.blade(
                        tip,
                        (q * 0.42 + Y * (0.09 + 0.19 * q.z)) * g,
                        0.237 * g,
                        0.103 * g,
                        vec3(0.071, 0.35, 0.128) * (1. + 0.27 * q.x),
                        Heart,
                    )
                }
                if ripe {
                    let q = p + Z * 0.17 + Y * 0.46;
                    self.rod(p, q, 0.015, LEAF);
                    self.blossom(q, 0.186, SHELL)
                }
            }
            153 => {
                for j in 0..3 {
                    let q = span(0.38, j, 3);
                    let a = q - Y * 0.09;
                    let b = Y * 1.58 - q * 0.12;
                    self.rod(a, b, 0.032, CANE);
                    let mut last = p + q;
                    for i in 1..=count(12) {
                        let v = dir(i, self.seed + 0.8 * j as f32);
                        let pt = a.lerp(b, (i as f32 / 12.) * g * 0.81 + 0.13) + v * 0.042;
                        self.tie(last, pt, 0.012, LEAF * 0.66);
                        self.blade(
                            pt,
                            (v * 0.194 + Y * 0.08) * g,
                            0.095 * g,
                            0.049 * g,
                            LEAF * (1. + 0.27 * v.x),
                            Heart,
                        );
                        last = pt;
                    }
                    if ripe {
                        self.orb(
                            p + q * 0.75 - Y * 0.027,
                            vec3(0.09, 0.074, 0.104),
                            vec3(0.44, 0.183, 0.099),
                            BAKED,
                        )
                    }
                }
                self.lash(Y * 1.405, 0.083)
            }
            154 | 155 | 156 => {
                let banana = k == 155;
                let palm = k == 156;
                let a = dir(1, self.seed);
                let crown = p + (Y * if banana { 1.46 } else { 1.69 } + a * 0.147) * g;
                let stem = if banana {
                    LEAF.lerp(CANE, 0.44)
                } else {
                    WALNUT
                };
                let trunk = |v: f32| p.lerp(crown, v) + a * (0.08 * g * (PI * v).sin());
                for i in 0..11 {
                    let t = i as f32 / 11.;
                    self.tube(
                        trunk(t),
                        trunk(t + 1. / 11.),
                        g * (0.144 - 0.07 * t),
                        g * (0.136 - 0.07 * t),
                        stem * (0.86 + 0.22 * (t * 41.).sin()),
                        WOOD_GRAIN,
                        10,
                    )
                }
                for j in 0..count(if palm { 11 } else { 13 }) {
                    let d = dir(j, self.seed);
                    let branch = trunk(1. - 0.175 * (j % 5) as f32 / 4.);
                    let angle = 1. - (j as f32 / 12.);
                    let end = branch + (Y * (angle * 1.02 - 0.44) + d * (0.95 - angle * 0.33)) * g;
                    let tint = LEAF.lerp(LIME, 0.42 * angle) * (0.86 + 0.22 * d.x);
                    if palm {
                        let mut last = branch;
                        for i in 1..=10 {
                            let t = i as f32 / 10.;
                            let q = branch.lerp(end, t) + Y * g * 0.31 * (t * PI).sin();
                            self.tube(
                                last,
                                q,
                                0.019 * g * (1.04 - t),
                                0.017 * g * (1.02 - t),
                                tint,
                                WOOD_GRAIN,
                                5,
                            );
                            if i > 1 {
                                for f in [-1., 1.] {
                                    let reach = (d * 0.202 + Y.cross(d) * 0.19 * f
                                        - Y * (0.233 - 0.128 * t))
                                        * g;
                                    self.blade(
                                        q,
                                        reach * (1.23 - 0.44 * t),
                                        g * 0.044,
                                        0.055 * g,
                                        tint,
                                        Ribbon,
                                    )
                                }
                            }
                            last = q
                        }
                    } else if banana {
                        let mid = branch.lerp(end, 0.19);
                        self.rod(branch, mid, 0.025 * g, tint);
                        self.blade(mid, end - mid, 0.195 * g, 0.306 * g, tint, Paddle)
                    } else {
                        let mid = branch.lerp(end, 0.43);
                        self.rod(branch, mid, 0.028 * g, WOOD * 0.86);
                        for f in [-1., 1.] {
                            self.blade(
                                mid,
                                end - mid + Y.cross(d) * f * g * 0.183,
                                0.15 * g,
                                0.17 * g,
                                tint,
                                Fig,
                            )
                        }
                    }
                }
                if ripe {
                    for j in 0..if banana { 4 } else { 6 } {
                        let q = span(0.224, j, 6);
                        let f = crown + q - Y * 0.269;
                        self.rod(crown, f, 0.016, CANE);
                        if banana {
                            for b in 0..5 {
                                let end =
                                    f + wheel(b as f32 * 1.34) * 0.083 - Y * (b as f32 * 0.022);
                                self.rod(f, end, 0.007, LEAF);
                                self.fruit(end, vec3(0.044, 0.131, 0.044), YOLK)
                            }
                        } else {
                            self.fruit(f, vec3(0.124, 0.137, 0.124), if palm { CANE } else { LIME })
                        }
                    }
                }
            }
            157 | 160 => {
                for j in 0..count(32) {
                    let d = dir(j, self.seed);
                    let t = (j % 7) as f32 / 6.;
                    self.blade(
                        p + d * 0.05,
                        (d * (0.555 - 0.278 * t) + Y * (0.041 + 0.61 * t)) * g,
                        0.075 * g,
                        0.164 * g,
                        if k == 157 {
                            vec3(0.076, 0.297, 0.204)
                        } else {
                            LEAF.lerp(LIME, 0.71 * t)
                        },
                        Ribbon,
                    );
                }
                if k == 157 && ripe {
                    let center = p + Y * 0.564 * g;
                    self.rod(p, center, 0.039, LEAF);
                    self.fruit(center, vec3(0.144, 0.21, 0.144), YOLK * 0.8);
                    let scale = 0.27 + 0.73 * ((self.g - 0.61) * 2.56).clamp(0., 1.);
                    // Diamond bracts lock to the fruit as it swells.
                    let surface = |a: f32, h: f32, r: f32| {
                        center
                            + (Y * h * 0.205 + wheel(a) * r * (1. - h * h).max(0.01).sqrt()) * scale
                    };
                    for j in 0..7 {
                        let h = (j as f32 - 3.) * 0.237;
                        for i in 0..10 {
                            let a = (i as f32 + 0.5 * j as f32) * TAU / 10.;
                            let first = self.m.vtx.len() as u32;
                            for (angle, v, r, c) in [
                                (a, h, 0.166, YOLK),
                                (a - 0.312, h, 0.149, CANE),
                                (a, h - 0.204, 0.146, WOOD),
                                (a + 0.312, h, 0.149, CANE),
                                (a, h + 0.204, 0.146, LIME),
                            ] {
                                self.vertex(
                                    surface(angle, v, r),
                                    (wheel(angle) + Y * v).normalize(),
                                    c,
                                    BAKED,
                                    O,
                                );
                            }
                            for k in 0..4 {
                                self.m.tri(first, first + k + 1, first + (k + 1) % 4 + 1)
                            }
                        }
                    }
                    for j in 0..10 {
                        self.blade(
                            center + Y * 0.17 * scale,
                            dir(j, self.seed) * 0.099 + Y * (0.254 - 0.017 * j as f32),
                            0.041,
                            0.034,
                            LEAF,
                            Ribbon,
                        )
                    }
                } else if ripe {
                    for j in 0..3 {
                        let q = p + span(0.17, j, 3) + Y * 0.55;
                        self.rod(p, q, 0.012, LEAF);
                        self.blossom(q, 0.184, SHELL)
                    }
                }
            }
            158 | 159 => {
                for j in 0..count(6) {
                    let q = dir(j, self.seed);
                    let tip = p + (q * 0.336 + Y * (0.46 + 0.19 * q.x)) * g;
                    self.rod(p, tip, 0.015 * g, if k == 158 { LEAF } else { WALNUT });
                    for i in 0..6 {
                        let v = dir(i, self.seed + j as f32);
                        let at = p.lerp(tip, 0.41 + i as f32 * 0.113);
                        if k == 158 {
                            self.blade(
                                at,
                                (v * 0.117 + Y * 0.067) * g,
                                0.044 * g,
                                0.038 * g,
                                LEAF,
                                Heart,
                            );
                            if ripe && i % 2 == 1 {
                                self.tube(
                                    at,
                                    at - Y * 0.095 + v * 0.042,
                                    0.018,
                                    0.004,
                                    RED,
                                    POLISHED,
                                    7,
                                );
                            }
                        } else {
                            self.blade(
                                at,
                                (v * 0.219 + Y * 0.082) * g,
                                0.103 * g,
                                0.039 * g,
                                vec3(0.14, 0.35, 0.087),
                                Round,
                            );
                            if ripe && i == 4 {
                                self.tie(at, at - Y * 0.213, 0.015, WALNUT);
                                for b in 0..11 {
                                    self.fruit(
                                        at - Y * (b as f32 * 0.015 + 0.057) + dir(b, 1.) * 0.020,
                                        Vec3::splat(0.027),
                                        vec3(0.32, 0.018, 0.142),
                                    )
                                }
                            }
                        }
                    }
                }
            }
            161 | 162 => {
                let height = if k == 161 { 0.896 } else { 0.59 };
                for j in 0..count(7) {
                    let d = dir(j, self.seed);
                    let base = p + d * 0.153;
                    let top = base + (Y * (height + 0.095 * d.x) + d * 0.145) * g;
                    self.rod(base, top, 0.017 * g, LEAF * 0.86);
                    for i in 0..6 {
                        let t = 0.22 + 0.136 * i as f32;
                        let v = Y.cross(d) * if i % 2 == 0 { 1. } else { -1. };
                        self.blade(
                            base.lerp(top, t),
                            (v * 0.242 + Y * (0.072 + 0.074 * t)) * g,
                            0.061 * g,
                            0.121 * g,
                            LEAF.lerp(LIME, t * 0.26),
                            Paddle,
                        )
                    }
                    if ripe && j % 2 == 0 {
                        self.blossom(
                            top,
                            0.163,
                            if k == 161 {
                                RED
                            } else {
                                vec3(0.93, 0.32, 0.54)
                            },
                        )
                    }
                }
            }
            _ => {}
        }
    }

    fn blossom(&mut self, p: Vec3, h: f32, c: Vec3) {
        for j in 0..12 {
            let t = j as f32 / 12.;
            let d = wheel(j as f32 * 2.4);
            self.blade(
                p + Y * h * t,
                (d * (0.4 - 0.23 * t) + Y * 0.56) * h,
                h * 0.2,
                h * 0.065,
                c.lerp(SHELL, t * t),
                Petal,
            );
        }
    }
}
