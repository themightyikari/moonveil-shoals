//! Seeded bottom dwellers. Spawn only after the complete local collision
//! index exists. They yield the right of way to swimmers and add no barriers.
use super::super::{clearance, ember, habitat};
use super::*;
use glam::{vec3 as v, Mat3};
mod court;
mod swash;
pub(in crate::island) use court::encounter;

const WALKER: f32 = 13.;
pub(in crate::island) fn guard(id: usize) -> f32 {
    if matches!(id, 0 | 4 | 6) {
        2.32
    } else {
        1.91
    }
}

// Palette and body plan from the seven shoreline residents. Swimmers carry
// their paddles, rock crabs their larger claw, and lobsters a segmented fan.
pub(in crate::island) fn animal(m: &mut Mesh, id: usize, individual: u64) {
    // Variation belongs to a resident. It survives tile reloads and
    // never consumes any of the random numbers used for placement.
    let morph = (individual % 5) as usize;
    let phase = ((individual >> 8) & 255) as f32 / 255. * TAU;
    let swimming_crab = [
        (0xd48a2d, 0xffedaa, 0x937345),
        (0x39799a, 0xffeabc, 0x49a1ac),
        (0xcb9d7c, 0xffebbb, 0x8e4837),
        (0xdd5133, 0xffdbbd, 0xe0964d),
        (0x993845, 0xfcd98f, 0x986557),
    ][morph];
    let (coat, light, belly) = [
        (0xbb84d9, 0x9fdaad, 0x84579e),
        swimming_crab,
        (0x998446, 0xf3b254, 0x607330),
        (0x9f3131, 0xffad45, 0xff5f19),
        (0xf46a1d, 0xffdf89, 0x1caca7),
        (0xe4d6bb, 0xffde8b, 0xd69977),
        (0x285cc3, 0xffbd56, 0x40a7bf),
    ][id];
    let (coat, light, belly) = (rgb(coat), rgb(light), rgb(belly));
    // A coastline still has a characteristic colour, with both newly
    // moulted and older, heavily marked residents living alongside it.
    let coat = if id == 1 {
        coat
    } else {
        match morph {
            1 => coat.lerp(belly, 0.55),
            2 => coat.lerp(light, 0.34),
            3 => coat.lerp(rgb(0xe97032), 0.48),
            4 => coat.lerp(rgb(0x24aba3), 0.31),
            _ => coat,
        }
    };
    let shell = coat * 0.33;
    let lobster = matches!(id, 0 | 4 | 6);
    let (w, l, h) = if lobster {
        (0.31, 0.46, 0.305)
    } else {
        (if id == 2 { 0.36 } else { 0.46 }, 0.326, 0.315)
    };
    let c = v(0., h, 0.);
    let ball = |m: &mut Mesh, p: Vec3, r: Vec3, col: Vec3, tag: f32, sides: u32| {
        let k = m.vtx.len() as u32;
        let rows = sides / 2;
        for a in 0..=rows {
            let t = (a as f32 / rows as f32 - 0.5) * PI;
            for b in 0..sides {
                let angle = TAU * b as f32 / sides as f32;
                let d = ray(angle) * t.cos() + Y * t.sin();
                let mut vertex = r * d;
                let mut tint = col * (0.80 + 0.22 * d.y);
                let mut normal = (d / r).normalize();
                if sides >= 22 {
                    // Carapace ridges, saddle grooves and pale dorsal speckles.
                    let q = (d.x.abs() - 0.34 - 0.14 * d.z).abs();
                    let groove = (-q * q * 133.).exp();
                    vertex.x *= 1. + 0.12 * (-42. * (d.y - 0.13).powi(2)).exp() - 0.095 * d.z;
                    vertex.y -= 0.026 * d.y * groove;
                    normal = (normal
                        - Vec3::X
                            * d.x.signum()
                            * (d.x.abs() - 0.34 - 0.14 * d.z)
                            * groove
                            * d.y
                            * 6.)
                        .normalize();
                    tint *= 1. - 0.58 * groove;
                    if a > rows / 2 && (b * 3 + a * 7) % 11 == 3 {
                        tint = tint.lerp(light, 0.27);
                    }
                    if d.y > 0. {
                        let lobe = (phase + 4.7 * d.z + 2.8 * d.x.abs()).sin();
                        let line = (11. * d.x.abs() + 3.1 * d.z + 1.57 * lobe).cos();
                        tint *= 1.04 + 0.18 * line;
                        if morph % 2 == 1 {
                            tint = tint.lerp(light, 0.68 * line.max(0.).powi(4));
                        } else if morph == 2 || morph == 4 {
                            let band = (phase + 13. * d.z + 2. * d.x.abs()).cos();
                            tint = tint.lerp(belly, 0.61 * band.max(0.).powi(2));
                        }
                    }
                }
                let i = m.v(p + vertex, normal, tint, WALKER, tag);
                if a > 0 {
                    let j = k + a * sides + (b + 1) % sides;
                    m.quad(i - sides, i, j, j - sides);
                }
            }
        }
    };
    ball(m, c, v(w, 0.186, l), coat, 0., 28);
    ball(
        m,
        c - Y * 0.067,
        v(w * 1.03, 0.143, l * 1.02),
        belly,
        0.,
        10,
    );
    let bone = |m: &mut Mesh,
                a: Vec3,
                b: Vec3,
                ra: f32,
                rb: f32,
                ca: Vec3,
                cb: Vec3,
                start: f32,
                end: f32| {
        let k = m.vtx.len();
        let leg = ra > 0.030 && start.abs() >= 1. && start.abs() < 4.;
        if leg {
            let arch = Y * 0.108 * a.distance(b);
            pipe(m, 8, WALKER, 4, |t| {
                let at = a.lerp(b, t) + arch * (4. * t * (1. - t));
                let radius =
                    (ra + (rb - ra) * t) * (0.87 + 0.21 * (t * PI).sin() + 0.18 * (t * TAU).sin());
                let pigment = ca.lerp(cb, t);
                let color = if t == 0.25 {
                    pigment.lerp(light, 0.37)
                } else if t > 0.99 {
                    pigment * 0.53
                } else {
                    pigment
                };
                (at, radius, color, 0.)
            });
        } else {
            twig(m, a, b, ra, rb, ca, cb, WALKER);
        }
        for point in &mut m.vtx[k..] {
            let f = ((Vec3::from(point.p) - a).dot(b - a) / (b - a).length_squared()).clamp(0., 1.);
            point.aux = start + (end - start) * f;
        }
    };
    if lobster {
        for j in 0..6 {
            let f = j as f32 / 5.;
            let p = c + v(0., -0.134 * f, -0.33 - 0.53 * f);
            ball(
                m,
                p,
                v(0.24 - 0.093 * f, 0.155 - 0.05 * f, 0.108),
                if j % 2 == 0 { coat } else { belly },
                7. + 0.75 * f,
                10,
            );
            ball(
                m,
                p - Vec3::Z * 0.052,
                v(0.22 - 0.09 * f, 0.149 - 0.05 * f, 0.034),
                light,
                7. + 0.75 * f,
                8,
            );
        }
        for j in -2..=2 {
            let q = j as f32;
            ball(
                m,
                v(q * 0.086, 0.134, -1.02 + q.abs() * 0.04),
                v(0.085, 0.045, 0.184),
                coat,
                7.9,
                8,
            );
        }
    }
    for s in [-1., 1.] {
        if id == 1 {
            for i in 0..8 + (individual >> 16) % 9 {
                let a = i as f32 * GOLD + phase;
                let x = 0.48 + a.sin() * 0.32;
                let z = a.cos() * 0.56;
                let y = (1.0 - x * x - z * z).sqrt();
                let p = c + v(s * w * x * (1. - 0.095 * z), 0.186 * y, l * z);
                let r = 0.011 + 0.015 * (3.7 * a).cos().abs();
                ball(m, p, v(r, 0.011, r * 0.78), light, 0., 6);
            }
        }
        let eye = c + v(s * 0.215, 0.149, l * 0.947);
        bone(
            m,
            c + v(s * 0.11, 0., l * 0.51),
            eye,
            0.055,
            0.034,
            coat,
            belly,
            s * 6.,
            s * 6.94,
        );
        ball(
            m,
            eye - Y * 0.033,
            v(0.055, 0.039, 0.047),
            belly,
            s * 6.94,
            10,
        );
        ball(m, eye, v(0.044, 0.042, 0.045), rgb(0x130e18), s * 6.94, 12);
        ball(
            m,
            eye + v(0.011, 0.022, 0.036),
            Vec3::splat(0.008),
            rgb(0xfffff3),
            s * 6.94,
            6,
        );
        for j in 0..4 {
            let f = j as f32 / 3.;
            let hip = v(s * w * 0.65, h - 0.06, l * (0.51 - 1.17 * f));
            let knee = v(s * (w + 0.194), h + 0.063 * (PI * f).sin(), 0.31 - 0.68 * f);
            let ankle = v(s * (w + 0.329), 0.118, 0.41 - 0.9 * f);
            let foot = v(s * (w + 0.392), -0.014, 0.5 - 1.07 * f);
            let a = if (j % 2 == 0) == (s < 0.) { 1. } else { 2. };
            bone(m, hip, knee, 0.054, 0.042, coat, belly, a, a + 0.33);
            ball(m, knee, Vec3::splat(0.048), shell, a + 0.33, 8);
            ball(m, ankle, Vec3::splat(0.027), belly, a + 0.9, 6);
            bone(m, knee, ankle, 0.038, 0.026, coat, light, a + 0.33, a + 0.9);
            bone(
                m,
                ankle,
                foot,
                0.026,
                0.004,
                belly,
                shell,
                a + 0.9,
                a + 0.97,
            );
            if id == 1 && j == 3 {
                ball(m, ankle, v(0.084, 0.039, 0.123), coat, a + 0.9, 8);
            }
        }
        let size = match id {
            0 => 0.82,
            1 => 1.0 + 0.16 * (phase + s * 1.33).sin(),
            3 => {
                if s > 0. {
                    1.27
                } else {
                    0.98
                }
            }
            4 => 0.57,
            6 if s < 0. => 1.48,
            _ => {
                if s < 0. {
                    0.94
                } else {
                    1.07
                }
            }
        };
        let root = v(s * w * 0.52, h, 0.16);
        let elbow = v(s * (w + 0.23), 0.31, 0.25);
        let hand = v(s * (w + 0.111), 0.295, if lobster { 0.704 } else { 0.641 });
        bone(m, root, elbow, 0.061, 0.072, belly, coat, s * 3., s * 3.42);
        bone(
            m,
            elbow,
            hand,
            0.078,
            0.061,
            coat,
            light,
            s * 3.42,
            s * 3.91,
        );
        ball(m, elbow, Vec3::splat(0.073), coat * 0.62, s * 3.42, 10);
        ball(m, hand, v(0.122, 0.108, 0.187) * size, coat, s * 3.91, 16);
        if id == 5 {
            // Furry chelae on the pale vent crabs. The bristles share
            // the arm's joint weights rather than trailing behind.
            for i in 0..15 {
                let f = i as f32 / 15.;
                let a = elbow.lerp(hand, f) + Y * (0.032 * 4. * f * (1. - f));
                let tip = a + v(
                    s * (0.057 + 0.031 * (27. * f).sin()),
                    0.13 + 0.036 * (16. * f).sin(),
                    -0.071,
                );
                let tag = s * (3.42 + 0.49 * f);
                bone(m, a, tip, 0.027, 0.005, belly, coat, tag, tag);
            }
        }
        for j in [0., 1.] {
            let base = hand + v(-s * 0.01, (j - 0.5) * 0.108, 0.081) * size;
            let tip = hand + v(-s * 0.096, (j - 0.5) * 0.055, 0.298) * size;
            let bend = base.lerp(tip, 0.56) + v(s * 0.021, (j - 0.5) * 0.046, 0.) * size;
            let tag = |t: f32| s * if j == 0. { 3.91 } else { 5. + t * 0.96 };
            bone(
                m,
                base,
                bend,
                0.067 * size,
                0.034 * size,
                coat,
                belly,
                tag(0.),
                tag(0.56),
            );
            bone(
                m,
                bend,
                tip,
                0.034 * size,
                0.007 * size,
                belly,
                light,
                tag(0.56),
                tag(1.),
            );
        }
        // The two long feelers sweep independently above the claws.
        let a = c + v(0.063 * s, 0.04, l * 0.85);
        let b = a + v(0.087 * s, 0.136, 0.274);
        let d = a + if lobster {
            v(0.69 * s, 0.34, 0.99)
        } else {
            v(0.086 * s, 0.135, 0.47)
        };
        bone(m, a, b, 0.021, 0.013, belly, light, s * 4., s * 4.3);
        let steps = if lobster { 7 } else { 2 };
        let arc = |t: f32| {
            b.lerp(d, t) + v(s * 0.13, if lobster { 0.41 } else { 0.078 }, 0.) * t * (1. - t)
        };
        for k in 0..steps {
            let f = k as f32 / steps as f32;
            let t = (k + 1) as f32 / steps as f32;
            let pigment = if lobster && k % 2 == 0 { belly } else { light };
            bone(
                m,
                arc(f),
                arc(t),
                0.014 - f * 0.01,
                0.014 - t * 0.01,
                pigment,
                pigment,
                s * (4.3 + 0.64 * f),
                s * (4.3 + 0.64 * t),
            );
        }
        for j in 0..5 {
            let f = j as f32 / 4.;
            let k = (f - 0.5) * 1.44;
            let p = c + v(s * w * k.cos(), 0.027, l * k.sin());
            let tuft = if id == 2 {
                0.095 + 0.106 * (f * 9.1 + s * 0.95).cos().abs()
            } else {
                0.066
            };
            bone(
                m,
                p * 0.90,
                p + v(s * 0.072, tuft, -0.04),
                0.042,
                0.004,
                coat,
                light,
                0.,
                0.,
            );
            if id == 2 {
                let stalk = p + v(s * 0.072, tuft, -0.04);
                let c = if j % 2 == 0 {
                    rgb(0x437533)
                } else {
                    rgb(0x809a32)
                };
                let lean = v(-0.07 * s, 0.107 + 0.041 * (15. * f + s).sin(), -0.079);
                ball(m, stalk, v(0.045, 0.071, 0.031), c, 0., 6);
                bone(
                    m,
                    stalk,
                    stalk + lean,
                    0.036,
                    0.011,
                    c,
                    c.lerp(light, 0.4),
                    0.,
                    0.,
                );
                for i in [-1., 1.] {
                    let root = stalk + lean * (0.27 + 0.19 * i);
                    bone(
                        m,
                        root,
                        root + v(i * 0.075, 0.085, -0.012),
                        0.026,
                        0.007,
                        c,
                        c * 1.36,
                        0.,
                        0.,
                    );
                }
            }
        }
    }
}

