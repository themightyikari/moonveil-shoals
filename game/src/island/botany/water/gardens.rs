//! Low carbonate heads in the tidal gardens. Each head has one founding
//! colony. Small recruits share its ledge and the light on its outer edge.
use super::*;

// Crowns close to one another form a seam with light between their lips.
// Compare their original footprint on both sides of the tile. The smaller
// of two inseparable colonies yields to the older one. A tie is settled
// by the stable seed so that the result never depends on loading order.
fn share_light(mut a: Patch, field: &[Patch]) -> Option<Patch> {
    let mut share = 1f32;
    for b in field {
        if b.form != Form::Garden || b.seed == a.seed {
            continue;
        }
        let d = a.p - b.p;
        if d.y > b.h + 0.15 || d.y < -a.h - 0.15 {
            continue;
        }
        let extent = a.r + b.r;
        if d.x.abs().max(d.z.abs()) > extent + 0.1 {
            continue;
        }
        let fraction = (d.x.hypot(d.z) - 0.1) / extent;
        if fraction < 0.55 {
            if (a.r, a.seed) < (b.r, b.seed) {
                return None;
            }
        } else {
            share = share.min(fraction);
        }
    }
    a.r *= share;
    a.h *= share.sqrt();
    Some(a)
}

pub(super) fn space(a: Patch, field: &[Patch]) -> Option<Patch> {
    let mut a = share_light(a, field)?;
    for _ in 0..3 {
        let rise = a.h * 0.48;
        let reach = (a.r * 0.78).max(0.35 * a.h);
        if clearance::resident_clear(a.p + Y * rise, reach) {
            return Some(a);
        }
        a.r *= 0.66;
        a.h *= 0.72;
    }
    None
}

#[derive(Clone, Copy)]
struct Dye {
    bark: Vec3,
    body: Vec3,
    lip: Vec3,
    glow: f32,
}

fn dye(age: f32, tone: usize, light: f32) -> Dye {
    let (bark, body, lip) = [
        (0x772136, 0xf05447, 0xffedaa),
        (0x126178, 0x25bfac, 0xbffff2),
        (0x662565, 0xda4784, 0xffc4e1),
        (0x913327, 0xff922e, 0xffeb81),
        (0x484494, 0x8180dc, 0xe7ceff),
    ][tone];
    Dye {
        bark: rgb(bark),
        body: rgb(body) * (0.86 + 0.18 * age),
        lip: rgb(lip),
        glow: (0.42 + 0.21 * age) * light,
    }
}

