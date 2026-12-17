//! Tree architecture for the exposed, cloud and rain-shadow sites.
//! Branchlets take light from the outside of the crown. The side facing
//! prevailing wind bears short shoots or dead wood rather than a mirror image.
use super::*;
use crate::island::upland::Kind;

fn bezier(a: Vec3, b: Vec3, c: Vec3, t: f32) -> Vec3 {
    a.lerp(b, t).lerp(b.lerp(c, t), t)
}

// A spray along a woody joint. The terminal leaves are smaller, younger
// and more upright, letting overlapping silhouettes break up into small tips.
fn compound(m: &mut Mesh, p: Vec3, tip: Vec3, tint: Vec3, plane: f32, g: &mut Rng) {
    let axis = tip - p;
    let len = axis.length();
    let side = axis.cross(Y).normalize_or_zero();
    let bridge = side.cross(axis).normalize_or_zero();
    let along = axis.normalize_or_zero();
    let twist = g.sym() * 0.36;
    let wing = side * twist.cos() + bridge * twist.sin();
    ribbon(m, p, tip, side * 0.033 * len, Vec3::ZERO, tint * 0.67, 0.09);
    if world::active().generator >= 10 {
        let flat = plane < 0.5;
        let style = if flat { canopy::THORN } else { canopy::LAUREL };
        // Each terminal fork casts its paired leaves at a different
        // angle and elevation. The youngest spray seeks open light.
        for i in 0..4 {
            let side = if i % 2 == 0 { -1. } else { 1. };
            let age = i as f32 / 3.;
            let base = p.lerp(tip, 0.21 + 0.77 * age);
            let size = len * (1. - 0.21 * age) * g.range(0.74, 1.19);
            let heading = (along * (0.36 + 0.55 * age)
                + wing * side * (1. - 0.79 * age)
                + Y * plane * g.range(-0.66, 0.41))
            .normalize_or_zero();
            let end = base + heading * size;
            let rib = heading.cross(Y).normalize_or_zero();
            let width = if flat { 0.42 } else { 0.5 };
            let across = (rib + Y * plane * g.sym() * 0.47) * size * width;
            let bend = (Y * g.range(0.068, 0.23) + wing * g.sym() * 0.11) * size;
            canopy::shoot(
                m,
                base,
                end,
                bend,
                across,
                tint * (0.68 + 0.46 * age),
                style,
                g,
            );
        }
        return;
    }
    for i in 0..4 {
        let at = 0.12 + i as f32 * 0.215;
        let maturity = (1.08 - at * 0.46) * len;
        for sign in [-1., 1.] {
            let start = p + axis * (at + 0.034 * sign);
            let delta =
                (wing * sign * 0.43 + along * 0.47 + Y * (g.range(-0.28, 0.31) * plane)) * maturity;
            let breadth = (along * 0.77 - wing * (sign * 0.39)) * maturity * 0.19;
            lamina(
                m,
                start,
                delta,
                breadth,
                0.075 * maturity,
                tint * g.range(0.79, 1.19),
                NEEDLE,
                0.29,
            );
        }
    }
    lamina(
        m,
        tip,
        axis * 0.35 + Y * 0.12 * len,
        wing * len * 0.14,
        0.078 * len,
        tint * 1.17,
        BROAD,
        0.33,
    );
}

// Lichen-coated twigs carry strings of moss and rooted rosettes. The
// ropes terminate before reaching eye height at the base of the tree.
fn hanging(m: &mut Mesh, from: Vec3, side: Vec3, len: f32, ink: Vec3, g: &mut Rng) {
    let outward = side.cross(Y);
    let curve =
        |t: f32| from + len * (side * (0.063 * (t * 5.).sin()) + outward * 0.052 * t * t - Y * t);
    for j in 0..6 {
        let t = j as f32 / 6.;
        let p = curve(t);
        let end = curve(t + 1. / 6.);
        let c = ink * (0.68 + 0.46 * t);
        ribbon(m, p, end, side * len * 0.012, Vec3::ZERO, c, 0.041);
        for sign in [-1., 1.] {
            let root = p.lerp(end, 0.53 + sign * 0.25);
            let d = (side * sign + outward * g.range(-0.3, 0.41) - Y * 0.81)
                * len
                * g.range(0.049, 0.14);
            lamina(
                m,
                root,
                d,
                (outward + Y * 0.65) * len * 0.043,
                len * 0.017,
                c,
                BROAD,
                0.108,
            );
        }
    }
}

