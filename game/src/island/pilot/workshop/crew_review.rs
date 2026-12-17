// Uses the current world's endpoints and clocks. No actor is posed by the
// camera. The two distance thresholds and the handoff clock are sampled
// from the same render path as a normal walk through the settlement.
fn crew_review(
    p: &mut Pilot,
    r: &mut Render,
    out: &wgpu::Texture,
    homes: &[crate::island::borough::Home],
    house: crate::island::borough::PlayerHome,
) -> Result<(), String> {
    use crate::island::borough::life;
    use std::io::Write;
    let base = p.cam;
    let film = std::env::args().any(|s| s == "--motion-film");
    let portrait = std::env::args().any(|s| s == "--portraits");
    if portrait {
        for role in 0..life::TRADERS.len() {
            let Some(h) = homes.iter().find(|h| h.role == role) else {
                continue;
            };
            let side = Vec3::Y.cross(h.face);
            let y = match role {
                4 | 8 | 16 => 1.29,
                5 | 13 | 15 => 1.73,
                2 | 9 | 14 => 1.68,
                _ => 1.50,
            };
            let target = h.counter + Vec3::Y * y;
            for (name, angle) in [("front", 0.0f32), ("side", 0.88)] {
                p.cam = aim_from(
                    base,
                    target + (h.face * angle.cos() + side * angle.sin()) * 1.10,
                    target,
                );
                p.cam.t = life::shift_start(h) + 0.015;
                p.cam.fov = 47.;
                shot(p, r, out, &format!("npc-{role:02}-{name}"), false)?;
            }
        }
    }
    if std::env::args().any(|s| s == "--door-rain") {
        let mut storm = base;
        weather::scene(&mut storm, world::active(), 4, 12., 48.);
        storm.sky.locked = true;
        let origin = house.spawn + Vec3::Y * walking::EYE;
        let front = house.face.with_y(0.).normalize();
        for (name, d) in [
            ("home", 0.),
            ("threshold", 3.6),
            ("porch", 5.6),
            ("lane", 6.4),
            ("back", 0.),
        ] {
            let eye = origin + front * d;
            p.cam = aim_from(storm, eye, eye + front * 5. - Vec3::Y * 0.3);
            p.cam.t = 34.1;
            let covered = construction::roof_at(eye);
            check(covered == (name != "lane"), "Unexpected roof coverage")?;
            eprintln!(
                "WEATHER {name} eye={eye:?} cover={covered} rain={:.2}",
                p.cam.rain
            );
            check(p.cam.rain > 0.3, "Weather test must include heavy rain")?;
            for i in 0..2 {
                p.cam.t = 34.1 + i as f32 * 0.23;
                shot(p, r, out, &format!("rain-{name}-{i}"), false)?;
                check(r.under_roof == covered, "Render path lost shelter")?;
            }
        }
    }
    if film {
        let mut file = std::io::BufWriter::new(
            std::fs::File::create("residents.rgba").map_err(|e| e.to_string())?,
        );
        let mut n = 0;
        let mut clip = |label: &str, start: Camera, steps: usize| -> Result<(), String> {
            eprintln!("MOTION {label} starts at frame {n} count={steps}");
            for i in 0..steps {
                p.cam = start;
                p.cam.t += i as f32 / 24.;
                let shown = p.shown();
                r.ensure(shown)?;
                p.update_tools(r, shown, true);
                let cmd = r.draw(shown, &gfx::view(out), false);
                let image = review::readback(&r.gpu, cmd, out);
                r.check()?;
                file.write_all(&image).map_err(|e| e.to_string())?;
                n += 1;
            }
            Ok(())
        };
        for (role, name, steps) in [(5, "walk", 72usize), (2, "smith", 102), (6, "baker", 221)] {
            let h = homes.iter().find(|h| h.role == role).ok_or("Missing job")?;
            let right = Vec3::Y.cross(h.face);
            let focus = if role == 5 { 1.14 } else { 2.43 };
            let eye = h.counter
                + h.face * if role == 5 { 2.02 } else { 1.84 }
                + right
                    * match role {
                        5 => 1.04,
                        2 => 2.65,
                        _ => 1.18,
                    }
                + Vec3::Y * if role == 5 { 1.10 } else { 1.50 };
            let mut view = aim_from(
                base,
                eye,
                h.counter + right * focus + Vec3::Y * if role == 2 { 1.27 } else { 1.06 },
            );
            view.t = life::shift_start(h) + if role == 5 { 0. } else { 2.91 };
            view.fov = if role == 5 { 62. } else { 58. };
            clip(name, view, steps)?;
        }
        let (palm, f, start) = life::handover().ok_or("No customer route")?;
        let mut view = aim_from(
            base,
            palm + Vec3::Y * 1.44 + Vec3::Y.cross(f) * 2.22,
            palm + Vec3::Y * 1.09,
        );
        view.t = start - 0.19;
        view.fov = 53.;
        clip("exchange", view, 168)?;
        file.flush().map_err(|e| e.to_string())?;
    }
    p.cam = base;
    Ok(())
}
