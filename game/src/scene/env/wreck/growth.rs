//! Encrusting life follows the wreck's local hull profile. All of the
//! holdfasts, even the small ones, are anchored on a sampled strake.
use super::*;

const SURFACE: [f32; 4] = [0., 4., 0., 0.];
const LUCENT: [f32; 4] = [0., 5., 0., 0.];

fn out(x: f32, h: f32, s: f32) -> Vec3 {
    let u = skin(x + 0.01, h, s) - skin(x - 0.01, h, s);
    let v = skin(x, h + 0.01, s) - skin(x, h - 0.01, s);
    (u.cross(v) * s).try_normalize().unwrap_or(Vec3::Z * s)
}

fn loop_join(m: &mut Mb, base: u32, n: u32) {
    for j in 0..n {
        let a = base + j;
        let b = base + (j + 1) % n;
        m.quad(a, b, b + n, a + n);
    }
}

// A hollow, fluted shell with a thick light-catching lip. Deep inside the
// animal the wall rolls inwards and occludes the rock beneath the opening.
fn cup(
    m: &mut Mb,
    p: Vec3,
    axis: Vec3,
    r: f32,
    stem: f32,
    tint: [f32; 3],
    sponge: bool,
    phase: f32,
) {
    let dir = axis.normalize();
    let e = dir.any_orthonormal_vector();
    let f = dir.cross(e);
    let steps = if sponge { 16 } else { 12 };
    let rim = if sponge { hex(0x9ef4fb) } else { hex(0xffefc9) };
    for (i, (z, w, gain, bend)) in [
        (-0.46, 1.1, 0.16, 0.),
        (0.12, 1., 0.50, 0.05),
        (0.74, if sponge { 0.87 } else { 0.69 }, 0.85, 0.12),
        (0.96, if sponge { 1.04 } else { 0.64 }, 0.96, 0.32),
        (1.0, if sponge { 0.86 } else { 0.47 }, 1., 1.),
        (0.86, if sponge { 0.68 } else { 0.39 }, 0.41, 2.91),
        (0.37, 0.02, 0.036, 3.14),
    ]
    .into_iter()
    .enumerate()
    {
        let base = m.verts.len() as u32;
        for j in 0..steps {
            let a = j as f32 * TAU / steps as f32;
            let normal = e * a.cos() + f * a.sin();
            let ribs = if sponge {
                (5. * a + phase).sin() * 0.05
            } else {
                (6. * a).cos() * 0.13
            };
            let off = (ribs + 0.07 * (a * 3. + phase).sin()) * r;
            let center = p + dir * (z * stem + z * r * 0.085 * (3. * a + phase).sin());
            let color = mul3(
                mix3(
                    tint,
                    rim,
                    if i == 4 {
                        0.97
                    } else if i == 3 {
                        0.52
                    } else {
                        0.
                    },
                ),
                gain * (1. + ribs),
            );
            let turn = bend as f32;
            let n = (normal * turn.cos() + dir * turn.sin()).normalize();
            m.v(
                center + normal * (w * r + off * w),
                n,
                color,
                8.,
                if sponge && i == 4 { LUCENT } else { SURFACE },
            );
        }
        if i > 0 {
            loop_join(m, base - steps, steps)
        }
    }
}

