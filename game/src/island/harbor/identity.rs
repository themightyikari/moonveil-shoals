// Local X follows the lintel. The face of a relief looks down +Z.
// The anchor, decoration and motion all share the same site transform.
fn identity(r: &mut Yard, k: usize, c: Camera, dye: Vec3, motif: usize) {
    let [wx, wz, force, _] = c.sky.uniform()[0];
    let wind = vec3(wx, 0., wz);
    let d = vec3(r.right.dot(wind), 0., r.side.dot(wind)).normalize_or(X);
    let strength = force.clamp(0., 1.);
    let clock = c.t * (1.68 + strength * 1.36) + r.seed * 3.12;
    let enamel = dye.lerp(vec3(1., 0.93, 0.67), 0.086);
    match k {
        312 | 313 => identity_banner(r, k == 313, d, strength, clock, enamel, motif),
        314 | 323 => identity_gate(r, k == 323, enamel, motif, clock),
        315 => identity_inlay(r, enamel, motif),
        316 => identity_wrap(r, enamel, motif),
        317 => identity_turtle(r, enamel, motif),
        318 => identity_fan(r, enamel, motif),
        319 => identity_chimes(r, enamel, motif, clock, strength),
        320 => identity_wave(r, enamel, motif),
        321 => identity_porcelain(r, enamel, motif),
        322 => identity_garland(r, enamel, motif, clock, strength),
        _ => {}
    }
}

fn identity_anchor(r: &mut Yard, p: Vec3, h: f32, w: f32, col: Vec3) {
    r.tube(p - Y * 0.12, p + Y * h, w, w * 0.76, WALNUT, WOOD_GRAIN, 12);
    r.tube(
        p - Y * 0.06,
        p + Y * 0.11,
        w * 1.55,
        w * 1.39,
        ROCK,
        BAKED,
        8,
    );
    r.tube(
        p + Y * 0.11,
        p + Y * 0.26,
        w * 1.23,
        w * 1.12,
        col,
        WOOD_GRAIN,
        12,
    );
    for y in [0.14, 0.25, h - 0.08] {
        r.band(
            p + Y * y,
            if y > 0.3 { w * 0.88 } else { w * 1.26 },
            0.024,
            BRASS,
        );
    }
    r.lash(p + Y * 0.30, w * 1.037);
}

fn identity_face(a: f32) -> Vec3 {
    let (x, y) = a.sin_cos();
    vec3(x, y, 0.)
}
fn identity_ring(r: &mut Yard, p: Vec3, rad: f32, w: f32, col: Vec3) {
    let inner = rad - w;
    for i in 0..32 {
        let a = identity_face(TAU * i as f32 / 32.);
        let b = identity_face(TAU * (i + 1) as f32 / 32.);
        r.sheet(
            p + a * inner,
            p + a * rad,
            p + b * rad,
            p + b * inner,
            col,
            POLISHED,
        );
    }
}
// Die-struck rosettes. Each island stamps a different petal count, centre
// and contrasting enamel into the common bronze border.
fn identity_stamp(r: &mut Yard, p: Vec3, rad: f32, dye: Vec3, motif: usize) {
    let n = 4 + motif % 7;
    r.tube(p - Z * 0.035, p, rad, rad * 0.97, NIGHT, POLISHED, 24);
    identity_ring(r, p + Z * 0.002, rad * 0.978, rad * 0.068, BRASS);
    for i in 0..n {
        let angle = i as f32 * TAU / n as f32;
        let ax = identity_face(angle);
        let u = identity_face(angle + 1.5708);
        let along = |f: f32| p + ax * (f * rad) + Z * (rad * 0.034);
        let across = u * rad * (1.1 / n as f32);
        let tip = along(if motif > 6 && i % 2 == 0 { 0.65 } else { 0.84 });
        r.sheet(
            along(0.05),
            along(0.46) + across,
            tip,
            along(0.46) - across,
            if i % 2 == 0 { LINEN } else { dye },
            POLISHED,
        );
    }
    r.orb(
        p + Z * 0.013,
        vec3(0.245, 0.245, 0.17) * rad,
        BRASS,
        POLISHED,
    );
}

