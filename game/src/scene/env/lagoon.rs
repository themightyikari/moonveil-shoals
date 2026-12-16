//! The shallow lagoon sits on the inner lip of the caldera. The raised
//! sandbar, wave-cut rock and wrack lines share a single continuous bed.
use super::*;
use glam::vec3 as v;
const NACRE: f32 = 17.;
type Tint = [f32; 3];

fn berth(x: f32, z: f32) -> f32 {
    (x.abs() - 9.).max((z + 250.).abs() - 6.5)
}
fn strand(x: f32, z: f32) -> f32 {
    (x + 4.3).hypot(z + 232.8).min((x - 4.1).hypot(z + 232.))
}
pub(super) fn height(x: f32, z: f32) -> f32 {
    if z >= -205. {
        return atoll_height(x, z);
    }
    let s = z + 232.;
    let wind = fbm2(0.13 * x + 0.036 * s, 0.083 * s, 4, 678) - 0.5;
    let grain = fbm2(0.59 * x, 0.51 * s, 2, 6789) - 0.5;
    let spit = (x + 1.5 * wind + 2.08 * (s * 0.14).sin()).abs();
    let cut = smoothstep(4.25, 0.73, spit);
    let passage =
        smoothstep(3.39, 0.65, (x - 10. + wind).abs()) * smoothstep(11., 4., (z + 244.).abs());
    let ridge = 0.15 * x - 0.37 * s + wind * 2.3;
    let crest = 0.81 * x + 5.28 * s + 1.42 * ridge.sin() + 2.9 * wind + 0.76 * grain;
    let turn = 0.85 * x - 0.89 * s + 3.43 * wind;
    let splice = smoothstep(-0.62, 0.52, (turn - 0.34 * ridge).sin());
    let ripples = lerp(
        crest.sin(),
        (crest + 1.94 + 0.55 * turn.cos()).sin(),
        splice,
    ) + 0.24 * (2. * crest - 0.53).cos();
    let beach =
        -3.77 + 0.84 * wind + 0.19 * grain + 0.26 * ridge.cos() - 0.63 * cut - 0.85 * passage
            + (0.046 + 0.043 * cut) * ripples;
    let shoulder = 2.35 * smoothstep(14., 32., x.abs()) + 1.85 * smoothstep(262., 291., -z);
    let bottom = lerp(-3.9, beach + shoulder, smoothstep(3.37, 4.65, strand(x, z)));
    let bottom = lerp(-4.4, bottom, smoothstep(0.34, 1.83, berth(x, z)));
    if z <= -219. {
        bottom
    } else {
        lerp(atoll_height(x, z), bottom, smoothstep(205., 219., -z))
    }
}
fn bed(x: f32, z: f32) -> Vec3 {
    v(x, height(x, z), z)
}
fn frame(x: f32, z: f32, a: f32) -> Quat {
    let u = height(x - 0.093, z) - height(x + 0.093, z);
    let w = height(x, z - 0.093) - height(x, z + 0.093);
    Quat::from_rotation_arc(Vec3::Y, v(u, 0.186, w).normalize()) * Quat::from_rotation_y(a)
}
fn ray(a: f32) -> Vec3 {
    v(a.sin(), 0., a.cos())
}

// Sweep a closed section through a set of stations. Cross the measured
// tangents after erosion so light wraps around the lip and undercuts.
fn surface(
    m: &mut Mb,
    mat: f32,
    rows: usize,
    n: usize,
    point: impl Fn(f32, f32) -> (Vec3, Vec3, Tint),
) {
    let k = m.verts.len();
    for j in 0..=rows {
        for i in 0..n {
            let (p, d, col) = point(j as f32 / rows as f32, TAU * i as f32 / n as f32);
            m.v(p, d, col, mat, [0.; 4]);
        }
    }
    let slot = |j: usize, i: usize| k + j * n + i % n;
    for j in 0..=rows {
        for i in 0..n {
            let at = |j: usize, i: usize| Vec3::from(m.verts[slot(j, i)].pos);
            let a = at(j, i + 1) - at(j, i + n - 1);
            let b = at((j + 1).min(rows), i) - at(j.saturating_sub(1), i);
            let vert = &mut m.verts[slot(j, i)];
            let d = Vec3::from(vert.nrm).try_normalize().unwrap_or(Vec3::Y);
            let mut normal = a.cross(b).try_normalize().unwrap_or(d);
            let invert = normal.dot(d) < 0.;
            if invert {
                normal = -normal;
            }
            vert.nrm = normal.to_array();
            let shadow = if mat == ROCK {
                0.56 + 0.55 * smoothstep(-0.47, 0.85, normal.y)
            } else {
                0.68 + 0.32 * smoothstep(-0.97, 0.4, normal.y)
            };
            for c in &mut vert.col[..3] {
                *c *= shadow;
            }
            if j < rows {
                let x = slot(j, i) as u32;
                let y = slot(j, i + 1) as u32;
                let step = n as u32;
                if invert {
                    m.quad(x, x + step, y + step, y);
                } else {
                    m.quad(x, y, y + step, x + step);
                }
            }
        }
    }
}