// A crowded tabletop of ascending branchlets. An open skirt of crooked
// forks converges just below the scalloped, much denser growing surface.
fn acropora(
    m: &mut Mesh,
    p: Vec3,
    width: f32,
    h: f32,
    phase: f32,
    ink: Dye,
    fine: bool,
    seed: u64,
) {
    let mut g = Rng::new(seed);
    let growth = m.vtx.len();
    let count = 8 + g.below(5);
    let lean = ray(phase) * width * 0.074;
    let stem = |t: f32| p + Y * (h * (0.42 * t - 0.035)) + lean * t;
    let scale = width.min(h);
    pipe(m, if fine { 9 } else { 5 }, CORAL, 4, |t| {
        (
            stem(t),
            scale * (0.173 - 0.08 * t),
            ink.bark.lerp(ink.body, 0.39 * t),
            0.56 + 0.39 * t,
        )
    });
    let sway = ray(phase + PI * 0.5);
    let tuft = |m: &mut Mesh, start: Vec3, top: Vec3, width: f32, tint: Vec3| {
        let first = m.vtx.len();
        let belly = (top - start).cross(Y) * 0.23;
        pipe(
            m,
            if fine { 5 } else { 3 },
            CORAL,
            if fine { 3 } else { 1 },
            |t| {
                (
                    start.lerp(top, t) + belly * t * (1. - t),
                    width * (1. - 0.46 * t.powi(3) - 0.079 * (t * PI * 1.52).sin()),
                    tint.lerp(ink.lip, 0.08 * t + 0.79 * t.powi(4))
                        .lerp(rgb(0xfff5cb), 0.28 * t.powi(7)),
                    0.73 + 0.27 * t,
                )
            },
        );
        for v in &mut m.vtx[first..] {
            let light = ((v.aux - 0.73) / 0.27).max(0.);
            v.motion[3] = ink.glow * light.powi(4);
        }
    };
    for i in 0..count {
        let a = phase + (i as f32 + g.sym() * 0.21) * TAU / count as f32;
        let d = ray(a);
        let right = d.cross(Y);
        let length = width * g.range(0.61, 0.82);
        let rise = h * g.range(0.57, 0.69);
        let off = width * g.sym() * 0.076;
        let root = stem(g.range(0.43, 0.96));
        let end = p + d * length + right * off + Y * rise;
        let branch = |t: f32| root.lerp(end, t) + (Y * h * 0.34 + sway * off) * t * (1. - t);
        let hue = ink.body.lerp(ink.lip, g.range(0.01, 0.26));
        pipe(
            m,
            if fine { 6 } else { 4 },
            CORAL,
            if fine { 5 } else { 2 },
            |t| {
                (
                    branch(t),
                    scale * (0.093 - 0.056 * t),
                    ink.bark.lerp(hue, 0.31 + 0.69 * t),
                    0.68 + 0.25 * t,
                )
            },
        );
        let mut buds = Rng::new(seed ^ (0x65d7 + i as u64));
        let levels = if fine { 5 } else { 2 };
        for j in 0..levels {
            let t = 1. - 0.72 * j as f32 / (levels - 1) as f32;
            let origin = branch(t);
            let f = p
                + (origin - p).with_y(0.)
                + Y * (h * (0.8 + buds.sym() * 0.075))
                + d * (width * 0.073 * t);
            tuft(m, origin, f, scale * (0.035 + 0.022 * (1. - t)), hue);
            if fine && j < 4 {
                // An outer fork flowers toward the gap between two arms.
                let step = right * (width * t * 0.183 * if j % 2 == 0 { 1. } else { -1. });
                let side = origin + step + Y * (0.076 * h);
                twig(
                    m,
                    origin,
                    side,
                    scale * 0.043,
                    scale * 0.027,
                    ink.body,
                    hue,
                    CORAL,
                );
                tuft(m, side, f + step - Y * h * 0.039, scale * 0.033, hue);
            }
        }
    }
    for v in &mut m.vtx[growth..] {
        v.mat = colonies::tissue(1);
    }
}

