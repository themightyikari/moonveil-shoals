// Native in-engine review. Only used with an isolated save directory.
fn hunt_check(p: &mut Pilot, r: &mut Render, out: &wgpu::Texture) -> Result<(), String> {
    let base = p.cam;
    p.book.current.drift = false;
    p.workshop.open = false;
    p.workshop.camp.first = false;
    p.cam = shore(base).ok_or("No beach")?;
    let land = p.cam;
    p.workshop.actor.tick(0.05, p.cam);
    shot(p, r, out, "01-castaway", false)?;
    let observe = |p: &mut Pilot, r: &mut Render, c: Camera, name: &str| -> Result<(), String> {
        r.ensure(c)?;
        p.update_tools(r, c, true);
        let cmd = r.draw(c, &gfx::view(out), false);
        let bytes = review::readback(&r.gpu, cmd, out);
        gfx::renderer::save_png(
            Path::new(&format!("{name}.png")),
            out.width(),
            out.height(),
            &bytes,
        )?;
        r.check()
    };
    let point = land.eye - Vec3::Y * 0.70;
    let fwd = land.dir().with_y(0.).normalize_or_zero();
    let side = fwd.cross(Vec3::Y);
    let front = aim_from(land, point + fwd * 1.68 + side * 0.78, point);
    observe(p, r, front, "02-coast")?;
    if std::env::args().any(|s| s == "--gait-film") {
        let mut chosen = None;
        'route: for n in 0..120 {
            let a = n as f32 * 2.4;
            let side = vec3(a.cos(), 0., a.sin());
            let mut trial = aim_from(land, land.eye, land.eye + side);
            let mut vel = side * 2.4;
            let mut ok = true;
            for _ in 0..72 {
                let old = trial.eye;
                walking::advance(&mut trial, side * 0.08, 1. / 30., 0., &r.blocks, &mut vel);
                if !trial.motion.foot
                    || (trial.eye - old).dot(side) < 0.052
                    || (trial.eye - old).y.abs() > 0.065
                {
                    ok = false;
                    break;
                }
            }
            if ok {
                chosen = Some(side);
                break 'route;
            }
        }
        let side = chosen.ok_or("Need clear 5.8 m lane for gait film")?;
        let fwd = Vec3::Y.cross(side);
        let mut vel = side * 2.4;
        p.cam = aim_from(land, land.eye, land.eye + side);
        p.workshop.actor = Default::default();
        for frame in 0..72 {
            let before = p.cam.eye;
            let delta = side * 0.08;
            p.cam.t += 1. / 30.;
            walking::advance(&mut p.cam, delta, 1. / 30., 0., &r.blocks, &mut vel);
            if before.distance(p.cam.eye) < 0.002 {
                eprintln!("GAIT blocked {frame}");
            }
            p.workshop.actor.tick(1. / 30., p.cam);
            let mid = p.cam.eye - Vec3::Y * 0.72;
            let view = aim_from(land, mid + fwd * 2.1 + side * 0.96, mid);
            observe(p, r, view, &format!("walk-{frame:04}"))?;
        }
    }
    let mut open = None;
    'find: for radius in [18., 33., 55., 95., 175.] {
        for i in 0..30 {
            let a = i as f32 * 2.4;
            let q = (land.eye + vec3(a.sin(), 0., a.cos()) * radius).with_y(-3.);
            let d = (land.eye - q).with_y(0.).normalize_or_zero();
            if (-4..=10).all(|j| {
                let t = q + d * j as f32;
                terrain::rock_top(t.x, t.z) < -6. && terrain::safe(t)
            }) {
                open = Some((q, d));
                break 'find;
            }
        }
    }
    let (q, d) = open.ok_or("No swim lane")?;
    p.cam = aim_from(land, q, q + d);
    p.cam.motion.foot = false;
    let movie = std::env::args().any(|s| s == "--stroke-film");
    for i in 0..=120 {
        p.cam.eye = q + d * (i as f32 * 0.065);
        p.cam.t += 1. / 30.;
        p.workshop.actor.tick(1. / 30., p.cam);
        if i < 24 {
            continue;
        }
        let frame = i - 24;
        let pivot = p.cam.eye - d * 0.49 - Vec3::Y * 0.15;
        let mut view = aim_from(
            p.cam,
            pivot + Vec3::Y * 0.72 + d.cross(Vec3::Y) * 1.98 + d * 0.52,
            pivot,
        );
        view.motion.foot = false;
        if frame % 16 == 0 {
            shot(p, r, out, &format!("back-{frame:03}"), false)?;
            observe(p, r, view, &format!("stroke-{frame:03}"))?;
        }
        if movie {
            if frame >= 48 {
                shot(p, r, out, &format!("swim-{frame:04}"), false)?
            } else {
                observe(p, r, view, &format!("swim-{frame:04}"))?
            }
        }
    }
    eprintln!("STROKE PASS beach and submerged");
    p.workshop.camp.first = false;
    let (approach, landed) = walking::boulder_review(base)?;
    for (cam, name) in [(approach, "20-approach"), (landed, "21-landed")] {
        p.cam = cam;
        p.workshop.actor.tick(0.04, p.cam);
        shot(p, r, out, name, false)?;
    }
    p.workshop.camp.first = true;
    p.cam = homestead::stone_review(&mut p.workshop.bag, base)?;
    shot(p, r, out, "22-pickup", false)?;
    p.cam = base;
    p.find_hunter();
    p.target();
    check(
        p.workshop.controls.kind == tactics::Kind::Spider && p.workshop.controls.lock.is_some(),
        "Spider shortcut failed to lock",
    )?;
    p.workshop.actor.tick(0.05, p.cam);
    shot(p, r, out, "29-target", true)?;
    let den = p.cam;
    let prev = p.workshop.herd.hp;
    let mut hurt = false;
    let film = std::env::args().any(|s| s == "--fight-film");
    let mut contact = 0;
    for n in 0..480 {
        if hurt && matches!(n - contact, 30 | 72 | 114 | 156) {
            p.queue_strike()
        }
        p.tick(1. / 60., &r.blocks);
        if film && n % 2 == 0 {
            shot(p, r, out, &format!("duel-{:04}", n / 2), true)?
        }
        if hurt && n - contact > 192 {
            break;
        }
        if !hurt && p.workshop.herd.hp < prev {
            shot(p, r, out, "36-wound", true)?;
            eprintln!(
                "INCOMING PASS {} HP in {} ticks",
                prev - p.workshop.herd.hp,
                n
            );
            hurt = true;
            contact = n;
            if !film {
                break;
            }
        }
    }
    if !hurt {
        eprintln!("No contact in eight seconds, investigate route")
    }
    p.cam = den;
    p.workshop.controls = Default::default();
    p.workshop.herd.hp = prev;
    p.workshop.controls.release();
    p.workshop.camp.first = true;
    p.workshop.open = false;
    spider::review(base, |c, label| {
        p.cam = c;
        shot(p, r, out, label, false)
    })?;
    p.cam = base;
    shark_check(p, r, out)?;
    eprintln!("HUNT COMPLETE {}", world::active().seed);
    village_check(p, r, out, land)?;
    Ok(())
}