// Overlapping, wavy plating colonies with curled lips in alternating shades.
fn foliose(m: &mut Mb, x: f32, h: f32, s: f32, scale: f32, blush: bool, rng: &mut Rng) {
    let base = if blush { hex(0xa13981) } else { hex(0x4c458b) };
    let rim = if blush { hex(0xff9bd6) } else { hex(0x9ad1ff) };
    for j in 0..7 {
        let xc = x + rng.sym() * 0.46 * scale;
        let t = h + 0.038 * scale * (j as f32 - 3.);
        let radius = scale * rng.range(0.15, 0.35);
        let phase = rng.f32() * TAU;
        let at = skin(xc, t, s);
        let face = out(xc, t, s);
        let side = Vec3::new(face.x, 0., face.z).normalize();
        let along = side.cross(Vec3::Y);
        let center = at + side * radius * 0.51;
        let tilt = rng.range(-0.23, 0.23);
        let point = |a: f32, v: f32| {
            let cleft = (0.5 + 0.5 * (a * 4. + phase).cos()).powi(15);
            let lobe =
                (a * 6. + phase).cos() * 0.093 + (a * 9. - phase).sin() * 0.051 - cleft * 0.16;
            let edge = (a * 3. + phase).sin() * 0.115 + (a * 7. + phase).sin() * 0.055;
            let off = v * radius * (1. + lobe);
            center
                + along * (a.cos() * off * 1.19)
                + side * (a.sin() * off)
                + Vec3::Y * off * (tilt * a.cos() + 0.16 + 0.13 * v + v * edge)
        };
        let n = 48;
        for (i, v) in [0.01, 0.23, 0.48, 0.71, 0.9, 0.98, 1.]
            .into_iter()
            .enumerate()
        {
            let start = m.verts.len() as u32;
            for k in 0..n {
                let a = k as f32 * TAU / n as f32;
                let u = point(a + 0.005, v) - point(a - 0.005, v);
                let d = point(a, v + 0.007) - point(a, v - 0.007);
                let mut normal = u.cross(d).try_normalize().unwrap_or(Vec3::Y);
                if normal.y < 0. {
                    normal = -normal;
                }
                let bands = 0.76
                    + 0.15 * (v * 32. + (3. * a + phase).cos()).cos()
                    + 0.09 * (a * 21. + phase).sin();
                let c = mix3(base, rim, smoothstep(0.86, 1., v));
                m.v(
                    point(a, v),
                    normal,
                    mul3(c, (0.38 + 0.86 * v) * bands),
                    8.,
                    SURFACE,
                );
            }
            if i > 0 {
                loop_join(m, start - n, n)
            }
        }
    }
}

// A gorgonian's broad ribs divide into finer branches. Sparse diagonal
// connections follow the very same warped surface, keeping the web attached.
fn lace(m: &mut Mb, x: f32, h: f32, s: f32, scale: f32, lean: f32, phase: f32, rng: &mut Rng) {
    let n = out(x, h, s);
    let hold = skin(x, h, s) - n * 0.055;
    let side = Vec3::new(n.x, 0., n.z).normalize();
    let u = side.cross(Vec3::Y) * -s;
    let foot = hold + scale * (Vec3::Y * 0.16 + side * 0.31 + u * lean * 0.09);
    let dark = hex(0x4b214f);
    let purple = hex(0xb044be);
    let lilac = hex(0xdba6fe);
    let aqua = hex(0x74eaff);
    tube(
        m,
        &[hold, hold.lerp(foot, 0.6) - Vec3::Y * scale * 0.049, foot],
        &[0.088 * scale, 0.058 * scale, 0.044 * scale],
        10,
        &|t| mix3(dark, purple, t * 0.34),
        8.,
        &|_| SURFACE,
        true,
    );
    let p = |q: f32, t: f32| {
        let k = 2. * q - 1.;
        let warp = (5. * k + phase + t * 5.).sin() * 0.044 + (9. * t - 3. * k).cos() * 0.029;
        let tip =
            1. - 0.39 * k * k + (8.2 * k + phase).sin() * 0.091 + (16.1 * k - phase).sin() * 0.052;
        foot + scale
            * t
            * (u * (k * (0.91 - 0.18 * t) + lean * (0.4 + 0.36 * t) + warp)
                + Vec3::Y * (tip + warp - 0.21 * k * lean)
                + side
                    * (0.31 + 0.12 * (4. * k + phase).sin() + 0.057 * (2. * phase - 5. * t).sin()))
    };
    for i in 0..25 {
        let q = i as f32 / 24.;
        let split = if i % 4 == 0 {
            0.
        } else if i % 2 == 0 {
            0.27
        } else {
            0.52
        };
        let q0 = if i % 4 == 0 {
            q
        } else if i % 4 == 3 {
            q + 1. / 24.
        } else {
            ((i / 4) * 4) as f32 / 24.
        };
        let end = rng.range(0.9, 1.08);
        let along = |v: f32| p(lerp(q0, q, smoothstep(split, split + 0.19, v)), v);
        let path: [Vec3; 13] = std::array::from_fn(|j| along(lerp(split, end, j as f32 / 12.)));
        let width = if split == 0. { 0.027 } else { 0.013 };
        let radii: [f32; 13] = std::array::from_fn(|j| scale * lerp(width, 0.005, j as f32 / 12.));
        tube(
            m,
            &path,
            &radii,
            6,
            &|v| mix3(mix3(dark, purple, 0.55 + split), lilac, v * v * 0.91),
            8.,
            &|_| SURFACE,
            true,
        );
        if i < 24 {
            for j in 0..3 {
                if rng.chance(0.31) {
                    continue;
                }
                let a = 0.72 + j as f32 * 0.075;
                let b = path[12].lerp(along(a), 0.12);
                let next = p(q + 1. / 24., a + 0.033);
                let mid = along(a).lerp(next, 0.5).lerp(b, 0.12);
                tube(
                    m,
                    &[along(a), mid, next],
                    &[scale * 0.006, scale * 0.004, scale * 0.005],
                    4,
                    &|_| mix3(purple, lilac, a * 0.58),
                    8.,
                    &|_| SURFACE,
                    true,
                );
            }
        }
        for j in 0..3 {
            let at = path[9 + j];
            let axis = (path[10 + j] - at).normalize();
            let dir = if j % 2 == 0 { u } else { -u };
            let end = at + scale * (axis * 0.057 + dir * 0.038 + side * rng.sym() * 0.016);
            tube(
                m,
                &[at, end],
                &[scale * 0.006, scale * 0.003],
                5,
                &|_| lilac,
                8.,
                &|_| SURFACE,
                true,
            );
            if rng.chance(0.22) {
                tube(
                    m,
                    &[end - axis * scale * 0.01, end, end + axis * scale * 0.012],
                    &[scale * 0.005, scale * 0.013, scale * 0.007],
                    6,
                    &|_| aqua,
                    8.,
                    &|_| LUCENT,
                    true,
                );
            }
        }
    }
}

