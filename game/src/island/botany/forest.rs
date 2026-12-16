//! Holdfast beds, sunlit channels and kelp carried out flat by the swell.
use super::*;
use crate::util::{smoothstep as ramp, vnoise2};

#[derive(Default, Clone, Copy)]
pub(super) struct Stand {
    pub sun: f32,
    pub roots: f32,
    pub crown: f32,
    pub flow: f32,
    pub bank: f32,
}

pub(super) const CURRENT: u64 = 0x63757272656e7473;

// Interpolate a low-frequency footprint on the existing seafloor vertices.
// Compute it after terrain construction, when the habitat and approaches
// can be queried safely. No extra mesh, atlas or per-frame CPU work.
pub(in crate::island) fn seabed_light(mesh: &mut Mesh) {
    use super::super::{discoveries, habitat};
    let spec = world::active();
    if spec.generator < 5 || mesh.vtx.is_empty() {
        return;
    }
    let salt = world::mix(spec.seed ^ CURRENT) as u32;
    let mut low = Vec3::splat(f32::MAX);
    let mut high = Vec3::splat(f32::MIN);
    for v in &mesh.vtx {
        let p = Vec3::from(v.p) * 0.5;
        low = low.min(p);
        high = high.max(p);
    }
    let low = low.floor();
    let size = high.floor() - low;
    let pitch = size.x as usize + 2;
    let mut grid = vec![f32::NAN; pitch * (size.z as usize + 2)];
    let mut at = |x: usize, z: usize| {
        let val = &mut grid[z * pitch + x];
        if val.is_nan() {
            let p = vec3(2. * (x as f32 + low.x), 0., 2. * (z as f32 + low.z));
            let kelp = ramp(0.19, 0.68, habitat::column(p.x, p.z).weights[2]);
            *val = if kelp > 0. {
                let bed = stand(salt, p, discoveries::forest_path(p));
                kelp * (bed.sun - bed.crown - 0.22 * bed.roots - 0.42 * thicket(spec.seed, p, bed))
            } else {
                0.
            };
        }
        *val
    };
    for v in &mut mesh.vtx {
        let p = Vec3::from(v.p);
        if p.y >= -0.8 || p.y < -43. {
            continue;
        }
        let uv = p * 0.5 - low;
        let x = uv.x as usize;
        let z = uv.z as usize;
        let a = at(x, z) * (1. - uv.x.fract()) + at(x + 1, z) * uv.x.fract();
        let b = at(x, z + 1) * (1. - uv.x.fract()) + at(x + 1, z + 1) * uv.x.fract();
        let weight = ramp(0.8, 2.6, -p.y) * ramp(43., 25., -p.y);
        v.motion[3] = weight * (a + (b - a) * uv.z.fract());
    }
}

// Work in horizontal world space. Distant silhouettes, low algae and the
// understory must agree across tile borders and on both sides of a ledge.
// A cross-cutting stream opens gaps in the long banks of mature stipes.
pub(super) fn stand(salt: u32, p: Vec3, path: f32) -> Stand {
    let noise = |x, z, id| vnoise2(x, z, salt ^ id);
    let heading = -1.12 + (salt >> 24) as f32 * (1.39 / 255.);
    let flow = ray(heading);
    let u = p.dot(flow);
    let v = p.dot(flow.cross(Y));
    let u = u + 14. * (noise(u / 39., v / 22., 0x70f) - 0.5);
    let curl = noise(u / 29., v / 17., 0x321) - 0.5;
    let v = v + 13. * curl;
    let ridge = noise(u / 24., v / 12., 0xab9);
    let bend = noise(u / 12., v / 25., 0x158);
    let channel = 1. - ramp(0.035, 0.13, (bend - 0.53).abs());
    let scoured = 1. - ramp(0.24, 0.45, ridge);
    // The approach to a bell or wreck has a broad light-filled centre
    // and broken, asymmetric banks with occasional lateral exits.
    let margin = ramp(3.8, 5.8, path);
    let bank = margin * ramp(14., 9.6, path) * (0.69 + 0.31 * ramp(0.14, 0.43, ridge));
    let sun = (1. - margin).max(scoured.max(channel) * (1. - 0.94 * bank));
    let crown =
        ramp(0.45, 0.69, ridge + 0.14 * (bend - 0.5)).max(bank * (0.85 + 0.15 * bend)) * (1. - sun);
    let roots = (1. - crown) * (1. - sun);
    Stand {
        sun,
        roots,
        crown,
        bank,
        flow: heading + 0.67 * curl,
    }
}

