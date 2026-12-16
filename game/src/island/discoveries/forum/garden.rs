use super::*;

impl Atelier<'_> {
    // Thin, irregular, overlapping scroll coral grows out from stone faces,
    // followed by smaller buds along the sheltered edge of the colony.
    pub(super) fn scroll(&mut self, o: Vec3, dir: Vec3, r: f32, g: &mut Rng) {
        let base = if g.chance(0.48) {
            vec3(0.88, 0.312, 0.174)
        } else {
            vec3(0.246, 0.522, 0.391)
        };
        let lip = if base.x > 0.5 {
            vec3(1.0, 0.769, 0.394)
        } else {
            vec3(0.686, 0.941, 0.818)
        };
        let count = 3 + g.below(5);
        let phi = g.range(0., TAU);
        let axis = Y.cross(dir).normalize();
        // A common calcareous foot connects every plate to the rock,
        // including in the shorter ground colonies at the road margin.
        let mut previous = o - Y * r * 0.18;
        for bud in 0..count {
            let t = bud as f32 / count as f32;
            let reach = r * (0.29 + 0.67 * (PI * t).sin()) * g.range(0.64, 1.164);
            let drift = axis * (r * g.sym() * 0.109);
            let pos = o + Y * (r * t * 0.819) + drift + dir * r * (t * 0.119 - 0.043);
            let arc = g.range(1.223, 2.011);
            let turn = g.sym() * 0.581 + (t * 12. + phi).sin() * 0.531;
            let stem = (0.086 - t * 0.037) * r;
            self.shaft(
                previous - Y * stem * 0.24,
                pos,
                stem * 1.21,
                stem,
                base * 0.721,
                0.,
                8,
            );
            let bud_tip = pos - dir * stem * 1.633 + Y * stem * 0.494;
            self.shaft(
                pos,
                bud_tip,
                stem * 0.718,
                stem * 0.284,
                base.lerp(lip, 0.24),
                0.,
                7,
            );
            previous = pos;
            let start = self.m.vtx.len() as u32;
            let pigment = base.lerp(lip, g.f32() * 0.161);
            for i in 0..=16 {
                let a = turn + (i as f32 / 8. - 1.) * arc;
                let radial = dir * a.cos() + axis * a.sin();
                let wave = (a * 5. + t + phi).sin() * 0.11 + (a * 13. - 2. * t).sin() * 0.049;
                let flare = radial * (1. + wave) * (1. - 0.23 * ((a - turn) / arc).powi(4));
                let ridge = Y * (0.139 + (a * 3. + phi).cos() * 0.099 + wave * 0.58);
                for (j, (radius, height)) in [
                    (0.012, -0.019),
                    (0.47, 0.161),
                    (0.91, 0.78),
                    (1., 1.),
                    (0.971, 0.641),
                    (0.412, -0.36),
                    (0.012, -0.64),
                ]
                .into_iter()
                .enumerate()
                {
                    let p = pos + (flare * radius + ridge * height) * reach;
                    let up = if j >= 4 { -1. } else { 1. };
                    let n = (Y * up - radial * 0.21 * up).normalize();
                    let color = if j == 3 {
                        lip
                    } else {
                        pigment * (0.456 + 0.347 * radius + 0.139 * up)
                    };
                    self.m.v(
                        self.f.point(p),
                        self.f.dir(n),
                        color,
                        6.,
                        0.61 + 0.37 * radius,
                    );
                    self.m.motion([0.057 * reach * radius, phi, 0.351, 0.]);
                }
                if i > 0 {
                    for j in 0..6 {
                        let u = start + (i - 1) * 7 + j;
                        self.m.quad(u, u + 7, u + 8, u + 1);
                    }
                }
            }
        }
    }

    pub(super) fn shoal(&mut self, b: Vec3, r: f32, g: &mut Rng) {
        let t = g.range(0., TAU);
        let d = vec3(t.cos(), 0., t.sin());
        let positions = 3 + g.below(4);
        for i in 0..positions {
            let q = b + d * (i as f32 * r * 0.296) + Y.cross(d) * g.sym() * r * 0.31;
            // Preserve a clear swim lane even on the inside of a bend.
            let margin = (q.x.abs() - 1.68) * 0.634;
            if margin < 0.174 {
                continue;
            }
            let at = self.f.ground(q.x, q.z);
            let s = (g.range(0.271, 1.291) * r * (1. - i as f32 * 0.089)).min(margin);
            if i == 0 {
                self.scroll(at - Y * 0.073, d, s, g);
            } else if i == 1 && g.chance(0.54) {
                self.fan(at - Y * 0.029, d, s * 1.27, g);
            } else {
                self.weeds(at - Y * 0.091, s, g);
            }
        }
    }
    // Each bifurcation bends from the same local root so small twigs
    // stay connected to the fan when the swimmer brushes them aside.
    fn fan(&mut self, root: Vec3, d: Vec3, size: f32, g: &mut Rng) {
        let phase = g.range(0., TAU);
        let dark = vec3(0.57, 0.11, 0.115);
        let light = vec3(1., 0.49, 0.24).lerp(vec3(1., 0.82, 0.55), g.f32());
        let mut limbs = vec![(root, root + Y * (size * 0.175), 0.)];
        for i in 0..6 {
            let f = i as f32 / 6.;
            let c = dark.lerp(light, f);
            let mut next = Vec::new();
            for (a, b, angle) in limbs {
                let v = self.m.vtx.len();
                self.shaft(
                    a,
                    b,
                    0.043 * size * (1. - f),
                    0.034 * size * (1. - f),
                    c,
                    6.,
                    5,
                );
                for u in &mut self.m.vtx[v..] {
                    let h = (Vec3::from(u.p) - self.f.point(root)).length();
                    u.mat = 6.;
                    u.motion = [h * h * 0.13 / size, phase, 0.4, 0.];
                }
                if i == 5 {
                    continue;
                }
                for sign in [-1., 1.] {
                    let turn = (angle * 0.88 + sign * g.range(0.22, 0.68)).clamp(-1.47, 1.47);
                    let reach = (Y * turn.cos() + d * turn.sin() + d.cross(Y) * g.sym() * 0.17)
                        * size
                        * g.range(0.12, 0.23);
                    next.push((b, b + reach, turn));
                }
            }
            limbs = next;
        }
    }
    pub(super) fn weeds(&mut self, root: Vec3, scale: f32, g: &mut Rng) {
        let size = scale.abs();
        let tip = vec3(0.51, 0.77, 0.28).lerp(vec3(0.92, 0.73, 0.24), g.f32());
        for _ in 0..(6 + g.below(8)) {
            let a = g.range(0., TAU);
            let d = X * a.cos() + Z * a.sin();
            let w = d.cross(Y);
            let reach = scale * g.range(0.46, 1.23);
            let breadth = size * g.range(0.13, 0.54);
            let root = root + d * (size * g.range(0., 0.25));
            let base = self.m.vtx.len() as u32;
            let width = g.range(0.025, 0.072) * size;
            for j in 0..=8 {
                let t = j as f32 / 8.;
                let k = (a + t * 7.6).sin();
                let o = root
                    + Y * (reach * (t - 0.2 * t * t * t))
                    + d * (breadth * t * (0.4 + t))
                    + w * (size * 0.073 * t * k);
                let r = width * (0.143 + (t * PI).sin().max(0.).sqrt()) * (1. + k * 0.21);
                let n = (d * reach - Y * breadth * (0.4 + 2. * t)).normalize();
                for s in -1..=1 {
                    let l = s as f32;
                    let normal = (n + w * l * 0.6).normalize();
                    let point = o + w * l * r + n * r * 0.44 * (1. - l.abs());
                    let c = (OXIDE * 0.56).lerp(tip, t.sqrt()) * (1. - 0.21 * l.abs());
                    self.m.v(
                        self.f.point(point),
                        self.f.dir(normal),
                        c,
                        7.,
                        size.min(1.) * t * t,
                    );
                }
                if j > 0 {
                    let o = base + 3 * (j - 1);
                    for h in [o, o + 1] {
                        self.m.quad(h, h + 1, h + 4, h + 3);
                    }
                }
            }
        }
    }
    pub(super) fn garden(&mut self, o: Vec3, r: f32, g: &mut Rng) {
        let a = g.sym() * 1.22;
        let d = vec3(a.cos(), 0., a.sin());
        if g.chance(0.474) {
            self.weeds(o - Y * 0.08, r * g.range(0.54, 0.91), g);
        }
        if g.chance(0.325) {
            self.scroll(o - Y * 0.18, d.cross(Y), r * 0.751, g);
        } else if g.chance(0.57) {
            self.fan(o - Y * 0.036, d, r, g);
        } else {
            let red = vec3(0.82, 0.21, 0.09).lerp(vec3(0.71, 0.12, 0.26), g.f32());
            for _ in 0..(3 + g.below(5)) {
                let a = g.range(0., TAU);
                let d = X * a.cos() + Z * a.sin();
                let base = o + d * r * g.range(0.06, 0.216) - Y * 0.054;
                let stem = (Y + d * g.range(0.05, 0.72)).normalize();
                let tip = base + stem * (r * g.range(0.23, 0.56));
                let w = r * g.range(0.034, 0.069);
                self.shaft(base, tip, w * 0.72, w, red, 0., 10);
                self.shaft(
                    tip,
                    tip + stem * w * 0.19,
                    w,
                    w * 0.91,
                    red.lerp(IVORY, 0.55),
                    0.,
                    10,
                );
                self.shaft(
                    tip + stem * w * 0.19,
                    tip + stem * w * 0.21,
                    w * 0.72,
                    w * 0.72,
                    NAVY * 0.45,
                    0.,
                    10,
                );
            }
        }
    }
    pub(super) fn heap(&mut self, o: Vec3, r: f32, g: &mut Rng) {
        let b = self.f.ground(o.x, o.z);
        let slab = g.chance(0.44);
        for i in 0..(5 + g.below(6)) {
            let size = if i == 0 {
                r * 0.62
            } else {
                r * g.range(0.049, 0.401)
            };
            let yaw = g.range(0., TAU);
            let p = if i == 0 {
                b
            } else {
                let q = b + vec3(yaw.sin(), 0., yaw.cos()) * (r * g.range(0.39, 0.94));
                self.f.ground(q.x, q.z)
            };
            let rot = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(g.sym() * 0.49);
            self.relic(
                p + Y * (size * g.range(-0.16, 0.18)),
                rot,
                vec3(1., 0.57, 0.72) * size,
                if i == 0 && slab { 16 } else { g.below(14) },
            );
        }
        if g.chance(0.606) {
            let p = b + vec3(g.sym(), 0., g.sym()) * (r * 0.51);
            self.shoal(p, r * g.range(0.543, 1.02), g);
        }
    }
}