fn spreading(m: &mut Mesh, p: Vec3, h: f32, kind: Kind, wind: Vec3, g: &mut Rng) {
    let form = variety(p, 0x43414e50);
    let flat = kind == Kind::Savanna;
    let orchid = kind == Kind::OrchidWood;
    let mature = world::active().generator >= 11;
    let bark = if flat { rgb(0xa67a57) } else { rgb(0x79644c) };
    let phase = TAU * g.f32();
    let d = ray(phase);
    let shade = if flat {
        rgb(0x908a33)
    } else if orchid {
        rgb(0x498949)
    } else {
        rgb(0x28754d)
    };
    let crown = shade.lerp(
        rgb([0x75c273, 0x9db945, 0xc58b44][form]),
        g.range(0.08, 0.31),
    );
    // The sunlit crown has a warmer second flush, the lower shaded
    // branchlets have waxier ochre and dark olive foliage.
    let young = rgb(if orchid {
        0x92ad5c
    } else if flat {
        0xc6a359
    } else {
        0xb0b643
    });
    let sheltered = rgb(if flat { 0x757039 } else { 0x284c35 });
    let radius = h * if flat { 0.043 } else { 0.033 };
    let trunk =
        |t: f32| p + h * ((t - 0.05) * Y + 0.049 * d * (t * 5.).sin() + wind * t * t * 0.108);
    let top = if flat { 0.53 } else { 0.81 };
    pipe(m, 12, BARK, 17, |t| {
        let base = 1. - t;
        let width = radius * (0.39 + base * 0.55 + base.powi(9) * 0.64);
        let moss = if flat {
            0.056
        } else {
            0.37 + 0.14 * (t * 36.).sin()
        };
        (
            trunk(t * top),
            width,
            bark.lerp(rgb(0x50682b), moss),
            0.67 + 0.27 * t,
        )
    });
    for k in 0..15 {
        let t = top * (k as f32 + 1.) / 15.;
        m.block(trunk(t), radius * (1. - 0.56 * t / top));
    }
    if !flat && !orchid {
        for i in 0..5 {
            buttress(m, p, ray(phase + i as f32 * GOLD), h, radius, bark);
        }
    }
    if !flat && world::active().generator >= 10 {
        // Rooted creepers follow the changing radius of the bole.
        for k in 0..2 {
            let twist = if k == 0 { 1. } else { -0.73 };
            let point = |s: f32| {
                let t = s * 0.81;
                let r = 1. - t;
                trunk(top * t)
                    + ray(phase + twist * (s * 9.2 + 0.54 * (s * 11.).sin()))
                        * radius
                        * (0.389 + 0.55 * r + 0.64 * r.powi(9))
            };
            let ink = rgb(0x546b29).lerp(rgb(0x615237), g.f32());
            pipe(m, 4, BARK, 24, |s| {
                (point(s), radius * (0.12 - 0.073 * s), ink, 0.72)
            });
            for j in 1..10 {
                let t = (j as f32 + g.f32() * 0.4) * 0.091;
                let pos = point(t);
                let d = (pos - trunk(top * t * 0.81)).normalize_or_zero();
                let span = radius * g.range(0.36, 0.81);
                canopy::curled(
                    m,
                    pos,
                    (d * 0.79 + Y * g.range(-0.81, 0.42)) * span,
                    d.cross(Y) * span * 0.38,
                    span * 0.18,
                    rgb(0x527c32) * g.range(0.63, 1.08),
                    BROAD,
                    0.18,
                );
                if j % 3 == 1 {
                    let dir = d.cross(Y);
                    let shade = rgb(0x3d7039).lerp(rgb(0x7b9e43), g.f32());
                    canopy::shoot(
                        m,
                        pos,
                        pos + span * (d * 1.69 - Y * 1.21),
                        Y * span * 0.71,
                        dir * span * 0.53,
                        shade,
                        canopy::FERN,
                        g,
                    );
                }
            }
        }
    }
    let branches = if flat { 6 } else { 7 };
    for k in 0..branches {
        let bearing = phase + GOLD * k as f32 + g.sym() * 0.29;
        let branch = ray(bearing);
        let across = branch.cross(Y);
        let age = (k + 1) as f32 / branches as f32;
        let length = if flat { 0.54 } else { 0.34 };
        let span = h
            * length
            * g.range(0.84, 1.17)
            * ([0.84, 1., 1.11][form] + branch.dot(wind) * [0.17, 0.26, 0.38][form]);
        let base = trunk(top * (0.48 + 0.52 * age));
        let elbow = trunk(top * (0.53 + 0.49 * age))
            + span * branch * 0.68
            + across * (g.sym() * 0.16 * span);
        let height = if flat {
            0.73 + age * 0.054
        } else {
            0.47 + age * 0.37
        };
        let knot = trunk(height) + span * branch * (0.78 - [0.52, 0.38, 0.23][form] * age.powi(3));
        let arm = |t: f32| bezier(base, elbow, knot, t);
        let mossy = if flat {
            bark
        } else {
            bark.lerp(rgb(0x638639), 0.63)
        };
        pipe(m, 7, BARK, 7, |t| {
            (
                arm(t),
                radius * (0.58 - 0.46 * t),
                bark.lerp(mossy, (t * PI).sin()),
                0.79 + 0.18 * t,
            )
        });
        if !flat {
            let ink = rgb(0x729841).lerp(rgb(0x3e8459), g.f32());
            let start = g.range(0.24, 0.59);
            for j in 0..3 {
                let v = arm(start + 0.086 * j as f32);
                let len = (v.y - p.y - 3.).min(g.range(0.07, 0.22) * h);
                if len > 0.61 {
                    hanging(m, v, across, len, ink, g);
                }
            }
            let foot = arm(start) + Y * radius * 0.18;
            for j in 0..7 {
                let d = ray(phase + j as f32 * GOLD);
                lamina(
                    m,
                    foot,
                    (d * 0.039 + Y * (0.011 + j as f32 * 0.007)) * h,
                    d.cross(Y) * 0.009 * h,
                    h * 0.021,
                    ink * g.range(0.78, 1.28),
                    BROAD,
                    0.13,
                );
            }
        }
        for (j, sign) in [-1., 0., 1.].into_iter().enumerate() {
            let base = arm(if j == 1 { 1. } else { g.range(0.55, 0.83) });
            let light = if flat {
                0.92 + g.sym() * 0.049
            } else {
                height + 0.157 + g.sym() * 0.067
            };
            let heading = ray(bearing + sign * 1.21);
            let end = (knot + heading * span * 0.47 + wind * h * 0.076).with_y(p.y + light * h);
            let joint = base.lerp(end, 0.57) + heading * 0.124 * span - Y * 0.067 * span;
            pipe(m, 5, BARK, 4, |t| {
                (
                    bezier(base, joint, end, t),
                    radius * (0.23 - 0.18 * t),
                    mossy,
                    0.91,
                )
            });
            let tint = crown * g.range(0.77, 1.13);
            let outside = (0.57 + 0.43 * heading.dot(wind)).clamp(0., 1.);
            let sun = 0.21 * outside + 0.11 * age;
            let inner = (0.13 + 0.37 * (1. - age) + 0.15 * (1. - outside)).min(0.74);
            let shoots = if world::active().generator >= 10 {
                4
            } else {
                5
            };
            for i in 0..shoots {
                let angle = bearing + GOLD * i as f32 + sign;
                let shoot = ray(angle);
                let spread = span * if flat { 0.23 } else { 0.28 };
                let t = i as f32 / 5.;
                let tilt = if flat { g.range(-0.10, 0.16) } else { t - 0.34 };
                // Distinct shoot fans point into openings around the
                // crown. Short, hanging sprays fill the inner branch.
                let mut root = end;
                let mut delta = spread * (shoot + heading * 0.42 + Y * tilt);
                let mut pigment = tint * (0.79 + t * 0.45);
                if mature {
                    let drift = (phase * 2.48 + angle * 1.91 + heading.x * 2.66).sin();
                    let age_bias = if flat { 0.22 } else { 0.59 };
                    if i == 0 {
                        root = bezier(base, joint, end, 0.75);
                        delta = (shoot * 0.87 + heading * 0.28 - Y * age_bias) * spread;
                    } else {
                        delta += Y * (drift * spread * age_bias * 0.53);
                        delta *= 0.87 + drift * 0.23 + outside * 0.17;
                    }
                    pigment = tint
                        .lerp(sheltered, inner)
                        .lerp(young, sun * t * (1. + 0.58 * drift))
                        * (0.78 + t * 0.34);
                }
                let tip = root + delta;
                compound(m, root, tip, pigment, if flat { 0.34 } else { 1. }, g);
                if orchid && g.chance(0.25) {
                    let color = rgb([0xffb4d4, 0xf27eab, 0xf3d1ee, 0xe273bc][g.below(4)]);
                    flower(m, tip, spread * 0.16, color, angle);
                }
            }
        }
    }
}

