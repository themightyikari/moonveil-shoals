impl WindowState {
    pub(in crate::island::pilot) fn check_cradle_keys(&mut self) -> Result<(), String> {
        if !self.smoke || std::env::var_os("MOONVEIL_WORLD_DIR").is_none() {
            return Err("Use a temporary world directory".into());
        }
        use crate::island::awakening as sh;
        let p = &mut self.ctrl;
        check(
            sh::active() && sh::in_pod(p.cam) && !p.book.current.drift,
            "Incorrect fresh start",
        )?;
        let dt = 1. / 60.;
        let start = p.cam.eye;
        p.key(K::KeyW, true, &self.w);
        for _ in 0..30 {
            p.tick(dt, &self.render.blocks)
        }
        p.key(K::KeyW, false, &self.w);
        check(p.cam.eye.distance(start) < 0.02, "Latch did not hold")?;
        p.key(K::KeyE, true, &self.w);
        p.key(K::KeyE, false, &self.w);
        check(sh::memory().open, "E did not release the cradle")?;
        let mut seconds = 0.;
        for (key, dest, axis) in [
            (K::KeyW, sh::at(0., 0., -10.5).z, 2),
            (K::Space, 0., 1),
            (K::KeyC, -3.1, 1),
            (K::KeyW, sh::at(0., 0., -4.2).z, 2),
            (K::Space, 0., 1),
        ] {
            p.key(key, true, &self.w);
            let sign = if key == K::KeyC { -1. } else { 1. };
            for _ in 0..240 {
                if (p.cam.eye[axis] - dest) * sign >= 0. {
                    break;
                }
                p.tick(dt, &self.render.blocks);
                seconds += dt;
            }
            p.key(key, false, &self.w);
            eprintln!("Key {key:?} {:?} goal {dest}", p.cam.eye);
            check((p.cam.eye[axis] - dest) * sign >= 0., "Swim interrupted")?;
        }
        check(seconds < 44. * 0.65, "First swim exceeded air budget")?;
        eprintln!(
            "AWAKENING KEYS PASS seed={} swim={seconds:.2}s",
            world::active().seed
        );
        self.check_travel_input()?;
        let p=&mut self.ctrl;
        p.cam.float=false;
        p.cam.eye.y=-3.;
        p.cam.motion=Default::default();
        p.workshop.skills=skills::Skills::load(&json!({"air":0.001}));
        p.tick(dt,&self.render.blocks);
        check(p.workshop.herd.hp==0 && p.workshop.recovery.left>0.,"No drowning at zero air")?;
        for _ in 0..300 {
            if p.workshop.recovery.left<=0.{break}
            p.tick(dt,&self.render.blocks);
        }
        check(p.workshop.herd.hp>0 && !p.workshop.skills.out_of_air(),"No air on recovery")?;
        eprintln!("DROWNING PASS death, recovery, air refill");
        self.frame()?;
        self.render.check()
    }
}

