//! The Marble Court. Architecture and scan are assembled directly in world space.
//! Keep all geometry static, including the raised compass rose and its boss.
use super::*;
use glam::vec3 as v;
const STONE: f32 = 10.;
const BRONZE: f32 = 20.;
const CAST: &[u8; 28_167_516] = include_bytes!("../../../assets/cast.bin");
const VERTS: usize = 541_681;
const TRIS: usize = 1_083_370;
const IVORY: u32 = 0xe6d6b5;
const ASH: u32 = 0xb2a382;

pub(super) fn david(m: &mut Mb) {
    let mut data = CAST
        .chunks_exact(4)
        .map(|w| u32::from_le_bytes(w.try_into().unwrap()));
    assert_eq!(
        (data.next(), data.next()),
        (Some(VERTS as u32), Some(TRIS as u32))
    );
    let rot =
        Quat::from_rotation_z(-0.106) * Quat::from_rotation_y(1.45) * Quat::from_rotation_x(-0.042);
    let foot = v(-3.22, court_height(-3., -55.) - 0.72, -55.);
    let start = m.verts.len() as u32;
    m.verts.reserve(VERTS);
    m.idx.reserve(TRIS * 3);
    let chalk = hex(0xfff6e3);
    let shell = hex(0xd7cab7);
    let crust = hex(0x316954);
    for _ in 0..VERTS {
        let mut f = || f32::from_bits(data.next().unwrap());
        let p = rot * v(f(), f(), f()) * 0.0305;
        let n = rot * v(f(), f(), f()).try_normalize().unwrap_or(Vec3::Y);
        let cavity = f().clamp(0., 1.);
        let cloud = fbm3(p * 1.45, 3, 877) - 0.5;
        let grain = fbm3(p * 15., 2, 133) - 0.5;
        let vein = ((p.y * 2.7 + p.x * 1.37 + p.z * 0.75 + 1.12 * cloud + 0.045 * grain) * PI)
            .sin()
            .abs();
        let fade = smoothstep(2.25, 0.72, p.y);
        let moss = (0.92 * fade + 0.18 * cavity)
            * smoothstep(-0.22, 0.23, cloud + 0.36 * grain + 0.16 * fade);
        let albedo = mix3(shell, chalk, saturate(0.72 + 0.45 * cloud + 0.15 * grain));
        let ao =
            (1. - cavity * 0.76) * (1. - 0.19 * smoothstep(0.103, 0., vein)) * (1. - 0.34 * fade);
        m.v(
            foot + p,
            n,
            mul3(mix3(albedo, crust, moss), ao),
            STONE,
            [0., 0., 7., 0.],
        );
    }
    for _ in 0..TRIS {
        m.tri(
            start + data.next().unwrap(),
            start + data.next().unwrap(),
            start + data.next().unwrap(),
        );
    }
}

// Six matching grids around a rounded limestone block. The distance to
// the inner box controls the transition from broad intact faces to spalls.
pub(super) fn block(m: &mut Mb, p: Vec3, r: Vec3, q: Quat, color: u32) {
    let edge = (r.min_element() * 0.38).min(0.081);
    let core = r - Vec3::splat(edge);
    let small = r.max_element() < 0.30;
    let side = if small { 4 } else { 7 };
    let c = hex(color);
    let sample = |i: u32| {
        if small {
            [-1., -0.72, 0.72, 1.][i as usize]
        } else {
            [-1., -0.92, -0.56, 0., 0.56, 0.92, 1.][i as usize]
        }
    };
    for (n, a, b) in [
        (Vec3::Z, Vec3::X, Vec3::Y),
        (Vec3::Y, Vec3::Z, Vec3::X),
        (Vec3::X, Vec3::Y, Vec3::Z),
    ] {
        for sign in [-1., 1.] {
            let k = m.verts.len() as u32;
            for j in 0..side {
                for i in 0..side {
                    let x = (sign * (n + a * sample(i)) + b * sample(j)) * r;
                    let closest = x.clamp(-core, core);
                    let dir = (x - closest).normalize();
                    let world = p + q * x;
                    let defect = fbm3(world * 4.5, 2, 1191);
                    let chip = 0.34 * (defect - 0.5) + 0.83 * smoothstep(0.64, 0.88, defect);
                    let tone = 0.79 + defect * 0.37 - 0.28 * chip + 0.08 * (q * dir).y;
                    m.v(
                        p + q * (closest + dir * edge * (1. - chip)),
                        q * dir,
                        mul3(c, tone),
                        STONE,
                        [0.; 4],
                    );
                    if i > 0 && j > 0 {
                        let u = k + j * side + i;
                        m.quad(u - side - 1, u - side, u, u - 1);
                    }
                }
            }
        }
    }
}

