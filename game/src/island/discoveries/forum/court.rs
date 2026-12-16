use super::*;

impl Atelier<'_> {
    // An iris of split marble rays over a dark circular pool of tesserae.
    // The different thicknesses keep the gilded inlays above the larger
    // slabs as the camera moves out to the edge of the streamed tile.
    pub(super) fn compass(&mut self, p: Vec3, r: f32, rays: usize, g: &mut Rng) {
        self.shaft(p - Y * 0.35, p, r, r, IVORY, MARBLE, 64);
        self.shaft(p, p + Y * 0.016, r * 0.95, r * 0.95, NAVY, COPPER, 64);
        let center = p + Y * 0.032;
        for f in [0.184, 0.747, 0.934] {
            self.hoop(center, Y, r * f, 0.021 * r.min(1.56), GOLD, BRASS);
        }
        let phase = g.f32();
        let axis = |a: f32| X * a.cos() + Z * a.sin();
        let gap = TAU / rays as f32;
        for i in 0..rays {
            let a = phase + i as f32 * gap;
            let d = axis(a);
            let long = i % 2 == 0;
            let b = center + d * r * 0.205;
            let v = center + d * r * if long { 0.722 } else { 0.461 };
            let t = center + d * r * if long { 0.395 } else { 0.292 } + Y * 0.017;
            for side in [-1., 1.] {
                let e = center + axis(a + gap * side * 0.444) * r * 0.296;
                if g.chance(0.043) {
                    continue;
                }
                let (style, pigment) = match (long, side > 0.) {
                    (true, true) => (MARBLE, IVORY),
                    (true, false) => (BRASS, GOLD),
                    (false, true) => (GLASS, JADE),
                    (false, false) => (COPPER, OXIDE),
                };
                self.plate([b, e, v, t], Y, pigment, style);
            }
            for j in 0..3 {
                let a = a + gap * j as f32 / 3.;
                if g.chance(0.107) {
                    continue;
                }
                let p = axis(a) * r;
                let q = axis(a + gap * 0.304) * r;
                let c = if j == 0 {
                    IVORY
                } else if i % 2 == 0 {
                    JADE
                } else {
                    GOLD
                };
                self.plate(
                    [
                        center + p * 0.775,
                        center + q * 0.775,
                        center + q * 0.91,
                        center + p * 0.91,
                    ],
                    Y,
                    c,
                    if j == 0 { MARBLE } else { COPPER },
                );
            }
        }
        self.shaft(
            center - Y * 0.029,
            center + Y * 0.06,
            r * 0.139,
            r * 0.111,
            JADE,
            GLASS,
            24,
        );
    }

    fn seal(&mut self, p: Vec3, n: Vec3, r: f32) {
        self.shaft(p - n * 0.033, p + n * 0.041, r, r, NAVY, COPPER, 28);
        self.hoop(p + n * 0.036, n, r * 0.94, r * 0.078, GOLD, BRASS);
        for i in 0..8 {
            let theta = i as f32 * TAU / 8.;
            let v = (X * theta.cos() + Y * theta.sin()) * r;
            self.shaft(
                p + n * 0.053 + v * 0.2,
                p + n * 0.053 + v * 0.81,
                r * 0.144,
                0.002,
                IVORY,
                BRASS,
                6,
            );
        }
        self.shaft(
            p + n * 0.039,
            p + n * (0.052 + r * 0.21),
            r * 0.321,
            r * 0.161,
            JADE,
            GLASS,
            12,
        );
    }

    /// Partial pediment with a double course of dentils and a bronze
    /// solar relief. The complete and collapsed gables share a footing.
    pub(super) fn propylaea(&mut self, p: Vec3, h: f32, ruined: bool, g: &mut Rng) {
        let r = 2.917;
        let top = p + Y * h;
        for s in [-1., 1.] {
            let foot = p + X * (r * s);
            self.column(foot, 0.593, h, false);
            let z = if g.chance(0.5) { 1. } else { -1. };
            let root = foot + Y * g.range(1.338, 2.59) + Z * z * 0.462;
            self.scroll(root, Z * z, g.range(0.7, 1.339), g);
            self.hoop(foot + Y * (h - 0.829), Y, 0.51, 0.046, OXIDE, COPPER);
            for side in [-1., 1.] {
                self.seal(foot + Y * (h - 0.201) + Z * (side * 0.838), Z * side, 0.25);
            }
        }
        self.block(top + Y * 0.223, vec3(3.721, 0.223, 0.597), IVORY);
        self.block(top + Y * 0.517, vec3(3.751, 0.096, 0.706), OXIDE);
        for i in -13..=13 {
            if g.chance(0.101) {
                continue;
            }
            self.block(
                top + Y * 0.717 + X * i as f32 * 0.262,
                vec3(0.091, 0.109, 0.623),
                HONEY,
            );
        }
        self.block(top + Y * 0.867, vec3(3.941, 0.102, 0.793), IVORY);
        let base = top + Y * 0.968;
        let survived = if ruined { g.range(-2.038, 1.482) } else { 4. };
        for j in 0..3 {
            let y = 0.29 + j as f32 * 0.564;
            let span = 3.581 - y * 1.968;
            for i in -2i32..=2 {
                let x = i as f32 * 1.143;
                if x.abs() > span + 0.21 || x > survived {
                    continue;
                }
                self.block(base + vec3(x, y, 0.), vec3(0.569, 0.287, 0.521), HONEY);
            }
        }
        for sign in [-1., 1.] {
            let q = Quat::from_rotation_z(-0.45 * sign);
            for i in 0..5 {
                let t = (i as f32 + 0.5) / 5.;
                let x = sign * 3.919 * t;
                if x > survived + 0.49 {
                    continue;
                }
                let p = base + vec3(x, 1.962 - t * 1.891, 0.);
                self.stone(p, vec3(0.433, 0.13, 0.726), q, 0., IVORY, MARBLE);
                self.stone(
                    p + q * Y * 0.179,
                    vec3(0.433, 0.069, 0.757),
                    q,
                    0.,
                    OXIDE,
                    COPPER,
                );
                if g.chance(0.128) {
                    self.garden(p + Y * 0.183, 0.78, g);
                }
            }
            if survived > 0.521 {
                self.seal(base + Y * 0.679 + Z * sign * 0.536, Z * sign, 0.606);
            }
            let root = top + vec3(g.range(-2.672, 2.541), 0.427, 0.623 * sign);
            self.weeds(root, -g.range(0.861, 1.731), g);
        }
    }

    // The central gate stays open. Only the surviving stones on one end
    // of each broken bay extend past their piers. No floating arch crowns.
    pub(super) fn gate(&mut self, p: Vec3, r: f32, h: f32, broken: bool, g: &mut Rng) {
        let count = if broken { 13 } else { 19 };
        let a = PI / count as f32;
        let opening = p + Y * h;
        let w = r * 0.198;
        for sign in [-1., 1.] {
            let b = p + X * (r * sign);
            let lost = broken && sign > 0.;
            self.column(b, w, if lost { h * 0.62 } else { h }, lost);
            if g.chance(0.789) && !lost {
                let facing = if g.chance(0.77) { Z } else { -Z };
                self.scroll(
                    b + facing * (w * 0.769) + Y * g.range(0.682, h * 0.71),
                    facing,
                    g.range(0.792, 1.341),
                    g,
                );
            }
            if lost {
                self.garden(b + Y * (h * 0.62 - 0.24), 0.66, g);
            } else {
                self.stone(
                    b + Y * (h + 0.035),
                    vec3(w * 1.39, 0.049, w * 1.48),
                    Quat::IDENTITY,
                    0.,
                    OXIDE,
                    COPPER,
                );
                for face in [-1., 1.] {
                    self.seal(
                        b + Y * (h - 0.146) + Z * (w * 1.42 * face),
                        Z * face,
                        w * 0.41,
                    );
                }
                if g.chance(0.62) {
                    self.weeds(
                        b + Y * (h + 0.069) + Z * (w * 1.23),
                        -r * g.range(0.24, 0.54),
                        g,
                    );
                }
            }
        }
        for i in 0..count {
            if broken && i < count - 3 {
                continue;
            }
            let key = i == count / 2;
            let angle = (i as f32 + 0.5) * a;
            let d = vec3(angle.cos(), angle.sin(), 0.);
            let q = Quat::from_rotation_z(angle - PI * 0.5);
            let mid = opening + d * r;
            let width = r * (a * 0.5).tan() - 0.004;
            let depth = w * if key { 1.34 } else { 1.09 + g.sym() * 0.041 };
            let thick = w * if key { 1.36 } else { 0.93 + g.sym() * 0.058 };
            self.stone(
                mid,
                vec3(width, thick, depth),
                q,
                thick / r,
                if key { HONEY } else { IVORY },
                MARBLE,
            );
            let outer = r + w;
            self.stone(
                opening + d * outer,
                vec3(outer * (a * 0.5).tan() - 0.006, w * 0.175, depth + 0.07),
                q,
                0.031,
                HONEY,
                MARBLE,
            );
            for sign in [-1., 1.] {
                let face = mid + Z * (depth * sign);
                if key {
                    self.seal(face, Z * sign, w * 0.61);
                } else {
                    self.stone(
                        face - d * w * 0.54,
                        vec3(width * 0.90, w * 0.084, 0.042),
                        q,
                        0.02,
                        if i % 3 == 0 { GOLD } else { OXIDE },
                        if i % 3 == 0 { BRASS } else { COPPER },
                    );
                    if i % 2 == 1 && g.chance(0.71) {
                        self.stone(
                            face + d * w * 0.17,
                            vec3(width * 0.4, width * 0.4, 0.049),
                            q * Quat::from_rotation_z(PI * 0.25),
                            0.,
                            JADE,
                            GLASS,
                        );
                    }
                }
            }
            if g.chance(0.17) && angle.sin() > 0.52 {
                self.garden(mid + d * (w * 1.04), r * g.range(0.21, 0.42), g);
            }
            if g.chance(0.23) {
                self.weeds(mid - d * (thick - 0.052), -r * g.range(0.18, 0.39), g);
            }
        }
    }

    fn gallery(&mut self, side: f32, intact: usize, g: &mut Rng) {
        let z_sign = if g.chance(0.33) { -1. } else { 1. };
        let origin = vec3(side * g.range(7.28, 7.94), 0.18, -6. * z_sign);
        let h = g.range(4.21, 7.84);
        let w = g.range(2.98, 3.34);
        let total = if intact == 0 {
            2 + g.below(4)
        } else {
            4 + g.below(2)
        };
        for col in 0..total {
            let b = origin + Z * (col as f32 * w * z_sign);
            self.block(b - Y * 0.215, vec3(1.22, 0.268, w * 0.5 - 0.012), HONEY);
            let lost = col >= intact;
            if lost && g.chance(0.52) {
                if g.chance(0.53) {
                    self.heap(b, 1.43, g);
                } else {
                    let q = Quat::from_rotation_y(g.sym() * 0.686)
                        * Quat::from_rotation_z(g.range(1.364, 1.711));
                    self.relic(
                        b - X * side * 0.711 + Y * 0.338,
                        q,
                        vec3(0.523, 1.917, 0.523),
                        17,
                    );
                    self.shoal(b - X * side * 1.294, 1.211, g);
                }
                continue;
            }
            let height = if lost { g.range(1.47, 4.76) } else { h };
            self.column(b, 0.494, height, lost);
            if g.chance(0.537) {
                let root = b - X * side * 0.343 + Y * g.range(0.619, height * 0.714);
                self.scroll(root, -X * side, g.range(0.571, 1.49), g);
            }
            if lost {
                if g.chance(0.29) {
                    self.garden(b + Y * (height - 0.37), g.range(0.62, 1.21), g);
                }
            } else if col + 1 < intact.min(total) {
                let p = b + Z * (w * 0.5 * z_sign) + Y * h;
                self.block(p + Y * 0.176, vec3(0.54, 0.185, w * 0.502), HONEY);
                self.block(p + Y * 0.504, vec3(0.49, 0.169, w * 0.502), IVORY);
                self.block(p + Y * 0.791, vec3(0.676, 0.133, w * 0.502), HONEY);
                for j in 0..11 {
                    let tooth = p + Z * ((j as f32 - 5.) * w / 11.) + Y * 0.495;
                    let glyph = if j % 2 == 0 { OXIDE } else { IVORY };
                    self.stone(
                        tooth,
                        vec3(0.58, 0.149, 0.091),
                        Quat::IDENTITY,
                        0.,
                        glyph,
                        MARBLE,
                    );
                    if g.chance(0.131) {
                        self.weeds(tooth - X * side * 0.52 - Y * 0.098, -g.range(0.73, 2.02), g);
                    }
                }
                if g.chance(0.49) {
                    self.garden(p + Y * 0.87 + Z * g.sym() * 1.3, g.range(0.64, 1.37), g);
                }
            }
            if g.chance(0.61) {
                self.shoal(
                    b + Z * g.sym() * 1.098 - X * side * 1.238,
                    g.range(0.73, 1.652),
                    g,
                );
            }
        }
    }

    pub(super) fn court(&mut self, key: u64) {
        let mut g = Rng::new(world::mix(key ^ 0x436f_7572_745f));
        let rot = if key & 1 == 0 { 1. } else { -1. };
        for row in -8i32..=10 {
            for col in -4i32..=4 {
                let x = col as f32 * 1.418 + (row & 1) as f32 * 0.705;
                let z = row as f32 * 0.939;
                let edge = (x * x + z * z).sqrt();
                if edge > 10.1 || edge < 2.1 || g.chance((edge * 0.047 - 0.16).max(0.)) {
                    continue;
                }
                let c = if (col + row) % 5 == 0 { HONEY } else { IVORY };
                let wash = ((x * 0.62 + z * 0.8 + self.f.salt).sin() * 0.65
                    + 0.413 * (z * 0.75 - x * 0.344).cos())
                .max(0.);
                let p = self.f.ground(x, z)
                    - Y * (0.082 + g.sym() * 0.053 + wash * 0.141 * (edge * 0.189).min(1.));
                let q =
                    Quat::from_rotation_x(0.064 * g.sym()) * Quat::from_rotation_z(0.065 * g.sym());
                self.stone(p, vec3(0.697, 0.16, 0.451), q, 0., c * 0.92, MARBLE);
            }
        }
        let center = Y * 0.249;
        self.compass(
            center,
            g.range(2.561, 3.223),
            if key % 2 == 0 { 16 } else { 12 },
            &mut g,
        );
        self.gallery(rot, 2 + g.below(3), &mut g);
        if key % 5 != 1 {
            self.gallery(-rot, g.below(3), &mut g);
        } else {
            for z in [-3.278, 4.713] {
                let a = self.f.ground(-rot * 6.771, z);
                self.heap(a, 2.361, &mut g);
                self.shoal(a, 1.672, &mut g);
            }
        }
        // The shallow marble steps lead out of the court into a swimmable portico.
        for stair in 0..3 {
            for j in -2..=2 {
                let b = vec3(
                    j as f32 * 1.59,
                    0.084 * stair as f32,
                    -4.287 - stair as f32 * 0.68,
                );
                self.block(b, vec3(0.789, 0.21, 0.345), IVORY);
            }
        }
        let rear = vec3(0., 0.184, -6.38);
        match key % 5 {
            0 | 2 => self.propylaea(rear, g.range(4.741, 6.812), key % 5 == 0, &mut g),
            n => self.gate(
                rear,
                g.range(2.673, 2.962),
                g.range(3.841, 5.318),
                n == 4,
                &mut g,
            ),
        }
        // The rear screen is almost entirely lost on one side.
        for sign in [-1., 1.] {
            let count = if sign == rot {
                4 + g.below(4)
            } else {
                1 + g.below(3)
            };
            let mut span = 3;
            for j in 0..count {
                if j > 0 && span > 1 && g.chance(0.38) {
                    span -= 1;
                }
                for i in 0..span {
                    let x = (3.91 + i as f32 * 1.2 + 0.21 * (j & 1) as f32) * sign;
                    let y = j as f32 * 0.553 + 0.203;
                    self.block(
                        vec3(x, y, -6.4),
                        vec3(0.597, 0.271, 0.457),
                        if j % 3 == 1 { HONEY } else { IVORY },
                    );
                    if g.chance(0.173) {
                        self.scroll(vec3(x, y, -6.01), Z, g.range(0.443, 1.233), &mut g);
                    }
                }
            }
            for z in [-5.53, 0.245, 6.157, 8.37] {
                let p = vec3(sign * g.range(4.76, 6.27), 0., z + g.sym() * 0.5);
                self.heap(p, g.range(0.94, 1.93), &mut g);
            }
        }
        let a = self.f.ground(-rot * 4.78, g.range(1.3, 3.24));
        let q = Quat::from_rotation_y(0.72 * rot) * Quat::from_rotation_z(PI * 0.475);
        self.relic(a + Y * 0.491, q, vec3(0.586, 1.477, 0.586), 17);
        self.garden(a + Y * 0.997, 0.747, &mut g);
        // A pile of fractured lintels where the far wall has subsided.
        let pile = self
            .f
            .ground(rot * g.range(4.08, 5.469), g.range(-3.711, -2.131));
        for i in 0..4 {
            let p = pile + X * g.sym() * 0.577 + Z * g.sym() * 0.242;
            let q = Quat::from_rotation_y(g.sym() * 0.55) * Quat::from_rotation_z(g.sym() * 0.43);
            self.relic(
                p + Y * (0.103 + i as f32 * 0.184),
                q,
                vec3(1.44, 0.288, 0.525),
                16,
            );
        }
        self.shoal(vec3(-rot * 4.14, 0., 3.95), 1.361, &mut g);
        self.shoal(vec3(rot * g.range(3.792, 5.2), 0., 7.492), 1.092, &mut g);
    }
}
