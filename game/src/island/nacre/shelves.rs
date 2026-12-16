//! Stepped, light-gathering colonies anchored into the walls of the cut.
use super::*;
fn terrace(m: &mut Mesh, p: Vec3, front: Vec3, size: f32, height: f32, dye: Vec3, g: &mut Rng) {
    let phase = g.f32() * TAU;
    let side = front.cross(UP);
    let axis = |t: f32| {
        p + UP * (t * height) + size * (front * (0.27 * t) + side * (0.19 * (5. * t + phase).sin()))
    };
    let stone = ROCK.lerp(dye, 0.17);
    let width = |t: f32| size * (0.79 - 0.45 * t + 0.078 * (13. * t + phase).sin());
    for i in 0..5 {
        let t = i as f32 * 0.2;
        let q = axis(t);
        let r = width(t);
        ellipsoid(
            m,
            q,
            front,
            vec3(r * 1.13, height * 0.32, r),
            stone,
            0.23,
            -1.,
            20,
        );
        m.block(q, r * 1.07);
    }
    let count = 2 + g.below(5);
    for i in 0..count {
        let t = (i + 1) as f32 / count as f32;
        let r = size * g.range(0.93, 1.27) * (1.12 - 0.36 * t);
        let q = axis(t) + front * (r * 0.37) + side * (r * g.sym() * 0.42);
        let tint = dye.lerp(if i % 3 == 0 { BLUSH } else { ICE }, g.range(0.13, 0.52));
        let roll = g.range(-0.09, 0.29);
        // A mineral foot supports cantilevered plates on the cliff face.
        ellipsoid(
            m,
            q - front * (0.29 * r) - UP * (0.18 * r),
            front,
            vec3(0.44, 0.42, 0.39) * r,
            stone,
            0.29,
            -1.,
            14,
        );
        let (s, c) = roll.sin_cos();
        mantle(
            m,
            q,
            front * c + UP * s,
            UP * c - front * s,
            r,
            tint,
            g.range(0.13, 0.32),
            phase + t * 3.,
        );
        m.block(q - UP * 0.07 * r, r * 0.45);
        if i % 2 == 0 {
            m.features
                .push((q + front * (r * 0.51) + UP * r * 0.2, front, 0.63 * r, 8));
        }
        for j in 0..3 {
            let start = q + side * r * 0.24 * (j as f32 - 1.) + UP * r * 0.05;
            thickets::leaves(m, start, r * g.range(0.23, 0.51), tint, g);
        }
        for a in [-1.2f32, -0.38, 0.49, 1.22] {
            let edge = q + (side * a.sin() + front * a.cos()) * r * 0.58;
            m.block(edge + UP * (0.12 * r), r * 0.29);
        }
        if i == count - 1 || g.chance(0.32) {
            let root = q + UP * r * 0.052;
            for _ in 0..g.below(5) + 3 {
                let d = radial(g.f32() * TAU);
                let start = root + d * r * g.range(0.06, 0.28);
                lantern(
                    m,
                    start,
                    (UP + d * g.range(0.17, 0.56)).normalize(),
                    r * g.range(0.28, 0.73),
                    tint.lerp(ICE, 0.51),
                    g.f32() * TAU,
                );
            }
        }
    }
}
pub(super) fn place(m: &mut Mesh, f: &Field) {
    let mut g = Rng::new(f.key ^ 0x7901b);
    let hue = AMETHYST.lerp(BLUSH, g.range(0.03, 0.37));
    let mut tide = Rng::new(f.key ^ 0xd7161);
    let hand = if tide.chance(0.5) { 1. } else { -1. };
    let strait = tide.range(-0.3, 1.21);
    let ledge = tide.range(0.84, 1.11);
    let tip = ICE.lerp(vec3(0.95, 0.45, 0.71), tide.f32());
    for sign in [-1., 1.] {
        let front = -f.side() * sign;
        let offset = if sign < 0. { 2. } else { 0. };
        let relief = if sign == hand {
            tide.range(1.18, 1.43)
        } else {
            tide.range(0.64, 0.93)
        };
        let break_at = 1 + tide.below(3);
        for i in 0..5 {
            let t = i as f32 * 5.9 - 13. + offset + g.sym() * 0.88;
            let scale = ledge * g.range(1.51, 2.71);
            let q = f.shelf + f.along * t - front * (g.range(6., 8.6) + 0.38 * scale + strait);
            let height = (relief * g.range(2.13, 6.81)).min(8.45);
            if i == break_at {
                thickets::bank(m, q, 2.64, BLUSH, front, &mut g);
                let at = anchored(q - front * 1.41 + f.along * 1.04);
                crown::fan(
                    m,
                    at,
                    (f.along + front * 0.43).normalize(),
                    tide.range(3.6, 6.84),
                    tip,
                    &mut tide,
                );
            } else {
                terrace(m, anchored(q), front, scale, height, hue, &mut g);
            }
            if i % 2 == 1 && i != break_at {
                let q = anchored(q - front * g.range(3.65, 5.) + f.along * g.sym() * 2.);
                terrace(
                    m,
                    q,
                    front,
                    g.range(1.69, 2.74),
                    (g.range(4.7, 7.65) * relief).min(8.54),
                    hue.lerp(ICE, 0.27),
                    &mut g,
                );
            }
            let p =
                anchored(f.shelf + f.along * (t + g.range(-1., 1.)) - front * g.range(3.55, 5.14));
            thickets::bank(
                m,
                p,
                g.range(1.15, 2.81),
                hue.lerp(ICE, g.f32()),
                front,
                &mut g,
            );
            for j in 0..2 {
                let q = anchored(p + radial(2.4 * j as f32) * 0.37 * j as f32);
                mantle(
                    m,
                    q + UP * 0.08,
                    front,
                    UP,
                    g.range(0.37, 0.89),
                    hue.lerp(ICE, g.f32()),
                    0.53,
                    t,
                );
            }
        }
    }
    let q = f.shelf + f.along * 15.82 + f.side() * hand * 5.52;
    if f.key % 4 >= 2 {
        crown::bridge(
            m,
            q,
            (f.side() * hand - f.along * 0.26).normalize(),
            tide.range(5.18, 7.12),
            tip,
            &mut tide,
        );
    } else {
        crown::fan(
            m,
            anchored(q),
            f.side(),
            tide.range(4.23, 7.69),
            tip,
            &mut tide,
        );
    }
}
