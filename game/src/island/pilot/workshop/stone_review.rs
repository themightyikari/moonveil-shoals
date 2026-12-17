// Native checks run only in the isolated --workshop-check review.
fn stone_check(p: &mut Pilot, r: &mut Render, out: &wgpu::Texture) -> Result<(), String> {
    let mut base = p.cam;
    base.sky.hour = 11.45;
    base.sky.locked = true;
    base.rain = 0.;
    let seed = world::active().seed;
    p.workshop.camp.first = true;
    p.cam = base;
    p.open_bag(3, 8);
    p.stone_choice(8);
    let first = p.workshop.stone.clone();
    p.stone_choice(8);
    check(
        p.workshop.stone == first && p.workshop.bag.stone == 6,
        "Duplicate survey kit",
    )?;
    p.workshop.bag.notice.clear();
    p.desk.focus = 9;
    shot(p, r, out, "70-stonework", true)?;
    p.stone_choice(9);
    let cam = p.cam;
    check(
        p.desk.sheet.is_none() && cam.motion.foot && p.workshop.tool == 248,
        "Cave shortcut failed",
    )?;
    let rot = p.workshop.turn;
    let (landing, issue) = routes::plan(cam, 248, rot, 5);
    if let Some(e) = issue {
        return Err(format!("Cave entrance blocked {e}"));
    }
    let up = Vec3::Y;
    let n = landing.side();
    let side = up.cross(n);
    let origin = landing.p + up * 0.2;
    let eye = origin + up * walking::EYE;
    let wide = aim_from(cam, cam.eye, origin + n * 1.85 + up * 0.98);
    p.cam = wide;
    p.workshop.open = false;
    shot(p, r, out, "71-before", false)?;
    p.cam = cam;
    p.workshop.open = true;
    review_bench(&mut p.workshop, cam, side * 9.);
    p.sheet(Some(dashboard::Sheet::Plans));
    shot(p, r, out, "72-landing", true)?;
    p.sheet(None);
    p.workshop.use_at(cam)?;
    check(
        routes::all().contains(&landing),
        "Landing moved after preview",
    )?;
    let walk = aim_from(cam, eye, origin + n * 1.1);
    p.workshop.choose(252, walk);
    p.workshop.turn = rot;
    p.workshop.snap = rot + 1;
    p.workshop.use_at(walk).map_err(|e| format!("Stair {e}"))?;
    let step = routes::all()[1];
    let high = step.p + up * 1.60;
    let cam2 = aim_from(cam, eye, high + n * 1.42 - up * 0.04);
    p.workshop.choose(250, cam2);
    p.workshop.turn = rot;
    p.workshop.snap = rot + 1;
    p.workshop.use_at(cam2).map_err(|e| format!("Grate {e}"))?;
    let grate = routes::all()[2];
    check(
        grate.k == 250 && step.k == 252 && p.workshop.stone.goods == [2, 2, 2, 2],
        "Incorrect crossing purchase",
    )?;
    let mut lamp = None;
    for x in [-1.18, 1.18] {
        let look = aim_from(cam, eye, origin + side * x + n * 0.95);
        p.workshop.choose(245, look);
        p.workshop.turn = rot;
        if p.workshop.use_at(look).is_ok() {
            lamp = routes::all().last().copied();
            break;
        }
    }
    let lamp = lamp.ok_or("No valid spot for a passage light")?;
    let point = lamp.lamp().ok_or("No lamp emitter")?;
    check(stone::light(eye) == Some(point), "Missing ward")?;
    let face = aim_from(cam, eye, point);
    p.cam = face;
    p.interact();
    check(stone::light(eye).is_none(), "Lamp switch failed")?;
    p.workshop.open = false;
    p.cam = wide;
    shot(p, r, out, "73-dark", false)?;
    p.cam = face;
    p.interact();
    check(stone::light(eye) == Some(point), "Lamp stayed off")?;
    p.cam = wide;
    shot(p, r, out, "74-lit", false)?;
    p.cam = aim_from(cam, eye - n * 0.93 + side * 0.44, high + n * 0.75);
    shot(p, r, out, "75-step", false)?;
    p.cam = aim_from(
        cam,
        grate.p + up * 1.82 + n * 0.7,
        origin + n * 1.2 + up * 0.38,
    );
    shot(p, r, out, "76-return", false)?;
    p.cam = cam;
    p.workshop.choose(253, cam);
    let saved = p.workshop.save();
    p.write_current_world()?;
    let record = library::load(&p.book.current.id)?;
    let island = atoll::islands(seed)[0];
    p.cam = caverns::view(cam, island, 7);
    check(p.cam.eye.y < 0., "Expected a submerged passage")?;
    shot(p, r, out, "77-wet", false)?;
    p.workshop.load(&record.settlement);
    check(
        saved == p.workshop.save() && p.workshop.tool == 253,
        "Lost the route or supplies on reload",
    )?;
    p.open_bag(3, 10);
    p.stone_choice(10);
    check(
        p.cam.eye.distance(eye) < 1.1 && p.workshop.tool == 41 && walking::valid(p.cam),
        "Revisit from underwater failed",
    )?;
    p.cam = wide;
    p.workshop.open = false;
    p.workshop.rebuild = true;
    shot(p, r, out, "78-restored", false)?;
    // A rejected removal must not generate a second set of materials.
    p.workshop.dismantle_masonry(lamp)?;
    let saved = p.workshop.stone.clone();
    check(
        p.workshop.dismantle_masonry(lamp).is_err() && saved == p.workshop.stone,
        "Lamp refunded twice",
    )?;
    eprintln!("STONE PASS seed {seed}  {:?}  lamp {:?}  stair {:?}  grate {:?}, saved and restored after submerged revisit",landing.p,point,step.p,grate.p);
    routes::crossing(cam)?;
    // Place a kiln by the grating, fire brick, smelt with the old iron
    // recipe and press fittings using only materials in this temporary save.
    let rim = grate.p + up * 0.20;
    let stand = aim_from(cam, rim + up * walking::EYE - n * 1.34, rim + n * 0.56);
    p.workshop.equip_hammer(stand);
    p.workshop.choose(222, stand);
    p.workshop.turn = (rot + 2) % 4;
    p.workshop
        .use_at(stand)
        .map_err(|e| format!("Kiln on grate {e}"))?;
    let mill = routes::all().last().copied().ok_or("Missing kiln")?;
    check(
        mill.k == 222 && p.workshop.bag.stations(stand.eye)[2],
        "Kiln is out of reach",
    )?;
    p.cam = aim_from(cam, eye - n * 0.38, grate.p + up * 0.87);
    shot(p, r, out, "79-kiln", false)?;
    p.cam = aim_from(cam, high + up * 1.41 - n * 0.22, grate.p + up * 1.0);
    shot(p, r, out, "80-fired", false)?;
    let w = &mut p.workshop;
    w.bag.stone = 8;
    for _ in 0..2 {
        w.bag.craft(0, stand.eye, &mut w.timber)?;
    }
    w.bag.craft(2, stand.eye, &mut w.timber)?;
    w.stone.craft(0, &mut w.bag, stand.eye)?;
    w.stone.craft(1, &mut w.bag, stand.eye)?;
    let brick = w.stone.goods[2];
    let metal = w.stone.goods[3];
    w.stone.craft(2, &mut w.bag, stand.eye)?;
    w.stone.craft(3, &mut w.bag, stand.eye)?;
    check(
        w.stone.goods[2] == brick + 4
            && w.stone.goods[3] == metal + 4
            && w.bag.stone == 0
            && w.bag.ingots == 0,
        "Kiln yield",
    )?;
    let before = w.stone.clone();
    check(
        w.stone.craft(2, &mut w.bag, stand.eye).is_err() && w.stone == before,
        "Crafted without stone",
    )?;
    eprintln!("KILN PASS seed {seed} charcoal, legacy smelting, cut stone, 4 brick, 4 fittings");
    Ok(())
}