// Raised limestone is streaked by runoff. Honeycomb weathering follows
// faults that continue across neighbouring strata and the vault itself.
fn karst(p: Vec3, d: Vec3, extent: f32) -> (Vec3, Vec3, Tint) {
    let flute = fbm2(p.x * 1.19 + 0.071 * p.y, p.z * 1.27 - 0.086 * p.y, 3, 125) - 0.5;
    let g = fbm3(p * 0.81, 3, 754) - 0.5;
    let grit = fbm3(p * 3.61, 2, 725) - 0.5;
    let seam = (4.71 * p.y + 0.78 * p.x - 0.26 * p.z + 3.67 * g)
        .sin()
        .abs();
    let band = smoothstep(0.23, 0.047, seam);
    let pocket = smoothstep(-0.15, -0.33, grit + 0.51 * g - 0.25 * flute);
    let salt = smoothstep(0.34, 0.51, grit + 0.64 * flute + 0.18);
    let soft = smoothstep(0.32, 0.013, (seam - 0.58 + grit * 0.29).abs());
    let wear = 0.49 * flute + 0.41 * g + 0.11 * grit - 0.076 * band - 0.156 * pocket + 0.042 * soft;
    let mut q = p + d * wear * extent;
    if q.y > 5.38 {
        q.y = 5.38 + 1.38 * ((q.y - 5.38) / 1.38).tanh();
    }
    let cream = mix3(hex(0x9d8278), hex(0xe3c89d), saturate(0.54 + 1.42 * grit));
    let wet = mix3(hex(0x354051), hex(0x72826a), saturate(0.42 + 1.5 * flute));
    let shell = mix3(cream, hex(0xeedfb2), salt * 0.8);
    let algae = smoothstep(0.49, 0.75, 0.5 + g - 0.47 * grit + 0.33 * flute);
    let rock = mix3(shell, wet, 0.3 * soft + 0.69 * algae);
    let blush = smoothstep(0.27, 0.44, 0.24 + grit - g) * smoothstep(-0.8, -2.9, q.y);
    let col = mix3(rock, hex(0xb75651), 0.55 * blush);
    (q, d, mul3(col, (1. - 0.57 * pocket - 0.3 * band).max(0.27)))
}

