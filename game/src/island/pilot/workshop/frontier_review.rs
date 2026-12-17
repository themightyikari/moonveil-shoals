// Native integration exercise using an isolated save library.
fn frontier_check(p: &mut Pilot, r: &mut Render, out: &wgpu::Texture) -> Result<(), String> {
    use garrison::sites;
    let c = p.cam;
    let seed = world::active().seed;
    let prior = p.workshop.save();
    let homes = sites::merchants();
    let trees = crate::island::logging::wood_counts();
    eprintln!("TIMBER {seed} {trees:?}");
    let inhabited=world::active().generator>=12;
    let mut traders = [0; sites::TRADERS.len()];
    for &(k, _, _) in &homes {
        traders[k] += 1;
    }
    let mut visited = [false; sites::TRADERS.len()];
    for (k, door, target, inside) in sites::market_views() {
        if visited[k] {
            continue;
        }
        visited[k] = true;
        let mut v = sites::visit(c, door, target);
        if inhabited {
            crate::island::weather::scene(&mut v,world::active(),0,10.,c.t);
            crate::island::borough::life::set_clock(v);
            check(sites::vendor(v.eye)==Some(k), "No daytime vendor at entrance")?;
            check(crate::island::borough::life::nearby(v.eye).is_some_and(|shop|shop.ready()), "Incomplete shop")?;
        }
        let eye = door + (door - target).with_y(0.).normalize_or_zero() * 4.6 + Vec3::Y * 2.4;
        p.cam = aim_from(v, eye, target + Vec3::Y * 0.45);
        shot(p, r, out, &format!("home-{k}"), false)?;
        if k % 2 == 0 {
            let facing = (door - target).with_y(0.).normalize_or_zero();
            let cross = Vec3::Y.cross(facing);
            p.cam = aim_from(
                v,
                door + facing * 1.8 + cross * 10. + Vec3::Y * 11.7,
                door + facing * 2.3 + Vec3::Y * 0.4,
            );
            shot(p, r, out, &format!("market-{k}"), false)?;
        }
        let mut subject=target;
        if inhabited {
            let facing=(door-target).with_y(0.).normalize_or(Vec3::Z);
            subject+=Vec3::Y.cross(facing)*1.05;
        }
        p.cam = aim_from(v, inside + Vec3::Y * 1.54, subject);
        shot(p, r, out, &format!("inside-{k}"), false)?;
    }
    if inhabited {
        let mut night=c;
        crate::island::weather::scene(&mut night,world::active(),0,23.,c.t);
        crate::island::borough::life::set_clock(night);
        let households=crate::island::borough::homes();
        for h in &households {
            let entrance=sites::visit(night,h.door,h.counter);
            check(sites::vendor(entrance.eye).is_none(), "Shop open after closing")?;
        }
        for k in [0,12] {
            if let Some(h)=households.iter().find(|h|h.role==k) {
                let eye=h.bed+h.face*2.33-Vec3::Y.cross(h.face)*0.41+Vec3::Y*1.56;
                p.cam=aim_from(night,eye,h.bed+Vec3::Y*0.96);
                shot(p,r,out,&format!("night-{k}"),false)?;
            }
        }
        crate::island::borough::life::set_clock(c);
    }
    use crate::island::{atoll, upland};
    let island = atoll::islands(seed)[0];
    use upland::Province::*;
    for (tag, biome) in [
        ("swamp", Swamp),
        ("woods", DarkForest),
        ("snow", Snow),
        ("plains", Plains),
        ("meadow", Meadow),
        ("grassland", Grassland),
    ] {
        if let Some(t) = upland::province_anchor(island, biome) {
            let bank = t + Vec3::new(3.1, 0., 3.1);
            let eye = bank.with_y(terrain::rock_top(bank.x, bank.z).max(t.y) + 2.72);
            p.cam = aim_from(c, eye, t + Vec3::Y * 1.0);
            p.cam.sky.hour = 12.;
            shot(p, r, out, tag, false)?;
        }
    }
    let mut summit = Vec3::ZERO;
    for u in -40..40 {
        for v in -40..40 {
            let q = island.point(2. * u as f32, 2. * v as f32, 0.);
            let h = terrain::height(q.x, q.z);
            if h > summit.y {
                summit = q.with_y(h)
            }
        }
    }
    p.cam = aim_from(c, summit + Vec3::new(1.7, 2.5, 3.), summit + Vec3::Y * 0.4);
    shot(p, r, out, "summit", false)?;
    eprintln!("SUMMIT {seed} {summit:?}");
    eprintln!("HOMES {seed} {traders:?}");
    check(!homes.is_empty(), "No traders")?;
    let camps = sites::all();
    check(
        sites::dragon(c).is_some(),
        "Missing safe dragon travel point",
    )?;
    let mut reached = 0;
    let mut projectiles = 0;
    for camp in camps.iter().filter(|s| s.class == 11) {
        let q = camp.roster[0];
        let v = sites::visit(c, camp.approach, q.p + Vec3::Y * 1.25);
        garrison::stage(&[q], 1, 0.26, v.eye);
        p.cam = v;
        p.workshop.open = true;
        p.workshop.choose(36, v);
        if garrison::tracked(q.id, v).is_some() {
            for i in 0..5 {
                let a = &mut p.workshop.arms;
                a.active = if i < 2 { 4 } else { 5 };
                a.levels[a.active] = 2;
                a.arrows = 3;
                a.venom = 3;
                a.poison = i == 1;
                a.spell = (i as usize).saturating_sub(2);
                a.runes = 7;
                a.mana = 100.;
                a.fed = 300.;
                garrison::stage(&[q], 1, 0.26, v.eye);
                let _ = a.fire(v, Some(q.id))?;
                let mut hit = false;
                for t in 0..90 {
                    if p.workshop.arms.tick(1. / 60., v).is_some() {
                        hit = true;
                        break;
                    }
                    if t == 5 && reached == 0 && i >= 2 {
                        shot(p, r, out, &format!("cast-{i}"), false)?;
                    }
                }
                if hit {
                    projectiles |= 1 << i
                }
            }
        }
        let h = camp.cache;
        let approach =
            h + Vec3::Y * 0.0 + (camp.approach - h).with_y(0.).normalize_or_zero() * 1.12;
        p.cam = sites::visit(c, approach, h + Vec3::Y * 0.38);
        garrison::stage(&[q], 0, 0.62, p.cam.eye);
        if sites::open(p.cam).is_some_and(|v| v.1 == 0) {
            garrison::load(&json!({"vacant":[(q.id,220.)]}));
            garrison::tick(0.01, p.cam, false, false);
            p.interact();
            if p.workshop.arms.heart {
                reached += 1;
                check(sites::open(p.cam).is_none(), "Storm heart duplicated")?;
            }
        }
        p.workshop.load(&prior);
    }
    eprintln!("ROOST {seed} heart chests opened {reached}, projectile hits {projectiles:05b}");
    let mut gathered = 0;
    for row in 0..9 {
        let mut dive = c;
        dive.eye = Vec3::new(-45. + row as f32 * 13., -10., 11.);
        let mut nodes = vec![];
        armory::reef_items(dive, |i, p| nodes.push((i, p)));
        for (i, point) in nodes {
            if gathered & (1 << i) != 0 {
                continue;
            }
            let mut eye = aim_from(
                dive,
                point + Vec3::new(0.5, 1.12, 0.85),
                point + Vec3::Y * 0.17,
            );
            eye.motion.foot = false;
            if !terrain::safe(eye.eye) {
                continue;
            }
            if let Some((j, _)) = p.workshop.arms.gather_at(eye) {
                if j != i {
                    continue;
                }
                p.cam = eye;
                shot(p, r, out, &format!("reef-{i}"), false)?;
                p.interact();
                if p.workshop.arms.goods[i] > 0 {
                    gathered |= 1 << i;
                    let saved = p.workshop.save();
                    p.workshop.load(&saved);
                    check(
                        p.workshop.arms.gather_at(eye) != Some((i, point)),
                        "Gathered node respawned after reload",
                    )?;
                }
            }
        }
        if gathered == 48 {
            break;
        }
    }
    eprintln!("GATHER {seed} coral and sea snails {gathered:06b}");
    p.workshop.load(&prior);
    p.cam = c;
    if std::env::args().any(|s|s=="--stance-sheets"){
        if let Some(v)=sites::dragon(c){
            p.cam=v;
            p.workshop.open=true;
            p.workshop.choose(36,v);
            p.workshop.camp.first=true;
            for i in 0..6{
                p.workshop.arms.active=i;
                p.workshop.arms.shield=true;
                p.workshop.arms.levels=[i as u8+1;11];
                p.workshop.actor.tick(1./60.,v);
                shot(p,r,out,&format!("equipped-{i}"),false)?;
            }
            p.workshop.load(&prior);p.cam=c;
        }
    }
    let mut paired = 0;
    for a in camps.iter().filter(|x| x.twin.is_some_and(|t| t > x.group)) {
        let b = camps
            .iter()
            .find(|y| y.twin == Some(a.group))
            .ok_or("Missing opposite wing")?;
        for s in [a, b] {
            let approach = (s.p - s.cache).normalize_or_zero() * 1.22;
            let view = sites::visit(c, s.cache + approach, s.cache + Vec3::Y * 0.49);
            let vacant: Vec<_> = s.roster.iter().map(|q| (q.id, 91.)).collect();
            garrison::load(&json!({"vacant":vacant}));
            garrison::tick(0.01, view, false, false);
            check(
                sites::open(view).is_some_and(|q| q.1 > 0),
                "Unreachable gallery coffer",
            )?;
            let saved = sites::save();
            sites::load(&saved);
            check(sites::open(view).is_none(), "Gallery paid twice")?;
        }
        check(sites::ward(), "Temple ward lost on reload")?;
        paired += 1;
    }
    eprintln!("GALLERIES {seed} {paired} paired vaults verified with cleared posts");
    p.workshop.load(&prior);
    if inhabited {
        crate::island::weather::scene(&mut p.cam,world::active(),0,10.,c.t);
    }
    p.find_trader();
    let eye = p.cam.eye;
    check(sites::vendor(eye).is_some(),"Missing trader after travel")?;
    let w = &mut p.workshop;
    let want = w.timber;
    w.market(1, eye);
    w.market(1, eye);
    check(w.progress.coins == 6 && w.timber + 4 == want, "sale")?;
    w.market(5, eye);
    check(w.progress.coins == 2, "supply price")?;
    w.market(5, eye);
    check(w.progress.coins == 2, "Insufficient funds")?;
    w.market(0, eye);
    p.open_bag(6, 0);
    shot(p, r, out, "trade", true)?;
    p.sheet(None);
    eprintln!("TRADE PASS sell, buy, short purse, talk");
    p.workshop.progress.seed();
    let mut counts = [0; 3];
    for v in &p.workshop.progress.veins {
        counts[v.kind] += 1;
    }
    eprintln!("DEPOSITS {seed} {counts:?}");
    check(counts.iter().all(|&n| n > 0), "Missing material")?;
    let mut ore = None;
    for _ in 0..5 {
        p.find_vein();
        let Some(i) = p.workshop.progress.focus(p.cam) else {
            continue;
        };
        let k = p.workshop.progress.veins[i].kind;
        if k == 0 {
            ore = Some((p.cam, i));
        } else {
            check(
                p.workshop.use_at(p.cam).is_err(),
                "Low tier pick cut strong seam",
            )?;
        }
        shot(p, r, out, &format!("ore-{k}"), true)?;
        if k == 2 && ore.is_some() {
            break;
        }
    }
    let (mine, i) = ore.ok_or("No starter seam in reach")?;
    p.cam = mine;
    let w = &mut p.workshop;
    for _ in 0..4 {
        w.use_at(mine)?;
    }
    check(
        w.progress.ore[0] == 4 && w.progress.veins[i].left == 0,
        "Copper extraction",
    )?;
    let saved = w.save();
    w.load(&saved);
    check(
        w.progress.coins == 2 && w.progress.ore[0] == 4 && w.progress.veins[i].left == 0,
        "Progress lost after save",
    )?;
    // Isolate station costs from the random resource grind.
    let station = mine.eye + Vec3::X * 1.8 - Vec3::Y * 1.62;
    construction::load(&json!([
        [1, station.to_array().map(f32::to_bits), 0, [0, 0, 0, 0]],
        [22, station.to_array().map(f32::to_bits), 0, [0, 0, 0, 0]]
    ]));
    w.bag.sites.push((station, true));
    check(
        w.bag.stations(mine.eye) == [false, true, true],
        "Bench/forge fixture not in reach",
    )?;
    w.timber = 12;
    w.herd.hide = 3;
    w.bag.coal = 12;
    w.bones = 2;
    w.progress.fang = 0;
    w.metal(1, mine.eye);
    check(
        w.progress.level == 0 && w.timber == 12 && w.bones == 2,
        "Missing fang still upgraded bench or took fish bones",
    )?;
    w.progress.fang = 6;
    w.bones = 1;
    w.metal(1, mine.eye);
    check(
        w.progress.level == 0 && w.bones == 1 && w.progress.fang == 6 && w.herd.hide == 3 && w.timber == 12,
        "A single fish bone bypassed the gate or consumed supplies",
    )?;
    w.bones += 1;
    w.metal(1, mine.eye);
    check(
        w.progress.level == 1 && w.bones == 0 && w.progress.fang == 5 && w.herd.hide == 2 && w.timber == 10,
        "Tool rack cost did not match the plan",
    )?;
    for _ in 0..4 {
        w.metal(0, mine.eye);
    }
    w.metal(2, mine.eye);
    w.metal(3, mine.eye);
    check(
        w.progress.pick == 1 && w.progress.axe == 1,
        "No copper tools",
    )?;
    w.progress.wood = 4;
    w.progress.ore[1] = 6;
    for _ in 0..6 {
        w.metal(4, mine.eye);
    }
    for j in 5..=7 {
        w.metal(j, mine.eye);
    }
    w.progress.ore[2] = 4;
    w.metal(8, mine.eye);
    w.metal(9, mine.eye);
    check(
        w.progress.silver && w.progress.lined && w.progress.axe == 2 && w.progress.pick == 2,
        "Crafting ladder",
    )?;
    w.bag.stone = 25;
    w.timber = 12;
    w.tides[1] = 12;
    w.tides[0] = 5;
    w.progress.copper = 25;
    w.progress.wood = 25;
    w.progress.ore[2] = 12;
    w.bag.ingots = 35;
    w.bag.coal = 15;
    w.arms.goods = [16, 3, 15, 5, 14, 2, 2, 0];
    for j in 1..7 {
        w.armory(j, mine);
    }
    check(w.arms.levels[0..7] == [1; 7], "Missing starter weapon")?;
    w.armory(7, mine);
    for _ in 0..5 {
        w.armory(1, mine);
    }
    check(w.arms.levels[1] == 5, "Storm heart gate failed")?;
    w.arms.heart = true;
    w.armory(1, mine);
    w.armory(9, mine);
    for j in [5, 6, 0, 1, 2] {
        w.armory(j, mine);
    }
    check(
        w.arms.venom == 6 && w.arms.arrows == 6 && w.arms.runes == 7 && w.arms.levels[1] == 6,
        "Ammo, runes or stormglass",
    )?;
    check(w.arms.fire(mine, None).is_err(), "Mana requirement")?;
    w.bag.sites.push((station, false));
    w.armory(3, mine);
    check(w.arms.goods[7] == 3, "Tea brewing")?;
    w.armory(4, mine);
    w.arms.fire(mine, None)?;
    check(w.arms.mana == 67., "Chain spark mana debit")?;
    let saved = w.save();
    w.load(&saved);
    check(
        w.arms.heart
            && w.arms.runes == 7
            && w.arms.venom == 6
            && w.arms.levels[1] == 6
            && w.arms.mana == 67.,
        "Armory did not persist",
    )?;
    eprintln!("ARMORY PASS weapons, heart gate, poison, mana, spell and save");
    p.workshop.arms.page = 2;
    p.open_bag(7, 2);
    shot(p, r, out, "armory", true)?;
    p.sheet(None);
    p.open_bag(5, 8);
    shot(p, r, out, "workshop", true)?;
    p.sheet(None);
    let point = mine.eye - Vec3::Y * 1.62;
    let part = |k| camp::Part {
        p: point,
        k,
        r: 0,
        left: None,
    };
    p.workshop.camp.list.push(part(19));
    let low = p.workshop.comfort(point);
    p.workshop.camp.list.extend([part(25), part(31)]);
    let high = p.workshop.comfort(point);
    p.workshop.camp.list.push(part(25));
    check(
        high > low && p.workshop.comfort(point) == high,
        "Comfort categories",
    )?;
    p.cam.sky.hour = 12.;
    p.station(camp::Focus::Sleep(point));
    check(p.cam.sky.hour > 18., "Bed failed sundown")?;
    p.station(camp::Focus::Sleep(point));
    check(
        (6.0..7.0).contains(&p.cam.sky.hour) && p.workshop.progress.rested > 120.,
        "Bed failed dawn",
    )?;
    eprintln!("FRONTIER PASS seed {seed} mining, reload, crafted tools, armour, comfort {low} to {high}, dusk and dawn");
    p.workshop.load(&prior);
    p.cam = c;
    p.workshop.open = false;
    p.workshop.camp.first = true;
    Ok(())
}
