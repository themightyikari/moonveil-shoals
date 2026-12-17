//! Additional stands beyond the original cove. The placement domains are
//! independent so extending a forest cannot change a reef in the next bay.
use super::*;

fn anchorage(p: Vec3, dx: f32, dz: f32) -> Vec3 {
    root(p.x + dx, p.z + dz)
}
fn palette(d: Habitat, g: &mut Rng) -> (Vec3, Vec3) {
    (rgb(d.pigment[g.below(6)]), rgb(d.tips[g.below(4)]))
}

// Wake of small bubbles over a vent or drifting luminous plankton, moving
// around a common velocity field but with independent ages and rise speeds.
fn shoal_light(m: &mut Mesh, p: Vec3, tint: Vec3, r: f32, h: f32, n: usize, g: &mut Rng) {
    for _ in 0..n {
        let o = p + ray(g.f32() * TAU) * r * g.f32().sqrt();
        let s = g.range(0.008, 0.041);
        let phase = [
            g.f32(),
            g.range(0.12, 0.27),
            g.range(0.61, 1.14) * h,
            g.range(0.31, 1.29),
        ];
        let first = m.vtx.len() as u32;
        let c = tint * g.range(0.45, 1.19);
        for d in [Y, Vec3::X, Vec3::Z, -Vec3::X, -Vec3::Z, -Y] {
            m.v(o + d * s, d, c, 11., 1.);
            m.motion(phase);
        }
        for k in 0..4 {
            let a = first + 1 + k;
            let b = first + 1 + (k + 1) % 4;
            m.tri(first, b, a);
            m.tri(a, b, first + 5);
        }
    }
}

// Weathered marble drums. A helical band of copper staining, shallow
// channels and eroded joints break the repeating silhouette. An oblique
// fracture runs across the entire section of a collapsed pillar.
pub(crate) fn drum(m: &mut Mesh, p: Vec3, h: f32, r: f32, lean: Vec3, broken: bool, g: &mut Rng) {
    let a = g.f32() * TAU;
    let color = rgb([0xd6ccac, 0xf4dcae, 0xe8cca0, 0xe7d7ae][g.below(4)]);
    let width = 72;
    let mut rings = vec![
        (-0.56, 1.43),
        (0.10, 1.44),
        (0.15, 1.42),
        (0.18, 1.28),
        (0.24, 1.31),
        (0.30, 1.3),
        (0.34, 1.13),
        (0.4, 1.13),
    ];
    let body = if broken { h - 0.44 } else { h - 1.02 };
    let count = (body / 0.76).ceil() as usize;
    let mut seams = Vec::new();
    for k in 0..count {
        let t = k as f32 / count as f32;
        let y = 0.42 + body * t;
        let s = 1. - 0.13 * t + 0.04 * (PI * t).sin();
        seams.push(rings.len());
        rings.extend([
            (y, s * 0.946),
            (y + 0.036, s),
            (y + body / count as f32 - 0.028, s),
        ]);
    }
    rings.push((body + 0.42, 0.86));
    if !broken {
        rings.extend([
            (h - 0.57, 1.),
            (h - 0.48, 1.06),
            (h - 0.41, 0.98),
            (h - 0.3, 1.27),
            (h - 0.23, 1.35),
            (h - 0.08, 1.4),
            (h - 0.04, 1.39),
            (h, 1.29),
        ]);
    }
    rings.push((h, 0.));
    for (j, &(y, s)) in rings.iter().enumerate() {
        let f = y / h;
        for i in 0..=width {
            let theta = TAU * i as f32 / width as f32;
            let d = ray(theta);
            let flute = (theta * 18.).sin();
            let carved = y >= 0.42 && y <= body + 0.42;
            let noise = (13. * theta + f * 2. + a).sin() * 0.019
                + (23. * theta - f * 1.2 + a).cos() * 0.014;
            let offset = if broken {
                s * f.max(0.).powi(9) * r * (0.63 * (a + theta).sin() + noise * 6.)
            } else {
                0.
            };
            let scrape = if carved {
                flute * 0.046 + noise * 0.73
            } else {
                noise
            };
            let width_here = r * s * (1. + scrape);
            let q = p + Y * (y + offset) + lean * f + d * width_here;
            let mut n = if carved {
                d + ray(theta - FRAC_PI_2) * (18. * theta).cos() * 0.34
            } else {
                d
            };
            if s == 0. {
                n = Y
            } else if j > 0 {
                n += Y * ((rings[j - 1].1 - s) * 3.9).clamp(-1., 1.3)
            }
            let algae = ((theta * 2. + f * 6.5 + a).sin() * 0.38 + 0.66 - f * 0.89 + noise * 5.)
                .clamp(0., 1.);
            let c = color.lerp(rgb(0x568e78), algae) * (0.98 + 0.084 * flute + noise * 2.);
            let k = m.v(
                q,
                n.normalize(),
                c,
                1.,
                if seams.contains(&j) {
                    0.52
                } else {
                    (0.7 + f * 0.5).clamp(0.4, 1.)
                },
            );
            if j > 0 && i > 0 {
                stitch(m, k, width + 1)
            }
        }
    }
    let n = (h / (r * 1.12)).ceil() as usize;
    for i in 0..n {
        m.block(p + (lean + Y * h) * (i as f32 + 0.5) / n as f32, r * 1.06);
    }
    for j in 0..4 {
        let ang = a + GOLD * j as f32;
        let u = g.range(0.07, 0.87);
        let foot = p + (lean + Y * h) * u + ray(ang) * r * (0.91 - u * 0.11);
        if j == 0 || j == 2 {
            let (c, t) = palette(BEDS[6], g);
            plate(m, foot, r * g.range(0.46, 1.19), c, t, ang, false);
        } else {
            grass(m, foot, r * g.range(0.53, 0.99), g);
        }
    }
    let top = p + lean + Y * h;
    grass(m, top, r * 0.94, g);
    place(
        m,
        Colony(Plume),
        top - Y * 0.11,
        r * 0.89,
        Quat::from_rotation_y(a),
        BEDS[6],
        g,
    );
}

