//! Large continuous shoreline masses. Shapes are evaluated in local rock
//! coordinates so pockets cut across the bedding rather than wrapping per slab.
use super::*;
use glam::vec3 as v;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Face {
    Chalk,
    Granite,
    Shale,
    Chimney,
}
use Face::*;

fn ring_normals(mb: &mut Mb, base: u32, around: u32, layers: u32) {
    for row in 0..layers {
        for k in 0..around {
            let start = base + row * around;
            let p = |index: u32| Vec3::from(mb.verts[index as usize].pos);
            let up = p(base + (row + 1).min(layers - 1) * around + k)
                - p(base + row.saturating_sub(1) * around + k);
            let across = p(start + (k + 1) % around) - p(start + (k + around - 1) % around);
            let normal = up.cross(across).try_normalize().unwrap_or(Vec3::Y);
            mb.verts[(start + k) as usize].nrm = normal.to_array();
        }
    }
}
fn join(mb: &mut Mb, base: u32, sides: u32, j: u32, k: u32) {
    if j > 0 {
        let a = base + j * sides + k;
        let b = base + j * sides + (k + 1) % sides;
        mb.quad(a - sides, a, b, b - sides);
    }
}

// Smooth difference between a flaring base and an ellipse, with ledges
// undercut by wave action and attached barnacle-sized cavities in carbonate.
pub(super) fn headland(mb: &mut Mb, kind: Face, foot: Vec3, size: Vec3, lean: f32, seed: u32) {
    let base = mb.verts.len() as u32;
    let mut rng = Rng::new(u64::from(seed) * 547 + 904);
    let phase = rng.range(0., TAU);
    let (shade, light) = match kind {
        Chalk => (0x452e3c, 0xcf9f77),
        Granite => (0x14212c, 0x78908c),
        Shale => (0x161630, 0x5a597e),
        Chimney => (0x121522, 0x636580),
    };
    let mut voids = Vec::new();
    for _ in 0..if kind == Chalk { 24 } else { 5 } {
        let a = rng.range(-0.6, PI + 0.6);
        let height = rng.range(0.15, 0.89);
        let radius = rng.range(0.068, 0.283);
        voids.push((v(a.cos(), height * 2., a.sin()), radius));
    }
    let steps = if size.x > 4. { 56 } else { 39 };
    let around = if size.x > 4. { 112 } else { 74 };
    let contact = if kind == Chalk { 0.67 } else { 0.49 };
    for j in 0..=steps {
        let f = j as f32 / steps as f32;
        let top = smoothstep(0.78, 1., f);
        let cap = 1. - 0.999 * top;
        for k in 0..around {
            let a = k as f32 * TAU / around as f32;
            let dir = v(a.cos(), 0., a.sin());
            let p = dir + Vec3::Y * (2. * f);
            let low = fbm3(p * 1.41, 3, seed) - 0.5;
            let erosion = fbm3(p * 4.81, 3, seed + 27) - 0.5;
            let fissure = fbm3(p * 11.75, 2, seed + 93) - 0.5;
            let mut void = 0.0f32;
            for &(c, r) in &voids {
                let delta = p - c;
                let d2 = delta.x * delta.x + delta.z * delta.z + 1.6 * delta.y * delta.y;
                void = void.max(1. - smoothstep(r * r * 0.10, r * r, d2));
            }
            let bed = f * 2.5 + dir.x * (0.18 + 0.25 * lean) + 0.17 * low;
            let plane = 0.5 + 0.5 * (bed * 8.7 + phase).sin();
            let dip = (bed * 4.65 + phase + 0.34 * dir.z).cos().abs();
            let recess = 1. - smoothstep(0.04, 0.40, dip);
            let fault = 1. - smoothstep(0.022, 0.121, (dir.x + 0.15 * f - 0.39 + low * 0.31).abs());
            let notch = (1.
                - smoothstep(0., 0.165, (f - contact + dir.x * 0.068 + 0.05 * low).abs()))
            .powi(2);
            let body = match kind {
                Chalk => {
                    1.03 - 0.12 * f + 0.12 * (a * 4. + phase).cos() - 0.28 * notch - 0.084 * recess
                }
                Granite => {
                    1.16 - 0.42 * f + 0.15 * (a * 3. + phase).cos() - 0.34 * notch - 0.085 * recess
                }
                Shale => 1.11 - 0.26 * f - 0.16 * recess + 0.052 * plane,
                Chimney => 1.28 - 0.79 * f - 0.095 * recess + 0.089 * (a * 6. + phase).cos(),
            };
            let r =
                (body + low * 0.49 + 0.23 * erosion + 0.11 * fissure - 0.31 * void - 0.238 * fault)
                    .max(0.22)
                    * cap;
            let slope = match kind {
                Granite => 0.127 * dir.x + 0.059 * (3. * a + phase).cos(),
                Chalk => 0.097 * (a * 3. + phase).sin() - 0.105 * void,
                _ => 0.,
            };
            let y = f
                + cap * f * f * slope
                + cap
                    * (0.065 * low
                        + 0.018 * erosion
                        + f * f * (0.085 * dir.x - 0.14 * fault - 0.046 * void - 0.084 * dir.z))
                + 0.018 * cap * plane;
            let pos = foot + size * v(r * dir.x + lean * f, y, r * dir.z + 0.1 * f * f);
            let sun = 0.19 + 0.58 * f + 0.32 * low + 0.29 * erosion + 0.23 * top;
            let mut col = mix3(hex(shade), hex(light), sun.clamp(0., 1.));
            if kind == Granite {
                let moss = smoothstep(0.39, 0.89, f + low * 0.43 + fissure * 0.72);
                col = mix3(col, hex(0x728132), 0.54 * moss);
            }
            if kind == Chalk {
                let tissue = smoothstep(0.58, 0.82, f + 0.67 * low + 0.42 * erosion);
                col = mix3(col, hex(0xc26573), tissue * 0.44);
            }
            col = mul3(
                col,
                (0.94 + 0.15 * plane + 0.45 * fissure)
                    * (1. - cap * (0.51 * void + 0.48 * fault + 0.29 * recess + 0.49 * notch))
                        .max(0.26),
            );
            mb.v(pos, Vec3::Y, col, CLIFF, [0.; 4]);
            join(mb, base, around, j, k);
        }
    }
    ring_normals(mb, base, around, steps + 1);
    let top = mb.v(
        foot + size * v(lean, 1., 0.10),
        Vec3::Y,
        hex(light),
        CLIFF,
        [0.; 4],
    );
    for k in 0..around {
        let first = base + steps * around;
        mb.tri(first + k, top, first + (k + 1) % around);
    }
}

