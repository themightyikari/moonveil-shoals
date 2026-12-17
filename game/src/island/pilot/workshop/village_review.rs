// Exercise production survey, placement, removal and JSON persistence. The
// final art views are staged separately, so they do not certify placement.
fn village_check(
    p: &mut Pilot,
    r: &mut Render,
    out: &wgpu::Texture,
    land: Camera,
) -> Result<(), String> {
    use harbor::Site;
    let original = p.workshop.save();
    p.workshop.camp.first = true;
    p.workshop.open = false;
    p.workshop.controls = Default::default();
    settlement::load(&Value::Null);
    let anchors = habitat::sites();
    for a in anchors {
        let mut c = land;
        c.eye = a.with_y(terrain::floor(a.x, a.z) + 1.);
        let _ = settlement::survey(c);
        let q = settlement::save();
        settlement::survey(c);
        check(q == settlement::save(), "Reef sample duplicated")?;
    }
    let n = settlement::save()["cards"].as_array().unwrap().len();
    check(n >= 3, "Too few reef samples")?;
    let temple = *terrain::sites().first().ok_or("No temple")?;
    let t = temple.entry(land);
    let rub = settlement::survey(t);
    check(rub.contains("rubbing"), "Missing impression")?;
    let q = settlement::save();
    settlement::survey(t);
    check(q == settlement::save(), "Temple duplicated")?;
    let mut built = vec![];
    for k in [324, 325, 326, 313, 310, 332, 343, 323] {
        for i in 0..300 {
            let a = i as f32 * 2.4;
            let pos = land.eye + vec3(a.sin(), 0., a.cos()) * (1.3 + 0.85 * (i as f32).sqrt());
            let site = Site {
                k,
                p: pos.with_y(terrain::floor(pos.x, pos.z) + if k == 343 { 0.13 } else { 0. }),
                rot: 0,
            };
            if harbor::place(site).is_ok() {
                built.push(site);
                break;
            }
        }
    }
    check(
        built.len() >= 5,
        "No room for survey gear at generated shore",
    )?;
    for &s in &built {
        settlement::use_site(s, land);
        settlement::use_site(s, land);
    }
    let saved = p.workshop.save();
    let bytes = serde_json::to_vec(&saved).unwrap();
    std::fs::write("village.json", &bytes).map_err(|e| e.to_string())?;
    let restored: Value = serde_json::from_slice(&std::fs::read("village.json").unwrap()).unwrap();
    settlement::load(&Value::Null);
    harbor::load(&Value::Null);
    settlement::load(&restored["settlement"]);
    harbor::load(&restored["seafaring"]["harbor"]);
    check(
        settlement::save() == saved["settlement"]
            && built.iter().all(|s| harbor::all().contains(s)),
        "Lost harbour or pins on load",
    )?;
    for &s in built.iter().rev() {
        harbor::remove(s)?
    }
    check(
        settlement::save()["pins"].as_object().unwrap().is_empty(),
        "Pin survived removal",
    )?;
    let mut rows = vec![];
    let origin = land.eye - Vec3::Y * walking::EYE;
    for i in 0..176 {
        let k = 300 + i % 44;
        let pt = origin + vec3((i % 16) as f32 * 4. - 26., 0., (i / 16) as f32 * 4. - 20.);
        let pt = pt.with_y(if matches!(k, 327 | 328) {
            0.
        } else {
            terrain::floor(pt.x, pt.z).max(0.25)
        });
        rows.push(json!([k, pt.to_array().map(f32::to_bits), 0, false]));
    }
    harbor::load(&Value::Array(rows));
    check(harbor::all().len() == 176, "Stress layout truncated")?;
    let mut total = 0;
    for site in harbor::all().into_iter().take(44) {
        let mut m = Mesh::default();
        site.draw(&mut m, land);
        check(
            !m.idx.is_empty()
                && m.vtx.iter().all(|v| Vec3::from(v.p).is_finite())
                && m.idx.iter().all(|&i| (i as usize) < m.vtx.len()),
            "Invalid settlement mesh",
        )?;
        total += m.idx.len() / 3;
    }
    p.cam = aim_from(land, origin + vec3(6., 8., 9.), origin);
    shot(p, r, out, "90-stress", false)?;
    let facing = land.dir().with_y(0.).normalize_or_zero();
    let rot = (0..4u8)
        .max_by(|&u, &v| {
            let f = |rot| {
                Site {
                    k: 300,
                    p: origin,
                    rot,
                }
                .side()
                .dot(facing)
            };
            f(u).total_cmp(&f(v))
        })
        .unwrap();
    let s = Site {
        k: 300,
        p: origin,
        rot,
    };
    let d = s.side();
    let x = s.right();
    for (j, line) in [
        [325, 324, 326],
        [312, 323, 313],
        [337, 339, 334],
        [308, 300, 332],
        [317, 320, 319],
        [305, 310, 303],
        [341, 343, 342],
    ]
    .into_iter()
    .enumerate()
    {
        let mut row = vec![];
        for (index, k) in line.into_iter().enumerate() {
            let width = match j {
                1 => 2.3,
                2 => 2.79,
                6 => 3.2,
                _ => 1.83,
            };
            let q = origin + x * (index as f32 - 1.) * width;
            let p = q.with_y(terrain::floor(q.x, q.z).max(0.1) + if j == 6 { 0.16 } else { 0. });
            row.push(json!([k, p.to_array().map(f32::to_bits), rot, false]));
        }
        harbor::load(&Value::Array(row));
        let (z, y) = match j {
            1 => (6.4, 2.0),
            2 => (5.7, 1.65),
            6 => (7.6, 2.2),
            _ => (4.2, 1.25),
        };
        p.cam = aim_from(
            land,
            origin + d * z + x * 0.76 + Vec3::Y * (y + 0.49),
            origin + Vec3::Y * y * 0.82,
        );
        shot(p, r, out, &format!("9{}-village", j + 1), false)?;
        if j == 0 {
            let hud = p.hud;
            p.notice.clear();
            p.cam = aim_from(
                land,
                origin + d * 2.5 + Vec3::Y * 1.44,
                origin + Vec3::Y * 1.23,
            );
            p.hud = true;
            shot(p, r, out, "98-journal", true)?;
            p.hud = hud;
        }
    }
    p.workshop.load(&original);
    eprintln!("VILLAGE PASS seed {} samples {} rubbing 1 placed {} pins persisted, removed, 176 stress, {} triangles over 44 models",world::active().seed,n,built.len(),total);
    Ok(())
}
