//! Exercise the same aim, chop, save, pickup and rendering paths used
//! while playing. The test runner supplies a private temporary world.
use super::*;

pub(in crate::island) fn review_crop((tree, cut): &mut (Tree, Cut)) -> Result<(), String> {
    let mut f = Forest {
        trees: vec![tree.clone()],
        ..Default::default()
    };
    f.cuts.insert(tree.id, *cut);
    for _ in 0..180 {
        fall::physics(&mut f, 1. / 30., terrain::rock_top);
    }
    *cut = f.cuts[&tree.id];
    if cut.moving() || !cut.whole() {
        return Err("Planted tree failed to settle".into());
    }
    for part in [Part::Stem, Part::Log(0), Part::Log(1)] {
        cut.chop(part, tree.root);
        if cut.hits_on(part) != 1 {
            return Err("Incorrect planted cut".into());
        }
        cut.chop(part, tree.root);
    }
    Ok(())
}

fn looking(mut c: Camera, eye: Vec3, at: Vec3) -> Camera {
    let d = (at - eye).normalize_or(-Vec3::Z);
    c.eye = eye;
    c.yaw = d.x.atan2(-d.z);
    c.pitch = d.y.asin();
    c.float = false;
    c.motion.foot = true;
    c
}

fn side_view(c: Camera, t: &Tree, cut: Cut, whole: bool) -> Camera {
    let a = cut.section(t, 0).mid();
    let b = cut.section(t, 1).mid();
    let center = if whole {
        cut.stem(t).mid()
    } else {
        a.lerp(b, 0.5) + Y * 0.18
    };
    let across = cut.dir().cross(Y);
    let distance = if whole {
        t.h * 0.68
    } else {
        a.distance(b) * 0.95 + 0.7
    };
    let mut best = (f32::MAX, c);
    for sign in [-1., 1.] {
        for drift in [0., -0.54, 0.49] {
            let eye = center + (across * sign + cut.dir() * drift) * distance.max(2.31);
            let floor = terrain::rock_top(eye.x, eye.z);
            let eye = eye.with_y((center.y + 1.48 + 0.28 * distance).max(floor + 1.52));
            if !terrain::safe(eye) || !unobstructed(eye, center + Y * 0.14, 0.52) {
                continue;
            }
            let cost = (eye.y - center.y) + drift.abs();
            if cost < best.0 {
                best = (cost, looking(c, eye, center));
            }
        }
    }
    best.1
}

fn viewpoint(c: Camera, t: &Tree, part: Part, cut: Cut) -> Result<Camera, String> {
    let seg = if let Part::Log(i) = part {
        cut.section(t, i)
    } else {
        cut.stem(t)
    };
    let f = FOREST.read().unwrap();
    for frac in [0.5, 0.17, 0.73, 0.06, 0.92] {
        let at = seg.a.lerp(seg.b, frac) + Y * 0.11;
        for i in 0..12 {
            let a = i as f32 * TAU / 12.;
            let mut eye = at + vec3(a.sin(), 0., a.cos()) * 1.63;
            eye.y = terrain::rock_top(eye.x, eye.z).max(0.) + 1.62;
            if !terrain::safe(eye) {
                continue;
            }
            let cam = looking(c, eye, at);
            if aimed(&f, cam).is_some_and(|a| a.part == part && a.source(&f).0.id == t.id) {
                return Ok(cam);
            }
        }
    }
    Err(format!("Cannot reach tree {:?} at {:?}", part, seg.mid()))
}

pub(in crate::island) fn review_harvest(
    c: Camera,
    mut capture: impl FnMut(Camera, &'static str) -> Result<(), String>,
) -> Result<u32, String> {
    if std::env::var_os("MOONVEIL_WORLD_DIR").is_none() {
        return Err("Use an isolated world for log tests".into());
    }
    for _ in 0..240 {
        if advance(1. / 30.) != 0 {
            return Err("Tree paid before pickup".into());
        }
    }
    let (t, cut) = {
        let f = FOREST.read().unwrap();
        f.trees
            .iter()
            .filter_map(|t| {
                let cut = *f.cuts.get(&t.id)?;
                (f.fallen(t) && cut.generation == 0 && cut.whole() && !cut.moving())
                    .then_some((t.clone(), cut))
            })
            .min_by(|(a, _), (b, _)| {
                a.root
                    .distance_squared(c.eye)
                    .total_cmp(&b.root.distance_squared(c.eye))
            })
            .ok_or("No intact fallen tree")?
    };
    let current = || FOREST.read().unwrap().cuts[&t.id];
    let frame = |c: Camera, cut: Cut, whole: bool| side_view(c, &t, cut, whole);
    capture(frame(c, cut, true), "33-grounded")?;
    for part in [Part::Stem, Part::Log(0), Part::Log(1)] {
        let cam = viewpoint(c, &t, part, current())?;
        for n in 1..=2 {
            let (wood, note) = hit(cam, false);
            if wood != 0 || current().hits_on(part) != n {
                return Err(format!("Wrong cut on {part:?}: {note}"));
            }
            let journal = save();
            load(&journal);
            if save() != journal {
                return Err("Reload changed a split".into());
            }
        }
        if part == Part::Stem {
            capture(frame(c, current(), false), "34-sections")?;
        }
    }
    capture(frame(c, current(), false), "35-bundles")?;
    let mut earned = 0;
    for i in 0..2 {
        if !current().ready(i) {
            continue;
        }
        let q = current().bundle(&t, i);
        let mut found = false;
        for j in 0..12 {
            let a = j as f32 * TAU / 12.;
            let p = q + vec3(a.cos(), 0., a.sin()) * 0.62;
            let eye = p.with_y(terrain::rock_top(p.x, p.z).max(0.) + 1.62);
            if !terrain::safe(eye) {
                continue;
            }
            let cam = looking(c, eye, q);
            if pickup_hint(cam).is_none() {
                continue;
            }
            let wood = pickup(cam, i != 0);
            if wood == 0 {
                continue;
            }
            earned += wood;
            found = true;
            let journal = save();
            load(&journal);
            if save() != journal {
                return Err("Partial wood pickup changed on reload".into());
            }
            break;
        }
        if !found {
            return Err(format!("No pickup near {:?}", q));
        }
    }
    if !current().collected() || earned != cut.portion(&t, 0) + cut.portion(&t, 1) {
        return Err(format!("Incorrect wood yield {earned}"));
    }
    eprintln!(
        "TIMBER HARVEST PASS seed {}   {earned} wood after manual and automatic pickups",
        world::active().seed
    );
    Ok(earned)
}