pub(super) fn thicket(seed: u64, p: Vec3, s: Stand) -> f32 {
    let salt = world::mix(seed ^ CURRENT ^ 0x3285a2) as u32;
    let g = vnoise2(p.x * 0.037, p.z * 0.052, salt);
    let eddy = vnoise2(p.x * 0.113, p.z * 0.151, salt ^ 0x3251);
    ramp(0.34, 0.64, 0.78 * g + 0.22 * eddy)
        * ramp(0.31, 0.78, s.crown + 0.32 * s.bank)
        * (1. - s.sun)
}
// Low, twisting haptera fork back into the stone. The grip grows along
// the ledge on a steep slope so the toes stay inside the tangent shear
// that water::anchor applies to the base of every strand.
pub(super) fn holdfast(
    m: &mut Mesh,
    p: Vec3,
    slope: Vec3,
    r: f32,
    h: f32,
    a: f32,
    stand: Stand,
    fine: bool,
) {
    let mat = stand.roots;
    if mat < 0.13 || h < 1.02 {
        return;
    }
    let width = r * (0.61 + 0.54 * mat);
    let height = (0.44 * width).min(0.31 * h);
    let toe = (0.18 * width).min(0.05 * h);
    let bark = rgb(0x512d1a);
    let ochre = rgb(0xc77b38);
    let grape = rgb(0x7a1c37);
    let ember = rgb(0xf2754b);
    let arms = 5 + (5. * mat) as usize;
    m.soft_block(p + Y * height * 0.47, width * 0.75);
    for i in 0..arms {
        let phase = a + GOLD * i as f32;
        let dir = ray(phase + 0.32 * (phase * 3.4).sin());
        let side = dir.cross(Y);
        let pitch = slope.dot(dir).abs() + 0.18 * slope.length();
        let length = (width * (0.81 + 0.18 * (4.93 * phase).cos())).min(0.14 * h / pitch.max(0.05));
        let high = height * (0.63 + 0.31 * (phase * 2.8).sin());
        let curve = |t: f32| {
            let turn = 0.14 * (t * 7.1 + phase).sin() + 0.05 * (t * 13. + a).sin();
            let hump = (t * PI).sin() * (0.86 + 0.24 * (t * 9.2 + phase).sin());
            p + length * (dir * t + side * turn * t)
                + Y * (high * (0.27 * (1. - t) + hump) - toe * t * t)
        };
        let grip = (0.076 * length).min(0.24 * high).max(0.012);
        pipe(
            m,
            if fine { 6 } else { 3 },
            KELP,
            if fine { 11 } else { 4 },
            |t| {
                (
                    curve(t),
                    grip * (1.09 - 0.94 * t) * (1. + 0.11 * (29. * t).sin()),
                    bark.lerp(ochre, 0.12 + 0.54 * (t * PI).sin()),
                    0.,
                )
            },
        );
        if !fine {
            continue;
        }
        for sign in [-1., 1.] {
            let fork = curve(0.54 + sign * 0.13);
            let landing = p + (dir * 0.74 + side * sign * 0.38) * length - Y * toe;
            pipe(m, 4, KELP, 6, |t| {
                let arch = (side * length * 0.28 + Y * high) * (t * (1. - t));
                (
                    fork.lerp(landing, t) + arch,
                    grip * (0.51 - 0.46 * t),
                    ochre.lerp(bark, 0.44 + 0.56 * t),
                    0.,
                )
            });
        }
        if i % 3 == 0 {
            // Folded red sea lettuce grows in pockets between the toes.
            for k in 0..4 {
                let phi = phase + k as f32 * 1.64;
                let fan = ray(phi);
                let reach = (0.47 + 0.24 * (phi * 4.2).sin()) * height;
                let anchor = p + dir * length * 0.39 - Y * 0.055;
                ribbon(
                    m,
                    anchor,
                    fan * reach + Y * (reach * 1.26),
                    (Y - fan) * reach,
                    fan.cross(Y) * (reach * 0.34),
                    phi,
                    grape,
                    ember.lerp(rgb(0xe44a69), 0.5 + 0.5 * phi.sin()),
                    0.,
                    0.54,
                    8,
                );
            }
        }
    }
}