pub(super) fn pacific(mb: &mut Mb, rng: &mut Rng) {
    // Low, offset series of coral heads along the channel, separated by
    // sand notches. Shorter sun-facing corals sit on a shoulder of each.
    for (index, (x, z, w, h, d, lean)) in [
        (-20., -25., 7.5, 6.9, 5.7, 0.24),
        (-14.6, -23.4, 4.1, 7.02, 3.8, -0.27),
        (-9.5, -25.3, 4., 3.3, 3.6, -0.12),
        (-18., -15., 4.9, 4.5, 4., 0.15),
        (19., -21., 7.4, 5.2, 4.4, -0.24),
        (13., -22., 4.3, 7.82, 3.9, 0.27),
        (9., -23.1, 2.27, 5.4, 2.4, 0.42),
        (17., -15.4, 5.8, 5.4, 4.4, -0.08),
        (21., -31., 5.7, 4., 4.1, -0.31),
        (-17.5, -34., 6.7, 4., 6., 0.17),
    ]
    .into_iter()
    .enumerate()
    {
        let foot = v(x, floor_height(x, z) - 1.55, z);
        headland(mb, Chalk, foot, v(w, h, d), lean, 5100 + index as u32 * 17);
        // Towers crown the exposed ridges. Polyps age from darker stumps
        // to pale growing tips, with narrow slots of water between branches.
        if index < 8 {
            let mut reef_rng = Rng::new(index as u64 * 771 + 3421);
            for j in 0..3 {
                let a = 2.41 * j as f32 + index as f32;
                let dir = v(a.cos(), 0., a.sin());
                let center = foot + v(w * lean, h - 0.52, 0.) + dir * w * 0.23;
                let shade = [0xc76575, 0xc7814f, 0x9c4771, 0xa44c34][(index + j) % 4];
                for k in 0..18 {
                    let angle = k as f32 * 2.377 + a;
                    let d = v(angle.cos(), 0., angle.sin());
                    let spread = reef_rng.range(0.16, 1.11);
                    let reach = reef_rng.range(0.74, 1.23);
                    let p = center + d * spread * 0.41 - Vec3::Y * 0.27;
                    let q = center + Vec3::Y * reach + d * spread;
                    let mid = p.lerp(q, 0.42);
                    tube(
                        mb,
                        &[p, mid, q - Vec3::Y * 0.072, q],
                        &[0.096, 0.078, 0.049, 0.027],
                        5,
                        &|t| mix3(mul3(hex(shade), t + 0.1), hex(0xffd6bd), t.powi(6)),
                        4.,
                        &|_| [0.; 4],
                        true,
                    );
                    let fork = mid.lerp(q, 0.71) + dir * 0.23;
                    tube(
                        mb,
                        &[mid, fork, fork + Vec3::Y * 0.18],
                        &[0.064, 0.049, 0.022],
                        5,
                        &|t| mix3(hex(shade), hex(0xffe0bb), t * t),
                        4.,
                        &|_| [0.; 4],
                        true,
                    );
                }
            }
        }
    }
    for (i, (x, z, r, h)) in [
        (-9.5, -10., 2.46, 4.10),
        (-12.6, -13.9, 2.9, 4.7),
        (10.8, -11.6, 2.55, 4.12),
        (7.9, -11.8, 1.88, 2.91),
    ]
    .into_iter()
    .enumerate()
    {
        let foot = v(x, floor_height(x, z) - 0.7, z);
        let lean = if x < 0. { 0.11 } else { -0.15 };
        headland(
            mb,
            Chalk,
            foot,
            v(r, h, r * 0.86),
            lean,
            891 + i as u32 * 719,
        );
        for j in 0..8 {
            let a = j as f32 * 2.4 + i as f32 * 0.51;
            let dir = v(a.cos(), 0., a.sin());
            let t = 0.57 + 0.46 * ((j as f32 + 0.4) / 8.);
            let elbow = foot
                + v(r * lean * t, h * t, 0.)
                + dir * (r * (0.69 - 0.47 * smoothstep(0.81, 1., t)));
            let size = r * rng.range(0.45, 0.77);
            let col = [0xc25561, 0xd67251, 0xf48d84, 0xc6506a, 0xe89660, 0x9c5876][(j + i * 3) % 6];
            let seat = foot + v(r * lean * t, h * t - 0.29, 0.);
            tube(
                mb,
                &[seat, seat.lerp(elbow, 0.65), elbow],
                &[size * 0.29, size * 0.21, size * 0.12],
                9,
                &|t| mul3(hex(col), 0.14 + 0.23 * t),
                4.,
                &|_| [0.; 4],
                false,
            );
            table(mb, elbow, dir, size, col, a);
        }
    }
}

