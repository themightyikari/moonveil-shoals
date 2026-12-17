//! Cast ribs, hand-bound cord and seal bearings. Upload the heavy pieces
//! once with the pier. Only the crab, current and valves are live geometry.
use super::*;
use campart::Art;
use std::f32::consts::TAU;
const OXIDE: Vec3 = vec3(0.054, 0.22, 0.215);
const GLASS: Vec3 = vec3(0.13, 0.56, 0.42);
const BRASS: Vec3 = vec3(0.71, 0.40, 0.125);
const LAMP: Vec3 = vec3(1., 0.59, 0.145);
const PEARL: Vec3 = vec3(0.25, 0.95, 0.88);
const CORD: Vec3 = vec3(0.68, 0.47, 0.245);
const WOOD: Vec3 = vec3(0.32, 0.16, 0.074);
const METAL: f32 = 106.;
const LIT: f32 = 110.;
const Y: Vec3 = Vec3::Y;
const X: Vec3 = Vec3::X;
const Z: Vec3 = Vec3::Z;

fn spoke(t: f32, vertical: bool) -> Vec3 {
    X * t.cos() + if vertical { Y } else { Z } * t.sin()
}
fn arc(
    a: &mut Art,
    p: Vec3,
    vertical: bool,
    start: f32,
    end: f32,
    r: f32,
    w: f32,
    col: Vec3,
    mat: f32,
) {
    let count = ((end - start).abs() * r * 10.).ceil().clamp(3., 80.) as u32;
    let q = |i| p + spoke(start + (end - start) * i as f32 / count as f32, vertical) * r;
    for i in 0..count {
        a.rod(q(i), q(i + 1), w, col, mat)
    }
}
fn trim(a: &mut Art, p: Vec3, vertical: bool, r: f32, scale: f32) {
    for (l, h) in [(0.12, 1.47), (1.63, 3.64), (3.8, 6.17)] {
        arc(a, p, vertical, l, h, r, 0.062 * scale, BRASS, METAL);
        arc(
            a,
            p,
            vertical,
            l + 0.02,
            h - 0.02,
            r - 0.067 * scale,
            0.018 * scale,
            LAMP,
            LIT,
        );
        for t in [l, h] {
            a.bead(
                p + spoke(t, vertical) * r,
                if vertical { Z } else { Y },
                0.078 * scale,
                0.067 * scale,
                OXIDE,
                METAL,
            );
        }
    }
}
fn cradle(a: &mut Art) {
    for (d, r) in [(-0.88, 0.74), (0.1, 0.99), (1.11, 1.07)] {
        let p = START + Z * d;
        a.hoop(p, Z, r, 0.096, OXIDE, METAL);
        a.hoop(p - Z * 0.09, Z, r, 0.024, BRASS, METAL);
    }
    let p = START + Z * 1.11;
    trim(a, p - Z * 0.11, true, 1.018, 1.);
    for n in 0..14 {
        let dir = spoke(n as f32 * TAU / 14., true);
        let q = START + dir * 0.78 - Z * 0.98;
        a.rod(q, p + dir * 1.11, 0.066, GLASS, METAL);
        a.rod(q - dir * 0.07, p + dir * 1.04, 0.014, PEARL, LIT);
    }
    for x in [-0.67, 0.67] {
        let q = START + X * x;
        a.rod(
            q - Y * 1.98 - Z * 0.52,
            q - Y * 0.48 - Z * 0.21,
            0.18,
            OXIDE,
            METAL,
        );
        a.rod(
            q - Y * 1.99 + Z * 0.71,
            q - Y * 0.62 + Z * 0.89,
            0.20,
            OXIDE,
            METAL,
        );
        a.rod(
            q - Y * 0.66 - Z * 0.81,
            q - Y * 0.66 + Z * 1.38,
            0.126,
            BRASS,
            METAL,
        );
    }
    a.lathe(
        START - Z * 0.91,
        Z,
        &[(-0.48, 0.1), (-0.23, 0.6), (0., 0.78)],
        32,
        OXIDE,
        METAL,
        true,
    );
    // Exposed limestone ribs repeat the seal profile near the lower exit.
    for (i, z) in [-12.47, -7.42, -5.99].into_iter().enumerate() {
        let p = at(0., -4.25, z);
        for side in [-1., 1.] {
            let x = side * 1.88;
            let q = p + vec3(x, -1.31, 0.);
            a.rod(q, q + Y * 2.71, 0.147, OXIDE, METAL);
            for h in [0.63, 2.44, 2.62] {
                a.hoop(q + Y * h, Y, 0.175, 0.031, BRASS, METAL)
            }
        }
        arc(
            a,
            p + Y * 1.27,
            true,
            0.,
            3.14159,
            1.88,
            0.121,
            OXIDE,
            METAL,
        );
        arc(a, p + Y * 1.27, true, 0.2, 2.94, 1.75, 0.018, PEARL, LIT);
        if i == 0 {
            trim(a, p + Y * 1.27, true, 1.86, 0.84)
        }
    }
}
fn frond(a: &mut Art, p: Vec3, t: f32, h: f32, col: Vec3) {
    let side = spoke(t, false);
    let mut prev = [p - X * 0.021, p + X * 0.021];
    for i in 1..=9 {
        let u = i as f32 / 9.;
        let q =
            p + Y * (h * u) + side * (u * u * 0.33) + side.cross(Y) * (0.105 * (u * 8. + t).sin());
        let w = side * (0.011 + 0.109 * (u * 3.14).sin());
        let pair = [q - w, q + w];
        a.sheet(
            [prev[0], prev[1], pair[1], pair[0]],
            col * (0.55 + 0.45 * u),
            105.,
        );
        prev = pair;
    }
}
fn room(a: &mut Art) {
    let p = RING;
    a.lathe(
        p,
        Y,
        &[(-0.7, 2.55), (-0.20, 2.62), (-0.03, 2.33), (0., 2.18)],
        56,
        vec3(0.07, 0.19, 0.20),
        METAL,
        true,
    );
    trim(a, p + Y * 0.075, false, 2.13, 1.65);
    for j in 0..21 {
        let t = (j as f32 + 0.5) * TAU / 21.;
        let dir = spoke(t, false);
        let q = p + dir * 2.46;
        if !(3..=7).contains(&j) && !(13..=17).contains(&j) {
            let height = if j % 5 == 0 {
                2.14
            } else {
                0.31 + 0.61 * (1. + (j as f32 * 37.).sin())
            };
            a.lathe(
                q,
                Y,
                &[(-0.46, 0.37), (0.05, 0.35), (0.18, 0.28), (height, 0.21)],
                8,
                OXIDE,
                METAL,
                true,
            );
            a.hoop(q + Y * (height - 0.06), Y, 0.22, 0.038, BRASS, METAL);
            a.rod(
                q - dir * 0.29,
                q - dir * 0.22 + Y * height,
                0.029,
                PEARL,
                LIT,
            );
        }
        if (6..=10).contains(&j) {
            for n in 0..7 {
                let k = n as f32;
                let b = q + spoke(4. * k, false) * 0.28;
                let tip = b + Y * (0.47 + 0.23 * (k * 33.).cos()) - dir * 0.24;
                let rose = vec3(0.94, 0.24, 0.146);
                a.rod(b - Y * 0.3, tip, 0.068, rose, 105.);
                for l in 0..3 {
                    let e = tip + spoke(k + l as f32 * 2.1, false) * 0.125 + Y * 0.17;
                    a.rod(tip - Y * 0.08, e, 0.034, rose, 105.);
                    a.bead(e, Y, 0.049, 0.042, LAMP, LIT);
                }
            }
        }
        for l in 0..3 {
            let f = t * 37. + l as f32 * 2.2;
            frond(
                a,
                q + dir * 0.23 - Y * 0.32,
                f,
                0.55 + 0.42 * f.cos(),
                vec3(0.5, 0.62, 0.14),
            );
        }
    }
    for r in [0.46, 1.16, 1.92] {
        a.hoop(p + Y * 0.064, Y, r, 0.026, BRASS, METAL)
    }
    a.lathe(
        p,
        Y,
        &[(0., 0.50), (0.1, 0.44), (0.2, 0.31), (0.23, 0.23)],
        24,
        BRASS,
        METAL,
        true,
    );
    for s in [-1., 1.] {
        a.rod(
            p + Y * 0.03 + X * s * 0.27,
            p + Y * 0.03 + X * s * 2.18,
            0.036,
            PEARL,
            LIT,
        );
    }
}
// M23, Kay Lousberg, KayKit RPG Tools Bits 1.0 (CC0). Single primitive,
// tightly packed XYZ, UV, normals and u16 triangles. Keep the existing
// cord material so the bundle catches the same sun as the lashings.
fn bundle(m: &mut Mesh, center: Vec3, scale: f32, angle: f32) {
    let data: &[u8; 30784] = include_bytes!("../../../assets/islands/rope_bundle_A.bin");
    let axes = glam::Mat3::from_rotation_y(angle);
    let xyz = |off: usize| {
        let n = |j: usize| f32::from_le_bytes(data[j..j + 4].try_into().unwrap());
        vec3(n(off), n(off + 4), n(off + 8))
    };
    let base = m.vtx.len() as u32;
    for i in 0..728 {
        let q = xyz(i * 12);
        let n = xyz(14560 + i * 12);
        m.v(
            center + axes * q * scale,
            axes * n,
            CORD * (0.88 + q.y),
            4.25,
            0.91,
        );
        m.motion([35., 64. + q.x, q.y, q.z]);
    }
    for bytes in data[23296..].chunks_exact(2) {
        m.idx
            .push(base + u16::from_le_bytes([bytes[0], bytes[1]]) as u32);
    }
}
fn pier(a: &mut Art) {
    bundle(a.m, BAY + vec3(-3.76, 0.12, 0.87), 0.91, 0.39);
    bundle(a.m, BAY + vec3(6.6, 0.105, -4.06), 0.8, -0.21);
    for x in [-4.59, -1.68, 1.68, 4.7, 7.64] {
        for z in [-4.55, -1.71, 1.29] {
            let q = BAY + vec3(x, 0., z);
            let floor = terrain::floor(q.x, q.z);
            let tip = q + Y * (if z == 1.29 || z == -4.55 { 0.39 } else { -0.18 });
            a.rod(q.with_y(floor - 0.5), tip, 0.101, WOOD, 34.);
            for i in 0..4 {
                a.hoop(
                    tip - Y * (0.064 + i as f32 * 0.029),
                    Y,
                    0.106,
                    0.019,
                    CORD,
                    35.,
                )
            }
        }
    }
    let q = BAY + vec3(-1.74, 0.19, 1.);
    a.rod(q, q - Y * 4.91, 0.021, CORD, 35.);
    for i in 0..7 {
        a.bead(
            q - Y * (0.58 + i as f32 * 0.60),
            Y,
            0.072,
            0.055,
            BRASS,
            METAL,
        )
    }
    trim(a, BAY + vec3(-2.84, 0.037, 0.19), false, 0.66, 0.33);
    // A bamboo rail with webbing along the outside edge, clear of the hatch.
    for i in 0..4 {
        let u = [-4.59, -1.68, 1.68, 4.7, 7.64][i];
        let v = [-4.59, -1.68, 1.68, 4.7, 7.64][i + 1];
        let p = |t: f32| BAY + vec3(u + (v - u) * t, 0.31 - 0.2 * (t * 3.14).sin(), -4.55);
        for j in 0..12 {
            let (a0, b0) = (p(j as f32 / 12.), p((j + 1) as f32 / 12.));
            a.rod(a0, b0, 0.023, CORD, 35.);
            if j % 3 == 0 {
                a.bead(a0, Y, 0.11, 0.054, BRASS, METAL)
            }
        }
    }
    let q = LOCKER + vec3(-1.74, 1.22, 1.06);
    a.lathe(
        q,
        X,
        &[(-0.04, 0.235), (0., 0.27), (0.16, 0.26)],
        24,
        OXIDE,
        METAL,
        true,
    );
    let offset = a.m.vtx.len();
    trim(a, q - Z * 0.067, true, 0.17, 0.22);
    for v in &mut a.m.vtx[offset..] {
        let d = Vec3::from(v.p) - q;
        v.p = (q + vec3(d.z, d.y, -d.x)).to_array();
        v.n = [v.n[2], v.n[1], -v.n[0]];
    }
}

pub(in crate::island) fn scenery(m: &mut Mesh, level: u64) {
    if level >= 2 {
        return;
    }
    let mut a = Art {
        m,
        fine: level == 0,
    };
    pier(&mut a);
    cradle(&mut a);
    room(&mut a);
    for i in 0..42 {
        let k = i as f32;
        let x = if i % 2 == 0 { 1.72 } else { -1.79 };
        let z = -14.9 + 0.32 * k;
        let q = at(x + 0.19 * (k * 7.97).sin(), 0., z);
        let p = q.with_y(terrain::floor(q.x, q.z) - 0.15);
        if p.y > -1.71 {
            continue;
        }
        for j in 0..3 {
            let angle = k + j as f32 * 2.21;
            frond(
                &mut a,
                p,
                angle,
                1.29 + 0.44 * (angle * 7.).sin(),
                if i % 6 == 0 {
                    vec3(0.87, 0.31, 0.18)
                } else {
                    vec3(0.49, 0.63, 0.12)
                },
            );
        }
    }
}

mod live;
pub(in crate::island) use live::draw;
