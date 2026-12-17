//! World-space pickups. The tied stipes and nacre fan have distinct silhouettes
//! even viewed from above, including a short burst of floating fibres or shell.
use super::*;
use std::f32::consts::{PI, TAU};

const PAINT: f32 = 20.25;
const SHINE: f32 = 8.;
fn color(rgb: u32) -> Vec3 {
    vec3(
        (rgb >> 16) as f32,
        ((rgb >> 8) & 255) as f32,
        (rgb & 255) as f32,
    ) / 255.
}

fn oval(m: &mut Mesh, p: Vec3, rot: Mat3, r: Vec3, ink: Vec3, n: usize, mat: f32) {
    let rows = (n / 2).max(3);
    for i in 0..=rows {
        let a = PI * (i as f32 / rows as f32 - 0.5);
        let (height, width) = a.sin_cos();
        for j in 0..=n {
            let (z, x) = (TAU * j as f32 / n as f32).sin_cos();
            let v = vec3(width * x, height, width * z);
            let k = m.v(
                p + rot * (r * v),
                rot * (v / r).normalize(),
                ink * (0.82 + 0.18 * height),
                mat,
                0.95,
            );
            if i > 0 && j > 0 {
                let stride = n as u32 + 1;
                if i > 1 {
                    m.tri(k - stride - 1, k, k - stride);
                }
                if i < rows {
                    m.tri(k - stride - 1, k - 1, k);
                }
            }
        }
    }
}
fn bead(m: &mut Mesh, a: Vec3, b: Vec3, r: f32, ink: Vec3, mat: f32) {
    let axis = (b - a).normalize_or_zero();
    if axis == Vec3::ZERO {
        return;
    }
    let x = axis.any_orthonormal_vector();
    let frame = Mat3::from_cols(x, axis, x.cross(axis));
    oval(
        m,
        a.lerp(b, 0.5),
        frame,
        vec3(r, 0.54 * a.distance(b), r),
        ink,
        6,
        mat,
    );
}
pub(super) fn gleam(m: &mut Mesh, c: Camera, p: Vec3, id: u64, r: f32) {
    let phase = c.t * 3.9 + (id % 293) as f32;
    let halo = (0.5 + 0.5 * phase.sin()).powi(3);
    let size = r * (0.59 + 0.62 * halo);
    let a = -c.dir();
    let side = vec3(c.yaw.cos(), 0., c.yaw.sin());
    let up = a.cross(side);
    let base = m.v(p, a, color(0xfff7b3), SHINE, 1.);
    for j in 0..=8 {
        let (y, x) = (j as f32 * PI / 4. + 0.23 * phase.sin()).sin_cos();
        let d = side * x * 0.81 + up * y;
        let v = m.v(
            p + d * size * (if j % 2 == 0 { 1. } else { 0.21 }),
            a,
            color(0xffd87b) * (0.53 + halo * 0.47),
            SHINE,
            0.94,
        );
        if j > 0 {
            m.tri(base, v - 1, v)
        }
    }
}
fn bundle(m: &mut Mesh, p: Vec3, rot: Mat3, time: f32) {
    // Folded blades with a raised midrib, paired sections of pale cord
    // and bulbs. Use actual vertices for the ridges at arm's length.
    for i in 0..7 {
        let phase = i as f32 * 2.4;
        let len = 0.45 + 0.14 * (phase * 4.).sin().abs();
        let blade = rot * Mat3::from_rotation_x(phase);
        let green = color([0x42733c, 0x93992c, 0x539940, 0x75ae48][i % 4]);
        for j in 0..=12 {
            let f = j as f32 / 12.;
            let t = f * 2. - 1.;
            let flutter = (0.33 * time + phase + t * 5.5).sin();
            let q = p + blade
                * vec3(
                    0.5 * len * t,
                    0.046 + 0.066 * t * t + 0.015 * flutter,
                    0.024 * flutter * t,
                );
            for k in 0..=4 {
                let u = k as f32 * 0.5 - 1.;
                let edge = u.abs();
                let y = 0.009 * (1. - edge) + edge * 0.007 * (phase + time * 1.3 + t * 11.).cos();
                let z = u * 0.063 * (1. - 0.77 * t.powi(6));
                let n = blade * vec3(-0.4 * t, 1., u * 0.57).normalize();
                let tint = green.lerp(color(0xd6da65), 0.35 * (1. - edge) + 0.26 * t * t);
                let v = m.v(q + blade * vec3(0., y, z), n, tint, PAINT, 0.97);
                if j > 0 && k > 0 {
                    m.quad(v - 6, v - 5, v, v - 1)
                }
            }
        }
        let at = p + blade * vec3(-0.134, 0.072, 0.);
        oval(
            m,
            at,
            blade,
            vec3(0.044, 0.021, 0.022),
            color(0xe7ad36),
            8,
            PAINT,
        );
    }
    for off in [-0.066, 0.066] {
        let mut prev = None;
        for k in 0..=16 {
            let (y, z) = (k as f32 * PI / 8.).sin_cos();
            let q = p + rot * vec3(off + z * 0.012, y * 0.108, z * 0.108);
            if let Some(a) = prev {
                bead(m, a, q, 0.011, color(0xe2c17b) * 1.32, PAINT)
            }
            prev = Some(q);
        }
    }
}
fn catch(m: &mut Mesh, p: Vec3, rot: Mat3) {
    // Fan shell bowl carrying two portions with rose-coloured skin.
    let rim = color(0xffb452) * 1.48;
    let glaze = color(0xffefcd) * 1.38;
    let rose = color(0xdc533e) * 1.74;
    // Lift the back valve so the silhouette reads above or in profile.
    // Tapered ribs are picked out in coral and pearl on both sides.
    let hinge = p + rot * vec3(0., -0.052, -0.147);
    // Duplicate the lip seam so no triangle interpolates material tags.
    for j in 0..=10 {
        let t = if j >= 8 { j - 1 } else { j } as f32 / 9.;
        for i in 0..=64 {
            let a = i as f32 / 32. - 1.;
            let phase = PI * 8. * a;
            let crest = phase.cos();
            let (x, y) = (a * 1.09).sin_cos();
            let r = (0.038 + t * 0.282) * (1. + crest * 0.024) * (1. - 0.21 * a * a);
            let z = t * (0.07 - 0.112 * (1. - a * a) + 0.013 * crest);
            let q = hinge + rot * vec3(r * x, r * y, z);
            let n = rot * vec3(-0.41 * a + 0.42 * phase.sin(), 0.126, 1.).normalize();
            let pigment = rose.lerp(glaze, 0.42 + crest * 0.29).lerp(rim, t * 0.18);
            let v = if j >= 8 {
                m.v(q, n, pigment * 0.17, SHINE, 1.)
            } else {
                m.v(q, n, pigment, PAINT, 1.)
            };
            if i > 0 && j > 0 && j != 8 {
                m.quad(v - 66, v - 65, v, v - 1);
            }
        }
    }
    for j in 0..=7 {
        let f = j as f32 / 7.;
        for i in 0..=44 {
            let a = i as f32 / 44. * 2. - 1.;
            let rib = (a * PI * 11.).cos();
            let (x, z) = (a * 1.1).sin_cos();
            let r = (0.044 + 0.291 * f) * (1. - a * a * 0.17) * (1. + 0.031 * rib);
            let y = -0.07 + 0.08 * f * f + 0.011 * f * rib + a * a * 0.056;
            let q = p + rot * vec3(x * r, y, z * r - 0.148);
            let n = rot * vec3(-a * 0.4, 1., -0.63 * f).normalize();
            let tint = rose.lerp(glaze, 0.6 + 0.23 * rib).lerp(rim, 0.28 * a.abs());
            let v = m.v(q, n, tint, PAINT, 1.);
            if i > 0 && j > 0 {
                m.quad(v - 46, v - 1, v, v - 45);
            }
        }
    }
    for s in [-1., 1.] {
        let frame = rot * Mat3::from_rotation_y(s * 0.42);
        let q = p + rot * vec3(s * 0.075, 0.031, -0.02);
        oval(m, q, frame, vec3(0.067, 0.063, 0.128), rose, 12, PAINT);
        oval(
            m,
            q + Y * 0.025,
            frame,
            vec3(0.062, 0.051, 0.111),
            glaze,
            12,
            PAINT,
        );
        for x in [-1., 1.] {
            let a = q + frame * vec3(0.026 * x, 0.024, 0.064);
            bead(
                m,
                a,
                a + frame * vec3(x * 0.011, 0.037, 0.104),
                0.022,
                rim * 0.18,
                SHINE,
            );
        }
    }
}
pub(super) fn chips(m: &mut Mesh, p: Vec3, t: f32, kelp: bool) {
    let k = 1. - t.clamp(0., 1.);
    if k <= 0.012 {
        return;
    }
    for j in 0..12 {
        let a = j as f32 * 2.399;
        let rise = 0.64 + 0.34 * (4.62 * a).sin();
        let dir = vec3(0.56 * a.sin(), rise, 0.56 * a.cos());
        let q = p + dir * (1. - k * k) * 0.58 - Y * (0.26 * t * t);
        let frame = Mat3::from_rotation_y(a + t * 2.) * Mat3::from_rotation_x(t * 6. + a);
        let chip = if kelp {
            color(0xb8e361)
        } else {
            color(0xff9868)
        };
        oval(m, q, frame, vec3(0.031, 0.011, 0.056) * k, chip, 5, PAINT);
        if j % 3 == 0 {
            oval(
                m,
                q + Y * 0.053,
                frame,
                Vec3::splat(k * 0.018),
                color(0x91d9e5) * 0.63,
                5,
                SHINE,
            );
        }
    }
}
// The arcs narrow toward the committed bearing. Carry the same axis into
// the bubble trail so a sidestep reads as a clean miss on a sloping reef.
pub(super) fn warning(m: &mut Mesh, p: Vec3, side: Vec3, up: Vec3, r: f32, t: f32, eye: Vec3) {
    let t = t.clamp(0., 1.);
    let strength = (t * 6.).min(1.);
    if strength < 0.01 {
        return;
    }
    // A tangent ribbon collapses to a hairline when a diver swims level
    // with the pincers. Carry each moving tip in the diver's view plane.
    let forward = side.cross(up);
    let to_eye = (eye - p).try_normalize().unwrap_or(forward);
    let right = up.cross(to_eye).try_normalize().unwrap_or(side);
    let high = to_eye.cross(right).try_normalize().unwrap_or(up);
    let lead = forward.dot(right).clamp(-0.5, 0.5);
    // Cap angular size when closing in. Keep both tips inside the
    // diver's view even at the closest lock-on distance.
    let r = r.min(eye.distance(p) * 0.31);
    let center = p + up * (r * 0.25) + to_eye * (r * 0.20);
    let coral = color(0xff871b).lerp(color(0xff4510), t * t);
    for sign in [-1., 1.] {
        for i in 0..=24 {
            let u = i as f32 / 24.;
            let a = 0.10 + u * 1.18 + t * 0.35;
            let (x, y) = a.sin_cos();
            let d = right * sign * x + high * y;
            let radius = r * (1.12 - 0.24 * t + 0.11 * u);
            let arc = (u * PI).sin().max(0.);
            let w = r * (0.008 + 0.083 * arc) * strength;
            let q = center + d * radius + right * (lead * r * t * 0.42);
            let shade = coral.lerp(color(0xffefb4), (1. - u).powi(3)) * strength;
            let j = m.v(q - d * w * 0.42, to_eye, shade * 0.24, SHINE, 1.);
            m.v(q, to_eye, shade * 1.6, SHINE, 1.);
            m.v(q + d * w * 0.66, to_eye, shade * 0.38, SHINE, 1.);
            if i > 0 {
                for k in [j, j + 1] {
                    m.quad(k - 3, k - 2, k + 1, k);
                    m.quad(k, k + 1, k - 2, k - 3);
                }
            }
        }
    }
}
pub(super) fn wake(m: &mut Mesh, p: Vec3, side: Vec3, up: Vec3, size: f32, t: f32) {
    let age = t.clamp(0., 1.);
    let push = 1. - (1. - age).powi(4);
    let f = side.cross(up);
    for j in 0..20 {
        let a = j as f32 * 2.399963;
        let (x, z) = a.sin_cos();
        let k = (1. - age * (1.02 + 0.21 * z.abs())).max(0.);
        if k < 0.04 {
            continue;
        }
        let lateral = side * (0.31 * x.signum() + x * push * 0.47);
        if j % 3 == 0 {
            let glint = p
                + size * (lateral + up * (0.45 + 0.19 * z) + f * (1. + 0.41 * push))
                + Y * (age * (0.52 + x * 0.18));
            oval(
                m,
                glint,
                Mat3::IDENTITY,
                Vec3::splat((0.022 + z * 0.004) * k),
                color(0xc8f6f1) * 0.72,
                5,
                SHINE,
            );
        } else {
            let silt = p + size
                * (lateral
                    + up * (0.09 + 0.42 * (age * PI).sin())
                    + f * (0.35 + push * (0.6 + z * 0.56)));
            let frame = Mat3::from_rotation_y(a) * Mat3::from_rotation_z(a + 5. * age);
            oval(
                m,
                silt,
                frame,
                vec3(0.013, 0.008, 0.029) * k,
                color(0xdeb985) * (0.69 + 0.27 * z),
                5,
                PAINT,
            );
        }
    }
}
pub(super) fn parcel(m: &mut Mesh, c: Camera, d: Drop, id: u64) {
    let phase = c.t + (id as u16 % 137) as f32;
    let float = 0.036 * (phase * 2.74).sin() + 0.16 * (d.age * 7.23).min(PI).sin();
    let p = d.p + Y * float;
    let rot =
        Mat3::from_rotation_y(phase * 0.81) * Mat3::from_rotation_z(0.18 * (phase * 2.1).cos());
    if d.age < 0.52 {
        chips(m, d.p, d.age / 0.52, d.kelp > 0);
    }
    if d.kelp > 0 {
        bundle(m, p, rot, phase)
    } else {
        catch(m, p, rot)
    }
    gleam(
        m,
        c,
        p + Y * if d.kelp > 0 { 0.30 } else { 0.375 },
        id,
        0.078,
    );
}
