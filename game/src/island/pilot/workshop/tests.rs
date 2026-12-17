//! Offscreen interaction test. Use an isolated world folder. A second
//! invocation with --resume-site must rebuild the saved settlement from disk.
use super::*;
use std::path::Path;

// Use an unshown native window and the real controls, in an isolated save root.
impl WindowState {
    pub(in crate::island::pilot) fn check_build_keys(&mut self) -> Result<(), String> {
        if std::env::var_os("MOONVEIL_WORLD_DIR").is_none() || !self.smoke {
            return Err("Use an isolated workshop test folder".into());
        }
        let recall = std::env::args().any(|s| s == "--recall-check");
        let town_start = std::env::args().any(|s| s == "--first-town");
        if town_start {
            let c = &self.ctrl;
            let h = borough::player_home().ok_or("No player residence")?;
            let bed = h.spawn + Vec3::Y * walking::EYE;
            check(c.book.current.home.eye.distance(bed) < 1.72, "Missing home return point")?;
            if recall {
                // On the first run Shift+N ended at the gate and F5 saved there.
                // A relaunch should restore that position, preserving the bed.
                let saved = library::load(&c.book.current.id)?;
                check(c.cam.eye.distance(saved.cam.eye) < 0.25, "Saved town location was lost")?;
                check(c.cam.eye.distance(bed) > 1.72, "Recall reset the player to the bedroom")?;
            } else {
                check(c.cam.eye.distance(bed) < 1.72, "Shortcut missed the home spawn")?;
            }
        }
        if recall && self.ctrl.book.current.settlement.get("hammer").is_some() {
            check(self.ctrl.workshop.held_tool() == homestead::HAMMER,
                "Saved hammer selection was lost on relaunch")?;
        }
        self.check_builder()?;
        if render::fx::flags() != 4 {
            return Err(format!(
                "Unexpected first-launch graphics {}",
                render::fx::flags()
            ));
        }
        eprintln!(
            "NATIVE DEFAULTS {}x{} FX {}",
            self.cfg.width,
            self.cfg.height,
            render::fx::flags()
        );
        let c = &mut self.ctrl;
        c.key(K::KeyB, true, &self.w);
        c.key(K::KeyB, false, &self.w);
        check(c.workshop.open, "B did not open the build menu")?;
        c.draw(&mut self.render.painter, 1440., 810.);
        check(
            c.hits
                .iter()
                .filter(|a| matches!(a.a, Action::Build(Build::Tool(_))))
                .count()
                == 10,
            "Missing tools",
        )?;
        let use_key = |p: &mut Pilot, k| {
            p.key(k, true, &self.w);
            p.key(k, false, &self.w);
        };
        if town_start {
            c.book.diagnostics=false;
            let districts=terrain::districts();
            let here=|p:Vec3|districts.iter().find(|d|d.distance(p)<0.).map(|d|d.kind);
            check(here(c.cam.eye)==Some(0)&&construction::room(c.cam.eye),"Castle arrival blocked")?;
            for town in [1,2,0]{
                c.key(K::ShiftLeft,true,&self.w);
                use_key(c,K::KeyN);
                c.key(K::ShiftLeft,false,&self.w);
                check(here(c.cam.eye)==Some(town)&&construction::room(c.cam.eye),"Town travel failed")?;
            }
            if !c.workshop.open{use_key(c,K::KeyB)}
            use_key(c, K::Digit0);
            check(c.desk.sheet==Some(dashboard::Sheet::Plans),"Digit 0 did not open Build")?;
            use_key(c,K::Escape);
            check(c.workshop.held_tool() == homestead::HAMMER, "Town hammer shortcut failed")?;
            use_key(c,K::F5);
            check(library::load(&c.book.current.id)?.settlement==c.workshop.save(),"Town F5 save failed")?;
            c.book.diagnostics=true;
            eprintln!("NATIVE TOWN PASS castle arrival / town controls / save");
        } else if recall {
            check(
                construction::len() == 2 && c.workshop.timber == START - 6,
                "Native launch failed to reload pier and floor",
            )?;
            use_key(c, K::Home);
            check(
                c.cam.motion.foot && walking::valid(c.cam),
                "Invalid return point",
            )?;
            eprintln!(
                "NATIVE RELOAD PASS  {}   timber {}",
                c.book.current.spec.seed, c.workshop.timber
            );
        } else {
            c.book.diagnostics = false;
            let heading = c.cam.dir().with_y(0.);
            use_key(c, K::Digit3);
            check(c.workshop.tool == 34, "Pickaxe shortcut")?;
            c.build_action(Build::Tool(5));
            use_key(c, K::Enter);
            check(
                construction::len() == 0 && c.notice.contains("hammer") && c.workshop.timber == START,
                "Selected floor bypassed hammer requirement",
            )?;
            use_key(c, K::Digit0);
            check(c.desk.sheet==Some(dashboard::Sheet::Plans),"Digit 0 did not open Build")?;
            use_key(c,K::Escape);
            check(c.workshop.held_tool() == homestead::HAMMER && c.workshop.tool == 5,
                "Hammer shortcut lost the selected plan")?;
            use_key(c, K::Enter);
            check(
                construction::len() == 1,
                &format!("Starting floor rejected   {}", c.notice),
            )?;
            use_key(c, K::Home);
            let dir = c.cam.dir().with_y(0.);
            use_key(c, K::Digit3);
            c.build_action(Build::Clear);
            check(construction::len() == 1 && c.notice.contains("hammer"),
                "Quick removal bypassed the hammer")?;
            use_key(c, K::Digit0);
            use_key(c,K::Escape);
            let axis = if dir.x.abs() > dir.z.abs() {
                Vec3::X * dir.x.signum()
            } else {
                Vec3::Z * dir.z.signum()
            };
            // Face the water from the first tile, regardless of its local rotation.

            let toward = if heading.length_squared() < 0.01 {
                axis
            } else if heading.x.abs() > heading.z.abs() {
                Vec3::X * heading.x.signum()
            } else {
                Vec3::Z * heading.z.signum()
            };
            c.cam = aim_from(
                c.cam,
                c.cam.eye,
                c.cam.eye + toward * 3.2 - Vec3::Y * walking::EYE,
            );
            c.build_action(Build::Tool(4));
            use_key(c, K::Enter);
            check(
                construction::len() == 2,
                &format!("Starting pier rejected   {}", c.notice),
            )?;
            // A quick release or an early confirm must leave the pier intact.
            let now = std::time::Instant::now();
            let later = now + std::time::Duration::from_millis(740);
            let timber = c.workshop.timber;
            c.removal_input(false, true, false, now);
            check(c.desk.tools.removing(), "No dismantle preview on new pier")?;
            c.removal_input(false, false, true, now);
            c.desk.tools.cancel_removal();
            c.removal_input(false, false, true, later);
            check(construction::len() == 2, "Dismantled after releasing")?;
            c.removal_input(false, true, false, now);
            c.removal_input(false, false, false, later);
            check(construction::len() == 2, "Pier dismantled without confirmation")?;
            c.removal_input(false, false, true, later);
            check(construction::len() == 1 && c.workshop.timber > timber, "Pier refund missing")?;
            use_key(c, K::Enter);
            check(construction::len() == 2 && c.workshop.timber == timber, "Could not rebuild salvaged pier")?;
            eprintln!("DISMANTLE PASS cancellation, confirmation, refund and rebuild");
            use_key(c, K::F5);
            check(
                library::recent().as_deref() == Some(c.book.current.id.as_str()),
                &c.notice,
            )?;
            check(
                library::load(&c.book.current.id)?.settlement == c.workshop.save(),
                "F5 did not save the site",
            )?;
            c.book.diagnostics = true;
            eprintln!(
                "NATIVE KEYS PASS  {}   timber {}",
                c.book.current.spec.seed, c.workshop.timber
            );
        }
        use_key(c, K::Escape);
        check(!c.workshop.open, "Escape did not close Build")?;
        self.render.history_reset();
        self.frame()?;
        self.render.check()?;
        // Submit two adjacent simulation samples, then present the actual
        // generated midpoint. Do not rely on the settings bit as proof.
        let n = self.render.counters()[2];
        let mut cam = self.ctrl.cam;
        self.render.history_reset();
        let tex = self
            .render
            .gpu
            .device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("Interpolation check"),
                size: wgpu::Extent3d {
                    width: self.cfg.width,
                    height: self.cfg.height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: self.view,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            });
        let target = gfx::view(&tex);
        for _ in 0..2 {
            cam.t += 1. / 30.;
            cam.yaw += 0.003;
            let cmd = self.render.draw(cam, &target, false);
            self.render.gpu.queue.submit(Some(cmd.finish()));
        }
        check(
            self.render.has_pending() && self.render.counters()[2] > n,
            "Expected a generated midpoint",
        )?;
        let cmd = self.render.present_pending(&target, false);
        self.render.gpu.queue.submit(Some(cmd.finish()));
        self.render.check()?;
        eprintln!("NATIVE INTERPOLATION PASS");
        Ok(())
    }
}

