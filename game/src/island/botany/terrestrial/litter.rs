//! Debris is placed in small fans and pockets rather than on a fixed grid.
//! These shallow objects are cosmetic and don't obstruct the walking capsule.
use super::*;
use crate::island::upland;
const GROUND_TAG: u64 = 0x4c495454455219;
pub(super) fn pebble(
    m: &mut Mesh,
    p: Vec3,
    n: Vec3,
    span: f32,
    ink: Vec3,
    dir: Vec3,
    stone: bool,
    g: &mut Rng,
) {
    let a = n.cross(dir).normalize_or_zero() * span;
    let b = a.cross(n) * g.range(0.52, 0.94);
    let rise = if stone {
        0.059
    } else {
        span * g.range(0.35, 0.77)
    };
    let start = m.vtx.len() as u32;
    let profile = [
        (-1., -0.76),
        (-0.69, -1.),
        (0.71, -1.),
        (1., -0.63),
        (1., 0.7),
        (0.69, 1.),
        (-0.67, 1.),
        (-1., 0.72),
    ];
    for j in 0..8 {
        let (x, z) = if stone {
            profile[j]
        } else {
            (j as f32 * TAU / 8.).sin_cos()
        };
        let edge = (a * x + b * z) * g.range(0.87, 1.08);
        let face = edge.normalize_or_zero();
        m.v(p + edge - n * rise * 0.61, face, ink * 0.51, 84., 0.51);
        m.v(
            p + edge * 0.9 + n * rise * 0.51,
            (face + n * 0.41).normalize_or_zero(),
            ink * 0.82,
            84.,
            0.85,
        );
        m.v(
            p + edge * 0.74 + n * rise * g.range(0.75, 1.),
            (n + face * 0.25).normalize_or_zero(),
            ink,
            84.,
            1.,
        );
    }
    let middle = m.v(p + n * rise, n, ink * 1.07, 84., 1.);
    for j in 0..8 {
        let l = start + 3 * j;
        let r = start + 3 * ((j + 1) % 8);
        m.quad(l, r, r + 1, l + 1);
        m.quad(l + 1, r + 1, r + 2, l + 2);
        m.tri(l + 2, r + 2, middle);
    }
}
fn drops(m: &mut Mesh, isle: atoll::Island, origin: Vec3, tangent: Vec3, g: &mut Rng) {
    let (u, v) = isle.local(origin);
    let site = sample(isle, u, v);
    let rich = site.forest > 0.44;
    let shrubby = site.habitat == Habitat::Meadow;
    let leaves = g.chance(0.16 + site.forest * 0.66);
    let spread = g.range(0.16, 0.64);
    for _ in 0..(2 + g.below(5)) {
        let q = origin + ray(g.f32() * TAU) * g.f32() * spread;
        let Some((p, n)) = ground(q, 0.44) else {
            continue;
        };
        if n.y < 0.82 || (p.y - terrain::floor(p.x, p.z)).abs() > 0.08 {
            continue;
        }
        if leaves {
            let len = g.range(0.067, 0.21);
            let blade = ray(g.f32() * TAU);
            let along = n.cross(blade).normalize_or_zero();
            let ink = if shrubby {
                flower_ink(isle, u, v) * 0.84
            } else {
                rgb([0x89532a, 0xa27931, 0x775329, 0x6b812a, 0xb88e48][g.below(5)])
            };
            let foot = p - n * 0.004;
            let tip = foot + along * len;
            let end = tip.with_y(terrain::floor(tip.x, tip.z) + 0.009);
            if (tip.y - end.y).abs() < 0.071 {
                canopy::curled(
                    m,
                    foot,
                    end - foot,
                    n.cross(along) * len * 0.30,
                    len * 0.069,
                    ink,
                    BROAD,
                    0.,
                );
            }
        } else {
            let ink = if rich { rgb(0x625844) } else { rgb(0x9b8769) } * g.range(0.63, 1.35);
            let size = 0.021 + g.f32().powi(2) * 0.086;
            pebble(m, p, n, size, ink, tangent + ray(g.f32() * TAU), false, g);
        }
    }
}
fn flagstones(m: &mut Mesh, isle: atoll::Island, g: &mut Rng) {
    // Broken processional road. Keep the surface relief below one boot sole.
    for lane in -1..=1 {
        for i in 0..28 {
            let u = -35.3 + i as f32 * 0.72;
            let v = 28. * upland::sign(isle) + lane as f32 * 0.52;
            if g.chance(0.21 + (u + 29.).abs() * 0.045) {
                continue;
            }
            let offset = isle.point(u + g.sym() * 0.043, v + g.sym() * 0.045, 0.);
            let Some((p, n)) = ground(offset, 3.1) else {
                continue;
            };
            if n.y < 0.92 || (p.y - terrain::floor(p.x, p.z)).abs() > 0.04 {
                continue;
            }
            let ink = rgb(0x988970).lerp(rgb(0x667145), g.f32()) * g.range(0.7, 1.18);
            let dir = isle.b + isle.a * g.sym() * 0.14;
            pebble(m, p - n * 0.019, n, g.range(0.26, 0.34), ink, dir, true, g);
        }
    }
}
pub(super) fn populate(m: &mut Mesh, isle: atoll::Island) {
    let mut g = Rng::new(pass_key(isle, GROUND_TAG, 0));
    flagstones(m, isle, &mut g);
    let count = if world::active().generator >= 8 { 9 } else { 6 };
    for id in 0..count {
        for pts in upland::trail(isle, id).windows(2) {
            let (p, q) = (pts[0], pts[1]);
            let n = (p.distance(q) * 1.34).round() as u32;
            if n == 0 {
                continue;
            }
            let tangent = (isle.a * (q.x - p.x) + isle.b * (q.z - p.z)).normalize_or_zero();
            for _ in 0..n {
                let anchor = p.lerp(q, g.f32());
                let side = if g.chance(0.5) { 1. } else { -1. };
                let shift = side * g.range(0.21, 1.97);
                let root = isle.point(anchor.x, anchor.z, 0.) + Y.cross(tangent) * shift;
                drops(m, isle, root, tangent, &mut g);
            }
        }
    }
}
