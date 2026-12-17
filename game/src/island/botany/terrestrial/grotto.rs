//! The drips around a shrine support different plants than the dry caves.
//! Lower, flexible growth keeps the route to the water accessible.
use super::*;
use crate::island::{karst, upland};
const GARDEN: u64 = 0x67617264656e19;
fn maidenhair(m: &mut Mesh, p: Vec3, h: f32, side: f32, g: &mut Rng) {
    let phase = g.f32() * TAU;
    let tint = if side > 0. {
        vec3(0.12, 0.64, 0.49)
    } else {
        vec3(0.42, 0.65, 0.19)
    };
    for k in 0..7 {
        let d = ray(phase + (k as f32) * GOLD);
        let blade = d.cross(Y);
        let height = h * g.range(0.48, 1.13);
        let end = p + (d * g.range(0.47, 1.08) + Y * g.range(0.49, 1.)) * height;
        let sag = height * 0.34;
        let colour = tint * g.range(0.7, 1.25);
        let arc = |t: f32| p.lerp(end, t) + Y * (4. * sag * t * (1. - t));
        for i in 0..5 {
            let t = i as f32 * 0.2;
            lamina(
                m,
                arc(t),
                arc(t + 0.2) - arc(t),
                blade * h * 0.01,
                0.,
                colour * 0.67,
                NEEDLE,
                0.035,
            );
            if i > 0 {
                let span = height * (0.32 - 0.16 * t);
                for sign in [-1., 1.] {
                    let root = arc(t + sign * 0.037);
                    let tip = (d * 0.51 + blade * sign - Y * (0.15 + t * 0.28)) * span;
                    lamina(
                        m,
                        root,
                        tip,
                        d * span * 0.64,
                        span * 0.18,
                        colour * (0.72 + t * 0.42),
                        BROAD,
                        0.077,
                    );
                }
            }
        }
        lamina(
            m,
            arc(0.94),
            (d - Y * 0.43) * height * 0.22,
            blade * height * 0.16,
            0.03,
            colour,
            BROAD,
            0.071,
        );
    }
}
fn shrine(m: &mut Mesh, isle: atoll::Island, sign: f32, g: &mut Rng) {
    let v = sign * 26.4;
    let centre = karst::axis(isle, v);
    for dir in [-1., 1.] {
        for &(u, d, n) in &[
            (3.9, -1.84, 6),
            (5.7, 0.78, 7),
            (2.7, 2.17, 4),
            (5.94, -3.5, 5),
            (4.63, 4.15, 6),
            (3.66, -9.08, 4),
        ] {
            let radius = g.range(0.52, 1.05);
            for j in 0..n {
                let theta = g.f32() * TAU;
                let off = g.f32() * radius;
                let du = (u + off * theta.cos()).max(2.4);
                let dv = d + off * theta.sin();
                if (du - 3.78).abs() < 1.52 && dv.abs() < 1.42 {
                    continue;
                }
                let q = isle.point(centre + du * dir, v + dv * sign, 0.);
                let y = terrain::floor(q.x, q.z);
                if !(1.82..2.36).contains(&y) {
                    continue;
                }
                let p = q.with_y(y - 0.04);
                let h = g.range(0.31, 0.92) * (1. - off * 0.42);
                if j < 2 {
                    maidenhair(m, p, h, sign, g)
                } else if j == 2 || j == 3 {
                    let top = p + Y * h * 0.97;
                    let c = if sign > 0. {
                        vec3(0.45, 0.88, 1.)
                    } else {
                        vec3(1., 0.66, 0.19)
                    };
                    ribbon(
                        m,
                        p,
                        top,
                        isle.a * 0.014,
                        isle.b * 0.035,
                        vec3(0.38, 0.59, 0.22),
                        0.104,
                    );
                    flower(m, top, h * 0.194, c, theta);
                    flower(
                        m,
                        top - Y * h * 0.22 + isle.b * 0.028,
                        h * 0.13,
                        c,
                        theta + 1.8,
                    );
                } else {
                    tussock(m, p, h * 0.71, vec3(0.25, 0.51, 0.17), g);
                }
            }
        }
    }
}
// Each pair of wings has its own veins and margin. The GPU animates
// the wing joint independently of the flight between two flower heads.
fn butterfly(m: &mut Mesh, p: Vec3, tint: Vec3, seed: f32, r: f32) {
    let black = vec3(0.076, 0.052, 0.12);
    for side in [-1., 1.] {
        for lobe in 0..2 {
            let wing = if lobe == 0 {
                [
                    (0.06, 0.24),
                    (0.61, 0.63),
                    (0.96, 0.72),
                    (1., 0.56),
                    (0.95, 0.18),
                    (0.83, -0.06),
                    (0.06, -0.11),
                ]
            } else {
                [
                    (0.06, 0.06),
                    (0.81, 0.),
                    (0.86, -0.27),
                    (0.62, -0.56),
                    (0.35, -0.72),
                    (0.19, -0.5),
                    (0.03, -0.14),
                ]
            };
            let center = if lobe == 0 {
                (0.39, 0.19)
            } else {
                (0.36, -0.26)
            };
            let mut mark = |xy: (f32, f32), colour: Vec3| {
                let pos = p + vec3(side * xy.0, lobe as f32 * 0.02, xy.1) * r;
                let id = m.v(pos, Y, colour, 83., 1.);
                m.motion([p.x, p.z, seed, side]);
                id
            };
            let id = mark(center, tint * 0.46);
            for i in 0..=wing.len() {
                let (x, z) = wing[i % wing.len()];
                mark(
                    (0.84 * x + 0.16 * center.0, 0.84 * z + 0.16 * center.1),
                    tint * (0.76 + 0.26 * (i % 2) as f32),
                );
                mark((x, z), black);
            }
            for i in 0..wing.len() as u32 {
                let j = id + 1 + 2 * i;
                m.tri(id, j, j + 2);
                m.quad(j, j + 1, j + 3, j + 2);
            }
        }
    }
}

