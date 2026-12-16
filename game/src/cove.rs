use crate::{
    app::{Core, Options},
    gfx::{self, renderer::Frame},
    scene, sys, tune,
};
use glam::{Vec2, Vec3};
use std::sync::{atomic::Ordering, Arc};
use std::time::{Duration, Instant};
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::{ElementState, MouseButton, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{KeyCode as K, PhysicalKey},
    window::{CursorIcon, Fullscreen, Icon, Window, WindowId},
};
mod desktop;
mod dock;
pub(crate) mod loading;
mod loading_art;
pub mod helm;
mod pipeline;
pub(crate) mod profile;
mod review;
use helm::{Act, Helm};
pub(crate) use review::crossing_camera;
use std::collections::HashSet;

pub fn options(demo: bool) -> Options {
    let mut tune = tune::Tune::parse("51,100,75,78,0,103,150,105,12,100,60,2,35,60,35,104,112");
    for i in [tune::VISITORS, tune::RT_ON, tune::ENABLE, tune::DYNAMIC] {
        tune.0[i] = 0;
    }
    Options {
        extras: Default::default(),
        layout: Default::default(),
        tune,
        tab: 1,
        studio: scene::Studio {
            reef: scene::Reef::Moonveil,
            glow: true,
            garden: true,
            life: true,
        },
        demo,
        hour: Some(23.),
        tod: None,
        labels: crate::hud::Labels::Off,
        panel: false,
        help: false,
        scale: Some(1.),
        ui_scale: None,
        seed: 20261208,
    }
}
pub fn paint(core: &mut Core, helm: &mut Helm, full: bool) -> gfx::Globals {
    dock::prepare(core, helm);
    let g = core.build();
    helm.draw(core, full);
    g
}
pub fn capture(core: &mut Core, helm: &mut Helm) -> Vec<u8> {
    let g = paint(core, helm, false);
    let f = Frame {
        globals: g,
        fish: &core.lists,
        bubbles: &core.bubbles,
    };
    core.renderer
        .render_to_image(&core.gpu, &f, Some(&mut core.painter))
}
pub mod tour;
struct Session {
    // Drain external GPU work before dropping the Core or either window.
    rt: Option<crate::rtx::Present>,
    profile: profile::Profile,
    clock: pipeline::Clock,
    applied: tune::Tune,
    instance: wgpu::Instance,
    tour: Option<tour::Tour>,
    core: Core,
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    cfg: wgpu::SurfaceConfiguration,
    helm: Helm,
    keys: HashSet<K>,
    dragging: bool,
    press: Option<(Vec2, Instant)>,
    delta: Vec2,
    last: Instant,
    next: Instant,
    inactive: bool,
    minimized: bool,
    occluded: bool,
    quit: bool,
}
impl Session {
    fn open(
        event_loop: &ActiveEventLoop,
        smoke: bool,
        display: Option<sys::screens::Rect>,
    ) -> Result<Self, String> {
        let mut attrs = Window::default_attributes()
            .with_visible(false)
            .with_title("Moonveil Cove")
            .with_inner_size(LogicalSize::new(1280., 720.))
            .with_min_inner_size(LogicalSize::new(760., 448.))
            .with_window_icon(Icon::from_rgba(sys::icon_rgba(64), 64, 64).ok());
        if let Some(rect) = display {
            attrs = desktop::attributes(rect, false);
        } else if smoke {
            attrs = attrs.with_visible(false).with_active(false)
        }
        let window = Arc::new(event_loop.create_window(attrs).map_err(|e| e.to_string())?);
        let size = window.inner_size();
        let (w, h) = (size.width.max(8), size.height.max(8));
        let demo = std::env::args().any(|a| a == "--demo")
            || (smoke && !std::env::args().any(|a| a == "--live"));
        let mut opts = options(demo);
        let diagnostic =
            smoke || std::env::args().any(|s| s == "--verify-wallpaper" || s == "--cove-review");
        // A live upgrade can resume the saved session without reapplying the
        // wallpaper startup preset. Normal launches still honor the user's pin.
        let startup = display.is_some() && !std::env::args_os().any(|a| a == "--resume-profile");
        let profile = profile::Profile::load(&mut opts, startup, !diagnostic);
        if diagnostic && display.is_some() {
            opts.tune.0[tune::OUTPUT] = 7;
            opts.extras.volume = 0;
            opts.tune.0[tune::ADAPT] = 2;
            if std::env::args().any(|s| s == "--cove-review") {
                opts.tune = tune::Tune::parse("48,100,75,50,40,91,70,100,30,50,30,2,100,100,100,100,130,0,1,1,1,7,4,1,1,35,55,35,10,2,80,0,0,1,0,0,100,2");
            }
        }
        let launched = Instant::now();
        let mark = |phase: &str| {
            if diagnostic {
                eprintln!("Startup {phase} {:.3}s", launched.elapsed().as_secs_f32());
            }
        };
        loading::checkpoint()?;
        crate::rtx::prepare(opts.tune, display.is_some());
        let instance = gfx::new_instance();
        let surface = instance
            .create_surface(window.clone())
            .map_err(|e| e.to_string())?;
        let gpu = gfx::Gpu::new(&instance, Some(&surface), false)?;
        let mut cfg = surface
            .get_default_config(&gpu.adapter, w, h)
            .ok_or("Cannot create graphics surface")?;
        let rt = crate::rtx::Present::open(&gpu, desktop::handle(&window) as isize, w, h);
        if crate::rtx::ready() && rt.is_none() {
            eprintln!("DX12 presenter unavailable. Using raster fallback.");
        }
        let view = if rt.is_some() {
            wgpu::TextureFormat::Bgra8UnormSrgb
        } else {
            let view = cfg.format.add_srgb_suffix();
            if view != cfg.format {
                cfg.view_formats.push(view);
            }
            cfg.present_mode = opts.tune.surface_mode();
            surface.configure(&gpu.device, &cfg);
            view
        };
        mark("presenter");
        loading::complete(loading::Step::Display);
        loading::checkpoint()?;
        let mut core = Core::new(gpu, view, w, h, &opts);
        loading::checkpoint()?;
        mark("renderer");
        let dock = &mut core.hud.dock;
        dock.rtx = rt.is_some();
        dock.wallpaper_rtx = dock.rtx && display.is_some();
        dock.standalone = crate::streamline::standalone();
        dock.sr_available = dock.rtx && crate::streamline::available();
        let applied = dock.tune;
        core.resize(w, h);
        core.warm_up(5.);
        mark("warmup");
        if core.gpu.errors.load(Ordering::Relaxed) > 0 {
            return Err("A Moonveil shader failed to initialize.".into());
        }
        window.set_title("Moonveil   /   The Pearl Cove");
        let now = Instant::now();
        Ok(Self {
            rt,
            profile,
            applied,
            clock: pipeline::Clock::default(),
            instance,
            tour: None,
            core,
            window,
            surface,
            cfg,
            helm: Helm::default(),
            keys: HashSet::new(),
            dragging: false,
            press: None,
            delta: Vec2::ZERO,
            last: now,
            next: now,
            inactive: false,
            minimized: false,
            occluded: false,
            quit: false,
        })
    }
    fn reset_input(&mut self) {
        self.core.hud.dock.release_pointer();
        self.keys.clear();
        self.dragging = false;
        self.press = None;
        self.delta = Vec2::ZERO;
        self.last = Instant::now();
    }
    fn freeze(&mut self) {
        self.reset_input();
        self.reset_pacing();
        if self.helm.paused || self.inactive || self.minimized || self.occluded {
            self.helm.audio.set(0, true);
            self.profile.flush(&self.core);
        }
        self.core
            .pause_sampling(self.helm.paused || self.inactive || self.minimized || self.occluded);
    }
    fn update_size(&mut self, w: u32, h: u32) {
        self.minimized = w < 8 || h < 8;
        self.freeze();
        if !self.minimized {
            self.cfg.width = w;
            self.cfg.height = h;
            if let Some(rt) = &mut self.rt {
                if let Err(e) = rt.resize(w, h) {
                    eprintln!("DX12 resize failed: {e}");
                    self.quit = true;
                    return;
                }
            } else {
                self.surface.configure(&self.core.gpu.device, &self.cfg);
            }
            self.core.resize(w, h)
        }
    }
    fn action(&mut self, act: Act) {
        use Act::*;
        self.press = None;
        if matches!(act, Reef | PreviousReef | Visit(_)) {
            let clean = self.rt.as_ref().and_then(|r| r.last_scene());
            let core = &mut self.core;
            let old = if self.rt.is_none() {
                let globals = core.build();
                Some(Frame {
                    globals,
                    fish: &core.lists,
                    bubbles: &core.bubbles,
                })
            } else {
                None
            };
            core.renderer
                .capture_departure(&core.gpu, clean, old.as_ref());
        } else if matches!(act, Home | Stop(_) | Tour | Pause | Data) {
            self.core.renderer.finish_departure();
        }
        if matches!(
            act,
            Home | Reef | PreviousReef | Visit(_) | Swim | Drift | Hold | Stop(_)
        ) {
            self.tour = None;
            self.helm.touring = false;
        }
        if matches!(
            act,
            Glow | Light | Tour | Data | Home | Reef | PreviousReef | Visit(_) | Stop(_)
        ) {
            if let Some(rt) = &mut self.rt {
                rt.cut_scene();
            }
        }
        match act {
            Studio | Graphs | Gpu | Dock | Photo => self.studio_action(act),
            Tour => {
                self.helm.panel = 0;
                self.helm.paused = false;
                self.freeze();
                self.tour = Some(tour::Tour::new());
                self.helm.touring = true;
            }
            Home | Reef | PreviousReef | Visit(_) | Swim | Drift | Hold | Stop(_) => {
                self.helm.panel = 0;
                self.helm.paused = false;
                self.freeze();
                match act {
                    Home => self.core.dive.home(),
                    Reef | PreviousReef | Visit(_) => {
                        let d = &mut self.core.dive;
                        let manual = d.status() == "Swim";
                        d.select_site(match act {
                            Visit(offset) => d.neighbour(offset),
                            _ => d.adjacent(act == Reef),
                        });
                        if manual {
                            d.swim();
                        }
                    }
                    Swim => self.core.dive.swim(),
                    Drift => self.core.dive.drift(),
                    Hold => self.core.dive.hold(),
                    Stop(i) => self.core.dive.jump(i),
                    _ => {}
                }
            }
            Places | Setup => {
                self.helm.hidden = false;
                let panel = if act == Places { 1 } else { 2 };
                self.helm.panel = if self.helm.panel == panel { 0 } else { panel }
            }
            Hide => {
                self.helm.panel = 0;
                self.helm.hidden = !self.helm.hidden;
            }
            Full if self.helm.wall_session => {}
            Full => self
                .window
                .set_fullscreen(if self.window.fullscreen().is_some() {
                    None
                } else {
                    Some(Fullscreen::Borderless(None))
                }),
            Pause => {
                self.helm.paused = !self.helm.paused;
                self.freeze();
            }
            Data => {
                self.core.set_demo(!self.core.is_demo());
                self.freeze();
            }
            Glow => self.core.studio.glow = !self.core.studio.glow,
            Light => self.core.cycle_time(),
            Larger | Smaller | More | Fewer => {
                let size = matches!(act, Smaller | Larger);
                let n = if size { tune::FISH } else { tune::DENSITY };
                let t = &mut self.core.hud.dock.tune.0[n];
                *t = if matches!(act, Smaller | Fewer) {
                    t.saturating_sub(5)
                } else {
                    *t + 5
                };
                *t = (*t).clamp(if size { 20 } else { 10 }, if size { 110 } else { 100 });
                self.core.world.fish_scale = self.core.hud.dock.tune.factor(tune::FISH);
                self.core.world.density = self.core.hud.dock.tune.0[tune::DENSITY];
            }
            Quit => self.quit = true,
            Close => self.helm.panel = 0,
            Feed | Disperse => self.water_click(act == Disperse),
            Backdrop => {}
        }
        if !self.helm.behind_icons {
            self.window
                .set_cursor_visible(!self.helm.hidden || self.helm.paused);
        }
        self.window.request_redraw()
    }
    fn key(&mut self, k: K, pressed: bool) {
        if !pressed {
            self.keys.remove(&k);
            return;
        }
        if !self.keys.insert(k) {
            return;
        }
        use Act::*;
        use K::*;
        let act = match k {
            Digit1 => Stop(0),
            Digit2 => Stop(1),
            Digit3 => Stop(2),
            Digit4 => Stop(3),
            Digit5 => Stop(4),
            Digit6 => Stop(5),
            Digit7
                if matches!(
                    self.core.dive.reef(),
                    scene::Reef::Ruins
                        | scene::Reef::Kelp
                        | scene::Reef::Pacific
                        | scene::Reef::Lagoon
                        | scene::Reef::Ember
                ) =>
            {
                Stop(6)
            }
            KeyG => Tour,
            KeyH => Hide,
            KeyM => Places,
            F1 => Setup,
            F2 => Studio,
            F3 => Graphs,
            F4 => Gpu,
            F12 => Photo,
            F11 => Full,
            KeyT => Light,
            KeyB => Glow,
            KeyP => Act::Pause,
            KeyL => Data,
            KeyN => Act::Reef,
            KeyR | K::Home => Act::Home,
            Escape if self.helm.wall_session => Hold,
            Escape if self.helm.panel != 0 => Close,
            Escape if self.helm.paused => Act::Pause,
            Escape if self.tour.is_some() || self.core.dive.status() == "Swim" => Drift,
            Escape if self.window.fullscreen().is_some() => Full,
            Escape => Act::Home,
            _ => return,
        };
        self.action(act);
    }
    fn water_click(&mut self, disperse: bool) {
        let Some(pointer @ (x, y)) = self.helm.water_pointer() else {
            return;
        };
        let size = (self.cfg.width, self.cfg.height);
        if x < 0. || y < 0. || x >= size.0 as f32 || y >= size.1 as f32 - self.helm.taskbar {
            return;
        }
        let cam = self.core.camera();
        let (eye, ray) = cam.ray(x, y, size.0 as f32, size.1 as f32);
        // Keep the bait close enough to inspect arrivals. Give a selected
        // visible fish its own flake even when it swims far beyond the bait.
        let spot = self.core.dive.feed_spot(ray, 4.6);
        let message = if disperse {
            self.core.world.disperse(spot.unwrap_or(eye));
            "Fish scattering   ·   Click to feed again"
        } else if let Some(q) = spot {
            let target = helm::pointed_fish(&self.core.world, &cam, pointer, size, |dir, aim| {
                self.core
                    .dive
                    .feed_spot(dir, aim)
                    .is_some_and(|p| p.distance(eye) + 0.65 >= aim)
            })
            .map(|f| f.id);
            self.core.world.feed_at(q, target);
            if self.core.is_demo() {
                "Feeding   ·   Middle click to scatter"
            } else {
                "Feeding   ·   Hover over a fish for stats"
            }
        } else {
            "Aim farther into open water"
        };
        self.helm.feedback = Some((message, Instant::now()));
    }
    fn point(&mut self, x: f32, y: f32) {
        let current = Vec2::new(x, y);
        let mut previous = self.helm.pointer.map(|(a, b)| Vec2::new(a, b));
        if let Some((start, _)) = self.press {
            if current.distance(start) > 7. {
                self.press = None;
                self.tour = None;
                self.helm.touring = false;
                self.dragging = true;
                self.core.dive.swim();
                previous = Some(start);
            }
        }
        if self.dragging && !self.helm.paused {
            if let Some(from) = previous {
                self.delta +=
                    (current - from) * Vec2::new(1., -1.) * (3.6 / self.cfg.height as f32);
            }
        }
        self.helm.pointer = Some((x, y));
        self.studio_motion();
        self.window.set_cursor(if self.dragging {
            CursorIcon::Grabbing
        } else if self.helm.hit().is_some_and(|a| a != Act::Backdrop) {
            CursorIcon::Pointer
        } else {
            CursorIcon::Default
        });
    }
    fn mouse(&mut self, btn: MouseButton, pressed: bool) {
        if !pressed {
            if btn == MouseButton::Left {
                if self.dragging {
                    self.window.set_cursor(CursorIcon::Default);
                }
                self.dragging = false;
                self.core.hud.dock.release_pointer();
                if let Some((start, time)) = self.press.take() {
                    if time.elapsed() <= Duration::from_millis(570)
                        && self
                            .helm
                            .water_pointer()
                            .is_some_and(|(x, y)| start.distance(Vec2::new(x, y)) <= 7.)
                    {
                        self.action(Act::Feed);
                    }
                }
            }
            return;
        }
        self.press = None;
        if let Some(act) = self.helm.hit() {
            if btn == MouseButton::Left {
                self.action(act);
            }
            return;
        }
        if self.dragging {
            return;
        }
        let Some((x, y)) = self.helm.water_pointer() else {
            return;
        };
        match btn {
            MouseButton::Left => self.press = Some((Vec2::new(x, y), Instant::now())),
            MouseButton::Right => self.action(Act::Feed),
            MouseButton::Middle => self.action(Act::Disperse),
            _ => {}
        }
    }
    fn draw_base(&mut self, now: Instant) -> Result<(), String> {
        if self.minimized || self.occluded {
            return Ok(());
        }
        self.apply_settings();
        if let Some(rt) = &mut self.rt {
            rt.begin(self.window.has_focus());
        }
        self.core.hud.dock.monitor.cpu_start = Some(Instant::now());
        self.core.cursor = self.studio_cursor();
        self.core.dive.lens = self.core.hud.dock.camera;
        let dt = (now - self.last).as_secs_f32().min(0.075);
        self.last = now;
        if !self.inactive && !self.helm.paused {
            let key = |k| self.keys.contains(&k) as i32 as f32;
            use K::*;
            let walk = Vec3::new(
                key(KeyD) - key(KeyA),
                key(Space) - key(KeyC),
                key(KeyW) - key(KeyS),
            );
            let turn = Vec2::new(
                key(ArrowRight) - key(ArrowLeft),
                key(ArrowUp) - key(ArrowDown),
            );
            let fast = key(ShiftLeft) + key(ShiftRight) > 0.;
            if walk != Vec3::ZERO || turn != Vec2::ZERO || self.delta != Vec2::ZERO {
                self.tour = None;
                self.helm.touring = false;
            }
            if let Some(tour) = &mut self.tour {
                if !tour.step(&mut self.core.dive, dt) {
                    self.tour = None;
                    self.helm.touring = false;
                    self.core.dive.drift();
                }
            } else {
                self.core
                    .dive
                    .tick(dt, walk, self.delta + turn * dt * 1.48, fast);
            }
            self.core.tick(dt);
        }
        self.delta = Vec2::ZERO;
        self.clock.base(&mut self.core, now);
        if let Some(rt) = &mut self.rt {
            rt.draw(
                &mut self.core,
                &mut self.helm,
                self.window.fullscreen().is_some(),
            )
            .map_err(|e| format!("DX12 draw: {e}"))?;
        } else {
            let back = match self.surface.get_current_texture() {
                Ok(t) => t,
                Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                    self.surface.configure(&self.core.gpu.device, &self.cfg);
                    return Ok(());
                }
                Err(wgpu::SurfaceError::Timeout) => return Ok(()),
                Err(e) => return Err(e.to_string()),
            };
            let image = back.texture.create_view(&wgpu::TextureViewDescriptor {
                format: Some(self.core.renderer.out_format),
                ..Default::default()
            });
            let core = &mut self.core;
            let globals = paint(core, &mut self.helm, self.window.fullscreen().is_some());
            let f = Frame {
                globals,
                fish: &core.lists,
                bubbles: &core.bubbles,
            };
            core.renderer
                .render(&core.gpu, &f, Some(&mut core.painter), &image);
            self.window.pre_present_notify();
            back.present();
            self.core.hud.dock.monitor.cpu_sample();
        }
        if self.core.gpu.errors.load(Ordering::Relaxed) > 0
            || self.core.gpu.lost.load(Ordering::Relaxed)
        {
            return Err("Rendering device failed".into());
        }
        self.profile.update(&self.core);
        Ok(())
    }
}
struct Viewer {
    session: Option<Session>,
    err: Option<String>,
    smoke: bool,
    frames: usize,
    check: Option<Instant>,
}
impl ApplicationHandler for Viewer {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.session.is_some() {
            return;
        }
        let splash = loading::Splash::start(false, self.smoke);
        match Session::open(el, self.smoke, None) {
            Ok(mut s) => {
                if self.smoke {
                    match smoke(&mut s) {
                        Ok(()) => eprintln!("Native surface and controls passed"),
                        Err(e) => self.err = Some(e),
                    }
                    if self.err.is_some() {
                        el.exit();
                        return;
                    }
                    self.check = Some(Instant::now());
                } else {
                    if let Err(error) = s.frame() {
                        self.err = Some(error);
                        el.exit();
                        return;
                    }
                    splash.ready();
                }
                drop(splash);
                if loading::cancelled() {
                    el.exit();
                    return;
                }
                if !self.smoke {
                    s.window.set_visible(true);
                    s.freeze();
                }
                s.window.request_redraw();
                self.session = Some(s)
            }
            Err(e) => {
                self.err = Some(e);
                el.exit()
            }
        }
    }
    fn window_event(&mut self, el: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(s) = self.session.as_mut() else {
            return;
        };
        if id != s.window.id() {
            return;
        }
        match event {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(sz) if !self.smoke => {
                s.update_size(sz.width, sz.height);
                s.window.request_redraw()
            }
            WindowEvent::Occluded(v) if !self.smoke => {
                s.occluded = v;
                s.freeze();
                if !v {
                    s.window.request_redraw()
                }
            }
            WindowEvent::Focused(v) if !self.smoke => {
                s.inactive = !v;
                s.freeze();
                if v {
                    s.window.request_redraw()
                }
            }
            WindowEvent::KeyboardInput { event, .. } if !event.repeat => {
                if s.studio_key(&event) {
                    return;
                }
                if let PhysicalKey::Code(k) = event.physical_key {
                    s.key(k, event.state == ElementState::Pressed)
                }
            }
            WindowEvent::MouseInput { button, state, .. } => {
                s.mouse(button, state == ElementState::Pressed)
            }
            WindowEvent::CursorMoved { position, .. } => {
                s.point(position.x as f32, position.y as f32)
            }
            WindowEvent::CursorLeft { .. } => {
                s.helm.pointer = None;
                s.press = None;
                s.core.hud.dock.release_pointer();
                s.dragging = false
            }
            // Paused frames are repainted only when the window or controls change.
            WindowEvent::RedrawRequested if s.helm.paused && !s.inactive => {
                if let Err(e) = s.frame() {
                    self.err = Some(e);
                    el.exit()
                }
            }
            _ => {}
        }
        if s.quit {
            el.exit()
        }
    }
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        if let Some(s) = &mut self.session {
            if s.inactive || s.minimized || s.occluded || s.helm.paused {
                el.set_control_flow(ControlFlow::Wait);
                return;
            }
            if self
                .check
                .is_some_and(|at| at.elapsed() > Duration::from_secs(10))
            {
                self.err = Some("Redraw loop check timed out".into());
                el.exit();
                return;
            }
            // Drive animation from our deadline. Windows can coalesce or suppress
            // WM_PAINT, especially on covered and non-activating windows.
            let now = Instant::now();
            if now >= s.next {
                if let Err(e) = s.pulse() {
                    self.err = Some(e);
                    el.exit();
                    return;
                }
                if s.next <= now {
                    // Surface recovery or timeout. Allow the compositor to catch up.
                    s.next = Instant::now() + Duration::from_millis(16);
                } else if self.smoke {
                    self.frames += 1;
                    if self.frames >= 10 {
                        eprintln!("Window event loop presented {} frames", self.frames);
                        el.exit();
                        return;
                    }
                }
            }
            el.set_control_flow(ControlFlow::WaitUntil(
                s.next.max(Instant::now() + Duration::from_micros(150)),
            ));
        }
    }
}

