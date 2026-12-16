//! One desktop clock, one simulation. Intermediate frames only submit the
//! prepared reprojection. Keep base statistics separate from output timing.
use super::*;
#[derive(Default)]
pub(super) struct Clock {
    last: Option<Instant>,
    first: Option<Instant>,
    count: u32,
    samples: tune::FrameTimes,
}
impl Clock {
    pub(super) fn base(&mut self, c: &mut Core, now: Instant) {
        if let Some(last) = self.last.replace(now) {
            self.samples
                .push(now.saturating_duration_since(last).as_secs_f32());
        }
        let span = now.saturating_duration_since(*self.first.get_or_insert(now));
        if span >= Duration::from_secs(1) {
            c.hud.dock.fps = self.count as f32 / span.as_secs_f32();
            c.hud.dock.lows = self.samples.lows();
            self.first = Some(now);
            self.count = 0;
        }
        self.count += 1;
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        self.profile.flush(&self.core);
    }
}
impl Session {
    pub(super) fn reset_pacing(&mut self) {
        if let Some(rt) = &mut self.rt {
            rt.reset_history();
        }
        self.next = Instant::now();
        self.clock = Clock::default();
        let d = &mut self.core.hud.dock;
        d.fps = 0.;
        d.lows = (0., 0.);
        d.measured = 0.;
        d.output_lows = (0., 0.);
    }
    pub(super) fn apply_settings(&mut self) {
        use tune::*;
        let d = &mut self.core.hud.dock;
        if d.drag.is_some() {
            return;
        }
        let t = d.tune;
        if self.applied == t {
            return;
        }
        let changed = |i: usize| self.applied.0[i] != t.0[i];
        let resize = [SCALE, RENDER, OUTPUT, ENABLE, STAGE]
            .into_iter()
            .any(changed);
        let cut = resize
            || [RT_ON, DYNAMIC, PASSES, NR, TONE, STRUCTURE]
                .into_iter()
                .any(changed);
        if changed(VSYNC) {
            // DXGI takes its interval at each Present. Reconfigure only the
            // raster surface here, before acquiring its next back buffer.
            if self.rt.is_none() {
                self.cfg.present_mode = t.surface_mode();
                self.surface.configure(&self.core.gpu.device, &self.cfg);
            }
            eprintln!("VSync {}", if t.vsync() { "requested" } else { "off" });
        }
        self.applied = t;
        if cut {
            if let Some(rt) = &mut self.rt {
                rt.cut_scene();
            }
        }
        if resize {
            let (w, h) = self.core.out_size();
            self.core.resize(w, h);
        }
    }
    fn deadline(&mut self, now: Instant) {
        let d = &self.core.hud.dock;
        let fps = if d.interpolating {
            60
        } else {
            d.monitor.cap(d.tune).clamp(1, 240)
        };
        let step = Duration::from_secs_f64(1.0 / fps as f64);
        // Maintain absolute phase despite modest timer jitter. A stalled window
        // gets a fresh deadline instead of trying to play a burst of old frames.
        self.next = if self.next > now || now.duration_since(self.next) >= step {
            now + step
        } else {
            self.next + step
        };
    }
    fn submit(&mut self) -> Result<Option<bool>, String> {
        match &mut self.rt {
            Some(rt) => rt
                .present_tick(&mut self.core, false, None)
                .map_err(|e| format!("Cove present: {e}")),
            None => Ok(None),
        }
    }
    // A one-off update (opening, pausing, swapping HWND, diagnostic) must
    // present its own UI immediately even if the next animation is far away.
    pub(super) fn frame(&mut self) -> Result<(), String> {
        if self.minimized || self.occluded {
            return Ok(());
        }
        if let Some(rt) = &mut self.rt {
            if rt.has_pending() {
                rt.cut_scene();
            }
        }
        let now = Instant::now();
        self.draw_base(now)?;
        while self.submit()? == Some(true) {}
        self.deadline(now);
        Ok(())
    }
    pub(super) fn pulse(&mut self) -> Result<(), String> {
        if self.minimized || self.occluded {
            return Ok(());
        }
        let now = Instant::now();
        if self.submit()? != Some(true) {
            self.draw_base(now)?;
        }
        self.deadline(now);
        Ok(())
    }
}
