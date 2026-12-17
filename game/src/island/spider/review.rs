//! Local hunt check uses the same lair, awareness and combat paths as a player.
//! Keep the caller's world intact even when a screenshot fails.
use super::*;

fn mark(c: Camera, id: u64) -> Result<Camera, String> {
    let h = WEB
        .with_borrow(|s| s.hunters.iter().find(|h| h.id == id).copied())
        .ok_or("no active Venomfang")?;
    let f = flat(c.eye - h.p);
    let angle = f.x.atan2(f.z);
    for r in [1.95, 1.62, 1.35, 2.25] {
        for step in 0..24 {
            let d = ((step + 1) / 2) as f32 * if step % 2 == 0 { 1. } else { -1. };
            let p = h.p + heading(angle + d * TAU / 24.) * r;
            let feet = p.with_y(if h.cave {
                terrain::floor(p.x, p.z)
            } else {
                terrain::rock_top(p.x, p.z)
            });
            if feet.y < 0.19 || (feet.y - h.p.y).abs() > 0.88 {
                continue;
            }
            let eye = feet + Y * EYE;
            let mut view = c;
            view.look(eye, h.center());
            view.eye = eye;
            view.float = false;
            view.motion.foot = true;
            view.fov = 60.;
            if walking::valid(view)
                && foragers::visible(eye, h.center())
                && foragers::visible(eye, h.p + Y * 0.38)
            {
                return Ok(view);
            }
        }
    }
    Err(format!("no melee approach at {:?}", h.p))
}

fn encounter(
    c: Camera,
    mut capture: impl FnMut(Camera, &str) -> Result<(), String>,
) -> Result<(), String> {
    let mut view = focus(c).ok_or("no valid Venomfang approach")?;
    let id = acquire(view).ok_or("Venomfang not visible")?;
    let (p, _, _) = tracked(id, view).ok_or("Venomfang lock failed")?;
    view.fov = (155. / p.distance(view.eye)).clamp(29., 56.);
    capture(view, "30-spider")?;
    let mut close = mark(view, id)?;
    let mut tell = false;
    for _ in 0..135 {
        close.t += 1. / 30.;
        tick(1. / 30., close, false, true);
        if near_pass(id, close)
            && WEB.with_borrow(|s| {
                s.hunters
                    .iter()
                    .any(|h| h.id == id && h.mode == Mode::Rear && h.left < 0.21)
            })
        {
            tell = true;
            break;
        }
    }
    if !tell {
        return Err("Venomfang did not commit to its attack".into());
    }
    capture(close, "31-fangs")?;
    // Pose each windup at the same eye for a side-by-side warning check.
    // Restore the unmodified encounter before resolving the real contact.
    let staged = WEB
        .with_borrow(|s| s.hunters.iter().find(|h| h.id == id).copied())
        .ok_or("Missing model")?;
    for (attack, label) in [
        (Attack::Sweep, "33-sweep"),
        (Attack::Bound, "34-bound"),
        (Attack::Bite, "35-bite"),
    ] {
        WEB.with_borrow_mut(|s| {
            let h = s.hunters.iter_mut().find(|h| h.id == id).unwrap();
            *h = staged;
            h.begin(attack, close.eye - h.p);
            h.left = 0.10;
        });
        let result = capture(close, label);
        WEB.with_borrow_mut(|s| *s.hunters.iter_mut().find(|h| h.id == id).unwrap() = staged);
        result?;
    }

    for combo in 0..3 {
        strike(close, Some(id), combo).ok_or("swing missed Venomfang")?;
        if combo == 0 {
            let (_, hp, _) = tracked(id, close).ok_or("Venomfang lost after stagger")?;
            if hp >= 1. || hp <= 0. || strike(close, Some(id), 0).is_some() {
                return Err("stagger or cooldown failed".into());
            }
        }
        for _ in 0..10 {
            close.t += 1. / 30.;
            tick(1. / 30., close, false, true);
        }
    }
    if tracked(id, close).is_some() {
        return Err("Venomfang survived".into());
    }
    let value = save();
    let payload = serde_json::to_vec(&value).map_err(|e| e.to_string())?;
    load(&serde_json::from_slice(&payload).map_err(|e| e.to_string())?);
    tick(0.03, close, false, true);
    if tracked(id, close).is_some() || prompt(close).is_none() {
        return Err("lost death or dropped silk on reload".into());
    }
    capture(close, "32-silk")?;
    if take(close, false) != Some((1, 2)) || take(close, false).is_some() {
        return Err("silk pickup mismatch".into());
    }
    rest(350.);
    tick(0.03, close, false, true);
    if !WEB.with_borrow(|s| s.hunters.iter().any(|h| h.id == id && h.hp == HP)) {
        return Err("rest did not repopulate lair".into());
    }
    eprintln!(
        "SPIDER PASS seed={} id={id:016x} p={p:?} tell stagger kill reload loot respawn",
        world::active().seed
    );
    Ok(())
}

pub(in crate::island) fn review(
    c: Camera,
    capture: impl FnMut(Camera, &str) -> Result<(), String>,
) -> Result<(), String> {
    let old = WEB.with_borrow_mut(std::mem::take);
    let result = encounter(c, capture);
    WEB.with_borrow_mut(|s| *s = old);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn venomfang_side_roll_escapes_bite() {
        let mut h = Hunter::new(ID, Vec3::ZERO, Y, false);
        for yaw in [0., 1.1, -2.16, 2.9] {
            h.yaw = yaw;
            let d = heading(yaw);
            assert!(h.in_lane(d));
            assert!(!h.in_lane(-d));
            assert!(!h.in_lane(d + Y.cross(d) * 0.95));
            assert!(!h.in_lane(d + Y * 1.62));
        }
    }
    #[test]
    fn venomfang_save_validates_and_ages_nests() {
        let old = WEB.with_borrow_mut(std::mem::take);
        load(
            &json!({"vacant":[[ID,150.],[ID+1,-1.],[34,83.]],"hurt":[[ID,[3,99.]],[ID+2,[4,15.]]],"silk":[[ID,[12.,6.,4.]]]}),
        );
        let written = save();
        load(&written);
        WEB.with_borrow_mut(|s| {
            assert_eq!(s.vacant.len(), 1);
            assert_eq!(s.injured.len(), 1);
            s.age(20.);
            assert!(s.injured.is_empty());
            assert_eq!(s.vacant[&ID], 130.);
            s.age(132.);
            assert!(s.vacant.is_empty());
            assert_eq!(s.drops[&ID], vec3(12., 6., 4.));
            *s = old;
        })
    }
}
