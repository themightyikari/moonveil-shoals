//! Unconsolidated abyssal silt. Solitary pennatulaceans form islands around
//! manganese nodules, leaving the thalweg open across the centre of the fan.
use super::*;

fn plume(m: &mut Mesh, p: Vec3, scale: f32, heading: Vec3, tint: Vec3, g: &mut Rng) {
    let sway = g.range(0.09, 0.23);
    let lash = UP.cross(heading);
    let curl = g.range(-1.1, 1.1);
    let wood = vec3(0.63, 0.279, 0.38);
    let base = p - UP * 0.042;
    let mid = |v: f32| {
        base + scale * (UP * v + heading * (sway * v * v) + lash * (0.031 * (6.2 * v).sin()))
    };
    let reach = 0.053 * scale;
    let stalk = |v: f32| {
        (
            mid(v),
            scale * (0.031 - 0.022 * v + 0.023 * ramp(0.26, 0., v)),
            wood.lerp(tint, v),
            0.19 + v * 0.34,
        )
    };
    sweep(m, 8, 18, reach, stalk);
    if scale > 1.2 {
        m.block(mid(0.21), scale * 0.084);
    }
    let pairs = 9 + (5.5 * scale).min(17.) as usize;
    for j in 0..pairs {
        let t = (j as f32 + 0.5) / pairs as f32;
        for sign in [-1., 1.] {
            let v = 0.18 + 0.79 * t + sign * 0.14 / pairs as f32;
            let mass = 0.094 + 0.15 * (t * PI).sin();
            let width = scale * mass * g.range(0.89, 1.04);
            let axis = lash * (curl * t).cos() + heading * (curl * t).sin();
            let outward = axis * sign;
            let normal = UP.cross(outward);
            let bend = 0.053 * scale * (1. - 0.87 * t);
            let mut last = 0;
            let root = mid(v);
            for k in 0..=6 {
                let u = k as f32 / 6.;
                let q = root
                    + outward * (width * u * (1. - 0.32 * u))
                    + UP * (0.72 * width * u * u)
                    + heading * bend * u;
                let tangent = (outward * (1. - 0.64 * u) + UP * 1.44 * u).normalize();
                let f = normal.cross(tangent);
                let half = scale * (0.003 + 0.013 * (PI * u).sin());
                let row = m.vtx.len() as u32;
                for l in 0..=3 {
                    let h = l as f32 / 1.5 - 1.;
                    let tip = 0.46 * u + 0.12 * t + 0.21 * h.abs();
                    let color = tint.lerp(vec3(0.854, 0.986, 1.13), tip);
                    let n = (normal + f * h).normalize();
                    let b = q + f * (h * half) + normal * ((1. - h * h) * half * 0.54);
                    let flex = reach * v * v * (1. + u * 0.39);
                    vertex(
                        m,
                        b,
                        n,
                        color * (0.77 + 0.23 * h.abs()),
                        0.17 + tip * 0.71,
                        flex,
                    );
                }
                if k > 0 {
                    for l in 0..3 {
                        m.quad(last + l, last + l + 1, row + l + 1, row + l)
                    }
                }
                last = row;
            }
        }
    }
}
fn sponge(m: &mut Mesh, p: Vec3, h: f32, g: &mut Rng) {
    let lean = radial(TAU * g.f32()) * h * 0.29;
    let waist = g.range(0.073, 0.116) * h;
    let rim = vec3(0.52, 1.06, 0.99);
    let foot = vec3(0.243, 0.458, 0.49);
    let profile = [
        (-0.073, 0.59, 0.08),
        (0.28, 0.82, 0.16),
        (0.43, 1., 0.24),
        (0.97, 1.44, 0.42),
        (1., 1.41, 0.72),
        (1., 1.16, 0.61),
        (0.84, 0.95, 0.18),
        (0.12, 0.05, 0.02),
    ];
    let mut last = 0;
    for (j, (t, r, a)) in profile.into_iter().enumerate() {
        let row = m.vtx.len() as u32;
        for k in 0..15 {
            let q = TAU * k as f32 / 15.;
            let d = radial(q);
            let n = if j < 5 { d } else { -d };
            let groove = 0.97 + 0.076 * (q * 5.).cos();
            let point = p + UP * (t * h) + lean * t * t + d * waist * r * groove;
            vertex(m, point, n, foot.lerp(rim, a) * groove, a, 0.);
            if j > 0 {
                let v = (k + 1) % 15;
                m.quad(last + k, row + k, row + v, last + v);
            }
        }
        last = row;
    }
}
pub(super) fn place(m: &mut Mesh, f: &Field, i: i32, j: i32) {
    let left = f.side();
    let axis = f.along;
    let blue = vec3(0.072, 0.817, 1.056);
    let lilac = vec3(0.827, 0.139, 0.937);
    let coral = vec3(1.043, 0.184, 0.393);
    for k in 0..48 {
        let mut g = Rng::new(world::mix(f.key ^ 0xabae90 ^ k));
        let az = g.f32() * TAU;
        let sign = if k % 2 == 0 { 1. } else { -1. };
        let slope = k < 14;
        let p = if slope {
            f.fall + axis * g.range(-7.6, 9.2) + left * sign * g.range(2.9, 5.2)
        } else {
            let mut p = f.plain + radial(az) * g.range(5.6, 18.3);
            if (p - f.plain).dot(left).abs() < 4.2 {
                p += left * sign * 2.1;
                if (p - f.plain).dot(left).abs() < 4.2 {
                    continue;
                }
            }
            p
        };
        let height = if slope {
            g.range(0.65, 1.51)
        } else if k % 8 == 0 {
            g.range(3.1, 5.2)
        } else {
            g.range(0.93, 2.36)
        };
        let shade = if k % 5 == 0 {
            coral
        } else {
            lilac.lerp(blue, g.f32())
        };
        let count = if slope { 3 } else { 3 + g.below(5) };
        for jolt in 0..count {
            let offset =
                radial(az + 2.4 * jolt as f32) * g.range(0.56, 1.19) * (jolt as f32).sqrt();
            let q = p + offset;
            let size = if jolt == 0 {
                height
            } else {
                height * g.range(0.14, 0.46)
            };
            let mut rng = Rng::new(g.next_u64());
            if !owned(q, i, j) {
                continue;
            }
            let local = if slope { f.fall } else { f.plain };
            let width = (q - local).dot(left).abs();
            if !slope && width < 2.7 + 0.26 * size {
                continue;
            }
            if slope && width < 2.76 {
                continue;
            }
            let mark = anchored(q);
            let dir = (axis + left * rng.sym() * 0.91).normalize();
            if jolt == 0 || rng.chance(0.45) {
                plume(m, mark, size, dir, shade, &mut rng);
            } else {
                for k in 0..4 {
                    let q = anchored(q + radial(2.4 * k as f32) * size * (0.13 * k as f32));
                    let h = size * rng.range(0.62, 1.03);
                    sponge(m, q, h, &mut rng);
                }
            }
        }
    }
    for k in 0..67 {
        let mut g = Rng::new(world::mix(f.key ^ 0x648f89 ^ k));
        let q = f.plain + radial(TAU * g.f32()) * g.range(1.2, 20.);
        if !owned(q, i, j) {
            continue;
        }
        let count = g.below(6) + 2;
        for l in 0..count {
            let r = g.range(0.078, 0.36);
            let p = anchored(q + radial(2.4 * l as f32) * 0.21 * l as f32);
            let stain = vec3(0.091, 0.108, 0.147).lerp(vec3(0.389, 0.315, 0.51), g.f32());
            ellipsoid(
                m,
                p,
                axis,
                vec3(r, 0.73 * r, 0.87 * r),
                stain,
                0.27,
                -1.,
                10,
            );
        }
    }
}
