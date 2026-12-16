//! One sanctuary. The failure starts under the left end of the architrave.
//! Roof fragments, column drums, stones and the outer court follow that fall.
use super::*;

fn place(x: f32, y: f32, z: f32) -> Mat4 {
    Mat4::from_translation(Vec3::new(x, y, z))
}

// An eroded course of stone with eight chamfered corners and a chipped arris.
// Cut every face in the same local coordinate system so adjacent edges meet.
fn course(mb: &mut Mb, xf: Mat4, p: Vec3, half: Vec3, tint: [f32; 3]) {
    let center = xf.transform_point3(p);
    let bevel = (0.26 * half.min_element()).min(0.124);
    let b = half - Vec3::splat(bevel);
    let start = mb.verts.len() as u32;
    let around = [
        (1., 0., -1.),
        (1., 0., 1.),
        (1., 1., 0.),
        (-1., 1., 0.),
        (-1., 0., 1.),
        (-1., 0., -1.),
        (-1., -1., 0.),
        (1., -1., 0.),
    ];
    let rows = [
        (-1., 0.06),
        (-0.91, 0.69),
        (0., 1.),
        (0.91, 0.69),
        (1., 0.06),
    ];
    let top = [-1., -1., 0., 1., 1.];
    for (j, (d, r)) in rows.into_iter().enumerate() {
        for (i, (sx, z_edge, z_face)) in around.into_iter().enumerate() {
            let k = j * 8 + i;
            let nz = if z_edge == 0. { 0. } else { z_edge };
            let nx = if z_edge == 0. { sx } else { 0. };
            let q = Vec3::new(sx * b.x, top[j] * b.y, (z_edge + z_face) * b.z);
            let wear = fbm3((center + q) * 3., 2, 716);
            let profile = Vec3::new(nx * r, d, nz * r).normalize();
            let radius = bevel * (1.03 - 0.77 * smoothstep(0.46, 0.97, wear));
            let local = q + profile * radius;
            let dir = if j == 2 {
                // Thin courses have long vertical faces. Keep their edges flat.
                Vec3::new(nx, 0., nz)
            } else {
                profile
            };
            let world = xf.transform_point3(p + local);
            let mottle = fbm3(world * 3., 3, 415);
            let shade = 0.56 + 0.18 * top[j] + 0.44 * mottle;
            let dye = mix3(tint, hex(0x4c6345), 0.6 * smoothstep(0.51, 0.75, mottle));
            mb.v(
                world,
                xf.transform_vector3(dir).normalize(),
                mul3(dye, shade),
                STONE,
                [0.; 4],
            );
            if j > 0 {
                let a = start + k as u32;
                let b = start + (j * 8 + (i + 1) % 8) as u32;
                mb.quad(a - 8, a, b, b - 8);
            }
        }
    }
    for (row, up) in [(0, false), (4, true)] {
        let base = start + row * 8;
        let k = mb.v(
            xf.transform_point3(p + Vec3::Y * half.y * if up { 1. } else { -1. }),
            xf.transform_vector3(Vec3::Y * if up { 1. } else { -1. })
                .normalize(),
            mul3(tint, if up { 0.96 } else { 0.35 }),
            STONE,
            [0.; 4],
        );
        for j in 0..8 {
            let a = base + j;
            let b = base + (j + 1) % 8;
            if up {
                mb.tri(k, b, a);
            } else {
                mb.tri(k, a, b);
            }
        }
    }
}

