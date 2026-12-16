//! The Oar Bed. Dimensions in metres, +X toward the bow. The timbers,
// fittings and growth share one rolled frame; the flotsam follows the sand.
use super::*;
use glam::vec3 as v;

const TIMBER: f32 = 21.;
const BRONZE: f32 = 20.;
const CORD: f32 = 25.;
const OAK: u32 = 0x986043;
const DARK: u32 = 0x513533;
const TAR: u32 = 0x243336;
const COPPER: u32 = 0xca9659;
const PATINA: u32 = 0x4d9d89;
const PAINT: u32 = 0xaa4332;
const BONE: u32 = 0xe2c07a;
const ROPE: u32 = 0xb08c67;
const LENGTH: f32 = 7.85;
const YAW: f32 = -0.245;
const ROLL: f32 = 0.51;

fn color(c: u32) -> f32 {
    match c {
        COPPER | PATINA => BRONZE,
        ROPE => CORD,
        _ => TIMBER,
    }
}
fn strand(m: &mut Mb, path: &[Vec3], r: f32, c: u32) {
    tube(
        m,
        path,
        &vec![r; path.len()],
        if r >= 0.04 { 10 } else { 6 },
        &|t| mul3(hex(c), 0.8 + 0.2 * t),
        color(c),
        &|_| [0.; 4],
        true,
    );
}
fn arc(m: &mut Mb, n: usize, r: f32, c: u32, curve: impl Fn(f32) -> Vec3) {
    let pts: Vec<_> = (0..=n).map(|i| curve(i as f32 / n as f32)).collect();
    strand(m, &pts, r, c);
}
fn bead(m: &mut Mb, p: Vec3, scale: Vec3, c: u32, level: u32) {
    let mut model = landmarks::Model {
        mb: m,
        mat: color(c),
    };
    model.oval(p, scale, Quat::IDENTITY, c, level)
}
fn face(m: &mut Mb, q: [Vec3; 4], c: u32, shade: f32) {
    let Some(n) = (q[2] - q[0]).cross(q[3] - q[1]).try_normalize() else {
        return;
    };
    let k = m.verts.len() as u32;
    for p in q {
        m.v(p, n, mul3(hex(c), shade), color(c), [0.; 4]);
    }
    m.quad(k, k + 1, k + 2, k + 3);
}
fn plank(m: &mut Mb, q: [Vec3; 4], depth: Vec3, c: u32, shade: f32) {
    let inner = q.map(|p| p - depth);
    face(m, q, c, shade);
    face(m, [inner[3], inner[2], inner[1], inner[0]], c, shade * 0.64);
    for j in 0..4 {
        let i = (j + 1) % 4;
        face(
            m,
            [q[i], q[j], inner[j], inner[i]],
            c,
            shade * [0.46, 0.73, 1.18, 0.62][j],
        );
    }
}
fn beam(m: &mut Mb, a: Vec3, b: Vec3, width: f32, thick: f32, c: u32) {
    let axis = (b - a).normalize();
    let up = if axis.y.abs() > 0.80 {
        Vec3::Z
    } else {
        Vec3::Y
    };
    let side = axis.cross(up).normalize() * width * 0.5;
    let d = side.cross(axis).normalize() * thick;
    let a = a + d * 0.5;
    let b = b + d * 0.5;
    plank(m, [a - side, b - side, b + side, a + side], d, c, 1.);
}
// Hollow sections taper to both stems. The keel rises sharply under the
// stern; the rail turns up later so the outermost frames are nearly vertical.
fn skin(x: f32, h: f32, side: f32) -> Vec3 {
    let q = (x.abs() / LENGTH).min(1.);
    let sheer = 2.68 + q.powi(4) * if x < 0. { 1.45 } else { 1.04 };
    let keel = q.powi(5) * if x < 0. { 2.68 } else { 2.16 };
    let beam = 2.07 * (1. - q.powf(2.52)).max(0.).powf(0.77);
    let girth = (h * 1.92).sin().max(0.).powf(0.55);
    v(x, lerp(keel, sheer, h), side * (0.045 + beam * girth))
}
fn top(x: f32, side: f32) -> Vec3 {
    skin(x, 1., side)
}

