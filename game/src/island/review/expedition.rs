use super::*;

// March each circuit without warping between vertices. A failure is local to
// this direction of this route, so the opposite approach is still checked.
pub(super) fn passages(blocks: &[(Vec3, f32)]) -> Result<String, String> {
    let mut log = String::from("site,route,direction,metres,waypoints,ok\n");
    let mut missed = 0;
    let sites = terrain::sites();
    if sites.is_empty() {
        return Err("No sanctuaries available".into());
    }
    for (idx, &site) in sites.iter().enumerate() {
        for (id, path) in site.walks().into_iter().enumerate() {
            for reverse in [false, true] {
                let mut steps = path.clone();
                if reverse {
                    steps.reverse()
                }
                let sign = if reverse { "return" } else { "out" };
                let at = |p: Vec3| site.at(p.x, p.y + walking::EYE, p.z);
                let mut c = site.entry(Camera::new());
                c.eye = at(steps[0]);
                let mut v = Vec3::ZERO;
                let mut length = 0.;
                let mut passed = 0;
                for &p in &steps {
                    let target = at(p);
                    for _ in 0..640 {
                        let delta = (target - c.eye).with_y(0.);
                        if delta.length() < 0.022 {
                            break;
                        }
                        let old = c.eye;
                        walking::advance(
                            &mut c,
                            delta.clamp_length_max(0.061),
                            1. / 60.,
                            0.,
                            blocks,
                            &mut v,
                        );
                        length += old.distance(c.eye);
                        if !c.motion.foot || old.distance_squared(c.eye) < 1e-10 {
                            break;
                        }
                    }
                    // Walkers may be standing on the first riser when approaching
                    // from above. Allow one riser's height and a small horizontal margin.
                    if !c.motion.foot
                        || !walking::valid(c)
                        || (target - c.eye).with_y(0.).length() > 0.075
                        || (target.y - c.eye.y).abs() > 0.22
                    {
                        eprintln!("Blocked site={idx} circuit={id} {sign} reached {} local eye {:?} heading to {:?}, foot {}",passed,site.local(c.eye),p,c.motion.foot);
                        for step in [0.0,0.028,0.061,0.18,0.36] {
                          let guess=c.eye+step*(target-c.eye).with_y(0.).normalize_or_zero();
                          let h=terrain::walking_height(guess);
                          let q=guess.with_y(h+walking::EYE);
                          if step==0.061||step==0.36{terrain::branch_contact(site,q);}
                          let check=[0.,0.52,1.10].map(|d|{
                            let a=q-Vec3::Y*d;
                            ((terrain::resolve(a,0.23).distance(a)*1000.)as i32,clearance::swimmable(a,0.19))
                          });
                          eprintln!("Probe {step} floor {:.3} eye {:?} safe {} (mm,clear) {:?}",h-site.o.y,site.local(q),terrain::safe(q),check);
                        }
                        missed += 1;
                        break;
                    }
                    passed += 1;
                }
                log += &format!(
                    "{idx},{id},{sign},{length:.2},{passed},{}\n",
                    passed == steps.len()
                );
            }
        }
    }
    std::fs::write("circuits.csv", &log).map_err(|e| e.to_string())?;
    eprintln!(
        "Temple branches {} circuits, {} failed",
        log.lines().count() - 1,
        missed
    );
    if missed != 0 {
        return Err(format!("{missed} temple circuits blocked"));
    }
    Ok(log)
}

