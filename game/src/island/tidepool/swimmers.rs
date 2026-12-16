use super::*;
impl Rig<'_> {
    pub(super) fn squid(&mut self) {
        let wine = rgb(0x82374f).lerp(rgb(0x55318e), self.g.f32() * 0.86);
        let rose = rgb(0xe4908c).lerp(rgb(0x8a7ac9), self.g.f32() * 0.74);
        let ventral = rgb(0xe8cbd6);
        let jade = rgb(0x6effed);
        self.bind(75., 0., 0.);
        self.tube(43, 26, |t| {
            let r = (0.016 + 0.414 * (t * 1.94).sin().powf(0.86)) * (1. - 0.094 * t.powi(10));
            let p = vec3(0., 0.186 * (1. - t).powi(2), -2.76 + 2.51 * t);
            (
                p,
                r,
                r * 0.94,
                wine.lerp(rose, 0.31 + 0.13 * (t * 4.4).sin() + 0.38 * t.powi(14)),
                0.,
            )
        });
        for side in [-1., 1.] {
            // Paired rhomboid fins. Only the outer membrane ripples.
            for i in 0..=22 {
                let u = i as f32 / 22.;
                for j in 0..=7 {
                    let v = j as f32 / 7.;
                    let width = (u * 3.141592).sin().max(0.).powf(0.67);
                    let p = vec3(
                        side * (0.047 + u * 0.196 + v * width * 0.623),
                        0.17 - 0.15 * u + 0.084 * v * width * (u * 7.7).sin(),
                        -2.716 + u * 1.429 + 0.263 * v * width,
                    );
                    let c = wine
                        .lerp(rose, v * 0.57 + 0.21 * (u * 63.).sin().abs())
                        .lerp(ventral, v.powi(13) * 0.69);
                    let k = self.point(p, vec3(-0.15 * side, 1., 0.19), c, v * width);
                    if i > 0 && j > 0 {
                        self.join(k, 8);
                    }
                }
            }
            // Longitudinal photophores follow the flanks of the mantle.
            self.part = 2.;
            for i in 0..24 {
                let t = 0.31 + 0.65 * i as f32 / 24.;
                let r = (0.016 + 0.414 * (t * 1.94).sin().powf(0.86)) * (1. - 0.094 * t.powi(10));
                let p = vec3(
                    side * r * 0.905,
                    0.186 * (1. - t).powi(2) - r * 0.4,
                    -2.76 + 2.51 * t,
                );
                self.ell(p, vec3(0.019, 0.017, 0.029), jade, 6, 4)
            }
            self.part = 0.;
        }
        self.ell(
            vec3(0., -0.009, -0.249),
            vec3(0.454, 0.397, 0.131),
            rose,
            24,
            10,
        );
        self.ell(
            vec3(0., -0.023, -0.157),
            vec3(0.384, 0.346, 0.16),
            wine,
            20,
            10,
        );
        self.ell(
            vec3(0., -0.035, 0.056),
            vec3(0.391, 0.365, 0.453),
            wine.lerp(rose, 0.55),
            26,
            16,
        );
        self.eyes(vec3(0.318, 0.015, 0.156), 0.193, rgb(0xb9c9d8), wine * 0.64);
        self.ell(
            vec3(0., -0.326, -0.128),
            vec3(0.126, 0.11, 0.253),
            ventral * 0.81,
            14,
            8,
        );
        self.ell(
            vec3(0., -0.346, 0.072),
            vec3(0.081, 0.066, 0.062),
            wine * 0.55,
            12,
            7,
        );
        self.ell(
            vec3(0., -0.026, 0.413),
            vec3(0.235, 0.227, 0.154),
            wine * 0.51,
            17,
            10,
        );
        for i in 0..10 {
            let long = i >= 8;
            let a = if long {
                if i == 8 {
                    -0.46
                } else {
                    3.59
                }
            } else {
                (i as f32 + 0.4) * TAU / 8.
            };
            let d = vec3(a.cos(), a.sin(), 0.);
            let tangent = vec3(-a.sin(), a.cos(), 0.);
            let length = if long {
                self.g.range(3.66, 4.18)
            } else {
                self.g.range(1.75, 2.84)
            };
            let curl = self.g.sym() * 0.19;
            let course = |t: f32| {
                let radial = 0.195 + 0.263 * t + 0.103 * (t * 7.3 + a * 2.).sin() * t;
                let p = vec3(0., -0.042 - 0.126 * t * t, 0.235 + length * t)
                    + d * radial
                    + tangent * (t * 0.13 * (t * 7.31 + 4. * a).sin() + curl * t * t);
                let r = if long {
                    let club = ((t - 0.79) * 14.96).clamp(0., 3.14159).sin();
                    0.04 * (1. - t.powi(27)) + 0.052 * (1. - t).powi(5) + club * 0.043 + 0.004
                } else {
                    0.117 * (1. - t).powf(0.85) + 0.004
                };
                (p, r)
            };
            self.bind(76., a, 0.);
            self.tube(if long { 43 } else { 33 }, 9, |t| {
                let (p, r) = course(t);
                (p, r, r, wine.lerp(rose, 0.42 + 0.44 * t), t)
            });
            for k in 0..14 {
                let t = if long {
                    0.795 + 0.187 * k as f32 / 14.
                } else {
                    0.119 + 0.738 * k as f32 / 14.
                };
                let (p, r) = course(t);
                self.wt = t;
                for side in [-1., 1.] {
                    let q = p - d * r * 0.85 + tangent * (0.38 * r * side);
                    self.ell(q, Vec3::splat(0.305 * r), ventral, 6, 4);
                    if k < 7 || long {
                        self.ell(q - d * r * 0.2, Vec3::splat(r * 0.16), wine * 0.63, 5, 3)
                    }
                }
            }
        }
    }

    pub(super) fn moray(&mut self, id: usize) {
        let skin = [
            0x596641, 0x87a649, 0x69705c, 0xcd5b25, 0x3c7d66, 0x705095, 0x8c7641,
        ][id];
        let skin = rgb(skin).lerp(rgb(0x5d4538), self.g.f32() * 0.29);
        let bronze = skin.lerp(rgb(0xffed89), 0.71);
        // The neck grows from an irregular, open rocky crevice.
        self.bind(72., 0., 0.);
        self.ell(
            vec3(0., 0.085, -0.24),
            vec3(0.423, 0.106, 0.37),
            rgb(0x152031),
            13,
            6,
        );
        // A low fractured lip at the entrance, taller rubble in the lee.
        self.bind(79., 0., 0.);
        for j in 0..8 {
            let a = j as f32 * TAU / 8. + self.g.sym() * 0.21;
            let p = vec3(0., 0.063, -0.192) + ray(a) * self.g.range(0.288, 0.378);
            let h = self.g.range(0.125, 0.213) + 0.119 * (-a.cos()).max(0.);
            let stone = rgb(0x755347).lerp(rgb(0x386658), self.g.f32() * 0.81);
            let span = self.g.range(0.184, 0.28);
            let ledge = ray(a + 1.57);
            for k in 0..=7 {
                let v = k as f32 / 7.;
                for t in 0..=13 {
                    let angle = t as f32 * TAU / 13.;
                    let d = ledge * angle.cos() + ray(a) * angle.sin();
                    let notch = 0.956
                        + 0.126 * (angle * 3. + a).cos()
                        + 0.122 * (angle * 5. - v * 5.).sin();
                    let q = p
                        + (ledge * angle.cos() * span + ray(a) * angle.sin() * 0.157)
                            * notch
                            * (1. - v.powi(6)).max(0.).sqrt()
                        + Y * (h * (1.48 * v - 0.51) + 0.021 * angle.sin() * notch);
                    let c =
                        stone.lerp(rgb(0x7a8c45), v * v * 0.38) * (0.57 + 0.29 * v + 0.18 * notch);
                    let ix = self.point(q, d + Y * (v.powi(3) * 3.4 - 0.21), c, 0.);
                    if k > 0 && t > 0 {
                        self.join(ix, 14)
                    }
                }
            }
            let crown = p + Y * h * 0.89;
            if j % 3 == 1 {
                for n in 0..4 {
                    let start = crown + ledge * (n as f32 - 1.5) * 0.046;
                    let end = start + Y * self.g.range(0.055, 0.17) + ray(a) * 0.048;
                    self.whisker(start - Y * 0.07, end, end, 0.035, rgb(0xe97553), 5);
                    self.ell(end, vec3(0.026, 0.012, 0.025), rgb(0xffb072), 7, 4);
                    self.ell(
                        end + Y * 0.008,
                        vec3(0.018, 0.007, 0.015),
                        rgb(0x702938),
                        7,
                        4,
                    );
                }
            } else {
                for n in -2..=2 {
                    let drift = ledge * n as f32 * 0.076 + ray(a) * self.g.range(0.049, 0.16);
                    let height = self.g.range(0.083, if j >= 3 { 0.291 } else { 0.203 });
                    let tip = rgb(0x52986f).lerp(rgb(0xe9b34a), self.g.f32() * 0.82);
                    let foot = crown - Y * 0.054;
                    for q in 0..=7 {
                        let u = q as f32 / 7.;
                        let axis = foot
                            + Y * (height * u)
                            + drift * u * u
                            + ray(a) * 0.017 * (7.4 * u).sin();
                        let w = 0.004 + 0.037 * (u * 3.14159).sin();
                        for b in 0..=2 {
                            let pos = axis
                                + ledge * (b as f32 - 1.) * w
                                + ray(a) * (if b == 1 { 0.013 } else { 0. });
                            let ix = self.point(
                                pos,
                                ray(a) + Y * (u * 0.64) + ledge * (b as f32 - 1.) * 0.4,
                                tip * (0.48 + u * 0.64),
                                u,
                            );
                            if q > 0 && b > 0 {
                                self.join(ix, 3)
                            }
                        }
                    }
                }
            }
        }
        self.bind(77., 0., 0.);
        let phase = self.phase;
        let neck = |t: f32| {
            let p = vec3(
                0.148 * (4.91 * t + phase).sin() * (1. - t),
                0.058 + 0.901 * (t * 1.52).sin(),
                -0.251 + 0.091 * t + 0.401 * t.powf(2.7),
            );
            let r = 0.142 - 0.038 * t + 0.013 * (3. * t).sin();
            (p, r)
        };
        self.tube(31, 14, |t| {
            let (p, r) = neck(t);
            (
                p,
                r,
                r * 1.19,
                skin.lerp(bronze, 0.12 + 0.12 * (t * 48.).sin()),
                t,
            )
        });
        for j in 0..=23 {
            let t = j as f32 / 23.;
            let (p, r) = neck(t);
            let fin = vec3(0., t.powi(2), t - 1.).normalize();
            for i in 0..3 {
                let k = i as f32 / 2.;
                let q = p + fin * (r * (0.97 + k * 0.71 * (t * 3.14159).sin()));
                let v = self.point(q, X, skin.lerp(bronze, 0.38 + 0.59 * k), t);
                if i > 0 && j > 0 {
                    self.join(v, 3);
                }
            }
            for side in [-1., 1.] {
                let offset = (t * 49. + phase).cos() * 0.54;
                self.wt = t;
                self.ell(
                    p + vec3(side * r * (1. - 0.5 * offset * offset), 0., r * offset),
                    Vec3::splat(r * 0.173),
                    bronze,
                    6,
                    4,
                );
            }
        }
        self.wt = 1.;
        self.ell(
            vec3(0., 0.968, 0.36),
            vec3(0.133, 0.114, 0.257),
            skin,
            21,
            10,
        );
        self.ell(
            vec3(0., 0.923, 0.528),
            vec3(0.095, 0.029, 0.139),
            skin,
            17,
            7,
        );
        self.eyes(vec3(0.113, 0.997, 0.42), 0.037, rgb(0xffd46c), skin * 0.44);
        for side in [-1., 1.] {
            self.whisker(
                vec3(0.049 * side, 0.955, 0.582),
                vec3(0.061 * side, 0.982, 0.619),
                vec3(0.077 * side, 0.988, 0.662),
                0.011,
                bronze,
                5,
            );
            for i in 0..6 {
                let t = i as f32 / 6.;
                self.whisker(
                    vec3(side * (0.079 - 0.03 * t), 0.91, 0.465 + t * 0.172),
                    vec3(0.069 * side, 0.894, 0.467 + t * 0.172),
                    vec3(0.058 * side, 0.881, 0.451 + t * 0.172),
                    0.008,
                    rgb(0xffffd6),
                    3,
                );
            }
        }
        self.bind(77., 1., 1.);
        self.ell(
            vec3(0., 0.862, 0.458),
            vec3(0.101, 0.039, 0.189),
            skin.lerp(bronze, 0.42),
            17,
            7,
        );
        self.ell(
            vec3(0., 0.889, 0.493),
            vec3(0.079, 0.021, 0.144),
            rgb(0x893c3d),
            16,
            6,
        );
    }
    pub(super) fn horse(&mut self, id: usize) {
        let gold = if id == 2 {
            rgb(0xf7c252)
        } else {
            rgb(0xff8c54)
        }
        .lerp(rgb(0xef566b), self.g.f32() * 0.38);
        let ridge = gold.lerp(rgb(0xfff7b0), 0.74);
        let dark = gold * vec3(0.58, 0.41, 0.56);
        let tail = |t: f32| {
            let a = t * TAU * 1.18 - 1.32;
            let r = 0.015 + 0.202 * t;
            vec3(0., 0.641 + r * a.sin() + 0.058 * t, 0.019 - r * a.cos())
        };
        self.bind(78., 0., 0.);
        self.tube(40, 9, |t| {
            let r = 0.009 + 0.051 * t * t;
            (
                tail(t),
                r,
                r * 1.12,
                gold.lerp(ridge, 0.12 + 0.15 * (t * 94.).cos()),
                0.,
            )
        });
        let start = tail(1.);
        let backbone = |t: f32| {
            let belly = (-((t - 0.47) * 4.5).powi(2)).exp();
            let p = vec3(
                0.,
                start.y + 0.914 * t,
                start.z * (1. - t) + 0.094 * (t * 5.91).sin(),
            );
            let r = 0.056 + 0.065 * belly + 0.023 * t;
            (p, r, r + 0.072 * belly)
        };
        self.tube(35, 12, |t| {
            let (p, r, h) = backbone(t);
            (
                p,
                r,
                h,
                gold.lerp(ridge, 0.13 + 0.11 * (t * TAU * 11.).sin()),
                0.,
            )
        });
        for j in 0..13 {
            let t = (j as f32 + 0.32) / 13.;
            let (p, r, h) = backbone(t);
            self.ell(
                p,
                vec3(1.054 * r, 0.014, 1.059 * h),
                gold.lerp(ridge, 0.43),
                12,
                4,
            );
            self.whisker(
                p - Z * (0.86 * h),
                p - Z * (h + 0.034) + Y * 0.024,
                p - Z * (h + 0.047) + Y * 0.053,
                0.024,
                ridge,
                4,
            );
            for side in [-1., 1.] {
                self.ell(p + X * side * r, Vec3::splat(0.016), ridge, 6, 4);
            }
        }
        // Rapidly beating translucent dorsal membrane, rooted on the saddle.
        self.bind(78., 1., 0.);
        for i in 0..=15 {
            let t = i as f32 / 15.;
            let (p, _, h) = backbone(0.42 + t * 0.32);
            for j in 0..=4 {
                let a = j as f32 / 4.;
                let p = p - Z * (h * 0.87 + a * (0.112 + 0.018 * (t * 39.).sin()))
                    + Y * a * (t - 0.5) * 0.086;
                let k = self.point(p, X, gold.lerp(ridge, 0.28 + a * 0.62), a);
                if i > 0 && j > 0 {
                    self.join(k, 5)
                }
            }
        }
        self.bind(78., 0., 0.);
        let head = backbone(1.).0 + Z * 0.078;
        self.ball(
            head,
            vec3(0.103, 0.134, 0.167),
            gold,
            16,
            9,
            Mat3::from_rotation_x(0.361),
        );
        self.eyes(head + vec3(0.078, 0.019, 0.061), 0.042, bronze(), dark);
        self.tube(14, 9, |t| {
            let h = 0.047 - 0.011 * (t * 3.14).sin() + 0.026 * t.powi(7);
            (
                head + vec3(0., -0.031 - 0.119 * t, 0.077 + 0.248 * t),
                h,
                h * 1.14,
                gold.lerp(ridge, t * t),
                0.,
            )
        });
        self.ell(
            head + vec3(0., -0.149, 0.326),
            vec3(0.064, 0.009, 0.012),
            dark,
            9,
            5,
        );
        for j in -2..=2 {
            let f = j as f32 * 0.5;
            let p = head + vec3(f * 0.07, 0.079, -0.067);
            self.whisker(
                p,
                p + Y * 0.064,
                p + vec3(f * 0.058, 0.106 + 0.036 * (1. - f.abs()), -0.064),
                0.028,
                ridge,
                5,
            );
        }
    }
}
fn bronze() -> Vec3 {
    rgb(0xedba5c)
}
