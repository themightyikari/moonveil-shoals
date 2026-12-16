//! The drowned lunar packet. Coordinates here follow the keel, +X to the bow.
//! The list, pitch and surveyed berth are applied to all fittings together.
use super::*;
use crate::scene::Reef;
use std::sync::OnceLock;
mod flotsam;
mod gallery;
mod growth;
mod prow;
mod rig;

const WOOD: f32 = 0.;
const METAL: f32 = 2.;
const GLOW: f32 = 5.;
const GLASS: f32 = 6.;
const GILT: u32 = 0xc1914b;
const INK: u32 = 0x172334;
const OAK: u32 = 0x835035;
const BRASS: u32 = 0x92734d;
const KEEL_X: f32 = -1.80;
const KEEL_Z: f32 = -20.92;
const YAW: f32 = 0.19;
const PITCH: f32 = -0.115;
const ROLL: f32 = 0.255;
fn listing() -> Mat4 {
    Mat4::from_translation(Vec3::new(-1.25, -2.45, -28.0))
        * Mat4::from_rotation_y(YAW)
        * Mat4::from_rotation_z(PITCH)
        * Mat4::from_rotation_x(ROLL)
}

pub(crate) fn berth(_reef: Reef, _mode: u32) -> [f32; 4] {
    static LOCATION: OnceLock<[f32; 4]> = OnceLock::new();
    *LOCATION.get_or_init(|| {
        let mut y = [0.; 33];
        for (i, level) in y.iter_mut().enumerate() {
            let x = i as f32 * 0.27 - 4.32;
            let p = listing().transform_point3(skin(x, 0.29, 0.));
            let (u, v) = (p.x + KEEL_X + 1.25, p.z + KEEL_Z + 28.);
            *level = floors::profile(Reef::Moonveil, u, v, floor_height(u, v)) - p.y;
        }
        y.sort_by(f32::total_cmp);
        [KEEL_X + 1.25, y[17].clamp(-1.96, -1.35), KEEL_Z + 28., 0.]
    })
}
pub(super) fn shoal(x: f32, z: f32, ground: f32) -> f32 {
    let (dx, dz) = (x - KEEL_X, z - KEEL_Z);
    if dx.abs() > 9.0 || dz.abs() > 8.0 {
        return ground;
    }
    let (sn, cs) = YAW.sin_cos();
    let (u, v) = (dx * cs - dz * sn, dz * cs + dx * sn);
    let breakup = fbm2(x * 0.62, z * 0.51, 4, 8913) - 0.5;
    let r = ((u / 7.5).powi(2) + ((v + breakup * 0.97) / 4.6).powi(2)).sqrt();
    let w = 1. - smoothstep(0.54, 1.09, r + breakup * 0.22);
    let [_, offset, _, _] = berth(Reef::Moonveil, 0);
    let ridge = -2.99 + offset - u * 0.114 + 0.28 * breakup + 0.11 * (2.2 * u + v).cos();
    // Silt ramps up around the stern where the transom has ploughed
    // into the bank. The broadside still shows the keel through the breach.
    let berm = 0.49 * (-((u + 5.32) / 1.32).powi(2) - (v / 1.83).powi(2)).exp();
    ground + (ridge + berm - ground).max(0.) * w
}
fn sheer(x: f32) -> f32 {
    0.56 + 0.76 * (x.max(0.) / 5.78).powi(3) + 0.49 * (-x.min(0.) / 5.26).powi(3)
}
fn beam(x: f32) -> f32 {
    let aft = (-x / 5.26).max(0.);
    let fore = (x / 5.78).max(0.);
    1.4 * (1. - 0.226 * aft.powi(3)) * (1. - fore.powf(2.85)).max(0.).powf(0.79)
}
fn skin(x: f32, h: f32, side: f32) -> Vec3 {
    let bottom = -1.61 + 1.30 * (x.max(0.) / 5.78).powi(5) + 0.78 * (-x.min(0.) / 5.26).powi(4);
    let width =
        (0.13 + 0.92 * (h.clamp(0.001, 1.) * 1.86).sin().powf(0.69)) * (1. - 0.061 * h.powi(3));
    Vec3::new(x, lerp(bottom, sheer(x), h), beam(x) * side * width)
}
type Color = [f32; 3];
fn face(m: &mut Mb, q: [Vec3; 4], color: Color, kind: f32) {
    let Some(n) = (q[2] - q[0]).cross(q[3] - q[1]).try_normalize() else {
        return;
    };
    let k = m.verts.len() as u32;
    for p in q {
        m.v(p, n, color, 8., [0., kind, 0., 0.]);
    }
    m.quad(k, k + 1, k + 2, k + 3);
}
// A closed plank with a worn bright edge, a dark inner face and dry end grain.
fn plank(m: &mut Mb, q: [Vec3; 4], depth: Vec3, c: Color, kind: f32) {
    face(m, q, c, kind);
    let inner = q.map(|p| p - depth);
    face(m, inner, mul3(c, 0.41), kind);
    for i in 0..4 {
        let j = (i + 1) % 4;
        face(
            m,
            [q[i], q[j], inner[j], inner[i]],
            mul3(c, [0.33, 0.69, 1.23, 0.56][i]),
            kind,
        );
    }
}
fn line(m: &mut Mb, path: &[Vec3], r: f32, c: u32, kind: f32) {
    tube(
        m,
        path,
        &vec![r; path.len()],
        if r > 0.039 { 10 } else { 7 },
        &|_| hex(c),
        8.,
        &|_| [0., kind, 0., 0.],
        false,
    )
}
fn pin(m: &mut Mb, p: Vec3, scale: Vec3, c: u32, kind: f32) {
    let (v, f) = icosphere(1);
    let k = m.verts.len() as u32;
    for d in v {
        m.v(
            p + d * scale,
            (d / scale).normalize(),
            hex(c),
            8.,
            [0., kind, 0., 0.],
        );
    }
    for [a, b, c] in f {
        m.tri(a + k, b + k, c + k);
    }
}
fn timber(m: &mut Mb, a: Vec3, b: Vec3, w: f32, d: f32, c: u32) {
    let v = (b - a).normalize();
    let side = if v.y.abs() > 0.84 { Vec3::Z } else { Vec3::Y };
    let l = v.cross(side).normalize() * w * 0.5;
    let t = v.cross(l).normalize() * d * 0.5;
    plank(
        m,
        [a - l + t, b - l + t, b + l + t, a + l + t],
        t * 2.,
        hex(c),
        WOOD,
    )
}
fn hull(m: &mut Mb, rng: &mut Rng) {
    // The break is wider at the rail. Individual strakes tear at different
    // places rather than following a cut in the mesh.
    for side in [1., -1.] {
        let out = Vec3::Z * side;
        for j in 0..15 {
            let height = j as f32 / 15.;
            let lo = height + 0.0018;
            let hi = height + 0.0645;
            let parted = if side > 0. { j >= 5 } else { j >= 9 };
            let bite = if side > 0. {
                0.43 + height * 0.98
            } else {
                0.012 + height * 0.76
            };
            let left = 0.81 - bite + rng.range(-0.26, 0.16);
            let right = 0.81 + bite + rng.range(-0.18, 0.31);
            let parts = if parted {
                vec![(-5.26, left), (right, 5.777)]
            } else {
                vec![(-5.26, 5.777)]
            };
            let color = match j {
                0..=4 => 0x3c5554,
                5..=8 => 0x724735,
                9 => 0x382b2b,
                10..=12 => 0x89593a,
                _ => 0x224153,
            };
            let tint = mix3(hex(color), hex(0x516764), rng.range(0., 0.24));
            for (start, end) in parts {
                let mut x = start;
                while x < end - 0.002 {
                    let board_end = (x + rng.range(1.25, 3.2)).min(end);
                    let n = ((board_end - x) / 0.25).ceil().max(1.) as usize;
                    let oak = mul3(tint, rng.range(0.69, 1.23));
                    let offset = rng.range(-0.008, 0.012);
                    let mut a = x;
                    for i in 1..=n {
                        let b = lerp(x, board_end, i as f32 / n as f32);
                        let lip = out * offset;
                        let p = |s, h| skin(s, h, side) + lip;
                        let q = [p(a, lo), p(b, lo), p(b, hi), p(a, hi)];
                        plank(m, q, out * 0.083, oak, WOOD);
                        let rim = [
                            q[3],
                            q[2],
                            q[2] + out * 0.007 - Vec3::Y * 0.012,
                            q[3] + out * 0.007 - Vec3::Y * 0.012,
                        ];
                        face(m, rim, mul3(oak, 1.4), WOOD);
                        a = b;
                    }
                    x = board_end + 0.014;
                }
                if parted {
                    let (edge, sign) = if start < -5. { (end, 1.) } else { (start, -1.) };
                    let cuts = 4;
                    for k in 0..cuts {
                        let a = lerp(lo, hi, k as f32 / cuts as f32);
                        let b = a + (hi - lo) / cuts as f32;
                        let dx = sign * rng.range(0.04, 0.42);
                        let kick = out * rng.range(0.02, 0.20);
                        plank(
                            m,
                            [
                                skin(edge, a, side),
                                skin(edge + dx, a + 0.008, side) + kick,
                                skin(edge + dx * 0.5, b, side) + kick * 0.68,
                                skin(edge, b, side),
                            ],
                            out * 0.042,
                            mul3(tint, rng.range(0.52, 1.42)),
                            WOOD,
                        );
                    }
                }
            }
        }
        // Bent frames remain in the breach. Keel-to-rail curvature and a
        // changing cross section are visible inside the hold.
        for i in 0..29 {
            let x = -5.14 + i as f32 * 0.372;
            let broken = (-0.62..2.31).contains(&x);
            let top = if broken { rng.range(0.46, 0.935) } else { 1. };
            let lean = if broken { rng.range(-0.29, 0.24) } else { 0. };
            let frame = |t: f32| skin(x + lean * t * t, t, side) - out * 0.121 + out * lean * t * t;
            for k in 0..12 {
                let (a, b) = (
                    frame(k as f32 * top / 12.),
                    frame((k + 1) as f32 * top / 12.),
                );
                let step = Vec3::X * 0.067;
                plank(
                    m,
                    [a - step, a + step, b + step, b - step],
                    out * 0.095,
                    hex(if k == 11 { 0xc58e59 } else { 0x583829 }),
                    WOOD,
                );
            }
            if !broken && i % 2 == 0 {
                for t in [0.503, 0.821, 0.962] {
                    pin(
                        m,
                        skin(x, t, side) + out * 0.014,
                        Vec3::new(0.023, 0.023, 0.015),
                        BRASS,
                        METAL,
                    );
                }
            }
        }
        // Sweeping wales follow the sheer and stop at the fracture.
        for (h, r, col, ty) in [
            (0.34, 0.067, 0x2b3130, WOOD),
            (0.63, 0.081, 0x382221, WOOD),
            (0.665, 0.022, BRASS, METAL),
            (0.87, 0.047, GILT, METAL),
            (0.912, 0.013, 0xc9a578, METAL),
            (0.99, 0.065, 0x392423, WOOD),
            (1., 0.027, 0xebba70, METAL),
        ] {
            for (lo, hi) in [
                (-5.29, -0.58 + rng.sym() * 0.15),
                (2.39 + rng.sym() * 0.19, 5.777),
            ] {
                let pts: Vec<_> = (0..=48)
                    .map(|i| skin(lerp(lo, hi, i as f32 / 48.), h, side) + out * 0.025)
                    .collect();
                line(m, &pts, r, col, ty);
            }
        }
        // Short surviving sections of the deck rail.
        for (lo, hi) in [(-2.35, -0.79), (2.67, 4.3)] {
            let rail = |t: f32| skin(lerp(lo, hi, t), 1., side) + Vec3::Y * (0.31 + 0.05 * t.sin());
            let p: Vec<_> = (0..=16).map(|j| rail(j as f32 / 16.)).collect();
            line(m, &p, 0.042, OAK, WOOD);
            for k in 0..=7 {
                if k == 3 || (k == 4 && side > 0.) {
                    continue;
                }
                let u = k as f32 / 7.;
                let a = rail(u);
                line(m, &[a - Vec3::Y * 0.34, a], 0.031, BRASS, METAL);
            }
        }
    }
}