fn identity_banner(r: &mut Yard, tall: bool, d: Vec3, force: f32, t: f32, dye: Vec3, motif: usize) {
    let (h, width, drop, w) = if tall {
        (4.86, 1.83, 1.15, 0.104)
    } else {
        (3.28, 1.28, 0.78, 0.083)
    };
    identity_anchor(r, O, h, w, dye);
    r.orb(Y * h, Vec3::splat(w * 1.18), BRASS, POLISHED);
    for y in [0.58, h - drop - 0.22, h - 0.24] {
        r.lash(Y * y, w * 1.08);
        r.band(Y * (y + 0.046), w, 0.024, BRASS);
    }
    if tall {
        for i in 0..4 {
            let v = wheel(i as f32 * PI * 0.5);
            r.board(
                v * 0.207 + Y * 0.08,
                v * 0.066 + Y * 0.72,
                0.067,
                0.071,
                OAK,
            );
        }
    }
    let side = Y.cross(d);
    let point = |u: f32, v: f32| {
        let s = (7.8 * u - t * 1.44 + v * 0.82).sin();
        let gust = (15. * u + 3. * v - t * 1.98).sin();
        let billow = width * u * (s * (0.072 + force * 0.047) + 0.020 * gust);
        let notch = if tall {
            u * (1. - (v * 2. - 1.).abs()) * 0.145
        } else {
            0.
        };
        let trim = if tall {
            0.5 - v
        } else {
            (0.5 - v) * (1. - 0.932 * u)
        };
        let sag = width * u * (0.181 - force * 0.121 + 0.035 * s);
        Y * (h - 0.245 - drop * 0.5 + trim * drop - sag)
            + d * (w + width * (u - notch))
            + side * billow
    };
    // The field, hem and palm fronds are painted into the same moving
    // triangles. Both sides use identical coordinates in a crosswind.
    let cols = if tall { 28 } else { 24 };
    let rows = if tall { 16 } else { 13 };
    for i in 0..cols {
        for j in 0..rows {
            let u = i as f32 / cols as f32;
            let v = j as f32 / rows as f32;
            let u1 = (i + 1) as f32 / cols as f32;
            let v1 = (j + 1) as f32 / rows as f32;
            let x = (u + u1) * 0.5;
            let y = (v + v1) * 0.5;
            let p = point(u, v);
            let q = point(u1, v);
            let a = point(u1, v1);
            let b = point(u, v1);
            let diamond = (x - 0.4).abs() * 1.62 + (y - 0.5).abs();
            let mark = if tall {
                (0.23..0.30).contains(&diamond)
                    || diamond < 0.103
                    || ((x - 0.725).abs() < 0.065 && (y - 0.5).abs() < 0.12)
            } else {
                let arm = (x * 4.35).fract();
                ((y - 0.5).abs() < 0.066 || ((y - 0.5).abs() - arm * 0.38).abs() < 0.079)
                    && x < 0.77
            };
            let col = if j == 0 || j == rows - 1 || i == 0 {
                NIGHT
            } else if i == 1 || j == 1 || j == rows - 2 {
                if (i + j + motif) % 4 < 2 {
                    LINEN
                } else {
                    BRASS
                }
            } else if mark {
                LINEN
            } else if i >= cols - 2 {
                BRASS
            } else if tall && diamond < 0.23 {
                NIGHT
            } else {
                dye
            };
            r.sheet(p, q, a, b, col, BAKED);
            r.sheet(b, a, q, p, col * 0.96, BAKED);
        }
    }
    for x in [0., 0.5, 1.] {
        let knot = point(0., x);
        r.lash(Y * knot.y, w * 0.96);
        r.orb(knot, Vec3::splat(0.033), BRASS, POLISHED);
    }
}