fn shot(
    p: &mut Pilot,
    r: &mut Render,
    out: &wgpu::Texture,
    name: &str,
    hud: bool,
) -> Result<(), String> {
    r.ensure(p.cam)?;
    let shown = p.shown();
    p.update_tools(r, shown, true);
    p.draw(&mut r.painter, out.width() as f32, out.height() as f32);
    let cmd = r.draw(shown, &gfx::view(out), hud);
    let bytes = review::readback(&r.gpu, cmd, out);
    gfx::renderer::save_png(
        Path::new(&format!("{name}.png")),
        out.width(),
        out.height(),
        &bytes,
    )?;
    r.check()
}
fn check(ok: bool, note: &str) -> Result<(), String> {
    if ok {
        Ok(())
    } else {
        Err(note.into())
    }
}
// Remote scenario fixtures use the same floor and workbench records as
// blueprint construction. Keep both clear of the subject under review.
fn review_bench(w: &mut Workshop, cam: Camera, delta: Vec3) {
    let p = (cam.eye + delta).with_y((cam.eye.y - walking::EYE).max(0.68));
    let mut bench = construction::replica::Batch::default();
    bench.push(1, p, 0, Vec3::ZERO);
    bench.push(22, p, 0, Vec3::ZERO);
    bench.commit();
    w.equip_hammer(cam);
    w.rebuild = true;
}
fn camp(p: &mut Pilot, r: &mut Render, out: &wgpu::Texture, start: Camera) -> Result<(), String> {
    let prior = p.workshop.save();
    let logs = p.workshop.timber;
    check(p.workshop.bag.seeds == 1, "First tree missing seed")?;
    let seed = world::active().seed;
    // Gather stone from generated patches using the real action.
    let mut positions = vec![start.eye];
    positions.extend(littoral::stops().into_iter().map(|(_, p)| p));
    for q in &positions {
        p.workshop.bag.refresh(*q);
        let spots = p.workshop.bag.loose.clone();
        for (_, pos, _) in spots {
            let pt = pos + vec3(0.9, 0., 0.5);
            p.cam = aim_from(
                start,
                pt.with_y(terrain::rock_top(pt.x, pt.z) + walking::EYE),
                pos,
            );
            p.workshop.bag.refresh(p.cam.eye);
            if p.workshop.bag.stone_near(p.cam).is_some() {
                p.build_action(Command::Interact)
            }
            if p.workshop.bag.stone >= 22 {
                break;
            }
        }
        if p.workshop.bag.stone >= 22 {
            break;
        }
    }
    check(p.workshop.bag.stone == 22, "Stone gathering failed")?;
    for kind in [39, 40] {
        let mut ok = false;
        'seek: for q in &positions {
            for j in 1..540 {
                let a = j as f32 * 2.4;
                let off = vec3(a.cos(), 0., a.sin());
                let dest = *q + off * (j as f32).sqrt() * 0.74;
                let dest = dest.with_y(terrain::floor(dest.x, dest.z));
                if dest.y < 0.53 || dest.y > 12. {
                    continue;
                }
                let pt = dest + off * 2.15;
                let eye = pt.with_y(terrain::rock_top(pt.x, pt.z) + walking::EYE);
                if (eye.y - dest.y - walking::EYE).abs() > 0.38 {
                    continue;
                }
                let c = aim_from(start, eye, dest);
                if !walking::valid(c) || p.workshop.bag.place(c, dest, kind, logs).is_err() {
                    continue;
                }
                p.cam = c;
                if kind == 40 {
                    review_bench(&mut p.workshop, c, off * 10.);
                } else {
                    p.workshop.equip_hammer(c);
                }
                p.workshop.choose(kind, c);
                if p.workshop.use_at(c).is_ok() {
                    ok = true;
                    break 'seek;
                }
            }
        }
        check(ok, "No valid station location")?;
        if kind == 39 {
            check(
                p.workshop.timber == logs - 3 && p.workshop.bag.stone == 16,
                "Fire recipe",
            )?;
            weather::scene(&mut p.cam, world::active(), 1, 20.4, 10.);
            p.workshop.open = false;
            p.expiry = 0.;
            p.build_action(Command::Interact);
            check(
                p.workshop.bag.sitting.is_some(),
                "Sit action did not seat player",
            )?;
            let loaded = library::load(&p.book.current.id)?;
            check(
                loaded.settlement == p.workshop.save(),
                "Campfire did not save",
            )?;
            shot(p, r, out, "15-fire", false)?;
            shot(p, r, out, "16-seated", true)?;
            p.open_bag(0, 4);
            shot(p, r, out, "17-pack", true)?;
            p.open_bag(1, 0);
            p.produce(0);
            check(p.workshop.bag.coal == 2, "Charcoal recipe")?;
            shot(p, r, out, "18-crafting", true)?;
            p.sheet(None);
            p.interact();
            check(p.workshop.bag.sitting.is_none(), "Could not stand")?;
            camp_life(p, r, out)?;
        } else {
            use dashboard::Cmd;
            // Stage two mined ores to isolate smelting from the mining trip.
            p.workshop.progress.ore[1] = 2;
            p.build_action(Command::Interact);
            check(
                p.desk.sheet == Some(dashboard::Sheet::Bag) && p.desk.station.is_some()
                    && p.desk.tab == 5 && p.desk.focus == 0,
                &format!(
                    "Forge interaction failed: {} {:?} near {:?}",
                    p.notice,
                    p.cam.eye,
                    p.workshop.bag.near(p.cam, false)
                ),
            )?;
            p.desk.move_by(0,1);
            shot(p, r, out, "19-forge-craft", true)?;
            for _ in 0..3 { p.station_action(Cmd::Row(1)); }
            check(
                p.workshop.bag.ingots == 2 && p.workshop.progress.ore[1] == 0
                    && p.workshop.bag.coal == 0 && p.workshop.bag.stone == 6
                    && p.workshop.timber == logs - 9,
                "Smelting did not consume exactly two hematite and two charcoal",
            )?;
            p.sheet(None);
            shot(p, r, out, "19-forge", false)?;

            // A bench in build range is not necessarily in craft range.
            let at = construction::nearest_bench(p.cam.eye,16.).ok_or("Missing bench fixture")?;
            check(!construction::bench(p.cam.eye),"Bench fixture too close to forge")?;
            p.open_bag(5,6);
            p.pin_recipe();
            p.sheet(None);
            // The iron pick requires both a learned tier and a bronze pick.
            // The complete tier acquisition sequence is in frontier_review.
            p.workshop.progress.level = 2;
            p.workshop.progress.pick = 1;
            p.workshop.progress.wood = 1;
            p.cam = aim_from(p.cam, at + Vec3::Y * walking::EYE + Vec3::X * 2.1, at+Vec3::Y * 0.77);
            p.interact();
            check(p.desk.station.is_some() && p.desk.tab==6 && p.desk.focus==3,
                "Pinned iron pick did not open on the workbench")?;
            shot(p,r,out,"19-bench-upgrade",true)?;
            p.station_action(Cmd::Row(3));
            check(p.workshop.bag.tempered && p.workshop.progress.pick==2
                && p.workshop.progress.pin.is_none() && p.workshop.progress.wood==0
                && p.workshop.bag.ingots==0,"Iron pick upgrade did not settle")?;
            p.sheet(None);
        }
    }
    p.write_current_world()?;
    let saved = library::load(&p.book.current.id)?.settlement;
    p.workshop.load(&saved);
    check(
        p.workshop.save() == saved && p.workshop.bag.tempered && p.workshop.bag.sites.len() == 2,
        "Camp roundtrip",
    )?;
    p.workshop.load(&prior);
    p.cam = start;
    r.sync_site(true);
    eprintln!("CAMP PASS seed {seed}    22 gathered    fire save    forge");
    Ok(())
}

