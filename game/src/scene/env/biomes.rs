//! Location-specific scenery. One resident mesh lets the dock switch
//! between habitats without a rebuild or touching the simulation.
use super::*;
use crate::scene::Reef;

#[path = "coastline.rs"]
mod coastline;

const CLIFF: f32 = 9.;
const STONE: f32 = 10.;
const SCHOOL: f32 = 11.;
const TIP: f32 = 12.;
const FROND: f32 = 13.;

pub(super) fn build(mb: &mut Mb, seed: u64) {
    // Only the vault contributes to this separate Moonveil dive build.
    for reef in [Reef::Moonveil] {
        let first = mb.verts.len();
        let mut rng = Rng::new(seed ^ (0x52ca6 + reef as u64 * 93887));
        match reef {
            Reef::Lagoon => coastline::vault(mb, false),
            Reef::Ember => {
                coastline::basalt(mb, &mut rng);
                vents(mb, &mut rng, -11.2, -10.9, true);
                vents(mb, &mut rng, 9.9, -11.9, true);
            }
            Reef::Moonveil => coastline::vault(mb, true),
            Reef::Abyss => {
                coastline::abyss(mb);
                for (x, z) in [
                    (-9.7, -10.0),
                    (8.5, -11.),
                    (-5.5, -16.),
                    (3.8, -19.),
                    (11.4, -14.3),
                ] {
                    vents(mb, &mut rng, x, z, false);
                }
            }
            Reef::Pacific => coastline::pacific(mb, &mut rng),
            Reef::Kelp => {
                coastline::kelp_bay(mb);
                forest(mb, &mut rng);
            }
            Reef::Ruins => city(mb, &mut rng),
        }
        for v in &mut mb.verts[first..] {
            v.sway[3] = -10.0 - reef as u8 as f32;
        }
    }
    schools(mb, seed);
}

fn vents(mb: &mut Mb, rng: &mut Rng, x: f32, z: f32, hot: bool) {
    for i in 0..10 {
        let (px, pz) = (x + rng.sym() * 1.93, z + rng.sym() * 0.73);
        let bed = floors::profile(
            if hot { Reef::Ember } else { Reef::Abyss },
            px,
            pz,
            floor_height(px, pz),
        );
        let center = Vec3::new(px, bed - 0.42, pz);
        let h = if i == 0 { 7.50 } else { rng.range(2.35, 6.86) }
            + (floor_height(px, pz) - bed).max(0.) * 0.77;
        let r = h * rng.range(0.035, 0.080);
        let slope = Vec3::new(rng.sym() * 0.41, h, rng.sym() * 0.25);
        let phase = rng.range(0., TAU);
        coastline::vent(mb, center, slope, r, phase, hot);
        let end = center + slope + Vec3::X * (0.23 * (phase + 4.5).sin() * r);
        if hot {
            continue;
        }
        for j in 0..8 {
            let a = j as f32 * 0.785;
            let dir = Vec3::new(a.cos(), 0., a.sin());
            let petal = rng.range(0.27, 0.81);
            let base = end + dir * (0.79 * r) - Vec3::Y * r * 0.15;
            let points = [
                base,
                base + (Vec3::Y * 0.46 + dir * 0.09) * petal,
                base + (dir * 0.42 + Vec3::Y) * petal,
                base + (dir * 0.76 + Vec3::Y * (1.17 + 0.21 * a.sin())) * petal,
            ];
            tube(
                mb,
                &points,
                &[0.010, 0.018, 0.032, 0.009],
                4,
                &|t| mix3(hex(0x161e51), hex(0x54f0c9), t * t),
                TIP,
                &|t| [0.08 * t, a, 0.43, 0.],
                true,
            );
        }
    }
}

