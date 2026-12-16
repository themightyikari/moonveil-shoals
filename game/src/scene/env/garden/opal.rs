//! A Moonveil-only trial. Reserve the centre for the pearl, the resident
//! and open water. Long flexible fans carry tiers of pendant polyps.
use super::*;

fn foot(x: f32, z: f32) -> Vec3 {
    let h = super::super::floors::profile(Reef::Moonveil, x, z, floor_height(x, z));
    Vec3::new(x, super::super::wreck::shoal(x, z, h) - 0.075, z)
}

pub(super) fn veil(mb: &mut Mb, rng: &mut Rng, pos: Vec3, height: f32, rose: bool) {
    let ink = hex(if rose { 0x9a155e } else { 0x313786 });
    let petal = hex(if rose { 0xff296f } else { 0x00b9af });
    let tip = hex(if rose { 0xffb6bd } else { 0x7affe2 });
    let lean = -pos.x.signum();
    let scale = height / 4.;
    for i in 0..6 {
        let u = i as f32 / 5. - 0.5;
        let h = height * (1. - 1.45 * u * u) * rng.range(0.83, 1.08);
        let spread = u * 0.77 + rng.range(-0.05, 0.05);
        let phase = rng.range(0., TAU);
        let side = radial(rng.range(-0.48, 0.48));
        let depth = rng.range(-0.23, 0.23);
        let curve = |t: f32| {
            let arch = (t * PI * 0.5).sin();
            let dx = spread * arch + 0.21 * t.powi(3) * lean + 0.058 * t * (6.2 * t + phase).sin();
            let dz = depth * arch + 0.063 * (t * 5. + phase).cos() * t;
            pos + h * Vec3::new(dx, 1.31 * t - 0.31 * t.powi(3), dz)
        };
        let path: [Vec3; 31] = std::array::from_fn(|j| curve(j as f32 / 30.));
        let widths: [f32; 31] = std::array::from_fn(|j| {
            let t = j as f32 / 30.;
            scale * (0.014 + 0.077 * (1. - t).powf(1.52))
        });
        let motion = |t: f32| scale * 0.205 * t * t;
        tube(
            mb,
            &path,
            &widths,
            7,
            &|t| mix3(mul3(ink, 0.31 + t), petal, t * t),
            FAN,
            &|t| [motion(t), phase, 0.64, t.powi(8) * 0.45],
            true,
        );
        for j in 8..30 {
            for sign in [-1., 1.] {
                let t = (j as f32 + 0.22 * sign) / 30.;
                let mag = (0.09 + 0.91 * (PI * (t - 0.17) / 0.84).sin().max(0.).sqrt())
                    * rng.range(0.085, 0.165)
                    * h;
                let anchor = curve(t);
                let v = (curve(t + 0.01) - curve(t - 0.01)).normalize();
                let dir = (side * sign + Vec3::Z * rng.range(-0.6, 0.8) + v * 0.61).normalize();
                let p = |s: f32| {
                    anchor
                        + mag
                            * (dir * s
                                + v * (0.74 * s * s - 0.34 * s)
                                + Vec3::Z * 0.16 * s * (s * 3. + phase).sin())
                };
                let bright = rng.range(0.43, 1.);
                let bead = mix3(petal, tip, bright);
                let w = scale * rng.range(0.018, 0.037);
                let sway = |s: f32| motion(t) + 0.048 * mag * s * s;
                tube(
                    mb,
                    &[p(0.), p(0.31), p(0.68), p(0.91), p(1.)],
                    &[w, w * 1.14, w * 0.71, w * 1.21, w * 0.57],
                    5,
                    &|s| mix3(mul3(ink, 0.56 + t), bead, s * s),
                    POLYP,
                    &|s| [sway(s), phase, 0.64, bright * s.powi(4)],
                    true,
                );
                if (j + i) % 3 == 0 && t > 0.39 {
                    // Fine trailing filaments with terminal, light-bearing beads.
                    let len = mag * rng.range(0.76, 1.86);
                    let d = |s: f32| {
                        p(0.68)
                            + len
                                * (Vec3::Z * 0.245 * s
                                    + side * sign * (0.29 * s + 0.11 * (5. * s).sin())
                                    - Vec3::Y * s * s)
                    };
                    let strand: [Vec3; 9] = std::array::from_fn(|k| d(k as f32 / 8.));
                    tube(
                        mb,
                        &strand,
                        &[
                            w * 0.54,
                            w * 0.44,
                            w * 0.38,
                            w * 0.33,
                            w * 0.27,
                            w * 0.26,
                            w * 0.30,
                            w * 0.97,
                            w * 0.57,
                        ],
                        4,
                        &|s| mix3(ink, bead, s * s),
                        POLYP,
                        &|s| {
                            [
                                sway(0.68) + len * 0.17 * s * s,
                                phase,
                                0.64,
                                smoothstep(0.68, 0.89, s),
                            ]
                        },
                        true,
                    );
                }
            }
        }
    }
}

