//! Submit and read back actual frames for every feature in isolation and
//! together. The check fails if a driver falls back or a crossing interpolates.
use super::*;
use render::fx;
pub(super) fn exercise(r: &mut render::Render, out: &wgpu::Texture) -> Result<(), String> {
    let spec = world::active();
    let requested = fx::available();
    if requested != 7 {
        return Err(format!(
            "Need all render features, adapter reports {requested}"
        ));
    }
    for (i, bits) in [0u32, 1, 2, 4, 7].into_iter().enumerate() {
        let before = r.counters();
        fx::review_set(bits);
        r.history_reset();
        let mut transitions = 0;
        let mut shown = 0;
        let mut rejected = 0;
        for mode in [1u8, 4] {
            let mut c = spec.start(0);
            c.pitch = 0.028;
            c.yaw = 0.;
            weather::scene(&mut c, spec, mode, 10., 21.);
            r.ensure(c)?;
            let mut last = false;
            for n in 0..114 {
                let dt = 1. / 30.;
                c.t += dt;
                weather::advance(&mut c, spec, dt, 0.1, false);
                let up = match n {
                    0..=34 | 59..=77 => 3.3,
                    42..=58 | 94.. => -3.3,
                    _ => 0.,
                };
                if up < 0. {
                    c.float = false;
                }
                c.swim(vec3(0.79, up, 0.) * dt, &r.blocks);
                let delta = c.eye.y - c.sea();
                if delta > 0. && !last || delta < 0. && last {
                    transitions += 1;
                    last = !last;
                }
                if !world::can_swim(c, &r.blocks) {
                    return Err(format!("Blocked {n} at {:?}", c.eye));
                }
                let cmd = r.draw(c, &gfx::view(out), false);
                if fx::flags() != bits {
                    return Err(format!("Requested {bits}, active {}", fx::flags()));
                }
                let capture = if n == 0 {
                    Some(0)
                } else if n == 31 {
                    Some(2)
                } else if delta.abs() < 0.085 && n < 30 {
                    Some(1)
                } else if n == 92 {
                    Some(3)
                } else {
                    None
                };
                if let Some(j) = capture {
                    let pixels = readback(&r.gpu, cmd, out);
                    if pixels
                        .chunks_exact(4)
                        .all(|v| v[0] < 4 && v[1] < 4 && v[2] < 4)
                    {
                        return Err("Blank resolve".into());
                    }
                    gfx::renderer::save_png(
                        Path::new(&format!("check{i}-{mode}-{j}.png")),
                        out.width(),
                        out.height(),
                        &pixels,
                    )?;
                } else {
                    r.gpu.queue.submit(Some(cmd.finish()));
                }
                if delta.abs() < 0.24 {
                    if r.has_pending() {
                        return Err(format!("History crossed sea at {delta}"));
                    }
                    rejected += 1;
                }
                if r.has_pending() {
                    let cmd = r.present_pending(&gfx::view(out), false);
                    r.gpu.queue.submit(Some(cmd.finish()));
                    shown += 1;
                }
                if n % 12 == 0 {
                    r.gpu.device.poll(wgpu::Maintain::Wait);
                    r.check()?;
                }
            }
            r.history_reset();
        }
        let [rt, sr, fg, clear] = std::array::from_fn(|j| r.counters()[j] - before[j]);
        eprintln!("Isolated flags {bits}, 228 base frames, {transitions} crossings, DXR {rt}, DLSS {sr}, interpolated {fg}, history resets {clear}, protected frames {rejected}.");
        if transitions < 8
            || rejected < 4
            || rt != if bits & 1 != 0 { 228 } else { 0 }
            || sr != if bits & 2 != 0 { 228 } else { 0 }
            || fg != shown
            || (bits & 4 != 0) != (fg > 100)
            || bits != 0 && clear < rejected
        {
            return Err("Graphics verification failed".into());
        }
    }
    // With a stationary camera centered on the clownfish, a camera-only
    // velocity pass would return zero on the body. Compare the first frame
    // after a cut with a real moving pose on the same lens.
    let mut cam = spec.start(0);
    cam.t = 6.76;
    r.ensure(cam)?;
    let mut c = r.fish_portrait(cam, 1).ok_or("Missing review fish")?;
    r.ensure(c)?;
    fx::review_set(6);
    r.history_reset();
    let warm = r.draw(c, &gfx::view(out), false);
    r.gpu.queue.submit(Some(warm.finish()));
    c = r
        .school
        .review_swimmer(c)
        .ok_or("No live clownfish with a clear broadside")?;
    r.ensure(c)?;
    r.history_reset();
    for n in 0..3 {
        let cmd = r.draw(c, &gfx::view(out), false);
        let pixels = readback(&r.gpu, cmd, out);
        gfx::renderer::save_png(
            Path::new(&format!("motion{n}.png")),
            out.width(),
            out.height(),
            &pixels,
        )?;
        let z = r.review_velocity();
        let w = z.width() as usize;
        let h = z.height() as usize;
        let enc = r
            .gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        let buf = readback(&r.gpu, enc, z);
        let mut moving = 0;
        let mut total = 0;
        // RG16Float. Compare absolute bit patterns against 0.5 px.
        for y in 4 * h / 10..6 * h / 10 {
            for x in 4 * w / 10..6 * w / 10 {
                let pixel = 4 * (x + y * w);
                let channel = |offset: usize| {
                    u16::from_le_bytes([buf[pixel + offset], buf[pixel + offset + 1]]) & 0x7fff
                };
                let v = channel(0).max(channel(2));
                if v >= 0x7c00 {
                    return Err("Non-finite motion on fish".into());
                }
                moving += usize::from(v > 0x3800);
                total += 1;
            }
        }
        eprintln!("Stationary camera, frame {n}, {moving} / {total} central samples moving.");
        if (n == 0 && moving != 0) || (n > 0 && moving < total / 8) {
            return Err("Missing or stale animal motion".into());
        }
        if r.has_pending() {
            let cmd = r.present_pending(&gfx::view(out), false);
            r.gpu.queue.submit(Some(cmd.finish()));
        }
        c.t += 1. / 30.;
    }
    r.gpu.device.poll(wgpu::Maintain::Wait);
    r.check()
}