// A single asymmetric rock bridge. The landward leg sits forward of the
// outrigger and the far leg runs into a broad headland behind the opening.
fn arch(m: &mut Mb) {
    surface(m, ROCK, 174, 94, |u, a| {
        let t = (u - 0.5) * 4.19;
        let (s, c) = t.sin_cos();
        let center = v(
            10. + 4.83 * s + 0.23 * (4.27 * t).sin(),
            -3.38 + 7.53 * c + 0.41 * (4.38 * t - 0.73).cos(),
            -244. - 2.63 * s + 0.37 * (6.54 * t + 0.35).sin(),
        );
        let side = v(
            7.53 * s + 1.79 * (4.38 * t - 0.73).sin(),
            4.83 * c + 0.98 * (4.27 * t).cos(),
            0.,
        )
        .normalize();
        let (f, r) = a.sin_cos();
        let pillar = 1.42 + 0.29 * s + 0.26 * (t * 6.8).sin() + 0.14 * (10.4 * t).cos();
        let depth = 1.97 + 0.81 * s + 0.21 * (9.7 * t).sin();
        let edge = side * (pillar * r) + Vec3::Z * (depth * f);
        let d = edge.normalize();
        let slot = smoothstep(0.61, 0.06, (5. * a + 2.36 * t).sin().abs());
        let relief = 1. + 0.075 * (4. * a + 8.11 * t).sin() + 0.096 * (6. * a - t * 3.12).cos()
            - 0.078 * slot;
        let (mut p, _, mut col) = karst(center + edge * relief, d, 1.51);
        // Keep the throat open above the high swim and taper the underside
        // of the forward buttress just before the boat's level sand pad.
        let opening = smoothstep(3.83, 2.52, (p.x - 10.).abs()) * smoothstep(-4.95, -3.05, p.y);
        let roof = 2.48 + 0.15 * (1.88 * p.x - 0.64 * p.z).cos();
        p.y = lerp(p.y, p.y.max(roof), opening);
        if p.x < 8. && p.y < 2.7 && p.z < -242.7 {
            p.z = -242.7 - 0.45 * ((-242.7 - p.z) / 0.45).tanh();
        }
        if p.x < 4.16 {
            p.x = 4.16 - 0.58 * ((4.16 - p.x) / 0.58).tanh();
        }
        if u == 0. || u == 1. {
            p.y = p.y.min(height(p.x, p.z) - 0.83);
        }
        if d.y < 0. {
            col = mul3(col, 0.83);
        }
        (p, d, col)
    });
}

// A tide notch cuts back the base. A fluted cap overhangs the softer
// sandstone. Varying the cut plane and its inclination avoids rows of
// identical stacks even at the edge of the visible water.
fn stack(m: &mut Mb, x: f32, z: f32, rx: f32, rz: f32, top: f32, n: usize) {
    let foot = height(x, z).min(top - 0.13) - 0.85;
    let h = top - foot;
    let phase = 0.97 * x - 0.39 * z;
    let tide = 0.28 + 0.09 * (phase * 0.52).sin();
    let tall = smoothstep(2.4, 6.1, h);
    let rows = if n > 57 {
        26
    } else if n > 36 {
        21
    } else {
        15
    };
    let extent = (0.61 * rx.min(rz)).clamp(0.41, 1.91);
    surface(m, ROCK, rows, n, |u, a| {
        let t = 1. - (1. - u).powf(1.36);
        let table = smoothstep(0.87, 1., t);
        let hollow = smoothstep(0.21, 0., (t - tide + 0.058 * (3. * a + phase).sin()).abs());
        let terrace = 0.075 * (t * 16. + phase).cos() + 0.046 * (t * 26. + a * 2.).sin();
        let ridge = 0.105 * (a * 4. + phase).sin()
            + 0.08 * (a * 7. - t * 3.8).cos()
            + 0.047 * (a * 13. + phase).sin();
        let shift = t * (0.108 * (phase + 1.6).sin() + 0.084 * (phase - t * 4.6).sin());
        let p = ray(a);
        let taper = 1. - 0.23 * tall * smoothstep(0.49, 0.89, t);
        let scale = (0.8 + ridge + terrace - 0.19 * hollow) * taper * (1. - 0.999 * table);
        let vertical = 0.14 * (a + phase * 2.).sin() + 0.083 * (3. * a - phase).cos();
        let slope = vertical * scale * extent * (1. + tall * 2.6);
        let origin = v(
            x + rx * (p.x * scale + shift),
            foot + h * t + slope,
            z + rz * (p.z * scale - 0.64 * shift),
        );
        let d = (p + Vec3::Y * (table * 3.91)).normalize();
        let (mut q, _, col) = karst(origin, d, extent * (1. - 0.93 * table));
        for (i, center, w) in [(0, x, rx), (2, z, rz)] {
            let r = (q[i] - center) / w;
            if r.abs() > 0.78 {
                q[i] = center + w * r.signum() * (0.78 + 0.22 * ((r.abs() - 0.78) / 0.22).tanh());
            }
        }
        // The tide scours both banks of the passage. Bias the remaining
        // projections outward so the shoals and the diver have room.
        let gap = q.x - 10.;
        if gap.abs() < 3.27 && (-259. ..-236.).contains(&q.z) {
            let edge = 3.27 - 0.72 * ((3.27 - gap.abs()) / 0.72).tanh();
            let strength = smoothstep(259., 255., -q.z);
            q.x = lerp(q.x, 10. + gap.signum() * edge, strength);
        }
        if u == 0. {
            q.y = q.y.min(height(q.x, q.z) - 0.61);
        }
        (q, d, mul3(col, 1. - 0.32 * hollow))
    });
}