fn check_site(p: &mut Pilot, r: &mut Render, out: &wgpu::Texture) -> Result<(), String> {
    let start = shore(p.cam).ok_or("No beach found")?;
    p.cam = start;
    p.book.current.home = start;
    p.book.current.drift = false;
    p.build_action(Command::Toggle);
    check(p.workshop.open, "Build did not open")?;
    p.build_action(Command::Tool(5));
    shot(p, r, out, "00-shore", true)?;
    p.pad.active = true;
    p.sheet(Some(dashboard::Sheet::Pause));
    shot(p, r, out, "09-pause", true)?;
    p.desk.tab = 1;
    shot(p, r, out, "10-controls", true)?;
    p.sheet(Some(dashboard::Sheet::Plans));
    p.desk.tab = 2;
    p.desk.focus = 4;
    shot(p, r, out, "11-plans", true)?;
    p.sheet(None);
    p.pad.active = false;
    eprintln!("First placement   {}  {:?}", p.workshop.hint, start.eye);
    p.build_action(Command::Tool(0));
    let tree = at_tree(start).ok_or("No reachable trunk")?;
    p.cam = tree;
    let trunk = logging::aim(tree).ok_or("Trunk moved")?.0;
    shot(p, r, out, "01-tree", true)?;
    for _ in 0..9 {
        if p.notice.contains("felled") {
            break;
        }
        p.build_action(Command::Use);
        for _ in 0..26 {
            p.attack_tick(1. / 60.);
            p.workshop.actor.tick(1. / 60., p.cam)
        }
        if !p.notice.contains("felled") {
            shot(p, r, out, "29-cut", false)?
        }
        eprintln!("Tree   {}", p.notice);
    }
    check(
        p.workshop.timber == START && p.notice.contains("felled"),
        "Unexpected tree payout or failed felling",
    )?;
    r.sync_site(false);
    for _ in 0..113 {
        let _ = logging::advance(1. / 60.);
        p.cam.t += 1. / 60.;
    }
    // Look across the direction of fall. From directly behind, the trunk
    // can hide its own motion.
    let away = tree.dir().with_y(0.).normalize_or_zero();
    let side = away.cross(Vec3::Y);
    let eye = tree.eye + side * 4.8 + Vec3::Y * 1.2;
    let eye = eye.with_y(eye.y.max(terrain::rock_top(eye.x, eye.z) + 1.65));
    p.cam = aim_from(tree, eye, trunk + away * 2.5 + Vec3::Y * 1.45);
    p.workshop.camp.first = true;
    p.workshop.open = false;
    shot(p, r, out, "30-fall", false)?;
    let gain = logging::review_harvest(tree, |cam, name| {
        p.cam = cam;
        shot(p, r, out, name, false)
    })?;
    p.workshop.timber += gain;
    check(gain > 0, "No wood from split logs")?;
    p.cam = tree;
    p.workshop.camp.first = false;
    p.workshop.open = true;
    let wood = p.workshop.timber;
    let journal = p.workshop.save();
    p.workshop.load(&Value::Null);
    r.sync_site(true);
    check(
        p.workshop.timber == START && logging::aim(tree).is_some(),
        "Empty world did not restore tree",
    )?;
    p.workshop.load(&journal);
    r.sync_site(true);
    check(
        p.workshop.save() == journal,
        "Same seed tree snapshot changed",
    )?;
    shot(p, r, out, "02-harvest", false)?;
    camp(p, r, out, start)?;
    husbandry::review_cycle()?;
    foragers::review_cycle()?;
    let original = p.workshop.save();
    let (herd, encounter, id) = foragers::review_target()?;
    let restore = p.cam;
    p.workshop.herd = herd;
    p.cam = encounter;
    p.cam.sky = restore.sky;
    p.cam.sky.hour = 13.5;
    p.target();
    check(
        p.workshop.controls.lock == Some(id) && p.workshop.tool == 36,
        "Lock input lost target",
    )?;
    p.expiry = 0.;
    p.pad.active = true;
    p.workshop.actor.tick(0.05, p.cam);
    let pos = p
        .workshop
        .herd
        .tracked(id, p.cam)
        .ok_or("lost target at shoulder")?
        .0;
    check(
        foragers::visible(p.shown().eye, pos),
        "Shoulder view behind an obstacle",
    )?;
    shot(p, r, out, "31-lock", true)?;
    let mut miss = p.cam;
    miss.yaw += std::f32::consts::PI;
    let stock = p.workshop.stock();
    check(
        p.workshop.use_at(miss).is_err() && stock == p.workshop.stock(),
        "Locked miss cut grass",
    )?;
    // Wait through contact frames. Input alone must not change health.
    let old = p.workshop.herd.tracked(id, p.cam).unwrap().1;
    p.build_action(Command::Use);
    check(
        p.workshop.herd.tracked(id, p.cam).unwrap().1 == old,
        "Damage before contact",
    )?;
    for i in 0..118 {
        if i == 19 || i == 56 {
            p.build_action(Command::Use);
        }
        p.attack_tick(1. / 60.);
        p.workshop.herd.tick(1. / 60., p.cam, false);
        p.workshop.actor.tick(1. / 60., p.cam);
        if i == 14 {
            shot(p, r, out, "32-contact", true)?
        }
    }
    check(
        p.workshop.herd.tracked(id, p.cam).is_none(),
        "Three timed strikes failed to defeat boar",
    )?;
    p.target();
    check(p.workshop.controls.lock.is_none(), "Target not released")?;
    p.workshop.load(&original);
    p.pad.active = false;
    p.cam = restore;
    logging::review_chain()?;
    surface_hop(p, r, out)?;
    r.sync_site(true);

    p.cam = start;
    p.build_action(Command::Tool(1));
    let mut hit = None;
    'dig: for (_, q) in littoral::stops() {
        let Some(c) = beach_arrival(start, q) else {
            continue;
        };
        for i in 0..16 {
            let a = i as f32 * 2.4;
            let g = q + vec3(a.cos(), 0., a.sin()) * 3.;
            let view = aim_from(c, c.eye, g.with_y(terrain::floor(g.x, g.z)));
            if let Ok(pos) = p.workshop.earth(view) {
                if pos.y < 0.24 {
                    continue;
                }
                let y = terrain::floor(pos.x, pos.z);
                if p.workshop.use_at(view).is_ok() && terrain::floor(pos.x, pos.z) < y - 0.01 {
                    hit = Some((view, pos, y));
                    break 'dig;
                }
            }
        }
    }
    let (bank, pos, y) = hit.ok_or("No diggable shore")?;
    p.cam = bank;
    let down = terrain::floor(pos.x, pos.z);
    let cut = p.workshop.save();
    r.sync_site(false);
    p.build_action(Command::Tool(2));
    p.workshop.use_at(bank)?;
    check(
        terrain::floor(pos.x, pos.z) > down,
        "Fill did not raise the terrain",
    )?;
    p.build_action(Command::Tool(3));
    let grade = p.workshop.use_at(bank);
    eprintln!("Bank   {y:.3} to {down:.3}     Grade {grade:?}");
    p.workshop.load(&cut);
    r.sync_site(true);
    check(
        (terrain::floor(pos.x, pos.z) - down).abs() < 0.002,
        "Dig did not survive reload",
    )?;
    p.workshop.open = true;
    p.build_action(Command::Tool(1));
    shot(p, r, out, "03-bank", true)?;
    let before = logging::cleared_count();
    let mut cleared = false;
    for root in logging::review_roots() {
        if logging::protects(root, dig::RADIUS)
            || (terrain::floor(root.x, root.z) - root.y).abs() > 0.18
        {
            continue;
        }
        let view = aim_from(start, root + vec3(0., 2.65, 2.15), root);
        let Ok(pos) = p.workshop.earth(view) else {
            continue;
        };
        if pos.distance(root) > 0.28 {
            continue;
        }
        p.cam = view;
        shot(p, r, out, "12-growth", false)?;
        if p.workshop.use_at(view).is_err() {
            continue;
        }
        r.sync_site(false);
        if logging::cleared_count() > before {
            shot(p, r, out, "13-dug", false)?;
            let n = logging::cleared_count();
            let after = p.workshop.save();
            p.workshop.load(&cut);
            r.sync_site(true);
            check(
                logging::cleared_count() == before,
                "Undisturbed plants not restored",
            )?;
            p.workshop.load(&after);
            r.sync_site(true);
            check(logging::cleared_count() == n, "Plants regrew on reload")?;
            cleared = true;
            eprintln!(
                "VEGETATION PASS {} clusters cleared and reloaded",
                n - before
            );
            break;
        }
        p.workshop.load(&cut);
        r.sync_site(true);
        p.workshop.choose(1, start);
    }
    check(cleared, "No vegetation removed")?;
    p.workshop.open = true;

    // Start with a real, accessible standing position on each generated coast.
    p.workshop.equip_hammer(start);
    let mut placed = None;
    let mut last = String::new();
    let previous = construction::save();
    'search: for (_, q) in littoral::stops() {
        let Some(c) = beach_arrival(start, q) else {
            continue;
        };
        let toward = littoral::toward_water(q);
        let front = if toward.x.abs() > toward.z.abs() {
            Vec3::X * toward.x.signum()
        } else {
            Vec3::Z * toward.z.signum()
        };
        for offset in [0., 1.8, -1.8, 3.6, -3.6, 5.4, -5.4, 7.2, -7.2] {
            for dist in [0., -1., 1., 2., -2., 3., -3.] {
                construction::load(&previous);
                p.workshop.timber = wood;
                let foot = q + front.cross(Vec3::Y) * offset + front * dist;
                let q = foot.with_y(terrain::height(foot.x, foot.z));
                let a = q - front * 3.;
                let y = terrain::height(a.x, a.z);
                if y < 0. || y > 6. || q.y < -0.12 || q.y > 4.0 {
                    continue;
                }
                let view = aim_from(c, a.with_y(y + walking::EYE), q);
                if !walking::valid(view) {
                    continue;
                }
                p.workshop.choose(5, view);
                let Some(center) = construction::focus(view.eye, view.dir(), 1, 0) else {
                    continue;
                };
                if let Err(e) = p.workshop.use_at(view) {
                    last = e;
                    continue;
                }
                let eye = center + Vec3::Y * walking::EYE;
                let mut ok = true;
                for i in 1..=2 {
                    let aim = aim_from(c, eye, center + front * (3.2 * i as f32));
                    p.workshop.choose(4, aim);
                    if let Err(e) = p.workshop.use_at(aim) {
                        last = e;
                        ok = false;
                        break;
                    }
                }
                if !ok {
                    continue;
                }
                let side = front.cross(Vec3::Y);
                // Build a workbench from the harvested logs, then take it
                // back down to leave the full length clear for walking.
                let bench = center + front * 6.4;
                let at = eye + front * 3.2;
                p.workshop.choose(26, view);
                p.workshop.use_at(aim_from(c, at, bench))?;
                check(
                    construction::bench_distance(eye, 16.).is_some_and(|d| d <= 6.5),
                    "Newly placed workbench missing from player range",
                )?;
                for (item, facing) in [(7, front), (6, -front), (6, side), (6, -side), (8, front)] {
                    let aim = aim_from(c, eye, center + facing);
                    p.workshop.choose(item, aim);
                    if let Err(e) = p.workshop.use_at(aim) {
                        last = e;
                        ok = false;
                        break;
                    }
                }
                if !ok {
                    continue;
                }
                p.workshop.choose(9, view);
                p.workshop.use_at(aim_from(c, at, bench + Vec3::Y * 0.8))?;
                let mut step = aim_from(c, eye, eye + front);
                let mut vel = Vec3::ZERO;
                for _ in 0..64 {
                    walking::advance(&mut step, front * 0.098, 1. / 40., 0., &r.blocks, &mut vel);
                }
                if !step.motion.foot
                    || (step.eye - eye).dot(front) < 5.8
                    || (eye.y - step.eye.y).abs() > 0.12
                {
                    last = format!(
                        "Could not walk through the entrance {:?} to {:?}",
                        eye, step.eye
                    );
                    continue;
                }
                placed = Some((step, center, front));
                break 'search;
            }
        }
    }
    let (step, center, front) =
        placed.ok_or_else(|| format!("No build location. Last check {last}"))?;
    check(
        construction::len() == 8 && wood - p.workshop.timber == 21,
        "Unexpected timber cost or count",
    )?;
    p.build_action(Command::Camp);
    check(
        p.cam.eye.distance(center + Vec3::Y * walking::EYE) < 0.1,
        "Camp return point was blocked",
    )?;
    let inside = aim_from(step, center + Vec3::Y * walking::EYE, step.eye);
    p.cam = inside;
    p.workshop.open = false;
    shot(p, r, out, "04-doorway", false)?;
    p.cam = aim_from(step, step.eye, center + Vec3::Y * 1.35);
    shot(p, r, out, "05-shelter", false)?;
    let saved = p.cam;
    p.workshop.open = true;
    p.build_action(Command::Tool(4));
    p.cam = aim_from(step, step.eye, step.eye + front - Vec3::Y * 0.45);
    shot(p, r, out, "06-menu", true)?;
    let side = front.cross(Vec3::Y);
    p.cam = aim_from(
        step,
        center + side * 8.2 + front * 8.6 + Vec3::Y * 4.4,
        center + front * 2.3 + Vec3::Y * 0.82,
    );
    p.cam.motion.foot = false;
    p.workshop.open = false;
    shot(p, r, out, "07-landing", false)?;
    bank_check(p, r, out, step, center, front)?;
    // Test a placed bench and a crafting transaction independently of the
    // exact bill of materials below. Restore the pre-bench settlement.
    let state = p.workshop.save();
    p.cam = aim_from(
        step,
        center + front * 3.2 + Vec3::Y * walking::EYE,
        center + front * 6.4,
    );
    p.workshop.equip_hammer(p.cam);
    p.workshop.choose(26, p.cam);
    p.workshop.use_at(p.cam)?;
    p.cam = aim_from(
        step,
        center + front * 5.0 + Vec3::Y * walking::EYE,
        center + front * 6.4,
    );
    check(construction::bench(p.cam.eye), "Placed bench not in reach")?;
    p.workshop.timber = 3;
    p.workshop.bag.stone = 2;
    p.interact();
    check(
        p.desk.sheet == Some(dashboard::Sheet::Bag) && p.desk.focus == 1,
        "Workbench selection failed",
    )?;
    p.produce(1);
    check(
        p.workshop.bag.edge && p.workshop.timber == 0 && p.workshop.bag.stone == 0,
        "Bench upgrade recipe",
    )?;
    p.sheet(None);
    p.workshop.load(&state);
    r.sync_site(true);
    eprintln!("BENCH PASS");
    // Fit the harbour side of the pier after the walk-through.
    p.workshop.open = true;
    let eye = center + front * 3.2 + Vec3::Y * walking::EYE;
    // Work on the rails and chest from a bench inside the shelter.
    p.workshop.choose(26, p.cam);
    p.workshop.use_at(aim_from(step, eye, center))?;
    for s in [-1., 1.] {
        p.cam = aim_from(step, eye, center + front * 3.2 + side * s);
        p.workshop.choose(12, p.cam);
        p.workshop.use_at(p.cam)?;
    }
    p.cam = aim_from(step, step.eye, center + front * 3.2 + side * 1.22);
    p.workshop.choose(25, p.cam);
    p.workshop.turn = if side.x.abs() > 0.5 { 1 } else { 0 };
    p.workshop.use_at(p.cam)?;
    p.workshop.choose(9, p.cam);
    p.workshop.use_at(aim_from(step, eye, center + Vec3::Y * 0.8))?;
    p.workshop.open = false;
    for j in 0..48 {
        let eye = center + front * (j as f32 * 0.125) + Vec3::Y * walking::EYE;
        check(construction::room(eye), "Chest blocks centre of pier")?;
    }
    p.cam = aim_from(
        step,
        step.eye + side * 0.55,
        center + front * 2.3 + Vec3::Y * 0.93,
    );
    shot(p, r, out, "14-harbour", false)?;
    p.cam = saved;
    p.write_current_world()?;
    let id = p.book.current.id.clone();
    let loaded = library::load(&id)?;
    check(
        loaded.settlement == p.workshop.save(),
        "Signed file contents mismatch",
    )?;
    check(library::recent() == Some(id), "Active slot mismatch")?;
    eprintln!(
        "WORKSHOP PASS  seed {}   wood {}   pieces {}   walked {:.2} m   dig {:.3} m",
        world::active().seed,
        p.workshop.timber,
        construction::len(),
        (step.eye - center).dot(front),
        y - down
    );
    Ok(())
}
pub(in crate::island) fn review_site(r: &mut Render, out: &wgpu::Texture) -> Result<(), String> {
    if std::env::var_os("MOONVEIL_WORLD_DIR").is_none() {
        return Err("Set a temporary world folder".into());
    }
    let mut p = Pilot::new();
    p.setup(true)?;
    if std::env::args().any(|s|s=="--tool-review"){return tool_review(&mut p,r,out)}
    if std::env::args().any(|s|s=="--line-check"){return line_review(&mut p,r,out)}
    if std::env::args().any(|s|s=="--borough-check"){return borough_review(&mut p,r,out)}
    if std::env::args().any(|s|s=="--blueprint-check"){return blueprint_review(&mut p,r,out)}
    if std::env::args().any(|s|s=="--fort-check"){return fort_check(&mut p,r,out)}
    if std::env::args().any(|s|s=="--village-check"){let land=shore(p.cam).ok_or("No shore")?;return village_check(&mut p,r,out,land)}
    if std::env::args().any(|s| s == "--hunt-check") {return hunt_check(&mut p,r,out)}
    if std::env::args().any(|s| s == "--sail-check") {
        return sail_check(&mut p,r,out)
    }
    if std::env::args().any(|s| s == "--stone-check") {
        return stone_check(&mut p, r, out);
    }
    if std::env::args().any(|s| s == "--garden-check") {
        return garden_check(&mut p, r, out);
    }
    if std::env::args().any(|s| s == "--roost-check") {
        return roost_check(&mut p, r, out);
    }
    if std::env::args().any(|s| s == "--reef-check") {
        return reef_check(&mut p, r, out);
    }
    if !std::env::args().any(|s| s == "--resume-site") {
        return check_site(&mut p, r, out);
    }
    let s = library::load(&library::recent().ok_or("Missing most recent build")?)?;
    check(s.spec == world::active(), "Wrong seed")?;
    let prev = s.cam.eye;
    let state = s.settlement.clone();
    p.book.current = s;
    p.workshop.load(&state);
    r.sync_site(true);
    p.restore(&r.blocks)?;
    check(
        p.workshop.save() == state,
        "Trees, digging, timber or structures changed on relaunch",
    )?;
    check(construction::len() == 11, "Incomplete shelter")?;
    check(
        p.cam.eye.distance(prev) < 0.05,
        "Player lost their location on the pier",
    )?;
    for _ in 0..30 {
        let mut v = Vec3::ZERO;
        walking::advance(&mut p.cam, Vec3::ZERO, 1. / 60., 0., &r.blocks, &mut v);
    }
    check(
        p.cam.motion.foot && p.cam.eye.distance(prev) < 0.05,
        "Player fell through deck after reload",
    )?;
    shot(&mut p, r, out, "08-reloaded", false)?;
    eprintln!(
        "RELOAD PASS  seed {}   wood {}   pieces {}",
        world::active().seed,
        p.workshop.timber,
        construction::len()
    );
    Ok(())
}