// The same calcified body carries short lower spines and longer
// brightly tipped guard spines. Anchor the test a little below the rock skin.
fn urchin(m: &mut Mesh, p: Vec3, n: Vec3, r: f32, id: usize, g: &mut Rng) {
    let (a, b) = [
        (0x472a8c, 0xd090ff),
        (0x68133c, 0xff9348),
        (0x42145d, 0xe3afeb),
        (0x6c1025, 0xff9228),
        (0x162950, 0x57dbbb),
        (0x341364, 0x57ddff),
        (0x752742, 0xf08b4b),
    ][id];
    let coat = rgb(a);
    let tip = rgb(b);
    let u = n.any_orthonormal_vector();
    let v = n.cross(u);
    let phase = TAU * g.f32();
    let base = p + n * r * 0.26;
    let ring = |t: f32| u * t.cos() + v * t.sin();
    // Ribbed central dome, five ambulacral bands.
    let start = m.vtx.len() as u32;
    for j in 0..5 {
        let y = 0.38 * j as f32 - 0.53;
        for k in 0..15 {
            let a = phase + TAU * k as f32 / 15.;
            let d = ring(a) * (1. - y * y).sqrt() + n * y;
            let col = if k % 3 == 0 {
                coat.lerp(tip, 0.26)
            } else {
                coat
            };
            let idx = m.v(base + d * r * 0.54, d, col, SHELL, 0.6 + 0.31 * y);
            if j > 0 {
                let next = start + 15 * j + (k + 1) % 15;
                m.quad(idx - 15, next - 15, next, idx);
            }
        }
    }
    let crown = m.v(base + n * r * 0.54, n, tip, SHELL, 0.88);
    for k in 0..15 {
        m.tri(start + 60 + k, start + 60 + (k + 1) % 15, crown);
    }
    for j in 0..52 {
        let y = (j as f32 + 0.43) / 52.;
        let ray = ring(phase + GOLD * j as f32);
        let d = ray * (1. - y * y).sqrt() + n * y;
        let reach = g.range(0.78, 1.08);
        let end = base + d * r * reach;
        let root = base + d * r * 0.44;
        let tangent = d.cross(n).normalize();
        let side = d.cross(tangent);
        let foot = m.vtx.len() as u32;
        let c = if j % 4 == 0 {
            tip
        } else {
            coat.lerp(tip, 0.42)
        };
        // Calcified, pale collars at each socket give way to a darker
        // taper. Preserve the same tips and seeded clearance envelope.
        let sides = if j % 4 == 0 { 6 } else { 4 };
        for (band, (t, radius, pigment)) in [
            (0., 0.052, coat * 0.71),
            (0.19, 0.046, coat.lerp(tip, 0.51)),
            (0.29, 0.031, coat * 0.81),
            (0.77, 0.013, coat.lerp(c, 0.81)),
        ]
        .into_iter()
        .enumerate()
        {
            for k in 0..sides {
                let angle = TAU * k as f32 / sides as f32;
                let out = tangent * angle.sin() + side * angle.cos();
                let at = root.lerp(end, t) + out * r * radius;
                let idx = m.v(
                    at,
                    (out + d * 0.11).normalize(),
                    pigment,
                    SHELL,
                    0.55 + 0.34 * t,
                );
                if band > 0 {
                    let next = idx - k + (k + 1) % sides;
                    m.quad(idx - sides, next - sides, next, idx);
                }
            }
        }
        let point = m.v(end, d, c, SHELL, 0.89);
        let crown = foot + sides * 3;
        for k in 0..sides {
            m.tri(crown + k, crown + (k + 1) % sides, point);
        }
    }
}