fn table(mb: &mut Mb, p: Vec3, dir: Vec3, size: f32, col: u32, phase: f32) {
    // A folded, ribbed fan growing laterally from one face of the bommie.
    let up = Vec3::Y;
    let side = dir.cross(up);
    let point = |a: f32, r: f32, below: f32| {
        let t = r
            * (0.94
                + 0.098 * (a * 4. + phase).cos()
                + 0.063 * (a * 8.).sin()
                + 0.037 * (a * 14. - phase).cos());
        let lip = 0.16
            + 0.12 * (a * 3.1 + phase).cos()
            + 0.075 * (a * 6.83).sin()
            + 0.038 * (a * 17. + phase).sin();
        let y = 0.15 * t + lip * t * t - (0.90 - 0.76 * t + 0.09 * (a * 28.).cos()) * below * 0.31;
        p + size * ((dir * a.cos() + side * a.sin() * 0.91) * t + up * y)
    };
    const A: u32 = 80;
    let start = mb.verts.len() as u32;
    let rings = [
        (0.025, 1.),
        (0.21, 1.),
        (0.43, 1.),
        (0.68, 1.),
        (0.83, 1.),
        (0.96, 1.),
        (1., 0.5),
        (0.985, 0.),
        (0.91, 0.),
        (0.82, 0.),
        (0.65, 0.),
        (0.48, 0.),
        (0.25, 0.),
        (0.013, 0.),
    ];
    for (j, (r, below)) in rings.into_iter().enumerate() {
        for k in 0..=A {
            let a = (k as f32 / A as f32 - 0.5) * 3.84;
            let q = point(a, r, below);
            let lip = smoothstep(0.88, 1., r);
            let light = 0.54 + 0.53 * r - 0.43 * below + 0.083 * (a * 42. + phase).sin();
            let tint = mix3(mul3(hex(col), light), hex(0xffefd9), lip * 0.88);
            let dr = point(a + 0.003, r, below) - point(a - 0.003, r, below);
            let across = point(a, r + 0.003, below) - point(a, r - 0.003, below);
            let n = (dr.cross(across).normalize_or_zero() * (1. - 2. * below)
                + (dir * a.cos() + side * a.sin()) * lip * 0.32)
                .try_normalize()
                .unwrap_or(up);
            mb.v(q, n, tint, 4., [0.; 4]);
            if j > 0 && k > 0 {
                let b = start + j as u32 * (A + 1) + k;
                mb.quad(b - A - 2, b - 1, b, b - A - 1);
            }
        }
    }
    // Pale branching corallites arise in rows from the actual swell of the fan.
    for k in 0..31 {
        let a = (k as f32 / 31. - 0.5) * 3.50;
        let d = dir * a.cos() + side * a.sin();
        let stem = point(a, 0.77 + 0.09 * (a * 29.).cos(), 0.);
        let bud = stem + (up * (0.054 + 0.027 * (phase + a * 32.).cos()) + d * 0.043) * size;
        tube(
            mb,
            &[stem, stem.lerp(bud, 0.74), bud],
            &[0.021 * size, 0.016 * size, 0.009 * size],
            5,
            &|t| mix3(hex(col), hex(0xffead9), t * t),
            4.,
            &|_| [0.; 4],
            true,
        );
    }
}

