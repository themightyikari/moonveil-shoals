//! Raked transom and the remains of the stern gallery.
use super::*;

// The aft windows wrap the two quarters. Their recesses, arched top
// lights, leaded panes and deep jambs still read from the reverse side.
fn windows(
    m: &mut Mb,
    position: impl Fn(f32, f32, f32) -> Vec3,
    start: f32,
    span: f32,
    count: usize,
    face_no: usize,
) {
    let pos = &position;
    let sill = 1.29;
    let ledge = 1.84;
    let width = span / count as f32;
    for k in 0..count {
        let x = start + (k as f32 + 0.5) * width;
        let r = width * 0.387;
        let a = x - width * 0.50;
        let b = x + width * 0.50;
        let edge = |u: f32, y: f32| pos(u, y, 0.);
        let arch = |t: f32, d: f32| pos(x + r * t.cos(), ledge + 0.245 * t.sin(), d);
        let space = |u: f32, v: f32| pos(u, v, -0.113);
        let lost = match face_no {
            0 => k == 3,
            1 => k == 2 || k == 3,
            _ => k == 1,
        };
        let hue = if (face_no + k) % 3 == 0 {
            0x55c7c5
        } else {
            0xf29e4d
        };
        let light = if lost { 0x0c0b14 } else if k == 4 { 0x67633b } else { hue };
        let kind = if lost { WOOD } else { GLASS };
        let shadow = hex(0x3b2120);
        let shade = |y| mul3(hex(0x29353d), y);
        for i in 0..5 {
            let y = 0.64 + i as f32 * 0.13;
            face(
                m,
                [
                    edge(a, y),
                    edge(b, y),
                    edge(b, y + 0.126),
                    edge(a, y + 0.126),
                ],
                shade(0.55 + i as f32 * 0.14),
                WOOD,
            );
        }
        for (c, d) in [(a, x - r), (x + r, b)] {
            face(
                m,
                [edge(c, sill), edge(d, sill), edge(d, 2.27), edge(c, 2.27)],
                hex(0x573730),
                WOOD,
            );
        }
        face(
            m,
            [
                space(x - r, sill),
                space(x + r, sill),
                space(x + r, ledge),
                space(x - r, ledge),
            ],
            hex(light),
            kind,
        );
        for u in [x - r, x + r] {
            face(
                m,
                [
                    edge(u, sill),
                    edge(u, ledge),
                    space(u, ledge),
                    space(u, sill),
                ],
                shadow,
                WOOD,
            );
        }
        face(
            m,
            [
                edge(x - r, sill),
                edge(x + r, sill),
                space(x + r, sill),
                space(x - r, sill),
            ],
            hex(BRASS),
            METAL,
        );
        let center = space(x, ledge);
        for j in 0..16 {
            let t = j as f32 * PI / 16.;
            let e = (j + 1) as f32 * PI / 16.;
            face(
                m,
                [
                    arch(t, 0.),
                    arch(e, 0.),
                    edge(x + r * e.cos(), 2.27),
                    edge(x + r * t.cos(), 2.27),
                ],
                shade(1.34),
                WOOD,
            );
            face(
                m,
                [arch(t, 0.), arch(e, 0.), arch(e, -0.113), arch(t, -0.113)],
                shadow,
                WOOD,
            );
            face(
                m,
                [center, arch(t, -0.113), arch(e, -0.113), center],
                hex(light),
                kind,
            );
        }
        let mut trace = vec![pos(x + r, sill, 0.026)];
        for j in 0..=24 {
            trace.push(arch(j as f32 * PI / 24., 0.026));
        }
        trace.push(pos(x - r, sill, 0.026));
        line(m, &trace, 0.031, 0xbd904d, METAL);
        let post = |u: f32, v: f32| pos(u, v, -0.052);
        if !lost {
            for f in [-0.33, 0.33] {
                line(
                    m,
                    &[post(x + r * f, sill), post(x + r * f, ledge)],
                    0.014,
                    0x231915,
                    WOOD,
                );
            }
            for j in 1..4 {
                line(
                    m,
                    &[post(x, ledge), arch(j as f32 * PI / 4., -0.05)],
                    0.014,
                    0x402918,
                    WOOD,
                );
            }
        } else {
            line(
                m,
                &[post(x - 0.04, sill), post(x - 0.09, sill + 0.33)],
                0.019,
                OAK,
                WOOD,
            );
            line(
                m,
                &[post(x + r * 0.7, ledge), post(x - r * 0.13, sill + 0.22)],
                0.023,
                BRASS,
                WOOD,
            );
        }
        for v in [1.57, ledge] {
            if !lost || v == ledge {
                line(m, &[post(x - r, v), post(x + r, v)], 0.017, 0x392419, WOOD);
            }
        }
        // Acanthus brackets and the chipped gold bead over the arch.
        for j in 0..=1 {
            if j == 1 && k + 1 < count {
                continue;
            }
            let u = if j == 0 { a } else { b };
            let p = |y, d| pos(u, y, d);
            line(
                m,
                &[
                    p(1.04, 0.),
                    p(1.21, 0.085),
                    p(1.48, 0.04),
                    p(2.15, 0.03),
                    p(2.31, 0.13),
                ],
                0.043,
                BRASS,
                METAL,
            );
            for y in [1.28, 2.1] {
                pin(m, p(y, 0.073), Vec3::new(0.071, 0.044, 0.071), GILT, METAL);
            }
        }
        pin(
            m,
            pos(x, 2.128, 0.06),
            Vec3::new(0.046, 0.076, 0.046),
            GILT,
            METAL,
        );
        if k % 2 == 0 {
            let scroll: Vec<_> = (0..=18)
                .map(|i| {
                    let t = i as f32 / 18.;
                    pos(lerp(a, b, t), 1.175 - 0.093 * (PI * t).sin(), 0.068)
                })
                .collect();
            line(m, &scroll, 0.023, GILT, METAL);
        }
    }
    for (y, r, c, mat) in [
        (1.015, 0.071, OAK, WOOD),
        (1.242, 0.061, BRASS, METAL),
        (1.296, 0.026, 0xe4bc75, METAL),
        (2.214, 0.095, 0x462c29, WOOD),
        (2.172, 0.026, GILT, METAL),
        (2.297, 0.044, GILT, METAL),
    ] {
        let path: Vec<_> = (0..=30)
            .map(|i| pos(start + span * i as f32 / 30., y, 0.061))
            .collect();
        line(m, &path, r, c, mat);
    }
}
fn lantern(m: &mut Mb, b: Vec3) {
    let y = Vec3::Y;
    let eye = b + y * 0.34;
    line(m, &[b - y * 0.08, eye], 0.043, BRASS, METAL);
    pin(m, eye, Vec3::new(0.103, 0.143, 0.103), 0xffd892, GLASS);
    for i in 0..6 {
        let a = i as f32 * TAU / 6.;
        let d = Vec3::new(a.sin(), 0., a.cos());
        line(
            m,
            &[
                eye - y * 0.18,
                eye + d * 0.127 - y * 0.09,
                eye + d * 0.127 + y * 0.117,
                eye + y * 0.221,
            ],
            0.016,
            BRASS,
            METAL,
        );
    }
    for (h, r) in [(-0.132, 0.119), (0.13, 0.164), (0.196, 0.064)] {
        pin(m, eye + y * h, Vec3::new(r, 0.044, r), GILT, METAL);
    }
}