fn identity_gate(r: &mut Yard, arched: bool, dye: Vec3, motif: usize, t: f32) {
    let h = if arched { 2.47 } else { 2.66 };
    for s in [-1., 1.] {
        let x = s * 1.12;
        let foot = X * x;
        identity_anchor(r, foot, h, 0.147, dye);
        r.tube(
            foot + Y * 0.42,
            foot + Y * 1.97,
            0.147,
            0.128,
            dye,
            WOOD_GRAIN,
            12,
        );
        for y in [0.385, 0.49, 1.83, 1.99, 2.23] {
            r.band(
                foot + Y * y,
                0.159,
                0.046,
                if y > 1.98 { BRASS } else { COPPER },
            );
        }
        for face in [-1., 1.] {
            let z = Z * (face * 0.151);
            for i in 0..6 {
                let p = foot + z + Y * (0.6 + i as f32 * 0.2);
                let peak = p + Y * 0.11;
                let col = if (i + motif) % 3 == 0 { LINEN } else { CANE };
                for sign in [-1., 1.] {
                    let a = p + X * sign * 0.079;
                    r.sheet(a, peak, peak + Y * 0.041, a + Y * 0.041, col, WOOD_GRAIN);
                }
            }
            let brace = foot + z + Y * 2.02;
            r.board(brace, brace - X * (s * 0.48) + Y * 0.37, 0.079, 0.1, CANE);
        }
        r.lash(foot + Y * 2.14, 0.14);
        r.band(foot + Y * (h - 0.015), 0.164, 0.118, BRASS);
        let p = foot + Y * (h + 0.03);
        r.tube(p, p + Y * 0.122, 0.159, 0.021, dye, POLISHED, 12);
    }
    if arched {
        // Two curved strakes with separate gilded keystones.
        let arc = |x: f32| vec3(x, 2.42 + 0.34 * (1. - (x / 1.25).powi(2)), 0.);
        for i in 0..16 {
            let a = arc((i as f32 - 8.) * 0.164);
            let b = arc((i as f32 - 7.) * 0.164);
            r.board(a, b, 0.33, 0.24, if i % 2 == 0 { dye } else { dye * 0.85 });
            r.board(a + Y * 0.112, b + Y * 0.112, 0.382, 0.055, BRASS);
            r.board(a - Y * 0.119, b - Y * 0.119, 0.364, 0.046, CANE);
            for side in [-1., 1.] {
                let p = (a + b) * 0.5 + Z * (side * 0.176);
                r.orb(p, vec3(0.035, 0.063, 0.022), LINEN, POLISHED);
            }
        }
        // A graduated shell garland that sways from the arch.
        let f = |x: f32| vec3(x, 2.29 + 0.117 * x * x, 0.078 + (t + 3. * x).sin() * 0.022);
        for i in 0..20 {
            let a = f(i as f32 * 0.106 - 1.06);
            let b = f((i + 1) as f32 * 0.106 - 1.06);
            r.tie(a, b, 0.012, TWINE);
            let q = (a + b) * 0.5;
            r.orb(
                q - Y * 0.036,
                vec3(0.035, 0.056, 0.022),
                if i % 2 == 0 { SHELL } else { dye },
                POLISHED,
            );
        }
        r.board(vec3(0., 2.29, 0.), vec3(0., 2.68, 0.), 0.11, 0.092, WALNUT);
        identity_stamp(r, vec3(0., 2.682, 0.228), 0.287, dye, motif);
    } else {
        r.board(
            vec3(-1.38, 2.488, 0.),
            vec3(1.38, 2.488, 0.),
            0.289,
            0.32,
            dye,
        );
        for y in [2.312, 2.667] {
            r.board(
                vec3(-1.391, y, 0.),
                vec3(1.391, y, 0.),
                0.334,
                0.071,
                WALNUT,
            );
            r.board(
                vec3(-1.35, y, 0.17),
                vec3(1.35, y, 0.17),
                0.021,
                0.023,
                BRASS,
            );
        }
        for side in [-1., 1.] {
            for sign in [-1., 1.] {
                let z = Z * (side * 0.147);
                for i in 0..8 {
                    let p = X * sign * (0.244 + 0.146 * i as f32) + z;
                    let a = p + Y * 2.38;
                    let b = p + Y * 2.607;
                    let color = if (i + motif) % 3 == 0 { BRASS } else { LINEN };
                    r.sheet(
                        a,
                        p + Y * 2.49 + X * 0.061,
                        b,
                        p + Y * 2.49 - X * 0.061,
                        color,
                        POLISHED,
                    );
                }
            }
        }
        identity_stamp(r, vec3(0., 2.49, 0.199), 0.218, dye, motif);
    }
}

fn identity_foot(r: &mut Yard, height: f32, dye: Vec3) {
    r.tube(-Y * 0.055, Y * 0.118, 0.211, 0.19, WALNUT, WOOD_GRAIN, 12);
    r.band(Y * 0.123, 0.185, 0.036, BRASS);
    r.tube(Y * 0.14, Y * height, 0.104, 0.073, dye, WOOD_GRAIN, 12);
    for j in 0..3 {
        r.band(Y * (0.2 + 0.06 * j as f32), 0.108, 0.018, CANE);
    }
}

fn identity_inlay(r: &mut Yard, dye: Vec3, motif: usize) {
    identity_foot(r, 1.08, WALNUT);
    let p = Y * 1.04;
    r.tube(p - Z * 0.059, p + Z * 0.085, 0.62, 0.615, CLAY, BAKED, 40);
    r.tube(p + Z * 0.085, p + Z * 0.103, 0.594, 0.59, NIGHT, BAKED, 40);
    identity_ring(r, p + Z * 0.108, 0.612, 0.041, BRASS);
    // Alternating radial cuts of nacre form a pinwheel. Angle-dependent
    // petal lengths vary the spiral, each shard sits proud of the grout.
    let n = 7 + motif % 4;
    for j in 0..3 {
        let lo = 0.104 + j as f32 * 0.15;
        let hi = lo + 0.143;
        let count = n * (j + 1);
        for i in 0..count {
            let a = TAU * i as f32 / count as f32 + 0.29 * j as f32;
            let da = TAU / count as f32;
            let point = |s: f32, f: f32| {
                p + identity_face(a + s * da + 0.176 * f) * (lo * (1. - f) + hi * f)
                    + Z * (0.113 + 0.024 * (PI * f).sin())
            };
            let mut col = match (i + j * 2 + motif) % 5 {
                0 => LINEN,
                1 => vec3(0.82, 0.43, 0.31),
                2 => dye,
                3 => vec3(0.77, 0.88, 0.78),
                _ => AQUA,
            };
            for row in 0..3 {
                let v = row as f32 / 3.;
                let u = (row + 1) as f32 / 3.;
                r.sheet(
                    point(0.065, v),
                    point(0.935, v),
                    point(0.935, u),
                    point(0.065, u),
                    col,
                    POLISHED,
                );
                col = col.lerp(LINEN, 0.19);
            }
        }
    }
    identity_stamp(r, p + Z * 0.164, 0.11, dye, motif);
}