// Torn ribbons of bladderweed curl below the rail and trail in the current.
fn kelp(m: &mut Mb, x: f32, h: f32, s: f32, scale: f32, rng: &mut Rng) {
    drape(m, x, h, s, scale, rng, false);
}
pub(super) fn drape(m: &mut Mb, x: f32, h: f32, s: f32, scale: f32, rng: &mut Rng, roof: bool) {
    for _ in 0..15 {
        let phase = rng.f32() * TAU;
        let start = x + 0.27 * scale * rng.sym();
        let v = (h + 0.05 * rng.sym()).min(0.989);
        let n = if roof { Vec3::Z * s } else { out(start, v, s) };
        let at = if roof {
            Vec3::new(
                start,
                2.32 + rng.sym() * 0.022,
                (1.19 + 0.12 * smoothstep(-2.13, -5.55, start)) * s,
            )
        } else {
            skin(start, v, s) - n * 0.031
        };
        let length = scale * rng.range(0.27, 0.83);
        let sway = scale * rng.range(-0.11, 0.24);
        let width = scale * rng.range(0.011, 0.042);
        let base = m.verts.len() as u32;
        let leaf = mix3(hex(0x21817c), hex(0x49776c), rng.f32());
        for i in 0..14 {
            let t = i as f32 / 13.;
            let drift = Vec3::X * (sway * t + scale * t * (t * 8. + phase).cos() * 0.057);
            let center = at
                + n * scale * (0.15 * t.sqrt() + t * 0.067 * (phase + t * 7.).sin())
                + drift
                + Vec3::Y * length * (0.115 * (4. * t).sin() - t);
            let curl = phase + 1.74 * (4.3 * t + phase).cos();
            let right = Vec3::new(curl.cos(), 0., curl.sin());
            let edge = right * width * (0.42 + 0.58 * (PI * t).sin()) * (1. - 0.93 * t.powi(5));
            let normal = right.cross(Vec3::Y);
            let c = mul3(leaf, 0.37 + t * 0.84);
            m.v(center - edge, normal, c, 8., SURFACE);
            m.v(center + edge, normal, mul3(c, 0.62), 8., SURFACE);
            if i > 0 {
                let k = base + 2 * i;
                m.quad(k - 2, k - 1, k + 1, k);
            }
        }
    }
}