// Drive actual action and render paths within a disposable copy of the save.
fn camp_life(p: &mut Pilot, r: &mut Render, out: &wgpu::Texture) -> Result<(), String> {
    let backup = p.workshop.save();
    let cam = p.cam;
    let fire = p.workshop.bag.sites[0].0;
    p.cam = aim_from(cam, cam.eye, fire + Vec3::Y * 0.6);
    p.workshop.actor.tick(0.1, p.cam);
    p.workshop.open = true;
    p.workshop.choose(41, p.cam);
    p.expiry = 0.;
    shot(p, r, out, "20-torch", true)?;
    check(
        hearth::lights()[0][3] > 0. && hearth::lights()[0][3] < 0.8,
        "Torch light absent",
    )?;
    p.camera_mode();
    shot(p, r, out, "21-first", false)?;
    p.camera_mode();
    review_bench(&mut p.workshop, p.cam, Vec3::X * 10.);
    p.workshop.choose(53, p.cam);
    p.workshop.timber = 0;
    p.expiry = 0.;
    shot(p, r, out, "22-blocked", true)?;
    check(
        !p.workshop.ghost.idx.is_empty() && p.workshop.ghost.vtx[0].aux == 0.,
        "Missing invalid mesh",
    )?;
    check(
        p.workshop.use_at(p.cam).is_err(),
        "Spit with missing materials",
    )?;
    p.workshop.timber = 12;
    shot(p, r, out, "23-ready", true)?;
    check(
        !p.workshop.ghost.idx.is_empty() && p.workshop.ghost.vtx[0].aux == 1.,
        "Spit socket rejected",
    )?;
    p.sheet(Some(dashboard::Sheet::Plans));
    p.pad.active = true;
    shot(p, r, out, "24-plans", true)?;
    p.pad.active = false;
    p.sheet(None);
    p.workshop.use_at(p.cam)?;
    p.workshop.herd.meat = 1;
    p.cam = aim_from(cam, cam.eye, fire + Vec3::Y * 0.87);
    p.cam.rain = 0.;
    p.interact();
    check(
        p.workshop.herd.meat == 0 && p.workshop.camp.list[0].left == Some(16.),
        "Did not hang meat",
    )?;
    {
        let w = &mut p.workshop;
        w.camp.advance(5., 0., &w.bag);
        w.camp.advance(4., 1., &w.bag);
        check(
            w.camp.list[0].left == Some(11.),
            "Rain failed to pause the spit",
        )?;
    }
    p.workshop.open = false;
    shot(p, r, out, "25-spit", false)?;
    p.workshop.equip_hammer(p.cam);
    p.workshop.choose(55, p.cam);
    p.workshop.use_at(p.cam)?;
    p.write_current_world()?;
    let save = library::load(&p.book.current.id)?.settlement;
    p.workshop.load(&save);
    check(
        p.workshop.save() == save,
        "Camp pieces / timers changed on load",
    )?;
    {
        let w = &mut p.workshop;
        check(
            w.camp.advance(11., 1., &w.bag),
            "Covered fire did not finish cooking",
        )?;
    }
    p.interact();
    check(p.workshop.camp.meals[0] == 1, "Cooked portion missing")?;
    p.workshop.herd.hp = 30;
    p.produce(5);
    check(
        p.workshop.herd.hp == 65 && p.workshop.camp.meals[0] == 0,
        "Meal did not restore health",
    )?;
    shot(p, r, out, "26-hood", false)?;
    p.workshop.load(&backup);
    p.cam = cam;
    // The first frame after a world load primes the avatar's position.
    // Exercise the input on a live character and advance the full pilot.
    p.workshop.actor.tick(0., p.cam);
    let initial_velocity = p.vel;
    p.dodge(Vec2::X);
    check(
        p.workshop.controls.rolling > 0.5 && p.workshop.controls.stamina == 72.,
        "Dodge did not start",
    )?;
    for _ in 0..15 {
        p.tick(1. / 60., &r.blocks);
    }
    check(
        (0.31..0.39).contains(&p.workshop.controls.rolling),
        "Dodge timeline stopped",
    )?;
    eprintln!("DODGE PASS {:.2} m in 250 ms", p.cam.eye.distance(cam.eye));
    shot(p, r, out, "27-roll", false)?;
    // Isolate the input buffer from enemy pathfinding. Simulate contact on
    // this frame of the actual roll, then send a single early attack press.
    p.build_action(Command::Tool(36));
    check(p.workshop.controls.avoided(), "Missed dodge timing")?;
    for _ in 0..10 {
        p.tick(1. / 60., &r.blocks);
    }
    p.build_action(Command::Use);
    check(
        p.workshop.controls.stamina == 72.,
        "Counter fired before roll finished",
    )?;
    for _ in 0..14 {
        p.tick(1. / 60., &r.blocks);
    }
    check(
        p.workshop.controls.combo == 2 && p.workshop.controls.stamina == 64.,
        "Early counter press lost",
    )?;
    eprintln!("COUNTER PASS   buffered during roll, one finisher, 8 stamina");
    p.vel = initial_velocity;
    p.workshop.load(&backup);
    p.cam = cam;
    eprintln!(
        "VILLAGE PASS  torch, camera, ghost, fire fitting, shower, persisted roasting, meal, dodge"
    );
    Ok(())
}

