//! Fittings use the portrait's normalized bind space. They share the same
//! nod, lean, stride and sleep transforms as the underlying head and coat.
use super::*;
use crate::island::campart::Art;
const MAT: f32 = 113.;
const X: Vec3 = Vec3::X;
const Z: Vec3 = Vec3::Z;
const BRASS: Vec3 = vec3(0.94, 0.58, 0.16);
const LINEN: Vec3 = vec3(0.86, 0.79, 0.59);

// Tuck only the crown under the sweatband in the same bind space as the
// cap. The forehead and visible braid below the band stay in place.
pub(super) fn under_cap(mut p: Vec3) -> Vec3 {
    if p.y < 0.928 {
        return p;
    }
    let (x, z) = (p.x - 0.011, p.z + 0.031);
    let r = (x / 0.073).hypot(z / 0.075);
    if r > 1. {
        let t = ((p.y - 0.928) / 0.014).clamp(0., 1.);
        let amount = t * t * (3. - 2. * t) * (1. - 1. / r);
        p.x -= x * amount;
        p.z -= z * amount;
    }
    p
}

#[test]
fn bakers_hair_stays_inside_band() {
    let mut portrait = Mesh::default();
    super::people::portrait(&mut portrait, 3, 1.);
    let mut tucked = 0;
    for v in portrait.vtx {
        let p = Vec3::from(v.p);
        let q = under_cap(p);
        if p.y < 0.928 {
            assert_eq!(q, p);
        }
        if p.y >= 0.944 {
            assert!(((q.x - 0.011) / 0.073).hypot((q.z + 0.031) / 0.075) < 1.0001);
            tucked += usize::from(p != q);
        }
    }
    assert!(tucked > 0);
}

// The baker's hair sweeps to her left. Fit a single gathered linen cap
// to that profile. The band and all the folds use the same indexed rings.
fn baker_cap(m: &mut Mesh) {
    const N: usize = 96;
    let flax = vec3(0.97, 0.865, 0.701);
    let pine = vec3(0.044, 0.255, 0.166);
    // Elevation, half width, half depth, pleat amplitude, fabric colour.
    let rings = [
        (0.944, 0.074, 0.076, 0., LINEN * 0.68),
        (0.945, 0.080, 0.082, 0., LINEN),
        (0.947, 0.081, 0.083, 0., flax),
        (0.952, 0.081, 0.083, 0., flax),
        (0.953, 0.081, 0.083, 0., pine),
        (0.957, 0.081, 0.083, 0., pine),
        (0.958, 0.081, 0.083, 0., flax),
        (0.969, 0.080, 0.082, 0., flax),
        (0.971, 0.079, 0.081, 0., LINEN * 0.76),
        (0.974, 0.081, 0.084, 0.002, LINEN * 0.87),
        (0.982, 0.088, 0.090, 0.005, flax),
        (0.994, 0.093, 0.095, 0.006, flax),
        (1.006, 0.092, 0.095, 0.005, flax),
        (1.017, 0.086, 0.091, 0.004, flax),
        (1.027, 0.073, 0.081, 0.003, flax),
        (1.035, 0.053, 0.063, 0.0017, flax),
        (1.039, 0.028, 0.038, 0.0006, flax),
        (1.040, 0.011, 0.014, 0., flax),
    ];
    let tau = std::f32::consts::TAU;
    let point = |i: usize, t: f32| {
        let (y, rx, rz, amp, _) = rings[i];
        let (s, c) = t.sin_cos();
        let lift = ((y - 0.970_f32) / 0.07).clamp(0., 1.);
        let pleat = (12. * t + 0.42 * (3. * t).sin() + lift * 0.74).cos();
        let fold = amp * (pleat * 0.76 - 0.24 * (2. * pleat * pleat - 1.));
        let side = s * (rx + fold);
        let front = c * (rz + fold);
        vec3(
            0.011 + side - 0.009 * lift,
            y + 0.036 * front - 0.036 * side + amp * 0.44 * (3. * t).sin(),
            -0.031 + front - 0.012 * lift,
        )
    };
    let first = m.vtx.len() as u32;
    let id = |i: usize, j: usize| first + (i * N + j % N) as u32;
    for (i, &(_, _, _, amp, color)) in rings.iter().enumerate() {
        for j in 0..N {
            let t = tau * j as f32 / N as f32;
            let across = point(i, t + 0.005) - point(i, t - 0.005);
            let up = point((i + 1).min(rings.len() - 1), t) - point(i.saturating_sub(1), t);
            let n = across.cross(up).normalize_or(Y);
            let depth = (12. * t + 0.42 * (3. * t).sin()).cos();
            let light = 1. - amp * 19. * (1. - depth);
            m.v(point(i, t), n, color * light, MAT, 1.);
            if i > 0 {
                m.quad(id(i - 1, j), id(i - 1, j + 1), id(i, j + 1), id(i, j));
            }
        }
    }
    let cap = m.v(vec3(0.002, 1.0403, -0.043), Y, flax, MAT, 1.);
    let low = m.v(vec3(0.011, 0.943, -0.031), -Y, LINEN * 0.7, MAT, 1.);
    let top = rings.len() - 1;
    for j in 0..N {
        m.tri(id(top, j), id(top, j + 1), cap);
        m.tri(id(0, j + 1), id(0, j), low);
    }
}

