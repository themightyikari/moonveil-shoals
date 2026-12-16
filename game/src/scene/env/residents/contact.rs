//! Contact solved in the same space as the final draw, including the tilted prop.
//! Each neighboring pair of samples has a common separating plane. Linear
//! interpolation, reverse playback and a skipped frame stay inside that half-space.
use super::*;
use std::ops::Range;

pub const SCALE: f32 = 1.18;
pub const SPAN: f32 = 3.12;
const STRIDE: f32 = 0.37;
const PLANES: usize = 9;
fn axis(i: usize) -> Vec3 {
    let angle = i as f32 * 0.174;
    v(angle.cos(), 0., angle.sin())
}
fn yaw(r: Reef) -> f32 {
    if matches!(r, Reef::Moonveil | Reef::Pacific | Reef::Ruins) {
        0.74
    } else {
        0.19
    }
}

// These are outer bounds, not a pose at a single animation phase.
// Include displacement of vertices whose joints move in the shader.
fn reach(r: Reef, joint: i32) -> (f32, f32) {
    match joint {
        1 => (0.25, 0.25),
        2 => match r {
            Reef::Kelp => (0.41, 1.03),
            Reef::Abyss => (0.43, 0.26),
            Reef::Moonveil => (0.4, 0.45),
            _ => (0.25, 0.26),
        },
        3 => (0.035, 0.),
        4 => (if r == Reef::Pacific { 0.761 } else { 0.241 }, 0.),
        5 => (0.148, 0.),
        6 => (0.024, 0.),
        7 => (0.066, 0.),
        8 => (0.30, 0.77),
        // The mouth lies inside the shell support. The outward end follows joint 2.
        9 => reach(r, 2),
        _ => (0., 0.),
    }
}
#[derive(Clone)]
pub struct Trail {
    pub nodes: [[f32; 4]; 65],
    ground: floors::Ground,
    pub clearance: f32,
}
impl Trail {
    fn center(&self, u: f32) -> Vec3 {
        let f = u.clamp(0., 1.) * 64.;
        let k = (f as usize).min(63);
        let at = |i: usize| Vec3::from_slice(&self.nodes[i]);
        at(k).lerp(at(k + 1), f - k as f32)
    }
    fn offsets(&self, r: Reef, u: f32, i: usize) -> Vec3 {
        let center = self.center(u);
        let s = if i < 4 { -1. } else { 1. };
        let w = match r {
            Reef::Ruins | Reef::Pacific | Reef::Moonveil => 0.274,
            Reef::Kelp => 0.34,
            _ => 0.431,
        };
        let a = (w + 0.397) * if r == Reef::Kelp { 1.22 } else { 1. };
        let local = v(a * s, 0., 0.52 - 1.09 * (i % 4) as f32 / 3.);
        center + Quat::from_rotation_y(yaw(r)) * (local * SCALE)
    }
    pub fn pose(&self, r: Reef, u: f32, activity: f32) -> ([f32; 4], f32, [[f32; 4]; 8]) {
        let mut c = self.center(u);
        let mut plane = Vec3::ZERO;
        let mut base = 0.;
        for d in [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z] {
            let p = c + d * 0.44;
            let y = self.ground.y(p.x, p.z);
            plane += d * y / 0.88;
            base += y * 0.25;
        }
        plane = plane.clamp(Vec3::splat(-0.24), Vec3::splat(0.24));
        c.y = base.max(self.ground.y(c.x, c.z) - 0.016) + 0.018;
        let feet = std::array::from_fn(|i| {
            // Alternate left/right diagonal pairs. During stance the stride
            // marker is constant in world space, even during a reversal.
            let phase = 0.5 * ((i + i / 4) % 2) as f32;
            let n = u * SPAN / STRIDE + phase;
            let swing = ((n.fract() - 0.54) / 0.46).clamp(0., 1.);
            let marker = (n.floor() + 0.27 + smoothstep(0., 1., swing) - phase) * STRIDE / SPAN;
            let mut p = self.offsets(r, marker, i);
            let lift = 0.108 * (PI * swing).sin().max(0.) * activity;
            p.y = self.ground.y(p.x, p.z) + lift + 0.003;
            [p.x, p.y, p.z, lift]
        });
        ([c.x, c.y, c.z, plane.x], plane.z, feet)
    }
}