// Twisted folded blades. Each leaf has a distinct spine, edges and depth
// profile. Contact shade is painted along the buried lower end.
pub(super) fn leaves(mb: &mut Mb, rng: &mut Rng, pos: Vec3, size: f32, plum: bool) {
    let body = hex(if plum { 0xa52fce } else { 0x007e90 });
    let lip = hex(if plum { 0xff709c } else { 0x60ffd0 });
    let phase = rng.range(0., TAU);
    for j in 0..16 {
        let a = j as f32 * 2.4 + phase;
        let k = j as f32 / 16.;
        let lean = 0.07 + 1.15 * k;
        let h = size * rng.range(0.72, 1.31) * (1. - 0.67 * k);
        let w = size * rng.range(0.047, 0.124);
        let twist = rng.range(-1.14, 1.14);
        let dir = radial(a);
        let offset = pos + dir * (k * size * 0.2);
        let first = mb.verts.len() as u32;
        for i in 0..=10 {
            let t = i as f32 / 10.;
            let wave = (t * 9. + a).sin();
            let span = (PI * t.powf(1.36)).sin().max(0.).sqrt();
            let r = w * (0.04 + span * (0.87 + 0.18 * wave));
            let center = offset
                + h * (Vec3::Y * (t - 0.25 * lean * t.powi(3))
                    + dir * (lean * t + 0.09 * wave * t)
                    + Vec3::X * 0.17 * t * t);
            let facing = radial(a + twist * t);
            let side = facing.cross(Vec3::Y);
            for b in 0..3 {
                let x = b as f32 - 1.;
                let p = center + r * (side * x + facing * 0.36 * x * x);
                let n = (facing - side * 0.65 * x - Vec3::Y * lean).normalize();
                let pigment = mix3(body, lip, 0.32 * x * x * t + 0.58 * t.powi(5));
                mb.v(
                    p,
                    n,
                    mul3(pigment, 0.06 + t * 0.98),
                    PLATE,
                    [0.167 * h * t * t, a, 0.81, t * t * (0.22 + 0.32 * x * x)],
                );
                if b > 0 && i > 0 {
                    let q = first + i * 3 + b;
                    mb.quad(q - 4, q - 1, q, q - 3);
                }
            }
        }
    }
}

