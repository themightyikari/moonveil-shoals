// Verify against live, generated swimmers. No fabricated target or direct damage.
fn line_review(p: &mut Pilot, r: &mut Render, out: &wgpu::Texture) -> Result<(), String> {
    let seed = world::active().seed;
    p.book.current.drift = false;
    p.workshop.camp.first = true;
    p.hud = true;
    let (_, _, sites) = borough::survey(0, 5).ok_or("Missing fighters guild")?;
    let bench = sites.iter().find(|v| v.k == 26).ok_or("No guild bench")?;
    p.cam.eye = bench.p + Vec3::Y * 1.5;
    p.workshop.tides[0] = 1;
    p.workshop.bag.stone = 2;
    p.workshop.rig_harpoon(false, p.cam)?;
    let mut frames = 0;
    let mut captures = 0;
    let mut shark = false;
    let mut bony = false;
    for site in habitat::sites()
        .into_iter()
        .chain([vec3(39., -20., 51.), vec3(63., -4.4, -48.)])
    {
        p.cam.motion = Default::default();
        p.cam.float = false;
        p.cam.look(site, site + Vec3::X);
        r.ensure(p.cam)?;
        let command = r.draw(p.cam, &gfx::view(out), false);
        let _ = review::readback(&r.gpu, command, out);
        r.check()?;
        for predator in [false, true] {
            if if predator { shark } else { bony } {
                continue;
            }
            let Some((id, cam)) = quarry::review_view(p.cam, predator) else {
                continue;
            };
            if cam.eye.y > -0.33 {
                continue;
            }
            p.cam = cam;
            let who = quarry::name(id);
            p.workshop.controls = Default::default();
            p.workshop.controls.lock = Some(id);
            p.workshop.controls.kind = tactics::Kind::Wild;
            let initial = p.workshop.bones;
            let mut hits = 0;
            while !quarry::retired(id) && hits < 5 {
                p.queue_strike();
                for _ in 0..115 {
                    p.attack_tick(1. / 60.);
                    let _ = p.workshop.tick_line(1. / 60., cam);
                    frames += 1;
                }
                check(!p.workshop.harpoon.busy(), "Line didn't return")?;
                hits += 1;
            }
            let reward = p.workshop.bones - initial;
            eprintln!("LINE seed={seed} {who} hits={hits} bones={reward}");
            if predator && quarry::retired(id) {
                check(hits > 1 && reward == 0, "Shark balance")?;
                shark = true
            }
            if reward > 0 {
                bony = true
            }
            captures += 1;
        }
        if bony && shark {
            break;
        }
    }
    check(bony, "No bone collected from a live school")?;
    check(shark, "Could not land a large predator")?;
    let count = p.workshop.bones;
    let saved = p.workshop.save();
    p.workshop.load(&saved);
    check(
        p.workshop.bones == count && !p.workshop.harpoon.busy(),
        "Line duplicated on reload",
    )?;
    eprintln!("LINE PASS seed={seed} encounters={captures} frames={frames} bones={count}");
    Ok(())
}