// Masonry cut from separate drums. Each ring carries sixteen flutes,
// abrasion on the arrises, and a chiseled rather than planar break.
pub(super) fn drum(m: &mut Mb, p: Vec3, q: Quat, r: f32, h: f32, breakage: f32, flutes: bool) {
    let steps: u32 = if flutes { 96 } else { 48 };
    let k = m.verts.len() as u32;
    let c = hex(IVORY);
    let shade = hex(0x897858);
    let seed = p.x * 3.21 + p.z * 4.37;
    let bevel = (0.064 / h).min(0.23);
    let rows: [(f32, f32, f32); 10] = [
        (0., 0.001, -1.),
        (0., 0.88, -1.),
        (bevel, 1., 0.),
        (0.27, 1., 0.),
        (0.55, 1., 0.),
        (0.77, 1., 0.),
        (1. - bevel, 1., 0.),
        (1., 0.91, 0.84),
        (1., 0.55, 1.),
        (1., 0.001, 1.),
    ];
    for (j, &(t, rho, up)) in rows.iter().enumerate() {
        for i in 0..steps {
            let a = TAU * i as f32 / steps as f32;
            let axis = v(a.sin(), 0., a.cos());
            let tangent = v(a.cos(), 0., -a.sin());
            let flute = if flutes && j > 1 && j < 7 { 0.044 } else { 0. };
            let nick = hash2(i as i32, j as i32, seed.to_bits());
            let scar = breakage
                * t
                * t
                * rho
                * (0.56 * (a + seed).cos()
                    + 0.25 * (3. * a + seed).sin()
                    + 0.065 * (17. * a).cos()
                    + 0.11 * nick);
            let rad = r
                * rho
                * (1. - flute * (1. + (16. * a).cos())
                    + 0.009 * nick
                    + 0.007 * (a * 5. + seed).sin());
            let norm = (axis - tangent * (16. * a).sin() * flute * 16.)
                .lerp(Vec3::Y * up, up.abs())
                .normalize();
            let age = if j == 1 || j == 7 { 0.38 } else { 0.13 };
            let col = mix3(c, shade, age + 0.28 * nick + flute * 3. * (16. * a).cos());
            m.v(
                p + q * (axis * rad + Vec3::Y * (t * h + scar)),
                q * norm,
                col,
                STONE,
                [0.; 4],
            );
            if j > 0 {
                let u = k + (j as u32 - 1) * steps;
                let b = u + (i + 1) % steps;
                m.quad(u + i, b, b + steps, u + i + steps);
            }
        }
    }
}

