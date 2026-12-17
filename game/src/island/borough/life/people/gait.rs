//! Distance sampled gait. In stance the shoe travels backwards exactly one
//! metre per metre of route. In swing the knee bends toward the direction
//! of travel and the heel lifts before the toe clears the floor.
use super::*;
use glam::Quat;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const STANCE: f32 = 0.56;
const ANKLE: f32 = 0.068;

#[derive(Clone, Copy)]
struct Bone {
    rotate: Mat3,
    shift: Vec3,
}
impl Bone {
    fn new(pivot: Vec3, target: Vec3, rotate: Mat3) -> Self {
        Self {
            rotate,
            shift: target - rotate * pivot,
        }
    }
    fn apply(self, p: Vec3) -> Vec3 {
        self.rotate * p + self.shift
    }
}

struct Leg {
    thigh: Bone,
    shin: Bone,
    boot: Bone,
}

pub(super) struct Gait {
    pub hips: Vec3,
    pub swing: f32,
    legs: [Leg; 2],
}

struct Step {
    hip: Vec3,
    knee: Vec3,
    ankle: Vec3,
    sole: Bone,
}
impl Step {
    fn new(h: f32, side: f32, min: Vec3, max: Vec3, cycle: f32, walk: f32, pivot: f32) -> Self {
        // Both levels of detail have their own boot centres, sole heights and
        // stance widths. Keep the heel behind the ankle in the fitted stance.
        let centre = (min + max) * 0.5;
        let hip = vec3(side * h * 0.074, h * 0.455, -0.035 * h);
        let ankle = vec3(centre.x, ANKLE * h, centre.z - 0.037 * h);
        let knee = hip.lerp(ankle, 0.52) + Vec3::Z * 0.024;
        let u = (cycle + if side > 0. { 0. } else { 0.5 }).fract();
        let flight = ((u - STANCE) / (1. - STANCE)).max(0.);
        // The cubic swing joins both ends of stance at the same velocity.
        let travel = (STANCE * 0.5 - u + smooth(flight)) * period(h) * walk;
        let lift = (PI * flight).sin().powi(2) * walk;
        let roll = (TAU * flight).sin() * lift * 0.37;
        // Shops, counters and beds face the local cardinal axes. During a
        // quarter turn each foot steps to the next axis while its partner
        // counter-rotates in local space, holding its place on the floor.
        let step = (pivot * 2. - if side > 0. { 1. } else { 0. }).clamp(0., 1.);
        let swivel = Mat3::from_rotation_y(FRAC_PI_2 * (smooth(step) - pivot) * (1. - walk));
        let lift_turn = (PI * step).sin().powi(2) * (1. - walk) * 0.032;
        let target = swivel
            * vec3(
                side * (0.5 * (max.x - min.x) + 0.046),
                ankle.y - min.y + h * (lift * 0.084 + lift_turn),
                -0.037 * h + travel,
            );
        Self {
            hip,
            knee,
            ankle,
            sole: Bone::new(ankle, target, swivel * Mat3::from_rotation_x(roll)),
        }
    }

    fn lengths(&self) -> (f32, f32) {
        (self.hip.distance(self.knee), self.knee.distance(self.ankle))
    }

    fn hip_limit(&self, shift: Vec3) -> f32 {
        let d = self.sole.apply(self.ankle) - self.hip - shift.with_y(0.);
        let (a, b) = self.lengths();
        d.y + ((a + b - 0.002).powi(2) - d.x * d.x - d.z * d.z)
            .max(0.)
            .sqrt()
    }

    fn solve(self, shift: Vec3) -> Leg {
        let hip = self.hip + shift;
        let ankle = self.sole.apply(self.ankle);
        let (a, b) = self.lengths();
        let reach = ankle.distance(hip);
        let down = (ankle - hip) / reach;
        let pole = (Vec3::Z - down * down.z).normalize_or(Vec3::Z);
        let along = (a * a + reach * reach - b * b) / (2. * reach);
        let knee = hip + down * along + pole * (a * a - along * along).max(0.).sqrt();
        let align = |from: Vec3, to: Vec3| {
            Mat3::from_quat(Quat::from_rotation_arc(from.normalize(), to.normalize()))
        };
        Leg {
            thigh: Bone::new(self.hip, hip, align(self.knee - self.hip, knee - hip)),
            shin: Bone::new(
                self.ankle,
                ankle,
                align(self.knee - self.ankle, knee - ankle),
            ),
            boot: self.sole,
        }
    }
}

pub(super) fn period(height: f32) -> f32 {
    height * 0.61
}

impl Gait {
    pub fn new(mesh: &Mesh, start: usize, h: f32, stride: f32, walk: f32, pivot: f32) -> Self {
        let mut boots = [(Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)); 2];
        for v in &mesh.vtx[start..] {
            if v.p[1] < 0.10 * h {
                let p = Vec3::from(v.p);
                let (min, max) = &mut boots[usize::from(p.x > 0.)];
                *min = min.min(p);
                *max = max.max(p);
            }
        }
        let cycle = (stride / period(h)).rem_euclid(1.);
        let steps: [Step; 2] = std::array::from_fn(|i| {
            let (min, max) = boots[i];
            Step::new(h, i as f32 * 2. - 1., min, max, cycle, walk, pivot)
        });
        let angle = TAU * (cycle - 0.03);
        let mut hips = vec3(0.035 * angle.sin(), -0.026 * (1. + (angle * 2.).cos()), 0.) * walk;
        hips.x += 0.018 * (TAU * pivot).sin() * (1. - walk);
        for step in &steps {
            hips.y = hips.y.min(step.hip_limit(hips));
        }
        Self {
            hips,
            swing: angle.cos() * walk,
            legs: steps.map(|s| s.solve(hips)),
        }
    }

    pub fn skin(&self, p: Vec3, n: Vec3, u: f32, h: f32) -> (Vec3, Vec3) {
        if u >= 0.48 {
            return (p + self.hips, n);
        }
        let leg = &self.legs[usize::from(p.x > 0.)];
        let knee = smooth((u - 0.205) / 0.086);
        let ankle = smooth((u - ANKLE) / 0.063);
        // Cloth spanning both legs stays attached to the pelvis at the
        // centre seam. Blending only by height would split a long tunic.
        let weight = smooth((0.48 - u) / 0.107)
            * smooth(p.x.abs() / (0.072 * h) + (0.236 - u).max(0.) / 0.072);
        let blend = |foot: Vec3, shin: Vec3, thigh: Vec3| foot.lerp(shin, ankle).lerp(thigh, knee);
        let target = blend(leg.boot.apply(p), leg.shin.apply(p), leg.thigh.apply(p));
        let normal = blend(
            leg.boot.rotate * n,
            leg.shin.rotate * n,
            leg.thigh.rotate * n,
        );
        ((p + self.hips).lerp(target, weight), n.lerp(normal, weight))
    }
}
