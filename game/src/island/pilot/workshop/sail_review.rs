// Real renderer, pilot, input and file-backed world. Only used with an isolated world directory.
fn sail_check(p: &mut Pilot, r: &mut Render, out: &wgpu::Texture) -> Result<(), String> {
    let seed = world::active().seed;
    let mut base = p.cam;
    base.sky.locked = true;
    base.sky.hour = 14.25;
    base.rain = 0.;
    p.cam = base;
    p.hud = true;
    p.workshop.open = false;
    p.workshop.camp.first = true;
    p.open_bag(4, 0);
    shot(p, r, out, "80-sailing", true)?;
    p.sailing_choice(0);
    let id = p
        .workshop
        .sea
        .trial
        .ok_or_else(|| format!("No passage. {}", p.workshop.bag.notice))?;
    let cutter = *p
        .workshop
        .sea
        .helm()
        .ok_or("Trial failed to board cutter")?;
    check(cutter.k == 265 && cutter.id == id, "Wrong trial boat")?;
    let stock = p.workshop.stock();
    p.sea_action(K::KeyI);
    check(
        p.desk.sheet == Some(dashboard::Sheet::Cargo),
        "No cargo menu at helm",
    )?;
    p.cargo_transfer(0, 0);
    p.cargo_transfer(2, 2);
    let b = *p.workshop.sea.helm().unwrap();
    check(
        b.cargo[0] == 1 && b.tool == Some(34) && p.workshop.timber + 1 == stock[0],
        "Tool or log missing",
    )?;
    check(
        p.workshop
            .sea
            .fleet
            .can_add(id, b.capacity(), p.cam)
            .is_err(),
        "Overloaded boat",
    )?;
    p.desk.tab = 2;
    p.desk.focus = 2;
    shot(p, r, out, "81-rack", true)?;
    p.sheet(None);
    p.expiry = 0.;
    p.keys.insert(K::KeyW);
    for _ in 0..105 {
        p.tick(1. / 30., &r.blocks);
    }
    p.keys.clear();
    let moving = *p.workshop.sea.helm().unwrap();
    check(
        moving.p.distance(cutter.p) > 1.,
        "Normal controls failed to drive cutter",
    )?;
    shot(p, r, out, "82-course", true)?;
    p.workshop
        .sea
        .fleet
        .tick(&mut p.cam, 0.016, 0., 0., vec2(1.26, -0.19), false);
    shot(p, r, out, "83-cutter", false)?;
    weather::scene(&mut p.cam, world::active(), 1, 18.23, 85.);
    p.workshop
        .sea
        .fleet
        .tick(&mut p.cam, 0.016, 0., 0., vec2(0.86, -0.045), false);
    shot(p, r, out, "84-evening", false)?;
    // Complete this exact trip on normal input. The extra full-load
    // simulation below exercises the low-tide limit and buoy attachment.
    p.cam = base;
    p.workshop.sea.fleet.resume(&mut p.cam);
    let target = p.workshop.sea.outbound.unwrap();
    let film = std::env::args().any(|s| s == "--film-sailing");
    let mut count = 0usize;
    let mut prev = Vec2::ZERO;
    for frame in 0..1800 {
        let current = *p.workshop.sea.helm().unwrap();
        let left = (target - current.p).dot(cutter.forward());
        if left > current.speed * 0.76 + 0.9 {
            p.keys.insert(K::KeyW);
        } else {
            p.keys.remove(&K::KeyW);
        }
        if film && frame < 300 {
            // Pan back to the helm using the normal free-look path.
            let u = frame as f32 / 300.;
            let angle = vec2(
                1.8 * (1. + (u * std::f32::consts::PI).cos()) * 0.5,
                0.19 * (1. - u),
            );
            p.workshop.sea.look = angle - prev;
            prev = angle;
        }
        p.tick(1. / 30., &r.blocks);
        if film && frame < 300 {
            shot(p, r, out, &format!("crossing-{frame:04}"), false)?;
            count += 1;
        }
        if left < 2. && current.speed < 1.0 {
            break;
        }
    }
    p.keys.clear();
    let history = p.workshop.sea.log_summary();
    check(history.contains("Trips 1 "), "Log missed the far shore")?;
    p.sea_action(K::Space);
    check(
        p.workshop.sea.helm().unwrap().moor.is_some(),
        "Could not drop anchor",
    )?;
    p.expiry = 0.;
    shot(p, r, out, "84-arrival", true)?;
    p.open_bag(4, 0);
    shot(p, r, out, "84-record", true)?;
    p.sailing_choice(0);
    check(
        p.workshop.sea.destination == p.workshop.sea.origin && p.desk.sheet.is_none(),
        "Did not set the return course",
    )?;
    eprintln!("ROUTE PASS seed {seed}. {history}. Recorded {count} frames.");
    p.write_current_world()?;
    let record = library::load(&p.book.current.id)?;
    p.book.current = record;
    p.workshop.load(&p.book.current.settlement);
    p.restore(&r.blocks)?;
    let restored = p.workshop.sea.helm().ok_or("Lost helm on world load")?;
    check(
        restored.cargo == b.cargo && restored.tool == Some(34) && restored.id == id,
        "Missing cargo on disk",
    )?;
    check(p.workshop.sea.log_summary() == history, "Lost trip log")?;
    p.cargo_open();
    p.cargo_transfer(2, 2);
    p.cargo_transfer(0, 1);
    p.cargo_transfer(0, 1);
    check(
        p.workshop.stock() == stock && p.workshop.sea.helm().unwrap().load() == 0,
        "Unloading changed stores",
    )?;
    p.sheet(None);
    p.first_voyage()?;
    check(
        p.workshop.sea.fleet.boats.len() == 1,
        "Trial cloned the cutter",
    )?;
    eprintln!("CARGO PASS seed {seed}, sailing input, saved world, tool rack, cargo conservation, overload, recall");
    p.workshop.sea = Default::default();
    voyage::review::crossing(base)?;
    for (k, label) in [
        (261, "85-canoe"),
        (262, "86-punt"),
        (263, "87-skiff"),
        (264, "88-freight"),
    ] {
        p.cam = base;
        p.workshop.sea = Default::default();
        let fleet = &mut p.workshop.sea.fleet;
        let hull = fleet.starter(p.cam, k).ok_or("No slipway")?;
        let id = if k == 261 {
            let site = (hull.p - hull.forward() * 5.).with_y(0.54);
            let aimed = aim_from(p.cam, site, hull.p);
            review_bench(&mut p.workshop, aimed, -hull.forward() * 10.);
            p.workshop.choose(k, aimed);
            let stock = p.workshop.timber;
            p.workshop.use_at(aimed)?;
            check(stock - p.workshop.timber == 6, "Canoe cost")?;
            let boat = p.workshop.sea.fleet.boats[0];
            p.cam = aim_from(
                aimed,
                (boat.p + boat.forward().cross(Vec3::Y) * 1.85).with_y(0.55),
                boat.p,
            );
            p.interact();
            check(
                p.workshop.sea.sailing(),
                "Could not board canoe from the water",
            )?;
            eprintln!("CANOE PASS seed {seed} launched with six logs, boarded from water");
            boat.id
        } else {
            fleet.launch(hull, p.cam)?
        };
        let fleet = &mut p.workshop.sea.fleet;
        fleet.recall(id, &mut p.cam)?;
        for _ in 0..40 {
            p.cam.t += 1. / 30.;
            fleet.tick(&mut p.cam, 1. / 30., 1., 0., Vec2::ZERO, false);
        }
        fleet.tick(&mut p.cam, 1. / 30., 0., 0., vec2(1.95, -0.13), false);
        shot(p, r, out, label, false)?;
    }
    p.workshop.sea = Default::default();
    p.workshop.camp.first = true;
    p.cam = harbor::test_dock(base)?;
    p.workshop.rebuild = true;
    shot(p, r, out, "89-harbor", false)?;
    weather::scene(&mut p.cam, world::active(), 1, 18.7, 85.);
    shot(p, r, out, "89-lantern", false)?;
    harbor::load(&Value::Null);
    p.workshop.rebuild = true;
    p.workshop.camp.first = true;
    fishery::review(base, |c, label| {
        p.cam = c;
        shot(p, r, out, label, false)
    })?;
    eprintln!("SEAFARING PASS seed {seed}");
    Ok(())
}