fn column(m: &mut Mb, base: Vec3, drums: usize, cap: bool, tilt: f32) {
    let q = Quat::from_rotation_z(tilt);
    let at = |height: f32| base + q * (Vec3::Y * height);
    block(m, at(0.19), v(0.94, 0.24, 0.94), q, ASH);
    for (y, r, h) in [
        (0.39, 0.86, 0.14),
        (0.53, 0.76, 0.145),
        (0.66, 0.702, 0.105),
    ] {
        drum(m, at(y), q, r, h, 0., false);
    }
    for j in 0..drums {
        let w = j as f32 / 6.;
        let r = 0.632 + 0.039 * (w * PI).sin() - 0.074 * w;
        drum(
            m,
            at(0.74 + j as f32 * 1.046),
            q,
            r,
            1.062,
            if !cap && j == drums - 1 { 0.43 } else { 0. },
            true,
        );
    }
    if cap {
        let y = 0.74 + drums as f32 * 1.046;
        for (dy, r, h) in [
            (0., 0.605, 0.11),
            (0.107, 0.646, 0.09),
            (0.19, 0.71, 0.13),
            (0.304, 0.811, 0.14),
        ] {
            drum(m, at(y + dy), q, r, h, 0., false);
        }
        block(m, at(y + 0.555), v(0.865, 0.145, 0.865), q, IVORY);
    }
}

fn passage(m: &mut Mb) {
    // Radial voussoirs, an oversize keystone and two eroded impost courses.
    let spring = -0.68;
    for side in [-1., 1.] {
        let x = -11. + side * 2.72;
        let foot = court_height(x, -61.).min(-4.9) - 0.54;
        for j in 0..6 {
            let h = (spring - foot) / 6.;
            let c = v(x, foot + (j as f32 + 0.5) * h, -61.);
            let extend = if j == 0 {
                0.17
            } else if j == 5 {
                0.085
            } else {
                0.
            };
            block(
                m,
                c,
                v(0.52 + extend, h * 0.51, 0.81 + extend),
                Quat::from_rotation_y(0.022 * (j as f32 * 5.).sin()),
                IVORY,
            );
        }
        block(
            m,
            v(x, spring - 0.11, -61.),
            v(0.71, 0.136, 0.992),
            Quat::IDENTITY,
            ASH,
        );
    }
    let half = PI / 34.;
    for i in 0..17 {
        let theta = (i as f32 * 2. + 1.) * half;
        let key = i == 8;
        let q = Quat::from_rotation_z(theta - PI * 0.5);
        let radius = if key { 0.56 } else { 0.46 };
        let center = v(-11., spring, -61.) + q * Vec3::Y * 2.66;
        let start = m.verts.len();
        block(
            m,
            center,
            v(2.66 * half.tan(), radius, if key { 0.986 } else { 0.80 }),
            q,
            if key { 0xf2d9ac } else { IVORY },
        );
        // Taper toward the intrados so the individual stones meet.
        for vertex in &mut m.verts[start..] {
            let mut local = q.inverse() * (Vec3::from(vertex.pos) - center);
            local.x *= 1. + local.y / 2.66;
            vertex.pos = (center + q * local).to_array();
        }
        for sign in [-1., 1.] {
            block(
                m,
                center + q * v(0., 0.342, sign * 0.82),
                v(0.27, 0.079, 0.082),
                q,
                ASH,
            );
        }
    }
    let foot = v(-15.6, court_height(-13.6, -57.2) + 0.30, -57.2);
    for i in 0..3 {
        drum(
            m,
            foot + Vec3::X * (1.25 * i as f32),
            Quat::from_rotation_z(-PI * 0.5),
            0.56,
            1.26,
            if i == 2 { 0.245 } else { 0. },
            true,
        );
    }
}