struct Pillar {
    foot: Vec3,
    axis: Vec3,
    radius: f32,
}
fn court_kelp(m: &mut Mesh, p: Vec3, h: f32, g: &mut Rng, pillars: &[Pillar]) {
    let start = (m.vtx.len(), m.idx.len(), m.blocks.len());
    let sites = m.harvest.len();
    kelp(m, p, h, g);
    // The crown drifts farther than its holdfast. Check the bent stipe
    // and each blade against the leaning drum, including the flared capital.
    for column in pillars {
        if (p - column.foot).with_y(0.).length_squared() > 64. {
            continue;
        }
        let inv = 1. / column.axis.length_squared();
        if m.vtx[start.0..].iter().any(|v| {
            let d = Vec3::from(v.p) - column.foot;
            let t = (d.dot(column.axis) * inv).clamp(0., 1.);
            let spread = if t < 0.13 || t > 0.8 { 1.44 } else { 1.05 };
            (d - column.axis * t).length_squared() < (column.radius * spread + 0.25).powi(2)
        }) {
            // Discard the whole plant. Trimming individual blades leaves
            // a visible cut and changes neither the side current nor sway.
            m.vtx.truncate(start.0);
            m.idx.truncate(start.1);
            m.blocks.truncate(start.2);
            m.harvest.truncate(sites);
            break;
        }
    }
}

