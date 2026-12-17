// Packed local-space models, each with a near and a simplified drawing.
// Scale normals by the inverse transpose because the player's furniture can
// have different proportions from the original workshop props.
fn imported(r: &mut Yard, id: usize, o: Vec3, size: Vec3, far: bool) {
    type Prop = (Vec<[f32; 9]>, Vec<u16>);
    static MODELS: std::sync::OnceLock<Vec<Prop>> = std::sync::OnceLock::new();
    let models = MODELS.get_or_init(|| {
        let mut src = &crate::artwork::bytes(37)[..];
        let mut v = Vec::new();
        while !src.is_empty() {
            let n = u32::from_le_bytes(src[..4].try_into().unwrap()) as usize;
            let m = u32::from_le_bytes(src[4..8].try_into().unwrap()) as usize;
            let xyz = src[8..8 + n * 36]
                .chunks_exact(36)
                .map(bytemuck::pod_read_unaligned::<[f32; 9]>)
                .collect();
            src = &src[8 + n * 36..];
            let indices = src[..m * 2]
                .chunks_exact(2)
                .map(bytemuck::pod_read_unaligned::<u16>)
                .collect();
            src = &src[m * 2..];
            v.push((xyz, indices));
        }
        v
    });
    let (vertices, idx) = &models[id * 2 + usize::from(far)];
    let first = r.m.vtx.len() as u32;
    for &[x, y, z, a, b, d, u, v, w] in vertices {
        let n = (vec3(a, b, d) / size).normalize_or(Y);
        let p = vec3(x, y, z);
        r.vertex(
            o + p * size,
            n,
            vec3(u, v, w) * 1.17 + Vec3::splat(0.012),
            20.25,
            p,
        );
    }
    r.m.idx.extend(idx.iter().map(|&i| first + i as u32));
}
fn cabinet(r: &mut Yard, w: f32, h: f32, d: f32, col: Vec3) {
    for sign in [-1., 1.] {
        for back in [-1., 1.] {
            let a = vec3(sign * (w - 0.055), 0., back * (d - 0.055));
            r.post(a.x, a.z, -0.10, h, 0.076, WALNUT);
            r.band(a + Y * (h - 0.15), 0.059, 0.053, BRASS);
        }
    }
    for i in 0..5 {
        let a = Y * (h - 0.04) + Z * ((i as f32 - 2.) * d * 0.4);
        r.board(
            a - X * w,
            a + X * w,
            d * 0.39,
            0.081,
            col * (0.84 + i as f32 * 0.052),
        );
    }
}
fn hanging(r: &mut Yard, half: f32, h: f32) {
    for dir in [-1., 1.] {
        r.post(half * dir, 0., -0.16, h, 0.10, WALNUT);
        r.lash(vec3(half * dir, h - 0.08, 0.), 0.067);
        r.board(
            vec3(half * dir, 0., -0.19),
            vec3(half * dir, 0., 0.19),
            0.18,
            0.11,
            OAK,
        );
    }
    r.board(
        vec3(-half - 0.09, h, 0.),
        vec3(half + 0.09, h, 0.),
        0.12,
        0.10,
        OAK,
    );
}
fn specimen(r: &mut Yard, p: Vec3, dye: Vec3, k: usize, known: bool, far: bool) {
    r.band(p, 0.226, 0.061, BRASS);
    r.band(p + Y * 0.038, 0.208, 0.025, NIGHT);
    if !known {
        return;
    }
    if k == 7 {
        r.tube(p + Y * 0.04, p + Y * 0.52, 0.18, 0.13, SHELL, BAKED, 9);
        for i in 0..6 {
            r.band(
                p + Y * (0.10 + i as f32 * 0.075),
                0.18 - i as f32 * 0.009,
                0.016,
                if i % 2 == 0 { BRASS } else { dye },
            );
        }
        return;
    }
    for j in 0..if far { 5 } else { 11 } {
        let a = j as f32 * 2.4;
        let q = p + Y * 0.04 + span(0.037, j, 11);
        let b = vec3(a.cos(), 0., a.sin());
        let mid = q + Y * (0.14 + 0.048 * a.sin()) + b * 0.065;
        let end = mid + b * (0.1 + 0.045 * a.cos()) + Y * (0.14 + 0.055 * (a + 2.).cos());
        r.tube(q, mid, 0.035, 0.026, dye * 0.63, BAKED, 6);
        r.tube(mid, end, 0.027, 0.015, dye * 1.25, BAKED, 6);
        if !far {
            r.tube(mid, mid + Y * 0.11, 0.022, 0.008, dye, BAKED, 5);
            r.orb(end, Vec3::splat(0.021), SHELL, POLISHED)
        }
    }
}
fn interior(r: &mut Yard, k: usize, c: Camera, dye: Vec3, motif: usize, known: bool, far: bool) {
    match k {
        300 => {
            imported(r, 0, O, vec3(1.25, 2.06, 0.7), far);
            r.board(
                vec3(-0.63, 2.07, 0.),
                vec3(0.63, 2.07, 0.),
                0.71,
                0.067,
                dye,
            );
        }
        301 => {
            cabinet(r, 1., 0.39, 0.48, OAK);
            r.orb(Y * 0.44, vec3(1.04, 0.17, 0.51), LINEN, BAKED);
            for u in [-1., 1.] {
                let p = X * u * 0.77 + Y * 0.63;
                r.tube(p - Z * 0.42, p + Z * 0.42, 0.16, 0.16, dye, BAKED, 14);
                r.band(vec3(u * 0.91, 0.43, 0.42), 0.075, 0.06, BRASS);
            }
            for i in 0..7 {
                let p = vec3((i as f32 - 3.) * 0.103, 0.599, 0.);
                r.board(
                    p - Z * 0.52,
                    p + Z * 0.52,
                    0.102,
                    0.023,
                    if i % 3 == 0 { SHELL } else { dye },
                );
            }
        }
        302 => {
            r.tube(O, Y * 0.7, 0.21, 0.115, WALNUT, WOOD_GRAIN, 12);
            for j in 0..4 {
                r.rod(Y * 0.32, span(0.52, j, 4), 0.078, OAK)
            }
            r.tube(Y * 0.69, Y * 0.764, 0.68, 0.7, OAK, WOOD_GRAIN, 32);
            r.rim(Y * 0.76, 0.65, 0.017, BRASS);
            for j in 0..4 {
                let p = Y * 0.773 + span(0.416, j, 4);
                r.band(p, 0.14, 0.022, SHELL);
                r.rim(p + Y * 0.02, 0.115, 0.014, dye)
            }
        }
        303 => imported(r, 10, O, vec3(0.57, 0.97, 0.62), far),
        304 => {
            r.orb(Y * 0.105, vec3(0.48, 0.115, 0.426), dye, BAKED);
            r.rim(Y * 0.157, 0.367, 0.031, CANE);
            r.orb(Y * 0.219, vec3(0.046, 0.013, 0.046), BRASS, POLISHED)
        }
        305 => {
            hanging(r, 0.85, 2.27);
            for i in -7i32..=7 {
                let x = i as f32 * 0.102;
                let mut prev = vec3(x, 2.27, 0.);
                for j in 1..=if far { 3 } else { 11 } {
                    let u = j as f32 / if far { 3. } else { 11. };
                    let q = vec3(
                        x + 0.028 * (c.t + x + u).sin(),
                        2.27 - u * (0.42 + 1.39 * x.abs()),
                        u * 0.078 * (c.t + 3. * x).sin(),
                    );
                    r.tie(prev, q, 0.008, TWINE);
                    r.orb(
                        q,
                        vec3(0.042, 0.064, 0.022),
                        if (i + j) % 3 == 0 { dye } else { SHELL },
                        POLISHED,
                    );
                    prev = q;
                }
            }
        }
        306 => {
            imported(r, 8, Y * 0.012, vec3(1.97, 0.028, 1.60), far);
            for x in [-0.91, 0.91] {
                r.board(
                    vec3(x, 0.042, -0.76),
                    vec3(x, 0.042, 0.76),
                    0.038,
                    0.005,
                    dye,
                )
            }
        }
        307 | 324 => {
            let h = if k == 324 { 2.0 } else { 1.79 };
            hanging(r, 0.91, h);
            let base = h - 1.24;
            for i in 0..12 {
                let q = Y * (base + i as f32 * 0.105);
                r.board(
                    q - X * 0.91,
                    q + X * 0.91,
                    0.054,
                    0.103,
                    if k == 307 {
                        dye * (0.74 + 0.026 * i as f32)
                    } else {
                        WALNUT
                    },
                );
            }
            if k == 324 {
                let p = vec3(0., base + 0.59, 0.033);
                r.sheet(
                    p - X * 0.74 - Y * 0.47,
                    p + X * 0.74 - Y * 0.47,
                    p + X * 0.74 + Y * 0.47,
                    p - X * 0.74 + Y * 0.47,
                    LINEN,
                    BAKED,
                );
                for i in 0..7 {
                    let a = i as f32 * 2.4;
                    let q = p + vec3(0.51 * a.cos(), 0.289 * a.sin(), 0.008);
                    r.orb(
                        q,
                        vec3(0.118, 0.085, 0.013),
                        if i == motif { dye } else { BLUE },
                        BAKED,
                    );
                    r.orb(q + Z * 0.015, Vec3::splat(0.025), BRASS, POLISHED)
                }
            } else {
                for x in -8..=8 {
                    r.tie(
                        vec3(x as f32 * 0.1, base, 0.04),
                        vec3(x as f32 * 0.1, h, 0.04),
                        0.012,
                        CANE,
                    )
                }
            }
        }
        308 | 326 => {
            imported(r, 9, O, vec3(1.63, 0.84, 0.84), far);
            let p = Y * 0.867;
            r.board(p - X * 0.427, p + X * 0.427, 0.54, 0.013, LINEN);
            for i in 0..6 {
                let a = p + Y * 0.009 + Z * (i as f32 * 0.063 - 0.18);
                r.board(
                    a - X * 0.33,
                    a + X * (0.17 + 0.1 * (i as f32).sin()),
                    0.012,
                    0.004,
                    if known { dye } else { NIGHT },
                )
            }
            for x in [-0.46, 0.46] {
                r.tube(
                    vec3(x, 0.89, -0.32),
                    vec3(x, 0.89, 0.32),
                    0.05,
                    0.05,
                    LINEN,
                    BAKED,
                    10,
                )
            }
            r.band(vec3(0.61, 0.925, 0.17), 0.084, 0.133, dye);
            r.tie(
                vec3(0.61, 0.98, 0.17),
                vec3(0.68, 1.194, 0.17),
                0.013,
                SHELL,
            );
        }
        309 => {
            hanging(r, 0.625, 1.68);
            for i in 0..4 {
                let p = Y * (0.28 + i as f32 * 0.36);
                imported(r, 7, p, vec3(1.28, 0.18, 0.43), far);
                for j in -3..=3 {
                    let q = p + vec3(j as f32 * 0.15, 0.239, 0.05);
                    r.tube(
                        q - Z * 0.17,
                        q + Z * 0.17,
                        0.066,
                        0.066,
                        if (j + i) % 5 == 0 { dye } else { LINEN },
                        BAKED,
                        9,
                    )
                }
            }
        }
        310 | 325 | 332 => {
            let h = if k == 332 { 1.21 } else { 0.77 };
            let w = if k == 310 { 0.69 } else { 0.36 };
            cabinet(r, w, h, 0.31, WALNUT);
            for i in 0..4 {
                let a = Y * (h - 0.12 - i as f32 * 0.12);
                r.board(a - X * w, a + X * w, 0.59, 0.117, OAK)
            }
            specimen(r, Y * h, dye, motif, known, far);
            if k == 310 {
                for x in [-0.51, 0.51] {
                    imported(r, 6, Y * h + X * x, vec3(0.31, 0.52, 0.31), far)
                }
            }
        }
        311 => {
            r.post(0., -0.81, -0.12, 2.74, 0.11, WALNUT);
            r.rod(vec3(0., 2.68, -0.81), Y * 2.68, 0.064, OAK);
            r.metal(Y * 2.38, Y * 2.73, 0.044, BRASS);
            r.band(Y * 2.39, 0.18, 0.16, BRASS);
            for i in 0..5 {
                let a = i as f32 * TAU / 5. + 1.28 * c.t;
                let d = vec3(a.cos(), 0., a.sin());
                r.board(Y * 2.4 + d * 0.11, Y * 2.43 + d * 0.82, 0.18, 0.025, dye)
            }
        }
        _ => {}
    }
}