pub(super) fn kelp_bay(mb: &mut Mb) {
    // The long axis of the inlet recedes to the left. A low sea stack is
    // silhouetted against the deeper inlet in the right-hand viewing window.
    for (i, (x, z, w, h, d, lean)) in [
        (-23., -25., 8.1, 10.9, 6.1, 0.28),
        (-16.1, -22., 5.9, 9.4, 5.2, 0.22),
        (-11.5, -22.7, 4.1, 9.85, 4.6, -0.11),
        (-8.1, -21., 3.5, 5.25, 3.8, -0.21),
        (-7.9, -19.4, 2.7, 3., 3.4, -0.12),
        (-15.7, -14., 4.1, 5.8, 4.1, 0.15),
        (15.4, -28.1, 6.7, 7.0, 4.4, -0.16),
        (21., -27., 5.9, 9.7, 5.5, -0.28),
        (9.25, -19., 3.49, 8.1, 3.92, 0.19),
        (12.7, -15., 5.2, 5., 3.6, -0.34),
        (6.3, -18., 2.7, 3.5, 2.9, 0.06),
        (19.6, -17., 6., 6., 4.2, 0.24),
    ]
    .into_iter()
    .enumerate()
    {
        let foot = v(x, floor_height(x, z) - 1.5, z);
        headland(mb, Granite, foot, v(w, h, d), lean, 34172 + 143 * i as u32)
    }
}