// Ridge trees grow separate living strips along weather-polished boles.
// Twisted dead leaders protrude above the sheltered, one-sided needle pads.
fn bristlecone(m: &mut Mesh, p: Vec3, h: f32, wind: Vec3, g: &mut Rng) {
    let form = variety(p, 0x42524953);
    let side = wind.cross(Y);
    let phase = g.f32() * TAU;
    let angle = g.sym() * 0.057;
    let root = h * g.range(0.056, 0.082);
    let axis = |t: f32| {
        p + h
            * (Y * (t - 0.061)
                + wind * (t * 0.32 + 0.093 * (t * 7.).sin())
                + side * angle * (t * 11.5).sin())
    };
    let live = rgb(0x904831);
    let bleach = rgb(0xc6a57b);
    let tint = rgb(0x345c48).lerp(rgb(0x75833a), g.f32());
    for k in 0..4 {
        let a = phase + k as f32 * TAU / 4.;
        let lim = g.range(0.79, 1.);
        let ink = if k == 1 {
            live
        } else {
            bleach * g.range(0.78, 1.14)
        };
        pipe(m, 7, BARK, 18, |t| {
            let f = t * lim;
            let twist = ray(a + f * 7.2);
            let r = root * (1.16 - f);
            let p = axis(f) + twist * r * 0.61;
            (
                p,
                r * (0.77 - 0.53 * t * t),
                ink * (0.84 + 0.3 * t),
                0.69 + 0.26 * t,
            )
        });
    }
    for i in 1..=16 {
        let t = i as f32 / 16.;
        m.block(axis(t), root * (1.25 - t));
    }
    for j in 0..11 {
        let age = j as f32 / 10.;
        let d = ray(phase + GOLD * j as f32);
        let alive = d.dot(wind) > -0.51;
        let span = h * ([0.28, 0.33, 0.41][form] - 0.17 * age);
        let base = axis(0.28 + 0.59 * age);
        let mid = base + d * span * 0.65 + Y * span * 0.1;
        let tip =
            mid + (wind * [0.56, 0.87, 1.16][form] + d * 0.34 + Y * [1.13, 0.8, 0.47][form]) * span;
        let bark = if alive { live } else { bleach };
        pipe(m, 6, BARK, 6, |t| {
            (
                bezier(base, mid, tip, t),
                root * (0.37 - 0.32 * t),
                bark,
                0.86,
            )
        });
        for k in 0..4 {
            let t = 0.31 + k as f32 * 0.21;
            let foot = bezier(base, mid, tip, t);
            let end = foot + span * (ray(phase + GOLD * k as f32) * 0.49 + Y * 0.52 + wind * 0.45);
            twig(
                m,
                foot,
                end,
                root * 0.12,
                root * 0.028,
                bark,
                bark * 1.26,
                BARK,
            );
            if !alive && k < 3 {
                continue;
            }
            let fine = world::active().generator >= 10;
            let count = if fine { 11 } else { 12 };
            for i in 0..count {
                let f = i as f32 / count as f32;
                let leaf = ray(g.sym() * 0.18 + phase + i as f32 * GOLD);
                let q = foot.lerp(end, 0.24 + f * 0.76);
                let delta = span * (wind * 0.12 + leaf * 0.29 + Y * (f * 0.57 - 0.16));
                let hue = tint.lerp(rgb(0xa7b55b), 0.45 * f * f) * g.range(0.73, 1.16);
                if fine {
                    canopy::shoot(
                        m,
                        q,
                        q + delta * 1.74,
                        Y * span * 0.08,
                        leaf.cross(Y) * span * 0.177,
                        hue,
                        canopy::FIR,
                        g,
                    );
                    continue;
                }
                lamina(
                    m,
                    q,
                    delta,
                    leaf.cross(Y) * span * 0.074,
                    span * 0.037,
                    hue,
                    NEEDLE,
                    0.16,
                );
            }
        }
    }
}