// A perforated fan. Connections share a single surface and phase, keeping
// their junctions intact when an approaching swimmer pushes the crown.
fn gorgonian(
    m: &mut Mesh,
    p: Vec3,
    width: f32,
    h: f32,
    phase: f32,
    ink: Dye,
    fine: bool,
    seed: u64,
) {
    let first = m.vtx.len();
    let across = ray(phase + FRAC_PI_2);
    let current = ray(phase);
    let scale = width.min(h);
    let mut g = Rng::new(seed);
    let curl = g.sym() * 0.26;
    let fan = |u: f32, t: f32| {
        let arc = (u * 1.13).sin() * (0.72 + 0.28 * t);
        let lobe = (u * 9. + phase).sin() * 0.046 + (u * 5. - phase).sin() * 0.042;
        let y = (0.93 - 0.49 * u * u + lobe) * t;
        let x = (arc + 0.034 * (u * 12. + t * 6.).sin() * t) * t;
        let z = (curl * u * u + 0.074 * (u * 7. + phase + t * 1.74).sin() + 0.112 * t) * t;
        p + Y * (h * (0.075 + 0.88 * y)) + width * (x * across + z * current)
    };
    twig(
        m,
        p - Y * h * 0.07,
        fan(0., 0.15),
        scale * 0.081,
        scale * 0.036,
        ink.bark * 0.76,
        ink.body,
        CORAL,
    );
    let segments = if fine { 19 } else { 8 };
    for i in 0..=segments {
        let u = (2. * i as f32 / segments as f32) - 1.;
        let steps = if fine { 8 } else { 4 };
        let end = 1. - g.f32() * 0.09;
        let hue = ink.body.lerp(ink.lip, g.f32() * 0.19);
        pipe(m, if fine { 5 } else { 3 }, CORAL, steps, |t| {
            let r = scale * (0.014 + 0.018 * (1. - t).powi(2));
            (
                fan(u, t * end),
                r,
                ink.bark.lerp(hue, t.sqrt()).lerp(ink.lip, 0.73 * t.powi(6)),
                0.62 + 0.38 * t,
            )
        });
        if !fine {
            continue;
        }
        for j in 2..=7 {
            let t = j as f32 / 8.;
            let v = u + 2. / segments as f32;
            let base = fan(u, t * end);
            if i < segments && g.chance(0.80) {
                let to = fan(v, (t + g.sym() * 0.109).min(0.89));
                twig(
                    m,
                    base,
                    to,
                    0.009 * scale,
                    0.007 * scale,
                    hue * 0.76,
                    hue,
                    CORAL,
                );
            }
            if j >= 4 {
                let next = fan((u + g.sym() * 0.08).clamp(-1., 1.), (t + 0.116) * end);
                let tip = next + current * scale * g.sym() * 0.052;
                twig(
                    m,
                    base,
                    tip,
                    scale * 0.012,
                    scale * 0.009,
                    hue,
                    ink.lip,
                    CORAL,
                );
            }
        }
    }
    for v in &mut m.vtx[first..] {
        let d = Vec3::from(v.p) - p;
        v.mat = colonies::tissue(2);
        let bend = ((d.y / h).max(0.) + d.dot(across).abs() / width * 0.33).min(1.);
        v.motion = [
            (h * 0.084).min(0.17) * bend * bend,
            phase,
            0.72,
            ink.glow * bend.powi(3) * 0.81,
        ];
    }
}

// Ruffled cabbage corals bear broad overlapping leaves with rolled edges.
// Each whorl rises from the same attachment point in the old skeleton.
fn whorl(m: &mut Mesh, p: Vec3, width: f32, h: f32, phase: f32, ink: Dye, fine: bool, seed: u64) {
    let mut g = Rng::new(seed);
    let n = if fine { 24 } else { 10 };
    let radial = if fine { 7 } else { 3 };
    let hinge = plate_hinge(p, width);
    let turns = 6 + g.below(4);
    for j in 0..turns {
        let tier = j as f32 / (turns - 1) as f32;
        let a = phase + j as f32 * GOLD + g.sym() * 0.32;
        let span = g.range(0.77, 1.32);
        let len = width * (0.88 - 0.48 * tier) * g.range(0.8, 1.09);
        let rise = h * (0.31 + tier * 0.47);
        for i in 0..=radial {
            let t = i as f32 / radial as f32;
            for k in 0..=n {
                let u = 2. * k as f32 / n as f32 - 1.;
                let angle = a + u * span;
                let d = ray(angle);
                let ridge = (angle * 13. + 1.1 * t).cos();
                let edge = (angle * 5. + 0.34 * phase).sin();
                let fold = (a + angle * 7. + t * 2.2 + ridge * 0.29).sin();
                let notch = (0.5 + 0.5 * fold).powi(5);
                let scallop = 0.94 + 0.05 * edge + 0.022 * ridge - notch * 0.137 * t.powi(2);
                let drift = 1. - 0.26 * u.powi(4);
                let r = drift * scallop * len * (t * 1.61).sin();
                let y = rise * (0.33 * t + 0.67 * t * t)
                    + h * t * (0.07 * edge + 0.022 * ridge - 0.08 * u * u + 0.10 * u);
                let norm = (Y * (1.1 - 0.84 * t) - d * (0.26 + 0.53 * t)
                    + d.cross(Y) * (0.22 * ridge + 0.38 * fold * t))
                    .normalize();
                let rim = t.powi(8);
                let band = (t * 17.2 + a + notch + 0.63 * ridge).sin();
                let col = ink
                    .bark
                    .lerp(ink.body, t.sqrt())
                    .lerp(ink.lip, 0.83 * rim + 0.12 * t * (1. + band) * (1. - rim))
                    .lerp(rgb(0xfff3d8), rim * (0.18 + 0.13 * fold));
                let id = m.v(
                    p + d * r + Y * y,
                    norm,
                    col * (0.91 + 0.096 * ridge),
                    CORAL,
                    0.69 + 0.31 * t,
                );
                m.motion([0., hinge[0], hinge[1], ink.glow * (0.085 * t + 0.91 * rim)]);
                if i > 0 && k > 0 {
                    stitch(m, id, n + 1);
                }
            }
        }
    }
}

