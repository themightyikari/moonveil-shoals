use super::*;
mod gallery;
mod regions;
mod verify;
use std::{io::Write, path::Path};
pub(super) fn readback(gpu: &Gpu, mut enc: wgpu::CommandEncoder, tex: &wgpu::Texture) -> Vec<u8> {
    let (w, h) = (tex.width(), tex.height());
    let row = (w * 4).div_ceil(256) * 256;
    let buf = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("shot readback"),
        size: (row * h) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    enc.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: tex,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buf,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row),
                rows_per_image: Some(h),
            },
        },
        wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
    );
    gpu.queue.submit(Some(enc.finish()));
    let slice = buf.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    gpu.device.poll(wgpu::Maintain::Wait);
    let data = slice.get_mapped_range();
    let bgra = matches!(
        tex.format(),
        wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb
    );
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        let line = &data[(y * row) as usize..(y * row + w * 4) as usize];
        if matches!(
            tex.format(),
            wgpu::TextureFormat::R32Float | wgpu::TextureFormat::Rg16Float
        ) {
            out.extend_from_slice(line);
        } else if bgra {
            for p in line.chunks_exact(4) {
                out.extend_from_slice(&[p[2], p[1], p[0], 255]);
            }
        } else {
            for p in line.chunks_exact(4) {
                out.extend_from_slice(&[p[0], p[1], p[2], 255]);
            }
        }
    }
    out
}