// A cushion star spreads down the tangent plane of a reef face. The ivory
// centre line branches across the arm ridges and fades into hooked tips.
fn cushion_star(m: &mut Mesh, p: Vec3, n: Vec3, r: f32, id: usize, g: &mut Rng) {
    let pigment = rgb([
        0xb5498f, 0xda4821, 0xd97b1e, 0xd65c30, 0xce3f59, 0xa74089, 0xbb453a,
    ][id]);
    let ivory = rgb(0xffde92);
    let u = n.any_orthonormal_vector();
    let v = n.cross(u);
    let phase = TAU * g.f32();
    let arms = if id == 5 && g.chance(0.68) { 7 } else { 5 };
    let core = m.v(p + n * r * 0.207, n, pigment.lerp(ivory, 0.36), SHELL, 0.89);
    let mut prior = 0;
    let mut first = 0;
    for arm in 0..arms {
        let a = TAU * arm as f32 / arms as f32 + phase;
        let d = u * a.cos() + v * a.sin();
        let side = n.cross(d);
        let bend = g.sym() * 0.093;
        let width = if arms == 5 { 0.183 } else { 0.132 };
        let len = g.range(0.72, 1.);
        let root = m.vtx.len() as u32;
        for j in 0..=6 {
            let t = j as f32 / 6.;
            let s = (1. - t).powf(0.66);
            let mid = p + (d * (0.184 + t * (len - 0.184)) + side * bend * (PI * t).sin()) * r;
            for b in 0..5 {
                let k = b as f32 * 0.5 - 1.;
                let knobs = if b == 2 && j % 2 == 0 {
                    0.043 * s
                } else if b % 2 == 1 && j % 2 == 1 {
                    0.019 * s
                } else {
                    0.
                };
                let height = (0.026 + 0.155 * s) * (1. - k * k) - 0.022 * k * k + knobs;
                let q = mid + r * (n * height + side * k * (0.018 + s * width));
                let top = (n + side * k * 1.55 + d * (0.17 + t * t * 0.53)).normalize();
                let mark = if b == 2 && j % 2 == 0 {
                    0.86
                } else if b == 2 {
                    0.29
                } else if b % 2 == 0 {
                    0.16
                } else {
                    0.
                };
                let idx = m.v(
                    q,
                    top,
                    pigment.lerp(ivory, mark + knobs * 2.45),
                    SHELL,
                    0.64 + 0.27 * (1. - k * k),
                );
                if b > 0 {
                    if j == 0 {
                        m.tri(core, idx - 1, idx);
                    } else {
                        stitch(m, idx, 5);
                    }
                }
            }
        }
        if arm == 0 {
            first = root;
        } else {
            m.tri(core, prior, root);
        }
        prior = root + 4;
    }
    m.tri(core, prior, first);
}

