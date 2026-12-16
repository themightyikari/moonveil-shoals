//! Explicit, finite desktop diagnostics. Native and enhanced captures share
//! the same frozen simulation, camera, clock, aspect, materials and fish.
//! Only the seeded simulation is allowed to produce review images.
use super::*;
use crate::tune::*;
use std::fmt::Write;
use std::path::Path;

impl Session {
    fn review_save(&mut self, name: &str) -> Result<(), String> {
        if !self.core.is_demo() {
            return Err("Demo required for exported images".into());
        }
        let (w, h, data) = self
            .rt
            .as_ref()
            .and_then(|rt| rt.shot(&self.core))
            .ok_or("No DX12 output")?;
        gfx::renderer::save_png(Path::new(name), w, h, &data)
    }
    fn sleep_to_tick(&self) {
        let left = self.next.saturating_duration_since(Instant::now());
        if left > Duration::from_millis(2) {
            std::thread::sleep(left - Duration::from_millis(2));
        }
        while Instant::now() < self.next {
            std::hint::spin_loop();
        }
    }
    fn run_ticks(&mut self, n: usize) -> Result<(), String> {
        for _ in 0..n {
            self.sleep_to_tick();
            self.pulse()?;
        }
        Ok(())
    }
    fn summary(&self, site: usize, mode: &str) -> String {
        let r = self.rt.as_ref().unwrap();
        let d = &self.core.hud.dock;
        format!("SITE {} {} DXR={} SR={} NR={} passes={} stage={} eval={} pending={} in={:?} target={:?} surface={:?} ray_ms={:.2} CPU/GPU={:?} base={:.2} generated={} total={} output={:.2} lows={:.2}/{:.2}",site, mode,d.tracing,d.sr,d.nr_active,d.live_passes,d.live_stage,r.evaluations(),d.pending,d.rendered,d.tune.target(self.core.out_size(),true),self.core.out_size(),d.ray_ms,d.monitor.times(),d.fps,r.output.generated,r.output.count,d.measured,d.output_lows.0,d.output_lows.1)
    }
}
// A finite timing run uses the same event-loop and compositor clock as normal
// playback. Only coverage throttling, user input and profile writes are disabled.
pub(super) struct Benchmark {
    site: usize,
    before: u64,
    times: Vec<f64>,
    last: Option<Instant>,
    crossing: Option<Crossing>,
}
impl Benchmark {
    pub(super) fn start(s: &mut Session) -> Result<Self, String> {
        if s.rt.is_none() || s.core.hud.dock.tune.0[DYNAMIC] == 0 {
            return Err("Benchmark needs DX12 + interpolation".into());
        }
        let mut state = Self {
            site: 0,
            before: 0,
            times: Vec::with_capacity(1200),
            last: None,
            crossing: Crossing::requested(s)?,
        };
        if state.crossing.is_some() && std::env::var("COVE_CROSS_3X").as_deref() == Ok("1") {
            // Exercise the loaded path even when the adapter could run faster.
            // Only the isolated demo verifier can get here.
            s.core.hud.dock.tune.0[CAP] = 20;
            eprintln!("CROSS diagnostic base cap 20, two intermediates");
        }
        state.advance(s);
        Ok(state)
    }
    fn advance(&mut self, s: &mut Session) {
        if let Some(c) = &mut self.crossing {
            if c.pass == c.passes {
                s.quit = true;
                return;
            }
            c.pass += 1;
            c.position(s, 0);
        } else if self.site == 6 {
            s.quit = true;
            return;
        } else {
            s.core.dive.jump(self.site);
            s.core.dive.hold();
            self.site += 1;
        }
        s.reset_pacing();
        self.times.clear();
        self.last = None;
    }
    pub(super) fn record(&mut self, s: &mut Session) -> Result<(), String> {
        let rt = s.rt.as_ref().unwrap();
        if rt.output.count < 130 {
            return Ok(());
        }
        let now = rt.output.last.ok_or("No time recorded")?;
        if let Some(prev) = self.last.replace(now) {
            if prev != now {
                self.times.push((now - prev).as_secs_f64());
            }
        } else {
            self.before = rt.output.generated;
        }
        if let Some(c) = &mut self.crossing {
            let i = self.times.len();
            if i == 0 {
                c.evaluations = rt.evaluations();
            } else if i % LEG == 0 {
                c.generated[i / LEG - 1] = rt.output.generated - self.before;
            }
            if i < LEG * SECTIONS.len() {
                c.position(s, i + 1);
                return Ok(());
            }
            c.report(s, &self.times)?;
            self.advance(s);
            return Ok(());
        }
        if self.times.len() < 1200 {
            return Ok(());
        }
        let gen = rt.output.generated - self.before;
        let times = &mut self.times;
        let frames = times.len();
        let site = self.site;
        let mut data = String::new();
        for t in times.iter() {
            let _ = writeln!(data, "{:.5}", t * 1000.);
        }
        std::fs::write(format!("site-{site}.ms"), data).map_err(|e| e.to_string())?;
        times.sort_by(|a, b| b.total_cmp(a));
        let rate = |n: usize| n as f64 / times[..n].iter().sum::<f64>();
        eprintln!("{}", s.summary(site, "wallpaper"));
        eprintln!("BENCH {site} {frames} frames gen={gen} mean={:.2} low1={:.2} low01={:.2} worst_ms={:.2}",rate(frames),rate(frames/100),rate(frames/1000),1000.*times[0]);
        if gen == 0 || !s.core.hud.dock.tracing || !s.core.hud.dock.sr || rt.evaluations() == 0 {
            return Err(format!("Missing enhanced output at {site}"));
        }
        self.advance(s);
        Ok(())
    }
}