fn check_swim(blocks: &[(Vec3, f32)]) -> Result<(), String> {
    let mut paths = vec![
        (
            "blue hole",
            vec![
                [0., -2.5, 54.],
                [39., -2.5, 51.],
                [39., -34., 51.],
                [90., -34., 51.],
                [90., 0.8, 51.],
            ],
        ),
        ("sea arch", vec![[52., 0.42, 38.], [52., 0.42, -28.]]),
        (
            "return over shelf",
            vec![[90., -2.5, 51.], [39., -2.5, 51.], [0., -2.5, 54.]],
        ),
        (
            "island circuit",
            vec![
                [0., 0.42, 54.],
                [72., 0.42, 54.],
                [72., 0.42, -65.],
                [-76., 0.42, -64.],
                [-76., 0.42, 54.],
                [0., 0.42, 54.],
            ],
        ),
        (
            "kelp",
            vec![[0., -2.5, 54.], [-54., -2.5, 54.], [-54., -3., 38.]],
        ),
    ];
    if world::active().generator >= 3 {
        atlas::verify(blocks)?;
        for x in [-30., 30.] {
            paths.push((
                "bay exit",
                vec![[0., -2.97, 54.], [x, -3., 84.], [x, 0.6, 84.]],
            ));
        }
    }
    for (label, route) in paths {
        let mut cam = Camera::new();
        cam.eye = route[0].into();
        cam.float = cam.eye.y > 0.;
        for &q in &route[1..] {
            let target = Vec3::from(q);
            for _ in 0..900 {
                let delta = target - cam.eye;
                if delta.length() < 0.1 {
                    break;
                }
                cam.t += 0.033;
                cam.swim(delta.clamp_length_max(0.21), blocks);
                if cam.float && (cam.eye - target).with_y(0.).length() < 0.1 {
                    break;
                }
            }
            eprintln!("{label} to {target:?} got {:?}", cam.eye);
            let mut residual = target - cam.eye;
            if target.y >= 0. && cam.float {
                residual.y = 0.;
            }
            if residual.length() > 0.12 {
                return Err(format!("{label} stopped at {:?}", cam.eye));
            }
        }
    }
    Ok(())
}
pub fn run() -> Result<(), String> {
    let start = Instant::now();
    let args: Vec<_> = std::env::args().collect();
    let film = args.iter().position(|a| a == "--island-film");
    if std::env::var_os("MOONVEIL_WORLD_DIR").is_some()
        && std::env::var_os("MOONVEIL_NO_LIGHT").is_some()
    {
        surface::review_caustics_off();
    }
    let (w, h) = (1280, 720);
    let gpu = Gpu::new(&gfx::new_instance(), None, false)?;
    eprintln!("{:?}", gpu.adapter.get_info());
    let f = wgpu::TextureFormat::Rgba8UnormSrgb;
    let output = gfx::target_texture(
        &gpu.device,
        "Review",
        w,
        h,
        f,
        1,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
    );
    let mut r = render::Render::new(gpu, w, h, f, world::active().start(0))?;
    if args
        .iter()
        .any(|s| matches!(s.as_str(), "--portraits" | "--sky-study" | "--tempest-film"))
    {
        return gallery::capture(&mut r, &output, &args);
    }
    if args.iter().any(|s| s == "--biome-tour") {
        return regions::tour(&mut r, &output);
    }
    if args.iter().any(|s| s == "--deep-sites") {
        return regions::deeps(&mut r, &output);
    }
    if args.iter().any(|s| s == "--foragers") {
        return regions::foragers(&mut r, &output);
    }
    if args.iter().any(|s| s == "--habitat-replay") {
        return regions::run(&mut r, &output, &args);
    }
    if args.iter().any(|s| s == "--kelp-probe") {
        return regions::passage(&mut r);
    }
    if args.iter().any(|s| s == "--weather-check") {
        return pilot::weather_check(&mut r, &output);
    }
    if args.iter().any(|s| s == "--fx-check") {
        return verify::exercise(&mut r, &output);
    }
    if args.iter().any(|s| s == "--world-check") {
        return pilot::verify_worlds(&mut r, &output);
    }
    let spec = world::active();
    let fcheck = Camera::new().uniform(w, h);
    if fcheck.viewport != [w as f32, h as f32, 1. / w as f32, 1. / h as f32] {
        return Err("Wrong island viewport".to_owned());
    }
    let signature = world::fingerprint(spec, &r.blocks);
    eprintln!(
        "World {} {:?} terrain {} nav {}",
        spec.seed,
        spec,
        terrain::digest(),
        signature
    );
    if args.iter().any(|s| s == "--digest") {
        for (id, c) in world::landmarks(spec) {
            eprintln!(
                "site {id:016x} at {:?} yaw {} pitch {} clear {}",
                c.eye,
                c.yaw,
                c.pitch,
                world::can_swim(c, &r.blocks)
            );
        }
        return check_swim(&r.blocks);
    }
    if args.iter().any(|s| s == "--swim-movie" || s == "--pace") {
        let film = args.iter().any(|s| s == "--swim-movie");
        let mut out = std::io::stdout().lock();
        let mut pos = spec.start(0);
        let origin = pos.eye;
        let yaw = pos.yaw;
        let mut waits = 0;
        let mut times = Vec::new();
        let mut previous = None;
        let fps = if film { 30 } else { 60 };
        let mut stamp = Instant::now();
        for i in 0..fps * 15 {
            let t = i as f32 / fps as f32;
            let spin = ((t - 0.25) / 3.15).clamp(0., 1.);
            let turn = spin * spin * (3. - 2. * spin);
            pos.yaw = yaw + std::f32::consts::PI * turn;
            pos.pitch = -0.093 - 0.186 * ((t - 4.8) * 0.72).sin().max(0.) * turn;
            let glide = if t < 3.4 {
                0.
            } else if t < 5.4 {
                0.3048
            } else if t < 10.4 {
                3.7
            } else {
                9.5
            };
            let velocity = pos.dir().with_y(0.).normalize() * glide;
            let mut blocked = 0;
            while !r.advance(pos, velocity)? {
                r.gpu.queue.submit(std::iter::empty());
                std::thread::sleep(std::time::Duration::from_millis(2));
                blocked += 1;
                if blocked > 5000 {
                    return Err("Stream stalled".into());
                }
            }
            if blocked > 0 {
                waits += 1
            }
            pos.t = t;
            pos.swim(velocity / fps as f32, &r.blocks);
            if !world::can_swim(pos, &r.blocks) {
                return Err(format!("Clip at {t} {:?}", pos.eye));
            }
            let cmd = r.draw(pos, &gfx::view(&output), false);
            if film {
                out.write_all(&readback(&r.gpu, cmd, &output))
                    .map_err(|e| e.to_string())?;
            } else {
                let fence = r.gpu.queue.submit(Some(cmd.finish()));
                if let Some(tick) = previous.replace(fence) {
                    r.gpu
                        .device
                        .poll(wgpu::Maintain::WaitForSubmissionIndex(tick));
                }
                if i >= 30 {
                    times.push(stamp.elapsed().as_secs_f64() * 1000.);
                }
                stamp = Instant::now();
            }
            if i % fps == 0 {
                eprintln!(
                    "Swim {t:.0}s at {:.2}m {:?}",
                    pos.eye.distance(origin),
                    pos.eye
                );
            }
        }
        eprintln!(
            "Finished {} m, {} terrain waits",
            pos.eye.distance(origin),
            waits
        );
        if !film {
            times.sort_by(f64::total_cmp);
            let n = times.len();
            eprintln!("1280x720 offscreen, {n} submissions after 30 warmup, {:.1} fps, p50 {:.2}ms p99 {:.2}ms max {:.2}ms",1000.*n as f64/times.iter().sum::<f64>(),times[n/2],times[99*n/100],times[n-1]);
        }
        return r.check();
    }
    if args.iter().any(|s| s == "--crossings") {
        return r.crossings(&output);
    }
    if args
        .iter()
        .any(|s| s == "--tides-check" || s == "--tide-film")
    {
        return pilot::test_surf(&mut r, &output, args.iter().any(|s| s == "--tide-film"));
    }
    if args.iter().any(|s| s == "--finds") {
        let sites = discoveries::all();
        let mut failed = vec![];
        for v in sites.iter() {
            let mut cam = v.camera();
            r.ensure(cam)?;
            if !world::can_swim(cam, &r.blocks) {
                failed.push(v.key);
                world::recover(&mut cam, &r.blocks);
            }
            eprintln!(
                "Landmark {} at {:?} from {:?} ({})",
                v.key,
                v.p,
                cam.eye,
                discoveries::NAMES[v.key]
            );
            let cmd = r.draw(cam, &gfx::view(&output), false);
            let pixels = readback(&r.gpu, cmd, &output);
            r.check()?;
            gfx::renderer::save_png(Path::new(&format!("view{:02}.png", v.key)), w, h, &pixels)?;
        }
        if !failed.is_empty() || sites.len() != 14 {
            return Err(format!("{} locations, blocked {failed:?}", sites.len()));
        }
        return Ok(());
    }
    if args.iter().any(|s| s == "--wash") {
        let mut start = spec.start(0);
        start.yaw = 0.;
        start.pitch = 0.025;
        let mut frames = vec![];
        for rain in [0., 1.] {
            let mut cam = start;
            cam.rain = rain;
            cam.band = 0.;
            for k in 0..6 {
                cam.eye.y = cam.sea() + [-0.64, -0.16, 0., 0.12, 0.32, 0.54][k];
                cam.float = false;
                if k >= 4 {
                    cam.motion.emerged = cam.t - 0.26 * (k - 3) as f32;
                }
                frames.push(cam);
            }
            for yaw in [0., 1.42, 3.14, -1.25] {
                let mut f = cam;
                f.yaw = yaw;
                f.float = true;
                f.motion = Default::default();
                f.bob();
                frames.push(f);
            }
        }
        for day in [0.21, 0.04] {
            let mut c = spec.start(1);
            c.day = day;
            frames.push(c);
        }
        for k in 0..7 {
            let mut c = spec.start(0);
            c.eye.y = c.sea() + if k < 4 { 0.32 } else { -0.7 };
            c.pitch = -0.04;
            let ago = [0.25, 0.7, 1.5, 2.4, 0.23, 0.8, 1.45][k];
            if k < 4 {
                c.motion.emerged = c.t - ago;
            } else {
                c.motion.immersed = c.t - ago;
            }
            frames.push(c);
        }
        for (i, cam) in frames.into_iter().enumerate() {
            let cmd = r.draw(cam, &gfx::view(&output), false);
            let bytes = readback(&r.gpu, cmd, &output);
            r.check()?;
            gfx::renderer::save_png(Path::new(&format!("view{i:02}.png")), w, h, &bytes)?;
        }
        return Ok(());
    }
    let probe = args.iter().any(|s| s == "--check-starts");
    let mut shot = |cam: Camera, hud: bool| -> Result<Vec<u8>, String> {
        r.ensure(cam)?;
        if probe {
            let clear = world::can_swim(cam, &r.blocks);
            let mut walk = cam;
            let heading = cam.dir().with_y(0.).normalize_or_zero();
            if clear {
                for _ in 0..120 {
                    walk.t += 0.05 / 3.7;
                    walk.swim(heading * 0.05, &r.blocks);
                }
            }
            let progress = heading.dot(walk.eye - cam.eye);
            eprintln!("Camera probe {clear} {progress}");
        }
        if hud {
            pilot::Pilot::new().draw(&mut r.painter, w as f32, h as f32);
        }
        let e = r.draw(cam, &gfx::view(&output), hud);
        r.check()?;
        let pixels = readback(&r.gpu, e, &output);
        r.check()?;
        Ok(pixels)
    };
    if args.iter().any(|s| s == "--turns" || s == "--swim") {
        let turns = args.iter().any(|s| s == "--turns");
        let mut route = vec![spec.start(0)];
        if turns {
            route.extend(atlas::points().unwrap());
            if spec.generator >= 4 {
                route.extend(world::offshore());
            }
        }
        for (i, start) in route.into_iter().enumerate() {
            let mut cam = start;
            cam.yaw += std::f32::consts::PI;
            cam.pitch = -0.10;
            let travel = cam.dir().with_y(0.).normalize();
            let mut prev = 0.;
            let plan: &[f32] = if turns {
                &[0.6096]
            } else {
                &[
                    0., 0.6096, 3., 6., 10., 14., 18., 22., 27., 33., 40., 48., 56., 68., 80., 96.,
                ]
            };
            for (m, &dist) in plan.iter().enumerate() {
                r.ensure(cam)?;
                for _ in 0..((dist - prev) / 0.12_f32).ceil() as usize {
                    let dx = (dist - prev).min(0.12);
                    cam.swim(travel * dx, &r.blocks);
                    cam.t += dx / 3.;
                    prev += dx;
                }
                r.ensure(cam)?;
                eprintln!(
                    "Swim {i}/{m} from {:?} reached {:?} after {dist:.2}m clear {}",
                    start.eye,
                    cam.eye,
                    world::can_swim(cam, &r.blocks)
                );
                for n in 0..(if turns || m == 1 { 4 } else { 1 }) {
                    let mut c = cam;
                    c.yaw += n as f32 * std::f32::consts::FRAC_PI_2;
                    let e = r.draw(c, &gfx::view(&output), false);
                    let pixels = readback(&r.gpu, e, &output);
                    r.check()?;
                    let k = if turns {
                        i * 4 + n
                    } else if n > 0 {
                        15 + n
                    } else {
                        m
                    };
                    gfx::renderer::save_png(Path::new(&format!("view{k:02}.png")), w, h, &pixels)?;
                }
            }
        }
        return Ok(());
    }
    if args.iter().any(|s| s == "--channels") {
        for (n, (x, z, az)) in [
            (0., 54., 0.),
            (-14., 57., -1.),
            (15., 59., 0.94),
            (16., 71., 2.94),
            (-25., 78., -2.45),
            (0., 80., 3.14),
            (87., 98., 0.4),
            (-157., -125., 1.25),
            (213., 132., -0.6),
            (0., 140., -1.85),
            (1., 257., -2.),
            (400., 350., 1.4),
            (505., -481., 1.),
            (-802., -541., -1.),
        ]
        .into_iter()
        .enumerate()
        {
            let mut c = spec.start(0);
            c.eye = vec3(x, (terrain::rock_top(x, z) + 4.75).clamp(-105., -2.5), z);
            c.yaw = az;
            c.pitch = -0.24;
            if spec.generator < 4 && (c.eye.x.abs() > 253. || c.eye.z.abs() > 253.) {
                continue;
            }
            eprintln!("Channel {n} {:?} yaw {az:.2}", c.eye);
            gfx::renderer::save_png(
                Path::new(&format!("view{n:02}.png")),
                w,
                h,
                &shot(c, false)?,
            )?;
        }
        return Ok(());
    }
    if let Some(index) = film {
        if let Some(flags) = args
            .iter()
            .find_map(|a| a.strip_prefix("--film-fx=")?.parse::<u32>().ok())
        {
            if flags & render::fx::available() != flags {
                return Err("Requested film effects unavailable".into());
            }
            render::fx::review_set(flags);
        }
        let file = args.get(index + 1).ok_or("Supply a .mvisland track")?;
        let mut stdout = std::io::stdout().lock();
        let checking = render::fx::flags();
        for (i, cam) in track::load(Path::new(file))?.into_iter().enumerate() {
            let raw = shot(cam, false)?;
            if checking != 0 {
                if render::fx::flags() != checking {
                    return Err("Effects fell back".into());
                }
                gfx::renderer::save_png(Path::new(&format!("view{i:03}.png")), w, h, &raw)?;
            } else {
                stdout.write_all(&raw).map_err(|e| e.to_string())?;
            }
        }
        return Ok(());
    }
    let mut queue = vec![];
    for i in 0..8 {
        let c = spec.start(i);
        queue.push(c);
    }
    for i in [1, 0, 5, 2] {
        let mut c = queue[i];
        c.rain = 1.;
        c.band = 23.;
        c.bob();
        queue.push(c);
    }
    for (pos, to, day) in [
        ([0., -6.65, 54.], [1., -7., 52.], 1.),
        ([12., 0.5, 44.], [-10., 6., 23.], 1.),
        ([39., -23., 51.], [38., 1., 52.], 1.),
        ([57., -34., 51.], [60., -21., 50.], 1.),
        ([76., -2., -23.], [35., -4., 3.], 1.),
        ([0., 0.5, 54.], [-18., 6., 19.], 0.21),
        ([52., 0.6, 31.], [50., 2., 0.], 0.04),
        ([-43., -2.8, 43.], [-49., -3.5, 29.], 1.),
        ([40., -4., 54.], [48., -8., 43.], 1.),
        ([215., -104., 217.], [190., -115., 181.], 1.),
        ([-6., -2., 50.], [16., -4.2, 56.], 1.),
        ([0., -0.11, 54.], [-4., 3., 16.], 1.),
        ([52., 0.6, 31.], [17., 6., 20.], 0.04),
        ([68., 0.5, -23.], [40., 5., -43.], 0.21),
        ([0., -2.5, 54.], [-12., -3., 43.], 1.),
        ([0., -2.5, 54.], [12., -3., 43.], 1.),
        ([0., -2.5, 54.], [-50., -4., 58.], 1.),
        ([0., -2.5, 54.], [40., -4., 58.], 1.),
        ([-40., 0.4, 64.], [-4., 6., 13.], 1.),
        ([55., 0.4, 6.], [64., 2., -2.], 1.),
        ([0., -3.72, 54.], [-6., -4.8, 40.], 1.),
        ([0., -4.81, 54.], [-2., -4.9, 41.], 1.),
        ([0., -3.58, 54.], [3., -5.2, 43.], 1.),
        ([0., -3.55, 54.], [-6., -5., 42.], 0.04),
        // The original pilot's home camera for side-by-side comparisons.
        ([0., -2.5, 54.], [-3., -2.9, 37.], 1.),
    ] {
        let mut c = Camera::new();
        c.day = day;
        c.look(pos.into(), to.into());
        queue.push(c);
    }
    if let Some(points) = atlas::points() {
        queue.extend(points);
        for (eye, aim) in [
            ([70., 113., 196.], [0., 0., -24.]),
            ([0., 255., -16.], [0., 0., -16.1]),
            ([0., 0.4, 112.], [0., 4., 0.]),
        ] {
            let mut c = Camera::new();
            c.look(eye.into(), aim.into());
            c.float = false;
            c.eye = eye.into();
            let d = (Vec3::from(aim) - c.eye).normalize();
            c.pitch = d.y.asin().max(-1.559);
            c.yaw = d.x.atan2(-d.z);
            c.fov = if c.eye.y > 1. {
                if c.eye.y > 180. {
                    82.
                } else {
                    55.
                }
            } else {
                82.
            };
            queue.push(c);
        }
    }
    if spec.generator >= 4 {
        queue.extend(world::offshore());
    }
    for (i, c) in queue.iter().enumerate() {
        if args.iter().any(|a| a == "--survey") && i != 0 && i != 1 && i < 37 {
            continue;
        }
        if i < 37
            && args.iter().any(|s| s == "--short")
            && !matches!(i, 0 | 1 | 3 | 5 | 32 | 33 | 34 | 35 | 36)
        {
            continue;
        }
        let pixels = shot(*c, false)?;
        if i == 0 {
            eprintln!("First frame {:.3}s", start.elapsed().as_secs_f32());
        }
        eprintln!(
            "View {i} {:?} floor {:.2} top {:.2}",
            c.eye,
            terrain::floor(c.eye.x, c.eye.z),
            terrain::rock_top(c.eye.x, c.eye.z)
        );
        gfx::renderer::save_png(Path::new(&format!("view{i:02}.png")), w, h, &pixels)?;
    }
    gfx::renderer::save_png(Path::new("hud.png"), w, h, &shot(queue[0], true)?)?;
    if spec.generator >= 3 {
        pilot::capture_atlas(&mut r, &output)?;
    }
    check_swim(&r.blocks)
}