// Small grazing patches. Favor the rough margins where a shelf gives way
// to a drop, instead of duplicating the stars on existing flat sand bars.
fn grazing(
    m: &mut Mesh,
    occupied: &clearance::Tile,
    paths: &[clearance::Orbit],
    homes: &[(Vec3, f32)],
    i: i32,
    j: i32,
    seed: u64,
) -> Vec<(Vec3, f32)> {
    let ox = i as f32 * 64.;
    let oz = j as f32 * 64.;
    let mut placed: Vec<(Vec3, f32)> = Vec::new();
    for slot in 0..96 {
        let mut g = Rng::new(world::key(seed, 0x726f636b706f6f6c, i, j, slot));
        let x = ox + g.range(3.1, 60.9);
        let z = oz + g.range(3.1, 60.9);
        let (anchor, n) = terrain::bed_contact(x, z);
        if (n.y > 0.93 && !g.chance(0.38)) || n.y < 0.20 || anchor.y > -1.04 || anchor.y < -120. {
            continue;
        }
        let site = habitat::sample(anchor + n * 0.14);
        if !g.chance(0.33 + 0.46 * site.substrate) {
            continue;
        }
        let id = site.dominant();
        let star = g.chance(if n.y > 0.91 { 0.84 } else { 0.36 });
        let count = if star { 1 + g.below(2) } else { 2 + g.below(4) };
        let u = n.any_orthonormal_vector();
        let v = n.cross(u);
        for k in 0..count {
            let a = TAU * g.f32();
            let shift = if k == 0 { 0. } else { g.range(0.35, 1.25) };
            let target = anchor + shift * (u * a.cos() + v * a.sin());
            let (p, up) = terrain::bed_contact(target.x, target.z);
            let r = if star {
                g.range(0.16, 0.337)
            } else {
                g.range(0.078, 0.167)
            };
            let radius = if star { r * 1.075 } else { r * 1.38 };
            if p.y > -0.87
                || p.distance_squared(target) > 0.09
                || up.dot(n) < 0.73
                || up.y < 0.23
                || homes
                    .iter()
                    .any(|&(q, reach)| p.distance_squared(q) < (reach + radius).powi(2))
                || placed
                    .iter()
                    .any(|(q, reach)| p.distance_squared(*q) < (*reach + radius + 0.057).powi(2))
                || ember::sample(seed, p).lava > 0.71
                || !occupied.clear(p, radius)
                || !clearance::resident_clear(p, radius)
                || clearance::reserved(p, radius)
                || paths.iter().any(|path| path.overlaps(p, radius))
            {
                continue;
            }
            // Reject sharp folds before growing a star across the seam. Keep
            // each edge within a few millimetres of the supporting triangle.
            if star {
                let tangent = up.any_orthonormal_vector();
                let side = up.cross(tangent);
                if (0..10).any(|j| {
                    let t = TAU * j as f32 / 10.;
                    let q = p + (tangent * t.sin() + side * t.cos()) * r;
                    (terrain::bed_contact(q.x, q.z).0.y - q.y).abs() > r * 0.026
                }) {
                    continue;
                }
                cushion_star(m, p, up, r, id, &mut g);
            } else {
                urchin(m, p, up, r, id, &mut g);
            }
            placed.push((p, radius));
            if placed.len() >= 24 {
                return placed;
            }
        }
    }
    placed
}