// Massive bedded roofs with deeply eroded footings. The limestone arch
// hangs nearly horizontal, while the slate vault leans into the current.
pub(super) fn vault(mb: &mut Mb, slate: bool) {
    let (x, z, w, h, r, seed) = if slate {
        (10.6, -19.8, 6.7, 8.72, 1.54, 8873)
    } else {
        (-10.8, -18.7, 6.1, 7.4, 1.85, 5102)
    };
    let y = floor_height(x, z) - 0.89;
    let line = |f: f32| {
        let a = f * PI;
        let arch = if slate {
            a.sin().max(0.) + 0.10 * (2. * a).sin()
        } else {
            a.sin().max(0.).powf(0.65)
        };
        v(
            // The bowsprit clears the west foot of the arch.
            x - w * a.cos()
                + arch * if slate { 1.56 } else { -0.47 }
                + if slate {
                    2.54 * (1. - smoothstep(0.062, 0.36, f))
                } else {
                    0.
                },
            y + h * arch,
            z + 1.28 * a.cos() + 0.36 * (3. * a).sin(),
        )
    };
    let start = mb.verts.len() as u32;
    let (around, steps) = (72, 187);
    for j in 0..=steps {
        let f = j as f32 / steps as f32;
        let center = line(f);
        let tangent = (line((f + 0.002).min(1.)) - line((f - 0.002).max(0.))).normalize();
        let axis = tangent.cross(Vec3::Z).normalize();
        let depth = axis.cross(tangent).normalize();
        let roof = (f * PI).sin().max(0.);
        let foot = 1. - smoothstep(0.08, 0.72, roof);
        for k in 0..around {
            let a = TAU * k as f32 / around as f32;
            let d = axis * a.cos() + depth * a.sin();
            let q = center + d * r;
            let low = fbm3(q * 0.57, 3, seed) - 0.5;
            let high = fbm3(q * 2.16, 3, seed + 501) - 0.5;
            let plane = q.y + q.x * if slate { 0.32 } else { -0.091 } + q.z * 0.131;
            let seam = 1. - smoothstep(0.045, 0.31, (plane * 3.43 + low * 1.55).sin().abs());
            let cut = 1.
                - smoothstep(
                    0.044,
                    0.39,
                    ((q.x + q.y * 0.46) * 1.36 + high * 0.84).sin().abs(),
                );
            let flake = if slate {
                0.55 * seam + 0.34 * cut
            } else {
                0.18 * seam + 0.24 * cut
            };
            let under = d.y.min(0.).abs() * roof;
            let tube_width = if slate {
                1.07 + 0.23 * (14. * f).cos()
            } else {
                1. + 0.18 * (10. * f).sin() + 0.18 * low
            };
            let radius = r
                * (tube_width + 0.64 * foot + 0.63 * low + 0.35 * high
                    - 0.31 * flake
                    - 0.22 * under
                    + 0.19 * d.z);
            let p = center + d * v(1., if slate { 0.87 } else { 0.83 }, 1.56) * radius;
            let tone = if slate {
                mix3(
                    hex(0x1f1f42),
                    hex(0x597bbc),
                    0.38 + 0.24 * d.y + high * 0.29,
                )
            } else {
                mix3(
                    hex(0x765a55),
                    hex(0xd4cb9d),
                    0.55 + 0.29 * d.y + 0.27 * high,
                )
            };
            mb.v(
                p,
                Vec3::Y,
                mul3(tone, (1. - 0.73 * flake + 0.38 * low) * (1. - 0.47 * under)),
                CLIFF,
                [0.; 4],
            );
            join(mb, start, around, j, k);
        }
    }
    ring_normals(mb, start, around, steps + 1);
    let stacks = if slate {
        [
            (-22., -26., 7.4, 8.9, 6., 0.25),
            (-15., -20., 5., 7.65, 5., 0.23),
            (-13.58, -18., 3.92, 5.34, 3.6, 0.18),
            (-11.78, -23., 2.46, 8., 2.83, 0.46),
            (21., -22., 5.1, 8.3, 5.6, 0.36),
            (17.1, -17., 3.54, 5.64, 3.4, 0.15),
            (7.04, -17., 1.63, 3.16, 1.48, -0.29),
            (16., -26., 3., 8.4, 3.4, 0.32),
        ]
    } else {
        [
            (-22., -24., 7., 8.4, 5., 0.15),
            (-17., -18., 3.54, 6.6, 2.56, 0.18),
            (-14.4, -18., 2.5, 3.92, 2.88, -0.08),
            (-5.26, -20., 2.57, 4.81, 2.26, 0.1),
            (18., -27., 6.2, 7., 4., -0.22),
            (11., -20., 5.14, 4.83, 4.6, 0.36),
            (7.7, -20., 3.1, 3.51, 3.9, 0.2),
            (21., -18., 6., 6.2, 4., 0.04),
        ]
    };
    for (i, (x, z, w, h, d, lean)) in stacks.into_iter().enumerate() {
        let f = v(x, floor_height(x, z) - 1.02, z);
        headland(
            mb,
            if slate { Shale } else { Chalk },
            f,
            v(w, h, d),
            lean,
            seed + 90 * i as u32,
        );
    }
}

