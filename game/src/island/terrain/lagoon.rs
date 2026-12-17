//! The starting cay lies inside the original bay survey. Shape the same shelf
//! used for drawing, walking, digging and the world chart.
use super::{lerp, ramp, vec3, Vec3, TAU};
use crate::island::{walking, world, Camera};

pub(in crate::island) const CENTRE: Vec3 = vec3(-55., 0., -43.);
const LANDING: f32 = 12.;

pub(super) fn protected(p: Vec3, margin: f32) -> bool {
    (p.with_y(0.) - CENTRE).length_squared() < (21. + margin).powi(2)
}

pub(super) fn beach(p: Vec3) -> bool {
    p.y < 1.28 && protected(p, 0.)
}

pub(in crate::island) fn shelf(seed: u64, x: f32, z: f32, old: f32) -> f32 {
    let (u, v) = (x - CENTRE.x, z - CENTRE.z);
    if u.abs().max(v.abs()) >= 25. {
        return old;
    }
    let d = u.hypot(v);
    if d >= 25. {
        return old;
    }
    let bits = world::mix(seed ^ 0x6361_795f_7361_6e64);
    let phase = (bits as u16 as f32) * (TAU / 65536.);
    let depth = 3.4 + ((bits >> 16) as u8 as f32) / 255.;
    let bend = ((bits >> 24) as u8 as f32) / 127.5 - 1.;
    // Keep a gently sloping inner beach on the windward rim. The outer
    // contour and the two high spits can move independently with the seed.
    let inner = 8. + 0.6 * (0.21 * u - 0.31 * v + phase).sin();
    let outer = 16.7 + (0.33 * v + 0.18 * u + phase).sin() + bend * 0.055 * v;
    let dune = ramp(10., 13.4, d)
        * ramp(2.8, 7., v.abs())
        * (0.84 + 0.45 * (phase + u * 0.44 + v * 0.22).cos());
    let bank = (d - inner) * 0.24 + dune - depth * ramp(inner, 1., d);
    let floor = -depth - 0.65 + 0.09 * (u * 0.82 - v * 0.51 + phase).cos();
    let rim = bank.min((outer - d) * 0.78).max(floor);
    // A permanently open western cut connects to the existing swim lane.
    let across = (v - bend * (0.29 * u).sin()).abs();
    let cut = ramp(0., -5., u) * ramp(8., 3.6, across);
    let bed = lerp(rim, -depth + 0.16 * (u * 0.72 + phase).sin(), cut);
    lerp(bed, old, ramp(21., 25., d))
}

/// The Create screen can preview this pose before its world is installed.
pub(in crate::island) fn preview(seed: u64, mut c: Camera) -> Camera {
    let p = CENTRE + Vec3::X * LANDING;
    c.eye = p.with_y(shelf(seed, p.x, p.z, 0.) + walking::EYE);
    c.yaw = -TAU * 0.25;
    c.pitch = -0.16;
    c.motion = Default::default();
    c.motion.foot = true;
    c.float = false;
    c
}

/// Use the installed triangles for the final pose, including the clearance
/// checks used by saved positions. Never alter a returning player's home.
pub(in crate::island) fn arrival(c: Camera) -> Option<Camera> {
    let spec = world::active();
    if spec.generator < 13 {
        return None;
    }
    let mut view = preview(spec.seed, c);
    let start = view.eye;
    for dx in [0., -0.4, 0.4, -0.8] {
        for dz in [0., 0.6, -0.6, 1.2, -1.2] {
            let (p, n) = super::bed_contact(start.x + dx, start.z + dz);
            if p.y < 0.62 || n.y < 0.9 || !beach(p) {
                continue;
            }
            view.eye = p + Vec3::Y * walking::EYE;
            if walking::valid(view) {
                return Some(view);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lagoon_beaches_have_a_dry_landing_and_open_swim_channel() {
        let mut shallowest = f32::NEG_INFINITY;
        let mut deepest = f32::INFINITY;
        for seed in (0..512).chain([693417, u64::MAX]) {
            let h = |u, v| shelf(seed, CENTRE.x + u, CENTRE.z + v, 30.);
            let landing = preview(seed, world::DEFAULT.start(0));
            assert!(landing.motion.foot && !landing.float);
            assert!(landing.dir().dot(-Vec3::X) > 0.97);
            assert_eq!(landing.eye.y, h(LANDING, 0.) + walking::EYE);
            for dz in [-1., 0., 1.] {
                assert!((0.7..1.23).contains(&h(LANDING, dz)));
                let mut prev = h(LANDING, dz);
                for i in 1..=90 {
                    let next = h(LANDING - i as f32 * 0.1, dz);
                    assert!(next <= prev && prev - next < 0.16, "seed {seed}, step {i}");
                    prev = next;
                }
            }
            for v in [-2., 0., 2.] {
                for i in -80..=12 {
                    let u = i as f32 * 0.25;
                    assert!(h(u, v) < -2.5, "seed {seed}, channel {u}, {v}");
                }
            }
            for i in 0..64 {
                let (z, x) = (TAU * i as f32 / 64.).sin_cos();
                assert!(h(x * 20., z * 20.) < -0.9, "seed {seed}, rim {i}");
            }
            shallowest = shallowest.max(h(0., 0.));
            deepest = deepest.min(h(0., 0.));
            assert_eq!(h(26., 0.), 30.);
        }
        assert!(shallowest - deepest > 0.9);
    }

    #[test]
    fn lagoon_preserves_preexisting_coasts_and_handles_every_relief() {
        use super::super::{ground, Geology};
        for relief in 0..=2 {
            for seed in [0, 81, 693417, u64::MAX] {
                let old = Geology::new(seed, 12, relief);
                let new = Geology::new(seed, 13, relief);
                let h = |geo: &Geology, u, v| ground(geo, CENTRE.x + u, CENTRE.z + v);
                for (x, z) in [(0., 30.), (-30., 0.), (55., 43.), (55., 97.)] {
                    assert_eq!(h(&new, x, z), h(&old, x, z));
                }
                assert!(h(&new, LANDING, 0.) > 0.75);
                assert!(h(&new, 0., 0.) < -3.9);
                assert!(h(&new, -21., 0.) < -3.);
            }
        }
    }

    #[test]
    #[ignore = "serial only, changes active geology and collision data"]
    fn lagoon_arrival_walks_into_water_and_swims_out() {
        let old = world::active();
        for (seed, relief) in [(693417, 1), (0, 0), (u64::MAX, 2)] {
            let spec = world::Spec {
                seed,
                relief,
                ..world::DEFAULT
            };
            world::activate(spec);
            let mut c = arrival(spec.start(0)).expect("dry landing");
            assert!(walking::valid(c));
            assert!(!world::recover(&mut c, &[]));
            let start = c.eye;
            let mut vel = Vec3::ZERO;
            for i in 0..650 {
                c.t += 1. / 60.;
                walking::advance(&mut c, -Vec3::X * 0.05, 1. / 60., 0., &[], &mut vel);
                if i == 240 {
                    assert!(!c.motion.foot && c.float, "seed {seed} at {:?}", c.eye);
                }
            }
            assert!(
                c.eye.x < CENTRE.x - 19. && !c.motion.foot,
                "seed {seed}, {start:?} to {:?}",
                c.eye
            );
        }
        world::activate(old);
    }
}