fn portico(m: &mut Mb) {
    let y = (-6..=0)
        .map(|x| court_height(x as f32, -64.))
        .fold(-10., f32::max)
        + 0.56;
    for i in 0..4 {
        let x = -4.5 + 4. * i as f32;
        let base = if i < 2 {
            y
        } else {
            court_height(x, -64.) + 0.32
        };
        // Continue the footing through the lowest trough in the downhill
        // face. From galley level the bed drops away below the final tread.
        block(
            m,
            v(x, base - 1.203, -64.),
            v(1.625, 0.48, 1.773),
            Quat::from_rotation_y(0.054),
            0x8e826c,
        );
        for k in 0..3 {
            let h = k as f32;
            let pos = v(x, base - 0.124 - h * 0.29, -64.);
            block(
                m,
                pos,
                v(1.24 + 0.21 * h, 0.168, 1.12 + 0.34 * h),
                Quat::from_rotation_y(0.027 * h),
                ASH,
            );
        }
        column(
            m,
            v(x, base, -64.),
            [5, 5, 1, 3][i],
            i < 2,
            [0.014, -0.011, 0.096, -0.185][i],
        );
    }
    let top = y + 6.62;
    for (dy, half, extent, c) in [
        (0.21, 0.24, 2.99, ASH),
        (0.54, 0.12, 3.08, IVORY),
        (0.85, 0.21, 2.84, ASH),
        (1.105, 0.08, 3.08, IVORY),
        (1.235, 0.055, 3.15, IVORY),
    ] {
        block(
            m,
            v(-2.5, top + dy, -64.),
            v(extent, half, 0.602 + 0.36 * (extent - 2.8)),
            Quat::IDENTITY,
            c,
        );
    }
    for i in 0..13 {
        if i == 1 || i == 11 {
            continue;
        }
        for side in [-1., 1.] {
            let p = v(-5.15 + 0.44 * i as f32, top + 0.85, -64. + side * 0.64);
            for j in -1..=1 {
                block(
                    m,
                    p + Vec3::X * (j as f32 * 0.075),
                    v(0.032, 0.205, 0.053),
                    Quat::IDENTITY,
                    IVORY,
                );
            }
        }
    }
    for (x, z, turn, n) in [
        (6.6, -60., 1.95, 4),
        (-8., -50., -1.28, 2),
        (10., -58., 0.61, 3),
        (-7., -67., 1.45, 3),
    ] {
        let q = Quat::from_rotation_y(turn) * Quat::from_rotation_z(-PI / 2.);
        for i in 0..n {
            let a = v(x, 0., z) + q * Vec3::Y * (i as f32 * 1.155);
            let p = v(a.x, court_height(a.x, a.z) + 0.312, a.z);
            drum(
                m,
                p,
                q,
                0.55,
                1.19,
                if i == n - 1 { 0.21 } else { 0. },
                true,
            );
        }
    }
}
fn survey(mb: &mut Mb) {
    let mut plate = landmarks::Model { mb, mat: BRONZE };
    let q = Quat::from_rotation_x(0.192) * Quat::from_rotation_z(-0.077);
    let center = v(6., court_height(6., -44.) - 0.022, -44.);
    let polar = |theta: f32, r: f32, y: f32| center + q * v(theta.cos() * r, y, theta.sin() * r);
    let brass = 0xd7a554;
    let dark = 0x345954;
    for (r, y, h, c) in [
        (1.53, -0.49, 0.49, dark),
        (1.43, 0., 0.102, 0x977240),
        (1.34, 0.094, 0.051, dark),
        (1.08, 0.144, 0.041, 0x52675c),
    ] {
        let start = plate.mb.verts.len();
        drum(plate.mb, center + q * Vec3::Y * y, q, r, h, 0., false);
        for a in &mut plate.mb.verts[start..] {
            a.col[..3].copy_from_slice(&hex(c));
            a.col[3] = BRONZE;
        }
    }
    for (r, h, w) in [
        (1.46, 0.08, 0.041),
        (1.31, 0.15, 0.031),
        (1.067, 0.175, 0.029),
        (0.49, 0.188, 0.018),
        (0.25, 0.21, 0.036),
    ] {
        plate.curve(104, |t| polar(t * TAU, r, h), w, brass);
    }
    for i in 0..96 {
        let theta = i as f32 * TAU / 96.;
        let major = i % 4 == 0;
        plate.line(
            &[
                polar(theta, if major { 1.11 } else { 1.19 }, 0.15),
                polar(theta, 1.28, 0.15),
            ],
            &[0.011, 0.014],
            brass,
            5,
        );
        if i % 8 == 0 {
            plate.oval(
                polar(theta, 1.4, 0.116),
                v(0.054, 0.037, 0.054),
                q,
                brass,
                1,
            );
        }
        if i % 6 != 0 {
            continue;
        }
        let tip = polar(theta, if i % 12 == 0 { 1.013 } else { 0.718 }, 0.192);
        let spine = polar(theta, 0.28, 0.27);
        let start = polar(theta, 0.12, 0.20);
        for sign in [-1., 1.] {
            let side = polar(theta + sign * 0.185, 0.43, 0.19);
            for pts in [[tip, spine, side], [start, side, spine]] {
                let normal = (pts[1] - pts[0]).cross(pts[2] - pts[0]).normalize() * sign;
                let k = plate.mb.verts.len() as u32;
                for p in pts {
                    plate.mb.v(
                        p,
                        normal,
                        hex(if sign > 0. { brass } else { 0x996231 }),
                        BRONZE,
                        [0.; 4],
                    );
                }
                if sign > 0. {
                    plate.mb.tri(k, k + 1, k + 2)
                } else {
                    plate.mb.tri(k, k + 2, k + 1)
                }
            }
        }
    }
    plate.oval(
        center + q * Vec3::Y * 0.23,
        v(0.22, 0.086, 0.22),
        q,
        brass,
        2,
    );
}

