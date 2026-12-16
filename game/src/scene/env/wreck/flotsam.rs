//! Storm damage on the gallery roof. All fittings are carried by the same
//! deforming frame as the roof beams and windows in the wreck bake.
use super::*;

const ROPE: f32 = 3.;
const HAWSE: u32 = 0x917052;

fn helm(m: &mut Mb) {
    // The spindle broke out of its bitts, leaving the wheel face-up and
    // twisted across the crown. The low grip rests on a beam.
    let center = Vec3::new(-4.52, 2.909, -0.051);
    let right = Vec3::new(0.86, 0., 0.51).normalize();
    let up = Vec3::new(0.281, 0.835, -0.474).normalize();
    let axis = right.cross(up).normalize();
    let hub = |r: f32| center + axis * r;
    let spoke = |a: f32| right * a.cos() + up * a.sin();
    let pivot = hub(-0.257);
    let foot = Vec3::new(-4.55, 2.368, -0.45);
    timber(m, foot, pivot + Vec3::Y * 0.09, 0.131, 0.122, 0x56312b);
    timber(
        m,
        foot - right * 0.261,
        foot + right * 0.264,
        0.208,
        0.083,
        0x51332b,
    );
    timber(m, foot + right * 0.217, pivot, 0.071, 0.079, 0x744739);
    line(m, &[hub(-0.31), hub(0.047)], 0.076, 0x344947, METAL);
    for (depth, r, color) in [
        (-0.095, 0.128, 0x44847c),
        (-0.06, 0.119, OAK),
        (0., 0.126, OAK),
        (0.06, 0.134, BRASS),
        (0.085, 0.098, 0x3c675d),
    ] {
        line(
            m,
            &[hub(depth - 0.023), hub(depth + 0.024)],
            r,
            color,
            if color == OAK { WOOD } else { METAL },
        );
    }
    pin(m, hub(0.102), Vec3::splat(0.063), 0xc79957, METAL);
    let start = 0.106;
    // One sector of the laminated rim is gone. An inner brass strip curled
    // away from the fractured wood when the outer strip pulled free.
    for i in 0..8 {
        let a = start + i as f32 * TAU / 8.;
        let v = spoke(a);
        if i != 2 {
            let arc = |r: f32, offset: f32| {
                (0..=12)
                    .map(|k| {
                        let t = k as f32 / 12.;
                        let bend = if i == 1 && offset > 0. {
                            0.098 * t.powi(5)
                        } else {
                            0.
                        };
                        hub(offset + bend * 0.65) + spoke(a + t * TAU / 8.) * (r + bend)
                    })
                    .collect::<Vec<_>>()
            };
            line(
                m,
                &arc(0.423, 0.),
                0.051,
                if i % 3 == 0 { 0x634035 } else { 0x8a5435 },
                WOOD,
            );
            line(
                m,
                &arc(0.448, 0.037),
                0.011,
                if i == 4 { 0x4d8e83 } else { GILT },
                METAL,
            );
            line(m, &arc(0.397, 0.035), 0.009, BRASS, METAL);
        }
        let profile = [
            0.08, 0.134, 0.164, 0.193, 0.25, 0.32, 0.357, 0.413, 0.469, 0.49, 0.535, 0.604, 0.625,
        ];
        let length = if i == 2 {
            8
        } else if i == 5 {
            10
        } else {
            13
        };
        let path = profile[..length]
            .iter()
            .map(|d| center + v * *d)
            .collect::<Vec<_>>();
        let radius = [
            0.032, 0.041, 0.032, 0.039, 0.023, 0.022, 0.037, 0.039, 0.029, 0.038, 0.031, 0.047,
            0.028,
        ];
        tube(
            m,
            &path,
            &radius[..length],
            12,
            &|t| mix3(hex(0x502e27), hex(0x9f6541), t),
            8.,
            &|_| [0., WOOD, 0., 0.],
            true,
        );
        pin(m, hub(0.044) + v * 0.423, Vec3::splat(0.023), GILT, METAL);
        for (d, r) in [(0.163, 0.039), (0.473, 0.038)] {
            if i == 2 && d > 0.4 {
                continue;
            }
            line(
                m,
                &[center + v * (d - 0.012), center + v * (d + 0.011)],
                r,
                BRASS,
                METAL,
            );
        }
        if i == 2 || i == 3 {
            let side = if i == 2 { 1. } else { -1. };
            for j in 0..3 {
                let u = 0.031 + j as f32 * 0.078;
                let p = hub(-0.016 + j as f32 * 0.017) + v * 0.421;
                let q =
                    hub(0.046 - j as f32 * 0.022) + spoke(a + side * u) * (0.395 + 0.02 * j as f32);
                line(m, &[p, q], 0.009, 0xa97a59, WOOD);
            }
        }
    }
}