pub(in crate::scene::env) fn plan(
    bed: floors::Bed,
    mb: &Mb,
    r: Reef,
    prop: Range<usize>,
    animal: Range<usize>,
) -> Trail {
    let (x, z, _, _) = origin(r);
    let mut supports = [0.; PLANES];
    let turn = Quat::from_rotation_y(-yaw(r));
    for (i, support) in supports.iter_mut().enumerate() {
        let n = axis(i);
        let front = mb.verts[prop.clone()]
            .iter()
            .map(|q| n.dot(Vec3::from(q.pos)))
            .fold(f32::NEG_INFINITY, f32::max);
        let a = turn * n;
        let extent = mb.verts[animal.clone()]
            .iter()
            .map(|q| {
                let p = Vec3::from(q.pos);
                let (dx, dz) = reach(r, q.sway[0] as i32);
                // Chord bound on the complete +/-0.105 radian body oscillation.
                let turn_pad = 0.106 * ((p.x.abs() + dx).hypot(p.z.abs() + dz));
                -a.dot(p) + dx * a.x.abs() + dz * a.z.abs() + turn_pad
            })
            .fold(0., f32::max);
        *support = front + extent * SCALE;
    }
    // Choose a real tangent to this prop. Prefer an approach from the
    // side so the animal never eclipses the artwork in the wide camera.
    let near_z = z + match r {
        Reef::Pacific | Reef::Kelp => 1.24,
        Reef::Lagoon => 1.05,
        _ => 1.13,
    };
    let mut best = (f32::INFINITY, 0);
    for (i, &support) in supports.iter().enumerate() {
        let n = axis(i);
        let start = (support + 0.115 - near_z * n.z) / n.x;
        if start < best.0 {
            best = (start, i);
        }
    }
    let n = axis(best.1);
    let ground = bed.patch(mb);
    let nodes = std::array::from_fn(|i| {
        let t = i as f32 / 64.;
        let px = best.0.max(
            x + if matches!(r, Reef::Pacific | Reef::Ruins) {
                2.25
            } else {
                1.74
            },
        ) + SPAN * t;
        let pz = near_z + 0.228 * (t * PI).sin() - 0.38 * t * t;
        let pz = pz.max((supports[best.1] + 0.101 - px * n.x) / n.z.max(0.001));
        [px, ground.y(px, pz), pz, 0.]
    });
    let clearance = nodes
        .iter()
        .map(|p| n.dot(Vec3::from_slice(p)) - supports[best.1])
        .fold(f32::INFINITY, f32::min);
    assert!(
        clearance >= 0.099 && nodes[64][0] < 5.15,
        "unsafe {r:?} route {clearance} {:?}",
        nodes[64]
    );
    Trail {
        nodes,
        ground,
        clearance,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn swept_contact_and_stance_on_seven_real_beds() {
        let scene = crate::scene::env::build(7);
        let mut w = Walker::new(scene.trails);
        let mut world = crate::sim::World::new(7, 16. / 9., scene.obstacles, scene.anemone);
        let before = world.obstacles.len();
        for (i, r) in Reef::ALL.into_iter().enumerate() {
            w.step(&mut world, r, 1. / 60.);
            assert_eq!(world.obstacles.len(), before + 14);
            assert_eq!(w.current, w.last);
            assert_eq!(w.feet, w.prior_feet);
            assert_eq!(w.imprints, [[0.; 4]; 8]);
            w.review(r, 1.);
            assert_eq!(w.meal, 1.);
            for _ in 0..370 {
                w.advance(r, 0., 1.27, 1. / 60., false);
            }
            assert!(w.distance < 0.0002 && w.feet.iter().all(|foot| foot[3] < 0.00001));
            // Settling fades the strength, while the cached world-space
            // coordinates stay in place until the next footfall or cut.
            assert!(w.imprints.iter().all(|p| p[3] == 0.));
            let path = &w.routes[i];
            let mut last = None;
            let mut stance = 0;
            for frame in 0..=4096 {
                let (c, _, feet) = path.pose(r, frame as f32 / 4096., 1.);
                assert!(c.iter().all(|x| x.is_finite()));
                for (leg, &[x, y, z, lift]) in feet.iter().enumerate() {
                    let d = y - path.ground.y(x, z);
                    assert!(
                        (d - 0.003 - lift).abs() < 0.00001,
                        "{r:?} leg {leg} height {d}"
                    );
                    if let Some(old) = last.as_ref().map(|p: &[[f32; 4]; 8]| p[leg]) {
                        if old[3] == 0. && lift == 0. {
                            assert!((old[0] - x).abs() + (old[2] - z).abs() < 0.0001);
                            stance += 1;
                        }
                    }
                }
                last = Some(feet);
            }
            assert!(stance > 15000);
            eprintln!(
                "Contact {r:?} clearance={:.4} samples=4097 stance={stance}",
                path.clearance
            );
            assert!(path.clearance > 0.099);
            for dt in [0.016, 0.048, 0.25, 0.004, 0.1] {
                for goal in [-1., 2., 0., 1., 0.54] {
                    for _ in 0..43 {
                        w.advance(r, goal, 1.27, dt, false);
                        assert!((0.0..=1.0).contains(&w.distance));
                        assert!((w.current[0] - w.last[0]).abs() < 0.41);
                    }
                }
            }
            let start = w.routes[i].nodes[0][0];
            world.shore_food = Some((world.time, start - 40.));
            for _ in 0..650 {
                w.step(&mut world, r, 1. / 60.);
            }
            assert!(w.meal > 0.99 && (w.distance - 0.09).abs() < 0.002);
            world.shore_food = None;
            let hold = w.current;
            w.step(&mut world, r, 0.);
            assert_eq!(hold, w.current);
        }
    }
}
