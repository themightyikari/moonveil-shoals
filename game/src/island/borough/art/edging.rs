//! The fire guard and tree edging share the lot journal of the thing
//! they surround, so salvage never leaves an isolated foundation behind.
use super::*;
use std::f32::consts::TAU;

pub(super) fn ring(m: &mut Mesh, a: &Part, fine: bool) {
    let fire = a.k == 39;
    let (sectors, bearing) = plans::round_course(a.k);
    let first = m.vtx.len();
    let mut art = campart::Art { m, fine };
    let r = if fire { 0.624 } else { 0.532 };
    let edge = |i: usize| {
        let (s, c) = (bearing + TAU * (i % sectors) as f32 / sectors as f32).sin_cos();
        vec3(c, 0., s) * r
    };
    let y = Vec3::Y;
    for i in 0..sectors {
        let a = edge(i);
        let b = edge(i + 1);
        if fire {
            // A low octagonal guard, outside the live coals.
            for j in 0..2 {
                let p = y * (0.044 + 0.095 * j as f32);
                art.rod(a + p, b + p, 0.054, vec3(0.26, 0.168, 0.09), 34.);
            }
            art.rod(
                a - y * 0.02,
                a + y * 0.246,
                0.038,
                vec3(0.204, 0.200, 0.173),
                37.,
            );
        } else {
            let patina = if i % 2 == 0 { 1. } else { 0.88 };
            art.beam(
                a + y * 0.085,
                b + y * 0.085,
                0.076,
                0.218,
                vec3(0.45, 0.212, 0.074) * patina,
            );
            for h in [0.02, 0.164] {
                art.rod(
                    a * 1.061 + y * h,
                    b * 1.061 + y * h,
                    0.016,
                    vec3(0.278, 0.364, 0.277),
                    38.,
                );
            }
        }
    }
    for v in &mut art.m.vtx[first..] {
        v.p = a.at(Vec3::from(v.p)).into();
        v.n = rotate(Vec3::from(v.n), a.r).into();
    }
}