// Grow a crown from concentric whorls of short inner palps and long outer
// guard tentacles. Vary bend, colour and pulse phase across each head.
pub(super) fn jewel(mb: &mut Mb, rng: &mut Rng, pos: Vec3, size: f32, rose: bool) {
    let heart = hex(if rose { 0xfd4b6a } else { 0x0cb2bc });
    let petal = hex(if rose { 0xfe69aa } else { 0x5dffe0 });
    let phase = rng.range(0., TAU);
    let tilt = Quat::from_rotation_z(phase.sin() * 0.58) * Quat::from_rotation_x(0.47);
    let stem = pos + Vec3::Y * size * 0.43;
    tube(
        mb,
        &[pos, stem, stem + tilt * Vec3::Y * size * 0.14],
        &[0.36 * size, 0.26 * size, 0.33 * size],
        12,
        &|t| mul3(heart, t * 0.38),
        VASE,
        &|_| [0.; 4],
        true,
    );
    for j in 0..63 {
        let a = phase + j as f32 * 2.4;
        let d = radial(a);
        let k = (j as f32 / 63.).sqrt();
        let base = stem + tilt * (d * size * k * 0.225);
        let h = size * rng.range(0.78, 1.13);
        let length = 0.17 + 0.94 * k;
        let curl = rng.range(-0.21, 0.19);
        let w = size * rng.range(0.032, 0.058);
        let lift = 1.17 - 0.93 * k;
        let path = |t: f32| {
            base + h
                * length
                * (tilt
                    * (Vec3::Y * (lift * t + 0.26 * (PI * t).sin() + 0.11 * t * t)
                        + d * (k * 0.75 * t * t)
                        + d.cross(Vec3::Y) * curl * t))
        };
        let edge = rng.range(0.55, 1.);
        tube(
            mb,
            &[
                path(0.),
                path(0.31),
                path(0.63),
                path(0.81),
                path(0.94),
                path(1.),
            ],
            &[w * 1.13, w, w * 0.69, w * 0.72, w * 1.33, w * 0.79],
            5,
            &|t| mix3(mul3(heart, 0.29 + 0.55 * t), petal, t.powi(3)),
            POLYP,
            &|t| {
                [
                    h * 0.28 * t * t,
                    phase + 0.43 * a.sin(),
                    0.89,
                    edge * t.powi(3),
                ]
            },
            true,
        );
    }
}

pub(super) fn fringe(mb: &mut Mb, seed: u64) {
    let mut rng = Rng::new(seed ^ 0x728953);
    for (x, z, h, rose) in [
        (-8.25, -2.72, 4.38, true),
        (8.84, -3.38, 5.34, true),
        (5.92, -4.92, 3.22, false),
        (-5.44, -4.52, 2.93, false),
        (-7.18, 0.91, 2.75, false),
        (6.42, 0.32, 2.27, true),
        (-6.06, 3.85, 2.48, false),
        (6.41, 4.06, 2.17, false),
    ] {
        veil(mb, &mut rng, foot(x, z), h, rose);
    }
    for (x, z, h, rose) in [
        (-6.29, 0.48, 1.79, true),
        (-5.29, -0.81, 1.14, false),
        (-6.38, -3.04, 1.42, true),
        (5.34, 0.29, 1.48, false),
        (4.23, -2.75, 1.19, true),
        (4.87, -5.19, 1.44, false),
        (8.00, 0.79, 1.26, true),
        (-4.02, -5.42, 0.92, true),
        (3.12, -7.26, 1.16, false),
        (-5.03, 3.95, 1.21, false),
        (5.36, 4.32, 1.55, true),
    ] {
        for k in 0..3 {
            let dx = rng.range(-0.58, 0.58);
            let dz = rng.range(-0.32, 0.42);
            leaves(
                mb,
                &mut rng,
                foot(x + dx, z + dz),
                h * (1. - 0.26 * k as f32),
                rose,
            );
        }
        for k in 0..3 {
            let dx = -x.signum() * (0.14 + 0.32 * k as f32);
            let dz = rng.range(0.44, 0.94);
            jewel(
                mb,
                &mut rng,
                foot(x + dx, z + dz),
                h * (0.43 - 0.094 * k as f32),
                !rose,
            );
        }
    }
}