fn boards(m: &mut Mb, rng: &mut Rng, side: f32) {
    let normal = Vec3::Z * side;
    let stop = if side > 0. {
        (-3.35, 2.87)
    } else {
        (0.45, 2.09)
    };
    for row in 0..13 {
        let h = row as f32 / 13.;
        let lo = h + 0.001;
        let hi = h + 1. / 13. - 0.002;
        let bite = smoothstep(if side > 0. { 0.17 } else { 0.32 }, 0.78, h);
        let bruise = if row < 3 {
            0x456363
        } else if row == 9 {
            TAR
        } else if row == 12 {
            PAINT
        } else {
            [OAK, 0xb5764a, 0x875437, 0x9d6244][row % 4]
        };
        let mut runs = vec![(-LENGTH, LENGTH)];
        if bite > 0. {
            let mid = (stop.0 + stop.1) * 0.5;
            let l = lerp(mid, stop.0, bite) - rng.range(0., 0.42);
            let r = lerp(mid, stop.1, bite) + rng.range(0., 0.39);
            runs = vec![(-LENGTH, l), (r, LENGTH)];
        }
        for (left, right) in runs {
            // Two rows are cut around the open oar ports. The reveal
            // below the bronze collar continues all the way through.
            let mut sections = vec![];
            let mut start = left;
            if row == 10 || row == 11 {
                for i in -7..=7 {
                    let x = i as f32 * 0.77;
                    if x - 0.15 > start && x + 0.15 < right {
                        sections.push((start, x - 0.14));
                        start = x + 0.14;
                    }
                }
            }
            sections.push((start, right));
            for (mut a, end) in sections {
                while end - a > 0.001 {
                    let b = (a + 2.25 + rng.sym() * 0.5).min(end);
                    let count = ((b - a) / 0.155).ceil() as usize;
                    let offset = normal * rng.range(-0.004, 0.012);
                    let tone = rng.range(0.76, 1.16);
                    for j in 0..count {
                        let x = lerp(a, b, j as f32 / count as f32);
                        let y = lerp(a, b, (j + 1) as f32 / count as f32);
                        let q = [
                            skin(x, lo, side),
                            skin(y, lo, side),
                            skin(y, hi, side),
                            skin(x, hi, side),
                        ]
                        .map(|p| p + offset);
                        plank(m, q, normal * 0.086, bruise, tone);
                        let rise = Vec3::Y * 0.016;
                        face(
                            m,
                            [
                                q[3],
                                q[2],
                                q[2] + normal * 0.01 - rise,
                                q[3] + normal * 0.01 - rise,
                            ],
                            bruise,
                            tone * 1.48,
                        );
                    }
                    a = b + 0.012;
                }
            }
            if bite > 0. {
                let (s, sign) = if right == LENGTH {
                    (left, -1.)
                } else {
                    (right, 1.)
                };
                for i in 0..4 {
                    let ah = lerp(lo, hi, i as f32 / 4.);
                    let bh = ah + (hi - lo) * 0.25;
                    let a = skin(s, ah, side);
                    let b = skin(s, bh, side);
                    let broken = Vec3::X * sign * rng.range(0.08, 0.46) + normal * rng.sym() * 0.12;
                    plank(
                        m,
                        [a, a + broken, b + broken * 0.55, b],
                        normal * 0.036,
                        bruise,
                        rng.range(0.7, 1.),
                    );
                }
            }
        }
    }
    for (a, b) in [(-LENGTH, stop.0 - 0.25), (stop.1 + 0.17, LENGTH)] {
        for (h, r, c) in [
            (1., 0.097, TAR),
            (0.976, 0.022, BONE),
            (0.916, 0.03, COPPER),
            (0.76, 0.082, DARK),
            (0.726, 0.022, BONE),
        ] {
            arc(m, 52, r, c, |t| {
                skin(lerp(a, b, t), h, side) + normal * (r * 0.50)
            });
        }
        for j in -7..=7 {
            let x = j as f32 * 0.77;
            if x < a + 0.2 || x > b - 0.2 {
                continue;
            }
            let p = skin(x, 11. / 13., side);
            arc(
                m,
                20,
                0.042,
                if j % 3 == 0 { COPPER } else { PATINA },
                |t| {
                    skin(
                        x + 0.159 * (TAU * t).cos(),
                        11. / 13. + 0.076 * (TAU * t).sin(),
                        side,
                    ) + normal * 0.018
                },
            );
            for dx in [-0.21, 0.21] {
                let v = skin(x + dx, 0.75, side);
                bead(m, v + normal * 0.112, Vec3::splat(0.034), COPPER, 0);
            }
            if (side > 0. && (j == -6 || j == 5)) || (side < 0. && j == -3) {
                let d = (v(-0.42, 0., side) - Vec3::Y * 0.17).normalize();
                strand(m, &[p - d * 0.66, p + d * 1.32], 0.067, OAK);
                for i in 0..5 {
                    let a = p + d * (0.21 + i as f32 * 0.026);
                    strand(m, &[a, a + d * 0.026], 0.079, ROPE);
                }
            }
        }
    }
}
fn frame(m: &mut Mb, rng: &mut Rng) {
    arc(m, 74, 0.205, DARK, |t| {
        skin(lerp(-LENGTH, LENGTH, t), 0., 0.)
    });
    for j in -10..=9 {
        let x = (j as f32 + 0.5) * 0.77;
        let mut seats = [Vec3::ZERO; 2];
        for (idx, side) in [-1., 1.].into_iter().enumerate() {
            let open = if side > 0. {
                (-3.5..3.1).contains(&x)
            } else {
                (0.35..2.25).contains(&x)
            };
            let tip = if open { rng.range(0.51, 1.02) } else { 0.985 };
            let s = if j % 3 == 0 { OAK } else { DARK };
            let lean = if open { rng.sym() * 0.43 } else { 0. };
            let rib = |h: f32| skin(x, h, side) - Vec3::Z * side * 0.137 + Vec3::X * lean * h * h;
            seats[idx] = rib(0.645);
            arc(m, 22, 0.111, s, |u| rib(tip * u * u));
            arc(m, 17, 0.021, OAK, |u| rib(tip * u * u) + Vec3::X * 0.092);
            if open {
                for i in -1..=1 {
                    let p = rib(tip) + Vec3::X * i as f32 * 0.052;
                    strand(
                        m,
                        &[p, p + v(lean * 0.28, rng.range(0.06, 0.24), -side * 0.04)],
                        0.031,
                        0xbd865c,
                    );
                }
            }
        }
        if j % 2 == 0 || x.abs() > 4. {
            let mut end = seats[1];
            if x.abs() < 3. {
                end = end.lerp(seats[0], rng.range(0.34, 0.82));
                end.y -= rng.range(0.62, 1.2);
            }
            beam(m, seats[0], end, 0.36, 0.115, OAK);
            for p in [seats[0], end] {
                strand(m, &[p - Vec3::X * 0.13, p + Vec3::X * 0.13], 0.071, TAR);
            }
        }
    }
    // Remnants of foredeck and rowing benches. The central hold is open.
    for end in [-1., 1.] {
        for j in -4..=4 {
            let z = j as f32 * 0.273;
            let x1 = end * (4.19 + rng.sym() * 0.30);
            let x2 = end * (7.11 - z.abs() * 1.47);
            beam(
                m,
                v(x1, 1.98, z),
                v(x2, 2.58 - z.abs() * 0.36, z),
                0.26,
                0.078,
                if j % 2 == 0 { OAK } else { 0xb9794a },
            );
        }
        for x in [4.28, 5.22, 6.21] {
            let y = 1.89 + 0.21 * (x - 4.19);
            let ext = skin(x * end, 0.74, 1.).z;
            beam(
                m,
                v(x * end, y, -ext),
                v(x * end, y, ext),
                0.139,
                0.164,
                DARK,
            );
        }
    }
    // A snapped mast supported at its step. Rope turns and hanging shroud.
    let p = v(-1.55, 0.1, 0.);
    let mast = v(0.45, 4.02, 0.26);
    strand(m, &[p, p + mast], 0.161, 0x835038);
    for i in 0..8 {
        let y = 0.78 + i as f32 * 0.011;
        strand(m, &[p + mast * y, p + mast * (y + 0.011)], 0.179, ROPE);
    }
    for j in 0..7 {
        let a = TAU * j as f32 / 7.;
        let q = p + mast + v(a.cos(), 0., a.sin()) * 0.092;
        strand(m, &[q, q + mast * rng.range(0.05, 0.13)], 0.045, OAK);
    }
    for (x, z, sag) in [(-6.2, 1., 0.63), (-5.65, -1., 0.67), (3.9, -1., 1.61)] {
        let a = p + mast * 0.815;
        let b = top(x, z);
        arc(m, 40, 0.026, ROPE, |u| {
            a.lerp(b, u) - Vec3::Y * (PI * u).sin() * sag
        });
        for j in 0..3 {
            arc(m, 16, 0.019, ROPE, |t| {
                b + v(
                    j as f32 * 0.037,
                    0.121 * (TAU * t).cos(),
                    0.121 * (TAU * t).sin(),
                )
            });
        }
    }
}
fn stems(m: &mut Mb) {
    for end in [-1., 1.] {
        let root = top(end * LENGTH, 0.);
        let bottom = skin(end * LENGTH, 0., 0.);
        let crown = |t: f32| {
            root + v(
                end * (0.81 * (t * PI * 0.79).sin() - 0.72 * t * t),
                if end > 0. { 1.48 } else { 1.1 } * (t * PI * 0.57).sin(),
                0.,
            )
        };
        strand(m, &[bottom, root], 0.182, DARK);
        arc(m, 32, 0.17, OAK, crown);
        for side in [-1., 1.] {
            let lip = Vec3::Z * side * 0.142;
            arc(m, 32, 0.04, COPPER, |t| crown(t) + lip);
            let a = bottom + lip;
            strand(m, &[a, root + lip], 0.056, COPPER);
            for i in 0..5 {
                let p = bottom.lerp(root, (i as f32 + 0.5) * 0.2);
                strand(m, &[p + lip, p - Vec3::X * end * 0.23 + lip], 0.052, PATINA);
            }
            if end < 0. {
                continue;
            }
            // An inlaid apotropaic eye follows the hull curvature.
            let eye = |x: f32, y: f32, d: f32| skin(6.72 + x, 0.756 + y, side) + Vec3::Z * side * d;
            for j in 0..24 {
                let k = |u: f32| {
                    let x = (u / 24. - 0.5) * 1.47;
                    let h = (u * PI / 24.).sin() * 0.136;
                    [eye(x, -h, 0.045), eye(x, h, 0.045)]
                };
                let [a, b] = k(j as f32);
                let [c, d] = k(j as f32 + 1.);
                face(m, [a, c, d, b], BONE, 1.);
            }
            arc(m, 45, 0.045, TAR, |t| {
                eye(0.755 * (t * TAU).cos(), 0.14 * (t * TAU).sin(), 0.059)
            });
            arc(m, 36, 0.026, COPPER, |t| {
                eye(0.79 * (t * TAU).cos(), 0.162 * (t * TAU).sin(), 0.083)
            });
            let p = eye(0., 0., 0.088);
            let rot = Quat::from_rotation_y(side * 0.53);
            let mut model = landmarks::Model { mb: m, mat: BRONZE };
            model.oval(p, v(0.242, 0.243, 0.064), rot, PATINA, 2);
            model.mat = TIMBER;
            model.oval(
                p + rot * Vec3::Z * side * 0.057,
                v(0.133, 0.146, 0.052),
                rot,
                TAR,
                2,
            );
        }
        let tip = crown(1.);
        bead(m, tip, v(0.205, 0.237, 0.191), PATINA, 2);
        for j in 0..5 {
            let theta = 0.4 + j as f32 * 0.29;
            arc(m, 13, 0.046, if j % 2 == 0 { COPPER } else { OAK }, |t| {
                tip + v(-end * theta.sin() * t, t * theta.cos() + 0.47 * t * t, 0.)
                    * (0.58 + 0.20 * (j as f32).sin())
            });
        }
    }
}
// Irregular colonies follow the worn rail. Each tube changes radius at its
// mouth, leaving a dark depression below the lip.
fn fouling(m: &mut Mb, rng: &mut Rng, out: Vec3, p: Vec3) {
    let coral = [0xd94f38, 0xa13228, 0xdb7749, 0xe7b088][(rng.next_u64() % 4) as usize];
    let s = out.any_orthonormal_vector();
    let b = out.cross(s);
    let r = rng.range(0.075, 0.174);
    bead(m, p, Vec3::splat(r), coral, 1);
    for j in 0..6 {
        let phi = TAU * j as f32 / 6.;
        let unit = s * phi.cos() + b * phi.sin();
        let q = p + unit * (r * 0.60);
        let dir = (out + unit * rng.range(0.1, 0.72)).normalize();
        let length = r * rng.range(1.05, 2.15);
        let radius = r * rng.range(0.17, 0.32);
        let end = q + length * dir;
        tube(
            m,
            &[
                q,
                end - dir * radius * 0.33,
                end,
                end - dir * radius * 0.08,
                end - dir * radius * 1.15,
            ],
            &[
                radius * 1.33,
                radius,
                radius * 1.17,
                radius * 0.65,
                radius * 0.46,
            ],
            8,
            &|t| {
                if t < 0.40 {
                    hex(coral)
                } else if t < 0.625 {
                    hex(0xffb47a)
                } else {
                    hex(0x63282a)
                }
            },
            3.,
            &|_| [0.; 4],
            true,
        );
    }
}
fn flotsam(m: &mut Mb, rng: &mut Rng, center: Vec3) {
    // Row of fallen sweeps half buried on the leeward side. Fit the
    // individual shafts to the actual scour, including the broken blades.
    let on_sand = |x: f32, z: f32| {
        let p = center + Quat::from_rotation_y(YAW) * v(x, 0., z);
        v(p.x, court_height(p.x, p.z), p.z)
    };
    for j in 0..8 {
        let x = -4.2 + j as f32 * 1.27 + rng.sym() * 0.18;
        let z = 2.24 + rng.range(0., 0.75);
        let span = rng.range(1.25, 2.57);
        let bend = rng.range(-1.93, -0.44);
        let oar = |t: f32| on_sand(x + bend * t, z + t * span) + Vec3::Y * 0.023;
        arc(m, 15, 0.053, if j % 3 == 0 { OAK } else { DARK }, oar);
        if j % 3 != 0 {
            let side = (oar(1.) - oar(0.)).cross(Vec3::Y).normalize();
            let points = |t: f32| {
                let w = 0.042 + smoothstep(0.70, 0.85, t) * 0.105;
                let p = oar(t);
                [p + side * w, p - side * w]
            };
            for k in 0..7 {
                let t = 0.70 + k as f32 * 0.055;
                let [a, b] = points(t);
                let [c, d] = points(t + 0.055);
                plank(
                    m,
                    [a, b, d, c],
                    Vec3::Y * 0.06,
                    if k == 5 { PAINT } else { OAK },
                    1.,
                );
            }
        }
        for i in 0..4 {
            let t = 0.204 + i as f32 * 0.011;
            strand(m, &[oar(t), oar(t + 0.011)], 0.061, ROPE);
        }
    }
    for j in 0..31 {
        let x = rng.range(-7.6, 7.6);
        let z = if j % 3 == 0 {
            rng.range(-4.3, -1.5)
        } else {
            rng.range(2.05, 4.95)
        };
        let end = on_sand(x + rng.range(0.34, 1.99), z + rng.sym() * 0.51);
        beam(
            m,
            on_sand(x, z),
            end,
            rng.range(0.087, 0.19),
            0.092,
            if j % 4 == 0 { OAK } else { DARK },
        );
    }
    // Coil of three-strand cord beside the heel of the broken mast.
    let coil = |t: f32| {
        let theta = t * TAU * 4.35;
        let r = 0.13 + t * 0.36;
        on_sand(
            -2.2 + theta.cos() * r + 0.095 * theta.sin(),
            4.21 + theta.sin() * r * 0.81,
        ) + Vec3::Y * (0.042 + 0.019 * (theta * 3.).sin())
    };
    arc(m, 175, 0.035, ROPE, coil);
    let a = coil(1.);
    let b = on_sand(-0.07, 3.14);
    arc(m, 30, 0.033, ROPE, |u| {
        let mut p = a.lerp(b, u) + Vec3::Z * 0.17 * (TAU * u).sin();
        p.y = court_height(p.x, p.z) + 0.034;
        p
    });
}

