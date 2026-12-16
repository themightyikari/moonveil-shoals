//! Small mineral bridges and the tall colonies on their exposed edges.
use super::*;

// A linked fan of swelling branches with short new growth at the rim.
// The split angles and branch lengths are local to each stand.
pub(super) fn fan(m: &mut Mesh, p: Vec3, span: Vec3, h: f32, tint: Vec3, g: &mut Rng) {
    let away = UP.cross(span);
    let count = 8 + g.below(6);
    let phase = g.f32() * TAU;
    let drift = g.sym() * 0.28;
    let base = m.vtx.len();
    for j in 0..count {
        let across = (2. * j as f32 / (count - 1) as f32 - 1.) * 0.73;
        let reach = h * g.range(0.76, 1.16) * (1. - 0.42 * across.abs());
        let bend = g.sym() * 0.18;
        let stalk = |t: f32| {
            let flare =
                across * t * (1.27 - 0.53 * t) + 0.024 * t * (11. * t + 6. * across + phase).cos();
            p + span * (h * flare) + t * (UP * reach + away * h * (drift * t + bend * t))
        };
        let bright = tint.lerp(PEARL_WHITE, g.range(0.11, 0.51));
        sweep(m, 7, 13, 0., |t| {
            (
                stalk(t),
                h * (0.039 - 0.031 * t),
                ROCK.lerp(bright, t),
                0.041 + 0.54 * t * t * t,
            )
        });
        for k in 0..6 {
            let t = 0.29 + k as f32 * 0.116 + g.sym() * 0.058;
            let start = stalk(t);
            let dir = (span * (0.16 + 0.41 * g.sym()) + UP * 0.74 + away * bend).normalize();
            let w = g.range(0.085, 0.237) * h;
            sweep(m, 5, 6, 0., |v| {
                let point = start + w * v * (dir + UP * 0.35 * v);
                (
                    point,
                    h * (0.011 + 0.003 * (v * 4.).cos()),
                    tint.lerp(bright, v),
                    0.13 + 0.51 * v * v,
                )
            });
            if j % 3 == 0 && k % 2 == 1 {
                let end = start + w * (dir + UP * 0.35);
                ellipsoid(m, end, span, Vec3::splat(h * 0.016), bright, 0.11, 0.48, 8);
            }
        }
    }
    for v in &mut m.vtx[base..] {
        v.motion[0] = 0.02 * h * ramp(0.03, h, v.p[1] - p.y);
    }
    m.features.push((p + UP * 0.56 * h, away, 0.38 * h, 8));
    m.block(p + UP * 0.17 * h, 0.18 * h);
}

pub(super) fn bridge(m: &mut Mesh, p: Vec3, span: Vec3, h: f32, light: Vec3, g: &mut Rng) {
    let side = UP.cross(span);
    let half = g.range(2.83, 3.65);
    let start = anchored(p - span * half) - UP * 0.57;
    let end = anchored(p + span * half) - UP * 0.57;
    let phase = g.f32() * TAU;
    let peak = g.range(0.17, 0.55);
    let arch = |t: f32| {
        let angle = t * PI;
        start.lerp(end, 0.5 - 0.5 * angle.cos())
            + UP * h * angle.sin()
            + side * peak * (angle * 2.7 + phase).cos()
    };
    let rock = ROCK.lerp(light, 0.19);
    sweep(m, 16, 42, 0., |t| {
        let r = 0.71 + 0.16 * (t * 25. + phase).cos() + 0.62 * (1. - (PI * t).sin());
        (arch(t), r, rock, -1.)
    });
    for j in 0..23 {
        let t = (j as f32 + g.f32()) / 23.;
        let q = arch(t);
        let r = g.range(0.68, 1.14) + 0.49 * (1. - (PI * t).sin());
        ellipsoid(m, q, side, r * vec3(0.98, 1.28, 0.89), rock, 0.32, -1., 14);
        m.block(q, r * 1.03);
        if t > 0.25 && t < 0.79 && g.chance(0.73) {
            let dir = (-UP + side * g.sym() * 0.18).normalize();
            lantern(
                m,
                q - UP * (0.89 * r),
                dir,
                g.range(0.68, 1.64),
                light,
                g.f32() * TAU,
            );
        }
        if j % 3 == 0 {
            let hue = light.lerp(AMETHYST, g.f32() * 0.57);
            let stem = q + side * (r * 0.62);
            mantle(m, stem, side, UP, 0.97 * r, hue, 0.19, phase + t);
            thickets::leaves(m, stem - UP * 0.09, g.range(0.76, 1.36), hue, g);
        }
    }
    let y = arch(g.range(0.28, 0.63)) + UP * 0.69;
    fan(m, y, span, g.range(1.58, 2.81), light, g);
}