fn column(mb: &mut Mb, xf: Mat4, h: f32, r: f32, broken: bool) {
    let base = hex(0x968771);
    let chalk = hex(0xe3cfa5);
    let foot = Vec3::new(1.58 * r, 0.28 * r, 1.58 * r);
    let phase = xf.w_axis.x * 3.7 + xf.w_axis.z * 2.2;
    course(mb, xf, Vec3::Y * foot.y, foot, base);
    let mut rings = vec![
        (0.53, 1.42),
        (0.66, 1.49),
        (0.85, 1.47),
        (0.99, 1.27),
        (1.04, 1.16),
        (1.23, 1.09),
        (1.30, 1.16),
        (1.43, 1.09),
        (1.57, 1.0),
    ];
    let height = h / r;
    let shaft = if broken { height } else { height - 1.083 };
    let drums = ((shaft - 1.57) / 2.41).ceil().max(1.) as usize;
    for i in 1..=drums {
        let f = i as f32 / drums as f32;
        let y = lerp(1.57, shaft, f);
        let rad = 1. - 0.12 * f + 0.058 * (PI * f).sin();
        if i < drums {
            rings.extend([(y - 0.081, rad), (y - 0.011, rad - 0.039), (y + 0.052, rad)]);
        } else {
            rings.push((y, rad));
        }
    }
    if !broken {
        rings.extend([
            (height - 1.026, 0.946),
            (height - 0.96, 0.95),
            (height - 0.896, 0.891),
            (height - 0.727, 0.93),
            (height - 0.679, 1.07),
            (height - 0.341, 1.36),
            (height - 0.22, 1.43),
            (height - 0.132, 1.43),
        ]);
    }
    let n = 64usize;
    let start = mb.verts.len() as u32;
    for (j, &(y, rad)) in rings.iter().enumerate() {
        let active = smoothstep(1.39, 1.63, y) * smoothstep(shaft + 0.097, shaft, y);
        let last = broken && j == rings.len() - 1;
        let (py, pr) = rings[j.saturating_sub(1)];
        let (ny, nr) = rings[(j + 1).min(rings.len() - 1)];
        let slope = (pr - nr) / (ny - py).max(0.012);
        let drift = 0.016 * (phase + j as f32 * 0.47).sin();
        let dark = if j >= 9 && (j - 9) % 3 == 1 && y < shaft {
            0.62
        } else {
            1.
        };
        for k in 0..n {
            let a = TAU * k as f32 / n as f32;
            let d = Vec3::new(a.sin(), 0., a.cos());
            let flute = 0.5 - 0.5 * (16. * a).cos();
            let t = xf.transform_point3(r * (rad * d + y * Vec3::Y));
            let weather = fbm3(t * 3., 3, 593);
            let loss = smoothstep(0.59, 0.86, weather);
            let radius = rad - 0.057 * flute * active - 0.13 * loss;
            let split = if last {
                0.64 * (a + phase).cos() + 0.21 * (3. * a + phase).sin() + 0.93 * (weather - 0.5)
            } else {
                0.
            };
            let p = xf.transform_point3(r * (d * radius + Vec3::X * drift + Vec3::Y * (y + split)));
            let normal = d + Vec3::Y * slope + 0.49 * active * (16. * a).sin() * Vec3::Y.cross(d);
            let tint = mix3(chalk, hex(0x438576), loss * 0.96);
            let tint = mul3(tint, (0.73 + 0.21 * weather - 0.25 * flute * active) * dark);
            mb.v(
                p,
                xf.transform_vector3(normal).normalize(),
                tint,
                STONE,
                [0.; 4],
            );
            if j != 0 {
                let u = start + ((j - 1) * n + k) as u32;
                let b = start + ((j - 1) * n + (k + 1) % n) as u32;
                mb.quad(u, b, b + n as u32, u + n as u32);
            }
        }
    }
    if broken {
        // Use a second rim at the fracture so the raw stone face has a crisp edge.
        let top = start + ((rings.len() - 1) * n) as u32;
        let center = xf.transform_point3(Vec3::Y * (h - r * 0.24));
        for i in 0..n as u32 {
            let p = Vec3::from(mb.verts[(top + i) as usize].pos);
            let q = Vec3::from(mb.verts[(top + (i + 1) % n as u32) as usize].pos);
            let axis = xf.transform_vector3(Vec3::Y).normalize();
            let normal = (p - center)
                .cross(q - center)
                .try_normalize()
                .unwrap_or(axis);
            let k = mb.verts.len() as u32;
            for point in [center, p, q] {
                mb.v(point, normal, base, STONE, [0.; 4]);
            }
            mb.tri(k, k + 1, k + 2);
        }
    } else {
        course(mb, xf, Vec3::Y * (h + 0.116 * r), foot, chalk);
    }
}
fn temple(mb: &mut Mb, xf: Mat4) {
    let sandstone = hex(0xcbb58f);
    let light = hex(0xf4e2b3);
    let umber = hex(0x8f7154);
    let v = Vec3::new;
    // Continuous support below the sand. After the failure the left side
    // of the staircase is interrupted by a fan of fallen lintels.
    course(mb, xf, v(0., -0.85, 0.), v(7.45, 1.14, 3.28), umber);
    for i in 0..3 {
        let t = i as f32;
        for j in -4..=4 {
            let f = j as f32;
            let width = 1.72 - 0.077 * t;
            course(
                mb,
                xf,
                v(f * width, 0.32 + t * 0.266, 0.),
                v(0.499 * width, 0.131, 3.4 - t * 0.314),
                sandstone,
            );
        }
    }
    for (j, h) in [1.37, 2.85, 1.26, 5.46, 5.46, 5.46, 5.46]
        .into_iter()
        .enumerate()
    {
        let x = 2.04 * (j as f32 - 3.);
        let tilt = if j == 1 { 0.159 } else { 0. };
        column(
            mb,
            xf * place(x, 0.962, 1.95) * Mat4::from_rotation_z(tilt),
            h,
            0.443,
            j < 3,
        );
    }
    for (x, h) in [
        (-6.12, 2.04),
        (-2.04, 4.17),
        (0., 5.46),
        (4.08, 5.46),
        (6.12, 5.46),
    ] {
        column(mb, xf * place(x, 0.962, -1.93), h, 0.423, x < 0.);
    }
    // Back wall broken open to leave a clear bay through the portico.
    for i in 0..7 {
        for j in 0..if i < 2 {
            3
        } else if i < 5 {
            2
        } else {
            1
        } {
            course(
                mb,
                xf,
                v(5.42 - j as f32 * 1.65, 1.37 + 0.778 * i as f32, -1.08),
                v(0.818, 0.386, 0.345),
                mul3(umber, 0.64 + 0.104 * (i as f32 * 1.93).sin()),
            );
        }
    }
    for i in 0..4 {
        let x = i as f32 * 1.94;
        course(mb, xf, v(x, 6.701, 0.), v(0.966, 0.16, 2.63), sandstone);
        course(mb, xf, v(x, 6.966, 0.), v(0.971, 0.115, 2.81), light);
        course(mb, xf, v(x, 7.205, 0.), v(0.99, 0.152, 2.71), umber);
        course(mb, xf, v(x, 7.421, 0.), v(1.04, 0.093, 2.89), light);
    }
    for i in -1..=12 {
        course(
            mb,
            xf,
            v(i as f32 * 0.517, 7.21, 2.739),
            v(0.103, 0.137, 0.081),
            sandstone,
        );
    }
    // Truncated triangular tympanum. The actual roof ends at its split.
    for j in 0..5 {
        let x1 = [-0.846, -0.331, -0.662, -0.416, -0.067][j];
        let x2 = 6.83 - (j as f32 + 0.56) * 1.412;
        let w = (x2 - x1) * 0.5;
        for z in [-2.19, 2.19] {
            course(
                mb,
                xf,
                v(x1 + w, 7.64 + 0.351 * j as f32, z),
                v(w, 0.174, 0.33),
                sandstone,
            );
        }
    }
    let slope = xf * place(3.46, 8.436, 0.) * Mat4::from_rotation_z(-0.257);
    for i in 0..8 {
        let x = (i as f32 - 3.5) * 0.9;
        course(mb, slope, v(x, 0., 0.), v(0.456, 0.146, 2.82), light);
        course(mb, slope, v(x, 0.184, 0.), v(0.055, 0.085, 2.88), umber);
    }
    // Traces of an earlier shell cult survive on the carved pediment.
    let face = xf * place(1.048, 8.132, 2.492) * Mat4::from_rotation_x(PI * 0.5);
    lathe(
        mb,
        &[
            (0.54, 0.),
            (0.5, 0.132),
            (0.41, 0.155),
            (0.365, 0.1),
            (0.002, 0.192),
        ],
        face,
        &|u, a| mul3(hex(0xd89e52), 0.74 + 0.23 * (a * 14.).cos() * (1. - u)),
        STONE,
    );

    // Wedge-shaped reliefs framing the medallion.
    for i in 0..11 {
        let a = -1.19 + 0.207 * i as f32;
        let ray = xf * place(1.048, 8.132, 2.533) * Mat4::from_rotation_z(a);
        let len = if i % 2 == 0 { 0.152 } else { 0.088 };
        course(
            mb,
            ray,
            Vec3::Y * (0.59 + len * 0.73),
            v(0.055, len, 0.091),
            hex(0xe0c38b),
        );
    }
    // Frosted, broken cornice. Hanging growth breaks up the crisp line
    // without hiding the open bay between the ship and surviving columns.
    for (x, y, z, scale) in [
        (-0.693, 7.507, 2.77, 0.79),
        (0.29, 7.47, 2.85, 0.34),
        (4.39, 7.499, 2.86, 0.69),
        (5.52, 7.511, 2.86, 0.41),
        (6.708, 7.465, 2.853, 0.62),
        (-6.12, 2.371, 2.019, 0.44),
        (-2.055, 2.27, 2.04, 0.57),
    ] {
        for j in 0..8 {
            let a = j as f32 * 2.41 + x;
            let start = xf.transform_point3(v(x + 0.212 * a.cos(), y, z - 0.23));
            let tip = xf.transform_point3(v(
                x + (0.23 + scale * 0.24) * a.cos(),
                y + scale * (0.615 + 0.385 * a.sin()),
                z + 0.42,
            ));
            let end = tip - Vec3::Y * scale * (1.14 + 1.037 * (2. * a).sin());
            let skirt = [
                start,
                start.lerp(tip, 0.58),
                tip,
                tip.lerp(end, 0.51) + Vec3::Z * 0.206,
                end + Vec3::Z * 0.218,
            ];
            tube(
                mb,
                &skirt,
                &[0.052, 0.081, 0.071, 0.031, 0.007],
                6,
                &|t| mix3(hex(0x294e42), hex(0x719849), t),
                CORAL,
                &|t| [0.171 * t * t, 0.21 * a, 0.71, 0.],
                true,
            );
        }
    }
    for j in 0..5 {
        let f = j as f32;
        let fallen = xf
            * place(-3.13 - 0.37 * f, 1.168 + 0.216 * f, 2.47 + f * 0.38)
            * Mat4::from_rotation_z(-0.116 + 0.079 * f)
            * Mat4::from_rotation_y(-0.495 + 0.241 * f);
        course(mb, fallen, Vec3::ZERO, v(2.12, 0.195, 0.74), sandstone);
    }
}