fn loose_end(m: &mut Mb, p: Vec3, d: f32) {
    for j in 0..3 {
        let u = j as f32 - 1.;
        let path = (0..6)
            .map(|i| {
                let t = i as f32 * 0.2;
                p + Vec3::new(
                    t * (0.043 * u + 0.024 * (u + 3. * t).sin()),
                    -(d + 0.031 * u) * t,
                    t * (0.013 + 0.023 * (u - 4. * t).cos()),
                )
            })
            .collect::<Vec<_>>();
        line(m, &path, 0.004, 0xa48568, ROPE);
    }
}
fn seine(m: &mut Mb) {
    // A snapped plank supports the middle of the mesh over the stove-in
    // boards. Knots bunch up at the lip, then stretch as the net hangs.
    timber(
        m,
        Vec3::new(-4.21, 2.403, 0.23),
        Vec3::new(-3.06, 2.302, 1.193),
        0.135,
        0.058,
        0x4b3328,
    );
    timber(
        m,
        Vec3::new(-3.6, 2.397, -0.47),
        Vec3::new(-2.47, 2.306, 0.76),
        0.123,
        0.043,
        0x966745,
    );
    for i in 0..4 {
        let p = Vec3::new(-3.084 + 0.024 * i as f32, 2.30, 1.226 - 0.021 * i as f32);
        timber(
            m,
            p,
            p + Vec3::new(
                0.034 + 0.078 * (i % 2) as f32,
                -0.022,
                0.094 - 0.012 * i as f32,
            ),
            0.023,
            0.039,
            0x936148,
        );
    }
    let net = |i: usize, j: usize| {
        let u = (i as f32 + 0.5 * (j % 2) as f32) / 6.5;
        let v = j as f32 / 21.;
        let hang = smoothstep(0.46, 1., v);
        let x = -4.133
            + 0.97 * u
            + 0.076 * v
            + (0.18 - 0.34 * u) * hang
            + 0.034 * (9. * v + 4. * u).sin();
        let ripple = (u * 15. + v * 6.).sin();
        let y;
        let z;
        if j <= 10 {
            z = 0.251 + 0.9 * j as f32 / 10. + 0.093 * (1. - v * 2.) * (5. * u).sin();
            y = 2.437 - 0.061 * z * z + 0.021 * ripple + 0.04 * (u - 0.42).abs();
        } else {
            let t = (j - 10) as f32 / 11.;
            z = 1.165 + 0.22 * (t * 8.).min(1.) - 0.048 * t + 0.042 * ripple;
            y = 2.362 - t * (0.8 + 0.11 * (5. * u).sin()) + 0.034 * (10. * u + 2. * v).sin();
        }
        Vec3::new(x, y, z)
    };
    let torn = [17, 20, 21, 19, 15, 16, 13];
    for j in 0..21 {
        for i in 0..7 {
            if j >= torn[i] || (i == 3 && (11..14).contains(&j)) {
                continue;
            }
            let a = net(i, j);
            for k in [i, if j % 2 == 0 { i.wrapping_sub(1) } else { i + 1 }] {
                if k >= 7 || j + 1 > torn[k] || (k == 3 && (11..14).contains(&(j + 1))) {
                    continue;
                }
                let b = net(k, j + 1);
                let mid = (a + b) * 0.5 - Vec3::Y * 0.004;
                let color = if (i + 2 * j) % 5 == 0 {
                    0x4c6960
                } else if k == i {
                    0x775942
                } else {
                    0xa88a60
                };
                line(
                    m,
                    &[a, mid, b],
                    if i == 0 || i == 6 { 0.013 } else { 0.009 },
                    color,
                    ROPE,
                );
            }
            if (i + j) % 3 == 0 && j > 9 {
                pin(m, a, Vec3::splat(0.016), 0x695137, ROPE);
            }
        }
    }
    for (i, j) in torn.iter().enumerate() {
        loose_end(m, net(i, *j), 0.084 + 0.022 * (i % 4) as f32);
    }
    // Tie both ends around the snapped planks supporting the torn mesh.
    let edge = (0..=6).map(|i| net(i, 0)).collect::<Vec<_>>();
    line(m, &edge, 0.016, HAWSE, ROPE);
    for (p, tie) in [
        (edge[0], Vec3::new(-4.145, 2.391, 0.285)),
        (edge[6], Vec3::new(-3.107, 2.357, 0.072)),
    ] {
        line(
            m,
            &[p, tie + Vec3::new(-0.045, 0.028, 0.041), tie],
            0.017,
            HAWSE,
            ROPE,
        );
        pin(m, tie, Vec3::splat(0.034), 0x795640, ROPE);
    }
    for i in [0, 5] {
        pin(m, edge[i], Vec3::new(0.067, 0.047, 0.051), 0x68412a, WOOD);
    }
}
fn cordage(m: &mut Mb) {
    let coil = (0..=104)
        .map(|j| {
            let t = j as f32 / 104.;
            let a = TAU * 3.13 * t;
            let r = 0.085 + 0.173 * t;
            let z = 0.63 + r * 0.78 * a.sin();
            Vec3::new(
                -5.121 + r * a.cos(),
                2.395 - 0.06 * z * z + 0.009 * (a * 1.71).sin(),
                z,
            )
        })
        .collect::<Vec<_>>();
    line(m, &coil, 0.026, 0xb08a61, ROPE);
    let lead = *coil.last().unwrap();
    line(
        m,
        &[
            lead,
            Vec3::new(-5.07, 2.354, 0.926),
            Vec3::new(-4.963, 2.43, 1.126),
            Vec3::new(-4.937, 2.629, 1.173),
        ],
        0.023,
        HAWSE,
        ROPE,
    );
    for (a, b, sag, bow) in [
        (
            Vec3::new(-4.937, 2.629, 1.173),
            Vec3::new(-4.07, 2.389, 1.165),
            0.285,
            0.302,
        ),
        (
            Vec3::new(-4.07, 2.389, 1.165),
            Vec3::new(-3.028, 2.274, 1.152),
            0.348,
            0.28,
        ),
    ] {
        let p = (0..24)
            .map(|i| {
                let t = i as f32 / 23.;
                let curve = (t * PI).sin();
                a.lerp(b, t) + Vec3::new(0.027 * curve, -sag * curve, curve * bow)
            })
            .collect::<Vec<_>>();
        line(m, &p, 0.017, HAWSE, ROPE);
        pin(m, b, Vec3::splat(0.034), 0x674730, ROPE);
    }
    loose_end(m, Vec3::new(-3.028, 2.274, 1.152), 0.168);
}

pub(super) fn build(m: &mut Mb) {
    helm(m);
    seine(m);
    cordage(m);
}