fn surface_hop(p: &mut Pilot, r: &mut Render, out: &wgpu::Texture) -> Result<(), String> {
    let start = p.cam;
    let mut c = start;
    let mut at = None;
    'water: for radius in [15., 35., 60., 115., 180.] {
        for i in 0..24 {
            let a = i as f32 * 2.4;
            let q = c.eye + vec3(a.sin(), 0., a.cos()) * radius;
            if terrain::rock_top(q.x, q.z) < -4. && terrain::safe(q.with_y(0.3)) {
                at = Some(q);
                break 'water;
            }
        }
    }
    c.eye = at.ok_or("No swimming test site")?;
    c.float = true;
    c.motion = Default::default();
    c.eye.y = c.sea() + 0.42;
    c.pitch = -0.19;
    c.yaw = (start.eye.x - c.eye.x).atan2(c.eye.z - start.eye.z);
    let mut peak: f32 = 0.;
    let mut velocity = Vec3::ZERO;
    for frame in 0..98 {
        c.t += 1. / 60.;
        walking::advance(
            &mut c,
            Vec3::ZERO,
            1. / 60.,
            if frame < 45 { 1. } else { 0. },
            &r.blocks,
            &mut velocity,
        );
        peak = peak.max(c.eye.y - c.sea());
        p.workshop.actor.tick(1. / 60., c);
        if frame == 16 {
            p.cam = c;
            shot(p, r, out, "28-hop", false)?
        }
    }
    check(
        peak > 0.79 && c.float && c.motion.fall == 0.,
        "Water jump did not settle",
    )?;
    eprintln!("SWIM PASS   peak {peak:.2} m above the water");
    p.cam = start;
    Ok(())
}