// Cover the full stroke, not just the spot where the shell starts. Restrict
// routes to runs of almost planar sediment so alternate feet can plant.
fn footing(p: Vec3, frame: Mat3, scale: f32) -> bool {
    for x in [-1.55, -0.84, 0., 0.84, 1.55] {
        for z in [-0.61, 0., 0.61] {
            let q = p + frame * v(x, 0., z) * scale;
            if (terrain::bed_contact(q.x, q.z).0.y - q.y).abs() > scale * 0.058 {
                return false;
            }
        }
    }
    for z in [-1.2, 1.2] {
        for x in [-0.86, 0., 0.86] {
            let q = p + frame * v(x, 0., z) * scale;
            if (terrain::bed_contact(q.x, q.z).0.y - q.y).abs() > scale * 0.089 {
                return false;
            }
        }
    }
    true
}

// Foraging near sightlines is more useful than adding the same number
// everywhere. Preserve the path itself. Visitors can see the larger
// residents from the open edge, then find younger animals in shelter.
fn feeding_banks(i: i32, j: i32) -> Vec<Vec3> {
    let mut out = Vec::new();
    let c = v((i * 64 + 32) as f32, 0., (j * 64 + 32) as f32);
    let mut add = |p: Vec3| {
        if (p - c).with_y(0.).abs().max_element() < 37. {
            out.push(p);
        }
    };
    for site in crate::island::discoveries::all().iter() {
        let d = site.eye - site.target;
        let side = Y.cross(d).normalize_or_zero();
        add(site.eye.lerp(site.target, 0.53) + side * (site.radius * 0.5 + 0.61));
        add(site.eye.lerp(site.target, 0.34) - side * (site.radius * 0.56 + 0.41));
    }
    let seed = world::active().seed;
    for d in crate::island::ruins::districts(seed) {
        let side = Y.cross(d.along);
        for sign in [-1., 1.] {
            add(d.court + side * (sign * 15.1));
            add(d.street + side * (sign * 7.3));
            add(d.monument + side * (sign * 11.4));
        }
    }
    for b in crate::island::pacific::banks(seed) {
        add(b.tower + 5.7 * b.out);
        add(b.lip - 4.3 * b.out);
        add(b.basin + 6.4 * Y.cross(b.out));
    }
    if let Some(a) = crate::island::atlas::points() {
        for cam in a {
            let dir = cam.dir().with_y(0.).normalize_or_zero();
            add(cam.eye + dir * 6.);
            add(cam.eye + dir * 10.);
        }
    }
    out
}