// Anchor a train of leaves on the lip, with rain-fed shoots hanging
// toward the chamber below. All joints and leaves agree on the bend at
// their shared height. The camera can cross the thinnest strands.
fn vine(m: &mut Mesh, p: Vec3, out: Vec3, length: f32, ink: Vec3, floral: bool, g: &mut Rng) {
    let begin = m.vtx.len();
    let side = out.cross(Y);
    let wave = g.f32() * TAU;
    let dir = g.sym();
    let span = g.range(1.15, 1.56);
    let ledge = p + out * span + side * 0.17 * dir;
    let end = ledge - Y * 0.33;
    let start = p + out * span * 0.47 + Y * 0.14;
    ribbon(m, p, start, side * 0.036, Y * 0.024, ink, 0.);
    ribbon(m, start, ledge, side * 0.033, Y * 0.08, ink, 0.);
    ribbon(m, ledge, end, side * 0.026, out * 0.053, ink, 0.);
    let path = |t: f32| {
        let twist = (t * 10. + wave).sin();
        end + side * t * (dir * 0.36 + 0.19 * twist) + out * t * (0.094 + 0.17 * (t * 17.).cos())
            - Y * length * t
    };
    let count = (length * 3.9).ceil().clamp(4., 23.) as usize;
    let width = g.range(0.14, 0.29);
    for k in 0..count {
        let t = k as f32 / count as f32;
        let a = path(t);
        let b = path((k + 1) as f32 / count as f32);
        let color = ink.lerp(rgb(0x82ae55), 0.22 + 0.42 * t) * g.range(0.74, 1.23);
        let r = 0.024 - 0.016 * t;
        ribbon(m, a, b, side * r, Vec3::ZERO, color, 0.12);
        if g.chance(0.14 + t * 0.21) {
            continue;
        }
        let leaf = width * (1. - 0.54 * t);
        for sign in [-1., 1.] {
            let foot = a.lerp(b, 0.44 + sign * 0.27);
            let delta = (side * sign + out * g.range(0.25, 0.71) - Y * g.range(0.24, 1.21)) * leaf;
            lamina(
                m,
                foot,
                delta,
                (Y + out * 0.35) * leaf * 0.41,
                leaf * 0.14,
                color,
                BROAD,
                0.14,
            );
        }
        if floral && k == count / 3 {
            let bud = a + out * 0.17;
            ribbon(m, a, bud, side * 0.012, Vec3::ZERO, color, 0.15);
            flower(m, bud, 0.126, rgb(0xff8464), wave);
        }
    }
    for v in &mut m.vtx[begin..] {
        v.aux = ((p.y - v.p[1]) / length).clamp(0., 1.) * 0.42;
    }
}