fn identity_wrap(r: &mut Yard, dye: Vec3, motif: usize) {
    identity_anchor(r, O, 1.58, 0.157, dye);
    r.tube(Y * 0.392, Y * 1.465, 0.152, 0.152, NIGHT, WOOD_GRAIN, 14);
    for braid in 0..6 {
        let k = braid % 3;
        let dir = if braid < 3 { 1. } else { -1. };
        let helix = |u: f32| {
            let phase = u * 2.05 * TAU;
            let theta = phase * dir + k as f32 * TAU / 3.;
            let w = 0.181 + 0.016 * dir * (phase * 3.).cos();
            Y * (0.417 + u * 0.978) + wheel(theta) * w
        };
        let color = if dir < 0. {
            if k == motif % 3 {
                BRASS
            } else {
                LINEN
            }
        } else {
            dye
        };
        for i in 0..48 {
            let a = helix(i as f32 / 48.);
            let b = helix((i + 1) as f32 / 48.);
            r.tie(a, b, 0.021, color);
        }
    }
    for y in [0.408, 1.397, 1.52] {
        r.band(Y * y, 0.218, 0.073, if y < 1.5 { BRASS } else { dye });
        r.lash(Y * (y - 0.062), 0.178);
    }
    r.orb(Y * 1.603, vec3(0.15, 0.102, 0.15), dye, POLISHED);
    identity_stamp(r, vec3(0., 1.458, 0.233), 0.123, dye, motif);
}

fn identity_turtle(r: &mut Yard, dye: Vec3, motif: usize) {
    identity_foot(r, 0.78, OAK);
    let shell = Y * 0.936;
    // Elliptic back with carved scutes and a separate undershell.
    r.orb(
        shell - Z * 0.059,
        vec3(0.359, 0.455, 0.19),
        CANE,
        WOOD_GRAIN,
    );
    r.orb(shell, vec3(0.353, 0.448, 0.237), WALNUT, WOOD_GRAIN);
    let dome = |u: f32, v: f32| {
        shell
            + vec3(
                u * 0.353,
                v * 0.448,
                0.245 * (1. - u * u - v * v).max(0.01).sqrt(),
            )
    };
    for i in 0..16 {
        let n = identity_face(TAU * i as f32 / 16.);
        let p = shell + vec3(n.x * 0.345, n.y * 0.441, 0.012);
        r.orb(
            p,
            vec3(0.043, 0.047, 0.034),
            if i % 2 == 0 { CANE } else { OAK },
            WOOD_GRAIN,
        )
    }
    // Split each curved hexagon into six tapered enamel panels.
    for i in -2i32..=2 {
        for j in -2i32..=2 {
            let u = i as f32 * 0.420;
            let v = (j as f32 + if i % 2 == 0 { 0. } else { 0.5 }) * 0.453;
            if u * u + v * v > 0.56 {
                continue;
            }
            let corner = |k: usize| {
                let a = TAU * k as f32 / 6.;
                dome(u + a.cos() * 0.25, v + a.sin() * 0.235)
            };
            let pigment = dye.lerp(CANE, 0.15 + 0.11 * (i.abs() + j.abs()) as f32);
            for k in 0..6 {
                let a = corner(k);
                let b = corner(k + 1);
                let pole = dome(u, v) + Z * 0.014;
                r.sheet(
                    a,
                    b,
                    pole,
                    pole,
                    pigment * (0.89 + 0.083 * (k % 3) as f32),
                    WOOD_GRAIN,
                );
                r.tie(a, b, 0.006, BRASS);
            }
        }
    }
    let head = shell + Y * 0.543;
    r.rod(shell + Y * 0.36, head, 0.107, CANE);
    r.orb(head, vec3(0.146, 0.169, 0.122), OAK, WOOD_GRAIN);
    r.orb(
        head + vec3(0., 0.066, 0.074),
        vec3(0.102, 0.066, 0.059),
        CANE,
        BAKED,
    );
    for sign in [-1., 1.] {
        let eye = head + vec3(0.106 * sign, 0.032, 0.078);
        r.orb(eye, Vec3::splat(0.041), BRASS, POLISHED);
        r.orb(eye + Z * 0.021, Vec3::splat(0.027), NIGHT, POLISHED);
        r.orb(
            eye + Z * 0.044 + Y * 0.007,
            Vec3::splat(0.008),
            LINEN,
            POLISHED,
        );
        for front in [true, false] {
            let point = |u: f32, v: f32| {
                let (x, y, w) = if front {
                    (
                        0.22 + 0.357 * u,
                        0.213 + 0.224 * (u * 2.32).sin() - u * 0.054,
                        0.078,
                    )
                } else {
                    (0.15 + 0.293 * u, -0.249 - u * 0.251, 0.069)
                };
                let ease = (1. - u * u).max(0.005).sqrt();
                shell
                    + vec3(
                        sign * x,
                        y + v * w * ease,
                        0.016 - 0.097 * u + if v == 0. { 0.043 * ease } else { 0. },
                    )
            };
            for j in 0..9 {
                let a = j as f32 / 9.;
                let b = (j + 1) as f32 / 9.;
                for s in [-1., 1.] {
                    r.sheet(
                        point(a, 0.),
                        point(b, 0.),
                        point(b, s),
                        point(a, s),
                        if j % 3 == 1 { CANE } else { OAK },
                        WOOD_GRAIN,
                    );
                }
                r.sheet(
                    point(a, 1.),
                    point(a, -1.),
                    point(b, -1.),
                    point(b, 1.),
                    WALNUT,
                    WOOD_GRAIN,
                );
                r.tie(point(a, 0.), point(b, 0.), 0.009, dye);
            }
        }
    }
    identity_stamp(r, shell + Z * 0.278, 0.072, dye, motif);
}

