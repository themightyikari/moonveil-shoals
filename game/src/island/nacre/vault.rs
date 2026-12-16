//! The inner face and the roof share the same flutes. Both mouths and
//! either side of the skylight have a rolled rim that closes the rock.
use super::*;
pub(super) fn place(m: &mut Mesh, f: &Field) {
    let mut g = Rng::new(f.key ^ 0x70ad1a);
    let side = f.side();
    let phase = g.f32() * TAU;
    let tone = ICE.lerp(AMETHYST, g.range(0.21, 0.69));
    let width = g.range(4.16, 5.37);
    let h = g.range(6.83, 8.4);
    let skylight = g.range(-3.2, 2.6);
    let open = g.range(1.2, 3.9);
    let span = g.range(10.2, 13.1);
    let root = anchored(f.cave);
    let datum = |t: f32| root.y - f.drop * t * 0.024;
    let surface = |t: f32, a: f32, e: f32| {
        let billow = 0.24 * (t * 0.73 + phase + 2.8 * a).cos() + 0.13 * (a * 7. + 0.48 * t).cos();
        let twist = 0.096 * (a * 12. + t * 0.34).sin() + 0.037 * (a * 24. - t * 0.55).cos();
        let d = e + billow + twist;
        let w = width + d + 0.34 * (t * 0.47 + phase).sin();
        let height = h + d + 0.55 * (t * 0.52 + 2. * a).cos();
        f.throat(t).with_y(datum(t) + 1.27)
            + side * (w * a.sin())
            + UP * ((height - 1.27) * a.cos())
    };
    let link = |a: f32| side * a.sin() + UP * a.cos();
    // Open the two mouths obliquely and cut staggered windows overhead.
    for (lo, hi) in [
        (-span, skylight - open * 0.5),
        (skylight + open * 0.5, span),
    ] {
        let point = |u: f32, a: f32, e: f32| {
            let edge = (a * 3.84 + phase).cos() * 0.43 + 0.57 * (a * 1.68 - phase).sin();
            surface(lerp(lo, hi, u) + edge, a, e)
        };
        let n = 64;
        for (depth, sign) in [(0., 1.), (1.52, -1.)] {
            let mut prev = 0;
            for k in 0..=32 {
                let base = m.vtx.len() as u32;
                let u = k as f32 / 32.;
                for j in 0..=n {
                    let a = (j as f32 / n as f32 - 0.5) * 4.51;
                    let p = point(u, a, depth);
                    let tangent = point(u, a + 0.003, depth) - point(u, a - 0.003, depth);
                    let norm = tangent
                        .cross(point(u + 0.003, a, depth) - p)
                        .normalize_or(-link(a))
                        * sign;
                    let band = (a * 12. + 0.34 * p.dot(f.along)).cos();
                    let mineral = (0.51 + 0.41 * band + 0.08 * (7.3 * p.y).sin()).clamp(0., 1.);
                    let col = ROCK.lerp(tone, mineral * if sign > 0. { 0.57 } else { 0.16 });
                    m.v(p, norm, col, 1., if sign > 0. { 0.72 } else { 0.93 });
                    if j > 0 && k > 0 {
                        if sign > 0. {
                            m.quad(prev + j - 1, prev + j, base + j, base + j - 1)
                        } else {
                            m.quad(base + j - 1, base + j, prev + j, prev + j - 1)
                        }
                    }
                    if sign > 0. && k % 3 == 1 && j % 2 == 0 {
                        m.block(point(u, a, 0.76), 0.96);
                    }
                }
                prev = base;
            }
        }
        for u in [0., 1.] {
            sweep(m, 18, 63, 0., |v| {
                let a = (v - 0.5) * 4.51;
                (
                    point(u, a, 0.75),
                    0.88 + 0.134 * (a * 10. + phase).sin(),
                    ROCK.lerp(tone, 0.35),
                    -1.,
                )
            });
            for k in 0..23 {
                let a = (k as f32 / 22. - 0.5) * 3.92 + g.sym() * 0.04;
                let p = point(u, a, g.range(0.47, 1.09)) + f.along * (u - 0.5) * 0.82;
                let r = g.range(0.46, 1.14);
                ellipsoid(
                    m,
                    p,
                    f.along,
                    vec3(r, 1.36 * r, 0.91 * r),
                    ROCK.lerp(tone, g.f32() * 0.42),
                    0.31,
                    -1.,
                    16,
                );
                m.block(p, r * 1.06);
                if g.chance(0.44) {
                    thickets::leaves(m, p + UP * r, 0.89 * r, tone, &mut g);
                }
            }
        }
        // Narrow venation follows the stone into the passage and meanders
        // between hanging colonies. Vary the ornament across the two spans.
        for j in -5..=5 {
            let a = j as f32 * 0.252 + g.sym() * 0.04;
            let hue = tone.lerp(if j % 2 == 0 { ICE } else { BLUSH }, g.range(0.15, 0.72));
            sweep(m, 7, 36, 0., |u| {
                let t =
                    a + 0.14 * (9. * u + phase + 2. * a).sin() + 0.048 * (24. * u + 5. * a).cos();
                (
                    point(u, t, 0.021 + 0.043 * (u * 19. + a * 3.).cos()),
                    0.012 + 0.021 * (PI * u).sin(),
                    hue,
                    0.38,
                )
            });
            for _ in 0..g.below(5) + 2 {
                let u = g.range(0.07, 0.93);
                let theta = a + g.sym() * 0.106;
                let start = point(u, theta, 0.039);
                let dir = (-UP - link(theta) * 0.37 + f.along * g.sym() * 0.18).normalize();
                let len = g.range(0.41, 1.37) * (1. + theta.abs() * 0.71);
                lantern(m, start, dir, len, hue, u * TAU);
            }
        }
        for sign in [-1., 1.] {
            for j in 0..5 {
                let u = 0.09 + 0.2 * j as f32 + g.sym() * 0.052;
                let hollow = point(u, sign * g.range(1.13, 1.51), 0.);
                let r = g.range(0.67, 1.18);
                for k in 0..(1 + g.below(3)) {
                    let p = hollow + UP * (r * 0.39 * k as f32) - side * (r * 0.23 * sign);
                    mantle(
                        m,
                        p,
                        f.along,
                        UP,
                        r * (1. - 0.18 * k as f32),
                        tone.lerp(BLUSH, g.f32()),
                        0.26,
                        phase + u,
                    );
                }
                m.block(hollow - side * (0.43 * r * sign) + UP * 0.47 * r, 0.74 * r);
                if j % 2 == 0 {
                    m.features.push((
                        hollow - side * 0.65 * r * sign + UP * 0.55 * r,
                        -side * sign,
                        r * 0.66,
                        8,
                    ));
                }
                let q = f.throat(lerp(lo, hi, u)) + side * sign * g.range(2.84, 3.79);
                if j % 2 == 0 {
                    thickets::bank(m, q, g.range(0.79, 1.37), tone, -side * sign, &mut g);
                } else {
                    thickets::leaves(m, anchored(q), 0.84, tone, &mut g);
                }
            }
        }
    }
}