pub(super) fn basalt(mb: &mut Mb, rng: &mut Rng) {
    // Joined six-sided columns with slanted, chipped ends, broken away
    // at different heights. Keep an open notch over the wreck.
    for side in [-1.0, 1.] {
        for j in 0..4 {
            for k in 0..9 {
                let x = side * (6.9 + 1.84 * k as f32 + 0.89 * (j % 2) as f32);
                let z = -16.81 - 1.47 * j as f32 - 0.41 * k as f32;
                let foot = v(x, floor_height(x, z) - 1.62, z);
                let crest = 0.7 + 0.31 * (0.68 * k as f32 + side * 2.14).cos();
                let h =
                    (4.08 + j as f32 * 1.74 + crest * 2.13 + rng.sym() * 1.67).min(5.8 - foot.y);
                let r = rng.range(1.03, 1.33);
                let lean = 0.12 * side + rng.sym() * 0.067;
                let seed = 542 + j * 710 + k * 97;
                let base = mb.verts.len() as u32;
                let pigment = mix3(hex(0x251c24), hex(0x806159), rng.f32());
                let cleft = rng.range(0., TAU);
                let (steps, around) = (26, 30);
                for m in 0..=steps {
                    let f = m as f32 / steps as f32;
                    let lip = smoothstep(0.88, 1., f);
                    for n in 0..around {
                        let a = n as f32 * TAU / around as f32 + 0.11;
                        let d = v(a.cos(), 0., a.sin());
                        let shape = 0.93 / ((n % 5) as f32 * PI / 15. - PI / 6.).cos();
                        let chip = fbm3(d * 2.19 + Vec3::Y * f * 5.23, 2, seed) - 0.5;
                        let fault = smoothstep(0.62, 0.98, (a - cleft).cos() + 0.22 * chip);
                        let joint = 1.
                            - smoothstep(
                                0.03,
                                0.36,
                                (2.75 * h * f + cleft + 0.26 * d.z + chip).sin().abs(),
                            );
                        let width = r
                            * (shape + chip * 0.16
                                - joint * 0.065
                                - 0.74 * lip
                                - 0.17 * lip * fault);
                        let y = f * h - (0.41 * d.x * side + 0.65 * fault) * f * f * (1. - lip)
                            + chip * 0.21;
                        let pos = foot + Vec3::Y * y + Vec3::X * (lean * f * h) + d * width;
                        let color = mul3(
                            pigment,
                            (0.54 + 0.61 * f + chip * 0.41 + lip * 0.28)
                                * (1. - 0.39 * joint - 0.26 * fault),
                        );
                        mb.v(pos, Vec3::Y, color, CLIFF, [0.; 4]);
                        join(mb, base, around, m, n);
                    }
                }
                ring_normals(mb, base, around, steps + 1);
                let peak = mb.v(
                    foot + Vec3::Y * h + Vec3::X * (lean * h),
                    Vec3::Y,
                    pigment,
                    CLIFF,
                    [0.; 4],
                );
                for n in 0..around {
                    let end = base + around * steps;
                    mb.tri(end + n, peak, end + (n + 1) % around);
                }
            }
        }
    }
}