pub(super) fn build(m: &mut Mb) {
    let mut rng = Rng::new(557910);
    let wall = |x: f32, y: f32| 1.01 + 0.031 * (y - 1.) + 0.14 * smoothstep(-2.19, -5.26, x);
    let stern = |z: f32, y: f32, d: f32| {
        Vec3::new(
            -5.26 - d - 0.113 * (y - 0.88) - 0.11 * (1. - z * z * 0.7),
            y,
            z,
        )
    };
    for (k, s) in [-1., 1.].into_iter().enumerate() {
        windows(
            m,
            |x, y, d| {
                Vec3::new(
                    x - 0.113 * (y - 0.88) * smoothstep(-2.2, -5.26, x),
                    y,
                    (wall(x, y) + d) * s,
                )
            },
            -5.26,
            3.04,
            5,
            k,
        );
    }
    windows(m, stern, -1.169, 2.338, 4, 2);
    for i in 0..10 {
        let h = i as f32 * 0.1;
        let point = |h: f32, s: f32| skin(-5.26, h, s) - Vec3::X * 0.027;
        plank(
            m,
            [
                point(h, -1.),
                point(h, 1.),
                point(h + 0.098, 1.),
                point(h + 0.098, -1.),
            ],
            -Vec3::X * 0.079,
            hex(if i % 3 == 0 { 0x53392d } else { 0x674839 }),
            WOOD,
        );
    }
    for z in [-0.67, 0.67] {
        line(
            m,
            &[
                stern(z, -0.05, -0.125),
                stern(z, 0.76, 0.02),
                stern(z, 1.34, 0.11),
            ],
            0.086,
            OAK,
            WOOD,
        );
    }
    // Vertical planks flank the open companionway.
    for k in -8..8 {
        if (-2..2).contains(&k) {
            continue;
        }
        let a = Vec3::new(-2.235, 0.6, k as f32 * 0.13);
        let t = Vec3::Z * 0.125;
        let y = Vec3::Y * 1.64;
        plank(
            m,
            [a, a + t, a + t + y, a + y],
            Vec3::X * 0.071,
            hex(0x6d4a37),
            WOOD,
        );
    }
    for x in [-4.95, -4.25, -3.54, -2.91, -2.35] {
        timber(
            m,
            Vec3::new(x, 2.14, -1.21),
            Vec3::new(x, 2.14, 1.21),
            0.115,
            0.15,
            OAK,
        );
    }
    // Crown of the gallery, stove in above the companionway.
    for j in 0..21 {
        let x = -5.63 + j as f32 * 0.166;
        let end = if (11..=17).contains(&j) {
            rng.range(-0.32, 1.12)
        } else {
            1.21 + 0.13 * smoothstep(-2.13, -5.55, x)
        };
        let roof = |x: f32, z: f32| Vec3::new(x, 2.386 - 0.066 * z * z, z);
        for (a, b) in [(-1.29, -0.52), (-0.52, -0.33), (-0.33, end)] {
            let fall = if b == end && end < 1.1 {
                Vec3::Y * rng.range(0.047, 0.38)
            } else {
                Vec3::ZERO
            };
            plank(
                m,
                [
                    roof(x, a),
                    roof(x + 0.162, a),
                    roof(x + 0.162, b) - fall,
                    roof(x, b) - fall,
                ],
                Vec3::Y * 0.081,
                mul3(hex(0x714936), rng.range(0.58, 1.16)),
                WOOD,
            );
        }
    }
    for s in [-1., 1.] {
        let end = stern(s * 1.14, 2.27, 0.05);
        lantern(m, end);
        for j in 0..7 {
            let x = -5.37 + j as f32 * 0.218;
            let a = Vec3::new(x, 2.29, 1.155 * s);
            let t = Vec3::Y * if j == 6 { 0.134 } else { 0.32 };
            line(m, &[a, a + t], 0.031, OAK, WOOD);
            pin(
                m,
                a + 0.61 * t,
                Vec3::new(0.044, 0.076, 0.044),
                BRASS,
                METAL,
            );
            if j < 5 {
                line(m, &[a + t, a + t + Vec3::X * 0.225], 0.04, BRASS, METAL);
            }
        }
    }
    // Curved broken headboard with a moon inset.
    for j in 0..26 {
        let v = |j: usize| {
            let z = j as f32 * 0.085 - 1.105;
            stern(z, 2.31 + 0.52 * (-3.86 * z * z).exp(), 0.045)
        };
        let (p, q) = (v(j), v(j + 1));
        let d = |a: Vec3| Vec3::new(a.x, 2.278, a.z);
        plank(m, [d(p), d(q), q, p], -Vec3::X * 0.11, hex(0x254750), WOOD);
        line(m, &[p, q], 0.035, GILT, METAL);
    }
    let crescent: Vec<_> = (0..=32)
        .map(|j| {
            let a = lerp(-0.28, PI + 0.28, j as f32 / 32.);
            stern(0.17 * a.cos(), 2.614 - 0.168 * a.sin(), 0.113)
        })
        .collect();
    line(m, &crescent, 0.031, GILT, METAL);
    pin(
        m,
        stern(0., 2.604, 0.114),
        Vec3::splat(0.061),
        0x80ede4,
        GLOW,
    );
}