fn identity_fan(r: &mut Yard, dye: Vec3, motif: usize) {
    let p = vec3(0., 1.04, 0.057);
    identity_foot(r, p.y + 0.17, WALNUT);
    r.rod(
        vec3(-0.47, 1.23, -0.039),
        vec3(0.47, 1.23, -0.039),
        0.041,
        CANE,
    );
    for i in 0..36 {
        let q = |u: f32, v: f32| {
            let theta = ((i as f32 + u) / 36. - 0.5) * 4.37;
            let radius = 0.106 + v * (0.509 + 0.021 * (5. * theta).cos());
            let fold = if u == 0.5 { 0.044 } else { 0. };
            p + identity_face(theta) * radius + Z * (fold * v + 0.044 * v * v)
        };
        // Interlace alternating cords over the peaks of each pleat.
        for j in 0..11 {
            let u = j as f32 / 11.;
            let v = (j + 1) as f32 / 11.;
            let col = match (j + i % 2 + motif) % 11 {
                0 | 3 | 9 => dye,
                1 | 4 => LINEN,
                2 | 5 | 8 => CANE,
                _ => {
                    if i % 4 == 0 {
                        COPPER
                    } else {
                        TWINE
                    }
                }
            };
            r.sheet(q(0., u), q(0.5, u), q(0.5, v), q(0., v), col, ROPE);
            r.sheet(q(0.5, v), q(0.5, u), q(1., u), q(1., v), col * 0.83, ROPE);
        }
        r.tie(
            q(0., 0.),
            q(0., 1.),
            0.0047,
            if i % 3 == 0 { BRASS } else { OAK },
        );
        r.tie(q(0., 1.), q(1., 1.), 0.012, dye);
    }
    identity_stamp(r, p + Z * 0.052, 0.155, dye, motif);
    for i in [-1., 0., 1.] {
        let a = p + vec3(0.067 * i, -0.114, 0.027);
        let b = a - Y * (0.24 - i.abs() * 0.062);
        r.tie(a, b, 0.009, TWINE);
        r.orb(b, vec3(0.026, 0.048, 0.026), BRASS, POLISHED);
    }
}

