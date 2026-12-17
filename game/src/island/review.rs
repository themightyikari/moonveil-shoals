use super::*;
mod gallery;
mod expedition;
mod bench;
mod sight;
mod strand;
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
    if args.iter().any(|s|s=="--temple-walk") {return expedition::passages(&[]).map(|_|())}
    if args.iter().any(|s| s == "--walk-survey") {
        let spec = world::active();
        let mut failures = Vec::new();
        for m in atoll::islands(spec.seed) {
            if spec.generator >= 10 {
                for k in 0..12 {
                    let c = caverns::view(Camera::new(), m, k);
                    let (u, v) = m.local(c.eye);
                    if !world::can_swim(c, &[])
                        || caverns::region(m, u, v, c.eye.y) != Some(k)
                        || (k < 6) != (c.eye.y > 0.3)
                    {
                        failures.push(format!(
                            "Island {} invalid cave {k} at {u} {v} {}",
                            m.id, c.eye.y
                        ));
                    }
                }
            }
            verify_trails(spec, m.id, m, &mut failures);
            verify_coast(m.id, m, &mut failures);
        }
        return if failures.is_empty() {
            Ok(())
        } else {
            Err(failures.join(" / "))
        };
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
    if args.iter().any(|s| s=="--workshop-check") {
       return pilot::review_site(&mut r,&output);
    }
    if args
        .iter()
        .any(|s| matches!(s.as_str(), "--portraits" | "--sky-study" | "--tempest-film"))
    {
        return gallery::capture(&mut r, &output, &args);
    }
    if args.iter().any(|s|s=="--strand-study"){
        strand::run(&mut r,&output)?;
        if !args.iter().any(|s|s=="--visibility-study"){return Ok(())}
    }
    if args.iter().any(|s|s=="--visibility-study"){return sight::run(&mut r,&output)}
    if args.iter().any(|s|s=="--lod-benchmark"){return bench::run(&mut r,&output,&args)}
    if args.iter().any(|s|s=="--expedition-study"){return expedition::gallery(&mut r,&output)}
    if args.iter().any(|s| s == "--detail-study") {
        render::fx::review_set(0);
        let mut log=String::from("view,full_indices_triangles,selected_triangles,near,middle,far,changed_percent,mean_error_255,animal_full,animal_selected,animal_near,animal_mid,animal_far\n");
        let mut list = Vec::new();
        for k in 0..6 {
            list.push((
                format!("land{k}"),
                atoll::view(Camera::new(), atoll::stop(0, k + 14)),
            ));
        }
        let island = atoll::islands(world::active().seed)[0];
        for k in [0, 1, 4, 7, 8, 11] {
            list.push((format!("cave{k}"), caverns::view(Camera::new(), island, k)));
        }
        for (k, c) in atlas::points()
            .ok_or("Missing chart")?
            .iter()
            .enumerate()
            .take(7)
        {
            list.push((format!("reef{k}"), *c));
        }
        list.extend(r.specimen_views());
        for (name, mut c) in list {
            c.t = 5.5;
            r.ensure(c)?;
            // First a warm-up. Hold world time and camera fixed for both submissions.
            let cmd = r.draw(c, &gfx::view(&output), false);
            r.gpu.queue.submit(Some(cmd.finish()));
            let mut pair = Vec::new();
            let mut total = 0;
            let mut whole_animals = 0u64;
            for full in [true, false] {
                r.full_detail = full;
                let cmd = r.draw(c, &gfx::view(&output), false);
                let buf = readback(&r.gpu, cmd, &output);
                r.check()?;
                if full {
                    total = r.detail_costs[1];
                    whole_animals = r.animal_costs().iter().map(|batch| batch[1]).sum();
                }
                let tag = if full { "source" } else { "selected" };
                gfx::renderer::save_png(Path::new(&format!("{name}-{tag}.png")), w, h, &buf)?;
                pair.push(buf);
            }
            let [_, selected, near, mid, far] = r.detail_costs;
            let mut counts = [0u64; 5];
            for batch in r.animal_costs() {
                for (sum, cost) in counts.iter_mut().zip(batch) {
                    *sum += cost;
                }
            }
            let [_, b, x, y, z] = counts;
            let mut changed = 0;
            let mut error = 0u64;
            for (a, b) in pair[0].chunks_exact(4).zip(pair[1].chunks_exact(4)) {
                let rgb = [
                    a[0].abs_diff(b[0]),
                    a[1].abs_diff(b[1]),
                    a[2].abs_diff(b[2]),
                ];
                if rgb.iter().any(|&x| x > 12) {
                    changed += 1;
                }
                error += rgb.into_iter().map(u64::from).sum::<u64>();
            }
            let denom = (w * h) as f64;
            let diff = 100. * changed as f64 / denom;
            let mean = error as f64 / (denom * 3.);
            log.push_str(&format!("{name},{total},{selected},{near},{mid},{far},{diff:.3},{mean:.3},{whole_animals},{b},{x},{y},{z}\n"));
            eprintln!("Detail {name} {total} -> {selected} triangles, changed {diff:.3}%");
            std::fs::write("lod.csv", &log).map_err(|e| e.to_string())?;
        }
        return Ok(());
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
    let wild = args.iter().any(|s| s == "--wild-routes");
    let colonies = args.iter().any(|s| s == "--colony-study");
    let caves = colonies || args.iter().any(|s| s == "--cave-study");
    let quick = args.iter().any(|s| s == "--quick-land");
    if wild {
        let mut pins = Vec::new();
        for m in atoll::islands(spec.seed) {
            pins.push(serde_json::json!({"id":m.id,"name":m.form().name(),"x":m.o.x,"z":m.o.z}));
        }
        std::fs::write("islands.json", serde_json::to_vec(&pins).unwrap())
            .map_err(|e| e.to_string())?;
        let mut pixels = Vec::new();
        for j in -256..256 {
            for i in -256..256 {
                let h = terrain::height(i as f32, j as f32);
                let rgb = if h < 0. {
                    vec3(5., 21., 39.).lerp(vec3(22., 152., 153.), (h * 0.062).exp())
                } else if h < 1.6 {
                    vec3(241., 215., 159.)
                } else {
                    vec3(59., 136., 99.).lerp(vec3(202., 211., 187.), ((h - 1.6) / 37.).min(1.))
                };
                pixels.extend([rgb.x as u8, rgb.y as u8, rgb.z as u8, 255]);
            }
        }
        gfx::renderer::save_png(Path::new("chart.png"), 512, 512, &pixels)?;
        let c = atoll::view(Camera::new(), atoll::stop(0, 7));
        r.ensure(c)?;
        pilot::Pilot::new().review_places(&mut r, c, 0, w, h);
        let cmd = r.draw(c, &gfx::view(&output), true);
        let pixels = readback(&r.gpu, cmd, &output);
        r.check()?;
        gfx::renderer::save_png(Path::new("places.png"), w, h, &pixels)?;
        let mut failures = Vec::new();
        for (id, m) in atoll::islands(spec.seed).into_iter().enumerate() {
            for k in 0..16 {
                if k >= 8 && args.iter().any(|s| s == "--landscapes-only") {
                    break;
                }
                if k < 8 && args.iter().any(|s| s == "--sightings-only") {
                    continue;
                }
                if quick && id > 0 && k > 7 {
                    break;
                }
                let mut c = match k {
                    0..=5 => atoll::view(Camera::new(), atoll::stop(id, k + 14)),
                    6 | 7 => {
                        let mut c = Camera::new();
                        let p = if k == 6 {
                            m.o + vec3(-14., 0.82 * m.extent() + 20., 1.22 * m.extent())
                        } else {
                            m.point(-m.extent() - 8., 37. * upland::anchor(m, 2).z.signum(), 13.)
                        };
                        c.look(p, m.point(0., 4., 0.));
                        c.eye = p;
                        c.float = false;
                        c.fov = if k == 6 { 70. } else { 66. };
                        c
                    }
                    _ => {
                        let Some((c, note)) = r.land_animals().approach(Camera::new(), k - 8, id)
                        else {
                            failures.push(format!("No sighting {id} {k}"));
                            continue;
                        };
                        eprintln!("Sighting {id} {k} {note}");
                        c
                    }
                };
                if k < 6 {
                    let (u, v) = m.local(c.eye);
                    let z = upland::zone(m, u, v);
                    eprintln!(
                        "Inland {id}/{k} {u:.1} {v:.1} height {:.1} {} {}",
                        c.eye.y,
                        z.biome.name(),
                        z.kind.name()
                    );
                }
                r.ensure(c)?;
                if k != 6 && k != 7 && !world::can_swim(c, &r.blocks) {
                    failures.push(format!("Unsafe stop {id} {k}"));
                }
                c.t = 0.;
                let cmd = r.draw(c, &gfx::view(&output), false);
                r.check()?;
                let px = readback(&r.gpu, cmd, &output);
                r.check()?;
                gfx::renderer::save_png(Path::new(&format!("branch-{id}-{k}.png")), w, h, &px)?;
            }
        }
        if let Err(e) = wildlife::audit(spec) {
            failures.push(e);
        }
        if !failures.is_empty() {
            eprintln!("Wildlife review issues {failures:?}");
            return Err(failures.join(" / "));
        }
        if !caves && !args.iter().any(|s| s == "--upland-routes") {
            return Ok(());
        }
    }
    if caves {
        let mut bad = Vec::new();
        for island in atoll::islands(spec.seed) {
            let id = island.id;
            for k in 0..12 {
                let mut c = caverns::view(Camera::new(), island, k);
                let (u, v) = island.local(c.eye);
                let site = caverns::region(island, u, v, c.eye.y);
                let clear = world::can_swim(c, &r.blocks);
                if !clear || site != Some(k) || (k < 6) != (c.eye.y > 0.3) {
                    bad.push(format!(
                        "Island {id} site {k} y {} reported {site:?} clear {clear}",
                        c.eye.y
                    ));
                }
                if id == 0 || !quick {
                    r.ensure(c)?;
                    c.t = 5.5;
                    if spec.generator >= 11 {
                        wildlife::colonies::survey(c, id, k)?;
                    }
                    if id == 0 && k == 4 {
                        pilot::Pilot::new().review_caves(&mut r, c, w, h);
                        let cmd = r.draw(c, &gfx::view(&output), true);
                        let pixels = readback(&r.gpu, cmd, &output);
                        r.check()?;
                        gfx::renderer::save_png(Path::new("caves.png"), w, h, &pixels)?;
                    }
                    let cmd = r.draw(c, &gfx::view(&output), false);
                    let pixels = readback(&r.gpu, cmd, &output);
                    r.check()?;
                    gfx::renderer::save_png(
                        Path::new(&format!("cave-{id}-{k}.png")),
                        w,
                        h,
                        &pixels,
                    )?;
                }
            }
            if spec.generator >= 11 {
                let mut gallery = caverns::gallery_view(Camera::new(), island);
                gallery.t = 5.5;
                r.ensure(gallery)?;
                let title = caverns::gallery_name(island);
                if !world::can_swim(gallery, &r.blocks) {
                    bad.push(format!("Island {id} inaccessible gallery {title}"));
                }
                let cmd = r.draw(gallery, &gfx::view(&output), false);
                let pixels = readback(&r.gpu, cmd, &output);
                r.check()?;
                gfx::renderer::save_png(Path::new(&format!("gallery-{id}.png")), w, h, &pixels)?;
                eprintln!("Cave gallery {id} {title}");
            }
            eprintln!("Cave survey island {id} complete, {} issues", bad.len());
        }
        if colonies && spec.generator >= 11 {
            // Take these after the ordinary gallery so --colony-study does
            // not affect the normal camera poses and animal positions.
            for k in [1, 7] {
                let mut c = caverns::view(Camera::new(), atoll::islands(spec.seed)[0], k);
                r.ensure(c)?;
                for frame in 0..3 {
                    c.t = 6.5 + frame as f32;
                    let target = wildlife::colonies::survey(c, 0, k)?;
                    if frame == 0 {
                        let eye = c.eye;
                        c.look(eye, target);
                        c.eye = eye;
                        c.float = false;
                        c.motion.foot = k < 6;
                        c.fov = 67.;
                    }
                    let cmd = r.draw(c, &gfx::view(&output), false);
                    let pixels = readback(&r.gpu, cmd, &output);
                    r.check()?;
                    gfx::renderer::save_png(
                        Path::new(&format!("colony-0-{k}-{frame}.png")),
                        w,
                        h,
                        &pixels,
                    )?;
                }
            }
        }
        if !bad.is_empty() {
            return Err(bad.join(" / "));
        }
        if !args.iter().any(|s| s == "--upland-routes") {
            return Ok(());
        }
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
    if args.iter().any(|s| s == "--upland-routes") {
        let mut failures = Vec::new();
        for (id, m) in atoll::islands(spec.seed).into_iter().enumerate() {
            for k in 0..if quick {
                0
            } else if spec.generator >= 9 {
                12
            } else {
                10
            } {
                let mut c = upland::view(Camera::new(), id * upland::COUNT + k % upland::COUNT);
                if k >= 10 {
                    c = karst::visit(Camera::new(), m, k - 10);
                }
                if k == 8 {
                    let b = upland::trail(m, 0);
                    let p = upland::standing(m, b[5]);
                    c.look(p, m.point(-19., 32. * upland::sign(m), 2.));
                    c.float = false;
                    c.eye = p;
                    c.motion.foot = true;
                }
                if k == 9 {
                    let p = karst::path(m, 1, 0.85);
                    c.look(p, m.point(karst::axis(m, 0.), 0., 1.));
                    c.float = false;
                    c.eye = p;
                    c.motion.foot = true;
                }
                let px = shot(c, false)?;
                let tag = format!("route-{id}-{k}");
                gfx::renderer::save_png(Path::new(&format!("{tag}.png")), w, h, &px)?;
                if !world::can_swim(c, &[]) {
                    failures.push(format!("{tag} unsafe at {:?}", c.eye));
                }
            }
            verify_trails(spec, id, m, &mut failures);
        }
        if !failures.is_empty() {
            return Err(failures.join(" / "));
        }
        if !args.iter().any(|s| s == "--island-routes") {
            return Ok(());
        }
    }
    if args.iter().any(|s| s == "--island-routes") {
        let mut failures = Vec::new();
        for (id, m) in atoll::islands(spec.seed).into_iter().enumerate() {
            let coast_pictures = !args.iter().any(|s| s == "--skip-water-images");
            for k in 0..10 {
                let mut c = atoll::view(Camera::new(), id * 6 + k % 6);
                if k == 6 {
                    c.look(m.point(-19., 65., 84.), m.o);
                    c.float = false;
                    c.eye = m.point(-19., 65., 84.);
                    c.pitch = -0.82;
                } else if k == 7 || k == 8 {
                    let u: f32 = if k == 7 { 46. } else { -41. };
                    let v = u - 18. * u.signum();
                    c.look(
                        m.point(u, m.stream(u), if k == 7 { -1.9 } else { -5. }),
                        m.point(v, m.stream(v), if k == 7 { -1.8 } else { -5. }),
                    );
                } else if k == 9 {
                    c.look(m.point(0., 9., -3.7), m.point(5., -4., -6.));
                }
                if !coast_pictures {
                    if k != 6 && !world::can_swim(c, &[]) {
                        failures.push(format!("water-{id}-{k} unsafe at {:?}", c.eye));
                    }
                    continue;
                }
                let px = shot(c, false)?;
                let tag = if args.iter().any(|s| s == "--upland-routes") {
                    format!("water-{id}-{k}")
                } else {
                    format!("route-{id}-{k}")
                };
                gfx::renderer::save_png(Path::new(&format!("{tag}.png")), w, h, &px)?;
                if k != 6 && !world::can_swim(c, &[]) {
                    failures.push(format!("{tag} unsafe at {:?}", c.eye));
                }
            }
            verify_coast(id, m, &mut failures);
        }
        if failures.is_empty() {
            return Ok(());
        }
        return Err(failures.join(" / "));
    }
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

fn verify_trails(spec: world::Spec, id: usize, m: atoll::Island, failures: &mut Vec<String>) {
    // Follow each trail with the same gravity and stance transitions as the pilot.
    for k in 0..if spec.generator >= 9 {
        22
    } else if spec.generator >= 8 {
        18
    } else {
        12
    } {
        let points: Vec<_> = if k >= 18 {
            let mut line: Vec<_> = (0..=128)
                .map(|i| karst::crossing(m, k % 2, i as f32 / 128.))
                .collect();
            if k >= 20 {
                line.reverse();
            }
            line
        } else if k >= 12 {
            let mut trail = upland::trail(m, 6 + (k - 12) % 3);
            if k >= 15 {
                trail.reverse()
            }
            trail.map(|q| upland::standing(m, q)).to_vec()
        } else if k < 6 {
            upland::trail(m, k)
                .into_iter()
                .take([7, 8, 5, 4, 8, 8][k])
                .map(|q| upland::standing(m, q))
                .collect()
        } else if k < 9 {
            (0..=48)
                .map(|i| karst::path(m, k - 6, i as f32 / 48.))
                .collect()
        } else if k == 11 {
            (0..=48)
                .map(|i| karst::path(m, 2, i as f32 / 48.))
                .chain((0..=48).rev().map(|i| karst::path(m, 2, i as f32 / 48.)))
                .collect()
        } else {
            (0..=120)
                .map(|i| {
                    let v = (41. - 82. * i as f32 / 120.) * if k == 9 { 1. } else { -1. };
                    let u = karst::axis(m, v);
                    upland::standing(m, vec3(u, 0., v))
                })
                .collect()
        };
        let mut c = upland::view(Camera::new(), id * upland::COUNT);
        c.eye = points[0];
        c.motion.foot = true;
        let mut ok = world::can_swim(c, &[]);
        let mut wet = false;
        let mut distance = 0.;
        let mut steps = 0;
        let dt = 1. / 60.;
        'path: for goal in &points[1..] {
            loop {
                let step = (*goal - c.eye).with_y(0.).clamp_length_max(0.067);
                if step.length() < 0.017 {
                    break;
                }
                c.t += dt;
                let p = c.eye;
                let mut velocity = step / dt;
                walking::advance(&mut c, step, dt, 0., &[], &mut velocity);
                distance += (c.eye - p).with_y(0.).length();
                wet |= !c.motion.foot;
                steps += 1;
                if steps > 2250 || (c.eye - p).length() < 0.0001 || !world::can_swim(c, &[]) {
                    terrain::describe_contact(c.eye + step / 3.);
                    eprintln!("Step failure {steps} from {:?} dir {:?}, height {:?} room {:?} canopy {:?}",m.local(c.eye),step,terrain::walking_height(c.eye+step),terrain::safe(c.eye+step),[0.,0.52,1.1].map(|h|clearance::swimmable(c.eye+step-Vec3::Y*h,0.19)));
                    ok = false;
                    break 'path;
                }
            }
        }
        ok &= if k < 6 || (12..18).contains(&k) {
            c.motion.foot
        } else if k < 9 {
            !c.motion.foot
        } else {
            wet && c.motion.foot
        };
        eprintln!(
            "Island {id} route {k} {distance:.1} m ok={ok} foot={} at {:?} y={:.2}",
            c.motion.foot,
            m.local(c.eye),
            c.eye.y
        );
        if !ok {
            failures.push(format!(
                "Island {id} trail {k} unsafe at {:?} y={:.2}",
                m.local(c.eye),
                c.eye.y
            ));
        }
    }
}
fn verify_coast(id: usize, m: atoll::Island, failures: &mut Vec<String>) {
    // Exercise the actual stance and gravity integrator on both
    // shores, through the two vaults and off the stone quay.
    for path in 0..4 {
        let stop = [0, 5, 1, 2][path];
        let mut c = atoll::view(Camera::new(), id * 6 + stop);
        let dt = 1. / 60.;
        let mut velocity = Vec3::ZERO;
        let mut progressed = 0.;
        let mut worst = 0.0_f32;
        let mut clear = true;
        for n in 0..[171, 560, 780, 780][path] {
            let (u, v) = m.local(c.eye);
            let inc = match path {
                0 => -m.b * 4.6,
                1 => m.b * 4.3,
                _ => {
                    let next = u - if path == 2 { 0.08 } else { -0.08 };
                    let d = m.point(next, m.stream(next), if path == 2 { -1.6 } else { -4.9 });
                    (d - c.eye).clamp_length_max(0.11) / dt
                }
            };
            c.t += dt;
            let old = c.eye;
            let lift = if path == 0 && (20..25).contains(&n) {
                1.
            } else {
                0.
            };
            let dy = if !c.motion.foot && path == 0 {
                velocity.y * 0.97
            } else {
                0.
            };
            velocity = inc.with_y(inc.y + dy);
            walking::advance(&mut c, velocity * dt, dt, lift, &[], &mut velocity);
            worst = worst.max((c.eye - old).length());
            if !world::can_swim(c, &[]) {
                clear = false;
            }
            progressed = if path < 2 { v } else { u };
            if path >= 2 && u.abs() < 10. {
                break;
            }
        }
        let good = match path {
            0 => !c.motion.foot && c.eye.y < 0.,
            1 => c.motion.foot && progressed > -29.,
            _ => progressed.abs() < 10.1,
        };
        let result = format!(
            "Island {id} route {path} ok {good} clear {clear} end {:.2} y {:.2} step {:.3}",
            progressed, c.eye.y, worst
        );
        eprintln!("{result}");
        if !good || !clear {
            failures.push(result);
        }
    }
}
