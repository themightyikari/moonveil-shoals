// A separate temporary save and the normal placement, render, focus and gather paths.
fn garden_check(p: &mut Pilot, r: &mut Render, out: &wgpu::Texture) -> Result<(), String> {
    let base = shore(p.cam).ok_or("No beach for garden")?;
    p.cam = base;
    p.book.current.home = base;
    p.book.current.drift = false;
    p.workshop.open = true;
    let mut start = base;
    start.sky.hour = 10.5;
    start.sky.locked = true;
    start.rain = 0.;
    let mut best = None;
    let mut score = f32::MAX;
    // Search each seed's shoreline for a dry homestead with an unobstructed fall
    // toward the sea. Validate against the working planner, never edit terrain.
    for (_, shore) in littoral::stops() {
        let a = littoral::toward_water(shore).normalize_or_zero();
        let rot = if a.x.abs() > a.z.abs() {
            if a.x > 0. {
                1
            } else {
                3
            }
        } else if a.z > 0. {
            0
        } else {
            2
        };
        let d = [Vec3::Z, Vec3::X, -Vec3::Z, -Vec3::X][rot];
        let side = Vec3::Y.cross(d);
        for off in [0., 3., -3., 6., -6., 9., -9., 13., -13., 16., -16.] {
            for back in [2., 4., 6., 8., 10., 13., 17., 22.] {
                let p0 = shore - d * back + side * off;
                let y = terrain::floor(p0.x, p0.z);
                if !(0.35..8.).contains(&y) {
                    continue;
                }
                let mut quality = 0.;
                let mut prior = y + 10.;
                'rows: for z in [-3.03, -1.7, 0., 1.65] {
                    for x in [0., -1.68, 1.68] {
                        let mut q = p0 + side * x + d * z;
                        q.y = terrain::floor(q.x, q.z);
                        if q.y < 0.24
                            || (x == 0. && q.y > prior + 0.036)
                            || (terrain::rock_top(q.x, q.z) - q.y).abs() > 0.08
                            || logging::protects(q, 0.68)
                            || construction::plot(q, 0.75)
                            || borough::reserved(q)
                            || p.workshop.bag.protects(q, 0.68)
                            || p.workshop.camp.protected(q, 0.68)
                            || garden::protects(q, 0.68)
                        {
                            quality = 1e5;
                            break 'rows;
                        }
                        if x == 0. {
                            prior = q.y
                        }
                        quality += (q.y - y).abs() * 0.35;
                        for i in [-0.63, 0.63] {
                            for j in [-0.63, 0.63] {
                                let at = terrain::rock_top(q.x + i, q.z + j);
                                quality += (at - q.y).abs();
                                if at < 0.14 || (at - q.y).abs() > 0.241 {
                                    quality = 1e5;
                                    break 'rows;
                                }
                            }
                        }
                    }
                }
                quality += back * 0.17;
                if quality < score && quality < 1e4 {
                    score = quality;
                    best = Some((p0.with_y(y), d, side, rot as u8))
                }
            }
        }
    }
    let (origin, d, side, rot) = best.ok_or("Could not find a dry garden site")?;
    eprintln!("GARDEN SITE {:?} {:?} quality {score}", origin, d);
    let target = |x: f32, z: f32| {
        let mut q = origin + side * x + d * z;
        q.y = terrain::floor(q.x, q.z);
        q
    };
    let look = |q: Vec3| {
        let from = q - d * 1.09;
        aim_from(
            start,
            from.with_y(terrain::floor(from.x, from.z) + walking::EYE),
            q,
        )
    };
    let overview = aim_from(
        start,
        origin - d * 5.6 - side * 3.4 + Vec3::Y * 3.28,
        origin - d * 0.35 + Vec3::Y * 0.44,
    );
    let mut dry = look(target(1.68, 0.));
    p.workshop.timber = 64;
    p.workshop.bag.stone = 24;
    p.workshop.camp.first = true;
    p.cam = dry;
    review_bench(&mut p.workshop, dry, side * 9.);
    p.sheet(Some(dashboard::Sheet::Plans));
    p.desk.palette_open(152);
    shot(p, r, out, "50-cultivation", true)?;
    p.sheet(None);
    let stock = p.workshop.garden.seeds;
    p.workshop.choose(152, p.cam);
    check(p.workshop.use_at(p.cam).is_err() && p.workshop.garden.seeds == stock,
        "Untilled taro spent planting stock")?;
    p.workshop.row_count = 3;
    p.workshop.garden.seeds = 2;
    p.workshop.choose(158, p.cam);
    check(p.workshop.use_at(p.cam).is_err() && p.workshop.garden.seeds == 2
        && p.workshop.garden.beds.is_empty(), "A rejected row planted a partial crop")?;
    p.workshop.garden.seeds = stock;
    p.workshop.row_count = 1;
    for (x,z) in [(1.68,0.),(-1.68,0.),(1.68,-1.7)] {
        p.cam = look(target(x,z));
        p.workshop.choose(garden::TILL, p.cam);
        p.workshop.use_at(p.cam).map_err(|e|format!("Tilling {x} {z}: {e}"))?;
    }
    for (k, x, z) in [
        (163, 0., -3.03),
        (167, 0., -1.7),
        (171, 0., 0.),
        (152, 1.68, 0.),
        (152, -1.68, 0.),
        (179, -1.68, 0.),
        (157, 1.68, -1.7),
        (158, -1.68, -1.7),
        (155, 1.68, 1.65),
        (162, -1.68, 1.65),
    ] {
        p.cam = look(target(x, z));
        if k > 162 {
            p.workshop.choose(homestead::HAMMER, p.cam);
        }
        p.workshop.choose(k, p.cam);
        p.workshop.turn = rot;
        p.workshop
            .use_at(p.cam)
            .map_err(|e| format!("Placement {k} at {x} {z}: {e}"))?;
    }
    check(
        p.workshop.garden.seeds == 2,
        "Crops did not debit six seeds",
    )?;
    p.workshop.open = false;
    p.cam = overview;
    p.cam.motion.foot = false;
    shot(p, r, out, "51-new-beds", false)?;
    p.workshop.garden.advance(32., 0.85, 10.5);
    p.workshop.garden.advance(42., 0., 11.34);
    let g = &p.workshop.garden;
    let a = g.beds[3];
    let b = g.beds[4];
    eprintln!(
        "WATER soil {:.2} shade {:.2} health {:.2}/{:.2} flow {:.2}",
        a.wet, b.wet, a.health, b.health, g.beds[2].wet
    );
    check(
        a.wet > 0.73 && b.wet > 0.73 && b.health > a.health && g.beds[2].wet > 0.,
        "Gravity or shade affected the wrong bed",
    )?;
    shot(p, r, out, "52-irrigation", false)?;
    p.cam = start;
    let encoded = p.workshop.save();
    let check_json: serde_json::Value =
        serde_json::from_str(&encoded.to_string()).map_err(|e| e.to_string())?;
    check(check_json == encoded, "Settlement lost decimal precision")?;
    p.write_current_world()?;
    let record = library::load(&p.book.current.id)?;
    let mut replay = p.workshop.garden.clone();
    p.workshop.load(&record.settlement);
    p.workshop.garden.advance(202., 0., 15.38);
    for i in 1..=202 {
        replay.advance(1., 0., 11.34 + (i as f32) / 50.);
    }
    for (b, t) in p.workshop.garden.beds.iter().zip(&replay.beds) {
        check(
            (b.wet - t.wet).abs() < 0.0001 && (b.growth - t.growth).abs() < 0.0001,
            "Unloaded garden growth diverged",
        )?;
    }
    p.cam = overview;
    p.cam.motion.foot = false;
    shot(p, r, out, "53-harvest", false)?;
    p.cam = aim_from(
        start,
        origin + d * 3.6 + side * 2.6 + Vec3::Y * 2.3,
        origin - d * 0.34 + Vec3::Y * 0.28,
    );
    p.cam.motion.foot = false;
    shot(p, r, out, "54-canopy", false)?;
    dry = look(a.p);
    p.cam = dry;
    shot(p, r, out, "55-ripe", true)?;
    p.interact();
    let n = p.workshop.garden.food;
    check(
        n > 0 && p.workshop.garden.seeds == 3,
        "Ripe crop failed to harvest",
    )?;
    p.write_current_world()?;
    let record = library::load(&p.book.current.id)?;
    p.workshop.load(&record.settlement);
    p.interact();
    check(p.workshop.garden.food == n, "Reopened plot paid twice")?;
    p.open_bag(2, 0);
    shot(p, r, out, "56-supplies", true)?;
    p.sheet(None);
    eprintln!("CULTIVATION PASS seed {} {} produce, {} seeds, irrigated, shaded, restored without duplicating",world::active().seed,n,p.workshop.garden.seeds);
    Ok(())
}