fn identity_chimes(r: &mut Yard, dye: Vec3, motif: usize, t: f32, force: f32) {
    for side in [-1., 1.] {
        let p = X * 0.485 * side;
        identity_anchor(r, p, 1.583, 0.052, WALNUT);
        r.board(p - Z * 0.275, p + Z * 0.275, 0.125, 0.13, OAK);
        r.rod(p + Y * 1.25, p - X * side * 0.223 + Y * 1.567, 0.034, CANE);
        r.lash(p + Y * 1.505, 0.053);
    }
    r.board(
        vec3(-0.56, 1.566, 0.),
        vec3(0.56, 1.566, 0.),
        0.139,
        0.099,
        dye,
    );
    // Brass resonators form a pentatonic length sequence. Independent
    // periods make the clapper and tails pass one another in the breeze.
    let notes = [1., 0.891, 0.794, 0.667, 0.595, 0.5, 0.445];
    for i in 0..7 {
        let q = vec3((i as f32 - 3.) * 0.112, 1.521, 0.);
        let len = 0.737 * notes[(i + motif) % 7];
        let phase = t * (0.621 + 0.127 / len) + i as f32 * 0.91;
        let sway = (0.056 + 0.127 * force) * phase.sin();
        let axis = vec3(0.019 * (phase * 1.9).sin(), -1., sway).normalize();
        let a = q + axis * (0.25 - 0.035 * (i as f32 - 3.).abs());
        let b = a + axis * len;
        r.tie(q, a, 0.0058, TWINE);
        r.orb(a, Vec3::splat(0.042), dye, POLISHED);
        r.tube(
            a,
            b,
            0.026,
            0.038,
            if i % 3 == 1 { COPPER } else { BRASS },
            POLISHED,
            12,
        );
        r.tube(b - axis * 0.035, b, 0.037, 0.046, dye, POLISHED, 12);
        r.tube(b, b + axis * 0.004, 0.031, 0.031, NIGHT, POLISHED, 12);
        r.tube(
            a + axis * 0.074,
            a + axis * 0.087,
            0.033,
            0.033,
            LINEN,
            POLISHED,
            10,
        );
        let end = b + axis * 0.099;
        r.tie(b, end, 0.0045, TWINE);
        r.orb(end, vec3(0.024, 0.034, 0.024), SHELL, POLISHED);
    }
    let p = vec3(0., 1.58, 0.087);
    identity_stamp(r, p, 0.133, dye, motif);
    let clapper = p + vec3(
        0.11 * (t * 0.98).sin(),
        -0.827,
        0.086 + 0.071 * (t * 0.73).sin(),
    );
    r.tie(p, clapper, 0.006, TWINE);
    r.orb(clapper, Vec3::splat(0.05), OAK, WOOD_GRAIN);
    let tip = clapper + vec3(0., -0.302, 0.045 * (t * 1.2).sin());
    let mid = clapper.lerp(tip, 0.5);
    r.sheet(clapper, mid - X * 0.064, tip, mid + X * 0.064, dye, BAKED);
    r.sheet(clapper, mid + X * 0.064, tip, mid - X * 0.064, dye, BAKED);
}

fn identity_wave(r: &mut Yard, dye: Vec3, motif: usize) {
    for sign in [-1., 1.] {
        identity_anchor(r, X * 0.515 * sign, 1.594, 0.075, WALNUT);
        let q = X * 0.515 * sign;
        r.board(
            q - Z * 0.22 + Y * 0.057,
            q + Z * 0.22 + Y * 0.057,
            0.17,
            0.114,
            OAK,
        );
        r.orb(q + Y * 1.619, Vec3::splat(0.083), COPPER, POLISHED);
    }
    let p = vec3(0., 1.018, 0.09);
    for i in 0..7 {
        let y = Y * ((i as f32 - 3.) * 0.15);
        r.board(p + y - X * 0.617, p + y + X * 0.617, 0.081, 0.151, WALNUT);
    }
    let base = p + Z * 0.058;
    let tile = |x: f32, y: f32| base + X * ((x - 10.) * 0.059) + Y * ((y - 9.) * 0.056);
    let shift = motif as f32 * 0.50;
    for i in 0..20 {
        let x = i as f32;
        for j in 0..18 {
            let y = j as f32;
            let u = x / 19.;
            let v = y / 17.;
            let wave = 0.38
                + 0.098 * (u * 7.92 + shift).sin()
                + 0.22 * (-((u - 0.193) * 7.3).powi(2)).exp();
            let trough = 0.164 + 0.086 * (u * 9.5 + 1. + shift).sin();
            let sun = (u - 0.712).hypot(v - 0.77);
            let col = if sun < 0.13 {
                vec3(1., 0.618, 0.108)
            } else if sun < 0.177 {
                LINEN
            } else if (v - wave).abs() < 0.037 || (v - trough).abs() < 0.023 {
                vec3(0.803, 0.986, 0.93)
            } else if v > wave {
                SIGNAL.lerp(dye, 0.12 + 0.83 * v.powi(2))
            } else if v > trough {
                dye.lerp(AQUA, 0.53)
            } else {
                NIGHT.lerp(TIN, 0.24 + 0.47 * v)
            };
            let h = 0.005 * ((x * 4.83 + y * 2.97).sin());
            let q = tile(x + 0.5, y + 0.5) + Z * h;
            let a = X * 0.028;
            let b = Y * 0.026;
            r.sheet(q - a - b, q + a - b, q + a + b, q - a + b, col, POLISHED);
        }
    }
    for sign in [-1., 1.] {
        let rail = base + Y * (0.534 * sign);
        r.board(rail - X * 0.647, rail + X * 0.647, 0.079, 0.078, OAK);
        r.board(
            rail - X * 0.632 + Z * 0.044,
            rail + X * 0.632 + Z * 0.044,
            0.013,
            0.022,
            BRASS,
        );
        r.post(0.613 * sign, base.z, 0.498, 1.54, 0.059, BRASS);
    }
    // Foam spiralling away from the crest of the lead wave.
    let crest = tile(4.5, 10.36 + 1.69 * (0.19 * 7.92 + shift).sin()) + Z * 0.021;
    let spiral = |u: f32| crest + identity_face(-1. + 5.65 * u) * (0.128 - 0.11 * u);
    for i in 0..18 {
        let u = i as f32 / 18.;
        let v = (i + 1) as f32 / 18.;
        r.tube(
            spiral(u),
            spiral(v),
            0.018 - u * 0.011,
            0.018 - v * 0.011,
            LINEN,
            POLISHED,
            6,
        );
    }
    for i in 0..6 {
        let a = i as f32;
        let q = crest + vec3(-0.087 + 0.036 * a, 0.151 + 0.028 * (a * 1.7).cos(), 0.);
        r.orb(
            q,
            Vec3::splat(0.011 + 0.004 * (a * 4.).sin()),
            LINEN,
            POLISHED,
        )
    }
}

