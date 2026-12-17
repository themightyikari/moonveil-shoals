//! Toggle visibility filtering on identical cameras and frozen animation ticks.
//! Timing and screenshot readbacks are intentionally separate runs.
use super::*;
pub(super) fn run(r: &mut render::Render, output: &wgpu::Texture) -> Result<(), String> {
    render::fx::review_set(0);
    let isle = atoll::islands(world::active().seed)[0];
    let chart = atlas::points().ok_or("Need active atlas")?;
    let mut views = vec![
        (
            "meadow".to_owned(),
            atoll::view(Camera::new(), atoll::stop(0, 18)),
        ),
        (
            "ridge".into(),
            atoll::view(Camera::new(), atoll::stop(0, 17)),
        ),
        ("reef".into(), chart[0]),
    ];
    for k in [0, 1, 5] {
        views.push((
            format!("land{k}"),
            atoll::view(Camera::new(), atoll::stop(0, k + 14)),
        ));
    }
    let mut beaches = Vec::new();
    for (kind, foot) in littoral::stops() {
        if beaches.contains(&kind) {
            continue;
        }
        if let Some(c) = pilot::beach_arrival(Camera::new(), foot) {
            beaches.push(kind);
            views.push((format!("shore{}", kind as usize), c));
        }
    }
    for k in [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11] {
        let base = caverns::view(Camera::new(), isle, k);
        views.push((format!("opening{k}"), base));
        if k == 4 || k == 8 || k == 10 {
            for (j, turn) in [-1.4, 0.72, 2.97].into_iter().enumerate() {
                let mut other = base;
                other.yaw += turn;
                views.push((format!("opening{k}-turn{j}"), other));
            }
        }
    }
    for (k, s) in terrain::sites().iter().enumerate() {
        views.push((format!("landing{k}"), s.entry(Camera::new())))
    }
    let mut log=String::from("view,covered_cells,skipped_boxes,source_triangles_skipped,reference_triangles,selected_triangles,changed_pixels,changed_gt_8,max_delta,mean_delta,water_before,water_after,horizon_before,horizon_after\n");
    let surface = gfx::view(output);
    let capture = |r: &mut render::Render, c| {
        let e = r.draw(c, &surface, false);
        readback(&r.gpu, e, output)
    };
    for (name, mut c) in views {
        c.t = 5.5;
        r.ensure(c)?;
        r.history_reset();
        r.occlusion_enabled(true);
        let clock = std::time::Instant::now();
        loop {
            let cmd = r.draw(c, &surface, false);
            let f = r.gpu.queue.submit(Some(cmd.finish()));
            r.gpu.device.poll(wgpu::Maintain::WaitForSubmissionIndex(f));
            if r.occlusion_costs()[0] > 0 || clock.elapsed().as_millis() > 180 {
                break;
            }
        }
        r.occlusion_enabled(false);
        let a = capture(r, c);
        let orig = r.detail_costs[1];
        let [wo, ho] = r.surface_costs();
        r.occlusion_enabled(true);
        let b = capture(r, c);
        let shown = r.detail_costs[1];
        let [wn, hn] = r.surface_costs();
        r.check()?;
        let [cells, boxes, pruned] = r.occlusion_costs();
        let (mut changed, mut significant, mut peak, mut sum) = (0, 0, 0, 0u64);
        for (x, y) in a.chunks_exact(4).zip(b.chunks_exact(4)) {
            let diffs = [0, 1, 2].map(|i| x[i].abs_diff(y[i]));
            let max = *diffs.iter().max().unwrap();
            if max > 0 {
                changed += 1;
            }
            if max > 8 {
                significant += 1;
            }
            peak = peak.max(max);
            sum += diffs.iter().map(|&v| u64::from(v)).sum::<u64>();
        }
        let err = sum as f64 / (output.width() * output.height() * 3) as f64;
        log+=&format!("{name},{cells},{boxes},{pruned},{orig},{shown},{changed},{significant},{peak},{err:.6},{wo},{wn},{ho},{hn}\n");
        for (tag, pixels) in [("on", &b), ("off", &a)] {
            gfx::renderer::save_png(
                Path::new(&format!("{name}-{tag}.png")),
                output.width(),
                output.height(),
                pixels,
            )?;
        }
        std::fs::write("visibility.csv", &log).map_err(|e| e.to_string())?;
    }
    Ok(())
}