fn bank_check(
    p: &mut Pilot,
    r: &mut Render,
    out: &wgpu::Texture,
    c: Camera,
    center: Vec3,
    front: Vec3,
) -> Result<(), String> {
    let prior = p.workshop.save();
    let old = p.cam;
    let side = front.cross(Vec3::Y);
    let dock = center + front * 6.4;
    let eye = dock + Vec3::Y * walking::EYE;
    review_bench(&mut p.workshop, c, side * 10.);
    p.workshop.timber = 60;
    p.workshop.open = true;
    // A real headland may block any one direction. Try an L-shaped
    // continuation round the bend before abandoning the bank.
    let before = p.workshop.save();
    let mut heading = None;
    let mut last = String::new();
    'fit: for d in [front, side, -side] {
        p.workshop.load(&before);
        p.workshop.open = true;
        let tangent = d.cross(Vec3::Y);
        let turn = if d.x.abs() > 0.5 { 1 } else { 0 };
        let next = dock + d * 2.4;
        p.cam = aim_from(c, eye, next);
        p.workshop.choose(80, p.cam);
        p.workshop.turn = turn;
        if let Err(e) = p.workshop.use_at(p.cam) {
            last = e;
            continue;
        }
        let foot = next + Vec3::Y * walking::EYE;
        check(
            (construction::support(foot, -5.) - dock.y).abs() < 0.01,
            "Half deck had no walking surface",
        )?;
        for point in [
            next + d * 1.6 + tangent * 0.8,
            next + d * 1.6 - tangent * 0.8,
            next + tangent * 2.4,
            next - tangent * 2.4,
        ] {
            p.cam = aim_from(c, foot, point);
            p.workshop.choose(81, p.cam);
            if let Err(e) = p.workshop.use_at(p.cam) {
                last = e;
                continue;
            }
            heading = Some(d);
            break 'fit;
        }
    }
    let heading = heading
        .ok_or_else(|| format!("Both partial decks could not fit around the bank: {last}"))?;
    let placed = p.workshop.save();
    p.workshop.load(&before);
    p.workshop.open = true;
    p.cam = aim_from(c, eye, dock + heading * 2.4);
    p.workshop.choose(80, p.cam);
    p.sheet(Some(dashboard::Sheet::Plans));
    p.workshop.turn = if heading.x.abs() > 0.5 { 1 } else { 0 };
    shot(p, r, out, "36-sockets", true)?;
    p.sheet(None);
    p.workshop.load(&placed);
    p.workshop.open = true;
    // This temporary joinery scenario uses a roof valley from Bench III.
    // An ordinary nearby bench still requires the existing unlock.
    p.workshop.choose(118, c);
    check(p.workshop.use_at(c).is_err_and(|e| e.contains("bench III")),
        "Nearby workbench bypassed the roof unlock")?;
    p.workshop.progress.level = 2;
    let dock = center + front * 3.2;
    let eye = dock + Vec3::Y * walking::EYE;
    for (k, point) in [
        (118, dock),
        (136, dock + side * 1.25),
        (104, dock - side * 1.21),
    ] {
        p.cam = aim_from(c, eye + front * 0.3, point);
        p.workshop.choose(k, p.cam);
        p.workshop
            .use_at(p.cam)
            .map_err(|e| format!("{} {e}", name(k)))?;
    }
    let open_ray = -side;
    check(
        construction::gate(eye, open_ray) == Some("Door closed"),
        "Pocket door did not close",
    )?;
    check(
        !construction::room(eye - side * 1.5),
        "Closed door allowed entry",
    )?;
    let stage = p.workshop.save();
    p.workshop.load(&stage);
    check(
        stage == p.workshop.save() && construction::len() == 15,
        "Failed to restore Stage 2 bays",
    )?;
    check(
        construction::gate(eye, open_ray) == Some("Door opened")
            && construction::room(eye - side * 1.5),
        "Restored door failed to open",
    )?;
    r.sync_site(true);
    p.cam = aim_from(
        c,
        dock + side * 7.2 + front * 8.8 + Vec3::Y * 5.5,
        dock + front * 1.1 + Vec3::Y * 0.9,
    );
    p.cam.motion.foot = false;
    p.workshop.open = false;
    p.workshop.camp.first = true;
    shot(p, r, out, "37-inlet", false)?;
    p.cam = aim_from(c, eye + front * 1.78, dock + side * 0.80 + Vec3::Y * 1.12);
    shot(p, r, out, "38-carpentry", false)?;
    eprintln!("STAGE 2 PASS half, quarter, roof valley, ladder, pocket door, walk, restore");
    p.workshop.load(&prior);
    p.cam = old;
    r.sync_site(true);
    Ok(())
}
fn roost_check(p: &mut Pilot, r: &mut Render, out: &wgpu::Texture) -> Result<(), String> {
    use wildlife::colonies::{self, roost};
    let spec = world::active();
    const DT: f32 = 1. / 60.;
    p.book.current.drift = false;
    p.workshop.open = true;
    p.workshop.camp.first = true;
    p.pad.active = true;
    p.hud = true;
    for wet in [false, true] {
        let label = if wet { "ray" } else { "bat" };
        colonies::restore("flight", spec, &Value::Null);
        p.cam = roost::review_approach(p.cam, wet)
            .ok_or_else(|| format!("No available {label} flight path"))?;
        r.ensure(p.cam)?;
        // Repeat selection against the destination's streamed obstacles.
        p.cam = roost::review_approach(p.cam, wet)
            .ok_or_else(|| format!("No clear {label} flight path"))?;
        r.ensure(p.cam)?;
        p.workshop.controls = Default::default();
        p.workshop.actor.tick(0.1, p.cam);
        if !wet {
            p.workshop.choose(41, p.cam);
            for _ in 0..18 {
                let held = roost::tick(DT, p.cam, true, true);
                check(
                    held.damage == 0 && held.call == 0 && roost::acquire(p.cam).is_none(),
                    "Torch failed to ward off bat",
                )?;
            }
            shot(p, r, out, "65-torch", false)?;
        }
        p.workshop.choose(36, p.cam);
        let drops = if wet {
            p.workshop.tides[1]
        } else {
            p.workshop.bag.coal
        };
        let mut call = 0;
        for _ in 0..16 {
            let hit = roost::tick(DT, p.cam, false, true);
            check(hit.damage == 0, "Cave contact before the warning")?;
            if hit.call != 0 {
                call = hit.call;
                break;
            }
        }
        check(call == if wet { 13 } else { 12 }, "Missing cave warning")?;
        p.target();
        check(
            p.workshop.controls.kind==tactics::Kind::Sentry && p.workshop.controls.lock.is_some(),
            "No cave lock",
        )?;
        p.expiry = 0.;
        let hp = p.workshop.herd.hp;
        let mut rolled = false;
        let mut counter = false;
        for i in 0..165 {
            if let Some((age, contact)) = roost::review_clock() {
                if !rolled && contact - age < 0.18 {
                    p.dodge(vec2(1., 0.));
                    rolled = true;
                }
            }
            p.advance_survival(DT, Vec2::ZERO, 0.);
            p.cam.t += DT;
            p.workshop.actor.tick(DT, p.cam);
            if i == 14 {
                shot(p, r, out, &format!("66-{label}"), false)?;
                shot(p, r, out, &format!("66-{label}-hud"), true)?;
            }
            if !counter && rolled && p.workshop.controls.rolling <= 0. {
                check(p.workshop.herd.hp == hp, "Roll failed to evade defender")?;
                shot(p, r, out, &format!("67-{label}"), false)?;
                shot(p, r, out, &format!("67-{label}-counter"), true)?;
                p.queue_strike();
                check(p.workshop.controls.combo == 2, "No counter finisher")?;
                counter = true;
            }
        }
        let total = if wet {
            p.workshop.tides[1]
        } else {
            p.workshop.bag.coal
        };
        check(
            counter && total == drops + if wet { 2 } else { 1 },
            "Unexpected defender reward",
        )?;
        check(
            roost::strike(p.cam, None, 2).is_none(),
            "Duplicate defender reward",
        )?;
        let save = colonies::snapshot("flight").ok_or("No colony memory")?;
        colonies::restore("flight", spec, &save);
        check(roost::review_resting(), "Lost defender respite")?;
        roost::rest(180.);
        check(!roost::review_resting(), "Sleep did not clear respite")?;
        eprintln!("ROOST PASS seed {} {label} call {call}, roll, counter, reward {}, reload, sleep at {:?}",spec.seed,total-drops,p.cam.eye);
    }
    Ok(())
}
fn reef_check(p: &mut Pilot, r: &mut Render, out: &wgpu::Texture) -> Result<(), String> {
    p.workshop.open = true;
    p.workshop.choose(36, p.cam);
    p.book.current.drift = false;
    for k in [2, 4, 3, 0, 1, 5, 6] {
        let t = habitat::sites()[k];
        let mut c = p.cam;
        c.look(t, t + Vec3::Z);
        r.ensure(c)?;
        eprintln!(
            "Habitat {k} {:?}  crab, kelp, shell {:?}",
            t,
            salvage::count()
        );
        if let Some(a) = salvage::focus(c, false) {
            p.cam = a;
            p.target();
            check(
                p.workshop.controls.lock.is_some() && p.workshop.controls.kind==tactics::Kind::Crab,
                "Failed crab lock",
            )?;
            p.workshop.actor.tick(0.05, a);
            shot(p, r, out, "45-diver", true)?;
            let prior = p.workshop.save();
            p.build_action(Command::Use);
            for i in 0..34 {
                p.attack_tick(1. / 60.);
                p.workshop.actor.tick(1. / 60., a);
                if i == 14 {
                    shot(p, r, out, "46-swim-cut", true)?
                }
            }
            check(
                p.notice.contains("health") || p.notice.contains("shell"),
                &format!("No swimming hit {}", p.notice),
            )?;
            p.workshop.load(&prior);
            p.workshop.open = true;
            p.notice.clear();
            p.expiry = 0.;
        }
        p.workshop.camp.first = true;
        r.ensure(c)?;
        match salvage::review_cycle(c, |a, label| {
            p.cam = a;
            shot(p, r, out, label, false)
        }) {
            Ok(()) => {
                eprintln!("REEF PASS seed {}", world::active().seed);
                return Ok(());
            }
            Err(e) if e.starts_with("No local") => eprintln!("{e}"),
            Err(e) => return Err(e),
        }
    }
    Err("No harvestable habitat found".into())
}

