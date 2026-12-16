//! Exercise the same held-key movement, rendering and collision as the window.
use super::*;
use crate::island::review::readback;
use std::{io::Write, path::Path};
pub(in crate::island) fn test_surf(
    r: &mut Render,
    out: &wgpu::Texture,
    film: bool,
) -> Result<(), String> {
    let spec = world::active();
    let mut p = Pilot::new();
    let mut raw = std::io::stdout().lock();
    if !film {
        super::phase::parity(&r.gpu)?;
        for (i, m) in [Menu::None, Menu::Water, Menu::Finds]
            .into_iter()
            .enumerate()
        {
            p.menu = m;
            p.draw(&mut r.painter, out.width() as f32, out.height() as f32);
            let cmd = r.draw(p.cam, &gfx::view(out), true);
            let pixels = readback(&r.gpu, cmd, out);
            gfx::renderer::save_png(
                Path::new(&format!("panel{i}.png")),
                out.width(),
                out.height(),
                &pixels,
            )?;
        }
        p.menu = Menu::None;
    }
    let mut submitted = 0;
    let mut total = 0;
    let mut worst = 0.0f32;
    for offshore in [false, true] {
        let mut start = spec.start(0);
        if offshore {
            start.eye = discoveries::all()
                .iter()
                .find(|s| s.key == 5)
                .ok_or("Missing offshore site")?
                .eye;
            start.eye.y = -2.5;
        }
        start.pitch = 0.02;
        start.yaw = 0.;
        r.ensure(start)?;
        let modes = if film { vec![1] } else { vec![0, 1, 2] };
        for m in modes {
            for rain in if film {
                vec![offshore as u32]
            } else {
                vec![0, 1]
            } {
                surface::review_mode(m, m != 2);
                let fps = if !film && m == 2 { 60 } else { 30 };
                p.cam = start;
                p.cam.t += m as f32 * 2.6;
                p.cam.rain = rain as f32;
                p.cam.band = p.cam.eye.x + 0.18 * p.cam.eye.z;
                p.rain = if rain == 1 { 1 } else { 2 };
                p.vel = Vec3::ZERO;
                if !film {
                    p.cam.eye.y = p.cam.sea() - 0.12;
                    for _ in 0..24 {
                        p.cam.t += 1. / 30.;
                        p.cam.steer(vec3(0., 0.02, 0.02), &r.blocks, false);
                        if p.cam.float {
                            return Err("Shallow swimming engaged float".into());
                        }
                    }
                    p.cam.eye.y = -2.5;
                }
                let mut rose = false;
                let mut dove = false;
                let duration = if film { 10 } else { 5 };
                for i in 0..fps * duration {
                    let dt = 1. / fps as f32;
                    let t = i as f32 * dt;
                    let old = p.cam.eye;
                    p.keys.clear();
                    if t < 1.45 {
                        p.keys.insert(K::Space);
                    }
                    let dive = if film { 8.35 } else { 3.52 };
                    if t >= dive {
                        p.keys.insert(K::KeyC);
                    }
                    if t > 1.65 && t < dive - 0.3 {
                        p.keys.insert(K::KeyD);
                    }
                    if film {
                        let a = ((t - 2.) / 6.1).clamp(0., 1.);
                        p.cam.yaw = 1.51 * (std::f32::consts::PI * a).sin().powi(2);
                        p.cam.pitch = 0.014 - 0.35 * ((t - 7.6) / 1.9).clamp(0., 1.);
                    }
                    p.tick(dt, &r.blocks);
                    let step = p.cam.eye.distance(old);
                    worst = worst.max(step);
                    if !world::can_swim(p.cam, &r.blocks)
                        || !step.is_finite()
                        || step > 8. * dt + 0.012
                    {
                        return Err(format!("Surface discontinuity at t={t} mode {m}, rain {rain}: {old:?} to {:?}, step {step}",p.cam.eye));
                    }
                    if p.cam.float && p.cam.motion.emerged >= 0. {
                        rose = true;
                    }
                    if rose && !p.cam.float && p.cam.motion.immersed >= 0. && p.cam.eye.y < -1. {
                        dove = true;
                    }
                    let cmd = r.draw(p.cam, &gfx::view(out), false);
                    let crest = p.cam.eye.y - p.cam.sea();
                    if film {
                        raw.write_all(&readback(&r.gpu, cmd, out))
                            .map_err(|e| e.to_string())?;
                    } else if m == 1 && ((crest.abs() < 0.08 && i % 2 == 0) || i == 2 * fps) {
                        let pixels = readback(&r.gpu, cmd, out);
                        gfx::renderer::save_png(
                            Path::new(&format!("pass{}-{rain}-{i}.png", offshore as u32)),
                            out.width(),
                            out.height(),
                            &pixels,
                        )?;
                    } else {
                        r.gpu.queue.submit(Some(cmd.finish()));
                        if i % 8 == 0 {
                            r.gpu.device.poll(wgpu::Maintain::Wait);
                        }
                    }
                    submitted += 1;
                }
                if !(rose && dove) {
                    return Err(format!(
                        "Missed crossing {offshore} m {m} rain {rain} {rose} {dove} at {:?}",
                        p.cam.eye
                    ));
                }
                total += 1;
                eprintln!("Verified ascent, surface and return {total}, offshore={offshore}, rain={rain}, mode={m}, fps={fps}");
                r.check()?;
            }
        }
    }
    eprintln!("{submitted} rendered frames in {total} round trips. Largest step {worst:.3}m");
    r.check()
}
