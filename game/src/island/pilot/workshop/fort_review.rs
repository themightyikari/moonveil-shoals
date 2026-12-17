// Run only in --workshop-check, using an isolated world library.
fn fort_check(p: &mut Pilot, r: &mut Render, out: &wgpu::Texture) -> Result<(), String> {
    use garrison::sites;
    let base = p.cam;
    p.hud = true;
    p.book.current.drift = false;
    p.workshop.camp.first = true;
    p.workshop.open = false;
    let world = world::active();
    let camps = sites::all();
    let mut counts = [0; 8];
    let mut classes = [0; 18];
    let mut ids = std::collections::BTreeSet::new();
    for f in &camps {
        classes[f.class] += 1;
        for post in &f.roster {
            counts[post.kind] += 1;
            check(ids.insert(post.id), "Duplicated post id")?;
        }
    }
    eprintln!(
        "FORTS seed {} sites {:?} enemies {:?} total {}",
        world.seed,
        classes,
        counts,
        ids.len()
    );
    if std::env::args().any(|s|s=="--frontier-check"){frontier_check(p,r,out)?;p.cam=base;if std::env::args().any(|a|a=="--streets-only"){return Ok(())}}
    let mut tested = [false; 8];
    let mut photos = [false; 18];
    let mut variants=[false;18];
    for s in &camps {
        if !photos[s.class] {
            let c = sites::visit(base, s.approach, s.p + Vec3::Y);
            let eye = if s.class < 4 || s.class>=6&&s.class!=9 {
                s.p + s.face * 8.6 + Vec3::Y * 3.9
            } else {
                s.p + s.face * 6.1 + Vec3::Y * 2.35
            };
            p.cam = aim_from(c, eye, s.p + Vec3::Y * 1.02);
            if s.class==7{p.cam.sky.hour=10.}if s.class==8{p.cam.sky.hour=21.5;}
            garrison::stage(&s.roster, 0, 0.6, eye);
            shot(p, r, out, &format!("site-{}", s.class), false)?;
            photos[s.class] = true;
        }
        for q in &s.roster {
            let v=q.style as usize;
            if (v==0 && tested[q.kind]) || (v>0 && variants[v]) {
                continue;
            }
            let mut found = None;
            for j in 0..16 {
                let a = j as f32 * 2.4;
                let z = if j == 0 {
                    s.face
                } else {
                    vec3(a.cos(), 0., a.sin())
                };
                let feet = q.p + z * 1.56;
                let c = sites::visit(
                    base,
                    feet.with_y(terrain::footing(feet + Vec3::Y * 0.4)),
                    q.p + Vec3::Y * 0.86,
                );
                let mut c=c;if s.class==7{c.sky.hour=12.}if s.class==8{c.sky.hour=23.}
                if !walking::valid(c) || !foragers::visible(c.eye, q.p + Vec3::Y * 0.72) {
                    continue;
                }
                let posts = sites::nearby(c);
                if !posts.iter().any(|v| v.id == q.id) {
                    continue;
                }
                if let Err(msg) = garrison::review(c, &posts,q.id) {
                    eprintln!("Check guard {} {msg}", q.kind);
                    continue;
                }
                found = Some((c, z));
                break;
            }
            let Some((c, z)) = found else { continue };
            if v>0{variants[v]=true;}else{tested[q.kind]=true;}
            let h = if (8..=10).contains(&v){5.1}else{[1.93, 1.16, 1.42, 2.81, 2.11, 2.53, 3.04, 1.28][q.kind]};
            let eye = q.p + z * (h * 1.21 + 0.75) + Vec3::Y * (h * 0.64);
            for k in 0..3 {
                if k != 0 && !std::env::args().any(|s| s == "--stance-sheets") {
                    break;
                }
                garrison::stage(&[*q], k, 0.88, eye + Vec3::Y * 0.1);
                p.cam = aim_from(c, eye, q.p + Vec3::Y * (h * 0.5));
                p.cam.fov = 55.;
                let key=if v>0{format!("variant-{v}-{k}")}else{format!("enemy-{}-{k}",q.kind)};
                shot(p,r,out,&key,false)?;
                if k==1 && matches!(v,2|4){
                    garrison::stage(&[*q],k,1.02,eye);
                    for _ in 0..23 {garrison::tick(1./60.,p.cam,false,true);}
                    shot(p,r,out,&format!("spell-{v}"),false)?;
                }
            }
        }
    }
    eprintln!("VARIANTS tested {:?}",&variants[1..]);
    eprintln!("ROSTER PASS {} coverage {:?}", world.seed, tested);
    garrison::load(&Value::Null);
    if let Some(c)=spider::cave_visit(base) {
        p.cam=c;
        shot(p,r,out,"brood",false)?;
        eprintln!("BROOD PASS dry cave approach {:?}",c.eye);
    }else{eprintln!("BROOD no accessible cave den")}
    let mut shore = false;
    match climbing::review(base, &r.blocks) {
        Ok(trip) => {
            for (i, c) in trip.into_iter().enumerate() {
                p.cam = c;
                p.workshop.camp.first = false;
                p.workshop.actor = Default::default();
                p.workshop.actor.tick(1. / 60., c);
                shot(p, r, out, &format!("shore-{i}"), false)?;
            }
            shore = true;
        }
        Err(e) => eprintln!("SHORE FAIL {e}"),
    }
    p.workshop.camp.first = true;
    let mut climbed = 0;
    for &site in terrain::sites().iter() {
        let [start, mid, end] = match climbing::temple_review(base, site) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("CLIMB FAIL {e}");
                continue;
            }
        };
        let chest = climbing::treasure(site);
        let camp = camps
            .iter()
            .find(|s| s.cache.distance_squared(chest) < 0.01 && s.class == 5)
            .ok_or("Missing temple chest")?;
        let c = aim_from(end, end.eye, chest + Vec3::Y * 0.5);
        garrison::load(&Value::Null);
        garrison::tick(0.01, c, false, false);
        if !sites::open(c).is_some_and(|q| q.1 == 0) {
            eprintln!(
                "CHEST FAIL no seal {:?} {:?} {:?}",
                chest,
                c.eye,
                sites::hint(c)
            );
            continue;
        }
        // Rehydrate a cleared band. The guard checks above exercise real hits.
        let vacant: Vec<_> = camp.roster.iter().map(|s| (s.id, 91.)).collect();
        garrison::load(&json!({"vacant":vacant}));
        garrison::tick(0.01, c, false, false);
        if climbed == 0 {
            for (i, cam) in [start, mid, c].into_iter().enumerate() {
                p.cam = cam;
                if i < 2 {
                    p.cam = aim_from(cam, cam.eye, chest + Vec3::Y * 0.27);
                }
                shot(p, r, out, &format!("vault-{i}"), i == 2)?;
            }
        }
        let result = sites::open(c);
        if !result.is_some_and(|q| q.1 == 7) {
            eprintln!(
                "CHEST FAIL open {:?}, alive {} clear {}",
                sites::hint(c),
                garrison::alive(camp.group),
                garrison::cleared(camp.group)
            );
            continue;
        }
        let original = p.workshop.save();
        let raw = serde_json::to_vec(&original).unwrap();
        std::fs::write("vault.json", &raw).map_err(|e| e.to_string())?;
        let restored: Value =
            serde_json::from_slice(&std::fs::read("vault.json").unwrap()).unwrap();
        sites::load(&Value::Null);
        p.workshop.load(&restored);
        check(
            sites::open(c).is_none() && sites::relic_active(),
            "Chest duplicate on revisit",
        )?;
        climbed += 1;
    }
    eprintln!(
        "CHEST {} temple routes {}/{} reached, checked seal, reward and reopen after save",
        world.seed,
        climbed,
        terrain::sites().len()
    );
    if let Some(s) = camps.iter().find(|s| s.class == 4).or(camps.first()) {
        garrison::load(&Value::Null);
        p.cam = sites::visit(base, s.approach, s.roster[0].p + Vec3::Y * 0.94);
        p.workshop.controls = Default::default();
        p.workshop.open = true;
        p.workshop.choose(36, p.cam);
        p.workshop.camp.first = false;
        p.workshop.herd.hp = 100;
        garrison::tick(0.016, p.cam, false, true);
        p.target();
        eprintln!(
            "FOCUS {:?} {} guards",
            p.workshop.controls.kind,
            garrison::alive(s.group)
        );
        let film = std::env::args().any(|s| s == "--raid-film");
        let mut first = None;
        let mut down = false;
        for n in 0..360 {
            if let Some(at) = first {
                if matches!(n - at, 31 | 68 | 113 | 153 | 191 | 241) {
                    p.queue_strike();
                }
            }
            p.tick(1. / 60., &r.blocks);
            if first.is_none() && p.workshop.herd.hp < 100 {
                first = Some(n);
                shot(p, r, out, "raid-hit", true)?;
                eprintln!(
                    "RAID PASS contact at tick {n} damage {}",
                    100 - p.workshop.herd.hp
                );
            }
            if !down && garrison::alive(s.group) < s.roster.len() {
                down = true;
                eprintln!("RAID enemy down at tick {n}");
            }
            if n == 54 {
                shot(p, r, out, "raid", true)?;
            }
            if film && n % 2 == 0 {
                shot(p, r, out, &format!("patrol-{:04}", n / 2), true)?;
            }
        }
        check(first.is_some(), "RAID no hit in six seconds")?;
    }
    check(
        shore && climbed == terrain::sites().len() && climbed > 0,
        "Unverified route",
    )?;
    check(
        tested.iter().enumerate().all(|(k,&t)| t || !camps.iter().any(|s|s.roster.iter().any(|q|q.style==0&&q.kind==k))),
        "Untested guard species",
    )?;
    eprintln!("STRONGHOLD PASS seed {}", world.seed);
    Ok(())
}

include!("frontier_review.rs");
