// The motion curves live in metres, cycles and seconds. Walking and running
// share a clock based on the distance the player actually travelled, including
// collision response. The leg that is supporting weight travels backwards
// in local space at the same speed as the hips travel forward.
#[derive(Clone, Copy)]
struct Stride {
    radius: f32,
    stance: f32,
    sprint: f32,
}
impl Stride {
    fn at(speed: f32) -> Self {
        let jog = ease((speed - 1.63) / 1.51);
        let sprint = ease((speed - 3.85) / 5.75);
        // At a normal 3.7 m/s this is a relaxed run of about 170 steps
        // per minute. The two periods of flight grow as the stride opens.
        let radius = 0.189 + 0.196 * ease(speed / 1.55) + 0.038 * sprint;
        let cycles = 0.99 + 0.34 * jog + 0.035 * speed + 0.32 * sprint;
        let stance = (2. * radius * cycles / speed.max(0.1)).clamp(0.166, 0.593);
        Self {
            radius,
            stance,
            sprint: jog * 0.71 + sprint * 0.29,
        }
    }
    fn advance(self, distance: f32) -> f32 {
        distance * PI * self.stance / self.radius
    }
    fn hip(self, phase: f32) -> f32 {
        // Walking sinks into a double support. Running sinks when the whole
        // weight crosses a planted foot, then rises in flight.
        let cycle = phase * 2.;
        let walk = -0.029 * (cycle - 0.47).cos() - 0.022;
        let run = -0.059 * (cycle - self.stance * TAU).cos() - 0.021;
        walk + (run - walk) * self.sprint
    }
    fn ankle(self, phase: f32) -> (f32, f32, f32) {
        let t = (phase / TAU).rem_euclid(1.);
        let speed = 2. * self.radius / self.stance;
        if t < self.stance {
            let u = t / self.stance;
            let heel = 1. - ease(u / 0.27);
            let toe = ease((u - 0.65) / 0.35);
            let pitch = (0.24 - 0.095 * self.sprint) * heel - (0.51 + 0.19 * self.sprint) * toe;
            // Rotate about the point of contact, rather than sinking the toe
            // through the floor as the boot rolls onto the ball of the foot.
            let height = 0.075 * pitch.sin().max(0.) + 0.181 * (-pitch.sin()).max(0.)
                - 0.087 * (1. - pitch.cos());
            return (self.radius - speed * t, height, pitch);
        }
        let u = (t - self.stance) / (1. - self.stance);
        let arc = (u * PI).sin();
        let back = (1. - ease((u - 0.14) / 0.55)) * arc;
        let heel = ease((u - 0.57) / 0.37);
        let forward = self.radius * (2. * ease(u) - 1.)
            + 0.067 * ease((u - 0.66) / 0.22) * (1. - ease((u - 0.88) / 0.12))
            - (0.082 + 0.254 * self.sprint) * back;
        let height = (0.077 + 0.024 * self.sprint) * (1. - ease(u / 0.76))
            + (0.076 + 0.31 * self.sprint) * arc * arc * (1. - ease((u - 0.21) / 0.54))
            + (0.019 + 0.125 * self.sprint) * arc * arc
            + 0.016 * heel;
        let pitch = -(0.51 + 0.19 * self.sprint) * (1. - heel) - 0.51 * back
            + (0.24 - 0.095 * self.sprint) * heel;
        (forward, height, pitch)
    }
}
// Under the surface the swimmer makes a quiet paired pull, glides with
// arms extended, then pulls the heels up before pushing off. The surface
// crawl uses alternating catches and a flutter kick. Interpolate the poses
// across the waterline without reversing the clock for either arm.
fn periodic(keys: &[Vec3], phase: f32) -> Vec3 {
    let f = phase.rem_euclid(TAU) * keys.len() as f32 / TAU;
    let t = f.fract();
    let k = |i: usize| keys[(f as usize + i) % keys.len()];
    let (a, b, c, d) = (k(keys.len() - 1), k(0), k(1), k(2));
    b + 0.5 * t * ((c - a) + t * ((2. * a - 5. * b + 4. * c - d) + t * (-a + 3. * b - 3. * c + d)))
}
fn dive_reach(phase: f32, side: f32) -> Vec3 {
    // The forearms spread from streamline into a high elbow catch, pull
    // beneath the chest, then recover together in front of the face.
    const PATH: [Vec3; 12] = [
        vec3(-0.12, 0.614, -0.074),
        vec3(-0.123, 0.612, -0.072),
        vec3(-0.106, 0.615, -0.094),
        vec3(-0.04, 0.592, -0.15),
        vec3(0.184, 0.51, -0.231),
        vec3(0.372, 0.29, -0.319),
        vec3(0.414, -0.018, -0.334),
        vec3(0.252, -0.248, -0.328),
        vec3(0.102, -0.238, -0.315),
        vec3(0.043, 0.026, -0.333),
        vec3(-0.063, 0.317, -0.252),
        vec3(-0.118, 0.523, -0.154),
    ];
    periodic(&PATH, phase) * vec3(side, 1., 1.)
}
fn dive_foot(phase: f32, side: f32) -> Vec3 {
    const PATH: [Vec3; 10] = [
        vec3(0.31, -0.717, 0.248),
        vec3(0.143, -0.816, 0.074),
        vec3(0.108, -0.836, -0.024),
        vec3(0.109, -0.834, -0.038),
        vec3(0.121, -0.829, -0.014),
        vec3(0.131, -0.811, 0.039),
        vec3(0.145, -0.743, 0.169),
        vec3(0.17, -0.577, 0.282),
        vec3(0.223, -0.439, 0.305),
        vec3(0.345, -0.528, 0.305),
    ];
    periodic(&PATH, phase) * vec3(side, 1., 1.)
}
fn water_reach(phase: f32, side: f32, moving: f32, dive: f32) -> Vec3 {
    let crawl = swim_reach(phase + if side < 0. { PI } else { 0. }, side, moving);
    let u = dive * moving;
    let target = dive_reach(phase, side);
    // Opposed wrists cannot be blended through the shoulder. Route the
    // change of stroke outward on the pulling side of the elbow plane.
    let opposition = 1. - ease((crawl.dot(target) + 0.295) / 0.35);
    let bridge = 4. * u * (1. - u) * opposition;
    let palm = crawl.lerp(target, u) + vec3(0.29 * side, 0., -0.25) * bridge;
    palm.clamp_length_max(0.634)
}

