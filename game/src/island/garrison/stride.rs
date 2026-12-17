//! Phase is distance travelled in the current stance. Units in the rig
//! are body heights, with +Z forward and +X to the actor's right.
use super::{flat, Enemy, Pose, HEIGHT, Y};
use glam::{vec3, Vec3};
use std::f32::consts::{PI, TAU};

/// Signed fore/aft offset as a fraction of one cycle, and clearance
/// from the floor. During support the foot gives back exactly the
/// distance that the body travelled. Ease the return at toe-off and plant.
pub(in crate::island) fn footfall(phase: f32, support: f32) -> (f32, f32) {
    let t = (phase / TAU).rem_euclid(1.);
    let lead = 0.5 * support;
    if t < support {
        return (lead - t, 0.);
    }
    let u = (t - support) / (1. - support);
    let swing = u * u * (3. - 2. * u);
    (swing - lead - u * (1. - support), (PI * u).sin().powi(2))
}

fn height(kind: usize, style: u8) -> f32 {
    if (8..=10).contains(&style) {
        return 4.65;
    }
    HEIGHT[kind]
        * match style {
            1 | 3 => 1.12,
            2 | 4 => 0.88,
            5 => 1.27,
            6 => 1.10,
            7 => 1.19,
            11 => 1.17,
            12 => 0.87,
            13 => 0.99,
            14 => 1.08,
            15 => 1.03,
            16 => 1.16,
            17 => 1.34,
            _ => 1.,
        }
}

fn cycle(kind: usize, style: u8, speed: f32) -> f32 {
    let (walk, run, full) = match (kind, style) {
        (_, 8..=10) => (0.31, 0.49, 2.4),
        (_, 13) => (0.45, 0.71, 2.8),
        (1, _) => (0.43, 0.66, 2.7),
        (2 | 7, _) => (0.66, 1.23, 4.1),
        (3 | 6, _) => (0.44, 0.68, 2.35),
        _ => (0.48, 0.79, 3.1),
    };
    walk + (run - walk) * (speed / full).min(1.)
}

impl Enemy {
    // Sample accepted motion, including detours. Run once after orders
    // and combat so a blocked move or a stationary windup settles too.
    pub(super) fn animate_stride(&mut self, dt: f32, previous: Vec3, yaw: f32) {
        let delta = flat(self.p - previous);
        let turn = self.yaw - yaw;
        if dt <= 0. || (delta == Vec3::ZERO && turn == 0. && self.speed == 0.) {
            return;
        }
        let h = height(self.kind(), self.post.style);
        let radius = match self.kind() {
            1 | 2 | 7 => 0.52,
            3 | 6 => 0.26,
            _ => 0.17,
        };
        let distance = delta.length() + turn.abs() * h * radius;
        let blend = 1. - (-18. * dt).exp();
        self.speed += (distance / dt - self.speed) * blend;
        if distance > 0. {
            let f = self.forward();
            let local = vec3(delta.dot(Y.cross(f)), 0., delta.dot(f));
            let respond = if self.speed < 0.25 {
                1.
            } else {
                1. - (-30. * dt).exp()
            };
            self.travel = self.travel.lerp(local / distance, respond);
            self.turn_rate += (turn * h / distance - self.turn_rate) * respond;
            let length = h * cycle(self.kind(), self.post.style, self.speed);
            self.gait = (self.gait + TAU * distance / length).rem_euclid(TAU);
        } else if self.speed < 0.005 {
            self.speed = 0.;
            self.travel = Vec3::ZERO;
            self.turn_rate = 0.;
        }
    }
}

impl Pose {
    pub(super) fn height(&self) -> f32 {
        height(self.kind, self.style)
    }
    pub(super) fn hovering(&self) -> bool {
        self.kind == 5 && matches!(self.style, 0 | 11)
    }
    pub(super) fn stepping(&self) -> f32 {
        let t = (self.speed / 0.46).min(1.);
        t * t * (3. - 2. * t) * (1. - (self.dead * 5.).min(1.))
    }
    pub(super) fn foot(&self, rest: Vec3, phase: f32, support: f32, rise: f32) -> Vec3 {
        let (along, lift) = footfall(self.gait + phase, support);
        let dir = self.travel + Y.cross(rest) * self.turn_rate;
        let length = cycle(self.kind, self.style, self.speed);
        (dir.clamp_length_max(1.35) * (length * along) + Y * (rise * lift)) * self.stepping()
    }
    pub(super) fn ground_at(&self, foot: Vec3) -> f32 {
        let Some(sample) = self.ground else { return 0. };
        let h = self.height();
        let f = super::heading(self.yaw);
        let probe = self.p + (Y.cross(f) * foot.x + f * foot.z) * h + Y * 0.38;
        let offset = (sample(probe) - self.p.y) / h;
        if offset.is_finite() {
            offset.clamp(-0.11, 0.11)
        } else {
            0.
        }
    }
}