pub(super) fn build(m: &mut Mb) {
    let mut rng = Rng::new(0x518da);
    // Keep the tear in the hull clear, and let the taller growth sweep
    // away from the transom lights and the end of the bowsprit.
    for (x, h, s, a, lean, phase) in [
        (-4.83, 0.839, 1., 1.30, -0.64, 0.3),
        (-1.73, 0.888, 1., 0.55, 0.26, 1.5),
        (3.42, 0.839, 1., 0.87, 0.50, 4.9),
        (-2.04, 0.88, -1., 1.01, -0.14, 3.7),
        (4.43, 0.74, -1., 0.77, 0.54, 0.15),
        (-4.86, 0.59, -1., 0.63, -0.72, 1.83),
    ] {
        lace(m, x, h, s, a, lean, phase, &mut rng);
    }
    for (x, h, s, a, blush) in [
        (-4.52, 0.63, 1., 1.20, false),
        (-3.90, 0.5, 1., 0.74, true),
        (-1.50, 0.71, 1., 0.59, false),
        (3.59, 0.70, 1., 0.88, true),
        (4.02, 0.55, 1., 0.62, false),
        (-4.49, 0.6, -1., 0.78, true),
        (-1.89, 0.77, -1., 1.1, true),
        (3.01, 0.57, -1., 0.91, false),
        (4.80, 0.71, -1., 0.73, true),
    ] {
        foliose(m, x, h, s, a, blush, &mut rng);
    }
    for (x, h, s, a) in [
        (-4.59, 0.97, 1., 0.97),
        (-3.31, 0.95, 1., 0.67),
        (-1.48, 0.89, 1., 0.80),
        (2.99, 0.78, 1., 0.44),
        (4.32, 0.98, 1., 1.1),
        (-3.94, 0.95, -1., 1.18),
        (-1.23, 0.96, -1., 0.67),
        (2.91, 0.74, -1., 0.86),
        (4.88, 0.93, -1., 0.88),
    ] {
        kelp(m, x, h, s, a, &mut rng);
    }
    for (x, h, s, a) in [
        (-4.75, 0.79, 1., 1.12),
        (-2.25, 0.93, 1., 0.70),
        (3.16, 0.76, 1., 0.77),
        (4.67, 0.52, 1., 0.80),
        (-3.77, 0.75, -1., 0.89),
        (-1.86, 0.60, -1., 0.99),
        (4.25, 0.82, -1., 1.20),
    ] {
        for j in 0..7 {
            let phase = j as f32 * 2.4;
            let xc = x + (j as f32).sqrt() * phase.sin() * 0.093 * a;
            let t = h + phase.cos() * 0.053;
            let p = skin(xc, t, s);
            let n = out(xc, t, s);
            let axis = n * (1.02 + rng.sym() * 0.17)
                + Vec3::X * phase.sin() * 0.55
                + Vec3::Y * rng.range(0.6, 1.9);
            let r = a * rng.range(0.037, 0.079);
            let stem = a * rng.range(0.21, 0.5);
            let tint = mix3(hex(0x237cad), hex(0x9569c8), rng.f32());
            cup(m, p, axis, r, stem, tint, true, phase);
        }
    }
    for i in 0..42 {
        let x = if i % 5 < 3 {
            rng.range(-4.8, -0.92)
        } else {
            rng.range(2.68, 5.02)
        };
        let h = rng.range(0.44, 0.91);
        let s = if i % 2 == 0 { 1. } else { -1. };
        let a = rng.range(0.56, 1.28);
        for j in 0..10 {
            let phase = j as f32 * 2.4 + rng.sym() * 0.19;
            let rad = (j as f32).sqrt() * 0.064 * a;
            let xc = x + rad * phase.sin();
            let t = h + rad * phase.cos() * 0.25;
            let normal = out(xc, t, s);
            let dir = normal + Vec3::Y * rng.range(-0.08, 0.42) + Vec3::X * rng.sym() * 0.18;
            let r = rng.range(0.021, 0.058) * a;
            let stem = r * rng.range(1.1, 1.85);
            let tint = mix3(hex(0x956d68), hex(0xe6caa1), rng.f32());
            cup(m, skin(xc, t, s), dir, r, stem, tint, false, phase);
        }
    }
}
