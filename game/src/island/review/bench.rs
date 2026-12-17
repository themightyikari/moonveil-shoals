//! Reproducible latency run. Fence each submitted frame. Keep image readbacks,
//! file output and scene arrival outside the measured interval.
use super::*;
use std::time::Instant;

fn stats(times: &[f64]) -> [f64; 6] {
    let mut t = times.to_vec();
    t.sort_by(f64::total_cmp);
    let n = t.len();
    let low = |d: usize| {
        let k = n.div_ceil(d);
        1000. * k as f64 / t[n - k..].iter().sum::<f64>()
    };
    [
        low(1),
        low(100),
        low(1000),
        t[n - n.div_ceil(100)],
        t[n - n.div_ceil(1000)],
        t[n - 1],
    ]
}
pub(super) fn run(
    r: &mut render::Render,
    output: &wgpu::Texture,
    args: &[String],
) -> Result<(), String> {
    if args.iter().any(|s| s == "--full-geometry") {
        return Err("LOD benchmark needs adaptive geometry".into());
    }
    let frames = args
        .windows(2)
        .find(|a| a[0] == "--frames")
        .and_then(|a| a[1].parse::<usize>().ok())
        .unwrap_or(3000)
        .clamp(30, 36000);
    render::fx::review_set(0);
    let mut hud = pilot::Pilot::new();
    let island = atoll::islands(world::active().seed)[0];
    let chart = atlas::points().ok_or("Missing chart")?;
    let mut totals=String::from("location,frames,average_fps,low_1_fps,low_0.1_fps,p99_ms,p99.9_ms,max_ms,near,mid,far,stream_waits\n");
    let view = gfx::view(output);
    for (name, base) in [
        ("meadow", atoll::view(Camera::new(), atoll::stop(0, 18))),
        ("reef", chart[0]),
        ("cave", caverns::view(Camera::new(), island, 4)),
        ("grotto", caverns::view(Camera::new(), island, 8)),
    ] {
        eprintln!("Arriving at {name} {:?}", base.eye);
        r.ensure(base)?;
        r.history_reset();
        let mut samples = Vec::with_capacity(frames);
        let mut prev = base;
        let mut waits = 0;
        let mut intervals = Vec::with_capacity(frames);
        let mut masks = Vec::with_capacity(frames);
        for f in 0..frames + 120 {
            let start = Instant::now();
            let t = f as f32 / 60.;
            let mut c = base;
            c.t = 5.5 + t;
            c.yaw += 0.89 * (t * 0.36).sin() + 0.19 * (t * 0.65).sin();
            c.pitch += 0.12 * (t * 0.51).sin();
            let offset = 0.33 * (t * 0.7).sin() * vec3(base.yaw.cos(), 0., base.yaw.sin());
            c.eye += offset;
            let velocity = (c.eye - prev.eye) * 60.;
            while !r.advance(c, velocity)? {
                waits += 1;
                if start.elapsed().as_secs() > 10 {
                    return Err("Tile wait exceeded 10 seconds".into());
                }
                r.gpu.queue.submit(std::iter::empty());
                std::thread::yield_now();
            }
            hud.guide(r, c, output.width(), output.height());
            let ui_ms = start.elapsed().as_secs_f64() * 1000.;
            let e = r.draw(c, &view, true);
            let enc_ms = start.elapsed().as_secs_f64() * 1000.;
            let id = r.gpu.queue.submit(Some(e.finish()));
            let submit_ms = start.elapsed().as_secs_f64() * 1000.;
            r.gpu
                .device
                .poll(wgpu::Maintain::WaitForSubmissionIndex(id));
            let elapsed = start.elapsed().as_secs_f64() * 1000.;
            prev = c;
            if f >= 120 {
                let mut cost = r.detail_costs;
                for animal in r.animal_costs() {
                    for k in 0..5 {
                        cost[k] += animal[k]
                    }
                }
                samples.push((elapsed, cost));
                intervals.push([
                    ui_ms,
                    enc_ms - ui_ms,
                    submit_ms - enc_ms,
                    elapsed - submit_ms,
                ]);
                masks.push(r.occlusion_costs());
                if samples.len() % 500 == 0 {
                    eprintln!("{name} {} / {frames}, latest {elapsed:.2}ms", samples.len())
                }
            }
        }
        r.check()?;
        let mut csv = String::from("frame,ms,full,selected,near,mid,far,advance_hud_ms,encode_ms,submit_ms,wait_ms,covered_cells,skipped_boxes,skipped_full_triangles\n");
        let avg = |x: &[f64]| x.iter().sum::<f64>() / x.len() as f64;
        eprintln!("Stages {name} mean {:.2}ms, {:.2}M triangles, advance+huds / encode / submit / wait {:?}",
            avg(&samples.iter().map(|v|v.0).collect::<Vec<_>>()),avg(&samples.iter().map(|v|v.1[1] as f64).collect::<Vec<_>>())/1e6,
            [0,1,2,3].map(|j|(100.*avg(&intervals.iter().map(|x|x[j]).collect::<Vec<f64>>())).round()/100.));
        let mut tiers = [0; 3];
        for (i, (ms, [full, selected, near, mid, far])) in samples.iter().enumerate() {
            let [u, e, s, w] = intervals[i];
            let [cells, objects, hidden] = masks[i];
            csv += &format!("{i},{ms:.6},{full},{selected},{near},{mid},{far},{u:.5},{e:.5},{s:.5},{w:.5},{cells},{objects},{hidden}\n");
            tiers[0] += near;
            tiers[1] += mid;
            tiers[2] += far;
        }
        let [avg, l1, l01, p99, p999, m] = stats(&samples.iter().map(|v| v.0).collect::<Vec<_>>());
        let [a, b, c] = tiers;
        let line=format!("{name},{frames},{avg:.3},{l1:.3},{l01:.3},{p99:.4},{p999:.4},{m:.4},{a},{b},{c},{waits}\n");
        eprint!("{line}");
        totals += &line;
        std::fs::write(format!("{name}.csv"), csv).map_err(|e| e.to_string())?;
        std::fs::write("summary.csv", &totals).map_err(|e| e.to_string())?;
        let cmd = r.draw(base, &view, false);
        let bytes = readback(&r.gpu, cmd, output);
        gfx::renderer::save_png(
            Path::new(&format!("{name}.png")),
            output.width(),
            output.height(),
            &bytes,
        )?;
    }
    Ok(())
}
#[test]
fn tail_mean() {
    let mut t = vec![10.; 3000];
    t[0] = 40.;
    t[100] = 20.;
    t[101] = 30.;
    let [avg, l1, l01, p99, p999, worst] = stats(&t);
    assert!((avg - 3000000. / 30060.).abs() < 1e-6);
    assert!((l1 - 30000. / 360.).abs() < 1e-6);
    assert!((l01 - 1000. / 30.).abs() < 1e-6);
    assert_eq!([p99, p999, worst], [10., 20., 40.]);
}