pub(super) fn city(mb: &mut Mb, rng: &mut Rng) {
    let v = Vec3::new;
    let tone = hex(0xbaa77d);
    let xf =
        place(4.44, -4.78, -18.7) * Mat4::from_rotation_y(-0.286) * Mat4::from_rotation_z(-0.054);
    temple(mb, xf);
    // The foundation on the far left is nearly buried. Nothing is still
    // standing there, preserving an unobstructed view of the ship.
    for i in 0..8 {
        let x = -17.2 + i as f32 * 1.62;
        let z = -31.08 - 0.223 * x;
        course(
            mb,
            place(x, floor_height(x, z) - 0.06, z) * Mat4::from_rotation_y(0.224),
            Vec3::ZERO,
            v(0.79, 0.23, 0.51),
            tone,
        );
    }
    for (x, z, h, r, angle) in [
        (-12.43, -12.03, 7.96, 0.68, 0.114),
        (-10.61, -12.96, 2.39, 0.63, -0.132),
        (-6.56, -12.6, 1.57, 0.59, -0.13),
        (11.8, -11.42, 6.84, 0.74, -0.21),
        (9.44, -10.53, 2.38, 0.715, 0.093),
        (13.59, -13., 4.72, 0.53, 0.04),
    ] {
        let xf = place(x, floor_height(x, z) - 0.18, z) * Mat4::from_rotation_z(angle);
        column(mb, xf, h, r, true);
    }
    // Fallen fluted drums point away from the break. The near one crosses
    // the apron diagonally so its fractured end faces the camera.
    for (x, z, h, r, yaw) in [
        (2.16, -11.47, 4.41, 0.543, -0.682),
        (7.56, -9.57, 2.98, 0.677, -2.19),
        (-9.8, -8.55, 2.34, 0.52, 0.19),
        (-4.4, -15.89, 3.47, 0.468, 0.53),
    ] {
        let xf = place(x, floor_height(x, z) + r * 0.53, z)
            * Mat4::from_rotation_y(yaw)
            * Mat4::from_rotation_x(1.61);
        column(mb, xf, h, r, true);
    }
    for j in 0..34 {
        let f = j as f32;
        let x = -4.74 + 3.41 * (f * 2.14).sin() + rng.sym();
        let z = rng.range(-16., -9.2);
        let xf = place(x, floor_height(x, z) + 0.027, z)
            * Mat4::from_rotation_y(-0.53 + rng.sym() * 0.74)
            * Mat4::from_rotation_z(rng.sym() * 0.25);
        course(
            mb,
            xf,
            Vec3::ZERO,
            v(rng.range(0.31, 1.21), rng.range(0.14, 0.31), 0.42),
            tone,
        );
    }
    // Sand fills the low gaps in the apron, with small fans rooted
    // in the protected joints between cracked courses.
    for i in 0..4 {
        for j in 0..6 {
            if rng.f32() < 0.28 {
                continue;
            }
            let x = -1.73 + j as f32 * 1.19 - i as f32 * 0.71;
            let z = -4.25 - i as f32 * 0.93;
            let y = floor_height(x, z) - 0.128 + rng.sym() * 0.084;
            let xf = place(x, y, z)
                * Mat4::from_rotation_y(0.13 + rng.sym() * 0.19)
                * Mat4::from_rotation_z(0.076 * rng.sym());
            course(mb, xf, Vec3::ZERO, v(0.568, 0.18, 0.418), tone);
            if rng.f32() < 0.36 {
                let root = xf.transform_point3(v(0.52, 0.093, 0.));
                for k in -3..=3 {
                    let dir = v(
                        k as f32 * 0.065,
                        0.347 + rng.sym() * 0.097,
                        rng.sym() * 0.079,
                    );
                    let tip = root + dir;
                    tube(
                        mb,
                        &[root, root + dir * 0.41, tip + v(-0.045, 0.105, 0.03)],
                        &[0.022, 0.033, 0.004],
                        6,
                        &|u| mix3(hex(0x255549), hex(0xadcb97), u),
                        CORAL,
                        &|u| [0.19 * u * u, x + k as f32 * 0.076, 1., 0.],
                        true,
                    );
                }
            }
        }
    }
}