// On exposed shores palm families lean out over the water. Each blade
// receives its own transverse coordinate for the wax and parallel ribs.
fn palm_bay(m: &mut Mesh, p: Vec3, h: f32, n: Vec3, wind: Vec3, g: &mut Rng) {
    let form = variety(p, 0x50414c4d);
    let first = m.vtx.len();
    let lean = (n.with_y(0.) * 3. + ray(g.f32() * TAU) + wind * 0.64).normalize_or_zero()
        * g.range(0.23, 0.56);
    let radial = ray(g.clone().f32() * TAU);
    if world::active().generator >= 10 {
        let phase = g.f32() * TAU;
        let stem = |t: f32| {
            p + Y * ((t - 0.041) * h)
                + lean * h * (1.1 * t * t - 0.1 * t)
                + radial * (t * PI).sin() * 0.044 * h
        };
        let thick = (h * 0.0156).clamp(0.095, 0.24);
        let ink = rgb(0xa78e64).lerp(rgb(0x7e644c), g.f32());
        pipe(m, 12, BARK, 72, |t| {
            let rings = (t * 36. * TAU).cos();
            let base = 1.06 + 0.67 * (-14. * t).exp() - t * 0.23;
            (
                stem(t),
                thick * (base + rings * 0.054),
                ink * (0.84 + rings * 0.15 + t * 0.17),
                0.68 + t * 0.24,
            )
        });
        for i in 0..14 {
            let t = 0.046 + 0.23 * i as f32 / h;
            m.block(stem(t), thick * 1.23);
        }
        let palm = rgb(0x619132).lerp(rgb(0x94a546), g.f32());
        for j in 0..28 {
            let age = j as f32 / 28.;
            let start = stem(0.938 + age * 0.062);
            let d = ray(phase + GOLD * j as f32 + g.sym() * 0.19);
            let span = h * g.range(0.27, 0.44) * [0.91, 1., 1.13][form];
            let end = start
                + (d * (0.98 - 0.58 * age.powi(4))
                    + wind * [0.12, 0.21, 0.36][form]
                    + Y * (1.62 * age - [0.53, 0.85, 0.98][form]))
                    * span;
            let arch =
                span * (Y * ([0.35, 0.43, 0.54][form] - age * 0.24) + d.cross(Y) * 0.13 * g.sym());
            let tint = if j < 3 {
                rgb(0x9d783b)
            } else {
                rgb(0x2d622d).lerp(palm, age)
            };
            canopy::shoot(
                m,
                start,
                end,
                arch,
                d.cross(Y) * span * g.range(0.167, 0.238),
                tint * g.range(0.81, 1.22),
                canopy::PALM,
                g,
            );
            if j < 8 {
                let foot = stem(0.929 + age * 0.07);
                woodland::coconut(m, foot, d, thick, phase + j as f32 * GOLD);
            }
        }
        return;
    }
    palm_mesh(m, p, h, lean, g);
    if m.vtx.len() == first {
        return;
    }
    for i in 0..14 {
        let t = 0.046 + 0.23 * i as f32 / h;
        let q = p
            + Y * ((t - 0.041) * h)
            + lean * h * (1.1 * t * t - 0.1 * t)
            + radial * (t * PI).sin() * 0.044 * h;
        m.block(q, (h * 0.0148).clamp(0.105, 0.254));
    }
    let mut shaft = 0;
    let mut span = 0usize;
    for v in &mut m.vtx[first..] {
        if v.mat == BARK {
            continue;
        }
        // Each frond starts with 41 shaft vertices and follows with fans of five.
        if v.aux == 0. && shaft == 0 {
            shaft = 41;
            span = 0;
        }
        if shaft > 0 {
            v.motion = [0., v.aux, 5., -7.];
            shaft -= 1;
            continue;
        }
        let j = span % 5;
        let x = [-1., 1., 1., -1., 0.][j];
        let t = [0., 0., 0.51, 0.51, 1.][j];
        v.motion = [x, t, 5., -7.];
        span += 1;
    }
}