// Both passes replay the same ordered sites. Project and test actual
// footprints only after rejecting sites covered by a mature crown.
pub(crate) fn clearings(i: i32, j: i32) -> impl Iterator<Item = (Vec3, f32, f32)> {
    let banks = feeding_banks(i, j);
    let seed = world::active().seed;
    let center = v((64 * i + 32) as f32, 0., (64 * j + 32) as f32);
    (0..604).filter_map(move |k| {
        let mut g = Rng::new(world::key(seed, 0x62616e6b6372, i, j, k));
        let q = if !banks.is_empty() && k % 3 == 0 {
            banks[g.below(banks.len())] + ray(TAU * g.f32()) * g.range(0.65, 4.1)
        } else {
            center + v(g.sym() * 29., 0., g.sym() * 29.)
        };
        let d = (q - center).abs();
        if d.x.max(d.z) > 29.65 || q.x.abs().max(q.z.abs()) > 996. {
            return None;
        }
        Some((q, g.range(0.445, 0.782), g.f32() * TAU))
    })
}

// Use a tighter cover of the swept shell in narrow gaps. The outer
// spherical guard is still applied to routes, the camera and neighbours.
fn swept_cover(id: usize) -> ([Vec3; 9], f32) {
    let (x, z, r) = if matches!(id, 0 | 4 | 6) {
        (0.85, 0.78, 1.16)
    } else {
        (0.87, 0.51, 1.05)
    };
    (
        std::array::from_fn(|j| v(x * ((j % 3) as f32 - 1.), 0.36, z * ((j / 3) as f32 - 1.))),
        r,
    )
}

pub(crate) fn check_run(p: Vec3, up: Vec3, scale: f32, angle: f32) -> Option<Mat3> {
    [0., 0.78, 1.56, 2.34]
        .into_iter()
        .find_map(|a| support(p, up, ray(angle + a), scale))
}

// A locally fitted tangent lets a crab walk diagonally across a fine
// triangulation seam. Recheck the entire footprint after fitting it.
fn support(p: Vec3, up: Vec3, heading: Vec3, scale: f32) -> Option<Mat3> {
    let frame = |n: Vec3| {
        let across = n.cross(heading).normalize();
        Mat3::from_cols(across, n, across.cross(n))
    };
    let raw = frame(up);
    if footing(p, raw, scale) {
        return Some(raw);
    }
    let e = scale * 0.83;
    let y = |a: f32, b: f32| terrain::bed_contact(p.x + a, p.z + b).0.y;
    let n = v(y(-e, 0.) - y(e, 0.), 2. * e, y(0., -e) - y(0., e)).normalize();
    if n.y < 0.64 || n.dot(up) < 0.91 {
        return None;
    }
    let tuned = frame(n);
    if footing(p, tuned, scale) {
        Some(tuned)
    } else {
        let alt = Mat3::from_cols(tuned.z_axis, n, -tuned.x_axis);
        footing(p, alt, scale).then_some(alt)
    }
}

