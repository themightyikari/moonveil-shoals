//! Find a dry cavern from the generated island frames. The in-game shortcut
//! and native workshop pass share the same crosshair and collision queries.
use super::*;

fn extension(first: Entry) -> Option<(Entry, Entry)> {
    let v = first.site;
    let n = v.side();
    let stair = Site { k: 252, ..v }.join(n, v)?;
    let grate = Site { k: 250, ..v }.join(n, stair)?;
    let mut list = read().clone();
    list.push(first);
    let step = placement::check(stair, &list).ok()?;
    list.push(step);
    Some((step, placement::check(grate, &list).ok()?))
}
fn search(c: Camera, long: bool) -> Option<(Camera, u8)> {
    if world::active().generator < 10 {
        return None;
    }
    for m in atoll::islands(world::active().seed) {
        for k in [4, 3, 5, 1, 0, 2] {
            for along in [0., 4., -4., 7., -7.] {
                let p = caverns::spine(m, k, along, 0.);
                let p = p.with_y(terrain::floor(p.x, p.z));
                if p.y < 0.3 || !terrain::soffit(p).is_some_and(|y| y > p.y + 2.3) {
                    continue;
                }
                let mut dirs = SIDES;
                dirs.sort_by(|a, b| b.dot(m.b).abs().total_cmp(&a.dot(m.b).abs()));
                for n in dirs {
                    let rot = SIDES.iter().position(|&v| v == n)? as u8;
                    let q = p - n * 3.3;
                    let eye = q.with_y(terrain::floor(q.x, q.z) + walking::EYE);
                    if eye.y < walking::EYE || terrain::soffit(eye).is_none() {
                        continue;
                    }
                    let mut cam = c;
                    cam.look(eye, p);
                    cam.eye = eye;
                    cam.float = false;
                    cam.motion = Default::default();
                    cam.motion.foot = true;
                    if !walking::valid(cam) {
                        continue;
                    }
                    let (s, reason) = plan(cam, 248, rot, 5);
                    if reason.is_some() || s.p.distance(p) > 1.1 {
                        continue;
                    }
                    if long && extension(placement::measure(s)).is_none() {
                        continue;
                    }
                    return Some((cam, rot));
                }
            }
        }
    }
    None
}
pub(in crate::island) fn cave_test(c: Camera) -> Option<(Camera, u8)> {
    search(c, true).or_else(|| search(c, false))
}

// Prove the soil brush really changed the adjacent bank. Check the same
// bearings before, during and after the edit, then restore the test journal.
fn patch_bank(base: Site, route: &[Entry]) -> Result<(), String> {
    use terrain::digging as soil;
    if !construction::protects(base.p, soil::RADIUS) {
        return Err("Unprotected landing".into());
    }
    // The ground below the intact cave roof cannot be dug. Find the
    // nearest loose bank beyond the roof on this generated island.
    for metres in [
        4.6, 5.5, 6.6, 8., 10., 12., 14., 16., 19., 22., 26., 30., 35., 42.,
    ] {
        let a = base.side();
        let b = base.right();
        for n in [
            -a,
            b,
            -b,
            a,
            (a + b).normalize(),
            (a - b).normalize(),
            (-a + b).normalize(),
            (-a - b).normalize(),
        ] {
            let q = base.p + n * metres;
            let p = q.with_y(terrain::floor(q.x, q.z));
            if p.y < 0.05
                || construction::protects(p, soil::RADIUS)
                || logging::protects(p, soil::RADIUS)
            {
                continue;
            }
            let saved = soil::save();
            let mut changed = false;
            for tool in [soil::Tool::Dig, soil::Tool::Raise] {
                if soil::apply(p, tool).is_ok() {
                    changed = true;
                    break;
                }
            }
            if !changed {
                continue;
            }
            let dy = terrain::floor(q.x, q.z) - p.y;
            recheck();
            let stable = *read() == route;
            soil::load(&saved);
            recheck();
            if !stable || *read() != route || soil::save() != saved {
                return Err(
                    "Adjacent brush shifted landing supports or failed to restore terrain".into(),
                );
            }
            if dy.abs() < 0.01 {
                continue;
            }
            eprintln!("BANK PASS  seed {}  brush {metres:.1} m  center delta {dy:.3} m  all contacts stable",world::active().seed);
            return Ok(());
        }
    }
    Err("Couldn't find an editable patch near the landing".into())
}

