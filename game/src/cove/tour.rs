//! Short guided tour. The same controller drives the live Tour button
//! and the offscreen movie. Any navigation input immediately takes over.
use crate::dive::Dive;
use glam::{vec3, Vec2, Vec3};
pub const DURATION: usize = 32;
pub struct Tour {
    time: f32,
    part: usize,
}
impl Tour {
    pub fn new() -> Self {
        Self {
            time: 0.,
            part: usize::MAX,
        }
    }
    pub fn step(&mut self, d: &mut Dive, dt: f32) -> bool {
        let t = self.time;
        let (part, start, span) = if t < 4. {
            (0, 0., 4.)
        } else if t < 8. {
            (1, 4., 4.)
        } else if t < 12. {
            (2, 8., 4.)
        } else if t < 19. {
            (3, 12., 7.)
        } else if t < 23. {
            (4, 19., 4.)
        } else if t < 27. {
            (5, 23., 4.)
        } else {
            (6, 27., 5.)
        };
        if self.part != part {
            match part {
                0 => d.home(),
                1 => d.jump(0),
                2 => d.jump(1),
                3 => d.jump(2),
                4 => d.jump(4),
                5 => d.jump(3),
                _ => d.jump(5),
            }
            self.part = part;
        }
        let u = ((t - start) / span).clamp(0., 1.);
        let ease = (u * std::f32::consts::PI).sin();
        let (walk, look) = if d.reef() == crate::scene::Reef::Abyss {
            match part {
                0 => (Vec3::ZERO, Vec2::ZERO),
                1 => (vec3(-0.15, 0.04, 0.12), Vec2::new(0.105, -0.04)),
                2 => (vec3(0.32, -0.06, 0.18), Vec2::new(-0.14, 0.01)),
                3 => (vec3(-0.2, 0.04, 0.08), Vec2::new(0.11, -0.062)),
                4 => (vec3(0.17, 0.06, 0.18), Vec2::new(-0.122, -0.022)),
                5 => (vec3(0.38, -0.08, 0.43), Vec2::new(-0.09, -0.048)),
                _ => (vec3(-0.13, 0.12, 0.16), Vec2::new(0.1, 0.06)),
            }
        } else if d.reef() == crate::scene::Reef::Ember {
            match part {
                0 => (Vec3::ZERO, Vec2::ZERO),
                1 => (vec3(-0.19, -0.05, 0.24), Vec2::new(0.19, 0.018)),
                2 => (vec3(0.23, 0.05, 0.136), Vec2::new(-0.11, -0.058)),
                3 => (vec3(0.17, -0.032, 0.05), Vec2::new(-0.092, -0.032)),
                4 => (vec3(-0.16, 0.01, 0.18), Vec2::new(0.126, 0.041)),
                5 => (vec3(0.38, 0.064, 0.36), Vec2::new(-0.18, -0.039)),
                _ => (vec3(-0.21, 0.13, 0.15), Vec2::new(0.12, 0.127)),
            }
        } else if d.reef() == crate::scene::Reef::Lagoon {
            match part {
                0 => (Vec3::ZERO, Vec2::ZERO),
                1 => (vec3(0.29, 0.03, 0.12), Vec2::new(-0.08, -0.045)),
                2 => (vec3(0.24, -0.04, 0.15), Vec2::new(-0.12, 0.01)),
                3 => (vec3(-0.14, 0.01, 0.035), Vec2::new(0.071, -0.02)),
                4 => (vec3(0.09, 0.024, 0.045), Vec2::new(-0.074, -0.016)),
                5 => (vec3(-0.34, 0.064, 0.2), Vec2::new(0.095, -0.054)),
                _ => (Vec3::Z * 0.93, Vec2::new(0., 0.083)),
            }
        } else if d.reef() == crate::scene::Reef::Pacific {
            match part {
                0 => (Vec3::ZERO, Vec2::ZERO),
                1 => (vec3(0.31, 0.04, 0.11), Vec2::new(0.1, -0.03)),
                2 => (vec3(-0.29, 0.03, 0.11), Vec2::new(0.14, -0.039)),
                3 => (vec3(-0.11, 0.015, 0.012), Vec2::new(0.085, -0.011)),
                4 => (vec3(-0.065, 0.02, 0.06), Vec2::new(0.046, -0.026)),
                5 => (vec3(0.46, 0.073, 0.29), Vec2::new(-0.15, -0.062)),
                _ => (vec3(0.25, 0., 0.08), Vec2::new(-0.12, 0.15)),
            }
        } else if d.reef() == crate::scene::Reef::Kelp {
            match part {
                0 => (Vec3::ZERO, Vec2::ZERO),
                1 => (vec3(-0.26, 0.04, 0.1), Vec2::new(0.13, -0.038)),
                2 => (vec3(0.16, 0.01, 0.08), Vec2::new(-0.14, -0.05)),
                3 => (vec3(-0.32, 0.07, 0.21), Vec2::new(0.15, -0.04)),
                4 => (Vec3::Z * 0.52, Vec2::new(0., 0.04)),
                5 => (vec3(0.22, -0.02, 0.06), Vec2::new(-0.18, -0.026)),
                _ => (vec3(0., -0.04, 0.24), Vec2::new(0.036, -0.04)),
            }
        } else if d.ruins() {
            match part {
                0 => (Vec3::ZERO, Vec2::ZERO),
                1 => (vec3(-0.20, 0.08, 0.20), Vec2::new(0.09, -0.071)),
                2 => (vec3(-0.33, 0.11, 0.02), Vec2::new(0.176, -0.055)),
                3 => (vec3(-0.18, -0.014, 0.05), Vec2::new(0.15, 0.0)),
                4 => (Vec3::Z, Vec2::ZERO),
                5 => (vec3(0.47, 0.04, 0.24), Vec2::new(-0.124, -0.033)),
                _ => (vec3(-0.35, -0.08, 0.32), Vec2::new(0.074, -0.019)),
            }
        } else {
            match part {
                0 => (Vec3::ZERO, Vec2::ZERO),
                1 => (vec3(-0.34, -0.035, 0.32), Vec2::new(0.204, -0.036)),
                2 => (vec3(0.32, 0.05, 0.36), Vec2::new(-0.115, 0.026)),
                3 => (
                    vec3(0., 0., (0.47 + 0.89 * ease).min(1.) / ease.max(0.001)),
                    Vec2::ZERO,
                ),
                4 => (vec3(0.42, 0.06, 0.18), Vec2::new(-0.113, 0.017)),
                5 => (vec3(0.44, -0.14, 0.43), Vec2::new(-0.168, 0.012)),
                _ => (vec3(-0.34, -0.09, 0.53), Vec2::new(0.152, -0.069)),
            }
        };
        d.tick(dt, walk * ease, look * ease * dt, false);
        self.time += dt;
        self.time < DURATION as f32
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cove_tour_crosses_arch_and_returns() {
        let scene = crate::scene::env::build(7);
        let mut d = Dive::new(&scene);
        drop(scene);
        for rate in [24., 60., 144.] {
            let dt = 1. / rate;
            let mut tour = Tour::new();
            let mut cross = false;
            let mut old = d.camera(16. / 9.).pos;
            let mut section = 0;
            while tour.step(&mut d, dt) {
                let cam = d.camera(16. / 9.);
                assert!(cam.view_proj.is_finite());
                if section == tour.part {
                    assert!(cam.pos.distance(old) < 0.25);
                }
                if tour.part == 3 && cam.pos.z < -24.9 {
                    cross = true;
                }
                old = cam.pos;
                section = tour.part;
            }
            assert!(cross);
            d.drift();
            for _ in 0..700 {
                d.tick(1. / 60., Vec3::ZERO, Vec2::ZERO, false);
            }
            assert_eq!(d.status(), "Drift");
            d.home()
        }
    }
}