// One branching stipe carries many buoyant ribbon blades. Give each blade
// a different twist, but match the sway and phase at every attachment.
fn forest(mb: &mut Mb, rng: &mut Rng) {
    for k in 0..102 {
        // Use projected coordinates so the headland, channel and stack stay legible.
        let (lane, spread, near, far) = match k {
            0..=12 => (-0.529, 0.12, -14., -2.),
            13..=24 => (0.552, 0.10, -12., -3.),
            25..=33 => (-0.171, 0.029, -29., -18.),
            34..=43 => (0.137, 0.047, -30., -18.),
            44..=56 => (-0.462, 0.057, -32., -18.),
            57..=71 => (0.479, 0.085, -31., -16.),
            72..=83 => (-0.373, 0.031, -14., -4.),
            84..=92 => (0.389, 0.041, -11., -3.),
            93..=97 => (-0.159, 0.013, -22., -16.),
            _ => (0.161, 0.017, -24., -16.),
        };
        let z = rng.range(near, far);
        let x = (lane + spread * rng.sym()) * (16. - z);
        let base = Vec3::new(x, floor_height(x, z) - 0.46, z);
        let height = if k >= 72 {
            rng.range(3.4, 7.9)
        } else {
            rng.range(7.2, 14.1)
        }
        .min(5.4 - base.y);
        let phase = rng.range(0., TAU);
        let rate = rng.range(0.26, 0.44);
        let bend = rng.range(0.36, 2.6);
        let stalk = |t: f32| {
            base + Vec3::new(
                t * t * bend + 0.31 * (phase + 5. * t).sin(),
                t * height,
                0.49 * (phase + 4. * t).cos(),
            )
        };
        let path: Vec<_> = (0..=16).map(|i| stalk(i as f32 / 16.)).collect();
        let sw = |t: f32| [t * t * 1.07, phase, rate, 0.];
        let pigment = mix3(hex(0x394d1d), hex(0xe09c32), rng.f32());
        tube(
            mb,
            &path,
            &[0.053; 17],
            5,
            &|t| mul3(pigment, 0.45 + t * 0.50),
            FROND,
            &sw,
            false,
        );
        if k < 24 {
            for j in 0..8 {
                let a = phase + j as f32 * 2.4;
                let dir = Vec3::new(a.cos(), 0., a.sin());
                let start = stalk(0.078);
                tube(
                    mb,
                    &[start, start + dir * 0.2 - Vec3::Y * 0.24, base + dir * 0.49],
                    &[0.063, 0.044, 0.018],
                    7,
                    &|_| pigment,
                    FROND,
                    &|_| [0.; 4],
                    true,
                );
            }
        }
        for j in 2..=16 {
            let t = j as f32 / 16.;
            let start = stalk(t);
            let theta = phase + 2.39 * j as f32;
            let dir = Vec3::new(theta.cos(), 0., theta.sin());
            let bulb = start + dir * 0.135;
            tube(
                mb,
                &[start, bulb, bulb + dir * 0.13],
                &[0.036, 0.099, 0.027],
                9,
                &|u| mul3(pigment, 1.06 + u * 0.42),
                FROND,
                &|_| sw(t),
                true,
            );
            let len = rng.range(0.94, 2.14);
            let width = rng.range(0.24, 0.65);
            let twist = rng.range(-1.6, 1.6);
            let index = mb.verts.len() as u32;
            let fork = (k + j) % 3 == 0;
            for m in 0..=19 {
                let f = m as f32 / 19.;
                let sin = (f * PI).sin();
                let point = start
                    + dir * (len * f * (1.16 - 0.42 * f))
                    + Vec3::Y * (0.43 * f * f + 0.29 * sin) * len;
                let axis = (dir * (1.16 - 0.84 * f) + Vec3::Y * (0.86 * f + 0.91 * (f * PI).cos()))
                    .normalize();
                let edge = Quat::from_axis_angle(axis, theta + twist * f) * dir.cross(Vec3::Y);
                let n = axis.cross(edge).normalize();
                let radius = (0.03 + sin.max(0.).sqrt())
                    * width
                    * 0.53
                    * (1. + 0.13 * (f * 36. + phase).sin());
                for (column, sign) in [-1.0_f32, -0.055, 0.055, 1.].into_iter().enumerate() {
                    let tip = if fork { smoothstep(0.55, 1., f) } else { 0. };
                    let mid = if column == 0 || column == 3 { 0. } else { 1. };
                    let arc = (f * 16. + theta + sign).sin() * f * 0.058 + radius * mid * 0.21;
                    let deflect = edge * sign.signum() * (tip * 0.081 + radius * sign.abs());
                    let color = mul3(
                        pigment,
                        0.39 + 0.31 * t + 0.35 * f + 0.15 * sign + mid * 0.29,
                    );
                    mb.v(
                        point + deflect + n * arc,
                        (n + edge * sign * 0.32).normalize(),
                        color,
                        FROND,
                        [t * t * 1.07 + 0.44 * f, phase, rate + f * 0.08, 0.],
                    );
                    if m > 0 && column > 0 && !(column == 2 && fork && f > 0.62) {
                        let b = index + m * 4 + column as u32;
                        mb.quad(b - 5, b - 4, b, b - 1);
                    }
                }
            }
        }
    }
}

#[path = "sanctuary.rs"]
mod sanctuary;

use sanctuary::city;

