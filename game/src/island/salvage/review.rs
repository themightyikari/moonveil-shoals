//! Integration pass for the offscreen workshop runner. The camera, models,
//! combat clock, inventory transfer and saved parcels all use gameplay paths.
use super::*;

pub(in crate::island) fn review_cycle(
    c: Camera,
    mut capture: impl FnMut(Camera, &str) -> Result<(), String>,
) -> Result<(), String> {
    let prior = save();
    let result = encounter(c, &mut capture);
    load(&prior);
    result
}
fn collect(c: Camera, plant: bool) -> Result<(u32, u32, u32), String> {
    // Nearby shell drifts are valid manual pickups, too.
    for _ in 0..128 {
        let Some(parcel) = take(c, false) else { break };
        if if plant {
            parcel.0 > 0
        } else {
            parcel.1 > 0 && parcel.2 > 0
        } {
            return Ok(parcel);
        }
    }
    Err(if plant {
        "Missing kelp parcel"
    } else {
        "Missing crab parcel"
    }
    .into())
}
fn encounter(
    c: Camera,
    capture: &mut impl FnMut(Camera, &str) -> Result<(), String>,
) -> Result<(), String> {
    let counts = count();
    eprintln!(
        "REEF SITES   {} crustaceans   {} kelp beds   {} shells",
        counts.0, counts.1, counts.2
    );
    let mut crab = focus(c, false).ok_or("No local crab within the loaded reef")?;
    let mut plant = focus(c, true).ok_or("No local kelp within the loaded reef")?;
    capture(crab, "40-crab")?;
    let id = acquire(crab).ok_or("No local crab remained in view")?;
    let (target, _, _) = tracked(id, crab).ok_or("Crab tracking failed")?;
    let hit = strike(crab, Some(id), 0).ok_or("No local crab in reach")?;
    if !tracked(id, crab).is_some_and(|t| t.1 > 0. && t.1 < 1.) {
        return Err("Expected a wounded crustacean".into());
    }
    let wounds = save();
    load(&wounds);
    if wounds != save() {
        return Err("Lost a wounded animal on reload".into());
    }
    // Enter its space to trigger a defensive display and then pull back.
    let mut close = crab;
    let ray = (crab.eye - target).normalize();
    let mut display = false;
    for distance in [1.12, 0.93, 0.78, 0.66] {
        let p = target + ray * distance;
        if p.y >= -0.2
            || !terrain::safe(p)
            || !clearance::swimmable(p, 0.29)
            || !construction::swimmable(p)
        {
            continue;
        }
        close.look(p, target - Y * 0.058);
        for _ in 0..21 {
            tick(1. / 60., close);
            close.t += 1. / 60.;
        }
        display = tracked(id, close).is_some_and(|t| t.2);
        if display {
            break;
        }
    }
    if !display {
        close = crab;
    }
    capture(close, "41-claws")?;
    if display {
        for _ in 0..48 {
            tick(1. / 60., close);
            close.t += 1. / 60.;
            if hunt::snapping(id) {
                capture(close, "41b-lunge")?;
                break;
            }
        }
    }
    for _ in 0..24 {
        tick(1. / 60., crab);
        crab.t += 1. / 60.;
    }
    for combo in 1..=2 {
        if tracked(id, crab).is_none() {
            break;
        }
        strike(crab, Some(id), combo).ok_or("Crab escaped a tracked attack")?;
    }
    if tracked(id, crab).is_some() {
        return Err("Defeated crab still targeted".into());
    }
    tick(0.18, crab);
    crab.t += 0.18;
    capture(crab, "42-shell")?;
    load(&save());
    let meat = collect(crab, false)?;
    load(&save());
    if tracked(id, crab).is_some() {
        return Err("Crab respawned after collection".into());
    }
    // The requested camera may be across a tile boundary. The callback
    // also settles the stream, ensuring the freshly uploaded bed is used.
    plant.t = crab.t;
    capture(plant, "43-kelp")?;
    let stem = BOOK
        .with_borrow(|b| b.target(plant, None, false).map(|(_, s, _)| s.clone()))
        .ok_or("No local kelp in reach")?;
    let bed = bed_view(plant, &stem);
    capture(bed, "43b-bed")?;
    let cut = strike(plant, None, 0).ok_or("No local kelp in reach")?;
    if !cut.starts_with("Kelp cut") {
        return Err("No local kelp clear of other targets".into());
    }
    tick(0.21, plant);
    plant.t += 0.21;
    capture(plant, "44-fronds")?;
    load(&save());
    let leaf = collect(plant, true)?;
    let end = save();
    load(&end);
    if save() != end {
        return Err("Reef collection did not survive reload".into());
    }
    capture(bed, "44b-holdfast")?;
    renewal_check(plant, bed, &stem, crab, id, capture)?;
    eprintln!("REEF PASS   seed {}   {hit}   warning {display}   {} shell, {} meat, {} kelp   at {:?} and {:?}",world::active().seed,meat.1,meat.2,leaf.0,crab.eye,plant.eye);
    Ok(())
}