// Extend the garden beyond the central reef. Each stretch has a different
// silhouette when viewed from either end of the swim lane. The visual
// breaks between each patch frame the wreck, the vault and the shell.
pub(super) fn outer(mb: &mut Mb, seed: u64) {
    let mut rng = Rng::new(seed ^ 0x6142ae);
    shell(mb, foot(-0.36, 20.73));
    overhangs(mb, &mut rng);
    // Keep the seeded central and outer colony distributions independent.
    let mut rng = Rng::new(seed ^ 0x5011abc);
    let pigments = [
        (0x007798, 0x6cffec),
        (0x542494, 0xbda5ff),
        (0xb0247c, 0xff8aa5),
        (0x2c489c, 0x47ebfa),
        (0x6f337d, 0xffbe84),
        (0x07547a, 0x32ffc0),
    ];
    for (i, (x, z, h, form, k)) in [
        (-11.8, 4.6, 1.38, Plume, 1),
        (-14.7, 1.2, 1.27, Lace, 2),
        (-15.7, 6.8, 1.94, Lace, 0),
        (-12.5, 7.1, 1.12, Chalice, 2),
        (-14.8, 13.5, 1.7, Plume, 1),
        (-9.7, 11.7, 1.3, Rose, 3),
        (-9.9, 15.3, 1.21, Chalice, 1),
        (-10.8, 19.2, 1.61, Plume, 0),
        (-7.2, 18.4, 1.64, Lace, 2),
        (-4.2, 19.8, 1.33, Chalice, 1),
        (-3.4, 22., 1.45, Rose, 0),
        (-1.1, 23.5, 1.32, Lace, 3),
        (3.95, 19.22, 1.28, Plume, 1),
        (5.3, 19.7, 1.3, Chimney, 4),
        (8.2, 20.3, 1.47, Lace, 0),
        (10., 15.6, 1.25, Rose, 1),
        (13.3, 14.3, 1.33, Chalice, 4),
        (13., 10.9, 1.9, Table, 3),
        (15.1, 8.5, 1.31, Table, 0),
        (12.2, 6.7, 1.5, Plume, 2),
        (13.8, 2.6, 1.9, Table, 5),
        (16.3, 0.7, 1.22, Chalice, 4),
        (15.9, -2.7, 1.85, Table, 3),
        (13.4, -4.5, 1.34, Rose, 0),
        (15.8, -7.5, 1.12, Plume, 2),
        (14.8, -11., 1.66, Table, 3),
        (9.8, -10.5, 1.12, Chalice, 2),
        (11.7, -14.1, 0.84, Rose, 0),
        (7.8, -15.8, 0.87, Plume, 3),
        (14.3, -14.9, 0.96, Chimney, 2),
        (7.3, -20.6, 0.74, Chalice, 0),
        (13.8, -21.9, 0.81, Rose, 1),
        (9.3, -24.7, 0.82, Plume, 4),
        (6.9, -26., 0.74, Chimney, 0),
        (12.8, -28.7, 0.84, Chalice, 2),
        (9.8, -31.2, 0.77, Rose, 1),
        (4.7, -32.7, 0.83, Plume, 0),
        (-2.1, -33.3, 0.84, Lace, 1),
        (-5.8, -29.9, 0.92, Chalice, 2),
        (-8.7, -26.9, 1.15, Chimney, 1),
        (-8.87, -24.48, 0.88, Lace, 0),
        (-7.65, -17.6, 1.06, Chalice, 3),
        (-10.4, -13.3, 1.47, Lace, 0),
        (-7.1, -12.1, 1.37, Plume, 1),
        (-11.2, -9.2, 0.92, Rose, 2),
        (-15.8, -11.2, 1.21, Chimney, 0),
        (-17.8, -1.2, 1.76, Plume, 4),
        (-14.2, -2.6, 0.83, Rose, 5),
        (3.9, -13.4, 0.88, Plume, 0),
        (-3.9, -15.3, 1.25, Chimney, 1),
        (-7.4, 9.7, 0.92, Plume, 0),
        (8.3, 9.1, 0.93, Chalice, 3),
        (12.75, 19.1, 1.34, Plume, 1),
        (15.6, 18.8, 1.33, Rose, 2),
        (17.8, 20.6, 1.19, Chimney, 0),
        (16.71, 16.3, 1.09, Lace, 3),
        (20.6, 16.8, 1.18, Plume, 1),
        (18.54, 23.95, 1.31, Chalice, 2),
        (-13.7, -33.1, 0.83, Rose, 3),
        (-16.7, -33.9, 1.14, Plume, 2),
        (-17.7, -36.7, 1.12, Lace, 0),
        (-14.7, -38.8, 0.99, Plume, 3),
        (-12.7, -40.4, 0.91, Chimney, 1),
        (-20.1, -31.8, 1.04, Chalice, 2),
        (-8.6, -35.6, 1.08, Rose, 1),
        (0.7, -28.8, 0.89, Chimney, 0),
        (-2.8, -26.8, 0.61, Chalice, 2),
        (15.1, -12.6, 1.12, Plume, 1),
        // Broken bands (kept below the gallery lights) around the stern,
        // the detached forefoot and the down-current debris.
        (-7.82, -19.15, 1.09, Lace, 0),
        (-6.43, -18.00, 0.68, Rose, 1),
        (-6.07, -22.66, 1.20, Plume, 2),
        (-3.51, -18.27, 0.76, Antler, 1),
        (-2.03, -17.23, 0.46, Rose, 0),
        (1.14, -19.40, 0.65, Plume, 0),
        (3.72, -19.61, 1.06, Lace, 2),
        (4.69, -20.18, 0.88, Chalice, 1),
        (3.28, -23.41, 0.65, Plume, 3),
        (-0.13, -23.81, 0.77, Chimney, 0),
    ]
    .into_iter()
    .enumerate()
    {
        let root = foot(x, z) - Vec3::Y * 0.10;
        let hue = pigments[k];
        let s = mb.verts.len();
        Colony {
            root,
            size: h,
            phase: rng.range(0., TAU),
            pigment: hex(hue.0),
            tip: hex(hue.1),
        }
        .grow(mb, &mut rng, form);
        // Splay the lace across the predominant current in each bend.
        if matches!(form, Lace) {
            let rot = Quat::from_rotation_y((x * 0.081).clamp(-1.34, 1.34));
            for v in &mut mb.verts[s..] {
                v.pos = (root + rot * (Vec3::from_array(v.pos) - root)).to_array();
                v.nrm = (rot * Vec3::from_array(v.nrm))
                    .normalize_or_zero()
                    .to_array();
            }
        }
        // In the outer beds leave dark gaps between luminous margins.
        for v in &mut mb.verts[s..] {
            v.sway[3] *= if matches!(form, Plume) { 0.68 } else { 0.87 };
        }
        let theta = rng.range(0., TAU);
        for j in 0..4 {
            let offset = radial(theta + j as f32 * 1.77) * h * rng.range(0.45, 1.28);
            let b = foot(x + offset.x, z + offset.z) - Vec3::Y * 0.043;
            let size = h * rng.range(0.35, 0.90);
            if j == 0 && i % 2 == 1 {
                jewel(mb, &mut rng, b, size * 0.8, k % 2 == 0);
            } else {
                leaves(mb, &mut rng, b, size, (k + j) % 3 == 0);
            }
        }
    }
    for (x, z, h, rose) in [
        (-17.5, 4.3, 4.8, true),
        (-13.7, 15.7, 3.8, false),
        (-4.4, 21.6, 3.65, false),
        (5.8, 21.2, 3.9, true),
        (14.6, 13.9, 4.58, false),
        (17.8, -8.5, 4.23, true),
        (4.1, -26.1, 2.35, false),
        (-9.65, -12.4, 3.49, true),
        (17.4, 22.1, 3.41, true),
        (-16.7, -30.8, 2.6, false),
        (19.6, -3.25, 3.96, false),
        (-16.7, 4.8, 4.05, true),
    ] {
        veil(mb, &mut rng, foot(x, z), h, rose);
    }
}