fn islands(m: &mut Mb) {
    arch(m);
    // Low terraces in the foreground give way to an island on either
    // side of the white channel and a spine of stone above the arch.
    for (x, z, rx, rz, h) in [
        (-7.4, -226., 2.05, 1.72, -2.31),
        (7.4, -226., 2.18, 1.83, -2.58),
        (-9.6, -233., 1.85, 3.47, -1.78),
        (9.6, -233., 1.93, 2.95, -1.91),
        (-7.7, -239.2, 2.7, 2.11, -1.96),
        (6.6, -238.9, 1.43, 1.83, -1.85),
        (-12.49, -237.11, 3.08, 4.34, 1.48),
        (-11.95, -242.6, 2.48, 3.36, -1.13),
        (-13.06, -249.23, 3.73, 4.11, 2.86),
        (14.54, -251.2, 4., 4.93, -0.49),
        (15.98, -243.6, 3.03, 3.51, 3.37),
        (5.26, -241.26, 1.79, 1.74, -0.24),
        (13.91, -246.94, 1.93, 3.86, 2.29),
        (15.54, -248.11, 2.89, 2.29, 5.3),
        (-12.73, -255.73, 2.99, 2.85, -0.59),
        (13.76, -257.01, 4.04, 3.17, 0.81),
        (-7.39, -261.08, 3.28, 3.81, -1.65),
        (8.48, -261.6, 3.21, 3.46, -1.26),
    ] {
        stack(m, x, z, rx, rz, h, 74);
    }
    // Low fused ledges on the sides of the bight. Keep enough negative
    // space between islands to glimpse the taller distant reef beyond.
    for side in [-1., 1.] {
        for i in 0..10 {
            let u = i as f32;
            let z = -217.4 - 5.03 * u + side * 1.79;
            let x = side * (17.04 + 1.32 * (u * 1.94 + side).sin());
            let h = -0.68 + 1.38 * (1.59 * u + side).cos();
            stack(m, x, z, 3.11, 3.56, h, 42);
            let cap = 3.48 + 2.74 * (0.93 * u + 1.61 * side).sin();
            stack(m, x + side * 6., z - 1.78, 5.49, 4.87, cap, 38);
            stack(m, x + side * 10., z + 3.27, 5.44, 7.61, cap + 2.21, 30);
        }
    }
    for (x, z, rx, rz, h) in [
        (-16., -269.4, 4.58, 5.92, 2.76),
        (-12.6, -274.7, 4.11, 4.1, 4.72),
        (-7.5, -272.16, 4.2, 4.3, 0.27),
        (-9.85, -277.9, 3.7, 5.31, 2.84),
        (7.32, -268.4, 3.31, 3.60, -0.34),
        (8.51, -273.38, 3.77, 6.6, 1.05),
        (13.4, -271., 4.39, 4.77, 5.74),
        (16.72, -269.5, 5.9, 3.7, 2.66),
    ] {
        stack(m, x, z, rx, rz, h, 48);
    }
    // The old distant curtain now opens into the volcanic passage.
}

