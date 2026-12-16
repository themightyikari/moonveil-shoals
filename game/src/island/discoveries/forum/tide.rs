use super::*;
impl Atelier<'_> {
    fn gem(&mut self, p: Vec3, r: f32, c: Vec3, k: f32) {
        let first = self.m.vtx.len() as u32;
        for j in 0..=12 {
            let (lat, ring) = (PI * (j as f32 / 12. - 0.5)).sin_cos();
            for i in 0..24 {
                let (x, z) = (TAU * i as f32 / 24.).sin_cos();
                let n = vec3(x * ring, lat, z * ring);
                self.v(p + n * r, n, c * (0.91 + 0.09 * lat), k);
            }
        }
        for j in 0..12 {
            for i in 0..24 {
                let a = first + 24 * j + i;
                let b = first + 24 * j + (i + 1) % 24;
                self.m.quad(a, b, b + 24, a + 24);
            }
        }
    }
    fn orrery(&mut self, g: &mut Rng) {
        let radius = 2.941;
        let center = Y * 5.881;
        let tilt = g.range(-0.407, 0.407);
        let n = Quat::from_rotation_y(tilt) * Z;
        let x = Y.cross(n);
        // Three bronze brackets carry a bearing under the celestial dial.
        self.shaft(Y * 0.945, Y * 2.467, 1.111, 0.821, IVORY, MARBLE, 54);
        for (h, r) in [(1.441, 1.066), (2.232, 0.895), (2.433, 0.851)] {
            self.hoop(Y * h, Y, r, 0.084, GOLD, BRASS);
        }
        self.shaft(Y * 2.416, Y * 2.974, 0.949, 0.457, OXIDE, COPPER, 24);
        for i in 0..3 {
            let (a, b) = (TAU * i as f32 / 3.).sin_cos();
            let dir = a * x + b * n;
            self.shaft(
                Y + dir * 1.811,
                Y * 2.79 + dir * 0.567,
                0.184,
                0.102,
                OXIDE,
                COPPER,
                12,
            );
            self.hoop(
                Y * 1.543 + dir * 1.433,
                (Y * 1.79 - dir * 1.244).normalize(),
                0.171,
                0.042,
                GOLD,
                BRASS,
            );
        }
        self.hoop(center, n, radius, 0.216, OXIDE, COPPER);
        for sign in [-1., 1.] {
            self.hoop(
                center + n * 0.186 * sign,
                n,
                radius + 0.104,
                0.046,
                GOLD,
                BRASS,
            );
            self.hoop(
                center + n * 0.173 * sign,
                n,
                radius - 0.099,
                0.032,
                GOLD,
                BRASS,
            );
        }
        for i in 0..48 {
            let a = i as f32 * TAU / 48.;
            let d = x * a.cos() + Y * a.sin();
            let p = center + d * radius;
            let big = i % 6 == 0;
            let length = if big {
                0.419
            } else if i % 3 == 0 {
                0.246
            } else {
                0.117
            };
            self.shaft(
                p + d * 0.155,
                p + d * (0.169 + length),
                if big { 0.139 } else { 0.051 },
                0.027,
                GOLD,
                BRASS,
                8,
            );
            if i % 3 == 0 {
                for side in [-1., 1.] {
                    self.shaft(
                        p + n * side * 0.194,
                        p + n * side * 0.253,
                        0.093,
                        0.076,
                        JADE,
                        GLASS,
                        8,
                    );
                }
            }
        }
        let axis = (x * g.range(0.17, 0.47) + Y).normalize();
        self.shaft(
            center - axis * radius,
            center + axis * radius,
            0.061,
            0.061,
            GOLD,
            BRASS,
            12,
        );
        self.hoop(center, axis, 2.671, 0.081, GOLD, BRASS);
        self.hoop(
            center,
            n.cross(axis).normalize(),
            2.49,
            0.069,
            OXIDE,
            COPPER,
        );
        let d = (x * 0.434 - Y * 0.576 + n).normalize();
        self.hoop(center, d, 1.889, 0.062, GOLD, BRASS);
        for (r, dir, c, s) in [
            (2.67, n, JADE, 0.32),
            (1.889, d.cross(Y).normalize(), IVORY, 0.297),
            (2.49, (n + axis * 0.68).normalize(), GOLD, 0.211),
        ] {
            let p = center + dir * r;
            self.gem(p, s, c, if r > 2.65 { GLASS } else { BRASS });
            self.hoop(
                p,
                (axis - dir * 0.67).normalize(),
                s * 1.376,
                0.029,
                GOLD,
                BRASS,
            );
        }
        self.gem(center, 0.729, vec3(0.27, 0.93, 0.76), GLASS);
        self.hoop(center, axis, 0.754, 0.044, GOLD, BRASS);
        for i in 0..6 {
            let t = PI * i as f32 / 6.;
            let d = n * t.cos() + n.cross(axis) * t.sin();
            self.hoop(center, d, 0.737, 0.023, GOLD, BRASS);
        }
        self.weeds(center + radius * x, -1.531, g);
        self.weeds(center - radius * x + Y * 0.393, -0.936, g);
    }

    fn spire(&mut self, g: &mut Rng) {
        let height = g.range(7.13, 8.61);
        self.block(Y * 1.284, vec3(1.783, 0.32, 1.783), HONEY);
        self.stone(
            Y * 1.688,
            vec3(1.526, 0.119, 1.526),
            Quat::IDENTITY,
            0.,
            OXIDE,
            COPPER,
        );
        let bottom = 1.81;
        let width = |f: f32| 1.226 - 0.519 * f;
        let h = |f: f32| bottom + height * f;
        for side in 0..4 {
            let q = Quat::from_rotation_y(side as f32 * PI * 0.5);
            let (u, n) = (q * X, q * Z);
            let p = |f: f32, v: f32| Y * h(f) + (n + u * v) * width(f);
            let normal = (n + Y * (0.519 / height)).normalize();
            for i in 0..12 {
                let a = i as f32 / 12.;
                let b = a + 1. / 12.;
                let c = IVORY * g.range(0.843, 1.022);
                self.plate(
                    [p(a, -1.), p(a, 1.), p(b, 1.), p(b, -1.)],
                    normal,
                    c,
                    MARBLE,
                );
                self.shaft(p(a, -1.), p(b, -1.), 0.082, 0.081, HONEY, MARBLE, 8);
                self.shaft(p(a, -1.), p(a, 1.), 0.017, 0.017, HONEY * 0.73, MARBLE, 6);
            }
            // Inlaid triangular and split lozenge ornaments are laid out on
            // the tapered stone, with a matching polished border at either side.
            let pt = |f, v| p(f, v) + n * 0.024;
            self.plate(
                [
                    pt(0.06, -0.42),
                    pt(0.06, 0.42),
                    pt(0.94, 0.42),
                    pt(0.94, -0.42),
                ],
                normal,
                NAVY,
                COPPER,
            );
            for s in [-1., 1.] {
                self.shaft(
                    pt(0.06, 0.43 * s),
                    pt(0.94, 0.43 * s),
                    0.033,
                    0.033,
                    GOLD,
                    BRASS,
                    8,
                );
                self.shaft(
                    p(0.01, 0.743 * s),
                    p(0.99, 0.743 * s),
                    0.059,
                    0.059,
                    OXIDE,
                    COPPER,
                    8,
                );
            }
            for i in 0..9 {
                let t = 0.111 + 0.0967 * i as f32;
                let tip = |u, v| pt(u, v) + n * 0.029;
                self.plate(
                    [
                        tip(t - 0.037, 0.),
                        tip(t, 0.273),
                        tip(t + 0.037, 0.),
                        tip(t, -0.273),
                    ],
                    normal,
                    if i % 2 == 0 { JADE } else { GOLD },
                    if i % 2 == 0 { GLASS } else { BRASS },
                );
                if i % 2 == 0 {
                    self.shaft(
                        tip(t, 0.),
                        tip(t, 0.) + n * 0.053,
                        0.104,
                        0.051,
                        GOLD,
                        BRASS,
                        8,
                    );
                }
            }
            let base = p(1., -1.);
            let top = Y * (h(1.) + 1.682);
            let c = (n + Y * 0.51).normalize();
            self.plate([base, p(1., 1.), top, top], c, JADE, GLASS);
            self.shaft(base, top, 0.107, 0.049, GOLD, BRASS, 8);
        }
        for f in [0., 1.] {
            let w = width(f) + 0.098;
            self.stone(Y * h(f), vec3(w, 0.138, w), Quat::IDENTITY, 0., GOLD, BRASS);
        }
        for s in [-1., 1.] {
            self.garden(vec3(s * 1.278, 1.567, 1.41), 1.11, g);
        }
    }

    // A coiled shell cut away at the mouth. Every bronze rib follows a
    // growing whorl. The visible throat returns into a dark blue lining.
    fn nautilus(&mut self, g: &mut Rng) {
        let p = vec3(-0.184, 4.743, 0.);
        let steps = 179;
        let roll = g.range(-0.43, 0.311);
        let sample = |t: f32| {
            let a = (t - 1.) * TAU * 2.451 - 1.12 + roll;
            let r = 2.319 * f32::exp((t - 1.) * 3.35);
            let radial = X * a.cos() + Y * a.sin();
            (p + radial * r, r * 0.632, radial)
        };
        let mut band = 0;
        for i in 0..=steps + 5 {
            let t = (i as f32 / steps as f32).min(1.);
            let (o, w, n) = sample(t);
            let throat = match i - steps {
                1 => (1.067, 0.01),
                2 => (1.069, 0.066),
                3 => (0.948, 0.084),
                4 => (0.721, -0.24),
                5 => (0.001, -0.621),
                _ => (1., 0.),
            };
            let ring = self.m.vtx.len() as u32;
            for j in 0..32 {
                let a = j as f32 * TAU / 32.;
                let normal = n * a.cos() + Z * a.sin();
                let nacre = (a * 7. + t * 74.).sin();
                let ribs = (t * TAU * 57. + nacre * 0.17 + 1.639 * a.cos()).cos();
                let r = w * throat.0 * (1. + 0.027 * ribs + 0.038 * (a * 16.).sin());
                let b = o + normal * r + Z.cross(n) * w * throat.1;
                let c = IVORY.lerp(HONEY, 0.5 + nacre * 0.427);
                let (pigment, k) = if i > steps + 3 {
                    (NAVY, COPPER)
                } else if i > steps || ribs > 0.62 {
                    (GOLD, BRASS)
                } else if ribs < -0.31 {
                    (OXIDE, COPPER)
                } else {
                    (c, MARBLE)
                };
                self.v(b, normal, pigment, k);
            }
            if i > 0 {
                for j in 0..32 {
                    let k = (j + 1) % 32;
                    self.m.quad(band + j, band + k, ring + k, ring + j);
                }
            }
            band = ring;
        }
        // A partial circular colonnade, with the seaward side knocked out.
        for i in 0..8 {
            let a = (i as f32 + 0.5) * TAU / 8.;
            let d = X * a.cos() + Z * a.sin();
            let o = d * 4.471;
            if d.z > 0.7 {
                continue;
            }
            let broken = d.z > 0.;
            let h = if broken { g.range(1.879, 3.063) } else { 6.977 };
            self.column(o, 0.467, h, broken);
            if broken {
                self.scroll(o + Y * (h * 0.382) + Z * 0.301, Z, g.range(0.621, 1.101), g);
            } else if i != 7 {
                let a = a + PI / 8.;
                let m = vec3(a.cos(), 0., a.sin()) * 4.131 + Y * h;
                let q = Quat::from_rotation_y(PI * 0.5 - a);
                for (z, w, c) in [(0.189, 0.46, IVORY), (0.524, 0.589, HONEY)] {
                    self.stone(m + Y * z, vec3(1.702, 0.18, w), q, 0., c, MARBLE);
                }
                if g.chance(0.79) {
                    self.weeds(m + Y * 0.023 - q * Z * 0.427, -g.range(0.871, 1.909), g);
                }
            }
        }
        self.shaft(Y * 0.891, Y * 1.501, 1.278, 1.431, IVORY, MARBLE, 36);
        self.shaft(Y * 1.452, Y * 1.736, 1.241, 1.316, GOLD, BRASS, 36);
        for sign in [-1., 1.] {
            self.shaft(
                Y * 1.601 + X * sign * 0.781,
                Y * 3.379 + X * sign * 0.672,
                0.284,
                0.127,
                OXIDE,
                COPPER,
                18,
            );
        }
    }

    pub(super) fn monument(&mut self, key: u64) {
        let mut g = Rng::new(world::mix(key ^ 0x4d4f_4e55_4d54));
        self.shaft(-Y * 0.234, Y * 0.214, 3.776, 3.718, HONEY, MARBLE, 56);
        self.compass(Y * 0.37, 3.417, 16, &mut g);
        self.shaft(Y * 0.369, Y * 0.698, 2.548, 2.527, HONEY, MARBLE, 36);
        self.shaft(Y * 0.691, Y * 1.011, 2.248, 2.224, IVORY, MARBLE, 36);
        self.hoop(Y * 0.752, Y, 2.235, 0.037, GOLD, BRASS);
        match key % 3 {
            0 => self.nautilus(&mut g),
            1 => self.spire(&mut g),
            _ => self.orrery(&mut g),
        }
        for side in [-1., 1.] {
            let p = vec3(side * g.range(3.71, 5.13), 0., g.range(1.178, 3.741));
            self.shoal(p, g.range(1.071, 1.973), &mut g);
            if g.chance(0.611) {
                let d = (X * side + Z * 0.529).normalize();
                self.scroll(d * 2.136 + Y * 0.541, d, g.range(0.593, 1.122), &mut g);
            }
        }
        for i in 0..10 {
            let a = (i as f32 + g.range(0.09, 0.83)) * TAU / 10.;
            if a.sin() > 0.619 {
                continue;
            }
            let d = X * a.cos() + Z * a.sin();
            let r = g.range(4.629, 6.703);
            self.heap(d * r, g.range(0.579, 1.761), &mut g);
            if g.chance(0.391) {
                self.garden(Y * 0.282 + d * 3.241, g.range(0.551, 1.106), &mut g);
            }
        }
    }
}