include!("orchard_review.rs");
include!("stone_review.rs");

include!("sail_review.rs");

include!("hunt_review.rs");
include!("fort_review.rs");
include!("shark_review.rs");

include!("village_review.rs");
include!("blueprint_review.rs");
include!("borough_review.rs");
include!("line_review.rs");

fn tool_review(p:&mut Pilot,r:&mut Render,out:&wgpu::Texture)->Result<(),String>{
    let original=p.cam;
    if std::env::var_os("SHOALS_RESERVE_VIEWS").is_some(){
        for (name,mut c) in r.specimen_views(){
            if !matches!(name.as_str(),"reserve-autumn"|"reserve-broadleaf"|"reserve-snag"){continue}
            weather::scene(&mut c,world::active(),1,23.,0.);
            c.sky.clock=0;c.sky.locked=true;c.fov=76.;
            p.workshop.camp.first=true;
            p.cam=c;
            shot(p,r,out,&name,false)?;
            eprintln!("TREE CHECK {} {} {:?}", world::active().seed,name,c.eye);
        }
    }
    p.cam=shore(original).unwrap_or(original);
    p.workshop.camp.first=false;
    weather::scene(&mut p.cam,world::active(),1,10.,0.);
    p.cam.sky.clock=0;
    p.pad.active=true;
    p.equip_from_gear(homestead::HAMMER);
    for (k,label) in [(5,"shelter"),(10,"walls"),(35,"terrain"),(garden::TILL,"planting"),(152,"taro"),(515,"roof")] {
        if label=="walls"{p.desk.palette_tab(2)}else{p.desk.palette_open(k);}
        shot(p,r,out,label,true)?;
    }
    p.desk.palette_groups();
    shot(p,r,out,"groups",true)?;
    p.open_bag(0,9);
    shot(p,r,out,"gear",true)?;
    p.cam.motion.foot=true;
    review_bench(&mut p.workshop,p.cam,Vec3::X*2.1);
    p.workshop.bag.sites.push((p.cam.eye+Vec3::Z*1.9-Vec3::Y*walking::EYE,true));
    p.open_station(false);
    check(p.desk.station.is_some() && p.desk.tab==7,"Workbench interaction failed")?;
    shot(p,r,out,"bench",true)?;
    p.desk.cycle(1);
    shot(p,r,out,"craft",true)?;
    p.open_station(true);
    check(p.desk.station.is_some() && p.desk.tab==5,"Forge interaction failed")?;
    shot(p,r,out,"forge",true)?;
    eprintln!("TOOL REVIEW PASS seed {}",world::active().seed);
    Ok(())
}