fn court(m: &mut Mesh, eye: Vec3) -> Vec<Pillar> {
    let mut g = Rng::new(address(51, eye.x, eye.z, 0));
    let spin = g.sym() * 0.22;
    let cross = ray(spin);
    let along = ray(spin - FRAC_PI_2);
    let mut pillars = Vec::new();
    let mut rows = Vec::new();
    for side in [-1., 1.] {
        for row in 0..5 {
            let mut rng = Rng::new(address(52, eye.x + side, eye.z, row));
            let offset = cross * side * 4.18 + along * (5.72 + row as f32 * 4.33);
            let p = anchorage(eye, offset.x, offset.z);
            let ruined = if row == 0 {
                side > 0.
            } else {
                rng.chance(0.58)
            };
            let h = (if ruined {
                rng.range(1.59, 4.55)
            } else {
                (eye.y - p.y + 1.38).clamp(4.9, 8.67)
            })
            .min(-p.y - 0.67);
            if h < 1.4 {
                continue;
            }
            let radius = rng.range(0.57, 0.79);
            let lean = ray(TAU * rng.f32())
                * h
                * if ruined {
                    rng.range(0.053, 0.26)
                } else {
                    0.029
                };
            if world::active().generator >= 5 {
                pillars.push(Pillar {
                    foot: p,
                    axis: lean + Y * h,
                    radius,
                });
            }
            rows.push((p, h, radius, lean, ruined, rng));
        }
    }
    for (p, h, radius, lean, ruined, mut rng) in rows {
        drum(m, p, h, radius, lean, ruined, &mut rng);
        for j in 0..5 {
            let a = j as f32 * GOLD + spin;
            let length = if !pillars.is_empty() && (j == 2 || j == 4) {
                2.57
            } else {
                1.65
            };
            let q = anchorage(p, a.cos() * length, a.sin() * length);
            if q.y > -2. {
                continue;
            }
            if j == 2 || j == 4 {
                court_kelp(
                    m,
                    q,
                    (-q.y - 0.63).min(rng.range(2.82, 6.35)),
                    &mut rng,
                    &pillars,
                )
            } else {
                let c = boulder(m, q, vec3(0.74, 0.44, 0.54), BEDS[6], &mut rng, false);
                grass(m, c, 0.7, &mut rng);
            }
        }
    }
    pillars
}

// Accreted mineral chimneys, uneven terraces and collars of hot precipitate.
// Width tapers at the throat, then folds back down to a dark inner vent.
fn smoker(m: &mut Mesh, p: Vec3, h: f32, r: f32, g: &mut Rng) {
    let phase = g.f32() * TAU;
    let drift = ray(phase) * h * 0.15;
    let mut profile = vec![(-0.25, 1.24)];
    for j in 0..19 {
        let t = j as f32 / 19.;
        profile.push((t, 1.12 - 0.75 * t + g.sym() * 0.093));
    }
    profile.extend([
        (0.98, 0.39),
        (1., 0.45),
        (1.013, 0.39),
        (1., 0.28),
        (0.97, 0.22),
        (0.9, 0.),
    ]);
    let heat = rgb([0xffbf49, 0xff7733, 0xff4d28][g.below(3)]);
    let stone = rgb(0x352941);
    for (i, (t, w)) in profile.into_iter().enumerate() {
        let o = p + drift * t * t + Y * h * t;
        for j in 0..=28 {
            let a = TAU * j as f32 / 28.;
            let d = ray(a);
            let rough = (5. * a + phase + t * 6.).sin() * 0.19 + (10. * a - t * 2.).cos() * 0.081;
            let q =
                o + w * r * (d * (1. + rough) + Y * (0.18 * (a * 4. + phase).sin() + rough * 0.55));
            let vein = ((a * 5.3 + 2. * t + phase).sin() * 0.5 + 0.5).powi(6);
            let color = stone.lerp(
                heat,
                (0.23 + rough * 0.53 + vein * 0.32) * (0.53 + t * 0.79),
            );
            let n = if i >= 23 {
                -d
            } else {
                (d + Y * 0.3).normalize()
            };
            let rim = (21..=23).contains(&i);
            let k = m.v(
                q,
                n,
                if rim { heat } else { color },
                if rim { LIGHT } else { 3. },
                if i >= 24 { 0.19 } else { 0.89 },
            );
            if i > 0 && j > 0 {
                stitch(m, k, 29);
            }
        }
    }
    for j in 0..8 {
        let t = j as f32 * 0.122;
        let center = p + drift * t * t + Y * h * t;
        m.block(center, (1. - 0.5 * t) * r);
        if j % 2 == 0 && g.chance(0.52) {
            let d = ray(phase + GOLD * j as f32);
            let base = center + d * r * (0.53 - 0.21 * t);
            let color = rgb(0xce3c32);
            plate(
                m,
                base,
                r * g.range(0.49, 1.08),
                color,
                heat * 0.87,
                phase,
                true,
            );
        }
    }
    shoal_light(
        m,
        p + drift + Y * h,
        heat * 0.79,
        r * 0.35,
        2.4 + r * 2.,
        42,
        g,
    );
}