// Use exposed points on the actual rocks, so the shelves cannot hover
// beside the cliff. Small colonies grow out from the face toward light.
fn overhangs(mb: &mut Mb, rng: &mut Rng) {
    let mut cliff = Vec::new();
    let mut stone = Vec::new();
    for v in &mb.verts {
        let p = Vec3::from(v.pos);
        let n = Vec3::from(v.nrm);
        if p.y < -4.5 || p.y > 4. {
            continue;
        }
        if v.col[3] == 9. && v.sway[3] == -12. {
            cliff.push((p, n));
        } else if v.col[3] == ROCK && (p.x.abs() > 11. || p.z > 20. || p.z < -29.) {
            stone.push((p, n));
        }
    }
    for (i, (x, y, z, h)) in [
        (6.7, -1.1, -17.6, 0.53),
        (7.6, 0.4, -17.7, 0.79),
        (9.35, 1.1, -18., 0.49),
        (13.9, 1.7, -18.5, 0.55),
        (14.3, -0.52, -18.6, 0.84),
        (15., -1.47, -19., 0.53),
        (7., -0.3, -21., 0.64),
        (7.75, 1.3, -21.7, 0.68),
        (10.1, 2.35, -22., 0.49),
        (13.2, 1.74, -23., 0.62),
        (14.21, -0.89, -23., 0.76),
        (-18.3, 0.37, 4.4, 0.94),
        (-18.3, -1.08, 6.5, 0.72),
        (-18.4, -1.92, 8., 1.03),
        (-19., 0.7, 10.6, 0.88),
        (-21., 0.42, -4.2, 1.02),
        (-16., -1.67, -6.4, 0.79),
        (19.2, 0.17, -2.91, 0.97),
        (17.16, -2.52, -4.31, 0.92),
        (18., -0.74, -7.8, 0.84),
        (19.53, 0.68, -8.3, 0.93),
        (16., -0.9, 2.4, 0.77),
        (14.57, -1.5, 6., 1.13),
        (19., -0.04, 20., 0.89),
        (13.8, 0.17, 21.4, 0.75),
        (-12.7, -1.09, 21.6, 0.77),
        (-8.9, 0.47, 25.5, 0.86),
        (-16., 0.11, -32., 0.92),
        (-13., 0.34, -37.8, 0.74),
        (12., -0.47, -36.2, 0.68),
        (6.3, -0.95, -30.7, 0.79),
    ]
    .into_iter()
    .enumerate()
    {
        let aim = Vec3::new(x, y, z);
        let arch = i < 11;
        let choices = if arch { &cliff } else { &stone };
        let mut best = 6.2;
        let mut hit = None;
        for &(p, n) in choices {
            let d = (p - aim).length_squared();
            if d > best {
                continue;
            }
            let toward = if arch {
                Vec3::Z * if i < 6 { 1. } else { -1. }
            } else {
                Vec3::new(-p.x, 1.2, -p.z - 5.).normalize()
            };
            let score = d + 0.88 * (1. - toward.dot(n));
            if score < best {
                best = score;
                hit = Some((p, n, toward))
            }
        }
        let Some((p, n, face)) = hit else { continue };
        let axis = (n * 0.39 + face * 0.67 + Vec3::Y * 0.39).normalize();
        let root = p - axis * 0.15;
        let q = Quat::from_rotation_arc(Vec3::Y, axis);
        let start = mb.verts.len();
        let pink = i % 3 == 0;
        if i % 4 == 0 {
            jewel(mb, rng, root, h, pink);
        } else {
            let c = Colony {
                root,
                size: h,
                phase: rng.range(0., TAU),
                pigment: hex(if pink { 0x952b75 } else { 0x3f3592 }),
                tip: hex(if pink { 0xffb1b0 } else { 0x60ffe9 }),
            };
            if i % 2 == 0 {
                c.polyps(mb, rng, Chalice)
            } else {
                c.plate(mb, rng, false)
            }
        }
        leaves(mb, rng, root, h * 1.1, !pink);
        for v in &mut mb.verts[start..] {
            v.pos = (root + q * (Vec3::from(v.pos) - root)).to_array();
            v.nrm = (q * Vec3::from(v.nrm)).normalize_or_zero().to_array();
            v.sway[3] *= 0.61;
            for channel in &mut v.col[..3] {
                *channel *= 0.78
            }
        }
        // A trail of tiny buds and curling threads links the showy
        // flowers to the stone. Each arc dives into the rock at its base.
        let mut r = Rng::new(936753 + 149 * i as u64);
        let cold = hex(if pink { 0x68225e } else { 0x12516f });
        let hot = hex(if pink { 0xfd9cb5 } else { 0x8af8ee });
        for j in 0..17 {
            let a = r.range(0., TAU);
            let out = q * radial(a);
            let length = h * r.range(0.52, 1.55);
            let drop = if arch && (i == 2 || i == 8) {
                0.26
            } else {
                r.range(0.43, 1.1)
            };
            let sway = r.range(0.47, 0.85);
            let start = root + out * h * 0.13;
            let path = |t: f32| {
                start
                    + length
                        * (axis * t * (0.7 - 0.42 * t)
                            + out * t * (0.66 + 0.16 * (a + 4. * t).sin())
                            - Vec3::Y * drop * t * t
                            + Vec3::X * 0.05 * t * (7. * t + a).sin())
            };
            let points: [Vec3; 9] = std::array::from_fn(|l| path(l as f32 / 8.));
            let bulb = j % 3 == 0;
            let radius: [f32; 9] = std::array::from_fn(|l| {
                h * if bulb && l == 7 {
                    0.057
                } else {
                    0.047 - 0.005 * l as f32
                }
            });
            tube(
                mb,
                &points,
                &radius,
                5,
                &|t| mix3(cold, hot, t.powi(6) * sway),
                POLYP,
                &|t| [0.15 * t * t, a, 0.64, sway * t.powi(4)],
                true,
            );
        }
    }
}

