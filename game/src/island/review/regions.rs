//! Pinned poses, never consulted by world generation. Replay every view,
//! even if a new object overlaps it. Keep failed views visible to reviewers.
use super::*;
pub(super) fn run(
    r: &mut render::Render,
    out: &wgpu::Texture,
    args: &[String],
) -> Result<(), String> {
    let spec = world::active();
    let at = args.iter().position(|s| s == "--habitat-replay").unwrap();
    let lo: usize = args.get(at + 1).and_then(|s| s.parse().ok()).unwrap_or(0);
    let hi: usize = args.get(at + 2).and_then(|s| s.parse().ok()).unwrap_or(140);
    let fast = args.iter().any(|s| s == "--subset");
    let only = args
        .iter()
        .position(|s| s == "--ids")
        .and_then(|k| args.get(k + 1))
        .map(|list| {
            list.split(',')
                .map(|v| v.parse::<usize>().map_err(|_| "Invalid pose ID".to_owned()))
                .collect::<Result<Vec<_>, _>>()
        })
        .transpose()?;
    let rt = !args.iter().any(|s| s == "--raster");
    if spec != world::DEFAULT || hi > 140 || lo >= hi {
        return Err("Use the 2036 baseline and a valid pose range".into());
    }
    render::fx::review_set(u32::from(rt));
    let mut csv = std::fs::File::create(format!("measure{lo}.csv")).map_err(|e| e.to_string())?;
    writeln!(csv, "id,group,dominant,weight,site_distance,travel,clear")
        .map_err(|e| e.to_string())?;
    for (id, row) in include_str!("habitat.csv")
        .lines()
        .enumerate()
        .take(hi)
        .skip(lo)
    {
        if only.as_ref().is_some_and(|ids| !ids.contains(&id)) {
            continue;
        }
        if fast
            && ![
                0, 10, 11, 18, 23, 30, 35, 40, 44, 48, 51, 54, 58, 63, 66, 70, 78, 81, 88, 91, 96,
                103, 110, 113, 115, 120, 125, 129, 135, 137,
            ]
            .contains(&id)
        {
            continue;
        }
        let mut fields = row.split(',').map(|x| x.parse::<f32>().expect("pose"));
        let mut c = spec.start(0);
        c.eye = vec3(
            fields.next().unwrap(),
            fields.next().unwrap(),
            fields.next().unwrap(),
        );
        c.yaw = fields.next().unwrap().to_radians();
        c.pitch = fields.next().unwrap().to_radians();
        c.t = 122.06545;
        c.fov = 60.5;
        c.float = false;
        weather::scene(&mut c, spec, 0, 15.88121, 119.06542);
        r.ensure(c)?;
        let ok = world::can_swim(c, &r.blocks);
        if !ok && args.iter().any(|arg| arg == "--diagnose") {
            let p = c.eye;
            eprintln!(
                "Overlap at {id} {:?} floor {} correction {}",
                p,
                terrain::rock_top(p.x, p.z),
                p.distance(clearance::resolve(p, 0.19))
            );
            for i in ((p.x - 6.) / 64.).floor() as i32..=((p.x + 6.) / 64.).floor() as i32 {
                for j in ((p.z - 6.) / 64.).floor() as i32..=((p.z + 6.) / 64.).floor() as i32 {
                    let mut flora = botany::tile(i, j, true);
                    discoveries::populate(&mut flora, i, j);
                    let mut mantle = Mesh::default();
                    mantle::fill(&mut mantle, i, j, &flora);
                    for (label, m) in [("flora", &flora), ("mantle", &mantle)] {
                        let ball = m
                            .blocks
                            .iter()
                            .map(|&(q, r)| (p.distance(q) - r, q, r))
                            .min_by(|a, b| a.0.total_cmp(&b.0));
                        let nearest = m
                            .vtx
                            .iter()
                            .enumerate()
                            .filter(|(_, v)| v.mat < 10.)
                            .map(|(k, v)| {
                                (
                                    Vec3::from(v.p).distance(p),
                                    k,
                                    v.p,
                                    v.mat,
                                    v.aux,
                                    v.motion,
                                    v.col,
                                )
                            })
                            .min_by(|a, b| a.0.total_cmp(&b.0));
                        eprintln!("Nearby {i} {j} {label} {ball:?} vertex {nearest:?}");
                    }
                }
            }
        }
        let info = habitat::sample(c.eye);
        let b = info.dominant();
        r.history_reset();
        let cmd = r.draw(c, &gfx::view(out), false);
        let pixels = readback(&r.gpu, cmd, out);
        r.check()?;
        if render::fx::flags() != u32::from(rt) {
            return Err("Missing requested DXR mode".into());
        }
        let mut walk = c;
        let heading = c.dir().with_y(0.).normalize();
        for _ in 0..120 {
            walk.t += 0.05 / 3.7;
            walk.swim(heading * 0.05, &r.blocks);
        }
        let d = discoveries::all()
            .iter()
            .map(|s| s.p.distance(c.eye))
            .fold(f32::INFINITY, f32::min);
        let m = heading.dot(walk.eye - c.eye);
        writeln!(csv, "{id},{},{b},{},{d},{m},{ok}", id / 20, info.weights[b])
            .map_err(|e| e.to_string())?;
        gfx::renderer::save_png(
            Path::new(&format!("view{id:03}.png")),
            out.width(),
            out.height(),
            &pixels,
        )?;
        eprintln!("View {id} at {:?}, habitat {b}, clear {ok}", c.eye);
    }
    Ok(())
}
// Separate from the fixed habitat replay. Inspect the actual published
// animals, using exactly the same camera solver as the Landmarks button.
pub(super) fn foragers(r: &mut render::Render, out: &wgpu::Texture) -> Result<(), String> {
    let spec = world::active();
    let mut seen = [false; 7];
    render::fx::review_set(1);
    let mut c = spec.start(0);
    c.t = 122.06545;
    weather::scene(&mut c, spec, 0, 15.88121, 119.06542);
    for row in include_str!("habitat.csv").lines() {
        let mut values = row.split(',').map(|v| v.parse::<f32>().unwrap());
        c.eye = vec3(
            values.next().unwrap(),
            values.next().unwrap(),
            values.next().unwrap(),
        );
        c.float = false;
        r.ensure(c)?;
        for a in clearance::animals() {
            let id = a.3;
            if seen[id] {
                continue;
            }
            if let Some(mut v) = clearance::watch(c, a) {
                r.ensure(v)?;
                if !clearance::animals().contains(&a) {
                    continue;
                }
                eprintln!("Photo {id} eye {:?} subject {:?}", v.eye, a.0);
                for phase in 0..3 {
                    v.t = c.t + phase as f32 * 0.54;
                    r.history_reset();
                    let enc = r.draw(v, &gfx::view(out), false);
                    let px = readback(&r.gpu, enc, out);
                    r.check()?;
                    let n = id + phase * 7;
                    gfx::renderer::save_png(
                        Path::new(&format!("view{n:03}.png")),
                        out.width(),
                        out.height(),
                        &px,
                    )?;
                }
                seen[id] = true;
            }
        }
        if seen.iter().all(|&v| v) {
            break;
        }
    }
    eprintln!("Crab and lobster coverage {seen:?}");
    Ok(())
}
// The landmark tour tests the same arrival cameras available in the menu.
// Only the first instance of each kind is photographed. All rest are logged.
pub(super) fn tour(r: &mut render::Render, out: &wgpu::Texture) -> Result<(), String> {
    let spec = world::active();
    let atlas = atlas::points().ok_or("No atlas")?;
    let mut log = String::from("id,x,y,z,yaw,pitch,clear\n");
    render::fx::review_set(1);
    for k in [3, 7, 0, 1, 2, 4, 5, 6] {
        let biome = if k == 7 { 3 } else { k };
        let mut anchors = vec![atlas[biome]];
        anchors.extend(
            discoveries::deep_views()
                .into_iter()
                .map(|(c, _)| c)
                .filter(|c| habitat::sample(c.eye).dominant() == biome)
                .take(6),
        );
        'search: for c in anchors {
            r.ensure(c)?;
            let mut found = clearance::features();
            found.retain(|a| a.3 == k && a.0.distance(c.eye) < 95.);
            found.sort_by(|a, b| b.2.total_cmp(&a.2).then_with(|| a.0.x.total_cmp(&b.0.x)));
            eprintln!("Tour {k} has {} candidates", found.len());
            for a in found {
                if let Some(mut cam) = clearance::observe(c, a) {
                    cam.t = 122.06545;
                    weather::scene(&mut cam, spec, 0, 15.88121, 119.06542);
                    r.ensure(cam)?;
                    if !world::can_swim(cam, &r.blocks) {
                        continue;
                    }
                    r.history_reset();
                    let cmd = r.draw(cam, &gfx::view(out), false);
                    let px = readback(&r.gpu, cmd, out);
                    r.check()?;
                    gfx::renderer::save_png(
                        Path::new(&format!("view{k:03}.png")),
                        out.width(),
                        out.height(),
                        &px,
                    )?;
                    log.push_str(&format!(
                        "{k},{},{},{},{},{},true\n",
                        cam.eye.x,
                        cam.eye.y,
                        cam.eye.z,
                        cam.yaw.to_degrees(),
                        cam.pitch.to_degrees()
                    ));
                    break 'search;
                }
            }
        }
    }
    std::fs::write("Biomes.csv", &log).map_err(|e| e.to_string())?;
    if log.lines().count() != 9 {
        return Err("Missing biome".into());
    }
    Ok(())
}
pub(super) fn deeps(r: &mut render::Render, out: &wgpu::Texture) -> Result<(), String> {
    let spec = world::active();
    let mut seen = std::collections::HashMap::new();
    let mut next = 0;
    let mut report = String::from("view,landmark,x,y,z,yaw,pitch,clear\n");
    let mut blocked = 0;
    let sites = discoveries::deep_views();
    render::fx::review_set(1);
    for (mut cam, label) in sites.iter().copied() {
        let count = seen.entry(label).or_insert(0);
        let n = next;
        let sample = *count
            < if matches!(label, "Listening buoy" | "Whale fall" | "Tidal astrolabe") {
                1
            } else {
                5
            };
        *count += 1;
        next += usize::from(sample);
        let mut shot = String::new();
        let mut clear = String::new();
        if sample || std::env::args().any(|a| a == "--all-arrivals") {
            cam.t = 122.06545;
            weather::scene(&mut cam, spec, 0, 15.88121, 119.06542);
            r.ensure(cam)?;
            let ok = world::can_swim(cam, &r.blocks);
            blocked += usize::from(!ok);
            clear = ok.to_string();
            if sample {
                shot = n.to_string();
                r.history_reset();
                let cmd = r.draw(cam, &gfx::view(out), false);
                let px = readback(&r.gpu, cmd, out);
                r.check()?;
                gfx::renderer::save_png(
                    Path::new(&format!("view{n:03}.png")),
                    out.width(),
                    out.height(),
                    &px,
                )?;
                eprintln!(
                    "Deep landmark {n}: {label}, {:.1} m, clear {ok}",
                    -cam.eye.y
                );
            }
        }
        let p = cam.eye;
        report.push_str(&format!(
            "{shot},{label},{},{},{},{},{},{clear}\n",
            p.x,
            p.y,
            p.z,
            cam.yaw.to_degrees(),
            cam.pitch.to_degrees()
        ));
    }
    std::fs::write("Landmarks.csv", report).map_err(|e| e.to_string())?;
    eprintln!(
        "{} deep sites, {} types, {blocked} blocked arrivals",
        sites.len(),
        seen.len()
    );
    if blocked > 0 || sites.is_empty() {
        return Err("Check deep arrivals".into());
    }
    Ok(())
}
pub(super) fn passage(r: &mut render::Render) -> Result<(), String> {
    let spec = world::active();
    let mut csv = std::fs::File::create("swim.csv").map_err(|e| e.to_string())?;
    writeln!(csv, "area,start,x,y,z,heading,m6,m12,clear").map_err(|e| e.to_string())?;
    for line in include_str!("headings.csv").lines() {
        let parts: Vec<_> = line.split(',').collect();
        let num = |k: usize| parts[k].parse::<f32>().unwrap();
        let mut c = spec.start(0);
        c.eye = vec3(num(2), num(3), num(4));
        c.yaw = num(5) / 15. * std::f32::consts::TAU / 24.;
        c.pitch = 0.;
        c.t = 122.06545;
        weather::scene(&mut c, spec, 1, 13.5, 12.);
        r.ensure(c)?;
        let good = world::can_swim(c, &r.blocks);
        let start = c.eye;
        let h = c.dir().with_y(0.).normalize();
        let mut d = 0.;
        for j in 1..=240 {
            c.t += 0.05 / 3.7;
            c.swim(h * 0.05, &r.blocks);
            if j == 120 {
                d = h.dot(c.eye - start);
            }
        }
        writeln!(csv, "{line},{d},{},{good}", h.dot(c.eye - start)).map_err(|e| e.to_string())?;
    }
    Ok(())
}