#[cfg(test)]
mod motion_checks {
    use super::*;
    #[test]
    fn cadence_and_stance_ground_speed() {
        for speed in [0.81, 1.48, 2.27, 3.7, 6.3, 10.] {
            let pace = Stride::at(speed);
            let frequency = pace.advance(speed) / TAU;
            eprintln!("gait {speed}m/s {frequency} cycles/s");
            assert!((0.55..=2.08).contains(&frequency));
            let mut last = pace.ankle(0.);
            let mut worst = 0f32;
            for i in 1..=720 {
                let phase = i as f32 * TAU / 720.;
                let next = pace.ankle(phase);
                if phase < pace.stance * TAU {
                    let x = speed * phase / (frequency * TAU) + next.0;
                    assert!((x - pace.radius).abs() < 0.0001);
                }
                worst = worst.max((next.1 - last.1).abs());
                last = next;
            }
            eprintln!("max height diff {worst}");
            assert!(worst < 0.014);
        }
    }
    #[test]
    fn crossed_waterline_keeps_the_elbow_and_hand_continuous() {
        let mut worst = 0f32;
        let mut where_at = (0., 0., 0., 0.);
        for side in [-1., 1.] {
            for speed in 0..=10 {
                let run = speed as f32 * 0.1;
                for crossing in 0..=30 {
                    let dive = crossing as f32 / 30.;
                    let mut prev = None;
                    for k in 0..=360 {
                        let phase = k as f32 * TAU / 360.;
                        let palm = water_reach(phase, side, run, dive);
                        let elbow = joint(Vec3::ZERO, palm, elbow_hint(side, 1., 0.), 0.315, 0.331);
                        if let Some(e) = prev {
                            let jump = elbow.distance(e);
                            if jump > worst {
                                worst = jump;
                                where_at = (side, run, dive, phase)
                            }
                        }
                        prev = Some(elbow);
                    }
                }
            }
        }
        eprintln!("Largest one degree jump {worst} at {where_at:?}");
        assert!(worst < 0.021);
    }
}
