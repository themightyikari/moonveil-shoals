//! Real travel stops on the active seed, viewed at the same simulation time
//! as the earlier expedition captures. Exercise input and terrain separately.
use super::*;
pub(super) fn run(r: &mut render::Render, output: &wgpu::Texture) -> Result<(), String> {
    render::fx::review_set(0);
    pilot::Pilot::new().check_map(r)?;
    let mut hud = pilot::Pilot::new();
    let mut frames = Vec::new();
    for i in [0, 1, 3, 4, 5] {
        frames.push((
            format!("land{i}"),
            atoll::view(Camera::new(), atoll::stop(0, 14 + i)),
        ));
    }
    let mut count = [0; 4];
    let mut results = String::from("kind,x,y,z,walked_m,valid\n");
    let mut arrivals = 0;
    for (kind, p) in littoral::stops() {
        let Some(c) = pilot::beach_arrival(Camera::new(), p) else {
            continue;
        };
        let k = kind as usize;
        if count[k] < 2 {
            frames.push((format!("shore{k}-{}", count[k]), c));
            if count[k] == 0 {
                let mut land = c;
                land.yaw += std::f32::consts::PI;
                frames.push((format!("back{k}"), land));
            }
        }
        count[k] += 1;
        let mut stride = c;
        let mut velocity = Vec3::ZERO;
        let dir = c.dir().with_y(0.).normalize_or_zero();
        for _ in 0..55 {
            walking::advance(
                &mut stride,
                dir * 0.057,
                1. / 60.,
                0.,
                &r.blocks,
                &mut velocity,
            );
        }
        let valid = world::can_swim(c, &r.blocks) && world::can_swim(stride, &r.blocks);
        let d = (stride.eye - c.eye).length();
        if valid {
            arrivals += 1;
        }
        results += &format!(
            "{},{:.3},{:.3},{:.3},{:.3},{}\n",
            kind.name(),
            p.x,
            p.y,
            p.z,
            d,
            valid
        );
    }
    std::fs::write("beaches.csv", results).map_err(|e| e.to_string())?;
    eprintln!("Beach arrivals {count:?}, {arrivals} clear");
    if arrivals == 0 {
        return Err("No reachable landing".into());
    }
    let mut report = String::new();
    for (name, mut c) in frames {
        c.t = 5.5;
        r.ensure(c)?;
        r.history_reset();
        let safe = world::can_swim(c, &r.blocks);
        report += &format!("{name} safe={safe} {:?}\n", c.eye);
        for draw_ui in [false, true] {
            if draw_ui && !name.ends_with("-0") {
                continue;
            }
            if draw_ui {
                hud.guide(r, c, output.width(), output.height());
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
    Ok(())
}