// COVE_CROSS_BENCH=1 or 2 with --verify-wallpaper --demo --cove-bench.
// The route uses the same 130-present warm-up and actual DXGI output timestamps
// as the stationary sites. Never reset interpolation or write files mid-route.
const LEG: usize = 360;
const SECTIONS: [&str; 13] = [
    "Moonveil",
    "Strait",
    "Ruins",
    "JadePassage",
    "Kelp",
    "BlueChannel",
    "Pacific",
    "TidePass",
    "Lagoon",
    "CinderPass",
    "Ember",
    "EmberGate",
    "Abyss",
];
pub(crate) fn crossing_camera(frame: usize) -> (Vec3, f32, f32) {
    Crossing::pose(frame.min(LEG * SECTIONS.len()))
}
#[test]
fn seven_reefs_are_one_unbroken_swim() {
    let dive = crate::dive::Dive::new(&crate::scene::env::build(7));
    let mut failures = Vec::new();
    let mut previous = false;
    let mut distance = 0.;
    let mut last = Crossing::pose(0).0;
    for frame in 0..=LEG * SECTIONS.len() {
        let (eye, _, _) = Crossing::pose(frame);
        let blocked = !dive.water.clear(eye);
        if blocked && !previous {
            failures.push((frame, eye));
        }
        previous = blocked;
        distance += last.distance(eye);
        last = eye;
    }
    assert!(failures.is_empty(), "Blocked sections {failures:?}");
    assert!(distance > 393.);
}
struct Crossing {
    pass: usize,
    passes: usize,
    generated: [u64; SECTIONS.len()],
    evaluations: u32,
    route: Vec<(Vec3, f32, f32)>,
}
impl Crossing {
    fn requested(s: &Session) -> Result<Option<Self>, String> {
        let passes = match std::env::var("COVE_CROSS_BENCH").as_deref() {
            Err(_) | Ok("" | "0") => return Ok(None),
            Ok("1") => 1,
            Ok("2") => 2,
            _ => return Err("Set COVE_CROSS_BENCH to 1 or 2 passes".into()),
        };
        if !s.core.is_demo() {
            return Err("Crossing benchmark requires --demo".into());
        }
        let mut route = Vec::with_capacity(LEG * SECTIONS.len() + 1);
        for frame in 0..=LEG * SECTIONS.len() {
            let (eye, yaw, pitch) = Self::pose(frame);
            if !s.core.dive.water.clear(eye) {
                return Err(format!("Crossing blocked at frame {frame}, {eye:?}"));
            }
            route.push((eye, yaw, pitch));
        }
        Ok(Some(Self {
            pass: 0,
            passes,
            generated: [0; SECTIONS.len()],
            evaluations: 0,
            route,
        }))
    }
    fn pose(frame: usize) -> (Vec3, f32, f32) {
        use glam::vec3;
        // Turn from the old wreck to the channel. At the court entrance
        // pass the bronze threshold, settle at Home and pan toward David.
        let keys = [
            (0, vec3(10.6, -1., -20.), vec3(-1.91, -1.92, -20.45)),
            (LEG, vec3(9., 0., -31.), vec3(6., -0.7, -39.)),
            (2 * LEG, vec3(6., 0., -39.), vec3(6., -2.2, -48.)),
            (2 * LEG + 240, vec3(1., -0.86, -45.), vec3(4., -2.2, -53.)),
            (3 * LEG, vec3(1., -0.86, -45.), vec3(-3., -1.87, -55.)),
            (
                3 * LEG + 92,
                vec3(-11.6, 0.96, -48.),
                vec3(-11.6, -0.75, -57.),
            ),
            (
                3 * LEG + 140,
                vec3(-11.6, -0.4, -53.),
                vec3(-11.6, -0.6, -61.),
            ),
            (4 * LEG, vec3(-11.6, -0.4, -80.), vec3(-11.5, -1., -90.)),
            (
                4 * LEG + 166,
                vec3(-11.5, -0.5, -95.),
                vec3(-5., -1., -101.),
            ),
            (5 * LEG, vec3(0., 0., -95.), vec3(0., -1.91, -111.)),
            (
                5 * LEG + 112,
                vec3(-11.5, -0.5, -95.),
                vec3(-11.5, -1., -106.),
            ),
            (6 * LEG, vec3(-11.5, -0.48, -133.), vec3(-11.5, -1., -146.)),
            (
                6 * LEG + 130,
                vec3(-11.5, -0.48, -151.),
                vec3(-5., -1.5, -159.),
            ),
            (6 * LEG + 244, vec3(0., 0., -151.), vec3(0., -1.8, -166.)),
            (7 * LEG, vec3(0., -0.5, -164.), vec3(1.2, -3.5, -179.5)),
            (7 * LEG + 68, vec3(0., 2.9, -172.), vec3(1., -3.2, -181.5)),
            (7 * LEG + 152, vec3(0., 2.9, -186.), vec3(0., -3., -197.)),
            (7 * LEG + 255, vec3(0., -0.36, -197.), vec3(0., -2.2, -210.)),
            (8 * LEG, vec3(0., -0.36, -211.), vec3(0., -1.07, -224.)),
            (8 * LEG + 128, vec3(0., 0., -223.), vec3(0., -1.35, -237.)),
            (
                8 * LEG + 238,
                vec3(-0.51, -1.08, -228.5),
                vec3(-3.85, -2.45, -234.),
            ),
            (9 * LEG, vec3(0., -0.3, -239.), vec3(-0.4, -1.15, -250.)),
            (
                9 * LEG + 48,
                vec3(6., 0.7, -237.4),
                vec3(9.24, -0.07, -245.),
            ),
            (
                9 * LEG + 80,
                vec3(10., 0.16, -239.),
                vec3(10., -0.68, -252.),
            ),
            (
                9 * LEG + 154,
                vec3(10., -0.38, -254.),
                vec3(2., -0.6, -261.),
            ),
            (9 * LEG + 196, vec3(3., 0.1, -258.), vec3(0., -1.49, -269.)),
            (
                9 * LEG + 239,
                vec3(0., -0.42, -266.),
                vec3(0., -1.97, -280.),
            ),
            (10 * LEG, vec3(0., -0.42, -284.), vec3(0., -1.9, -299.)),
            (10 * LEG + 120, vec3(0., 0., -298.), vec3(0., -1.95, -314.)),
            (
                10 * LEG + 212,
                vec3(-0.94, -1.34, -304.),
                vec3(-4.31, -2.35, -310.),
            ),
            (
                10 * LEG + 294,
                vec3(0.66, -0.76, -311.),
                vec3(6.8, -1.31, -318.),
            ),
            (11 * LEG, vec3(0., -0.5, -317.), vec3(0., -3.21, -329.)),
            (
                11 * LEG + 54,
                vec3(-5.4, 1.22, -320.),
                vec3(-8., -1.9, -329.),
            ),
            (
                11 * LEG + 106,
                vec3(-12., 0.58, -322.),
                vec3(-12., -1.1, -333.),
            ),
            (
                11 * LEG + 192,
                vec3(-12., -0.48, -339.),
                vec3(-12., -0.84, -355.),
            ),
            (
                11 * LEG + 276,
                vec3(-12., -0.78, -353.3),
                vec3(-12., 0.08, -361.),
            ),
            (12 * LEG, vec3(-12., -0.48, -369.), vec3(-11.4, -1.3, -381.)),
            (
                12 * LEG + 46,
                vec3(-12., -0.48, -377.),
                vec3(-3., -1.2, -386.),
            ),
            (12 * LEG + 127, vec3(0., 0., -378.), vec3(0., -1.95, -394.)),
            (
                12 * LEG + 186,
                vec3(-1.05, -1.25, -383.4),
                vec3(-4.26, -2.35, -389.),
            ),
            (
                12 * LEG + 243,
                vec3(0.31, -1.36, -389.),
                vec3(7.7, -1.72, -396.),
            ),
            (
                12 * LEG + 301,
                vec3(0.38, -1.05, -393.),
                vec3(1.4, -3.58, -409.),
            ),
            (13 * LEG, vec3(-1.3, -1.5, -398.), vec3(0., -3.86, -409.7)),
        ];
        let k = keys[1..].partition_point(|key| key.0 < frame);
        let (start, from, a) = keys[k];
        let (end, to, b) = keys[k + 1];
        let t = (frame - start) as f32 / (end - start) as f32;
        let t = t * t * (3. - 2. * t);
        let eye = from.lerp(to, t);
        let v = a.lerp(b, t) - eye;
        (eye, v.x.atan2(-v.z), v.y.atan2(v.x.hypot(v.z)))
    }
    fn position(&self, s: &mut Session, frame: usize) {
        let (eye, yaw, pitch) = self.route[frame];
        s.core.dive.inspect(eye, yaw, pitch);
        s.core.dive.hold(); // Keep the wallpaper presenter active.
    }
    fn report(&self, s: &Session, times: &[f64]) -> Result<(), String> {
        let rt = s.rt.as_ref().unwrap();
        let pass = self.pass;
        eprintln!("{}", s.summary(pass, "crossing"));
        let mut generated = 0;
        for (i, name) in SECTIONS.iter().enumerate() {
            let leg = &times[i * LEG..(i + 1) * LEG];
            let mut data = String::new();
            for t in leg {
                let _ = writeln!(data, "{:.5}", t * 1000.);
            }
            std::fs::write(format!("cross-{pass}-{name}.ms"), data).map_err(|e| e.to_string())?;
            self.stats(name, leg, i * LEG, self.generated[i] - generated);
            generated = self.generated[i];
        }
        self.stats("All", times, 0, generated);
        let d = &s.core.hud.dock;
        if generated == 0 || !d.tracing || !d.sr || rt.evaluations() <= self.evaluations {
            return Err(format!("Missing enhanced output during crossing {pass}"));
        }
        Ok(())
    }
    fn stats(&self, name: &str, times: &[f64], offset: usize, generated: u64) {
        let mut sorted = times.to_vec();
        sorted.sort_by(|a, b| b.total_cmp(a));
        let n = sorted.len();
        // Match the site's slow-tail averages. A sub-1,000 sample section
        // has only one observation for low01, so also report its exact index.
        let rate = |k: usize| k as f64 / sorted[..k].iter().sum::<f64>();
        let worst = offset + 1 + times.iter().position(|&v| v == sorted[0]).unwrap();
        eprintln!("CROSS pass={} section={name} frames={n} gen={generated} mean={:.2} low1={:.2} low01={:.2} worst_ms={:.2} worst_frame={worst}",
            self.pass, rate(n), rate((n / 100).max(1)), rate((n / 1000).max(1)), sorted[0] * 1000.);
    }
}
impl desktop::Host {
    pub(super) fn review(&mut self) -> Result<(), String> {
        if self.s.rt.is_none() {
            return Err("Review needs a DX12 presenter".into());
        }
        let arg = |key: &str| std::env::args().any(|s| s == key);
        let s = &mut self.s;
        s.reset_pacing();
        if arg("--reef-fade") && s.core.is_demo() {
            // Capture real output on both sides of the same dock action.
            // The endpoints use the regular live camera and graphics path.
            s.run_ticks(32)?;
            s.review_save("switch-before.png")?;
            for label in [
                "court", "kelp", "pacific", "lagoon", "ember", "abyss", "cove",
            ] {
                let start_court = s.core.dive.reef();
                s.action(Act::Reef);
                if s.core.dive.reef() == start_court {
                    return Err("Reef button stayed at origin".into());
                }
                s.frame()?;
                let started = Instant::now();
                for (index, at) in [0., 0.72, 1.58].into_iter().enumerate() {
                    while started.elapsed().as_secs_f32() < at {
                        s.run_ticks(1)?;
                    }
                    eprintln!(
                        "Reef {label} {index} at {:.3}s",
                        started.elapsed().as_secs_f32()
                    );
                    s.review_save(&format!("switch-{label}-{index}.png"))?;
                }
                eprintln!("{}", s.summary(0, label));
            }
            s.action(Act::Swim);
            for act in [
                Act::PreviousReef,
                Act::Reef,
                Act::Visit(2),
                Act::Visit(3),
                Act::Visit(4),
                Act::Visit(5),
            ] {
                s.action(act);
                s.frame()?;
                s.run_ticks(9)?;
                if s.core.dive.status() != "Swim" {
                    return Err("Transition lost Swim".into());
                }
            }
            s.run_ticks(96)?;
            if s.core.gpu.errors.load(Ordering::Relaxed) != 0 {
                return Err("GPU validation error during dissolve".into());
            }
            eprintln!("PASS dock switch, reverse mid-transition and Swim");
            return Ok(());
        }
        if arg("--feeding") && s.core.is_demo() {
            // Keep the selected camera fixed while the schools move. This
            // runs only in the isolated demo, without interacting with Explorer.
            s.core.dive.hold();
            s.core.hud.dock.tune.0[DENSITY] = 50;
            s.core.hud.dock.tune.0[FISH] = 51;
            s.run_ticks(45)?;
            s.action(Act::Gpu);
            s.frame()?;
            s.studio_button(42)?;
            s.frame()?;
            s.helm.pointer = None;
            s.frame()?;
            s.review_save("vsync.png")?;
            s.action(Act::Setup);
            s.frame()?;
            s.review_save("gestures.png")?;
            s.action(Act::Close);
            s.frame()?;
            s.helm.pointer = Some((s.cfg.width as f32 * 0.5, s.cfg.height as f32 * 0.5));
            s.action(Act::Feed);
            for (name, steps) in [("flakes", 12), ("gather", 180), ("scatter", 120)] {
                if name == "scatter" {
                    s.action(Act::Disperse);
                }
                for _ in 0..steps {
                    s.core.tick(1. / 30.);
                }
                s.core.frozen = true;
                s.run_ticks(8)?;
                s.review_save(&format!("{name}.png"))?;
                s.core.frozen = false;
            }
            return Ok(());
        }
        s.run_ticks(165)?;
        eprintln!("{}", s.summary(1, "wallpaper"));
        if arg("--cove-probe") {
            s.rt.as_ref().unwrap().probe(&s.core, 1);
        }
        s.action(Act::Swim);
        self.reconcile()?;
        self.s.key(K::KeyW, true);
        self.s.key(K::ArrowRight, true);
        self.s.run_ticks(75)?;
        self.s.key(K::KeyW, false);
        self.s.key(K::ArrowRight, false);
        eprintln!("{}", self.s.summary(1, "swimming"));
        if arg("--cove-probe") {
            self.s.rt.as_ref().unwrap().probe(&self.s.core, 2);
        }
        self.s.action(Act::Hold);
        self.reconcile()?;
        let s = &mut self.s;
        s.run_ticks(70)?;
        eprintln!("{}", s.summary(1, "held"));
        if !s.core.is_demo() {
            return Ok(());
        }
        s.action(Act::Home);
        s.core.frozen = true;
        s.core.dive.hold();
        if arg("--cove-switches") {
            for (enabled, stage, passes, rays) in
                [(1, 1, 2, 1), (1, 2, 1, 1), (0, 1, 1, 0), (1, 1, 1, 1)]
            {
                let d = &mut s.core.hud.dock;
                d.tune.0[ENABLE] = enabled;
                d.tune.0[STAGE] = stage;
                d.tune.0[PASSES] = passes;
                d.tune.0[RT_ON] = rays;
                s.run_ticks(155)?;
                eprintln!(
                    "{}",
                    s.summary(1, &format!("switch {enabled}/{stage}/{passes}/{rays}"))
                );
            }
        }
        // Start fresh after explicit mode changes. PNG readbacks are never
        // included in the timing benchmark.
        s.reset_pacing();
        s.run_ticks(202)?;
        for (act, file) in [
            (Act::Setup, "controls"),
            (Act::Graphs, "performance"),
            (Act::Gpu, "gpu"),
        ] {
            s.action(act);
            s.frame()?;
            s.review_save(&format!("{file}.png"))?;
        }
        for page in 1..4 {
            s.core.hud.dock.page = page;
            s.frame()?;
            s.review_save(&format!("gpu-{page}.png"))?;
        }
        s.action(Act::Close);
        s.helm.hidden = true;
        // Suppress even the small desktop restore button in exported stills.
        s.helm.behind_icons = false;
        let (w, h) = s.core.out_size();
        for i in 0..6 {
            s.core.dive.jump(i);
            s.core.dive.hold();
            s.reset_pacing();
            s.run_ticks(52)?;
            let expected = s.core.camera().view_proj;
            eprintln!("{}", s.summary(i + 1, "captured"));
            s.review_save(&format!("enhanced-{}.png", i + 1))?;
            s.core.renderer.resize(&s.core.gpu, w, h, 1.);
            let old = capture(&mut s.core, &mut s.helm);
            if s.core.camera().view_proj != expected {
                return Err("Camera mismatch".into());
            }
            gfx::renderer::save_png(Path::new(&format!("native-{}.png", i + 1)), w, h, &old)?;
            s.core.resize(w, h);
        }
        Ok(())
    }
}
