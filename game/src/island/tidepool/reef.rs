use super::*;
impl Rig<'_> {
    // Both halves join along a shared scalloped rim. The lid pivots about the
    // posterior ligament. The pearl sits inside the mantle even at full closure.
    pub(super) fn clam(&mut self, pearl: bool) {
        let phase = self.phase;
        let folds = 9. + self.g.below(5) as f32;
        let alabaster = rgb(0xffdfb7).lerp(rgb(0xec9e8e), self.g.f32() * 0.63);
        let chalk = rgb(0xffeddd);
        let blue = [0x144987, 0x0e686b, 0x653f92, 0x214469][self.g.below(4)];
        let petal = rgb(blue);
        let edge = rgb(0x35edd8).lerp(rgb(0x9ea6ff), self.g.f32());
        let rings = 9;
        let samples = 68;
        let lip = |a: f32| {
            let wave = (a * folds + phase).cos();
            let fan = a.sin() * 0.5 + 0.5;
            let size = 1. + 0.052 * wave * fan + 0.09 * a.sin();
            vec3(
                0.469 * a.cos() * size,
                0.242 + 0.018 * wave * fan,
                0.325 * a.sin() * size - 0.011,
            )
        };
        for lid in [false, true] {
            self.bind(if lid { 73. } else { 72. }, 0., 0.);
            let sign = if lid { 1. } else { -1. };
            for lining in [false, true] {
                let surface = |a: f32, r: f32| {
                    let d = lip(a);
                    let ridge = 0.5 + 0.5 * (a * folds + phase).cos();
                    let arch = (1. - r * r).max(0.).sqrt();
                    let height = if lining {
                        0.164 + 0.008 * ridge
                    } else if lid {
                        0.228 + 0.065 * ridge
                    } else {
                        0.273 + 0.067 * ridge
                    };
                    vec3(
                        r * d.x,
                        0.242 + (d.y - 0.242) * r + sign * arch * height,
                        r * d.z,
                    )
                };
                for j in 0..=rings {
                    let t = j as f32 / rings as f32;
                    let r = (t * 1.57079).sin().max(0.0001);
                    for k in 0..=samples {
                        let a = k as f32 / samples as f32 * TAU;
                        let p = surface(a, r);
                        let across = surface(a + 0.02, r) - surface(a - 0.02, r);
                        let out = surface(a, (r + 0.009).min(1.)) - surface(a, (r - 0.009).max(0.));
                        let n = across.cross(out).normalize_or_zero()
                            * sign
                            * if lining { -1. } else { 1. };
                        let flute = 0.5 + 0.5 * (a * folds + phase).cos();
                        let c = if lining {
                            rgb(0xc594ce)
                                .lerp(rgb(0xefddff), 0.4 + 0.56 * (r * 6.6 + a).sin().abs())
                                .lerp(chalk, t * t)
                        } else {
                            let stain = (1. - r).powi(3);
                            let c = alabaster
                                .lerp(chalk, 0.71 * flute)
                                .lerp(rgb(0x54444d), stain * 0.74);
                            c * (0.68 + 0.32 * flute) * (0.91 + 0.092 * (r * 22. + phase).sin())
                        };
                        let id = self.point(p, n, c, if lining { 1. } else { 0. });
                        if j > 0 && k > 0 {
                            self.join(id, samples + 1)
                        }
                    }
                }
            }
            // Rolled enamel rather than a razor-thin edge.
            self.tube(samples, 5, |t| (lip(t * TAU), 0.011, 0.013, chalk, 0.));
            // The calcified knuckles of both valves overlap along the axis.
            // This matters especially at grazing angles with the shell open.
            for side in [-1., 1.] {
                self.ell(
                    HINGE + X * (0.096 * side) + Z * 0.008,
                    vec3(0.102, 0.046, 0.055),
                    alabaster * 0.91,
                    13,
                    6,
                );
            }
        }
        self.bind(72., 0., 0.6);
        self.ell(
            HINGE + Z * 0.007,
            vec3(0.18, 0.068, 0.069),
            petal.lerp(alabaster, 0.49),
            18,
            8,
        );
        self.ell(
            vec3(0., 0.146, 0.012),
            vec3(0.402, 0.093, 0.275),
            petal,
            21,
            7,
        );
        self.tube(samples, 8, |u| {
            let a = u * TAU;
            let p = lip(a);
            let r = 0.034 + 0.012 * (folds * a + phase).sin();
            (
                vec3(
                    0.81 * p.x,
                    0.223 + 0.014 * (a * folds + phase).cos(),
                    0.775 * p.z,
                ),
                r * 1.23,
                r,
                petal.lerp(edge, 0.45 + 0.42 * (2. * folds * a + phase).sin()),
                0.68,
            )
        });
        for j in 0..27 {
            let a = j as f32 / 27. * TAU;
            let p = lip(a);
            let p = vec3(
                0.82 * p.x,
                0.264 + 0.014 * (a * folds + phase).cos(),
                0.774 * p.z,
            );
            self.ell(p, vec3(0.019, 0.01, 0.016), edge, 5, 3);
        }
        if pearl {
            self.bind(74., 0., 0.);
            self.ell(
                vec3(0., 0.298, 0.014),
                Vec3::splat(0.105),
                rgb(0xffe0ee),
                25,
                15,
            );
        }
    }

    pub(super) fn star(&mut self, id: usize) {
        let colors = [
            0x8f59df, 0xf65426, 0xc8345f, 0xff8727, 0x2449c3, 0xa553bf, 0xec784e,
        ];
        let warm = rgb(colors[id]).lerp(rgb(0xff8d29), self.g.f32() * 0.28);
        let dots = warm.lerp(rgb(0xffdf9e), 0.73);
        let arms = if id == 3 && self.g.chance(0.48) { 7 } else { 5 };
        self.bind(70., 0., 0.);
        self.ell(Y * 0.038, vec3(0.173, 0.087, 0.173), warm, 15, 6);
        for k in 0..arms {
            let a = TAU * k as f32 / arms as f32 + 0.073 * self.g.sym();
            let d = ray(a);
            let b = d.cross(Y);
            let span = self.g.range(0.41, 0.575);
            let bend = self.g.sym() * 0.115;
            let lift = self.g.range(0.009, 0.043);
            let course = |u: f32| {
                let t = 0.04 + u * (span - 0.04);
                let w = 0.125 * (1. - u).powf(0.84) + 0.005;
                (
                    d * t + b * (bend * u * u) + Y * (0.038 - 0.042 * u + lift * u.powi(5)),
                    w,
                )
            };
            self.bind(70., a, 0.);
            self.tube(19, 14, |u| {
                let (p, w) = course(u);
                (p, w, w * 0.71, warm.lerp(dots, u.powi(3) * 0.55), u)
            });
            for j in 0..8 {
                let t = 0.056 + j as f32 * 0.128;
                let (p, w) = course(t);
                self.wt = t;
                self.ell(p + Y * w * 0.68, Vec3::splat(w * 0.135), dots, 7, 4);
                for sign in [-1., 1.] {
                    let loc = p + Y * w * 0.285 + b * w * (0.87 * sign);
                    self.ell(
                        loc,
                        Vec3::splat(w * 0.106),
                        warm.lerp(dots, 0.5 + 0.27 * t),
                        6,
                        3,
                    );
                }
                if j % 2 == 1 {
                    for sign in [-1., 1.] {
                        self.ell(
                            p + Y * w * 0.48 + b * w * 0.63 * sign,
                            Vec3::splat(w * 0.114),
                            dots,
                            5,
                            3,
                        )
                    }
                }
            }
        }
        self.bind(70., 0., 0.);
        self.ell(Y * 0.123, vec3(0.027, 0.008, 0.027), dots, 8, 3);
    }

    pub(super) fn snail(&mut self, id: usize) {
        let kind = match id {
            3 => 2,
            5 => 1,
            _ => self.g.below(3),
        };
        let foot = rgb([0xd79d5a, 0x56a6a4, 0xbe4b39][kind]);
        let tint = rgb([0x88532d, 0x305686, 0x544443][kind]);
        let pearl = rgb([0xf9deb2, 0xa0f3eb, 0xd79356][kind]);
        self.bind(71., 0., 0.);
        // A broad creeping foot, rolled rim and two pairs of sensory tentacles.
        self.ell(Y * 0.052, vec3(0.199, 0.114, 0.475), foot * 0.78, 20, 8);
        self.ell(
            Y * 0.013,
            vec3(0.214, 0.047, 0.49),
            foot.lerp(pearl, 0.5),
            21,
            6,
        );
        self.ell(vec3(0., 0.14, 0.32), vec3(0.134, 0.141, 0.134), foot, 14, 7);
        for s in [-1., 1.] {
            let base = vec3(0.057 * s, 0.195, 0.36);
            let tip = vec3(0.19 * s, 0.423, 0.55);
            self.bind(71., s, 0.);
            self.tube(7, 6, |t| {
                let w = 0.026 - 0.014 * t;
                (
                    base.lerp(tip, t) - Z * (0.04 * (t * 3.14).sin()),
                    w,
                    w,
                    foot,
                    t,
                )
            });
            self.wt = 1.;
            self.ell(tip, Vec3::splat(0.031), pearl, 7, 4);
            self.ell(tip + Z * 0.023, Vec3::splat(0.018), rgb(0x06151c), 7, 5);
            self.wt = 0.;
            self.whisker(
                base - Y * 0.081,
                base + Z * 0.186,
                vec3(0.149 * s, 0.104, 0.595),
                0.018,
                pearl,
                7,
            );
        }
        self.bind(71., 0., 0.);
        if kind == 1 {
            // Low whorls with a visible coil on each side.
            self.ell(
                vec3(0., 0.335, -0.077),
                vec3(0.229, 0.266, 0.32),
                tint,
                18,
                11,
            );
            for side in [-1., 1.] {
                self.tube(54, 8, |t| {
                    let a = t * TAU * 2.62 + 1.9;
                    let r = 0.014 + t * t * 0.304;
                    let p = vec3(
                        (0.229 - 0.15 * t * t) * side,
                        0.334 + r * a.sin(),
                        -0.066 + r * a.cos(),
                    );
                    let h = 0.012 + 0.086 * t * t;
                    (
                        p,
                        h,
                        h,
                        pearl.lerp(tint, 0.38 + 0.32 * (a * 3.74).sin()),
                        0.,
                    )
                })
            }
        } else if kind == 0 {
            // High conical top shell, banded along the growing whorl.
            self.tube(72, 12, |t| {
                let a = t * TAU * 3.45;
                let p =
                    vec3(0., 0.661 - 0.399 * t, -0.136 + t * 0.08) + ray(a) * (0.015 + 0.163 * t);
                let r = 0.019 + 0.139 * t;
                (p, r, r, pearl.lerp(tint, 0.48 + 0.33 * (a * 6.4).sin()), 0.)
            });
        } else {
            // Iron scales above the muscular foot of the smoker snail.
            self.ell(
                vec3(0., 0.319, -0.048),
                vec3(0.286, 0.29, 0.321),
                tint,
                20,
                11,
            );
            for j in 0..10 {
                let a = 0.34 + j as f32 * 0.244;
                for i in 0..12 {
                    let b = (i as f32 + 0.41 * (j % 2) as f32) * TAU / 12.;
                    let p = vec3(0., 0.326, -0.048)
                        + vec3(
                            0.276 * b.cos() * a.sin(),
                            0.286 * a.cos(),
                            0.312 * b.sin() * a.sin(),
                        );
                    self.ell(
                        p,
                        vec3(0.049, 0.035, 0.057),
                        tint.lerp(pearl, 0.11 + self.glimmer(a, b)),
                        5,
                        3,
                    )
                }
            }
        }
    }
    fn glimmer(&self, a: f32, b: f32) -> f32 {
        0.29 * (3. * a + 2. * b + self.phase).sin().abs()
    }
}