fn identity_porcelain(r: &mut Yard, dye: Vec3, motif: usize) {
    identity_foot(r, 1.092, CLAY);
    let p = vec3(0., 1.101, 0.054);
    r.tube(p - Z * 0.112, p + Z * 0.038, 0.468, 0.559, CLAY, BAKED, 40);
    r.tube(
        p + Z * 0.038,
        p + Z * 0.085,
        0.559,
        0.513,
        LINEN,
        POLISHED,
        40,
    );
    let front = p + Z * 0.09;
    for (j, rad) in [0.512, 0.486, 0.383, 0.358].into_iter().enumerate() {
        identity_ring(r, front, rad, 0.018, if j % 2 == 0 { TIN } else { BRASS })
    }
    for i in 0..36 {
        let a = identity_face(TAU * i as f32 / 36.);
        let b = identity_face(TAU * (i as f32 + 0.36) / 36.) - a;
        let center = front + Z * 0.003 + a * 0.426;
        r.sheet(
            center - a * 0.038,
            center - b * 0.44,
            center + a * 0.038,
            center + b * 0.44,
            if i % 3 == 0 { CLAY } else { dye },
            POLISHED,
        );
    }
    // Raised, fluted petals provide real relief over the glazed ground.
    let count = 5 + motif % 5;
    for i in 0..count {
        let angle = TAU * i as f32 / count as f32;
        let axis = identity_face(angle);
        let side = identity_face(angle + PI * 0.5);
        let along = |u: f32, v: f32| {
            let wave = (u * PI).sin();
            front
                + Z * (0.018 + 0.044 * wave - 0.016 * v.abs())
                + axis * (0.103 + u * 0.227)
                + side * (v * wave * 0.586 / count as f32)
        };
        for j in 0..7 {
            let a = j as f32 / 7.;
            let b = (j + 1) as f32 / 7.;
            for v in [-1., 1.] {
                r.sheet(
                    along(a, 0.),
                    along(b, 0.),
                    along(b, v),
                    along(a, v),
                    if v < 0. { dye } else { dye.lerp(LINEN, 0.33) },
                    POLISHED,
                );
            }
        }
    }
    identity_stamp(r, front + Z * 0.071, 0.137, dye, motif);
    for s in [-1., 1.] {
        let p = vec3(s * 0.287, 0.668, 0.014);
        r.rod(vec3(s * 0.087, 0.279, 0.), p, 0.04, OAK);
        r.metal(p, p + Z * 0.14, 0.038, BRASS);
        r.metal(p + Z * 0.14, p + Z * 0.14 + Y * 0.085, 0.036, BRASS);
    }
}
fn identity_garland(r: &mut Yard, dye: Vec3, motif: usize, t: f32, force: f32) {
    let post = -X * 0.355;
    identity_anchor(r, post, 1.622, 0.079, dye);
    r.board(
        post - Y * 0.002 - Z * 0.238,
        post - Y * 0.002 + Z * 0.238,
        0.133,
        0.145,
        WALNUT,
    );
    r.board(
        vec3(-0.47, 1.553, 0.),
        vec3(0.43, 1.553, 0.),
        0.117,
        0.093,
        OAK,
    );
    r.board(post + Y * 1.27, vec3(-0.123, 1.523, 0.), 0.072, 0.075, CANE);
    r.lash(post + Y * 1.495, 0.087);
    r.orb(post + Y * 1.633, Vec3::splat(0.076), BRASS, POLISHED);
    identity_stamp(r, post + Y * 1.548 + Z * 0.113, 0.104, dye, motif);
    for bundle in 0..3 {
        let head = vec3(-0.123 + bundle as f32 * 0.219, 1.521, 0.);
        let phase = t * 0.76 + bundle as f32 * 0.76;
        let sway = (0.034 + force * 0.062) * phase.sin();
        let dir = vec3(0.029 * phase.cos(), -1., sway).normalize();
        let start = head + dir * if bundle == 1 { 0.368 } else { 0.193 };
        r.tie(head, start, 0.011, TWINE);
        let bundle_color = [
            vec3(0.208, 0.501, 0.082),
            vec3(0.637, 0.263, 0.085),
            vec3(0.118, 0.392, 0.202),
        ][bundle];
        for stem in 0..5 {
            let angle = TAU * stem as f32 / 5. + 0.1 * phase.cos();
            let outward = wheel(angle);
            let sideways = wheel(angle + PI * 0.5);
            let len = 0.378 + 0.168 * (angle * 3.31).cos();
            let spine = |u: f32| start + dir * u * len + outward * (0.073 * u * u + 0.018);
            r.tie(spine(0.), spine(1.), 0.007, bundle_color);
            for row in 1..=5 {
                let u = row as f32 / 5.;
                let knot = spine(u);
                let s = if row % 2 == 0 { 1. } else { -1. };
                let tip = knot + dir * 0.114 + sideways * s * 0.069 + outward * 0.053;
                let middle = tip.lerp(knot, 0.45);
                let ridge = middle + outward * 0.026;
                let color = bundle_color.lerp(LINEN, 0.224 * u);
                for f in [-1., 1.] {
                    let edge = middle + sideways * f * 0.031;
                    let pigment = if f < 0. { color } else { color * 0.72 };
                    r.sheet(knot, ridge, tip, edge, pigment, BAKED);
                    r.sheet(edge, tip, ridge, knot, pigment * 0.91, BAKED);
                }
            }
            let fruit = spine(0.932);
            r.orb(
                fruit,
                vec3(0.021, 0.043, 0.021),
                if stem % 2 == 0 { SIGNAL } else { YOLK },
                BAKED,
            );
        }
        r.lash(start + dir * 0.027, 0.044);
        r.band(start, 0.043, 0.029, dye);
    }
}