pub(super) fn gallery(r: &mut render::Render, output: &wgpu::Texture) -> Result<(), String> {
    render::fx::review_set(0);
    let routes_result = passages(&r.blocks);
    let mut shots = Vec::new();
    let mut push = |id: &str, c: Camera| shots.push((id.to_owned(), c));
    let mut report = String::new();
    let sites = terrain::sites();
    for (idx, &s) in sites.iter().enumerate() {
        let mut c = s.entry(Camera::new());
        push(&format!("gate{idx}"), c);
        let pts = [(0., 11.), (0., 6.5), (0., 6.)];
        let mut path = pts.to_vec();
        path.extend((0..48).map(|k| {
            let z = 5.75 - k as f32 * 0.25;
            (s.bridge(z), z)
        }));
        path.extend([
            (0., -7.),
            (0., -9.),
            (4.7 * s.side, -9.),
            (9. * s.side, -9.),
            (9. * s.side, 8.65),
            (0., 8.65),
        ]);
        let mut stuck = 0;
        let mut v = Vec3::ZERO;
        for (x, z) in path {
            let target = s.at(x, walking::EYE, z);
            for _ in 0..500 {
                let delta = (target - c.eye).with_y(0.);
                if delta.length() < 0.056 {
                    break;
                }
                let old = c.eye;
                walking::advance(
                    &mut c,
                    delta.clamp_length_max(0.064),
                    0.016,
                    0.,
                    &r.blocks,
                    &mut v,
                );
                if !c.motion.foot || (old - c.eye).length() < 0.0001 {
                    break;
                }
            }
            if c.eye.distance(target) > 0.28 {
                if stuck < 4 {
                    eprintln!(
                        "Temple {idx} route stopped near {:?} going to {x} / {z}, y {} valid {}",
                        s.local(c.eye),
                        c.eye.y,
                        walking::valid(c)
                    );
                }
                stuck += 1;
                c.eye = target;
                c.motion = Default::default();
                c.motion.foot = true;
                c.float = false;
            }
        }
        eprintln!("Temple {idx} missed {stuck} of 57 walk targets");
        report += &format!("Temple {idx} {} missed {stuck} targets\n", s.name());
        for (label, eye, aim) in s.tour() {
            let map = |p: Vec3| s.at(p.x, p.y, p.z);
            c.look(map(eye), map(aim));
            c.float = false;
            c.eye = map(eye);
            c.motion.foot = true;
            push(&format!("{label}{idx}"), c);
        }
        for (name, (x, y, z), (xx, yy, zz)) in [
            ("bridge", (0., 1.64, 6.2), (0., 0.37, -2.)),
            (
                "chasm",
                (s.bridge(1.) - s.side * 0.68, 1.57, 1.),
                (-s.side * 4.2, -2.6, -1.),
            ),
            (
                "gallery",
                (9.07 * s.side, 1.65, 5.5),
                (9.35 * s.side, 1.4, -3.8),
            ),
            ("vault", (0., 1.64, -8.55), (0., 2.69, -11.35)),
            ("deep", (0., -5.55, 0.), (0., -0.9, -5.)),
            ("isle", (11., 14., 25.), (0., 0., 4.)),
            ("quay", (0., 2.03, 21.5), (0., 2.56, 6.)),
        ] {
            let mut y = y;
            if name == "isle" {
                while y < 80. && !terrain::safe(s.at(x, y, z)) {
                    y += 2.;
                }
            }
            c.look(s.at(x, y, z), s.at(xx, yy, zz));
            c.float = false;
            c.eye = s.at(x, y, z);
            c.motion.foot = y > 0. && y < 4.;
            push(&format!("{name}{idx}"), c);
        }
    }
    for k in [0, 1, 3, 4, 5] {
        push(
            &format!("land{k}"),
            atoll::view(Camera::new(), atoll::stop(0, k + 14)),
        )
    }
    let routes = trenches::routes();
    eprintln!("Offshore passages {}", routes.len());
    for (idx, route) in routes.iter().take(2).enumerate() {
        for j in [0, 1, 2] {
            let i = (route.len() - 1) * j / 4;
            let mut c = Camera::new();
            c.look(route[i], route[(i + 6).min(route.len() - 1)]);
            push(&format!("rift{idx}-{j}"), c);
        }
    }
    pilot::Pilot::new().check_map(r)?;
    let mut hud = pilot::Pilot::new();
    for (name, mut c) in shots {
        c.t = 5.5;
        r.ensure(c)?;
        r.history_reset();
        let safe = if name.starts_with("isle") {
            terrain::safe(c.eye)
        } else {
            world::can_swim(c, &r.blocks)
        };
        report += &format!("{name} safe={safe} {:?}\n", c.eye);
        for draw_ui in [false, true] {
            if draw_ui
                && !matches!(
                    name.as_str(),
                    "gate0" | "land4" | "rift0-1" | "rotunda0" | "crypt0" | "threshold0"
                )
            {
                continue;
            }
            if draw_ui {
                hud.guide(r, c, output.width(), output.height())
            }
            let e = r.draw(c, &gfx::view(output), draw_ui);
            let pixels = readback(&r.gpu, e, output);
            r.check()?;
            let suffix = if draw_ui { "-hud" } else { "" };
            gfx::renderer::save_png(
                Path::new(&format!("{name}{suffix}.png")),
                output.width(),
                output.height(),
                &pixels,
            )?;
        }
        std::fs::write("sightlines.txt", &report).map_err(|e| e.to_string())?;
    }
    routes_result.map(|_| ())
}
