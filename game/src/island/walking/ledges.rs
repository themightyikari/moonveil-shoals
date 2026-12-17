//! Reproduce a measured jump from local ground onto an actual mesh face.
//! Used by native capture and the opt-in multi-seed test only.
use super::*;

fn pass(start: Camera, goal: Vec3, hz: u32) -> Option<(Camera, Camera)> {
    let mut c = start;
    let travel = (goal - start.eye).with_y(0.);
    let dt = 1. / hz as f32;
    let mut velocity = Vec3::ZERO;
    let initial = goal.y - start.eye.y + EYE;
    let mut apex = start.eye.y;
    let mut peak = 0.;
    let mut reached = 0.;
    for frame in 0..hz {
        let t = ((frame + 1) as f32 * dt / 0.53).min(1.);
        let step = travel * (t - reached);
        reached = t;
        c.t += dt;
        advance(
            &mut c,
            step,
            dt,
            if frame == 0 { 1. } else { 0. },
            &[],
            &mut velocity,
        );
        if !c.motion.foot || !c.eye.is_finite() {
            return None;
        }
        if c.eye.y > apex {
            apex = c.eye.y;
            peak = c.motion.fall;
        }
    }
    let foot = c.eye - Vec3::Y * EYE;
    if peak < 0.
        || apex - start.eye.y < 0.79
        || initial < 0.31
        || c.motion.fall != 0.
        || foot.distance(goal) > 0.13
        || !valid(c)
        || (foot.y - terrain::footing(c.eye)).abs() > 0.003
        || foot.y - terrain::walking_height(c.eye) < 0.30
    {
        return None;
    }
    let landed = c;
    // Return along the same path. Remaining in air after leaving the lip
    // used to turn the failed vertical trial into false grounded state.
    for frame in 0..hz {
        c.t += dt;
        advance(
            &mut c,
            if frame < hz / 2 {
                -travel / (hz / 2) as f32
            } else {
                Vec3::ZERO
            },
            dt,
            0.,
            &[],
            &mut velocity,
        );
    }
    if !c.motion.foot || !valid(c) || c.motion.fall != 0. || c.eye.distance(start.eye) > 0.24 {
        return None;
    }
    Some((landed, c))
}
pub(in crate::island) fn boulder_review(base: Camera) -> Result<(Camera, Camera), String> {
    let sites = terrain::ledges();
    for &goal in &sites {
        let top = goal + Vec3::Y * EYE;
        if goal.y - terrain::walking_height(top) < 0.33
            || (terrain::footing(top) - goal.y).abs() > 0.012
            || !room(top)
        {
            continue;
        }
        for i in 0..12 {
            let a = i as f32 * std::f32::consts::TAU / 12.;
            let dir = vec3(a.sin(), 0., -a.cos());
            for distance in [1.58, 1.22, 1.92, 0.99] {
                let point = top - dir * distance;
                let height = terrain::footing(point);
                let rise = goal.y - height;
                if height < 0.04 || !(0.34..=0.805).contains(&rise) {
                    continue;
                }
                let mut start = base;
                start.eye = point.with_y(height + EYE);
                start.motion = Default::default();
                start.float = false;
                start.motion.foot = true;
                start.yaw = a;
                start.pitch = -0.285;
                start.fov = 65.;
                if !valid(start) {
                    continue;
                }
                let Some((landed, _)) = pass(start, goal, 60) else {
                    continue;
                };
                if ![30, 120]
                    .into_iter()
                    .all(|hz| pass(start, goal, hz).is_some())
                {
                    continue;
                }
                let support = goal.y - terrain::walking_height(top);
                eprintln!("LEDGE PASS seed {} rise={rise:.3} m rock={support:.3} m approach={:?} top={goal:?} jump land stand descend @30/60/120Hz",world::active().seed,start.eye);
                return Ok((start, landed));
            }
        }
    }
    Err(format!(
        "No returnable rock jump in {} elevated support samples",
        sites.len()
    ))
}
#[test]
#[ignore = "constructs three complete worlds and replaces the active seed"]
fn boulder_roundtrips() {
    let saved = world::active();
    for seed in [405, 408, 693417] {
        world::activate(world::Spec {
            seed,
            ..world::DEFAULT
        });
        let (_, landed) = boulder_review(Camera::new()).unwrap();
        assert!(landed.motion.foot && landed.motion.fall == 0.);
    }
    world::activate(saved)
}
