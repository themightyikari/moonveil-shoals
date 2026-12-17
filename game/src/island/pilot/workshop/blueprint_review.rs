// Runs on a disposable world directory through --workshop-check.
fn blueprint_review(p: &mut Pilot, r: &mut Render, out: &wgpu::Texture) -> Result<(), String> {
    let land = shore(p.cam).ok_or("No shore found")?;
    let clear_site = construction::save();
    let photos = !std::env::args().any(|s| s == "--no-photos");
    p.book.current.drift = false;
    p.hud = true;
    let mut failures = std::collections::BTreeMap::<String, u32>::new();
    // Search the actual beach for an available parcel. No terrain overrides.
    let mut selected = None;
    let beaches = littoral::stops();
    for i in 0..2400 {
        let a = i as f32 * 2.39996;
        let center = if i < 1900 && !beaches.is_empty() {
            beaches[i % beaches.len()].1
        } else {
            land.eye
        };
        let pos = center + vec3(a.sin(), 0., a.cos()) * (i as f32).sqrt() * 0.58;
        let soil = terrain::floor(pos.x, pos.z);
        if !(0.28..22.).contains(&soil) {
            continue;
        }
        if i < 1900 && (soil > 3. || logging::near(pos).is_some_and(|t| t.distance(pos) < 8.5)) {
            continue;
        }
        let base = pos.with_y(soil);
        let mut span = 0.0f32;
        for dx in [-5., 0., 5.] {
            for dz in [-3., 0., 3., 6.] {
                span = span.max((terrain::floor(base.x + dx, base.z + dz) - soil).abs());
            }
        }
        if span
            > if i < 1500 {
                0.68
            } else if i < 1900 {
                1.3
            } else {
                2.4
            }
        {
            continue;
        }
        let eye = (base + Vec3::Z * 4.7).with_y(terrain::floor(base.x, base.z + 4.7) + 1.62);
        let c = aim_from(land, eye, eye - vec3(0., 1.3, 1.));
        construction::load(&clear_site);
        review_bench(&mut p.workshop, c, Vec3::Z * 8.);
        p.workshop.progress.level = 2;
        match p.workshop.bp_deposit(c, 1, 0) {
            Ok(_) => {
                p.workshop.bp_cancel();
                // All three designs must work on the same parcel.
                if [2, 0].into_iter().all(|index| {
                    let ok = p.workshop.bp_deposit(c, index, 0).is_ok();
                    p.workshop.bp_cancel();
                    ok
                }) {
                    selected = Some((c, base));
                    break;
                }
            }
            Err(e) => {
                *failures.entry(e).or_default() += 1;
            }
        }
    }
    let (c, base) = selected.ok_or_else(|| format!("No suitable cottage site {failures:?}"))?;
    p.workshop.bp_cancel();
    let initial = p.workshop.save();
    let existing = construction::len();
    // Optional playtest save. review_site requires an explicit sandbox world
    // directory. A new slot is created through the normal save API.
    if std::env::args().any(|s| s == "--blueprint-starter") {
        let w = &mut p.workshop;
        w.load(&initial);
        w.equip_hammer(c);
        w.progress.level = 2;
        w.camp.first = true;
        w.timber = 320;
        w.bag.stone = 320;
        w.camp.meals[2] = 90;
        w.bag.ingots = 60;
        let mut view = c;
        view.pitch = -0.36;
        for i in [1, 2, 0] {
            if w.bp_deposit(view, i, 0).is_err() {
                view = c;
                break;
            }
            w.bp_cancel();
        }
        w.choose(BOOK, view);
        w.plan_index = 1;
        let mut starter = library::new(world::active(), "Builder's beach".into(), view);
        starter.drift = false;
        starter.home = view;
        starter.settlement = w.save();
        library::write(&mut starter)?;
        library::mark_recent(&starter.id)?;
        let from_disk = library::load(&starter.id)?;
        w.load(&from_disk.settlement);
        w.equip_hammer(from_disk.cam);
        check(
            w.plan_index == 1
                && w.timber == 320
                && w.bp_active().is_none()
                && library::recent() == Some(starter.id),
            "Workshop world did not reopen",
        )?;
        for k in [1, 2, 0] {
            w.bp_deposit(from_disk.cam, k, 0)?;
            w.bp_cancel();
        }
        eprintln!("STARTER PASS normal save reloaded, all three plans accepted");
    }
    for index in [1, 0, 2] {
        p.workshop.load(&initial);
        if p.workshop.bp_list().len() <= index {
            continue;
        }
        let title = ["shelter", "cottage", "gatehouse"][index];
        let w = &mut p.workshop;
        w.open = true;
        w.camp.first = true;
        w.progress.level = 2;
        w.timber = 1;
        w.bag.stone = 0;
        w.camp.meals[2] = 0;
        w.bag.ingots = 0;
        w.plan_index = index;
        w.choose(BOOK, c);
        let full = w.bp_bill(index);
        let note = w
            .use_at(c)
            .map_err(|e| format!("Marking {title} failed {e}"))?;
        check(
            w.timber == 1 && w.bp_active() == Some(index),
            "First press must only mark the ghost",
        )?;
        eprintln!("MARK {title} {note} {full}");
        w.choose(0, c);
        check(w.bp_deposit(c, index, 0).is_err() && w.timber == 1,
            "Blueprint deposit bypassed hammer requirement")?;
        w.equip_hammer(c);
        w.use_at(c)?;
        check(
            w.timber == 0 && construction::len() == existing && w.bp_active() == Some(index),
            "Partial payment placed a building",
        )?;
        let remaining = w.bp_bill(index);
        let json = serde_json::to_vec(&w.save()).map_err(|e| e.to_string())?;
        w.load(&serde_json::from_slice(&json).map_err(|e| e.to_string())?);
        check(
            w.bp_active() == Some(index) && remaining == w.bp_bill(index),
            "Deposit lost on reload",
        )?;
        w.bp_cancel();
        check(
            w.timber == 1 && w.bp_active().is_none(),
            "Cancellation did not return materials",
        )?;
        w.bp_cancel();
        check(w.timber == 1, "Duplicate refund")?;
        w.timber = 500;
        w.bag.stone = 500;
        w.camp.meals[2] = 500;
        w.bag.ingots = 500;
        w.choose(BOOK, c);
        w.open = true;
        w.use_at(c)?;
        let far = aim_from(
            land,
            base + vec3(4., 4.6, 12.8),
            base + vec3(3.1, 2.0, -0.9),
        );
        if photos {
            p.cam = far;
            p.sheet(Some(dashboard::Sheet::Plans));
            shot(p, r, out, &format!("{title}-plan"), true)?;
            p.sheet(None);
        }
        let note = p.workshop.use_at(c)?;
        let n = construction::len() + furnish::all().len();
        check(
            n >= existing + 6 && p.workshop.bp_active().is_none(),
            "Final payment failed",
        )?;
        let state = p.workshop.save();
        p.workshop.load(&state);
        check(
            n == construction::len() + furnish::all().len(),
            "Reload changed building",
        )?;
        let floor = construction::replica::snapshot()
            .into_iter()
            .skip(existing)
            .map(|v| v.1.y)
            .next()
            .unwrap_or(base.y);
        let q = base.with_y(floor);
        eprintln!("BUILT {title} {n} pieces {note} at {q:?}");
        if index == 2 {
            let ladder = furnish::all()
                .into_iter()
                .find(|i| i.s.k == furnish::LADDER)
                .ok_or("Missing gallery access")?
                .s;
            let mut y = ladder.p.y;
            for j in 0..=furnish::TREADS {
                let z = if j == furnish::TREADS {
                    -furnish::HALF_FLIGHT - 0.24
                } else {
                    furnish::FIRST_TREAD - j as f32 * furnish::RUN
                };
                let eye = ladder.p.with_y(y + 1.62) + ladder.side() * z;
                y = furnish::support(eye, ladder.p.y);
                let expected = ladder.p.y + (j + 1).min(furnish::TREADS) as f32 * furnish::RISE;
                check(
                    (y - expected).abs() < 0.02 && construction::room(eye.with_y(y + 1.62)),
                    &format!("Blocked gallery rung {j} at {y} instead of {expected}"),
                )?;
            }
            eprintln!("GALLERY PASS all rungs and landing");
        }
        if photos {
            p.cam = aim_from(
                land,
                q + if index == 0 {
                    vec3(2.9, 2.5, 5.1)
                } else {
                    vec3(4.5, 3.7, 10.6)
                },
                q + Vec3::Y * 1.43,
            );
            p.workshop.open = false;
            shot(p, r, out, title, false)?;
            if index == 1 {
                p.cam = aim_from(
                    land,
                    q + vec3(-1.84, 1.52, -0.03),
                    q + vec3(-3.24, 0.96, 1.63),
                );
                shot(p, r, out, "breakfast", false)?;
                p.cam = aim_from(
                    land,
                    q + vec3(1.34, 1.58, -1.04),
                    q + vec3(2.64, 1.09, 1.94),
                );
                shot(p, r, out, "counter", false)?;
                p.workshop.choose(394, p.cam);
                p.workshop.open = true;
                p.sheet(Some(dashboard::Sheet::Plans));
                shot(p, r, out, "dishes", true)?;
                p.sheet(None);
                p.workshop.open = false;
            }
        }
        if index == 1 {
            let sign = furnish::all()
                .into_iter()
                .find(|b| b.s.k == 423)
                .ok_or("Missing sign")?;
            furnish::act(sign.s, Some("TIDE MARKET"), c.eye)?;
            let door = furnish::all()
                .into_iter()
                .find(|i| i.s.k == 425)
                .ok_or("Missing cottage door")?
                .s;
            let entry = door.p + Vec3::Y * 1.62;
            check(
                !furnish::room(entry, 1.62),
                "Door was passable while closed",
            )?;
            furnish::act(door, None, c.eye)?;
            check(furnish::room(entry, 1.62), "Open doorway is blocked")?;
            furnish::act(door, None, c.eye)?;
            let dish = furnish::all()
                .into_iter()
                .find(|i| i.s.k == 394)
                .ok_or("Missing platter")?
                .s;
            let target = aim_from(c, dish.p + vec3(0.72, 1.0, 0.1), dish.p);
            let start = p.workshop.timber;
            furnish::remove(dish)?;
            p.workshop.equip_hammer(target);
            p.workshop.choose(394, target);
            p.workshop.turn = 0;
            p.workshop.use_at(target)?;
            let near_plate = furnish::all()
                .into_iter()
                .find(|i| i.s.k == 394)
                .ok_or("Failed to replace platter")?
                .s;
            check(
                (near_plate.p - dish.p).length() < 0.04
                    && p.workshop.timber + furnish::spec(394).cost[0] == start,
                "Dish missed worktop or price",
            )?;
            eprintln!("ROOM PASS door and hand placed platter");
            let focus = aim_from(c, q + Vec3::Y * 2., q + Vec3::Z * 0.2);
            let before = p.workshop.bp_list().len();
            p.workshop.bp_capture(focus, 10., "Test capture")?;
            p.workshop.bp_rename(before, "Harbour shop")?;
            check(p.workshop.bp_bill(before) == full, "Captured quote changed")?;
            p.workshop.load(&initial);
            check(
                p.workshop
                    .bp_list()
                    .get(before)
                    .is_some_and(|s| s.contains("Harbour shop")),
                "Lost shared library",
            )?;
            p.workshop.progress.level = 2;
            p.workshop.timber = 500;
            p.workshop.bag.stone = 500;
            p.workshop.camp.meals[2] = 500;
            p.workshop.bag.ingots = 500;
            p.workshop.equip_hammer(c);
            p.workshop.bp_deposit(c, before, 2)?;
            p.workshop.bp_deposit(c, before, 2)?;
            check(
                furnish::all()
                    .iter()
                    .any(|i| i.s.k == 423 && i.text == "TIDE MARKET" && i.s.rot == 2),
                "Rotated capture lost sign",
            )?;
            p.workshop.bp_delete(before)?;
            p.workshop.load(&initial);
            p.workshop.choose(BOOK, c);
            p.workshop.open = true;
            p.workshop.plan_index = 1;
            p.cam = far;
            p.sheet(Some(dashboard::Sheet::Plans));
            check(
                p.workshop.bp_options(1, 0).contains(&507),
                "Missing slate option",
            )?;
            p.desk.variant = Some((0, 507));
            p.desk.focus = 4;
            if photos {
                shot(p, r, out, "editor", true)?;
            }
            p.workshop.bp_stage(1, 0, 507)?;
            let slots = p.workshop.bp_variants(1);
            let door = slots
                .iter()
                .position(|s| s.1 == 425)
                .ok_or("Missing front door")?;
            p.workshop.bp_variant_save(1, door, 424)?;
            p.sheet(None);
            p.workshop.load(&initial);
            check(
                p.workshop.bp_list().len() == before + 1 && p.workshop.bp_bill(1) == full,
                "Lost variant or changed original",
            )?;
            p.workshop.progress.level = 2;
            p.workshop.timber = 500;
            p.workshop.bag.stone = 500;
            p.workshop.camp.meals[2] = 500;
            p.workshop.bag.ingots = 500;
            p.workshop.equip_hammer(c);
            p.workshop.bp_deposit(c, before, 0)?;
            p.workshop.bp_deposit(c, before, 0)?;
            let fittings = furnish::all();
            check(
                fittings.iter().filter(|i| i.s.k == 507).count() == 4
                    && fittings.iter().any(|i| i.s.k == 424),
                "Swaps missing from building",
            )?;
            if photos {
                p.cam = aim_from(land, q + vec3(4.5, 3.7, 10.6), q + Vec3::Y * 1.43);
                p.workshop.open = false;
                shot(p, r, out, "slate", false)?;
            }
            p.workshop.bp_delete(before)?;
            eprintln!("EDIT PASS slate roof, door, copy, reload and place");
        }
    }
    eprintln!("BLUEPRINT PASS seed {}  fixed site, partial payment, save, refund, assembly, recapture and rotation",world::active().seed);
    Ok(())
}