// Pink-lipped conch. A ribbed spiral tightens into the spire, while the
// outer whorl flares into a thin warm lip with a deep, curled aperture.
fn conch(m: &mut Mb, x: f32, z: f32, r: f32, yaw: f32, hero: bool) {
    let q = frame(x, z, yaw) * Quat::from_rotation_x(if hero { -0.59 } else { 0.97 });
    let place = bed(x, z) + Vec3::Y * r * (if hero { 0.63 } else { 0.34 });
    let (rings, n) = if hero { (104, 29) } else { (45, 15) };
    surface(m, NACRE, rings, n, |t, a| {
        let spiral = t * TAU * 3.03;
        let d = ray(spiral);
        let width = (1. - t).powf(1.23);
        let center = d * width * 0.41 + Vec3::Y * (1.58 * t - 0.58);
        let (s, c) = a.sin_cos();
        let outward = (d * c + Vec3::Y * s).normalize();
        let flange = smoothstep(0.089, 0.002, t) * (0.92 + 0.32 * c);
        let scallop = (10. * a + spiral * 5.).sin() * 0.026;
        let thorn =
            smoothstep(0.78, 1., (spiral * 10.).cos()) * smoothstep(0.84, 1., (a - 0.63).cos());
        let rib = (spiral * 18.41 + 2.16 * s).cos();
        let section = 0.412 + 0.019 * rib + scallop + 0.147 * thorn;
        let expand = 0.01 + width * (section + flange * (0.26 + scallop));
        let p = center + outward * expand;
        let pigment = smoothstep(0.01, 0.69, (a * 6.0 - spiral * 2.33 + 0.7 * rib).cos());
        let bands = mix3(hex(0xf5e3ba), hex(0xb4542e), pigment * 0.87);
        let color = mix3(bands, hex(0xff7883), saturate(flange));
        (
            place + q * p * r,
            q * outward,
            mul3(color, 0.9 + 0.11 * rib),
        )
    });
    // Recessed lining rolls back underneath the flared outer surface.
    surface(m, NACRE, if hero { 13 } else { 6 }, n, |t, a| {
        let (s, c) = a.sin_cos();
        let d = v(0., s, c);
        let rim = 0.412
            + 0.019 * (2.16 * s).cos()
            + 0.026 * (10. * a).sin()
            + 0.147 * smoothstep(0.84, 1., (a - 0.63).cos())
            + (0.92 + 0.32 * c) * (0.26 + 0.026 * (10. * a).sin());
        let p = v(0.54 * t, -0.58, 0.41) + d * ((0.01 + rim) * (1. - 0.96 * t).powi(2));
        let color = mix3(hex(0xffaf91), hex(0x4d1635), smoothstep(0.04, 0.68, t));
        (place + q * p * r, -(q * d), color)
    });
}

// A cowrie with a glossy patterned back, exposed side seam and two
// rows of interlocking teeth. The opening faces sideways in the wrack.
fn cowrie(m: &mut Mb, x: f32, z: f32, r: f32, yaw: f32, turn: f32, hero: bool) {
    let q = frame(x, z, yaw) * Quat::from_rotation_z(turn);
    let place = bed(x, z) + Vec3::Y * r * 0.32;
    surface(
        m,
        NACRE,
        if hero { 48 } else { 20 },
        if hero { 32 } else { 16 },
        |t, a| {
            let z = 2. * t - 1.;
            let taper = (1.001 - z * z).sqrt().powf(0.76) * (1. - 0.16 * z);
            let (s, c) = a.sin_cos();
            let fold = smoothstep(0.33, 0.044, s.abs()) * smoothstep(0.33, 0.7, c);
            let tooth = 0.5 + 0.5 * (t * TAU * 18.).sin();
            let lip = smoothstep(0.53, 0.17, s.abs()) * smoothstep(0.56, 0.86, c);
            let d = v(s, -c, 0.);
            let p = v(
                s * 0.553 * taper,
                -c * 0.463 * taper + 0.19 * fold - 0.073 * lip * tooth,
                z,
            );
            let spot = fbm3(p * 8.23 + Vec3::X * x, 2, 715);
            let stipple = smoothstep(0.57, 0.67, spot);
            let bead = smoothstep(0.69, 0.77, spot);
            let color = mix3(hex(0xffdea7), hex(0x984626), stipple);
            let color = mix3(color, hex(0xffefce), bead + 0.92 * lip * (1. - bead));
            let color = mix3(color, hex(0x4b1b2e), fold);
            (
                place + q * p * r,
                q * d,
                mul3(color, 0.95 - 0.23 * lip * (1. - tooth)),
            )
        },
    );
}