#[test]
fn baker_only_wears_a_cap_over_the_portrait() {
    let mut m = Mesh::default();
    dress(&mut m, 6, 3, 1., LINEN, 0.);
    assert!(!m.vtx.is_empty());
    assert!(m.vtx.iter().all(|v| v.p[1] > 0.93));
}

#[test]
fn cap_is_closed_with_no_detached_puffs() {
    let mut m = Mesh::default();
    baker_cap(&mut m);
    let mut seen = std::collections::BTreeMap::new();
    for face in m.idx.chunks_exact(3) {
        let [a, b, c] = [face[0], face[1], face[2]].map(|i| Vec3::from(m.vtx[i as usize].p));
        assert!((b - a).cross(c - a).length_squared() > 1e-16);
        for i in 0..3 {
            let (a, b) = (face[i], face[(i + 1) % 3]);
            let edges = seen.entry((a.min(b), a.max(b))).or_insert([0, 0]);
            edges[usize::from(a > b)] += 1;
        }
    }
    assert!(seen.values().all(|&e| e == [1, 1]));
    assert!(m.vtx.iter().all(|v| Vec3::from(v.n).is_normalized()));
}

pub(super) fn dress(m: &mut Mesh, role: usize, layer: usize, height: f32, dye: Vec3, t: f32) {
    let start = m.vtx.len();
    // Her portrait already has a blouse neckline and pendant. The common
    // travel mantle would cross the shoulder seams and cover both.
    if role == 6 {
        baker_cap(m);
        for v in &mut m.vtx[start..] {
            v.p = (Vec3::from(v.p) * height).into();
        }
        return;
    }
    let mut a = Art { m, fine: true };
    let hair = match role {
        1 | 7 | 13 | 16 => vec3(0.061, 0.027, 0.024),
        4 | 5 | 9 => vec3(0.39, 0.127, 0.049),
        6 | 8 | 11 | 12 => vec3(0.49, 0.43, 0.37),
        _ => vec3(0.129, 0.061, 0.029),
    };
    // Neckline measured at the bottom of each portrait's collar.
    let (width, depth, z) = [
        (0.154, 0.119, -0.017),
        (0.136, 0.112, -0.045),
        (0.172, 0.119, -0.019),
        (0.128, 0.095, -0.03),
        (0.184, 0.148, 0.006),
        (0.153, 0.112, -0.027),
    ][layer];
    let collar = if layer == 4 { 0.667 } else { 0.751 };
    let silk = dye * 0.74;
    let gold = matches!(role, 5 | 7 | 8 | 12 | 13 | 15 | 16);
    for (i, (h, r)) in [(0., 1.), (0.012, 0.982), (0.023, 0.931)]
        .into_iter()
        .enumerate()
    {
        let first = a.m.vtx.len();
        a.hoop(
            Y * (collar + h) + Z * z,
            Y,
            width * r,
            if i == 1 { 0.0045 } else { 0.012 },
            if i == 1 {
                if gold {
                    BRASS
                } else {
                    LINEN
                }
            } else {
                silk * (1. + 0.12 * i as f32)
            },
            MAT,
        );
        for v in &mut a.m.vtx[first..] {
            v.p[2] = z + (v.p[2] - z) * depth / width;
            v.p[1] -= (v.p[2] - z).max(0.) * 0.31;
            v.n = (Vec3::from(v.n) * vec3(1., 1., width / depth))
                .normalize_or(Y)
                .into();
        }
    }
    let pin = vec3(0., collar - depth * 0.26, z + depth + 0.012);
    a.bead(pin, Z, 0.008, 0.018, if gold { BRASS } else { LINEN }, MAT);
    a.bead(pin + Z * 0.007, Z, 0.005, 0.011, dye * 1.21, MAT);

    match role {
        // Swept hair with two loops and a woven tie.
        0 | 3 | 10 | 12 => {
            let base = vec3(0., 0.953, if layer == 3 { -0.105 } else { -0.061 });
            let size = if role == 3 { 0.064 } else { 0.045 };
            for i in 0..6 {
                let u = i as f32 * 1.0472;
                let at = base + vec3(u.sin(), u.cos(), -0.37) * (size * 0.55);
                a.bead(
                    at,
                    (Z + X * (u.cos() * 0.68)).normalize(),
                    size * 0.76,
                    size * 0.53,
                    hair * (1. + 0.13 * u.cos()),
                    MAT,
                );
            }
            a.hoop(
                base,
                Z,
                size * 0.88,
                0.006,
                if role == 12 { BRASS } else { dye },
                MAT,
            );
            if role == 10 {
                a.lathe(
                    vec3(0., 0.953, 0.),
                    Y,
                    &[
                        (0., 0.115),
                        (0.006, 0.121),
                        (0.013, 0.067),
                        (0.057, 0.057),
                        (0.062, 0.048),
                    ],
                    24,
                    vec3(0.63, 0.421, 0.166),
                    MAT,
                    true,
                );
                a.hoop(Y * 0.974, Y, 0.064, 0.006, dye, MAT);
            }
        }
        // A plait bends behind the shoulder. Each lock overlaps the next.
        1 | 7 | 8 | 16 => {
            let sides: &[f32] = if role == 1 || role == 16 {
                &[-1., 1.]
            } else {
                &[1.]
            };
            for &side in sides {
                let count = if matches!(role, 7 | 16) { 10 } else { 7 };
                for i in 0..count {
                    let f = i as f32 / count as f32;
                    let p = vec3(
                        side * (0.058 + f * 0.035 + 0.009 * (t * 2.8 - f).sin() * f),
                        0.937 - i as f32 * 0.026,
                        -0.044 - smooth(f * 1.41) * 0.111,
                    );
                    let r = 0.027 - f * 0.013;
                    let angle: f32 = if i % 2 == 0 { 0.53 } else { -0.53 };
                    a.bead(
                        p,
                        (Y + X * angle + Z * 0.45).normalize(),
                        0.034,
                        r,
                        hair * (1. + angle * 0.27),
                        MAT,
                    );
                    if i == count - 1 || i == 1 {
                        a.hoop(p, Y, r, 0.004, BRASS, MAT);
                    }
                }
            }
        }
        // Short beard, forked beard, side whiskers and a braided chin.
        2 | 4 | 5 | 9 | 13 | 14 | 15 => {
            let chin = vec3(0., 0.863, [0.069, 0.057, 0.081, 0.031, 0.091, 0.061][layer]);
            let length = match role {
                2 => 0.061,
                4 => 0.044,
                5 => 0.035,
                9 => 0.074,
                13 => 0.052,
                _ => 0.025,
            };
            for i in -4..=4 {
                let s = i as f32 * 0.25;
                if role == 14 && s.abs() < 0.58 {
                    continue;
                }
                let split = if role == 9 {
                    0.028 * (1. - s.abs() * 2.).max(0.)
                } else {
                    0.
                };
                let long = length * (1. - 0.49 * s.abs()) - split;
                let p = chin
                    + vec3(
                        s * 0.049,
                        0.007 + s.abs() * 0.022 - long * 0.48,
                        0.009 - s * s * 0.03,
                    );
                a.bead(
                    p,
                    vec3(-s * 0.28, -1., 0.24).normalize(),
                    long * 0.74 + 0.011,
                    0.013,
                    hair * (0.92 + 0.14 * (s * 13.).sin()),
                    MAT,
                );
            }
            for side in [-1., 1.] {
                a.bead(
                    chin + vec3(side * 0.019, 0.016, 0.015),
                    vec3(side, -0.28, -0.37).normalize(),
                    0.024,
                    0.009,
                    hair * 1.25,
                    MAT,
                );
            }
            if role == 13 {
                a.hoop(chin + vec3(0., -0.049, 0.022), Y, 0.014, 0.004, BRASS, MAT);
            }
        }
        11 => {
            let center = vec3(0., 0.95, -0.034);
            a.lathe(
                center,
                Y,
                &[
                    (0., 0.094),
                    (0.018, 0.096),
                    (0.024, 0.102),
                    (0.056, 0.085),
                    (0.078, 0.027),
                ],
                22,
                LINEN,
                MAT,
                true,
            );
            a.hoop(center + Y * 0.013, Y, 0.097, 0.006, dye * 0.61, MAT);
        }
        _ => {}
    }
    for v in &mut a.m.vtx[start..] {
        v.p = (Vec3::from(v.p) * height).into();
    }
}