#[cfg(test)]
mod identity_tests {
    use super::*;
    fn mesh(k: usize, t: f32, motif: usize) -> Mesh {
        let mut c = Camera::new();
        c.t = t;
        let mut m = Mesh::default();
        let mut yard = Yard {
            m: &mut m,
            p: O,
            right: X,
            side: Z,
            g: 0.,
            h: 0.,
            water: 0.,
            open: false,
            seed: 0.23,
        };
        identity(&mut yard, k, c, TIN, motif);
        m
    }
    #[test]
    fn ornaments_have_support_and_portals_stay_open() {
        for (k, top) in (312..=323).zip([
            3.4, 5., 2.86, 1.70, 1.72, 1.66, 1.73, 1.74, 1.72, 1.70, 1.72, 3.,
        ]) {
            let m = mesh(k, 3.31, 5);
            assert!(m.idx.len() > 300 && m.idx.iter().all(|&i| (i as usize) < m.vtx.len()));
            let mut low = f32::INFINITY;
            let mut peak = f32::NEG_INFINITY;
            for v in &m.vtx {
                let p = Vec3::from(v.p);
                assert!(p.is_finite() && Vec3::from(v.n).is_finite(), "mesh {k}");
                if matches!(k, 314 | 323) && p.x.abs() < 0.88 {
                    assert!(p.y > 2.05, "{k} obstructs opening at {p:?}")
                }
                if (315..=322).contains(&k) {
                    assert!(p.x.abs() < 0.657, "mesh {k} width at {p:?}")
                }
                low = low.min(p.y);
                peak = peak.max(p.y);
            }
            assert!(
                low <= 0. && (peak - top).abs() < 0.115,
                "{k}, extent {low} to {peak}"
            );
        }
    }
    #[test]
    fn cloth_garlands_and_chimes_move_with_stable_roots() {
        for k in [312, 313, 319, 322, 323] {
            let a = mesh(k, 0.13, 2);
            let b = mesh(k, 0.81, 2);
            assert_eq!(a.vtx.len(), b.vtx.len());
            assert_eq!(a.vtx[0].p, b.vtx[0].p);
            assert!(a.vtx.iter().zip(&b.vtx).any(|(x, y)| x.p != y.p));
        }
    }
}
