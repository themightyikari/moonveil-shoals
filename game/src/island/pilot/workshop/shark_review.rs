// Keep sample time fixed across hit frames so removal is distinguishable
// from an animal simply swimming out of the shot.
fn shark_check(p: &mut Pilot, r: &mut Render, out: &wgpu::Texture) -> Result<(), String> {
    use crate::island::quarry;
    p.workshop.open = true;
    p.workshop.camp.first = true;
    p.workshop.controls = Default::default();
    p.workshop.choose(36, p.cam);
    p.book.current.drift = false;
    p.hud = true;
    p.pad.active = true;
    let mut chosen = None;
    let mut backup = None;
    let sites = habitat::sites();
    for start in [
        vec3(39., -20., 51.),
        vec3(63., -4.4, -48.),
        sites[3],
        sites[5],
        sites[4],
        sites[0],
    ] {
        p.cam.motion = Default::default();
        p.cam.float = false;
        p.cam.look(start, start + Vec3::X);
        r.ensure(p.cam)?;
        let command = r.draw(p.cam, &gfx::view(out), false);
        let _ = review::readback(&r.gpu, command, out);
        r.check()?;
        if let Some(view) = quarry::review_view(p.cam, true) {
            chosen = Some(view);
            break;
        }
        if backup.is_none() {
            backup = quarry::review_view(p.cam, false)
        }
    }
    let (id, cam) = chosen
        .or(backup)
        .ok_or("No live marine animals in the hunt review")?;
    p.cam = cam;
    p.workshop.actor.tick(0.08, p.cam);
    shot(p, r, out, "77-hunt-approach", false)?;
    let name = quarry::name(id);
    let seed = world::active().seed;
    let profile = if chosen.is_some() {
        "shark"
    } else {
        "fallback swimmer"
    };
    eprintln!(
        "HUNT {profile} seed {seed} {name} id={id} at {:?}",
        p.cam.eye
    );
    check(
        quarry::in_frame(id),
        "Selected swimmer missing after approach",
    )?;
    p.target();
    check(
        p.workshop.controls.lock == Some(id) && p.workshop.controls.kind == tactics::Kind::Wild,
        "Could not lock on to the swimming target",
    )?;
    shot(p, r, out, "78-hunt-lock", true)?;
    let mut hits = 0;
    while let Some((_, hp, _)) = quarry::tracked(id, p.cam) {
        check(hits < 12, "Swimmer did not die")?;
        if p.workshop.controls.stamina<30. {p.workshop.controls.stamina=100.}
        p.queue_strike();
        check(
            p.workshop.controls.attack > 0.,
            "No underwater attack queued",
        )?;
        for _ in 0..70 {
            p.attack_tick(1. / 60.);
            p.workshop.actor.tick(1. / 60., p.cam);
            if p.workshop.controls.attack <= 0. {
                break;
            }
        }
        check(
            quarry::tracked(id, p.cam).map_or(true, |t| t.1 < hp),
            "Attack did not wound the swimming target",
        )?;
        hits += 1;
    }
    check(
        quarry::retired(id),
        "Fatal hit failed to retire the swimmer",
    )?;
    shot(p, r, out, "79-hunt-drop", false)?;
    check(
        !quarry::in_frame(id),
        "Dead animal still in the school after the draw",
    )?;
    let old = p.workshop.herd.meat;
    let save = p.workshop.save();
    quarry::load(&save["quarry"]);
    shot(p, r, out, "80-hunt-restored", false)?;
    check(
        !quarry::in_frame(id) && quarry::retired(id),
        "Target returned after reload",
    )?;
    let _ = p.workshop.gather(p.cam, false);
    let gain = p.workshop.herd.meat.saturating_sub(old);
    check(
        gain > 0 && quarry::take(p.cam, false).is_none(),
        "Missing or duplicate meat drop",
    )?;
    quarry::advance(710.);
    shot(p, r, out, "81-hunt-renewed", false)?;
    check(
        !quarry::retired(id) && quarry::in_frame(id),
        "Missing swimmer after repopulation",
    )?;
    eprintln!("HUNT PASS {profile} seed {seed} {name} {hits} hits, removed, reload, +{gain} meat, respawn");
    Ok(())
}
