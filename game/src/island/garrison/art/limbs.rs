use super::*;
use glam::Quat;

// Frontier meshes include straight arms, relaxed arms and a hanging shroud.
// Keep the lower corners of coats on the hips, outside the elbow mask.
pub(super) fn frontier_skin(model: usize, p: Vec3) -> (usize, usize, f32) {
    let side = usize::from(p.x > 0.);
    let (x, y) = (p.x.abs(), p.y);
    if model == 15 && y < 0.46 {
        return (0, 6 + side, ramp((0.46 - y) * 2.5));
    }
    let (shoulder, elbow, sleeve, top) = match model {
        15 => (0.119, 0.238, 0.44, 0.76),
        16 => (0.183, 0.270, 0.34, 0.77),
        17 => (0.111, 0.295, 0.59, 0.79),
        18 => (0.155, 0.267, 0.43, 0.79),
        19 => (0.135, 0.244, 0.26, 0.72),
        20 => (0.159, 0.273, 0.44, 0.84),
        _ => (0.195, 0.358, 0.34, 0.77),
    };
    let inner = shoulder + 0.37 * (0.57 - y).max(0.);
    if y > sleeve && y < top && x > inner {
        let upper = ramp((x - inner) / 0.082);
        return if upper < 1. {
            (1, 2 + side, upper)
        } else {
            (2 + side, 4 + side, ramp((x - elbow + 0.041) / 0.082))
        };
    }
    if y > 0.51 {
        (1, 14, ramp((y - top + 0.02) * 10.) * ramp((0.19 - x) * 16.))
    } else {
        joints(0, p)
    }
}

pub(super) fn segment(start: Vec3, end: Vec3, at: Vec3, to: Vec3) -> Joint {
    let rotation =
        Quat::from_rotation_arc((end - start).normalize_or(-Y), (to - at).normalize_or(-Y));
    let r = Mat3::from_quat(rotation);
    Joint {
        r,
        t: at - r * start,
    }
}

impl Rig {
    // Two links meet on the intersection of spheres centred on the
    // hip and ankle. The bend axis distinguishes an elbow from a knee.
    fn leg(
        &mut self,
        indices: [usize; 3],
        root: Joint,
        hip: Vec3,
        knee: Vec3,
        ankle: Vec3,
        pole: Vec3,
        foot: Joint,
    ) {
        let start = root.at(hip);
        let end = foot.at(ankle);
        let diff = end - start;
        let axis = diff.normalize_or(-Y);
        let bend = (pole - axis * pole.dot(axis)).normalize_or(Z);
        let upper = knee.distance(hip);
        let lower = ankle.distance(knee);
        let span = diff.length().max((upper - lower).abs() + 0.001);
        let along = 0.5 * (span + (upper * upper - lower * lower) / span);
        let offset = (upper * upper - along * along).max(0.).sqrt();
        let joint = start + axis * along + bend * offset;
        self.joint[indices[0]] = segment(hip, knee, start, joint);
        self.joint[indices[1]] = segment(ankle, knee, end, joint);
        self.joint[indices[2]] = foot;
    }

    pub(super) fn boot(&mut self, a: &Pose, i: usize, weight: Joint, stomp: bool) -> f32 {
        let side = 2. * i as f32 - 1.;
        let heavy = matches!(a.kind, 3 | 6);
        let width = match a.style {
            1 | 12 | 17 => 0.201,
            3 | 4 | 13 => 0.134,
            _ if heavy => 0.231,
            _ => 0.166,
        };
        let hip = vec3(width * side * 0.65, 0.453, 0.);
        let knee = vec3(
            width * side * 0.89,
            0.26,
            if a.style == 15 { -0.05 } else { 0.018 },
        );
        let ankle = vec3(
            width * side,
            0.078,
            match a.style {
                13 => 0.08,
                15 => -0.075,
                _ if a.kind == 4 && a.style == 0 => 0.045,
                _ => -0.032,
            },
        );
        let rise = match (a.style, i) {
            (13, 1) => 0.025,
            (15, _) => 0.137,
            _ if heavy => 0.082,
            _ => 0.097,
        };
        let step = a.foot(ankle, i as f32 * PI, if heavy { 0.62 } else { 0.55 }, rise);
        if a.hovering() {
            // The shroud lags behind the caster when it changes direction.
            let lag = -a.travel * self.run * 0.102;
            let hem = weight
                .bend(hip, rx(0.065 * (a.age * 2.7 + side).sin()))
                .slide(lag);
            for j in [6, 10, 12] {
                self.joint[j + i] = hem;
            }
            return 0.;
        }

        let (w, c, f) = (self.prepare, self.cast, self.finish);
        let plant = if stomp && i == 0 { w } else { 0. };
        let brace = if a.attack == 1 { 0.118 } else { 0.059 };
        let lead = if i == 0 { 1. } else { -1. };
        let mut to = step
            + vec3(
                side * (0.034 * a.guard + 0.025 * w),
                0.196 * plant,
                lead * (0.044 * w + brace * (c - 0.33 * f) + 0.048 * a.guard),
            );
        to.y += a.ground_at(ankle + to);
        let foot = Joint::ID
            .bend(ankle, rx(0.25 * plant + step.y * 1.05))
            .slide(to);
        self.leg(
            [6 + i, 10 + i, 12 + i],
            weight,
            hip,
            knee,
            ankle,
            if a.style == 15 { -Z } else { Z },
            foot,
        );
        step.z / 0.21
    }

    pub(super) fn paw(&mut self, a: &Pose, spine: Joint, i: usize) {
        let side = if i % 2 == 0 { -1. } else { 1. };
        let fore = i < 2;
        let q = if fore { 1. } else { -1. };
        let cat = self.k == 2;
        let leap = a.attack == 1;
        let swipe = a.attack == 0 && cat && i == 0;
        let hip = vec3(side * 0.149, 0.543, if fore { 0.358 } else { -0.418 });
        let knee = vec3(side * 0.174, 0.308, if fore { 0.285 } else { -0.385 });
        let ankle = vec3(
            side * if cat { 0.218 } else { 0.18 },
            0.097,
            if fore {
                0.427
            } else if cat {
                -0.602
            } else {
                -0.513
            },
        );
        let phase = if side * q > 0. { PI } else { 0. };
        // Four-beat walk, then a diagonal trot as the hunter closes in.
        let offset = if fore {
            0.
        } else {
            1.25 * (1. - ramp(a.speed * 0.46))
        };
        let mut step = a.foot(ankle, phase + offset, 0.56, 0.087 + 0.049 * self.run);
        let (w, c, f) = (self.prepare, self.cast, self.finish);
        let air = if leap { self.lift } else { 0. };
        let mut curl = 0.;
        if leap {
            step = step * (1. - air) + vec3(0., 0.45, 0.24 * q) * air;
            curl = -0.46 * q * air;
        } else if swipe {
            step += vec3(
                -0.13 * w + 0.27 * f,
                0.39 * w + 0.28 * c - 0.20 * f,
                0.14 * w + 0.388 * c - 0.305 * f,
            );
            curl = -0.51 * w + 0.17 * c;
        } else {
            step.z += q * (0.043 * w + 0.092 * c - 0.062 * f);
        }
        step.y += a.ground_at(ankle + step) * (1. - air);
        let paw = Joint::ID.bend(ankle, rx(curl)).slide(step);
        self.leg([3 + i, 7 + i, 11 + i], spine, hip, knee, ankle, -Z * q, paw);
    }
}