fn awakening_review(p: &mut Pilot, r: &mut Render, out: &wgpu::Texture) -> Result<(), String> {
    use crate::island::awakening::{self as sh, at, Action as A};
    check(sh::active(), "Missing scenario")?;
    p.workshop.load(&p.book.current.settlement);
    r.sync_site(true);
    p.land_on_beach(r)?;
    p.restore(&r.blocks)?;
    p.hud = false;
    p.workshop.open = false;
    p.workshop.camp.first = true;
    weather::scene(&mut p.cam, world::active(), 1, 10.45, 28.);
    p.cam.sky.locked = true;
    p.cam.rain = 0.;
    p.cam.t = 88.;
    let start = p.cam;
    eprintln!(
        "AWAKE seed={} spawn={:?}, expected={:?}, safe={} floor={} roof={:?}",
        world::active().seed,
        p.cam.eye,
        sh::START,
        world::can_swim(p.cam, &r.blocks),
        terrain::floor(sh::START.x, sh::START.z),
        terrain::soffit(sh::START)
    );
    eprintln!(
        "SAMPLE spawn raw safe={} pass={} above={:?}",
        terrain::safe(sh::START),
        clearance::swimmable(sh::START, 0.17),
        terrain::soffit(at(1.85, 0., -10.25))
    );
    let view = |p: &mut Pilot, r: &mut Render, eye: Vec3, target: Vec3, name: &str| {
        p.cam = aim_from(start, eye, target);
        p.cam.motion.foot = eye.y > 1.;
        shot(p, r, out, name, false)
    };
    shot(p, r, out, "01-cradle", false)?;
    check(sh::action(p.cam) == Some(A::Wake), "Missing latch at spawn")?;
    p.interact();
    check(sh::memory().open, "Catch stuck")?;
    check(
        start.eye.distance(sh::START) < 0.02,
        "World recovery moved the player",
    )?;
    let mut diver = start;
    let mut blocked = vec![];
    let mut longest = 0f32;
    let mut segment = 0f32;
    for dest in [
        at(0., -3.37, -10.25),
        at(0., 0.19, -10.25),
        at(0., -3.24, -10.25),
        at(0., -3.24, -4.15),
        at(0., 0.18, -4.15),
    ] {
        if dest.y < 0. {
            diver.float = false;
        }
        let delta = dest - diver.eye;
        segment += delta.length();
        let n = (delta.length() / 0.05).ceil() as usize;
        for _ in 0..n {
            diver.t += 1. / 60.;
            diver.steer(delta / n as f32, &r.blocks, delta.y > 1.);
        }
        if diver.eye.distance(dest) > 0.55 {
            blocked.push((dest, diver.eye));
            diver.eye = dest;
        }
        if dest.y > 0. {
            longest = longest.max(segment);
            segment = 0.;
        }
    }
    eprintln!("SWIM longest={longest} m  blocked={blocked:?}");
    let dry = at(1.9, 0.24 + walking::EYE, -10.25);
    eprintln!(
        "DRY shelf={} room={} ",
        terrain::floor(dry.x, dry.z),
        walking::room(dry)
    );
    view(p, r, at(0., -3.6, -12.86), at(0., -1.5, -8.6), "02-seam")?;
    view(
        p,
        r,
        at(0., 0.38, -10.22),
        at(2.14, 0.63, -10.06),
        "03-bell",
    )?;
    view(p, r, at(-1., -2.54, -5.55), at(3., -1.12, -2.), "04-mouth")?;
    view(p, r, at(-6., 2.27, 7.4), at(9., 1.49, -1.5), "05-shore")?;
    view(p, r, at(4., 3.21, -0.53), at(13., 1.53, -2.), "06-court")?;
    view(p, r, at(7.36, 2.49, 1.44), sh::MENDER + Vec3::Y, "07-neri")?;
    p.interact();
    check(sh::memory().met, "Neri missing")?;
    p.interact();
    view(
        p,
        r,
        at(9.07, 2.5, -4.32),
        sh::LOCKER + vec3(-1.64, 1.18, 1.06),
        "08-locker",
    )?;
    p.interact();
    eprintln!("LOCKER {:?} {:?}", p.notice, p.workshop.bp_list());
    check(
        p.workshop
            .bp_list()
            .iter()
            .any(|plan| plan.starts_with("Reed locker")),
        "Missing blueprint",
    )?;
    let reach = at(6.31, 2.5, 1.38);
    view(p, r, reach, sh::BAY, "09-hatch")?;
    let wood = p.workshop.timber;
    p.interact();
    shot(p, r, out, "10-preview", false)?;
    p.interact();
    eprintln!(
        "FIT {} timber={} start={}",
        p.notice, p.workshop.timber, wood
    );
    check(
        sh::tile().is_some() && p.workshop.timber + 3 == wood,
        "No panel",
    )?;
    check(sh::pier_below(sh::BAY), "Panel lacks collision")?;
    shot(p, r, out, "11-repair", false)?;
    let saved = p.workshop.save();
    p.workshop.load(&saved);
    check(
        sh::tile().is_some() && sh::memory().open,
        "Missing panel after load",
    )?;
    p.interact();
    check(
        sh::tile().is_none() && p.workshop.timber == wood,
        "No refund",
    )?;
    p.workshop.open = false;
    check(!sh::pier_below(sh::BAY), "Ghost floor after removal")?;
    view(p, r, at(3.64, -1.66, 1.4), sh::RING, "12-chamber")?;
    let before = p.workshop.skills.prisms;
    for (i, n) in [(0, 1), (1, 3)] {
        let q = sh::RING + Vec3::X * (if i == 0 { -1.55 } else { 0.81 });
        p.cam = aim_from(start, q + vec3(0., 2.27, 0.86), q);
        p.cam.motion.foot = false;
        for _ in 0..n {
            check(sh::action(p.cam) == Some(A::Turn(i)), "Valve unreachable")?;
            p.interact();
        }
    }
    view(p, r, at(3.81, -3.01, 3.25), sh::RING, "13-resolved")?;
    let save = p.workshop.save();
    p.workshop.load(&save);
    p.interact();
    check(
        sh::memory().claimed && p.workshop.skills.prisms == before + 1,
        "Duplicate reward",
    )?;
    for (i, q) in sh::STOCK.into_iter().enumerate() {
        p.cam = aim_from(start, q + vec3(-1.36, 1.62, 0.), q);
        check(
            sh::action(p.cam) == Some(A::Take(i)),
            "Supply not reachable",
        )?;
        p.interact();
    }
    let w = &mut p.workshop;
    check(
        w.timber == wood + 10 && w.stock()[10] >= 8,
        "Salvage not in inventory",
    )?;
    let i = w
        .bp_list()
        .iter()
        .position(|a| a.starts_with("Reed locker"))
        .ok_or("No design")?;
    let q = at(0., 0.84, 13.6);
    let shore = aim_from(start, q + vec3(3.46, walking::EYE, 0.), q);
    w.equip_hammer(shore);
    let full = w.stock();
    for turn in 0..4 {
        w.bp_deposit(shore, i, turn)?;
        w.bp_cancel();
    }
    w.timber = 8;
    w.camp.meals[2] = 3;
    w.bp_deposit(shore, i, 1)?;
    let due = w.bp_deposit(shore, i, 1)?;
    eprintln!("BILL {due}");
    let mut slot = library::new(world::active(), "The Awakening".into(), shore);
    slot.drift = false;
    slot.home = start;
    slot.settlement = w.save();
    library::write(&mut slot)?;
    w.load(&library::load(&slot.id)?.settlement);
    check(w.bp_active().is_some(), "Project lost after disk save")?;
    w.bp_cancel();
    w.bp_cancel();
    check(w.timber == 8 && w.stock()[10] == 3, "Wrong partial refund")?;
    w.apply_stock(full);
    w.equip_hammer(shore);
    w.bp_deposit(shore, i, 1)?;
    w.bp_deposit(shore, i, 1)?;
    check(
        w.timber + 14 == full[0] && w.stock()[10] + 8 == full[10],
        "Locker bill mismatch",
    )?;
    slot.settlement = w.save();
    library::write(&mut slot)?;
    w.load(&library::load(&slot.id)?.settlement);
    check(
        sh::memory().claimed
            && sh::memory().loads == 7
            && sh::tile().is_none()
            && furnish::all().len() == 6,
        "Reloaded site incomplete",
    )?;
    view(
        p,
        r,
        q + vec3(5.82, 2.46, 2.73),
        q + Vec3::Y * 1.43,
        "14-copy",
    )?;
    check(
        blocked.is_empty() && longest < 44. * 0.65,
        "Air route failed",
    )?;
    check(walking::room(dry), "No dry shelf")?;
    eprintln!("AWAKENING PASS {}", world::active().seed);
    Ok(())
}