fn smoke(s: &mut Session) -> Result<(), String> {
    use MouseButton::Left;
    s.frame()?;
    loading::complete(loading::Step::Frame);
    let (w, h) = (s.cfg.width as f32, s.cfg.height as f32);
    if !s.core.is_demo() {
        if s.core.world.snapshot.entries.is_empty() || s.core.hud.dock.live.selected.is_empty() {
            return Err("No live process sample".into());
        }
        // Confirm the tooltip is reachable from a visible, sampled process.
        // Do not print or save any identifying information.
        let cam = s.core.camera();
        let candidates: Vec<_> = s
            .core
            .world
            .fish
            .iter()
            .filter_map(|f| cam.project(f.pos, w, h))
            .filter(|(p, _)| p.x > 0. && p.x < w && p.y > h * 0.15 && p.y < h * 0.84)
            .collect();
        let mut hit = false;
        for (p, _) in candidates {
            s.helm.pointer = Some((p.x, p.y));
            s.helm.draw(&mut s.core, false);
            if s.helm.readout.is_some() {
                hit = true;
                break;
            }
        }
        s.helm.pointer = None;
        if !hit {
            return Err("Cannot inspect a live fish from the home view".into());
        }
        eprintln!("Live process sample and hover card passed");
    }
    // Exercise the rendered button and hit test at the current dock size.
    let (x, y) = s.helm.center(Act::Swim).ok_or("Missing Swim button")?;
    s.point(x, y);
    if s.helm.hit() != Some(Act::Swim) {
        return Err("Swim button is obstructed".into());
    }
    s.mouse(Left, true);
    s.mouse(Left, false);
    if s.core.dive.status() != "Swim" {
        return Err("Swim button did not activate".into());
    }
    let start = s.core.camera().pos;
    s.point(w * 0.5, h * 0.5);
    s.mouse(Left, true);
    s.point(w * 0.55, h * 0.46);
    s.mouse(Left, false);
    s.key(K::KeyW, true);
    for _ in 0..5 {
        s.last = Instant::now() - Duration::from_millis(30);
        s.frame()?;
    }
    s.key(K::KeyW, false);
    if (s.core.camera().pos - start).length() < 0.035 {
        return Err("No movement".into());
    }
    for k in [
        K::Escape,
        K::Digit3,
        K::KeyM,
        K::Digit6,
        K::KeyB,
        K::KeyT,
        K::KeyH,
        K::KeyH,
        K::F1,
        K::KeyP,
        K::KeyP,
        K::Home,
    ] {
        s.key(k, true);
        s.key(k, false);
        s.frame()?
    }
    if s.core.dive.status() != "Drift" || s.helm.paused {
        return Err("Home state failed".into());
    }
    s.key(K::KeyG, true);
    s.key(K::KeyG, false);
    s.frame()?;
    if s.tour.is_none() {
        return Err("Tour did not start".into());
    }
    s.key(K::KeyA, true);
    s.frame()?;
    s.key(K::KeyA, false);
    if s.tour.is_some() || s.core.dive.status() != "Swim" {
        return Err("Cannot interrupt the tour".into());
    }
    s.mouse(MouseButton::Right, true);
    s.mouse(MouseButton::Right, false);
    s.key(K::KeyP, true);
    s.key(K::KeyP, false);
    let before = s.core.time;
    s.frame()?;
    if before != s.core.time {
        return Err("Pause advanced the simulation".into());
    }
    s.action(Act::Home);
    s.core.gpu.device.poll(wgpu::Maintain::Wait);
    Ok(())
}
pub fn run() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let op = args.next();
    if op.as_deref() == Some("--tour-frames") {
        return crate::survey::movie();
    }
    if op.as_deref() == Some("--survey") {
        return crate::survey::run(std::path::Path::new(
            &args.next().ok_or("Survey output folder required")?,
        ));
    }
    if std::env::args()
        .any(|arg| matches!(arg.as_str(), "--wallpaper" | "-w" | "--verify-wallpaper"))
    {
        return desktop::run();
    }
    let el = EventLoop::new().map_err(|e| e.to_string())?;
    let mut viewer = Viewer {
        session: None,
        err: None,
        frames: 0,
        check: None,
        smoke: std::env::args().any(|a| a == "--verify-window"),
    };
    el.run_app(&mut viewer).map_err(|e| e.to_string())?;
    if loading::cancelled() {
        return Ok(());
    }
    if let Some(error) = viewer.err {
        return Err(error);
    }
    Ok(())
}