// Observe growth from outside the camera contact radius. Keep one
// consistent angle and wave phase for every stage of the same plant.
fn bed_view(c: Camera, s: &Site) -> Camera {
    let Kind::Kelp { guide } = s.kind else {
        return c;
    };
    let h = (guide[1].y - s.p.y).max(0.5);
    let centre = s.p.lerp(guide[0], 0.90);
    let distance = (h * 1.06).clamp(3.65, 8.);
    let toward = (c.eye - centre).with_y(0.).normalize_or_zero();
    let side = toward.cross(Y);
    let bottom = s.p.lerp(guide[0], 0.21);
    for i in 0..12 {
        let (sin, cos) = (i as f32 * 2.40).sin_cos();
        let at = centre + (toward * cos + side * sin) * distance + Y * (distance * 0.26);
        if at.y >= -0.70
            || !terrain::safe(at)
            || !clearance::swimmable(at, 0.35)
            || !construction::swimmable(at)
            || !hunt::visible(at, centre)
            || !hunt::visible(at, bottom)
        {
            continue;
        }
        let mut view = c;
        view.look(at, centre);
        return view;
    }
    c
}
fn renewal_check(
    plant: Camera,
    bed: Camera,
    stem: &Site,
    crab: Camera,
    id: u64,
    capture: &mut impl FnMut(Camera, &str) -> Result<(), String>,
) -> Result<(), String> {
    let grow = renewal::delay(stem.id);
    let return_time = renewal::delay(id);
    rest(grow * 0.65, plant);
    let partial = save();
    load(&partial);
    if partial != save() || BOOK.with_borrow(|b| b.intact(stem.id) || b.intact(id)) {
        return Err("Harvest timer jumped across a save".into());
    }
    capture(bed, "47-kelp-nursery")?;
    rest(grow * 0.36, plant);
    if !BOOK.with_borrow(|b| b.intact(stem.id) && !b.intact(id)) {
        return Err("Watched kelp was not ready at maturity".into());
    }

    // Rest beside the burrow. Even a long sleep must not put the diver
    // inside a hostile animal. Then leave the recovery site and come back.
    capture(crab, "47-burrow")?;
    rest(return_time, crab);
    if BOOK.with_borrow(|b| b.intact(id)) {
        return Err("Crab appeared beside diver".into());
    }
    let mut away = crab;
    away.eye += vec3(196., 0., 170.);
    rest(1., away);
    load(&save());
    if BOOK.with_borrow(|b| {
        [id, stem.id].iter().any(|i| {
            b.ledger.contains_key(i) || b.elapsed.contains_key(i) || b.wounds.contains_key(i)
        })
    }) {
        return Err("An old catch or injury survived renewal".into());
    }
    capture(bed, "48b-canopy")?;
    capture(plant, "48-kelp-restored")?;
    if !BOOK.with_borrow(|b| {
        b.target(plant, None, false)
            .is_some_and(|(_, s, _)| s.id == stem.id)
    }) {
        return Err("Kelp did not return at its original cut".into());
    }
    capture(crab, "49-crab-restored")?;
    if !tracked(id, crab).is_some_and(|(_, hp, warning)| hp == 1. && !warning) {
        return Err("Recovered crab missing or wounded".into());
    }
    eprintln!("RENEWAL PASS seed {}   kelp {grow}s   crustacean {return_time}s   no duplicate loot, full health",world::active().seed);
    Ok(())
}
