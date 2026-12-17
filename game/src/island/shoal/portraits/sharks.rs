//! A dead predator leaves the flock and targeting list immediately.
//! Finish the roll using its final rendered skin, including the last
//! tail stroke and jaw opening, without keeping a simulated animal alive.
use super::{FishInstance, HashMap};
use crate::island::quarry::{shark_pose, SharkPose};
use crate::util::smoothstep;
use std::f32::consts::PI;

pub(super) struct Frame {
    slot: usize,
    source: FishInstance,
    previous: FishInstance,
    active: bool,
}

fn rotate(a: &mut FishInstance, pitch: f32, roll: f32) {
    let (s, c) = pitch.sin_cos();
    let (sr, cr) = roll.sin_cos();
    for row in [&mut a.m0, &mut a.m1, &mut a.m2] {
        let [front, up, right, _] = *row;
        let lifted = up * c - front * s;
        row[0] = front * c + up * s;
        row[1] = lifted * cr + right * sr;
        row[2] = right * cr - lifted * sr;
    }
}

fn replay(a: &mut FishInstance, previous: &FishInstance) {
    a.last = [previous.m0, previous.m1, previous.m2, previous.swim];
    a.bite[1] = previous.bite[0];
    a.life[1] = previous.life[0];
}

fn react(a: &mut FishInstance, motion: SharkPose, side: f32) {
    let hurt = smoothstep(1., 0.75, motion.hurt) * smoothstep(0., 0.75, motion.hurt);
    let mut pitch = hurt * 0.12;
    let mut bank = hurt * 0.47;
    let mut bend = -0.18 * hurt;
    a.tint[0] += 0.62 * hurt;
    a.swim[1] = a.swim[1].max(hurt);
    if let Some((age, spent)) = motion.attack {
        // Coil until aim locks, accelerate through the bite, then bank
        // away on the same side as the avoidance turn in quarry::helm.
        let wind = smoothstep(0., 0.58, age) * (1. - smoothstep(0.58, 0.72, age));
        let bite = if spent {
            0.
        } else {
            smoothstep(0.58, 0.69, age) * (1. - smoothstep(1.20, 1.31, age))
        };
        let turn = (if spent {
            smoothstep(0.69, 0.94, age)
        } else {
            smoothstep(1.29, 1.52, age)
        }) * (1. - smoothstep(1.52, 2.25, age));
        a.bite[0] = if spent { 0.024 } else { a.bite[0].max(bite) };
        a.swim[1] = a.swim[1].max(0.72 * wind + bite).min(1.);
        bend += 0.155 * wind - 0.111 * turn;
        bank += 0.24 * wind - 0.52 * turn;
        pitch += 0.066 * wind - 0.04 * bite;
    }
    a.swim[2] = (a.swim[2] + side * bend).clamp(-0.34, 0.34);
    rotate(a, pitch, side * bank);
}

pub(super) fn pose(
    frames: &mut HashMap<u64, Frame>,
    key: u64,
    slot: usize,
    actor: &mut FishInstance,
    history: bool,
) {
    let side = if crate::island::world::mix(key) & 1 == 1 {
        1.
    } else {
        -1.
    };
    react(actor, shark_pose(key), side);
    if let Some(old) = frames.get(&key).filter(|_| history) {
        replay(actor, &old.previous);
    }
    frames.insert(
        key,
        Frame {
            source: *actor,
            previous: *actor,
            slot,
            active: true,
        },
    );
}

fn fall(source: FishInstance, t: f32) -> FishInstance {
    let mut a = source;
    let side = if a.swim[2] > 0. { 1. } else { -1. };
    let roll = smoothstep(0.02, 0.81, t);
    let settle = smoothstep(0.48, 1., t);
    let twitch = (t * PI * 4.).sin() * (1. - t).powi(3);
    rotate(
        &mut a,
        0.14 * twitch - 0.21 * roll,
        side * (2.27 * roll - 0.18 * settle),
    );
    a.m1[3] -= 0.51 * settle;
    a.swim[0] += 2.9 * (1. - (1. - t).powi(3));
    a.swim[1] *= 1. - roll;
    a.swim[2] *= 1. - roll;
    a.bite[0] = a.bite[0] * (1. - roll) + 0.135 * roll;
    a.life[0] *= 1. - roll;
    for value in &mut a.tint[..3] {
        *value *= 1. - 0.83 * settle;
    }
    a
}

pub(super) fn finish(frames: &mut HashMap<u64, Frame>, lists: &mut [Vec<FishInstance>]) {
    frames.retain(|&key, frame| {
        if std::mem::take(&mut frame.active) {
            return true;
        }
        let Some(t) = shark_pose(key).fall else {
            return false;
        };
        let mut actor = fall(frame.source, t);
        replay(&mut actor, &frame.previous);
        frame.previous = actor;
        lists[frame.slot].push(actor);
        true
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::{Mat3, Vec3};

    #[test]
    fn roll_keeps_body_length_and_contact_closes_jaws() {
        let original = FishInstance::new(Vec3::ZERO, Vec3::X, Vec3::Y, 4., [0.3; 4], [1.; 4]);
        let mut actor = original;
        for spent in [false, true] {
            let motion = SharkPose {
                attack: Some((0.73, spent)),
                ..Default::default()
            };
            react(&mut actor, motion, 1.);
            assert_eq!(actor.bite[0] < 0.1, spent);
        }
        let late = fall(original, 0.85);
        let basis = Mat3::from_cols(
            Vec3::from_slice(&late.m0),
            Vec3::from_slice(&late.m1),
            Vec3::from_slice(&late.m2),
        );
        assert!((basis.determinant() - 64.).abs() < 0.001);
        assert!(late.m1[1] < 0. && late.m1[3] < 0.);
    }
}
