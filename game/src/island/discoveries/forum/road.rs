use super::*;
impl Atelier<'_> {
    // Sunken shop fronts. Courses break away from the corner and the
    // recessed wall panel is only present when the jambs survived.
    fn frontage(&mut self, p: Vec3, sign: f32, g: &mut Rng) {
        let rows = 2 + g.below(7);
        let inset = rows >= 6;
        let tail = if g.chance(0.5) { 1. } else { -1. };
        for i in 0..rows {
            let y = 0.047 + i as f32 * 0.456;
            for j in -1..=1 {
                if inset && j == 0 && (2..=4).contains(&i) {
                    continue;
                }
                if !inset && i > 1 && j != 1 && g.chance(0.35) {
                    break;
                }
                let a = p + Y * y + Z * (j as f32 * tail * 1.018);
                let q = Quat::from_rotation_x(g.sym() * 0.026);
                self.stone(
                    a,
                    vec3(0.395, 0.226, 0.501),
                    q,
                    0.,
                    if i % 4 == 1 { HONEY } else { IVORY },
                    MARBLE,
                );
            }
        }
        if inset {
            let mid = p + Y * 1.416;
            self.block(mid + X * sign * 0.181, vec3(0.21, 0.697, 0.52), NAVY);
            self.block(p + Y * 0.799, vec3(0.56, 0.089, 0.64), IVORY);
            // A shell in relief inside the niche.
            let hub = mid - Y * 0.417 - X * sign * 0.075;
            for i in -5..=5 {
                let v = i as f32 * 0.207;
                let rib = Z * v.sin() + Y * v.cos();
                let l = 0.86 - 0.429 * v.abs().powi(2);
                self.shaft(
                    hub,
                    hub + rib * l,
                    0.019,
                    0.091,
                    if i % 2 == 0 { GOLD } else { HONEY },
                    BRASS,
                    8,
                );
            }
            self.shaft(
                hub + X * sign * 0.033,
                hub - X * sign * 0.146,
                0.136,
                0.079,
                JADE,
                GLASS,
                16,
            );
            self.weeds(p + Y * 0.85 - X * sign * 0.47, -g.range(0.424, 0.896), g);
        }
        if g.chance(0.56) {
            self.garden(
                p + Y * (rows as f32 * 0.456 - 0.284) + Z * tail,
                g.range(0.751, 1.249),
                g,
            );
        }
        self.scroll(
            p - X * sign * 0.298 + Y * (rows as f32 * 0.197) - Z * tail,
            -X * sign,
            g.range(0.428, 0.944),
            g,
        );
        if g.chance(0.652) {
            self.shoal(
                p + Z * tail * 1.361 - X * sign * 0.592,
                g.range(0.698, 1.31),
                g,
            );
        }
    }
    fn bollard(&mut self, p: Vec3, g: &mut Rng) {
        self.block(p + Y * 0.04, vec3(0.38, 0.256, 0.38), HONEY);
        self.shaft(p + Y * 0.282, p + Y * 1.452, 0.32, 0.229, IVORY, MARBLE, 42);
        self.shaft(
            p + Y * 1.393,
            p + Y * 1.602,
            0.287,
            0.382,
            OXIDE,
            COPPER,
            20,
        );
        self.hoop(p + Y * 1.607, Y, 0.358, 0.031, GOLD, BRASS);
        self.shaft(p + Y * 1.61, p + Y * 1.881, 0.276, 0.145, JADE, GLASS, 10);
        self.shaft(p + Y * 1.872, p + Y * 1.969, 0.221, 0.091, GOLD, BRASS, 10);
        self.weeds(p + X * 0.29, 0.825, g);
    }

    pub(super) fn street(&mut self, d: &District, section: usize, t: f32) {
        let mut g = Rng::new(world::mix(d.key ^ (0x526f_6164 + section as u64)));
        let seed = world::active().seed;
        // Segment end points and the next segment's starting points both
        // refer to the same global chainage, including across tile seams.
        let local = |u: f32, x: f32, f: Frame| {
            let (q, along) = d.road(u);
            let delta = floor(q + Y.cross(along) * x) - f.o;
            let yaw = along.dot(f.x).atan2(along.dot(f.z));
            (
                vec3(delta.dot(f.x), delta.y, delta.dot(f.z)),
                Quat::from_rotation_y(yaw),
            )
        };
        let first = if section == 0 { -6 } else { -2 };
        for row in first..2 {
            let u = t + row as f32 + 0.5;
            let (a, _) = local(u, 0., self.f);
            let stair = (u - 26.).abs() < 2. || (u - 45.).abs() < 2.;
            for i in -2..=2 {
                let x = i as f32 * 0.953;
                let (mut p, q) = local(u, x, self.f);
                let dune = ruins::sample(seed, self.f.point(p)).dune;
                let drift = (u * 0.716 + x * 0.61 + self.f.salt).sin() * 0.573
                    + (x * 0.64 - u * 0.22).cos() * 0.427;
                let sand =
                    (dune * 0.59 * x.abs() + 0.143 * g.sym() + drift * 0.613 + 0.063 * x.abs())
                        .max(0.);
                let buried = g.chance(0.091 + 0.372 * sand);
                if !stair && buried {
                    if x.abs() > 1.3 && g.chance(0.14) {
                        self.weeds(p - Y * 0.043, g.range(0.48, 0.911), &mut g);
                    }
                    continue;
                }
                p.y = p.y.min(a.y + 0.084) - 0.151 + g.range(-0.039, 0.042) - sand * 0.179;
                let facing = q
                    * Quat::from_rotation_x(0.084 * g.sym())
                    * Quat::from_rotation_z(0.074 * g.sym());
                if stair {
                    self.stone(
                        p + Y * 0.086,
                        vec3(0.473, 0.236, 0.494),
                        q,
                        0.,
                        IVORY,
                        MARBLE,
                    );
                    self.stone(
                        p + Y * 0.319 + q * Z * 0.339,
                        vec3(0.442, 0.008, 0.062),
                        q,
                        0.,
                        HONEY,
                        MARBLE,
                    );
                } else {
                    self.stone(
                        p,
                        vec3(0.466, 0.221, 0.48),
                        facing,
                        0.,
                        IVORY * (1. - dune * 0.17),
                        MARBLE,
                    );
                    if i == 0 && g.chance(0.386) {
                        // Small diamonds form a broken spine in the paving.
                        let p = p + facing * Y * 0.223;
                        for (size, hue, style) in [
                            (0.257, NAVY, COPPER),
                            (0.182, GOLD, BRASS),
                            (0.127, JADE, COPPER),
                        ] {
                            self.stone(
                                p + facing * Y * (0.019 - size * 0.078),
                                vec3(size, 0.012, size),
                                facing * Quat::from_rotation_y(PI * 0.25),
                                0.,
                                hue,
                                style,
                            );
                        }
                    }
                }
            }
            for sign in [-1., 1.] {
                let (p, q) = local(u, 2.514 * sign, self.f);
                let k = ruins::sample(seed, self.f.point(p)).dune;
                if g.chance(k * 0.416 + 0.203) {
                    continue;
                }
                let curb = p.with_y(p.y.min(a.y + 0.126) - k * 0.127 + g.sym() * 0.086);
                self.stone(
                    curb,
                    vec3(0.156, 0.239, 0.481),
                    q * Quat::from_rotation_x(g.sym() * 0.128),
                    0.,
                    HONEY,
                    MARBLE,
                );
                if g.chance(0.153) {
                    self.weeds(curb + sign * X * 0.21, g.range(0.43, 1.07), &mut g);
                }
            }
        }
        let gate = 4 + (d.key % 3) as usize;
        if section == gate || section == 9 {
            if section == gate && d.key % 5 != 0 && d.key % 5 != 2 {
                self.propylaea(Y * 0.053, g.range(4.361, 5.586), d.key % 2 == 0, &mut g);
            } else {
                self.gate(
                    Y * 0.046,
                    2.832,
                    if section == 9 { 3.13 } else { 3.682 },
                    section == 9,
                    &mut g,
                );
            }
            self.heap(vec3(3.71, 0., 1.218), 1.049, &mut g);
            self.garden(self.f.ground(-3.512, 0.79), 1.224, &mut g);
            return;
        }
        for sign in [-1., 1.] {
            let b = self.f.ground(sign * g.range(3.218, 3.974), g.sym() * 0.442);
            if section != 1 && g.chance(0.242) {
                self.shoal(b, g.range(0.881, 1.678), &mut g);
                continue;
            }
            if section == 1 || section == 8 && g.chance(0.47) {
                self.bollard(b, &mut g);
            } else if (section == 2 || section == 3 || section == 7) && g.chance(0.733) {
                self.frontage(b, sign, &mut g);
            } else if g.chance(0.36) {
                let h = g.range(1.68, 4.13);
                self.column(b, 0.43, h, true);
                self.scroll(
                    b - X * sign * 0.333 + Y * h * 0.33,
                    -X * sign,
                    0.799,
                    &mut g,
                );
            } else if g.chance(0.36) {
                let q =
                    Quat::from_rotation_y(PI * 0.5 + g.sym() * 0.41) * Quat::from_rotation_z(1.477);
                self.relic(b + Y * 0.273, q, vec3(0.465, 1.293, 0.465), 17);
                self.weeds(b + X * 0.273 + Y * 0.535, 0.69, &mut g);
            } else {
                self.heap(b, g.range(0.698, 1.408), &mut g);
            }
            if g.chance(0.498) {
                self.shoal(
                    self.f.ground(sign * 3.113, g.sym() * 1.749),
                    g.range(0.751, 1.356),
                    &mut g,
                );
            }
        }
    }
}