pub(super) fn abyss(mb: &mut Mb) {
    for (i, (x, z, w, h)) in [
        (-22., -17., 6., 10.9),
        (-16., -19., 5., 9.15),
        (-9.8, -23., 4.23, 10.1),
        (-7.2, -21., 3.6, 6.1),
        (-5.6, -30., 2.8, 8.65),
        (20., -24., 7.2, 10.8),
        (14.6, -18., 5.3, 8.23),
        (11., -21., 2.32, 9.48),
        (8.64, -18., 3., 6.3),
        (6.5, -24., 3.1, 4.9),
    ]
    .into_iter()
    .enumerate()
    {
        let foot = v(x, floor_height(x, z) - 1.5, z);
        headland(
            mb,
            Chimney,
            foot,
            v(w, h, w * 0.76),
            0.19 * x.signum(),
            6183 + i as u32 * 37,
        );
    }
}

// Deep hollow throat with a rolled mineral lip, enclosed dark interior and
// accreted mineral rings. Cavity walls continue below the visible rim.
pub(super) fn vent(mb: &mut Mb, p: Vec3, slope: Vec3, r: f32, phase: f32, hot: bool) {
    let base = mb.verts.len() as u32;
    let rows = [
        (0., 2.34),
        (0.16, 2.05),
        (0.29, 1.67),
        (0.35, 1.8),
        (0.39, 1.59),
        (0.56, 1.23),
        (0.68, 1.16),
        (0.79, 1.32),
        (0.85, 1.16),
        (0.979, 0.93),
        (0.979, 0.93),
        (0.99, 0.91),
        (1., 0.89),
        (1., 0.65),
        (0.96, 0.53),
        (0.86, 0.26),
        (0.69, 0.02),
    ];
    let around = 28;
    for (i, (f, w)) in rows.into_iter().enumerate() {
        let lip = smoothstep(0.93, 1., f);
        for k in 0..around {
            let a = TAU * k as f32 / around as f32;
            let d = v(a.cos(), 0., a.sin());
            let ridge = 0.11 * (5. * a + phase).cos() + 0.071 * (9. * a - f * 2.7).sin();
            let edge = (0.15 * (a * 3. + phase).cos() + ridge) * lip;
            let dx = 0.23 * (phase + f * 4.5).sin() * r;
            let pos = p + slope * f + Vec3::X * dx + d * r * w * (1. + ridge) + Vec3::Y * r * edge;
            let color = if i < 10 {
                mix3(hex(0x26232a), hex(0x777366), (f + ridge) * 0.73)
            } else {
                mul3(
                    hex(if hot { 0xff8737 } else { 0x65ccd4 }),
                    if i > 13 {
                        0.018
                    } else {
                        0.38 + lip * 0.32 + ridge
                    },
                )
            };
            mb.v(
                pos,
                Vec3::Y,
                color,
                if i >= 10 { TIP } else { CLIFF },
                [0.; 4],
            );
            join(mb, base, around, i as u32, k);
        }
    }
    ring_normals(mb, base, around, rows.len() as u32);
}