pub(super) fn grow(m: &mut Mesh, a: &Patch, fine: bool, phase: f32) {
    let Patch { p, h, r, seed, .. } = *a;
    let grove = a.colony.expect("tidal patch");
    let mut g = Rng::new(seed ^ 0x636f72616c73);
    let ancestry = (grove.family + g.sym() * 0.147).rem_euclid(1.);
    let shape = if ancestry < 0.35 {
        0
    } else if ancestry < 0.63 {
        1
    } else {
        2
    };
    let tone = if g.chance(0.36) {
        3 + g.below(2)
    } else {
        grove.tone
    };
    let ink = dye(grove.age, tone, grove.glow);
    let sibling = dye(grove.age, (tone + 1 + g.below(4)) % 5, grove.glow);
    let height = h * g.range(0.19, 0.34);
    let stone = rgb(0x986f5b)
        .lerp(rgb(0x497767), g.f32())
        .lerp(ink.bark, 0.18);
    let strike = if a.slope.length_squared() > 0.06 {
        a.slope.z.atan2(a.slope.x) + FRAC_PI_2
    } else {
        phase + FRAC_PI_2
    };
    outcrop(m, p - Y * height * 0.14, r, height, strike, stone, fine);
    m.block(p + Y * height * 0.35, (height * 0.57).min(r * 0.37));
    let center = p + Y * h * 0.45;
    // A small physical core and actual branch surfaces decide swimmer
    // contact. Reserve the wider, changing crown for passing fish.
    m.soft_block(center, (h * 0.4).min(r * 0.66));
    let anchor = p + Y * height * 0.49;
    let size = h - height * 0.49;
    if fine && h > 1.35 {
        m.features
            .push((p + Y * h * 0.56, ray(phase), r.max(0.55 * h), 8));
    }
    if fine && std::env::var_os("MOONVEIL_GARDEN_LOG").is_some() {
        eprintln!("Garden {} {} {} {h} {r} {shape}", p.x, p.y, p.z);
    }
    match shape {
        0 => acropora(m, anchor, r * 0.98, size, phase, ink, fine, seed),
        1 => gorgonian(m, anchor, r * 0.94, size, phase, ink, fine, seed),
        _ => whorl(m, anchor, r, size, phase, ink, fine, seed),
    }
    if h < 0.87 {
        return;
    }
    let outer = if h > 1.61 { 2 + g.below(2) } else { 1 };
    for j in 0..outer {
        let a = strike + GOLD * j as f32 + g.sym() * 0.44;
        let d = ray(a);
        let q = p + d * r * 0.53 - Y * height * 0.086;
        let shelf = height * g.range(0.67, 1.08);
        outcrop(m, q, r * 0.41, shelf, a + 0.27, stone * 0.87, false);
        let b = q + Y * shelf * 0.56;
        let dye = if j == 1 { ink } else { sibling };
        let width = r * g.range(0.27, 0.39);
        let rise = h * g.range(0.18, 0.43);
        if j == 0 && shape != 1 && g.chance(0.71) {
            gorgonian(
                m,
                b,
                width,
                rise,
                phase + 0.51,
                dye,
                false,
                seed.wrapping_add(1),
            );
        } else {
            for k in 0..if fine { 3 } else { 1 } {
                let f = k as f32 * 0.39;
                let q = b + Y * rise * f * 0.38 - d * width * f * 0.21;
                scroll(
                    m,
                    q,
                    width * (1. - f * 0.44),
                    rise * 0.37,
                    a + f * 4.13,
                    dye.body,
                    dye.lip,
                    dye.glow,
                    fine && h > 1.3,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn neighboring_crowns_share_space_across_a_tile_seam() {
        let a = Patch {
            colony: None,
            p: vec3(-65., -4., 81.),
            seed: 23,
            bed: 1,
            form: Form::Garden,
            h: 1.37,
            r: 1.47,
            spread: 1.82,
            slope: Vec3::ZERO,
        };
        let b = Patch {
            p: a.p + Vec3::X * 2.31,
            seed: 91,
            ..a
        };
        let c = Patch {
            p: a.p + Vec3::Z * 0.53,
            seed: 87,
            r: 0.38,
            ..a
        };
        let left = share_light(a, &[a, b, c]).unwrap();
        let right = share_light(b, &[c, b, a]).unwrap();
        assert!((left.r - right.r).abs() < 0.0001);
        assert!((left.r + right.r + 0.1 - a.p.distance(b.p)).abs() < 0.0001);
        assert!(share_light(c, &[c, b, a]).is_none());
        assert_eq!(left.h, share_light(a, &[c, b, a]).unwrap().h);
    }

    #[test]
    fn tidal_colonies_fit_their_growth_and_sway_reservations() {
        let mut forms = [false; 3];
        for i in 0..66u64 {
            let h = 0.51 + (i % 17) as f32 * 0.25;
            let r = h * if i % 2 == 0 { 0.65 } else { 1.26 };
            let a = Patch {
                colony: Some(ecology::Grove {
                    cover: 0.9,
                    canopy: 0.85,
                    family: (i % 13) as f32 / 13.,
                    age: 0.71,
                    tone: i as usize % 3,
                    glow: 0.89,
                    flow: 1.56,
                    stand: Default::default(),
                }),
                p: vec3(-611.8, -6.4, 256.03),
                seed: i * 109583 + 14,
                bed: 1,
                form: Form::Garden,
                h,
                r,
                spread: 1.07 * r + 0.24,
                slope: vec3(0.34, 0., -0.41),
            };
            for fine in [false, true] {
                let mut m = Mesh::default();
                anchor(&mut m, &a, fine);
                assert_eq!(m.features.len(), usize::from(fine && h > 1.35));
                assert!(m
                    .features
                    .iter()
                    .all(|&(_, n, size, id)| id == 8 && n.is_normalized() && size >= r));
                assert!(m.vtx.len() > 128);
                assert!(m.idx.iter().all(|&j| (j as usize) < m.vtx.len()));
                for v in &m.vtx {
                    let d = Vec3::from(v.p) - a.p;
                    let sway = v.motion[0] * 1.124;
                    assert!(d.y <= h && d.y >= -0.251 * h);
                    assert!(d.with_y(0.).length() + sway < a.spread, "seed={i}, d={d:?}");
                    assert!(Vec3::from(v.n).is_normalized());
                    assert!(v.motion.iter().all(|f| f.is_finite()));
                    if (CORAL..CORAL + 0.01).contains(&v.mat) {
                        if sway > 0. {
                            forms[1] = true;
                        } else if v.motion[2] < -16384. {
                            forms[2] = true;
                        } else {
                            forms[0] = true;
                        }
                    }
                }
            }
        }
        assert_eq!(forms, [true; 3]);
    }
}