// Multi-arm spirals with a spine and successive feathered growth pairs.
// Use live material for the feeding tips against the darkest pelagic water.
fn spiral(m: &mut Mesh, p: Vec3, h: f32, g: &mut Rng) {
    let a = g.f32() * TAU;
    let (base, tip) = palette(BEDS[5], g);
    let tip = tip * 0.81;
    for k in 0..2 + g.below(2) {
        let b = a + TAU * k as f32 / 3.;
        let height = h * g.range(0.68, 1.14);
        let handed = if g.chance(0.5) { 1. } else { -1. };
        let path = |t: f32| {
            p + height * (Y * t + ray(b) * t * 0.13 + ray(b + t * handed * 9.8) * t.sqrt() * 0.127)
        };
        let start = m.vtx.len();
        pipe(m, 7, CORAL, 57, |t| {
            (
                path(t),
                height * (0.014 - 0.010 * t),
                base.lerp(tip, t * 0.6),
                0.91,
            )
        });
        for j in 0..48 {
            let t = 0.085 + j as f32 * 0.018;
            let o = path(t);
            let v = ray(b + handed * t * 9.8);
            for side in [-1., 1.] {
                let breadth = (1. - t * 0.78) * 0.077 * height * g.range(0.77, 1.26);
                let q = o + breadth * (v * side + 0.65 * Y);
                let arc = ray(b + FRAC_PI_2 + handed * t * 9.8) * breadth * 1.12;
                pipe(m, 4, CORAL, 5, |u| {
                    (
                        o.lerp(q, u) + arc * (u * (1. - u)),
                        height * (0.006 - u * 0.003),
                        base.lerp(tip, u * u),
                        0.94,
                    )
                });
                if g.chance(0.71) {
                    let bright = tip * g.range(0.47, 0.93);
                    twig(
                        m,
                        q,
                        q + Y * height * g.range(0.004, 0.009),
                        height * 0.004,
                        height * 0.002,
                        bright,
                        bright,
                        CORAL,
                    );
                }
            }
        }
        for v in &mut m.vtx[start..] {
            let t = ((v.p[1] - p.y) / height).clamp(0., 1.);
            v.motion = [0.15 * t * t, a, 0.71, 0.37 + t * 0.45];
        }
    }
}