fn wrack(m: &mut Mb, seed: u64) {
    let mut rng = Rng::new(seed ^ 0xf8658137);
    conch(m, -1.34, -226.62, 0.47, 1.47, true);
    conch(m, 1.29, -228.67, 0.31, 2.54, true);
    for (x, z, r, yaw, turn) in [
        (-1.98, -226.16, 0.21, -0.72, 2.62),
        (-0.57, -226.46, 0.271, 0.74, 0.76),
        (-1.07, -225.82, 0.19, 1.58, 3.09),
        (2.14, -227.69, 0.29, 1.21, 0.19),
    ] {
        cowrie(m, x, z, r, yaw, turn, true);
    }
    let (verts, idx) = icosphere(0);
    let grit = [
        0xfff4df, 0xdbb785, 0xa36150, 0xffefe2, 0xffd7bd, 0xf0ada3, 0xaabb8c, 0xc08656,
    ];
    // A series of strand lines, interrupted by the two resident pads,
    // leaves clear sand between the banks rather than uniform confetti.
    for i in 0..285 {
        let x0 = rng.range(-14., 15.4);
        let z0 = rng.range(-265.9, -219.3);
        let a = 0.68 * (z0 * 0.51).sin() + rng.sym() * 0.51;
        let length = rng.range(0.41, 2.36);
        for j in 0..15 {
            let along = if j == 0 { 0. } else { rng.sym() * length };
            let x = x0 + along;
            let z = z0 + along * a + 0.29 * along * along + 0.142 * rng.sym();
            if strand(x, z) < 3.12 || berth(x, z) < 0.38 || (x + 1.23).hypot(z + 226.51) < 1.26 {
                continue;
            }
            let heading = rng.range(0., TAU);
            if j == 0 && i % 7 == 0 {
                conch(m, x, z, rng.range(0.096, 0.248), heading, false);
            } else if j == 0 && i % 3 == 0 {
                cowrie(
                    m,
                    x,
                    z,
                    rng.range(0.083, 0.187),
                    heading,
                    rng.range(0., PI),
                    false,
                );
            } else {
                let r = if j == 0 {
                    rng.range(0.068, 0.18)
                } else {
                    rng.range(0.013, 0.074)
                };
                let q = frame(x, z, heading);
                let center = bed(x, z) + Vec3::Y * r * 0.07;
                let axes = v(r, r * rng.range(0.23, 0.54), r * rng.range(0.47, 1.36));
                let tint = hex(grit[rng.below(grit.len())]);
                let k = m.verts.len() as u32;
                for &d in &verts {
                    let toned = mul3(tint, 0.79 + 0.28 * d.y + 0.07 * rng.sym());
                    m.v(
                        center + q * (d * axes) * rng.range(0.73, 1.17),
                        q * (d / axes).normalize(),
                        toned,
                        NACRE,
                        [0.; 4],
                    );
                }
                for &[a, b, c] in &idx {
                    m.tri(k + a, k + b, k + c);
                }
            }
        }
    }
}
pub(super) fn build(m: &mut Mb, seed: u64) {
    islands(m);
    wrack(m, seed);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lagoon_has_an_open_strait_arch_and_level_shore() {
        for i in -17..=19 {
            let x = i as f32;
            assert_eq!(height(x, -205.), atoll_height(x, -205.));
            assert!((height(x, -205.001) - height(x, -205.)).abs() < 0.01);
        }
        for i in -48..=48 {
            for j in -1030..=-912 {
                let (x, z) = (i as f32 * 0.25, j as f32 * 0.25);
                if berth(x, z) <= 0. {
                    assert_eq!(height(x, z), -4.4);
                }
                if strand(x, z) <= 3. {
                    assert_eq!(height(x, z), -3.9);
                }
            }
        }
        let mut m = Mb {
            verts: Vec::new(),
            idx: Vec::new(),
        };
        build(&mut m, 7);
        eprintln!(
            "Lagoon {} vertices, {} triangles",
            m.verts.len(),
            m.idx.len() / 3
        );
        assert!(m.idx.len() / 3 < 520_000);
        assert!(m.idx.iter().all(|&i| (i as usize) < m.verts.len()));
        for w in &m.verts {
            let p = Vec3::from(w.pos);
            assert!(p.is_finite() && p.y < crate::scene::SURFACE_Y);
            assert!(Vec3::from(w.nrm).is_normalized());
            if p.y >= -2. {
                assert!(p.z < -245. || p.x.abs() > 3., "channel {p:?}");
                if p.y <= 2. && (p.z + 244.).abs() < 7.5 {
                    assert!((p.x - 10.).abs() > 2.24, "arch {p:?}");
                }
            }
            if w.col[3] == ROCK && p.y >= -4.4 && p.y <= 2.15 {
                assert!(berth(p.x, p.z) > 0., "outrigger {p:?}");
            }
        }
    }
}