fn wet_lamp(c: Camera) -> Result<(), String> {
    use crate::island::hearth;
    for m in atoll::islands(world::active().seed) {
        for k in 6..12 {
            let dive = caverns::view(c, m, k);
            for side in [0., 1.3, -1.3, 2.2, -2.2] {
                for along in [0., 1., -1., 2., -2.] {
                    let p = caverns::spine(m, k, along, side);
                    let mut wet = dive;
                    wet.look(dive.eye, p.with_y(terrain::floor(p.x, p.z)));
                    wet.float = false;
                    let (s, issue) = plan(wet, 245, 0, 5);
                    if issue.is_some() || s.p.y > -2. || terrain::soffit(s.p).is_none() {
                        continue;
                    }
                    place(s)?;
                    let spot = s.lamp().ok_or("Submerged lamp has no center")?;
                    let led = |cam| {
                        hearth::draw(&mut Mesh::default(), cam, &[]);
                        hearth::lights()
                            .into_iter()
                            .any(|l| l[3] > 2. && vec3(l[0], l[1], l[2]).distance(spot) < 0.01)
                    };
                    if !led(wet) {
                        return Err("Light missing at submerged glass".into());
                    }
                    let snapshot = save();
                    toggle(s, dive.eye)?;
                    if led(wet) {
                        return Err("Light remained after closing underwater cap".into());
                    }
                    load(&snapshot);
                    if !led(wet) || nearest_light(dive.eye) != Some(spot) {
                        return Err("Cold lamp moved on reload".into());
                    }
                    remove(s)?;
                    if led(wet) {
                        return Err("Dismantled glowpot still lit".into());
                    }
                    eprintln!("WET LAMP PASS seed {}  {}  {:.2} m below datum  cap and position survive reload",world::active().seed,caverns::SITES[k],-spot.y);
                    return Ok(());
                }
            }
        }
    }
    Err("Couldn't fit a sealed lamp under the submerged arch".into())
}
fn run(c: Camera) -> Result<(), String> {
    let (cam, rot) = search(c, true).ok_or("No clear stair and grating run beneath a vault")?;
    let (base, issue) = plan(cam, 248, rot, 5);
    if let Some(e) = issue {
        return Err(e.into());
    }
    let (step, grate) = extension(placement::measure(base)).ok_or("No supported continuation")?;
    let n = base.side();
    place(base)?;
    let mut walker = cam;
    let start = base.p.with_y(base.top() + walking::EYE);
    walker.look(start, start + n * 1.1 - UP * walking::EYE);
    walker.eye = start;
    walker.float = false;
    walker.motion = Default::default();
    walker.motion.foot = true;
    let (built, issue) = plan(walker, 252, rot, rot + 1);
    if built != step.site || issue.is_some() {
        return Err(format!(
            "Stone stair join {issue:?} at {built:?} expected {:?}",
            step.site
        ));
    }
    place(built)?;
    let high = step.site.p.with_y(step.site.top());
    walker.look(start, high + n * 1.42 - UP * 0.04);
    walker.eye = start;
    walker.float = false;
    walker.motion = Default::default();
    walker.motion.foot = true;
    let (top, issue) = plan(walker, 250, rot, rot + 1);
    if top != grate.site || issue.is_some() {
        return Err(format!(
            "Chasm grating join {issue:?} at {top:?} expected {:?}",
            grate.site
        ));
    }
    place(top)?;
    let original = read().clone();
    let v = save();
    load(&v);
    if *read() != original || save() != v {
        return Err("Support contacts changed on reload".into());
    }
    if !protects(base.p, terrain::digging::RADIUS) {
        return Err("Exposed landing footing".into());
    }
    patch_bank(base, &original)?;
    wet_lamp(c)?;
    if *read() != original {
        return Err("Support contacts changed after underwater visit".into());
    }
    let mut v = Vec3::ZERO;
    for leg in [n, -n] {
        for _ in 0..160 {
            walking::advance(&mut walker, leg * 0.04, 1. / 60., 0., &[], &mut v);
            if !walker.motion.foot || !walking::valid(walker) {
                return Err(format!("Lost headroom at {:?}", walker.eye));
            }
        }
        let goal = if leg == n {
            top.p.with_y(top.top() + walking::EYE)
        } else {
            start
        };
        if walker.eye.distance(goal) > 0.15 {
            return Err(format!(
                "Walk stopped at {:?} en route to {goal:?}",
                walker.eye
            ));
        }
    }
    eprintln!(
        "CROSSING PASS seed {}  landing {:?} stair {:?} grate {:?} 12.8 m walked, contacts stable",
        world::active().seed,
        base.p,
        built.p,
        top.p
    );
    Ok(())
}
pub(in crate::island) fn crossing(c: Camera) -> Result<(), String> {
    let initial = std::mem::take(&mut *write());
    let result = run(c);
    *write() = initial;
    result
}