// A buried mosaic follows the broad wear of the court rather than individual
// ripples. Each tessera has its own thickness and bevel. The drawn meander is
// continuous where the paving survives, disappearing into the silt elsewhere.
fn meander(m: &mut Mb) {
    let mut rng = Rng::new(153901);
    let motif = [
        b"1111111111",
        b"0000000000",
        b"0111111101",
        b"0100000101",
        b"0101110101",
        b"0101000101",
        b"1101111101",
        b"0000000000",
        b"1111111111",
    ];
    let count = 180;
    for i in 0..count {
        let a = TAU * i as f32 / count as f32;
        let radial = v(a.cos(), 0., a.sin());
        let tangent = v(-a.sin(), 0., a.cos());
        let crown = v(-3.17, 0., -55.) + radial * 2.83;
        let eroded =
            0.45 * (a * 7. + 0.4).cos() + 0.39 * (a * 11. - 1.).sin() + 0.52 * (a * 3.).cos();
        for (row, line) in motif.iter().enumerate() {
            if eroded + 0.39 * rng.sym() < -0.49 || rng.f32() < 0.045 {
                continue;
            }
            let rim = row == 0 || row == motif.len() - 1;
            let rz = (row as f32 - 4.) * 0.092;
            let mut position = crown + radial * rz;
            let thickness = (0.125 + 0.083 * eroded + 0.011 * rng.sym()).max(0.018);
            position.y = court_height(position.x, position.z) + thickness;
            let dark = line[i % 10] == b'1';
            let stone = if rim {
                0xb76837
            } else if dark {
                0x204b51
            } else {
                0xefd9a7
            };
            let col = mul3(hex(stone), 0.9 + 0.12 * rng.sym());
            let width = (2.83 + rz) * PI / count as f32 * 0.963;
            let depth = 0.043;
            let start = m.verts.len() as u32;
            for (h, scale, up) in [(-0.354, 1., 0.18), (-0.009, 1., 0.41), (0., 0.86, 1.)] {
                for (u, w) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                    let offset = scale * (width * u * tangent + depth * w * radial);
                    let p = position + offset + h * Vec3::Y;
                    let n = (Vec3::Y * up + (1. - up) * offset.normalize()).normalize();
                    m.v(
                        p,
                        n,
                        mul3(col, 0.57 + 0.43 * up),
                        STONE,
                        [0., 0., 0., if dark && !rim { 5. } else { 0. }],
                    );
                }
            }
            for k in [start, start + 4] {
                for n in 0..4 {
                    let a = k + n;
                    let b = k + (n + 1) % 4;
                    m.quad(a, b, b + 4, a + 4);
                }
            }
            m.quad(start + 8, start + 9, start + 10, start + 11);
            m.quad(start, start + 3, start + 2, start + 1);
        }
    }
}

