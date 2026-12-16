//! Native preview exports. The comparative track is deliberately v1 so Tides
//! can replay the exact same cameras, simulation time and old lighting.
use super::*;

pub(super) fn capture(
    r: &mut render::Render,
    out: &wgpu::Texture,
    args: &[String],
) -> Result<(), String> {
    let spec = world::active();
    let portraits = args.iter().any(|s| s == "--portraits");
    let film = args.iter().any(|s| s == "--tempest-film");
    let mut legacy = Vec::from(b"Moonveil Swim 1 30\n".as_slice());
    let mut stdout = std::io::stdout().lock();
    let mut cam = spec.start(0);
    for i in 0..if film { 450 } else { 8 } {
        if portraits {
            cam = if i < 5 {
                spec.start(0)
            } else {
                world::offshore()[i - 5]
            };
            cam.t = 6.4 + i as f32 * 0.36;
            cam.sky = Default::default();
            r.ensure(cam)?;
            cam = r
                .fish_portrait(cam, i)
                .ok_or_else(|| format!("Cannot locate fish {i}"))?;
            for f in [
                cam.eye.x,
                cam.eye.y,
                cam.eye.z,
                cam.yaw,
                cam.pitch,
                cam.fov,
                cam.t,
                cam.rain,
                cam.band,
                cam.day,
                if cam.float { 1f32 } else { 0. },
            ] {
                legacy.extend_from_slice(&f.to_le_bytes());
            }
        } else if !film {
            let (mode, hour) = [
                (1, 6.23),
                (1, 10.),
                (1, 17.75),
                (1, 23.),
                (2, 7.2),
                (3, 15.),
                (4, 14.),
                (1, 19.01),
            ][i];
            cam = spec.start(0);
            cam.eye = vec3(0., 0.35, 112.);
            cam.float = true;
            weather::scene(&mut cam, spec, mode, hour, 8.2);
            cam.bob();
            let sun = cam.sun();
            cam.yaw = sun.x.atan2(-sun.z);
            cam.pitch = sun.y.asin().clamp(0.05, 0.39);
        } else {
            let n = i % 90;
            let section = i / 90;
            let time = n as f32 / 30.;
            let (mode, hour) = [(1, 13.5), (1, 17.63), (2, 7.8), (4, 13.5), (1, 22.)][section];
            if n == 0 {
                cam = spec.start(if section == 0 || section == 4 { 0 } else { 1 });
                cam.t = 9.;
                weather::scene(&mut cam, spec, mode, hour, 15.);
                if section == 1 {
                    cam.eye = vec3(0., 0.35, 112.);
                    cam.float = true;
                    cam.yaw = cam.sun().x.atan2(-cam.sun().z) - 0.18;
                    cam.pitch = 0.07;
                }
                cam.bob();
            }
            if n > 0 {
                cam.t += 1. / 30.;
                weather::advance(&mut cam, spec, 1. / 30., 0., true);
                cam.yaw += if section == 4 { -0.002 } else { 0.003 };
                if section == 0 {
                    cam.pitch += 0.0022;
                }
                if section == 3 {
                    cam.pitch -= 0.0021;
                }
                let up = if section == 0 {
                    (time - 0.52).clamp(0., 0.5) * 4.4
                } else if section == 3 {
                    -((time - 1.4).clamp(0., 0.45) * 5.)
                } else {
                    0.
                };
                if up < 0. {
                    cam.float = false;
                }
                cam.swim(
                    (cam.dir().with_y(0.).normalize() * 0.44 + Vec3::Y * up) / 30.,
                    &r.blocks,
                );
            }
        }
        r.ensure(cam)?;
        if !world::can_swim(cam, &r.blocks) {
            return Err(format!("Blocked camera {i} at {:?}", cam.eye));
        }
        let cmd = r.draw(cam, &gfx::view(out), false);
        let bytes = readback(&r.gpu, cmd, out);
        if film {
            stdout.write_all(&bytes).map_err(|e| e.to_string())?;
        } else {
            gfx::renderer::save_png(
                Path::new(&format!("view{i:02}.png")),
                out.width(),
                out.height(),
                &bytes,
            )?;
        }
    }
    if portraits {
        let name = format!(
            "Swim-6000-{}-{}-{}-{}.mvisland",
            spec.generator, spec.seed, spec.relief, spec.revision
        );
        std::fs::write(name, legacy).map_err(|e| e.to_string())?;
    }
    Ok(())
}