// Sweep the lower boughs down and turn the current year's shoots back
// towards the sky. The drooping branchlets run along a single bowed rib.
fn silver_fir(m: &mut Mesh, p: Vec3, h: f32, wind: Vec3, g: &mut Rng) {
    let form = variety(p, 0x53504652);
    let phase = g.f32() * TAU;
    let mature = world::active().generator >= 11;
    let r = h * g.range(0.021, 0.031);
    let lean = wind * g.range(0.031, 0.084);
    let axis = |t: f32| p + h * (Y * (t - 0.041) + lean * t * t);
    let wood = rgb(0x714734);
    pipe(m, 10, BARK, 15, |t| {
        (
            axis(t),
            r * (1.14 - t + 0.49 * (-18. * t).exp()),
            wood,
            0.65 + t * 0.32,
        )
    });
    for j in 0..12 {
        let t = 0.045 + 0.24 * j as f32 / h;
        m.block(axis(t), r * (1.12 - t))
    }
    let tint = rgb([0x286456, 0x3e7661, 0x256249, 0x286450][g.below(4)]);
    let fresh = rgb(0x94b45f);
    let start = (2.72 / h).clamp(0.24, 0.47);
    let spread = h * g.range(0.19, 0.262) * [0.81, 1., 1.13][form];
    for row in 0..9 {
        let age = row as f32 / 9.;
        let tier = start + age * (1. - start);
        let hue = tint.lerp(fresh, age.powi(4) * 0.62) * (0.83 + 0.27 * age);
        let whorl = 4 + g.below(2);
        for j in 0..whorl {
            let head = phase + GOLD * row as f32 + TAU * j as f32 / whorl as f32 + g.sym() * 0.28;
            let d = ray(head);
            let side = d.cross(Y);
            let length = spread
                * (1. - age).powf([0.58, 0.78, 1.1][form])
                * g.range(0.75, 1.19)
                * (1. + d.dot(wind) * 0.11);
            let root = axis(tier + g.sym() * 0.021);
            let mid = root + length * (d * 0.58 - Y * (0.39 - 0.17 * age));
            let tip = root + length * (d + Y * (0.43 * age - 0.20));
            let bough = |t: f32| bezier(root, mid, tip, t);
            let flush = (0.5 + 0.5 * (phase + head * 1.8 + age * 9.23).cos()).clamp(0., 1.);
            let lee = 0.5 + 0.5 * d.dot(wind);
            let bark = wood * (0.71 + 0.28 * age);
            pipe(m, 5, BARK, 3, |t| {
                (
                    bough(t),
                    length * (0.027 - 0.021 * t),
                    bark,
                    0.73 + 0.22 * t,
                )
            });
            let base = hue * g.range(0.76, 1.16);
            let fine = world::active().generator >= 10;
            let twigs = if fine { 15 } else { 7 };
            for j in 0..twigs {
                let f = j as f32 / (twigs - 1) as f32;
                let joint = bough(0.081 + 0.9 * f);
                let sideward = if j == twigs - 1 {
                    0.
                } else if j % 2 == 0 {
                    1.
                } else {
                    -1.
                };
                let c = base * (0.79 + f * 0.29);
                let along = (sideward * side * 0.79 + d * (0.51 + 0.37 * f)).normalize_or_zero();
                let v = along.cross(Y);
                let len = length * (0.5 - 0.22 * f) * g.range(0.81, 1.15);
                let top = joint + len * (along + Y * (0.46 * f + 0.46 * age - 0.54));
                let arch = len * (0.16 - 0.19 * age);
                if fine {
                    let tone = c.lerp(fresh, 0.09 + 0.14 * g.f32()) * g.range(0.8, 1.1);
                    let mut spray = canopy::FIR;
                    let mut shoot = joint + (top - joint) * 1.64;
                    let mut arc = -Y * arch;
                    let mut blade = v * len * 0.56;
                    let mut pigment = tone;
                    if mature {
                        let cast = (j as f32 * GOLD + age * 41. + head * 2.12).sin();
                        let lower = j % 4 == 0 || j % 4 == 3;
                        let drop = if lower {
                            (0.56 + cast * 0.32 + 0.48 * flush) * (1. - age * 0.62)
                        } else {
                            -0.21 + cast * 0.14
                        };
                        let stretch = 0.81 + 0.23 * lee + 0.16 * cast;
                        shoot = joint
                            + len
                                * (along * 1.51 * stretch
                                    + wind * 0.18
                                    + Y * ((f * 0.38 + age * 0.29 - 0.22) - drop));
                        // Lift the heel and let the tips hang in groups
                        // from warm outer boughs into the cool underside.
                        arc += len * (Y * (0.14 + 0.076 * cast) + v * (0.12 * cast));
                        blade = (v + Y * cast * 0.34) * len * (0.53 + flush * 0.15);
                        let old = rgb(0x20403a).lerp(rgb(0x706532), 0.36 * flush);
                        pigment = tone.lerp(old, if lower { 0.38 } else { 0.16 });
                        if lower || j % 5 == 0 {
                            spray = canopy::CEDAR;
                        }
                    }
                    canopy::shoot(m, joint, shoot, arc, blade, pigment, spray, g);
                    continue;
                }
                ribbon(
                    m,
                    joint,
                    top,
                    v * len * 0.053,
                    -Y * arch,
                    bark.lerp(c, 0.43),
                    0.11,
                );
                for k in 0..5 {
                    let t = k as f32 * 0.22;
                    let sign = if k == 4 {
                        0.
                    } else if k % 2 == 0 {
                        1.
                    } else {
                        -1.
                    };
                    let needle = joint.lerp(top, t) - Y * (arch * 4. * t * (1. - t));
                    let delta = len
                        * (along * 0.48
                            + v * sign * (0.39 - 0.23 * t)
                            + Y * (0.44 * t - 0.28 + 0.26 * age));
                    let width = (v - along * sign * 0.37) * len * (0.132 - 0.059 * t);
                    let hue = c.lerp(fresh, 0.49 * t.powi(3)) * g.range(0.81, 1.17);
                    ribbon(
                        m,
                        needle,
                        needle + delta,
                        width,
                        Y * len * (0.081 - 0.17 * t),
                        hue,
                        0.14 + 0.043 * t,
                    );
                }
            }
        }
    }
    for j in 0..10 {
        let d = ray(j as f32 * GOLD + phase);
        let t = j as f32 * 0.1;
        let len = h * g.range(0.041, 0.071);
        lamina(
            m,
            axis(0.944 + 0.055 * t),
            (d * (1. - t) + Y * (0.28 + t)) * len,
            d.cross(Y) * len * 0.17,
            0.,
            tint.lerp(fresh, t),
            NEEDLE,
            0.26,
        )
    }
}