fn deck(m: &mut Mb, rng: &mut Rng) {
    // The crown runs fore and aft, under the swept sides. The broken
    // planks at the lip of the hold vary in length and tilt.
    for j in -8..8 {
        let v = j as f32 / 8.;
        let v1 = v + 0.120;
        let y =
            |x: f32, t: f32| Vec3::new(x, sheer(x) - 0.048 * (t * t) - 0.015, t * beam(x) * 0.937);
        let lo = rng.range(-0.79, -0.12);
        let hi = rng.range(1.39, 2.67);
        for (a, b) in [(-5.26, lo), (hi, 5.776)] {
            let n = ((b - a) / 0.34).ceil() as usize;
            let c = mul3(hex(0x916247), rng.range(0.70, 1.15));
            for i in 0..n {
                let x = lerp(a, b, i as f32 / n as f32);
                let e = lerp(a, b, (i + 1) as f32 / n as f32);
                let drop = if i == 0 && a == hi || i + 1 == n && b == lo {
                    Vec3::Y * rng.range(-0.29, 0.063)
                } else {
                    Vec3::ZERO
                };
                let d = if i == 0 { drop } else { Vec3::ZERO };
                let f = if i > 0 { drop } else { Vec3::ZERO };
                plank(
                    m,
                    [y(x, v) + d, y(e, v) + f, y(e, v1) + f, y(x, v1) + d],
                    Vec3::Y * 0.062,
                    c,
                    WOOD,
                );
            }
        }
    }
    for i in -6..6 {
        let z = i as f32 * 0.179;
        let a = Vec3::new(-1., -0.69, z);
        let end = Vec3::X * 4.12;
        let l = Vec3::Z * 0.176;
        plank(
            m,
            [a, a + end, a + end + l, a + l],
            Vec3::Y * 0.08,
            hex(0x3a2d26),
            WOOD,
        );
    }
    for x in [-1.74, -0.79, 2.77, 3.73, 4.57] {
        timber(
            m,
            skin(x, 0.926, 0.93),
            skin(x, 0.926, -0.93),
            0.15,
            0.14,
            OAK,
        );
    }
    for _ in 0..17 {
        let a = Vec3::new(rng.range(-0.6, 0.64), -0.57, rng.sym() * 0.7);
        let b = Vec3::new(
            rng.range(1.11, 2.54),
            -0.57 + rng.range(0.02, 0.44),
            rng.sym() * 0.76,
        );
        timber(m, a, b, 0.12, 0.081, 0x735241);
    }
    // Weathered grating set into a bronze bound fore hatch.
    let o = Vec3::new(3.68, 0.805, 0.);
    let x = Vec3::new(0.44, 0.069, 0.);
    let z = Vec3::Z * 0.45;
    plank(
        m,
        [o - x - z, o + x - z, o + x + z, o - x + z],
        Vec3::Y * 0.12,
        hex(INK),
        WOOD,
    );
    for i in 0..=9 {
        let t = i as f32 / 4.5 - 1.;
        let r = if i == 0 || i == 9 { 0.048 } else { 0.019 };
        for (a, b) in [(x, z), (z, x)] {
            if i == 5 && a == x {
                continue;
            }
            timber(
                m,
                o + a * t - b,
                o + a * t + b,
                r * 2.,
                r * 2.,
                if r > 0.03 { BRASS } else { OAK },
            );
        }
    }
}
fn detritus(m: &mut Mb) {
    let mut rng = Rng::new(70483);
    let offset = Vec3::from_slice(&berth(Reef::Moonveil, 0));
    let bottom = |x, z| {
        let q = listing().transform_point3(Vec3::new(x, -1., z)) + offset;
        let y = shoal(
            q.x,
            q.z,
            floors::profile(Reef::Moonveil, q.x, q.z, floor_height(q.x, q.z)),
        );
        Vec3::new(q.x, y, q.z)
    };
    for (i, (x, z, w, h, d)) in [
        (-5.45, 0.78, 0.97, 0.64, 0.62),
        (-5.28, 1.41, 0.62, 0.39, 0.69),
        (-5.62, -0.51, 0.66, 0.47, 0.92),
        (-4.97, -1.24, 0.67, 0.39, 0.65),
        (-3.49, 1.53, 0.65, 0.38, 0.61),
        (2.13, 1.27, 0.47, 0.32, 0.48),
        (3.87, -1.49, 0.64, 0.37, 0.58),
        (4.62, 1.09, 0.86, 0.5, 0.52),
    ]
    .into_iter()
    .enumerate()
    {
        geology::rubble(
            m,
            bottom(x, z) - Vec3::Y * 0.107,
            Vec3::new(w, h, d),
            2781 + i as u32,
            3,
        );
    }
    for i in 0..96 {
        let (x, z) = (
            rng.range(-5.83, 5.39),
            if i % 3 == 0 { -1. } else { 1. } * rng.range(0.94, 2.86),
        );
        let p = bottom(x, z);
        let a = rng.range(0.045, 0.33);
        geology::rubble(
            m,
            p - Vec3::Y * (a * 0.32),
            Vec3::new(a * 1.52, a * 0.81, a),
            15418 + i,
            2,
        );
    }
    // Broken boards slide into the silt. Their square ends are partly buried.
    for i in 0..24 {
        let x = rng.range(-1.55, 2.89);
        let z = rng.range(1.01, 3.6) * if i % 5 == 0 { -1. } else { 1. };
        let a = bottom(x, z) - offset;
        let b = bottom(x + rng.range(-1.75, 1.26), z + rng.range(0.34, 1.53)) - offset;
        let cross = Vec3::Y.cross(b - a).normalize() * rng.range(0.042, 0.116);
        let v = Vec3::Y * rng.range(0.014, 0.077);
        plank(
            m,
            [a + v - cross, b + v - cross, b + v + cross, a + v + cross],
            Vec3::Y * 0.09,
            mul3(hex(0x755446), rng.range(0.53, 1.12)),
            WOOD,
        );
    }
}
pub(super) fn build(m: &mut Mb) {
    let begin = m.verts.len();
    let mut rng = Rng::new(6174);
    hull(m, &mut rng);
    deck(m, &mut rng);
    let gallery_start = m.verts.len();
    gallery::build(m);
    flotsam::build(m);
    for (x, side, size) in [
        (-5.10, 1., 0.94),
        (-4.84, 1., 0.8),
        (-3.74, 1., 0.45),
        (-2.45, 1., 1.07),
        (-5.15, -1., 0.87),
        (-3.51, -1., 1.36),
        (-2.44, -1., 0.56),
    ] {
        growth::drape(m, x, 1., side, size, &mut rng, true);
    }
    for v in &mut m.verts[gallery_start..] {
        let [x, y, z] = v.pos;
        // Racked aft end. The damaged side has fallen inside the supports.
        let tilt = smoothstep(0.68, 2.42, y);
        let sag = (-((x + 3.18) / 0.74).powi(2)).exp() * smoothstep(-0.9, 1.3, z);
        v.pos[1] -= tilt * (0.39 * sag + 0.10 * z + 0.04 * (x + 3.));
        v.pos[0] -= 0.17 * tilt;
        v.pos[2] += 0.12 * tilt;
    }
    rig::build(m);
    prow::build(m);
    growth::build(m);
    let xf = listing();
    for v in &mut m.verts[begin..] {
        // The bow has twisted off the keel at the open hold.
        let p = Vec3::from_array(v.pos);
        let t = smoothstep(-0.06, 2.17, p.x);
        let turn = Quat::from_rotation_z(0.102 * t) * Quat::from_rotation_x(-0.49 * t);
        let axis = Vec3::new(2.2, -0.57, 0.);
        let v0 = axis + turn * (p - axis) + Vec3::new(-0.03, -0.06, -0.69) * t;
        v.pos = xf.transform_point3(v0).to_array();
        v.nrm = xf
            .transform_vector3(turn * Vec3::from_array(v.nrm))
            .normalize_or(Vec3::Y)
            .to_array();
    }
    detritus(m);
}
#[test]
fn hull_and_spars_have_valid_normals_behind_the_swim_lanes() {
    let mut m = Mb {
        verts: Vec::new(),
        idx: Vec::new(),
    };
    build(&mut m);
    let mut materials = [0; 7];
    for v in &m.verts {
        let mut p = Vec3::from_array(v.pos);
        if v.col[3] == 8. {
            p += Vec3::from_slice(&berth(Reef::Moonveil, 0));
            materials[v.sway[1] as usize] += 1;
        }
        assert!(
            p.is_finite() && p.z < -11. && p.y < crate::scene::SURFACE_Y,
            "{p:?}"
        );
        assert!(Vec3::from_array(v.nrm).is_normalized());
    }
    eprintln!(
        "Wreck {} vertices, {} triangles, counts {:?}, berth {:?}",
        m.verts.len(),
        m.idx.len() / 3,
        materials,
        berth(Reef::Moonveil, 0)
    );
    assert!(m.idx.iter().all(|&i| (i as usize) < m.verts.len()));
    assert!(materials.into_iter().all(|n| n > 100));
}