fn paving(m: &mut Mb) {
    let mut rng = Rng::new(7620991);
    // Broken pavement emerges in islands. Sink the edges well under the
    // rippled sand so a low grazing view cannot see daylight beneath them.
    for (cx, cz, nx, nz) in [
        (-3., -55., 5, 5),
        (6., -44., 3, 3),
        (-11., -61., 2, 4),
        (8., -63., 3, 3),
    ] {
        for i in -nx..=nx {
            for j in -nz..=nz {
                let x = cx + i as f32 * 1.19 + (j % 2) as f32 * 0.55;
                let z = cz + j as f32 * 0.862;
                let dist = (i as f32 / nx as f32).hypot(j as f32 / nz as f32);
                if (x - 4.).hypot(z + 53.) < 4.07
                    || dist + rng.sym() * 0.27 > 1.1
                    || rng.f32() < 0.24
                {
                    continue;
                }
                let h = court_height(x, z);
                let center = v(x, h - 0.175 + rng.sym() * 0.074, z);
                let q = Quat::from_rotation_y(0.03 * rng.sym())
                    * Quat::from_rotation_x(0.126 * rng.sym())
                    * Quat::from_rotation_z(0.084 * rng.sym());
                block(
                    m,
                    center,
                    v(0.57, 0.246, 0.41),
                    q,
                    if rng.f32() > 0.5 { ASH } else { 0xcbb99f },
                );
            }
        }
    }
    let (sphere, idx) = icosphere(1);
    for _ in 0..711 {
        let theta = rng.f32() * TAU;
        let r = 1.08 + 4.44 * rng.f32().powi(3);
        let (x, z) = (-3.1 + theta.cos() * r, -55. + theta.sin() * r * 0.84);
        if (x - 4.).hypot(z + 53.) < 3.66 {
            continue;
        }
        let h = court_height(x, z);
        let radius = (0.029 + 0.365 * rng.f32().powi(6)) * (1.2 - 0.12 * r);
        let p = v(x, h + radius * 0.135, z);
        let size = v(
            radius,
            radius * rng.range(0.43, 0.85),
            radius * rng.range(0.4, 1.2),
        );
        let col = if rng.f32() < 0.17 {
            hex(0x72947b)
        } else {
            hex(IVORY)
        };
        let base = m.verts.len() as u32;
        for &d in &sphere {
            let a = p + d * size * rng.range(0.71, 1.12);
            let n = (d / size).normalize();
            m.v(a, n, mul3(col, 0.75 + 0.22 * n.y), STONE, [0.; 4]);
        }
        for &[a, b, c] in &idx {
            m.tri(base + a, base + b, base + c);
        }
    }
}
pub(super) fn build(m: &mut Mb) {
    let start = m.verts.len();
    david(m);
    passage(m);
    portico(m);
    survey(m);
    paving(m);
    meander(m);
    debug_assert!(m.verts.len() - start < 1_100_000);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn court_cast_and_stones_are_indexed_and_embedded() {
        let mut m = Mb {
            verts: Vec::new(),
            idx: Vec::new(),
        };
        build(&mut m);
        assert!(m.verts.len() < 1_100_000);
        assert_eq!(m.verts.iter().filter(|v| v.sway[2] == 7.).count(), VERTS);
        assert!(m.idx.iter().all(|&k| (k as usize) < m.verts.len()));
        assert!(m.idx[..TRIS * 3].iter().all(|&k| (k as usize) < VERTS));
        assert!(m
            .verts
            .iter()
            .all(|a| Vec3::from(a.pos).is_finite() && Vec3::from(a.nrm).is_normalized()));
    }
}