// Broad bull kelp fans trail together under the surface. The orange
// pneumatocyst, folded blades and narrow midrib all share one stipe joint.
pub(super) fn raft(
    m: &mut Mesh,
    root: Vec3,
    joint: Vec3,
    r: f32,
    h: f32,
    lean: f32,
    a: f32,
    flex: f32,
    fine: bool,
) {
    let first = m.vtx.len();
    let green = rgb(0x647228);
    let sun = rgb(0xffcf52);
    let bulb = (0.103 * r).min(0.29 * (h - (joint.y - root.y)));
    let head = joint + ray(lean) * (bulb * 1.64) + Y * (bulb * 0.76);
    pipe(
        m,
        if fine { 8 } else { 4 },
        KELP,
        if fine { 8 } else { 3 },
        |t| {
            let w = (t * PI).sin().max(0.);
            (
                joint.lerp(head, t),
                bulb * (0.08 + 0.68 * w.sqrt()),
                rgb(0x87501a).lerp(sun, 0.79 * t),
                flex,
            )
        },
    );
    let offset = (head - root).with_y(0.);
    let ceiling = (h - (head.y - root.y)).max(0.01);
    let count = if fine { 9 } else { 5 };
    for i in 0..count {
        let phi = a + i as f32 * GOLD;
        let yaw = (phi * 2.37).sin();
        let d = ray(lean + 1.11 * yaw);
        let side = d.cross(Y);
        // Allow longer blades curling across the crown than out of it.
        let b = offset.dot(d);
        let room = (b * b + (1.44 * r).powi(2) - offset.length_squared())
            .max(0.)
            .sqrt()
            - b;
        let reach = (r * (0.91 + 0.35 * (3.61 * phi).cos())).min(0.69 * room);
        let lift = (0.32 * reach).min(0.63 * ceiling);
        let delta = d * reach - Y * reach * (0.16 + 0.21 * phi.cos());
        let bow = side * reach * (0.47 * yaw) + Y * (lift * 1.48);
        let breadth = side * (reach * (0.117 + 0.046 * phi.sin())).min(ceiling * 0.28);
        let shine = green.lerp(sun, 0.48 + 0.33 * (a + 1.91 * phi).cos());
        if fine {
            ribbon(
                m, head, delta, bow, breadth, phi, green, shine, flex, 0.26, 14,
            );
        } else {
            blade(
                m, head, delta, bow, breadth, green, shine, KELP, flex, 0.26, 3,
            );
        }
    }
    m.soft_block(head, 0.55 * r);
    water::kelp_hinge(m, first, root, joint);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_tiles_share_groves_and_room_to_follow_a_wreck_approach() {
        let mut mature = 0;
        let mut tangled = 0;
        let mut open = 0;
        for i in -64..64 {
            for j in -64..64 {
                let p = vec3(i as f32, -9., j as f32);
                let field = stand(5711, p, 40.);
                mature += i32::from(field.crown > 0.75);
                tangled += i32::from(field.roots > 0.62);
                open += i32::from(field.sun > 0.83);
                let path = stand(5711, p, 3.8);
                assert_eq!((path.crown, path.roots, path.sun), (0., 0., 1.));
                let adjacent = stand(5711, p + Vec3::X * 0.0001, 40.);
                assert!((adjacent.crown - field.crown).abs() < 0.002);
                assert_eq!(stand(5711, p + Y, 40.).sun, field.sun);
            }
        }
        assert!(
            mature > 950 && tangled > 950 && open > 950,
            "{mature}, {tangled}, {open}"
        );
    }
}