pub(crate) fn settle(m: &mut Mesh, occupied: &mut clearance::Tile, flora: &Mesh, i: i32, j: i32) {
    let spec = world::active();
    if spec.generator < 5 {
        return;
    }
    let paths = clearance::orbits(flora);
    let trace = std::env::var_os("MOONVEIL_BENTHOS").is_some();
    let seed = world::key(spec.seed, 0x64656361706f6473, i, j, 0);
    crate::island::discoveries::salvage(m, occupied, &paths, i, j);
    let banks = feeding_banks(i, j);
    let pockets = swash::pockets(i, j, spec.seed);
    let mut runs = clearings(i, j);
    let border = super::border_routes(i, j);
    let cap = 19 + (seed % 8) as usize + banks.len().min(6) + pockets.len().min(5);
    let pair_limit = 3 + ((seed >> 8) % 4) as usize + banks.len().min(2);
    let mut pairs = 0;
    let mut shared_meals = Vec::<Vec3>::new();
    let margin = v(i as f32 * 64., 0., j as f32 * 64.);
    let mut shore = 0;
    let mut flats = 0;
    let mut highlights = Vec::<Vec3>::new();
    let mut homes: Vec<(Vec3, f32)> = Vec::with_capacity(cap);
    let mut audit = [0usize; 5];
    for slot in 0..4800 {
        let mut g = Rng::new(world::key(seed, 0x74696465, i, j, slot));
        // Try the banks again in each size class. The same shelf that is
        // unsuitable for the largest adults can support younger animals.
        let run = runs.next();
        let special = run.is_none() && !banks.is_empty() && slot % 720 < 204 && shore < 7;
        let tidal =
            run.is_none() && !pockets.is_empty() && !special && slot % 720 < 358 && flats < 7;
        let companion =
            slot % 3 != 1 && !highlights.is_empty() && !special && !tidal && run.is_none();
        let (x, z) = if let Some((q, _, _)) = run {
            (q.x, q.z)
        } else if tidal {
            let anchor = pockets[g.below(pockets.len())].p;
            let q = anchor + ray(g.f32() * TAU) * g.range(0.37, 2.9);
            let local = q - margin;
            if local.x < 1.24 || local.z < 1.24 || local.x > 62.76 || local.z > 62.76 {
                continue;
            }
            (q.x, q.z)
        } else if special {
            let anchor = banks[slot as usize % banks.len()];
            let q = anchor + ray(g.f32() * TAU) * g.range(0.46, 4.8);
            let local = q - margin;
            if local.x < 2. || local.z < 2. || local.x > 62. || local.z > 62. {
                continue;
            }
            (q.x, q.z)
        } else if companion {
            let lead = highlights[g.below(highlights.len())];
            let q = lead + ray(g.f32() * TAU) * g.range(2.2, 4.6);
            let local = q - margin;
            if local.x < 2. || local.z < 2. || local.x > 62. || local.z > 62. {
                continue;
            }
            (q.x, q.z)
        } else {
            (margin.x + g.range(2.2, 61.8), margin.z + g.range(2.2, 61.8))
        };
        let (p, up) = terrain::bed_contact(x, z);
        if p.y > (if tidal { 0.14 } else { -1.07 })
            || (tidal && (p.y < -6.8 || up.y < 0.82 || (terrain::floor(x, z) - p.y).abs() > 0.083))
            || p.y < -121.
            || up.y < 0.64
            || homes
                .iter()
                .any(|&(r, reach)| p.distance_squared(r) < (reach + 0.4).powi(2))
        {
            continue;
        }
        audit[0] += 1;
        // Search first for adults, then for smaller patches with room for
        // juveniles. Full-size walkers never get squeezed into narrow slots.
        let mut scale = match (run, slot) {
            (Some((_, scale, _)), _) => scale,
            _ if companion => g.range(0.31, 0.478),
            (_, 0..=1439) => g.range(0.47, 0.764),
            (_, 1440..=2519) => g.range(0.397, 0.59),
            (_, 2520..=3599) => g.range(0.322, 0.482),
            _ => g.range(0.243, 0.395),
        };
        if tidal {
            scale *= 0.78;
        }
        // Reject occluded candidates before sampling currents and species.
        // Give gaps near the shore a second chance at a smaller size.
        if !occupied.clear(p + up * (0.36 * scale), 1.01 * scale) {
            if (!special && !tidal && run.is_none()) || scale < 0.35 {
                continue;
            }
            scale *= 0.73;
            if !occupied.clear(p + up * (0.36 * scale), 1.01 * scale) {
                continue;
            }
        }
        // Include room for the crab's lateral feeding run on the cool bank.
        if ember::sample(spec.seed, p).lava > 0.59 {
            continue;
        }
        let center = p + up * scale * 0.36;
        let site = habitat::sample(center);
        let id = if tidal {
            if site.weights[1] < 0.4 && crate::island::lagoon::inlet(spec.seed, p) < 0.51 {
                continue;
            }
            1
        } else {
            site.dominant()
        };
        let radius = guard(id) * scale;
        let reach = radius + 0.36 * scale;
        let local = p - margin;
        if local.x.min(local.z) < reach
            || local.x.max(local.z) > 64. - reach
            || homes
                .iter()
                .any(|&(q, r)| p.distance_squared(q) < (r + reach + 0.09).powi(2))
        {
            continue;
        }
        audit[1] += 1;
        if !clearance::resident_clear(center, radius)
            || clearance::reserved(center, radius)
            || border(center, radius)
            || (id == 6 && crate::island::discoveries::reserved(center, radius))
            || paths.iter().any(|path| path.overlaps(center, radius))
        {
            continue;
        }
        audit[2] += 1;
        let angle = run.map(|(_, _, a)| a).unwrap_or_else(|| g.f32() * TAU);
        let frame = if scale > 0.375 || special || tidal {
            check_run(p, up, scale, angle)
        } else {
            support(p, up, ray(angle), scale)
        };
        let Some(frame) = frame else {
            continue;
        };
        let shift = scale * 0.36 * (frame.y_axis - up).length();
        if shift > 0.0001
            && (!clearance::resident_clear(center, radius + shift)
                || clearance::reserved(center, radius + shift)
                || border(center, radius + shift)
                || paths
                    .iter()
                    .any(|path| path.overlaps(center, radius + shift)))
        {
            continue;
        }
        if !occupied.clear(center, radius + shift) {
            let (hull, r) = swept_cover(id);
            if hull
                .iter()
                .any(|&q| !occupied.clear(p + frame * q * scale, r * scale))
            {
                continue;
            }
        }
        audit[3] += 1;
        // Sheltered pockets and gentle currents are better for foraging.
        if !g.chance((0.91 - 0.36 * site.current + 0.20 * site.shelter).clamp(0.46, 0.98)) {
            continue;
        }
        // Pearl hollows have unusually broad, smooth floors. Without
        // a local food budget they fill with solitary walkers from end
        // to end. Leave quiet stretches between the feeding groups.
        let moon = crate::island::nacre::sample(spec.seed, p);
        let pearl = moon.region > 0.31;
        let nearby = homes
            .iter()
            .filter(|(q, _)| q.distance_squared(p) < 13.0 * 13.0)
            .count();
        let spacing = if pearl { 16. } else { 6. };
        let free_meal = shared_meals
            .iter()
            .all(|q| q.distance_squared(p) > spacing * spacing);
        if pearl && (nearby >= 3 || (nearby >= 1 && !free_meal)) {
            continue;
        }
        let phase = g.range(0., TAU);
        let tint = v(g.range(0.94, 1.18), g.range(0.9, 1.15), g.range(0.95, 1.19));
        let host = court::Diner {
            p,
            frame,
            scale,
            id,
        };
        let partner = if pairs < pair_limit && scale > 0.253 && p.y < -1.0 && free_meal {
            host.neighbours(
                margin,
                |c, r| {
                    occupied.clear(c, r)
                        && clearance::resident_clear(c, r)
                        && !clearance::reserved(c, r)
                        && !border(c, r)
                        && (id != 6 || !crate::island::discoveries::reserved(c, r))
                        && paths.iter().all(|path| !path.overlaps(c, r))
                },
                &homes,
            )
        } else {
            None
        };
        if pearl && partner.is_none() {
            if nearby > 0 || moon.cavern > 0.23 || !g.chance(0.22) {
                continue;
            }
        }
        audit[4] += 1;
        let host = partner.map_or(host, |(new_host, _)| new_host);
        if let Some((_, guest)) = partner {
            shared_meals.push(p.lerp(guest.p, 0.5));
            court::pair(m, occupied, host, guest, tint, trace);
            homes.push((guest.p, guest.reach()));
            highlights.push(guest.p);
            pairs += 1;
        } else {
            host.draw(m, occupied, 0, (phase * 255. / TAU) as u32, tint);
        }
        let scale = host.scale;
        if trace {
            let f = host.frame.z_axis;
            let species = [
                "Lyra", "Poppy", "Moss", "Clinker", "Skipper", "Tuft", "Regent",
            ][id];
            eprintln!(
                "Benthos {id} {species} {} {} {} {scale} {} {} {}",
                p.x, p.y, p.z, f.x, f.y, f.z
            );
        }
        if special {
            shore += 1;
        }
        if tidal {
            flats += 1;
        }
        if !companion && scale > 0.48 && highlights.len() < 7 {
            highlights.push(p)
        }
        homes.push((p, host.reach()));
        if homes.len() >= cap + pairs {
            break;
        }
    }
    if trace {
        eprintln!(
            "Foraging {i} {j} {pairs} pairs {:?} (floor, empty, routes, footing, settled)",
            audit
        );
    }
    let taken = grazing(m, occupied, &paths, &homes, i, j, seed);
    swash::wash(m, &pockets, occupied, &paths, taken, i, j, seed);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sloping_star_and_urchin_stay_on_their_local_shelf() {
        let up = v(-0.85, 0.31, 0.43).normalize();
        let p = v(874.103, -72.31, -432.108);
        let mut g = Rng::new(6518);
        for id in 0..7 {
            for star in [false, true] {
                let mut m = Mesh::default();
                let r = 0.18;
                if star {
                    cushion_star(&mut m, p, up, r, id, &mut g);
                } else {
                    urchin(&mut m, p, up, r, id, &mut g);
                }
                assert!(m.idx.iter().all(|&i| (i as usize) < m.vtx.len()));
                let mut foot = false;
                for pt in &m.vtx {
                    let q = Vec3::from(pt.p) - p;
                    assert!(Vec3::from(pt.n).is_normalized());
                    assert!(q.length() <= r * if star { 1.075 } else { 1.38 });
                    assert!(q.dot(up) >= -r * 0.03);
                    foot |= q.dot(up) <= 0.;
                }
                assert!(foot);
            }
        }
    }

    #[test]
    fn the_seven_residents_have_stable_local_coat_variants() {
        for id in 0..7 {
            let palette = |key| {
                let mut m = Mesh::default();
                animal(&mut m, id, key);
                m.vtx.into_iter().map(|v| v.col).collect::<Vec<_>>()
            };
            let original = palette(0);
            assert_eq!(palette(0), original);
            for key in 1..5 {
                assert_ne!(palette(key), original);
            }
        }
    }

    #[test]
    fn crab_and_lobster_triangles_fit_their_full_swept_cover() {
        for id in 0..7 {
            let mut m = Mesh::default();
            animal(&mut m, id, 0);
            let mut r = 0f32;
            for tri in m.idx.chunks_exact(3) {
                for step in -3..3 {
                    let mut best = 1e8f32;
                    for center in swept_cover(id).0 {
                        let mut high = 0f32;
                        for &k in tri {
                            let pt = &m.vtx[k as usize];
                            let q = Vec3::from(pt.p);
                            for d in [step, step + 1] {
                                high = high
                                    .max((q + Vec3::X * d as f32 * 0.22).distance(center) + 0.24);
                            }
                        }
                        best = best.min(high);
                    }
                    r = r.max(best);
                }
            }
            assert!(r < swept_cover(id).1, "species {id} required {r}");
        }
    }

    #[test]
    fn seven_walkers_fit_their_swept_foraging_volume() {
        for (id, individual) in (0..7)
            .map(|i| (i, 0))
            .chain((0..21).map(|n| (1, n * 12481)))
        {
            let mut mesh = Mesh::default();
            animal(&mut mesh, id, individual);
            assert!(mesh.idx.iter().all(|&k| (k as usize) < mesh.vtx.len()));
            assert_eq!(mesh.idx.len() % 3, 0);
            for n in mesh.vtx {
                assert!(Vec3::from(n.n).is_normalized());
                assert_eq!(n.mat, WALKER);
                let q = Vec3::from(n.p) - Y * 0.36;
                let leg = n.aux.abs().floor();
                let flex = if leg == 4. { 0.24 } else { 0.17 };
                for side in [-1., 1.] {
                    assert!(
                        (q + Vec3::X * side * 0.66).length() + flex < guard(id),
                        "id={id} q={q:?}"
                    );
                }
            }
            assert!(mesh.blocks.is_empty() && mesh.soft.is_empty());
        }
    }
}