fn overstory(m: &mut Mesh, eye: Vec3, i: usize) {
    let mut g = Rng::new(address(54, eye.x, eye.z, i));
    let seed_angle = TAU * g.f32();
    let mirror = if g.chance(0.5) { 1. } else { -1. };
    let pillars = if i == 6 { court(m, eye) } else { Vec::new() };
    for j in 0..24 {
        let mut g = Rng::new(address(55, eye.x, eye.z, j));
        let near = j < 8;
        let (x, z) = if near {
            let side = if j % 2 == 0 { 1. } else { -1. };
            let u = (j / 2) as f32;
            (
                (3.7 + u * 1.19 + g.sym() * 0.59) * side * mirror,
                -(5.51 + u * 2.59 + g.sym() * 0.77),
            )
        } else {
            let a = seed_angle + j as f32 * GOLD;
            let distance = g.range(8.8, 21.9);
            (a.cos() * distance, a.sin() * distance - 5.)
        };
        if x.abs() < 2.71 && z > -13. && z < 3. {
            continue;
        }
        let p = anchorage(eye, x, z);
        if p.y > -1.72 || (p.y - eye.y).abs() > 20. {
            continue;
        }
        let room = (-p.y - 1.02)
            .min((eye.y - p.y + if j < 2 { -0.7 } else { 2.8 }).max(1.64))
            .min(10.8);
        let size = if j < 2 {
            [0.82, 0.73, 0.84, 0.77, 0.78, 0.73, 0.88][i]
        } else {
            1.
        };
        let h = if world::active().generator >= 5 {
            let s = habitat::column(p.x, p.z);
            let patch = ecology::grove(world::active().seed, p, Y, &s);
            // Keep a few old heads on the entrance shoulders. The young
            // tables and fans below them now grow with the tidal field.
            if i == 1 && (patch.cover < 0.19 || !near || !matches!(j, 1 | 2 | 5 | 6)) {
                continue;
            }
            if i == 2 && (patch.stand.sun > 0.47 || patch.stand.roots > 0.65) {
                continue;
            }
            if !near && !g.chance(0.27 + 0.73 * patch.cover) {
                continue;
            }
            let old = if near {
                g.range(0.64, 1.04)
            } else {
                0.32 + patch.age * 0.75
            };
            if i == 1 {
                (room * old * size * 0.69).min(3.3)
            } else {
                room * old * size
            }
        } else {
            room * g.range(0.61, 1.01) * size
        };
        if ecology::reserved(p + Y * h * 0.45, h * 1.04 + 1.2) {
            continue;
        }
        let d = if near {
            BEDS[i]
        } else {
            local_bed(p + Y * h * 0.86, j)
        };
        let (c, tip) = palette(d, &mut g);
        let radius = (h * 0.29).clamp(0.39, 2.08);
        let dir = ray(g.sym() * 0.48);
        if i == 2 || i == 6 {
            let high = (h * 1.79).min(-p.y - 0.64).min(13.2);
            let grove = i == 2 && world::active().generator >= 5;
            let siblings = if grove {
                2 + g.below(4)
            } else if i == 2 {
                4
            } else {
                1
            };
            for k in 0..siblings {
                let (x, z) = if grove {
                    let d = ray(seed_angle + GOLD * k as f32 + g.sym() * 0.24);
                    let s = (k as f32).sqrt() * g.range(0.84, 1.13);
                    (s * d.x, s * d.z)
                } else {
                    (0.62 * k as f32, g.sym() * 1.3)
                };
                let q = anchorage(p, x, z);
                let size = if grove {
                    ((-q.y - 1.29).min(15.3) * g.range(0.61, 1.)).min(high * 1.18)
                } else {
                    (high * g.range(0.63, 1.07)).min(-q.y - 0.67)
                };
                if size > 1.6 {
                    court_kelp(m, q, size, &mut g, &pillars)
                }
            }
            if grove {
                // Keep the rock below knee height. An old generic reef
                // generator filled the middle of each kelp bed with stone.
                if g.chance(0.36) {
                    let w = radius.min(0.85);
                    boulder(
                        m,
                        p - Y * w * 0.18,
                        vec3(w, w * 0.34, w * 0.76),
                        d,
                        &mut g,
                        false,
                    );
                }
                continue;
            }
            if i == 6 && near {
                continue;
            }
        }
        if i == 3 && (near || g.chance(0.53)) {
            smoker(m, p, h * 1.06, radius * 0.68, &mut g);
            for k in 0..3 {
                let a = GOLD * k as f32 + seed_angle;
                let q = anchorage(p, radius * a.cos(), radius * a.sin());
                smoker(m, q, h * g.range(0.31, 0.73), radius * 0.35, &mut g);
            }
            continue;
        }
        let base = boulder(
            m,
            p,
            vec3(radius * 1.04, radius * 0.9, radius),
            d,
            &mut g,
            near,
        );
        let reach = (h - (base.y - p.y)).max(0.53);
        let foot = base - Y * 0.088 * reach;
        let tilt = Quat::from_rotation_y(g.sym() * 0.41);
        match i {
            0 => {
                if j % 3 == 0 {
                    place(m, Veil, foot, reach, tilt, d, &mut g);
                } else {
                    fan(m, foot, Y * reach, dir * reach * 0.67, c, tip, true, &mut g);
                }
                for k in 0..4 {
                    let t = k as f32 * 0.22;
                    let side = ray(seed_angle + GOLD * k as f32);
                    let o = base + radius * (side * (0.85 - t * 0.7) - Y * (0.62 - t * 0.76));
                    place(
                        m,
                        if k % 2 == 0 { Leaf } else { Jewel },
                        o,
                        radius * g.range(0.58, 1.22),
                        tilt,
                        d,
                        &mut g,
                    );
                }
            }
            1 => {
                place(
                    m,
                    Colony([Antler, Torch, Lace, Rose][j % 4]),
                    foot,
                    reach,
                    tilt,
                    d,
                    &mut g,
                );
                if near {
                    antlers(m, base, radius * 0.92, c, tip, false, &mut g)
                }
            }
            4 if j % 4 == 1 || j % 4 == 2 || g.chance(0.21) => {
                let len = reach * g.range(0.67, 0.94);
                let cap = boulder(
                    m,
                    foot,
                    vec3(radius * 0.57, len * 0.89, radius * 0.64),
                    d,
                    &mut g,
                    true,
                );
                let count = 6 + g.below(5);
                for k in 0..count {
                    let t = k as f32 / count as f32;
                    let a = seed_angle + GOLD * k as f32;
                    let s = (1.21 - 0.61 * t) * radius * g.range(0.70, 1.25);
                    let b = foot.lerp(cap, t) + ray(a) * s * 0.49;
                    plate(m, b, s, c, tip, a, k % 3 == 0);
                }
                place(
                    m,
                    Colony([Lace, Torch, Antler][g.below(3)]),
                    cap,
                    radius * g.range(0.45, 1.13),
                    tilt,
                    d,
                    &mut g,
                );
            }
            4 => {
                let kind = if j % 2 == 0 { Chalice } else { Table };
                place(m, Colony(kind), foot, reach * 0.76, tilt, d, &mut g);
            }
            5 => {
                if j % 2 == 0 {
                    spiral(m, foot, reach * 1.10, &mut g)
                } else {
                    place(
                        m,
                        if j % 4 == 1 { Bell } else { Pen },
                        foot,
                        reach * 0.88,
                        tilt,
                        d,
                        &mut g,
                    );
                }
                shoal_light(m, base, tip * 0.65, radius * 1.66, reach * 1.84, 20, &mut g);
            }
            _ => {
                place(m, d.crops[g.below(7)], foot, reach, tilt, d, &mut g);
            }
        }
        if near {
            for k in 0..if i == 1 && world::active().generator >= 5 {
                3
            } else {
                6
            } {
                let a = k as f32 * GOLD + seed_angle;
                let size = radius * g.range(1., 1.55);
                let q = anchorage(p, a.cos() * size, a.sin() * size);
                if q.y > -1.62 || q.distance(eye) < 1.71 {
                    continue;
                }
                let tint = local_bed(q + Y * 0.54, k);
                let scale = (radius * g.range(0.49, 1.25)).min(-q.y - 0.6);
                match k {
                    0 | 4 => place(m, tint.edge[g.below(4)], q, scale, tilt, tint, &mut g),
                    1 => fan(
                        m,
                        q,
                        Y * scale * 1.48,
                        dir * scale,
                        c,
                        tip,
                        tint.glow > 0.7,
                        &mut g,
                    ),
                    2 if i == 1 => chimneys(m, q, scale, c, tip, false, &mut g),
                    3 if i == 5 || i == 0 => spiral(m, q, scale * 1.63, &mut g),
                    _ => stack(m, q, scale * 0.72, c, tip, tint.glow > 0.7, &mut g),
                }
            }
        }
    }
}