#[path = "shoals.rs"]
mod shoals;
fn schools(mb: &mut Mb, seed: u64) {
    use shoals::Livery::*;
    let mut rng = Rng::new(seed ^ 0xa119);
    for (index, pod) in shoals::PODS.iter().enumerate() {
        let warm = matches!(pod.coat, Copper | Amber);
        let start = rng.f32();
        for j in 0..pod.count {
            // Offset each successive fish both along the route and across
            // the water column. The margins taper at the front and tail.
            let along = 2. * (j as f32 + 0.5 + 0.13 * rng.sym()) / pod.count as f32 - 1.;
            let tier = (start + 0.618034 * j as f32).fract() * 2. - 1.;
            let height = 0.47 * tier * (1. - 0.58 * along * along).sqrt();
            let size = pod.size * rng.range(0.85, 1.14);
            let rig = [index as f32, along, height, size];
            let dorsal = hex(if warm { 0xa1273d } else { 0x103552 });
            let (a, b) = match pod.coat {
                Glass => (0x3fe5f2, 0xff9fff),
                Copper => (0xff7539, 0xf8a224),
                Amber => (0xff8c32, 0xffdd58),
                Lilac => (0xb44dff, 0xff9bd6),
                Blue => (0x2abcbf, 0x96e3ed),
            };
            let flank = mix3(hex(a), hex(b), rng.f32());
            let belly = hex(if warm { 0xffd499 } else { 0xc6e1f2 });
            let fin = mix3(dorsal, flank, 0.61);
            let base = mb.verts.len() as u32;
            // Tapered three-dimensional fusiform fish. Share a phase down
            // the spine, with greater lateral amplitude toward each fork.
            let rings = [
                (0.51, 0.001),
                (0.484, 0.039),
                (0.425, 0.085),
                (0.34, 0.114),
                (0.24, 0.132),
                (0.125, 0.145),
                (0.0, 0.14),
                (-0.102, 0.122),
                (-0.19, 0.099),
                (-0.288, 0.059),
                (-0.368, 0.04),
                (-0.46, 0.026),
                (-0.509, 0.003),
            ];
            const AROUND: u32 = 16;
            for (j, (x, r)) in rings.into_iter().enumerate() {
                for i in 0..AROUND {
                    let angle = i as f32 * TAU / AROUND as f32;
                    let n = Vec3::new(x * 0.46, angle.cos(), 1.29 * angle.sin()).normalize();
                    let p = Vec3::new(
                        x,
                        r * angle.cos() * if warm { 1.23 } else { 0.88 },
                        0.58 * r * angle.sin(),
                    );
                    let color = mix3(
                        mix3(flank, belly, smoothstep(-0.22, -0.88, n.y)),
                        dorsal,
                        smoothstep(0.22, 0.90, n.y),
                    );
                    mb.v(p, n, color, SCHOOL, rig);
                    if j > 0 {
                        let l = base + AROUND * j as u32 + i;
                        let r = base + AROUND * j as u32 + (i + 1) % AROUND;
                        mb.quad(l - AROUND, l, r, r - AROUND);
                    }
                }
            }
            for side in [-1., 1.] {
                for sign in [-1., 1.] {
                    let k = mb.verts.len() as u32;
                    for (x, y, z) in [
                        (-0.40, 0., 0.018),
                        (-0.69, 0.206, 0.005),
                        (-0.555, 0.049, 0.012),
                        (-0.52, 0., 0.008),
                    ] {
                        let p = Vec3::new(x, y * side, z * sign);
                        mb.v(p, Vec3::Z * sign, fin, SCHOOL, rig);
                    }
                    mb.quad(k, k + 1, k + 2, k + 3);
                }
                let k = mb.verts.len() as u32;
                for (x, y) in [(0.18, 0.061), (0.04, 0.235), (-0.26, 0.16), (-0.34, 0.04)] {
                    mb.v(
                        Vec3::new(x, y, 0.009 * side),
                        Vec3::Z * side,
                        fin,
                        SCHOOL,
                        rig,
                    );
                }
                mb.quad(k, k + 1, k + 2, k + 3);
                // Pectoral fins project from each gill plate. Banked turns
                // reveal the underside and independently stroking tips.
                let k = mb.verts.len() as u32;
                for (x, y, z) in [
                    (0.185, 0.015, 0.068),
                    (0.118, -0.048, 0.097),
                    (-0.04, -0.116, 0.162),
                    (-0.076, -0.045, 0.18),
                ] {
                    let n = Vec3::new(0.49, -0.73, 0.58 * side).normalize();
                    mb.v(Vec3::new(x, y, z * side), n, fin, SCHOOL, rig);
                }
                mb.quad(k, k + 1, k + 2, k + 3);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cove_vault_and_shoals_are_finite() {
        let mut m = Mb {
            verts: Vec::new(),
            idx: Vec::new(),
        };
        build(&mut m, 7);
        assert!(m.idx.iter().all(|&i| (i as usize) < m.verts.len()));
        assert!(
            m.verts.len() < 950_000,
            "geometry budget: {}",
            m.verts.len()
        );
        assert!(m
            .verts
            .iter()
            .all(|v| Vec3::from(v.pos).is_finite() && Vec3::from(v.nrm).is_normalized()));
        for reef in [Reef::Moonveil] {
            let tag = -10. - reef as u8 as f32;
            assert!(m.verts.iter().filter(|v| v.sway[3] == tag).count() > 250);
            assert_eq!(Reef::parse(reef.name()), Some(reef));
        }
        for tri in m.idx.chunks_exact(3) {
            let first = m.verts[tri[0] as usize].sway[3];
            assert!(tri.iter().all(|&i| m.verts[i as usize].sway[3] == first));
        }
        for (index, pod) in shoals::PODS.iter().enumerate() {
            assert!(pod.count <= 17);
            assert!(m
                .verts
                .iter()
                .any(|v| v.col[3] == SCHOOL && v.sway[0] == index as f32 && v.sway[3] > 0.2));
        }
    }
}