// Trace the implicit limestone rim from each opening, then project
// onto the same triangles as the walkable surface. A failed projection
// omits that strand rather than hanging a vine from empty air.
fn canopies(m: &mut Mesh, isle: atoll::Island) {
    let first = m.vtx.len();
    let d = upland::sign(isle);
    let mut g = Rng::new(pass_key(isle, GARDEN, 8));
    for opening in 0..5 {
        let v = match opening {
            0 => 22.5 * d,
            1 => -34.4 * d,
            2 => -20.3 * d,
            3 => -11.2 * d,
            _ => isle.stream(34.9 + 1.8 * isle.phase.cos()),
        };
        let u = match opening {
            2 => karst::west_axis(isle, v) - 0.25,
            3 => -29.3,
            4 => 34.9 + 1.8 * isle.phase.cos(),
            _ => karst::west_axis(isle, v),
        };
        let ring = opening > 1;
        let centre = isle.point(u, v, 0.);
        for j in 0..if ring { 5 } else { 6 } {
            let side = if j % 2 == 0 { 1. } else { -1. };
            let dir = if ring {
                ray(isle.phase + j as f32 * GOLD + g.sym() * 0.33)
            } else {
                isle.b * d * if opening == 0 { 1. } else { -1. }
            };
            let tangent = dir.cross(Y);
            let offset = if ring {
                0.
            } else {
                side * (3.35 + (j / 2) as f32 * 0.69)
            };
            let width = g.range(0.32, 0.71);
            let wet = rgb(0x287946).lerp(rgb(0x82a843), g.f32() * 0.69);
            let length = g.range(3.6, 7.9);
            for k in 0..5 {
                if m.vtx.len() - first > 55_000 {
                    return;
                }
                let position = offset + width * (k as f32 * 0.43 - 1.);
                let p = centre + tangent * position;
                let sample = |q| {
                    let (x, z) = isle.local(q);
                    karst::roof(isle, x, z)
                };
                let mut inside = p - dir * 4.4;
                let mut outside = p + dir * 4.4;
                if ring {
                    inside = p + dir * 5.1;
                    outside = p;
                }
                if sample(inside) < 0.78 || sample(outside) > 0.02 {
                    continue;
                }
                for _ in 0..7 {
                    let q = inside.lerp(outside, 0.5);
                    if sample(q) > 0. {
                        inside = q;
                    } else {
                        outside = q;
                    }
                }
                let out = if ring { -dir } else { dir };
                let root = inside - out * 0.67;
                let (x, z) = isle.local(root);
                if sample(root) < 0.15 || (!ring && (x - karst::west_axis(isle, z)).abs() < 2.57) {
                    continue;
                }
                let y = terrain::height(root.x, root.z);
                let foot = terrain::floor(root.x, root.z);
                if y < 5.1 || y < foot + 3.7 {
                    continue;
                }
                let end = outside + out * 0.71;
                let lower = terrain::height(end.x, end.z);
                let headroom = (y - lower.max(0.) - 3.57).min(8.1);
                let extent = (length * g.range(0.42, 1.04)).min(headroom);
                if extent < 1.09 {
                    continue;
                }
                let base = root.with_y(y - 0.105);
                vine(m, base, out, extent, wet, g.chance(0.24), &mut g);
                if k == 2 {
                    maidenhair(m, base, g.range(0.79, 1.18), side, &mut g);
                }
            }
        }
    }
}

pub(super) fn populate(m: &mut Mesh, spec: world::Spec) {
    for isle in atoll::islands_for(spec.seed, spec.generator) {
        if spec.generator >= 9 {
            canopies(m, isle);
        }
        let mut g = Rng::new(pass_key(isle, GARDEN, 0));
        for d in [-1., 1.] {
            shrine(m, isle, d, &mut g);
        }
        let mut g = Rng::new(pass_key(isle, GARDEN, 1));
        let trail = upland::trail(isle, 0);
        for _ in 0..22 {
            let q = if spec.generator >= 8 {
                let centre = match g.below(6) {
                    0 => upland::anchor(isle, 4),
                    1 | 2 => upland::anchor(isle, 1),
                    _ => trail[2].lerp(trail[3], g.f32() * 0.68),
                };
                centre + ray(TAU * g.f32()) * g.range(1., 8.)
            } else {
                trail[1 + g.below(4)] + vec3(g.range(-3.2, 3.2), 0., g.range(-4., 4.))
            };
            let base = upland::standing(isle, q);
            let p = base.with_y(base.y - g.range(0.19, 0.79));
            if p.y < 2. || p.y > if spec.generator >= 8 { 39. } else { 10. } {
                continue;
            }
            let tint = [
                vec3(0.19, 0.81, 1.),
                vec3(1., 0.54, 0.08),
                vec3(0.98, 0.93, 0.72),
            ][g.below(3)];
            butterfly(m, p, tint, g.range(0., 129.), g.range(0.052, 0.095));
        }
    }
}