pub(super) enum Canopy {
    Other,
    Fir(f32),
    Bristle(f32),
    Fallback,
}

pub(super) fn canopy(
    m: &mut Mesh,
    p: Vec3,
    n: Vec3,
    h: f32,
    kind: Kind,
    wind: Vec3,
    g: &mut Rng,
) -> Canopy {
    use Kind::*;
    let start = m.vtx.len();
    let mut form = Canopy::Other;
    match kind {
        Savanna | Grassland | Wildflowers => spreading(m, p, h, Kind::Savanna, wind, g),
        CloudForest if g.chance(0.78) || world::active().generator >= 10 => {
            spreading(m, p, h, kind, wind, g)
        }
        OrchidWood if g.chance(0.68) || world::active().generator >= 10 => {
            spreading(m, p, h, kind, wind, g)
        }
        AlpineMeadow if ((p.x * 0.391 + p.z * 0.193).sin() > -0.41) => {
            form = Canopy::Fir(h * 1.29);
            silver_fir(m, p, h * 1.29, wind, g)
        }
        Crags | AlpineMeadow => {
            form = Canopy::Bristle(h * 0.79);
            bristlecone(m, p, h * 0.79, wind, g)
        }
        PineRidge if g.chance(0.23) => {
            form = Canopy::Bristle(h * 0.82);
            bristlecone(m, p, h * 0.82, wind, g)
        }
        PineRidge => {
            form = Canopy::Fir(h);
            silver_fir(m, p, h, wind, g)
        }
        PalmBay | Dunes | SaltScrub => palm_bay(m, p, h, n, wind, g),
        _ => return Canopy::Fallback,
    }
    for v in &mut m.vtx[start..] {
        if v.mat == BARK {
            v.motion[3] = -8.;
            v.motion[0] = match kind {
                PineRidge | AlpineMeadow | Crags => 1.,
                PalmBay | Dunes | SaltScrub => 2.,
                _ => 0.,
            };
        }
    }
    form
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exposed_and_sheltered_trees_have_stable_silhouettes_and_solid_boles() {
        for seed in [19, 405, 693417, 2036, u64::MAX] {
            for kind in [
                Kind::Savanna,
                Kind::OrchidWood,
                Kind::Crags,
                Kind::PineRidge,
            ] {
                let mut random = Rng::new(seed);
                let mut m = Mesh::default();
                let base = Vec3::ZERO;
                let wind = ray(random.f32() * TAU);
                if kind == Kind::Crags {
                    bristlecone(&mut m, base, 5., wind, &mut random)
                } else if kind == Kind::PineRidge {
                    silver_fir(&mut m, base, 9., wind, &mut random)
                } else {
                    spreading(&mut m, base, 9., kind, wind, &mut random)
                }
                assert!(!m.blocks.is_empty());
                assert!(m.vtx.len() > 1700 && m.vtx.len() < 14000);
                assert!(m.idx.iter().all(|&i| (i as usize) < m.vtx.len()));
                for v in m.vtx {
                    assert!(Vec3::from(v.p).is_finite() && Vec3::from(v.n).is_normalized());
                    assert!(Vec3::from(v.col).is_finite());
                }
            }
        }
    }
}