fn stands(m: &mut Mesh, sites: &[Vec3; 7]) {
    // Seeded outcrops on the shelf, short clumps in surge channels, sparse
    // luminous forests below the thermocline. Root on rock, including exposed
    // faces of the outlying islands, not the low resolution survey grid.
    for ix in -12..12 {
        for iz in -12..12 {
            let (x, z) = (ix as f32 * 18., iz as f32 * 18.);
            for slot in 0..3 {
                let mut g = Rng::new(address(57, x, z, slot));
                let p = root(x + g.range(0.2, 17.8), z + g.range(0.2, 17.8));
                if world::active().generator >= 6
                    && crate::island::atoll::reserved(world::active().seed, p)
                {
                    continue;
                }
                if p.x.hypot(p.z) < 75.
                    || p.y > -2.5
                    || p.y < -114.
                    || sites.iter().any(|v| (p.x - v.x).hypot(p.z - v.z) < 16.)
                {
                    continue;
                }
                if p.x.abs() < 97. && p.z >= 44. && p.z < 59.
                    || p.z > 50. && p.z < 90. && p.x.abs() < 35.
                {
                    continue;
                }
                let s = habitat::sample(p + Y * 2.);
                let kind = s.dominant();
                if s.depth > 45. && !g.chance(0.19 + s.volcanic * 0.17) {
                    continue;
                }
                let mut scale = g.range(0.62, 2.08) * (0.52 + s.substrate * 0.64 + s.slope * 0.31);
                scale = scale.min((-p.y - 1.31) * 0.46);
                if scale < 0.26 {
                    continue;
                }
                if world::active().generator >= 5 {
                    let patch = ecology::grove(world::active().seed, p, Y, &s);
                    if patch.stand.sun > 0.45 {
                        continue;
                    }
                    if !g.chance(patch.canopy * 0.97 + 0.04) {
                        continue;
                    }
                    scale = (scale * (0.48 + patch.age * 1.13)).min((-p.y - 1.31) * 0.46);
                    if ecology::reserved(p + Y * scale, scale * 2.8) {
                        continue;
                    }
                }
                let d = local_bed(p + Y * scale, slot);
                let (c, tip) = palette(d, &mut g);
                if kind == 3 && s.volcanic > 0.42 && g.chance(0.55) {
                    smoker(m, p, scale * 2.7, scale * 0.52, &mut g);
                } else if kind == 2 && s.light > 0.1 && g.chance(0.43) {
                    kelp(m, p, (-p.y - 1.).min(scale * 5.3), &mut g);
                } else if kind == 5 && g.chance(0.26) {
                    spiral(m, p, scale * 1.89, &mut g);
                } else {
                    let q = if g.chance(0.49) {
                        boulder(m, p, vec3(scale, scale * 0.61, scale), d, &mut g, false)
                    } else {
                        p
                    };
                    if g.chance(0.42) {
                        antlers(m, q, scale, c, tip, d.glow > 0.77, &mut g)
                    } else {
                        stack(m, q, scale * 0.77, c, tip, d.glow > 0.77, &mut g)
                    }
                    if s.light > 0.12 {
                        for k in 0..4 {
                            let a = k as f32 * GOLD;
                            let o = anchorage(p, a.cos() * scale, a.sin() * scale);
                            if o.y < -1.21 {
                                grass(m, o, scale * 0.51, &mut g);
                            }
                        }
                    }
                }
            }
        }
    }
}
fn island_groves(m: &mut Mesh) {
    for ix in -21..21 {
        for iz in -20..20 {
            let (x, z) = (ix as f32 * 10., iz as f32 * 10.);
            let mut g = Rng::new(address(58, x, z, 0));
            let p = root(x + g.range(0.42, 9.58), z + g.range(0.42, 9.58));
            if world::active().generator >= 6
                && crate::island::atoll::reserved(world::active().seed, p)
            {
                continue;
            }
            // This legacy scatter also reaches temples beyond an island's
            // bounding circle. Never take a palace floor for a beach.
            if p.x.hypot(p.z) < 49. || p.y < 1.31 || crate::island::temples::reserved(p) {
                continue;
            }
            let dir = ray(g.f32() * TAU);
            let h = g.range(5.9, 13.66);
            if p.y < 16. && g.chance(0.63) {
                palm(m, p, h, dir * g.range(0.14, 0.42), &mut g);
            }
            for j in 0..11 {
                let v = ray(j as f32 * GOLD) * g.range(0.4, 6.21);
                let q = anchorage(p, v.x, v.z);
                if q.y > 1. && !crate::island::temples::reserved(q) {
                    tuft(m, q, g.range(0.44, 2.31), &mut g);
                }
            }
        }
    }
}

pub(crate) fn regional(m: &mut Mesh) {
    let sites = habitat::sites();
    for (i, &site) in sites.iter().enumerate() {
        overstory(m, site, i);
    }
    stands(m, &sites);
    island_groves(m);
}
