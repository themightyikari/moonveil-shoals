use super::*;

impl Yard<'_> {
    pub(super) fn outfit(&mut self, b: Boat, c: Camera, aboard: bool) {
        let r = rig(b.k);
        let h = r.length * 0.5;
        let y = board_height(b.k);
        if b.k == 261 {
            for i in 0..16 {
                let log = |j| {
                    let u = (j as f32 - 8.) / 8.;
                    vec3(1.23, 0.036 + 0.26 * u.powi(4), u * 1.63)
                };
                let rad = |j| 0.117 - 0.083 * ((j as f32 - 8.) / 8.).abs().powi(4);
                self.tube(
                    log(i),
                    log(i + 1),
                    rad(i),
                    rad(i + 1),
                    if i < 2 || i >= 14 {
                        self.primary
                    } else {
                        HONEY
                    },
                    TIMBER,
                    9,
                );
            }
            for z in [-0.87, 0.87] {
                let p = vec3(1.23, 0.128, z);
                let elbow = vec3(0.73, y + 0.33, z);
                self.post(p, elbow, 0.058, TAR);
                self.post(elbow, vec3(-0.53, y + 0.30, z), 0.054, HONEY);
                for i in -2..=2 {
                    let a = p + Z * (i as f32 * 0.027);
                    self.rope(a - Y * 0.152, a + Y * 0.082 - X * 0.084, 0.017)
                }
            }
        } else if b.k == 262 {
            for side in [-1., 1.] {
                let a = vec3(0.55 * side, y + 0.19, h * 0.45);
                let tip = a + vec3(side * 0.87, 1.52, h * 0.67);
                self.tube(a, tip, 0.028, 0.011, OAK, TIMBER, 7);
                self.rope(tip, tip - Y * 1.15, 0.005);
                self.ball(tip - Y * 1.15, vec3(0.041, 0.073, 0.041), SCARLET, MATTE)
            }
            let hub = vec3(0., y + 0.19, h * 0.30);
            self.tube(hub - Y * 0.19, hub + Y * 0.20, 0.286, 0.36, TAR, TIMBER, 18);
            for i in 0..11 {
                let u = TAU * i as f32 / 11.;
                let a = X * u.cos() + Z * u.sin();
                let p = hub + Y * 0.20 + a * 0.37;
                self.rope(hub - Y * 0.135 + a * 0.301, p, 0.017);
                self.ball(p, Vec3::splat(0.04), HONEY, TIMBER);
                self.rope(p, p - X * 0.734 * u.cos(), 0.008);
                self.rope(p, p - Z * 0.734 * u.sin(), 0.008);
            }
        } else {
            self.spar(b, c, h * 0.16, r.mast, false);
            if b.k == 264 {
                self.spar(b, c, -h * 0.73, r.mast * 0.71, true);
            }
        }
        // The deck wears its load. The hold fills from the mast outward.
        if b.load() > 0 || b.k == 264 {
            let count = 1
                + (b.load().saturating_sub(1) * 5 / b.capacity()).min(if b.k <= 262 {
                    1
                } else if b.k == 264 {
                    5
                } else {
                    3
                });
            for i in 0..count {
                let x = if b.k <= 262 {
                    0.
                } else if i % 2 == 0 {
                    0.32
                } else {
                    -0.32
                };
                let p = vec3(
                    x,
                    y + 0.214 + if i >= 4 { 0.435 } else { 0. },
                    -h * 0.034
                        - if i % 4 >= 2 || (i == 1 && b.k <= 262) {
                            0.52
                        } else {
                            0.
                        },
                );
                self.block(p, vec3(0.50, 0.41, 0.45), OAK, TIMBER);
                for d in [-1., 1.] {
                    self.block(p + X * d * 0.187, vec3(0.047, 0.439, 0.472), TAR, TIMBER);
                    self.block(p + Y * d * 0.153, vec3(0.507, 0.052, 0.462), HONEY, TIMBER);
                }
            }
        }
        if self.near {
            let k = vec3(0., y + 0.88, h * 0.93);
            self.post(k - Y * 0.62, k + Y * 0.25, 0.04, TAR);
            for d in [-1., 1.] {
                self.tube(
                    k + Y * d * 0.086,
                    k + Y * d * 0.14,
                    0.094,
                    0.054,
                    BRASS,
                    METAL,
                    8,
                );
            }
            self.tube(
                k - Y * 0.087,
                k + Y * 0.087,
                0.076,
                0.076,
                if aboard { vec3(1., 0.54, 0.132) } else { BRASS },
                if aboard { EMBER } else { METAL },
                8,
            );
        }
    }

    fn spar(&mut self, b: Boat, c: Camera, z: f32, height: f32, mizzen: bool) {
        let y = board_height(b.k);
        let h = b.length() * 0.5;
        let foot = vec3(0., y, z);
        let truck = vec3(0., height, z - 0.16);
        self.tube(foot, truck, 0.084, 0.045, HONEY, TIMBER, 12);
        let head = truck.lerp(foot, 0.073);
        self.ball(truck, Vec3::splat(0.08), BRASS, METAL);
        for side in [-1., 1.] {
            let a = foot + X * side * shape(b.k, z / h) * rig(b.k).beam * 0.464 + Y * 0.25;
            self.rope(a, head, 0.013);
            self.rope(a - Z * 0.54, head, 0.012);
            if self.near {
                for i in 1..=9 {
                    let f = i as f32 * 0.075;
                    self.rope(a.lerp(head, f), (a - Z * 0.54).lerp(head, f), 0.009)
                }
            }
        }
        let v = wind(c);
        let apparent = (vec3(v.dot(self.port), 0., v.dot(self.fore)) - Z * (b.speed * 0.065))
            .normalize_or_zero();
        let side = (0.63 + 0.23 * apparent.x).clamp(0.25, 0.96);
        let boom = vec3(side, 0., -(1. - side * side).sqrt());
        let tack = foot + Y * if mizzen { 1.58 } else { 1.19 };
        let clew = tack
            + boom * (if mizzen { h * 0.44 } else { h * 1.024 })
            + Y * if b.k == 263 { 0.22 } else { 0.06 };
        self.post(tack, clew + boom * 0.17, 0.046, TAR);
        self.rope(clew, vec3(0., y + 0.51, -h), 0.014);
        self.sail(tack, clew, head, boom.cross(Y), c, !mizzen, b.k == 264);
        if !mizzen {
            let bowsprit = vec3(0., y + 0.69, h * if b.k == 265 { 1.24 } else { 1. });
            self.post(vec3(0., y + 0.24, h * 0.67), bowsprit, 0.056, HONEY);
            self.rope(head, bowsprit, 0.015);
            if b.k == 265 || b.k == 264 {
                let q = bowsprit + Y * 0.22;
                let a = foot + Y * 0.84 - X * 0.65 + Z * 0.19;
                self.sail(q, a, head.lerp(q, 0.145), -X, c, false, false);
                self.rope(a, foot - X * 0.95, 0.012)
            }
        }
        let flag = |u: f32| {
            truck
                + apparent * (u * 0.97)
                + Y * (0.016 - 0.138 * u)
                + vec3(apparent.z, 0., -apparent.x) * (u * 0.147 * (u * 7. - c.t * 5.).sin())
        };
        let base = |u: f32| flag(u) - Y * (0.27 * (1. - u));
        for i in 0..9 {
            let a = i as f32 / 9.;
            let b = (i + 1) as f32 / 9.;
            self.fabric(
                [flag(a), base(a), base(b), flag(b)],
                if i == 1 { BRASS } else { SCARLET },
            )
        }
    }

    fn sail(
        &mut self,
        tack: Vec3,
        clew: Vec3,
        head: Vec3,
        normal: Vec3,
        c: Camera,
        large: bool,
        rust: bool,
    ) {
        let point = |u: f32, v: f32| {
            let root = tack.lerp(clew, u);
            let seam = if large && rust {
                (v * PI).sin() * 0.26
            } else {
                (v * PI).sin() * 0.081
            };
            let gust = 0.047 * (c.t * 2.5 - u * 4. - v * 2.).sin();
            let billow =
                (u * PI).sin() * (v * PI).sin() * (0.29 + 0.30 * c.sky.wind + gust) * (1. - v);
            root.lerp(head, v) + (clew - tack) * seam * u + normal * billow
        };
        // The cloth is cut in gores. Stitch the normals at the joins and keep
        // the yarn coordinates on the uninflated triangle, so the weave follows
        // the boom during a tack. The two faces share a contour at the peak.
        let cuts: u32 = if self.near {
            if large {
                44
            } else {
                18
            }
        } else {
            10
        };
        let stride = 2 * (cuts + 1);
        let span = clew.distance(tack);
        let rise = head.distance(tack);
        for j in 0..=cuts {
            let v = j as f32 / cuts as f32;
            let vv = v.min(0.99);
            for i in 0..=cuts {
                let u = i as f32 / cuts as f32;
                let p = if j == cuts { head } else { point(u, v) };
                let x = point(u + 0.015, vv) - point(u - 0.015, vv);
                let y = point(u, vv + 0.015) - point(u, vv - 0.015);
                let norm = x.cross(y).try_normalize().unwrap_or(normal);
                let w = (u - 0.5) * (1. - v);
                let t = (v - 0.36) * rise / span;
                let radius = w.hypot(t);
                let sun = radius < 0.114 || radius < 0.228 && (w.atan2(t) * 8.).cos() > -0.15;
                let col = if u.min(1. - u) < 0.035 || v.min(1. - v) < 0.036 {
                    self.primary
                } else if (v - 0.086).abs() < 0.013 || (u - 0.91).abs() < 0.012 {
                    self.trim
                } else if large && sun {
                    if radius < 0.084 {
                        self.primary
                    } else {
                        self.trim
                    }
                } else if large && rust {
                    SCARLET * 0.78
                } else {
                    LINEN
                };
                let col = col * if i % 5 == 0 { 0.91 } else { 1. };
                let texel = vec2(u * span * (1. - v), v * rise);
                let k = self.vertex(p, norm, col, TWINE, texel);
                self.vertex(p, -norm, col, TWINE, texel);
                if i == 0 || j == 0 {
                    continue;
                }
                let a = k - stride - 2;
                if j == cuts {
                    self.m.tri(a, a + 2, k);
                    self.m.tri(a + 1, k + 1, a + 3);
                } else {
                    self.m.quad(a, a + 2, k, k - 2);
                    self.m.quad(a + 1, k - 1, k + 1, a + 3);
                }
            }
        }
        if self.near {
            for i in 0..12 {
                let u = i as f32 / 12.;
                let a = point(0., u);
                self.ball(a, Vec3::splat(0.035), BRASS, METAL);
                self.rope(point(1., u), point(1., u + 1. / 12.), 0.011);
                if large && i > 0 && i % 2 == 0 {
                    let a = point(u, 0.168);
                    self.rope(a, a - Y * 0.129 + normal * 0.056, 0.009);
                }
            }
        }
    }

    fn local(&self, p: Vec3) -> Vec3 {
        let d = p - self.origin;
        vec3(d.dot(self.port), d.dot(self.up), d.dot(self.fore))
    }
    pub(super) fn water(&mut self, b: Boat, c: Camera) {
        if let Some(p) = b.moor {
            let sign = b.socket_end(p);
            let a = vec3(
                0.,
                board_height(b.k) + if sign > 0. { 0.69 } else { 0.45 },
                sign * b.length() * 0.504,
            );
            let end = if b.anchored() {
                a + Z * 0.44 - Y * 2.9
            } else if harbor::nearest(p, 280, 0.61).is_some_and(|s| harbor::tied_site(p, s)) {
                self.local(p + Y * level(p, c))
            } else {
                self.local(p)
            };
            let line = |t: f32| a.lerp(end, t) - Y * (0.17 * (PI * t).sin());
            for i in 0..10 {
                self.rope(line(i as f32 / 10.), line((i + 1) as f32 / 10.), 0.027)
            }
        }
        let speed = (b.speed.abs() / 9.).min(1.);
        if speed < 0.085 || !self.near {
            return;
        }
        let h = b.length() * 0.5;
        let w = rig(b.k).beam * 0.5;
        for sign in [-1., 1.] {
            // Short breaking crests ride the actual surface. They spread
            // and dissolve with age, shearing toward the inside of a turn.
            let reach = b.wake_length();
            let water = |yard: &Self, q: Vec3, offset: f32| {
                let p = yard.point(q);
                yard.local(p.with_y(wave(p.x, p.z, c.t, c.rain) + offset))
            };
            let along = b.speed.signum();
            for i in 0..94 {
                let seed = i as f32 * 2.39996 + sign * 16.27;
                let (a, bias) = seed.sin_cos();
                let age = (b.wake + i as f32 * 0.6035 + 0.49 * sign).rem_euclid(1.);
                let fade = (1. - age).powi(2) * (age * 17.).min(1.);
                let crest = (0.66 + 0.32 * (seed * 7.3).sin()) * speed * fade;
                if crest < 0.042 {
                    continue;
                }
                let run = age * reach;
                let z = 0.71 * h - run;
                let start = w * shape(b.k, (z / h).clamp(0., 1.));
                let spread = (0.14 + 0.091 * bias) * run + 0.21 * (seed * 6.93).cos();
                let curl = 0.078 * (run * 1.86 + 1.3 * bias).sin() + 0.11 * b.rudder * sign * run;
                let x = sign * (start + spread + curl);
                let mid = vec3(x, 0., z * along);
                let radius = crest.sqrt() * (0.077 + 0.051 * a);
                let axis = vec3((0.17 + 0.24 * bias) * sign, 0., -along);
                let half = axis * (0.16 + 0.08 * bias + 0.125 * fade);
                let edge = X * radius;
                let middle = water(self, mid, 0.078 + 0.036 * crest);
                let rim = [
                    water(self, mid - half, 0.047),
                    water(self, mid - edge + half * 0.16, 0.053),
                    water(self, mid + half + edge * a, 0.043),
                    water(self, mid + edge, 0.055),
                ];
                let normal = vec3(self.port.y, self.up.y, self.fore.y);
                // The sea pass already tints submerged pixels. Keep both
                // faces bright without the stone material's dark crevices.
                let foam = vec3(1.00, 1.08, 1.07) * (0.96 + 0.42 * crest);
                let glaze = vec3(0.81, 0.97, 1.0) * (0.88 + 0.16 * fade);
                let j = self.m.vtx.len() as u32;
                for (p, col, scatter) in
                    std::iter::once((middle, foam, 0.46)).chain(rim.map(|q| (q, glaze, 0.37)))
                {
                    self.m.v(self.point(p), Y, col, 4.25, 1.);
                    self.m.motion([32., 0., 0., scatter]);
                }
                for k in 0usize..4 {
                    let next = (k + 1) % 4;
                    let l = j + k as u32 + 1;
                    let r = j + next as u32 + 1;
                    if (rim[k] - middle).cross(rim[next] - middle).dot(normal) > 0. {
                        self.m.tri(j, l, r)
                    } else {
                        self.m.tri(j, r, l)
                    }
                }
            }
            // Droplets originate at the shoulder of the bow wave. Each
            // follows a short ballistic arc and breaks up on the way down.
            for i in 0..35 {
                let seed = sign * 7.1 + i as f32 * 2.41;
                let life = (c.t * (1.5 + 0.64 * seed.cos()) + i as f32 * 0.861).fract();
                let z = (0.71 - 0.33 * seed.sin()) * h;
                let x = w * shape(b.k, z / h);
                let anchor = self.point(vec3(sign * x, 0., z * b.speed.signum()));
                let launch = self.local(anchor.with_y(level(anchor, c) + 0.043));
                let drift = (X * sign * (0.38 + 0.17 * seed.cos())
                    - Z * b.speed.signum() * (0.91 + 0.36 * seed.sin()))
                    * speed;
                let travel = |t: f32| {
                    launch + drift * t + Y * (speed * (1.04 + 0.58 * seed.sin()) * t * (1. - t))
                };
                let tail = travel(life);
                let head = travel(life + 0.082);
                let half = X * (0.014 * speed * (1. - life));
                self.fabric(
                    [
                        tail - half,
                        tail + half,
                        head + half * 0.44,
                        head - half * 0.44,
                    ],
                    vec3(0.79, 0.93, 0.95),
                );
            }
        }
    }
}