// An empty nautiloid shell washed into the back pool. The expanding
// whorl has an exterior, a rounded returning lip and a recessed throat.
// Bands curve with the growth lines and turn into nacre at the opening.
fn shell(mb: &mut Mb, base: Vec3) {
    let q =
        Quat::from_rotation_y(-0.28) * Quat::from_rotation_x(-0.39) * Quat::from_rotation_z(-0.21);
    let center = base + Vec3::Y * 1.30;
    let end = 0.37;
    let turn = |theta: f32, a: f32, d: f32| {
        let r = 1.59 * (0.183 * (theta - end)).exp();
        let rib = theta * 20. + 3.66 * a.cos() + 0.27 * (6. * a + theta).sin();
        let seam = 0.021 * rib.sin() + 0.007 * (4. * rib).cos() + 0.018 * (5. * a).cos();
        let flare = 0.135 * smoothstep(-0.12, end, theta);
        let width = (0.565 + seam + flare) * r * d;
        let radial = Vec3::new(theta.cos(), theta.sin(), 0.);
        center + q * (radial * (r + width * a.cos()) + Vec3::Z * width * 1.23 * a.sin())
    };
    let mut rings = Vec::new();
    for j in 0..=396 {
        let t = j as f32 / 396.;
        rings.push((end - 2.07 * TAU * (1. - t), 1., 0.));
    }
    for j in 1..=12 {
        let a = PI * j as f32 / 12.;
        rings.push((
            end + 0.038 * a.sin(),
            0.944 + 0.056 * a.cos(),
            j as f32 / 12.,
        ));
    }
    for j in 1..=46 {
        let t = j as f32 / 46.;
        rings.push((end - t * 1.23, 0.888 * (1. - 0.998 * t.powi(5)), 1. + t));
    }
    let start = mb.verts.len() as u32;
    let n = 92;
    for (j, &(theta, d, t)) in rings.iter().enumerate() {
        let (s0, d0, _) = rings[j.saturating_sub(1)];
        let (s1, d1, _) = rings[(j + 1).min(rings.len() - 1)];
        for k in 0..n {
            let a = TAU * k as f32 / n as f32;
            let p = turn(theta, a, d);
            let nrm = (turn(s1, a, d1) - turn(s0, a, d0))
                .cross(turn(theta, a + 0.008, d) - turn(theta, a - 0.008, d))
                .normalize();
            let streak = theta * 20. + 3.66 * a.cos() + 0.27 * (6. * a + theta).sin();
            let band = smoothstep(-0.3, 0.54, streak.cos()) * smoothstep(-0.83, 0.23, a.cos());
            let lip = smoothstep(end - 0.14, end, theta);
            let ivory = mix3(
                hex(0xf9bc95),
                hex(0xfff2d4),
                0.5 + 0.5 * (streak * 3.).cos(),
            );
            let shell = mix3(ivory, hex(0x7a2455), 0.95 * band * (1. - lip));
            let nacre = mix3(
                hex(0x28e2ca),
                hex(0xd999ff),
                0.5 + 0.5 * (a * 3. + theta * 11.).cos(),
            );
            let grain = 0.67 + 0.3 * smoothstep(-0.3, 0.95, nrm.y) + 0.08 * (streak * 4.).cos();
            let tone = grain * (1. - smoothstep(1.1, 2., t));
            let col = mul3(mix3(shell, nacre, smoothstep(0., 1.15, t)), tone);
            mb.v(
                p,
                nrm,
                col,
                VASE,
                [0., theta, 0., (0.16 + 0.82 * lip) * tone.min(1.)],
            );
            if j > 0 {
                let l = start + (j as u32 - 1) * n + k;
                let r = start + (j as u32 - 1) * n + (k + 1) % n;
                mb.quad(l, l + n, r + n, r);
            }
        }
    }
}