fn garden_house(r: &mut Yard, k: usize, c: Camera, dye: Vec3, far: bool) {
    if k == 334 {
        r.pottery(
            O,
            &[
                (-0.112, 0.39),
                (0.173, 0.45),
                (0.51, 0.78),
                (0.59, 0.82),
                (0.59, 0.72),
                (0.4, 0.59),
            ],
            dye,
        );
        r.band(Y * 0.531, 0.691, 0.018, AQUA);
        r.rim(Y * 0.555, 0.805, 0.021, BRASS);
        for i in 0..6 {
            let p = Y * 0.55 + span(0.416, i, 6);
            r.orb(p, vec3(0.173, 0.018, 0.18), LEAF, BAKED);
            if i % 2 == 0 || far {
                continue;
            }
            for j in 0..9 {
                let d = span(0.129, j, 9);
                r.tube(
                    p + Y * 0.026,
                    p + d + Y * (0.088 + 0.05 * (j % 2) as f32),
                    0.046,
                    0.007,
                    vec3(1., 0.32, 0.52),
                    BAKED,
                    7,
                )
            }
            r.orb(p + Y * 0.089, Vec3::splat(0.031), YOLK, POLISHED);
        }
        return;
    }
    if k == 337 {
        imported(r, 4, O, vec3(1.99, 1.35, 0.99), far);
        return;
    }
    if k == 338 {
        imported(r, 5, O, vec3(2.46, 1.67, 2.46), far);
        for i in 0..7 {
            let d = span(0.43, i, 7);
            let mut a = Y * 1.3;
            for j in 1..=6 {
                let u = j as f32 / 6.;
                let b = Y * (1.3 + 0.31 * u - 1.1 * u * u) + d * (1.68 * u);
                r.metal(a, b, 0.009, AQUA);
                a = b
            }
        }
        return;
    }
    if k == 339 || k == 340 {
        for x in [-1., 1.] {
            for z in [-1., 1.] {
                let p = vec3(1.24 * x, 0., 1.24 * z);
                r.post(p.x, p.z, -0.28, 2.35, 0.137, WALNUT);
                r.tube(p - Y * 0.24, p + Y * 0.28, 0.186, 0.139, ROCK, BAKED, 9);
                for h in [0.34, 1.88, 2.19] {
                    r.band(p + Y * h, 0.109, 0.055, BRASS)
                }
                for d in [X * x, Z * z] {
                    r.rod(p + Y * 1.82, p + Y * 2.33 - d * 0.54, 0.052, OAK)
                }
            }
        }
        for i in 0..4 {
            let d = span(1., i, 4);
            let x = d.cross(Y);
            let p = Y * 2.28 + d * 1.24;
            r.board(p - x * 1.48, p + x * 1.48, 0.13, 0.15, dye);
            for j in 0..9 {
                let h = |u: f32| Y * (2.23 + 0.94 * u + 0.148 * u * u) + d * (1.544 * (1. - u));
                let u = j as f32 / 9.;
                let v = (j + 1) as f32 / 9.;
                let a = h(u);
                let b = h(v);
                let w = 1.544 * (1. - u);
                let t = 1.544 * (1. - v);
                r.sheet(
                    a - x * w,
                    a + x * w,
                    b + x * t,
                    b - x * t,
                    if k == 339 {
                        dye * (0.69 + 0.034 * j as f32)
                    } else {
                        CANE * (0.47 + 0.032 * j as f32)
                    },
                    BAKED,
                );
                r.rod(
                    a - x * w,
                    b - x * t,
                    0.037,
                    if k == 339 { BRASS } else { WOOD },
                );
                r.rod(a - x * w, a + x * w, 0.021, WALNUT);
            }
            if !far {
                for j in -8..=8 {
                    let a = Y * 2.23 + d * 1.51 + x * j as f32 * 0.172;
                    r.tie(
                        a,
                        a - Y * (0.13 + 0.06 * (j as f32 + c.t).sin()),
                        0.025,
                        if j % 2 == 0 { SHELL } else { dye },
                    )
                }
            }
        }
        if k == 339 {
            bronze_bell(r, Y * 2.40, 1.46, 0.07 * c.t.sin());
            for x in [-1., 1.] {
                light(r, vec3(x * 1.211, 1.92, 1.104), 0.151, c, false)
            }
        }
        return;
    }
    let w = if k == 335 { 1.19 } else { 1.6 };
    let l = if k == 335 { 0.725 } else { 1.6 };
    let planks = if k == 335 { 7 } else { 15 };
    for j in 0..planks {
        let p = Z * l * ((j as f32 + 0.5) * 2. / planks as f32 - 1.) - Y * 0.052;
        r.board(
            p - X * w,
            p + X * w,
            l * 1.97 / planks as f32,
            0.104,
            if j == 0 || j == planks - 1 {
                dye
            } else {
                OAK * (0.8 + 0.16 * (j as f32).cos())
            },
        );
    }
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            let p = vec3(x * (w - 0.13), 0., z * (l - 0.13));
            r.post(
                p.x,
                p.z,
                -0.71,
                if k >= 341 { 1.23 } else { 0.03 },
                0.139,
                WALNUT,
            );
            if k >= 341 {
                r.band(p + Y * 1.18, 0.111, 0.082, BRASS);
                r.lash(p + Y * 0.96, 0.089)
            }
            if k == 341 {
                r.post(p.x, p.z, 1.1, 2.53, 0.079, WOOD);
                r.orb(p + Y * 2.55, Vec3::splat(0.093), dye, BAKED)
            }
        }
    }
    if k >= 341 {
        for i in 0..3 {
            let a = [-X, Z, X][i];
            let d = a.cross(Y);
            let p = a * 1.47;
            if k == 341 {
                sag(
                    r,
                    p + Y * 2.44 - d * 1.47,
                    p + Y * 2.44 + d * 1.47,
                    0.32,
                    0.022,
                );
                for j in -5..=5 {
                    let u = j as f32 * 0.174;
                    let q = p + Y * (2.44 - 0.32 * (1. - u * u)) + d * u * 1.47;
                    r.sheet(
                        q - d * 0.106,
                        q + d * 0.106,
                        q + d * 0.018 - Y * 0.28 + a * 0.05,
                        q - d * 0.018 - Y * 0.28 + a * 0.05,
                        if j % 2 == 0 { dye } else { LINEN },
                        BAKED,
                    )
                }
            } else {
                for h in [0.37, 1.01] {
                    r.board(
                        p + Y * h - d * 1.47,
                        p + Y * h + d * 1.47,
                        0.091,
                        0.094,
                        WOOD,
                    )
                }
                for j in -4..=4 {
                    let q = p + d * j as f32 * 0.317;
                    r.rod(q + Y * 0.37, q + Y * 1.01, 0.022, dye)
                }
            }
        }
        if k == 343 {
            imported(r, 3, vec3(-1.14, 0., 1.12), vec3(0.54, 1.85, 0.54), far);
            light(r, vec3(-1.13, 1.47, 1.1), 0.149, c, false);
        }
    }
}
fn collection(r: &mut Yard, s: Site, c: Camera) {
    let (dye, motif, known) = crate::island::settlement::style(s);
    let d2 = s.p.distance_squared(c.eye);
    let far = d2 > 16. * 16.;
    let k = s.k;
    if matches!(k, 327 | 328) {
        r.p.y += voyage::level(s.p, c);
    }
    match k {
        312..=323 => identity(r, k, c, dye, motif),
        327 | 328 => {
            r.tube(-Y * 0.16, Y * 0.27, 0.4, 0.32, dye, BAKED, 16);
            r.band(Y * 0.18, 0.36, 0.079, SHELL);
            r.post(0., 0., 0., 1.22, 0.085, WOOD);
            if k == 327 {
                r.post(0., 0., 1., 1.88, 0.064, WALNUT);
                light(r, Y * 1.93, 0.17, c, false)
            } else {
                for i in 0..8 {
                    r.rim(Y * (0.31 + i as f32 * 0.041), 0.193, 0.036, TWINE)
                }
                r.tie(X * 0.18 + Y * 0.52, X * 0.44 - Y * 3.5, 0.036, TWINE)
            }
        }
        329 => {
            for z in [-0.26, 0.26] {
                r.board(vec3(-0.6, 0.15, z), vec3(0.6, 0.15, z), 0.12, 0.27, WALNUT)
            }
            for x in [-0.37, 0., 0.37] {
                let p = X * x + Y * 0.34;
                r.orb(p, vec3(0.19, 0.25, 0.29), ROCK, BAKED);
                sag(r, p - Z * 0.33, p + Z * 0.33, -0.26, 0.028)
            }
        }
        330 => {
            cabinet(r, 0.625, 0.46, 0.35, WALNUT);
            r.pottery(
                Y * 0.46,
                &[(0., 0.277), (0.325, 0.344), (0.32, 0.311), (0.12, 0.268)],
                dye,
            );
            r.band(Y * 0.735, 0.29, 0.015, AQUA);
            imported(r, 6, vec3(-0.47, 0.46, 0.), vec3(0.32, 0.41, 0.32), far)
        }
        331 => {
            imported(r, 0, O, vec3(1.39, 2.17, 0.78), far);
            r.band(vec3(0., 2.167, 0.), 0.32, 0.067, BRASS)
        }
        333 => imported(r, 2, O, vec3(1.31, 0.91, 0.91), far),
        334..=343 => garden_house(r, k, c, dye, far),
        _ => interior(r, k, c, dye, motif, known, far),
    }
}
include!("identity.rs");