pub(super) fn build(m: &mut Mb) {
    let first = m.verts.len();
    let mut rng = Rng::new(278151);
    frame(m, &mut rng);
    for side in [-1., 1.] {
        boards(m, &mut rng, side);
        for x in [-6.65, -5.51, -4.17, 3.54, 4.91, 5.62] {
            for _ in 0..4 {
                let p = skin(x + rng.sym() * 0.28, rng.range(0.71, 1.), side);
                let out = (Vec3::Z * side + Vec3::Y * rng.range(0., 1.)).normalize();
                fouling(m, &mut rng, out, p);
            }
        }
        for i in 0..97 {
            let x = lerp(-7.55, 7.55, i as f32 / 96.);
            if x.abs() < 3.8 {
                continue;
            }
            let p = skin(x, 0.79, side) + Vec3::Z * side * 0.071;
            let r = rng.range(0.013, 0.046);
            bead(
                m,
                p,
                Vec3::splat(r),
                if i % 4 == 0 { 0xd6ba98 } else { 0x7f8f6a },
                0,
            );
        }
    }
    stems(m);
    let pose =
        Quat::from_rotation_y(YAW) * Quat::from_rotation_z(0.038) * Quat::from_rotation_x(ROLL);
    let mut bed = [0.; 25];
    for (i, y) in bed.iter_mut().enumerate() {
        let q = pose * skin((i as f32 - 12.) * 0.31, 0.12, 1.);
        *y = court_height(q.x + 4., q.z - 72.) - q.y;
    }
    bed.sort_by(f32::total_cmp);
    let center = v(4., bed[8] - 0.22, -72.);
    for vert in &mut m.verts[first..] {
        let p = center + pose * Vec3::from(vert.pos);
        let n = pose * Vec3::from(vert.nrm);
        vert.pos = p.to_array();
        vert.nrm = n.to_array();
    }
    flotsam(m, &mut rng, center);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn galley_is_grounded_with_swept_ends() {
        let mut m = Mb {
            verts: vec![],
            idx: vec![],
        };
        build(&mut m);
        assert!(m.verts.len() < 400_000);
        assert!(m.idx.iter().all(|&i| (i as usize) < m.verts.len()));
        let (mut wet, mut high, mut low) = (0, 0, 0);
        for (i, a) in m.verts.iter().enumerate() {
            let p = Vec3::from(a.pos);
            assert!(p.is_finite() && Vec3::from(a.nrm).is_normalized());
            if i % 17 != 0 {
                continue;
            }
            let h = p.y - court_height(p.x, p.z);
            if h < 0. {
                wet += 1;
            }
            if h > 3. && p.x > 10. {
                high += 1;
            }
            if h > 3. && p.x < -1. {
                low += 1;
            }
        }
        assert!(wet > 20 && high > 10 && low > 10);
    }
}
