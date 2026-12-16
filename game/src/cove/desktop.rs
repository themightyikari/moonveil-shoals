//! A single simulation with two presentation targets. The shell keeps its
//! child window, while only a user-requested swim gets a keyboard window.
use super::*;
use std::sync::atomic::AtomicU32;
use sys::{
    screens,
    tray::{self, TrayCmd},
    wallpaper as wall,
};
use windows_sys::Win32::{
    Foundation::{HWND, POINT, RECT},
    UI::WindowsAndMessaging::*,
};
use winit::{
    dpi::{PhysicalPosition, PhysicalSize},
    event_loop::EventLoopProxy,
    platform::windows::WindowAttributesExtWindows,
    raw_window_handle::{HasWindowHandle, RawWindowHandle},
    window::WindowAttributes,
};

pub(super) fn handle(w: &Window) -> HWND {
    match w.window_handle().expect("native window").as_raw() {
        RawWindowHandle::Win32(h) => h.hwnd.get() as HWND,
        _ => unreachable!(),
    }
}
fn primary() -> Result<screens::Rect, String> {
    screens::list()
        .first()
        .map(|m| m.rect())
        .ok_or_else(|| "No primary display".to_owned())
}
fn taskbar(rect: screens::Rect) -> f32 {
    let mut work = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    if unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut work as *mut RECT).cast(), 0) } == 0
    {
        return 64.;
    }
    (rect.1 + rect.3 - work.bottom).clamp(0, rect.3 / 3) as f32
}
pub(super) fn attributes(rect: screens::Rect, child: bool) -> WindowAttributes {
    Window::default_attributes()
        .with_title(if child {
            "Moonveil Cove · Wallpaper"
        } else {
            "Moonveil Cove · Swim"
        })
        .with_visible(false)
        .with_active(false)
        .with_decorations(false)
        .with_skip_taskbar(child)
        .with_resizable(false)
        .with_position(PhysicalPosition::new(rect.0, rect.1))
        .with_inner_size(PhysicalSize::new(rect.2 as u32, rect.3 as u32))
        .with_window_icon(Icon::from_rgba(sys::icon_rgba(64), 64, 64).ok())
}

// The helper in the older wallpaper checks the immediate class only. A
// SysListView32 inside another program is not the shell's desktop list.
fn pointer(child: HWND, w: u32, h: u32) -> Option<(f32, f32)> {
    let (x, y) = wall::cursor_on_desktop(child)?;
    if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
        return None;
    }
    let mut pt = POINT { x: 0, y: 0 };
    unsafe {
        if GetCursorPos(&mut pt) == 0 {
            return None;
        }
        let root = wall::root_of(WindowFromPoint(pt));
        if !matches!(wall::class_of(root).as_str(), "Progman" | "WorkerW") {
            return None;
        }
    }
    Some((x as f32, y as f32))
}

// Never consume Explorer's clicks. Only respond to a water click on
// the desktop background. A list view can contain shortcuts as well as
// empty desktop, so check the hovered or selected item on the click edge.
fn background_click(left_release: bool) -> bool {
    let mut pt = POINT { x: 0, y: 0 };
    unsafe {
        if GetCursorPos(&mut pt) == 0 {
            return false;
        }
        let under = WindowFromPoint(pt);
        if under.is_null()
            || !matches!(
                wall::class_of(wall::root_of(under)).as_str(),
                "Progman" | "WorkerW"
            )
        {
            return false;
        }
        if wall::class_of(under) != "SysListView32" {
            return true;
        }
        let query = |message| {
            let mut result = 0usize;
            let ok = SendMessageTimeoutW(under, message, 0, 0, SMTO_ABORTIFHUNG, 20, &mut result);
            (ok != 0).then_some(result as i32)
        };
        // LVM_GETHOTITEM and LVM_GETSELECTEDCOUNT return scalars only.
        query(0x1000 + 61) == Some(-1) && (!left_release || query(0x1000 + 50) == Some(0))
    }
}

#[derive(Default)]
struct Tap {
    down: bool,
    start: Option<((f32, f32), Act, Instant)>,
}
impl Tap {
    fn sample(&mut self, helm: &Helm, down: bool, now: Instant) -> Option<Act> {
        let changed = std::mem::replace(&mut self.down, down) != down;
        let Some(p) = helm.pointer else {
            self.start = None;
            return None;
        };
        if changed && down {
            self.start = helm.tap_action().map(|a| (p, a, now));
        }
        if let Some((a, act, t)) = self.start {
            if (p.0 - a.0).hypot(p.1 - a.1) > 7.
                || now.duration_since(t) > Duration::from_millis(570)
                || helm.tap_action() != Some(act)
            {
                self.start = None;
            } else if changed && !down {
                self.start = None;
                return Some(act);
            }
        }
        None
    }
}
// Only the six camera parameters are persisted. Never write process data.
// The diagnostic uses its own temporary file even if a real view exists.
struct ViewMemory {
    file: std::path::PathBuf,
    last: Option<[f32; 6]>,
    drifting_reef: crate::scene::Reef,
}
impl ViewMemory {
    fn new(verify: bool) -> Self {
        let file = if verify {
            std::env::temp_dir().join(format!("Moonveil-Cove-check-{}.json", std::process::id()))
        } else {
            std::env::var_os("LOCALAPPDATA")
                .map(std::path::PathBuf::from)
                .unwrap_or_else(std::env::temp_dir)
                .join("Moonveil Cove")
                .join("moonveil-view-v1.json")
        };
        Self {
            file,
            last: None,
            drifting_reef: crate::scene::Reef::Moonveil,
        }
    }
    fn restore(&mut self, dive: &mut crate::dive::Dive) -> bool {
        let Ok(bytes) = std::fs::read(&self.file) else {
            return false;
        };
        if let Ok(label) = serde_json::from_slice::<String>(&bytes) {
            use crate::scene::Reef;
            self.drifting_reef = match label.as_str() {
                "Pacific" => Reef::Pacific,
                "Lagoon" => Reef::Lagoon,
                "Ember" => Reef::Ember,
                "Abyss" => Reef::Abyss,
                "Kelp" => Reef::Kelp,
                "Ruins" => Reef::Ruins,
                _ => return false,
            };
            dive.select_site(self.drifting_reef);
            self.last = None;
            return true;
        }
        // Held views written by the original cove are still six numbers.
        let Ok(pose) = serde_json::from_slice::<[f32; 6]>(&bytes) else {
            return false;
        };
        if !dive.restore_pose(pose) {
            return false;
        }
        self.drifting_reef = crate::scene::Reef::Moonveil;
        self.last = Some(pose);
        true
    }
    fn save(
        &mut self,
        pose: Option<[f32; 6]>,
        drifting_reef: crate::scene::Reef,
    ) -> std::io::Result<()> {
        if self.last == pose && drifting_reef == self.drifting_reef {
            return Ok(());
        }
        if pose.is_some() || drifting_reef != crate::scene::Reef::Moonveil {
            if let Some(parent) = self.file.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let tmp = self.file.with_extension("json.new");
            let bytes = match pose {
                Some(values) => serde_json::to_vec(&values)?,
                None => serde_json::to_vec(drifting_reef.name())?,
            };
            std::fs::write(&tmp, bytes)?;
            std::fs::rename(tmp, &self.file)?;
        } else {
            match std::fs::remove_file(&self.file) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
                _ => {}
            }
        }
        self.last = pose;
        self.drifting_reef = drifting_reef;
        Ok(())
    }
}
pub(super) struct Host {
    ticker: Option<sys::vsync::Ticker>,
    tick: bool,
    benchmark: Option<review::Benchmark>,
    view: ViewMemory,
    pub(super) s: Session,
    standby: Arc<Window>,
    spare: wgpu::Surface<'static>,
    child: HWND,
    rect: screens::Rect,
    probe: Instant,
    tap: Tap,
    middle_down: bool,
    had_focus: bool,
    dirty: bool,
    verify: bool,
}
impl Drop for Host {
    fn drop(&mut self) {
        if unsafe { IsWindow(self.child) } != 0 {
            wall::detach(self.child);
            wall::restore_desktop(wall::Restore::Redraw);
        }
    }
}
impl Host {
    fn launch(el: &ActiveEventLoop, verify: bool) -> Result<Self, String> {
        let rect = primary()?;
        let mut s = Session::open(el, false, Some(rect))?;
        // Scene generation can span a resolution change at logon, before
        // the tray starts receiving WM_DISPLAYCHANGE.
        let latest = primary()?;
        if latest != rect {
            s.window
                .set_outer_position(PhysicalPosition::new(latest.0, latest.1));
            let _ = s
                .window
                .request_inner_size(PhysicalSize::new(latest.2 as u32, latest.3 as u32));
        }
        let rect = latest;
        let child_window = Arc::new(
            el.create_window(attributes(rect, true))
                .map_err(|e| e.to_string())?,
        );
        let child = handle(&child_window);
        loading::checkpoint()?;
        let at = wall::attach(child, rect, None)?;
        eprintln!(
            "Cove wallpaper {:?} nested={} {}",
            at.strategy,
            at.nested,
            wall::describe(child)
        );
        let spare = s
            .instance
            .create_surface(child_window.clone())
            .map_err(|e| e.to_string())?;
        if !spare
            .get_capabilities(&s.core.gpu.adapter)
            .formats
            .contains(&s.cfg.format)
        {
            wall::detach(child);
            return Err("Desktop surface format incompatible".into());
        }
        if s.cfg.width != rect.2 as u32 || s.cfg.height != rect.3 as u32 {
            s.update_size(rect.2 as u32, rect.3 as u32);
        }
        if let Some(rt) = &mut s.rt {
            rt.second_view(child as isize, s.cfg.width, s.cfg.height)
                .map_err(|e| format!("Wallpaper swap chain: {e}"))?;
        }
        let mut h = Self {
            ticker: None,
            tick: false,
            benchmark: None,
            view: ViewMemory::new(verify),
            s,
            standby: child_window,
            spare,
            child,
            rect,
            probe: Instant::now(),
            tap: Tap::default(),
            middle_down: false,
            had_focus: false,
            dirty: true,
            verify,
        };
        h.s.helm.wall_session = true;
        h.swap(true);
        if !verify && h.view.restore(&mut h.s.core.dive) {
            eprintln!(
                "Restored {} wallpaper view in {}",
                h.s.core.dive.status(),
                h.s.core.dive.reef().name()
            );
        }
        h.s.frame()?;
        let pos = h.s.helm.center(Act::Swim).ok_or("Missing Swim button")?;
        eprintln!(
            "Wallpaper ready, live={}, process sample={}, Swim {:?}, bottom inset {}",
            !h.s.core.is_demo(),
            !h.s.core.world.snapshot.entries.is_empty(),
            pos,
            h.s.helm.taskbar
        );
        Ok(h)
    }
    fn swap(&mut self, background: bool) {
        let s = &mut self.s;
        std::mem::swap(&mut s.window, &mut self.standby);
        std::mem::swap(&mut s.surface, &mut self.spare);
        if let Some(rt) = &mut s.rt {
            rt.swap_view();
        } else {
            s.surface.configure(&s.core.gpu.device, &s.cfg);
        }
        s.helm.behind_icons = background;
        s.helm.taskbar = if background { taskbar(self.rect) } else { 0. };
        s.core.wallpaper = background;
        s.helm.pointer = None;
        s.helm.panel = 0;
        s.inactive = false;
        s.occluded = false;
        s.minimized = false;
        s.freeze();
        s.next = Instant::now();
        self.had_focus = false;
        self.middle_down = wall::middle_button_down();
        self.tap = Tap {
            down: wall::left_button_down(),
            start: None,
        };
        self.dirty = true;
        self.probe = Instant::now();
    }
    fn remember(&mut self) {
        // The tracking shot supplies a new pose at every present. Never write
        // synthetic benchmark poses to disk, even in the test profile.
        if self.benchmark.is_some() {
            return;
        }
        let pose = self.s.core.dive.held_pose();
        if pose.is_none() && self.s.core.dive.status() != "Drift" {
            return;
        }
        let drifting_reef = if pose.is_none() {
            self.s.core.dive.reef()
        } else {
            crate::scene::Reef::Moonveil
        };
        if self.view.last == pose && drifting_reef == self.view.drifting_reef {
            return;
        }
        self.s.helm.save_failed = match self.view.save(pose, drifting_reef) {
            Ok(()) => {
                eprintln!("Camera saved: {}", self.s.core.dive.status());
                false
            }
            Err(e) => {
                eprintln!("View retained for this session only: {e}");
                self.view.last = pose;
                self.view.drifting_reef = drifting_reef;
                true
            }
        };
    }
    pub(super) fn reconcile(&mut self) -> Result<(), String> {
        let manual = self.s.tour.is_some() || self.s.core.dive.status() == "Swim";
        if !manual {
            // A completed tour goes back to the previous wallpaper. Stopping
            // one with Esc deliberately picks the current shot instead.
            if self.s.core.dive.status() == "Returning" {
                if let Some(pose) = self.view.last {
                    self.s.core.dive.restore_pose(pose);
                }
            }
            self.remember();
        }
        if manual != self.s.helm.behind_icons {
            return Ok(());
        }
        if manual {
            self.swap(false);
            self.s.helm.hidden = false;
            // Populate the front buffer first, keeping the last desktop frame
            // behind it. Do not animate or sample the system a second time.
            self.s.frame()?;
            if !self.verify {
                let w = &self.s.window;
                w.set_cursor_visible(true);
                w.set_visible(true);
                let r = self.rect;
                unsafe {
                    let f = handle(w);
                    ShowWindow(f, SW_RESTORE);
                    SetWindowPos(f, HWND_TOP, r.0, r.1, r.2, r.3, SWP_SHOWWINDOW);
                    SetForegroundWindow(f);
                }
                w.focus_window();
            }
            eprintln!("Swim surface ready");
        } else {
            self.s.window.set_cursor_visible(true);
            self.swap(true);
            self.s.frame()?;
            self.standby.set_visible(false);
            eprintln!("Wallpaper resumed, camera {}", self.s.core.dive.status());
        }
        Ok(())
    }
    fn desktop_middle(&mut self, p: Option<(f32, f32)>, down: bool) {
        if std::mem::replace(&mut self.middle_down, down) || !down {
            return;
        }
        self.s.helm.pointer = p;
        self.tap.start = None;
        if !self.tap.down
            && self.s.helm.water_pointer().is_some()
            && (self.verify || background_click(false))
        {
            self.s.action(Act::Disperse);
            self.dirty = true;
        }
    }
    fn desktop_tap(
        &mut self,
        p: Option<(f32, f32)>,
        down: bool,
        now: Instant,
    ) -> Result<(), String> {
        self.s.helm.pointer = p;
        if self.s.studio_desktop(down) {
            self.tap.down = down;
            self.tap.start = None;
            self.dirty = true;
            return self.reconcile();
        }
        if let Some(act) = self.tap.sample(&self.s.helm, down, now) {
            if act == Act::Feed && (self.middle_down || (!self.verify && !background_click(true))) {
                return Ok(());
            }
            self.s.action(act);
            self.dirty = true;
            self.reconcile()?;
        }
        Ok(())
    }
    fn relayout(&mut self) -> Result<(), String> {
        let rect = primary()?;
        if !self.s.helm.behind_icons {
            self.s.action(Act::Hold);
        }
        self.reconcile()?;
        self.rect = rect;
        self.s.helm.taskbar = taskbar(rect);
        wall::attach(self.child, rect, None)?;
        self.standby
            .set_outer_position(PhysicalPosition::new(rect.0, rect.1));
        let _ = self
            .standby
            .request_inner_size(PhysicalSize::new(rect.2 as u32, rect.3 as u32));
        self.s.update_size(rect.2 as u32, rect.3 as u32);
        if self.s.rt.is_none() {
            self.spare.configure(&self.s.core.gpu.device, &self.s.cfg);
        }
        self.dirty = true;
        Ok(())
    }
    fn cmd(&mut self, cmd: TrayCmd) -> Result<(), String> {
        use TrayCmd::*;
        match cmd {
            OutputTick => {
                self.tick = true;
                if let Some(t) = &self.ticker {
                    t.ack();
                }
                return Ok(());
            }
            DisplaysChanged => return self.relayout(),
            Fullscreen | ToggleWallpaper => self.s.action(Act::Swim),
            EnsureWallpaper | OpenControls => {
                self.s.helm.hidden = false;
                if !self.s.helm.behind_icons {
                    self.s.action(Act::Hold);
                    self.reconcile()?;
                }
                if cmd == OpenControls {
                    self.s.helm.panel = 0;
                    self.s.action(Act::Setup);
                    eprintln!("Shortcut controls opened");
                }
            }
            SnapHome => self.s.action(Act::Home),
            HoldView => self.s.action(Act::Hold),
            TogglePause => self.s.action(Act::Pause),
            Glow => self.s.action(Act::Glow),
            Panel => self.s.action(Act::Hide),
            TimeOfDay => self.s.action(Act::Light),
            Demo => self.s.action(Act::Data),
            Quit => self.s.quit = true,
            _ => {}
        }
        self.dirty = true;
        self.reconcile()
    }
    fn input(&mut self, id: WindowId, event: WindowEvent) -> Result<(), String> {
        if id != self.s.window.id() && id != self.standby.id() {
            return Ok(());
        }
        if matches!(event, WindowEvent::CloseRequested) {
            if id == self.s.window.id() && !self.s.helm.behind_icons {
                self.s.action(Act::Hold);
                self.reconcile()?;
            } else if id == self.s.window.id() {
                self.s.quit = true;
            }
            return Ok(());
        }
        if id != self.s.window.id() || self.s.helm.behind_icons {
            return Ok(());
        }
        match event {
            WindowEvent::Focused(true) => self.had_focus = true,
            WindowEvent::Focused(false) if self.had_focus => {
                self.s.action(Act::Hold);
            }
            WindowEvent::KeyboardInput { event, .. } if !event.repeat => {
                if self.s.studio_key(&event) {
                    self.dirty = true;
                    return self.reconcile();
                }
                if let PhysicalKey::Code(k) = event.physical_key {
                    self.s.key(k, event.state == ElementState::Pressed)
                }
            }
            WindowEvent::MouseInput { button, state, .. } => {
                self.s.mouse(button, state == ElementState::Pressed)
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.s.point(position.x as f32, position.y as f32);
                if self.s.helm.paused && self.s.helm.panel == 3 {
                    self.dirty = true;
                }
                return Ok(());
            }
            WindowEvent::CursorLeft { .. } => {
                self.s.helm.pointer = None;
                self.s.core.hud.dock.release_pointer();
                self.s.press = None;
                self.s.dragging = false;
                return Ok(());
            }
            _ => return Ok(()),
        }
        self.dirty = true;
        self.reconcile()
    }
    fn flags(&self) -> u32 {
        let mut f = 0;
        if self.s.helm.behind_icons {
            f |= tray::F_WALLPAPER
        }
        if self.s.core.dive.held_pose().is_some() {
            f |= tray::F_HELD;
        }
        if self.s.helm.paused {
            f |= tray::F_PAUSED
        }
        if !self.s.helm.hidden {
            f |= tray::F_PANEL
        }
        if self.s.core.is_demo() {
            f |= tray::F_DEMO
        }
        if self.s.core.studio.glow {
            f |= tray::F_GLOW
        }
        f
    }
    fn pump(&mut self) -> Result<Instant, String> {
        let now = Instant::now();
        if self.s.helm.behind_icons && self.benchmark.is_none() {
            if now >= self.probe {
                if unsafe { IsWindow(self.child) } == 0 {
                    return Err("Wallpaper window closed by Explorer".into());
                }
                if primary()? != self.rect {
                    self.relayout()?;
                }
                let covered = wall::desktop_covered(self.child, &[self.rect]);
                if self.s.occluded != covered {
                    self.s.occluded = covered;
                    self.s.freeze();
                    self.middle_down = wall::middle_button_down();
                    self.tap = Tap {
                        down: wall::left_button_down(),
                        start: None,
                    };
                    self.dirty = true;
                    eprintln!("Wallpaper covered={covered}");
                }
                self.probe = now + Duration::from_millis(260);
            }
            if self.s.occluded {
                if let Some(t) = &self.ticker {
                    t.set_step(0);
                }
                self.tick = false;
                return Ok(self.probe);
            }
            let p = pointer(self.child, self.s.cfg.width, self.s.cfg.height);
            self.desktop_middle(p, wall::middle_button_down());
            self.desktop_tap(p, wall::left_button_down(), now)?;
        }
        let paused = self.s.helm.paused;
        let mut delay = Duration::from_millis(if paused { 26 } else { 9 });
        if paused && !self.s.helm.behind_icons {
            delay = Duration::from_secs(1)
        }
        let mut synced = false;
        if let Some(t) = &self.ticker {
            let step = if paused
                || !self.s.core.hud.dock.tune.vsync()
                || !self.s.core.hud.dock.interpolating
            {
                0
            } else {
                t.hz()
                    .and_then(|hz| {
                        sys::vsync::divisor(hz, 60.).filter(|&n| (hz / n as f32 - 60.).abs() < 1.5)
                    })
                    .unwrap_or(0)
            };
            t.set_step(step);
            synced = step != 0 && t.healthy();
        }
        let due = std::mem::take(&mut self.tick);
        // Guard against a stalled compositor while avoiding two submissions on a single vblank.
        let ready = if synced {
            due || now >= self.s.next + Duration::from_millis(46)
        } else {
            now >= self.s.next
        };
        if (self.dirty && paused) || (!paused && ready) {
            let old = self.s.core.dive.status();
            if paused {
                self.s.frame()?;
            } else {
                self.s.pulse()?;
                if let Some(b) = &mut self.benchmark {
                    b.record(&mut self.s)?;
                }
            }
            self.dirty = false;
            if self.s.core.dive.status() != old && self.s.core.dive.status() == "Drift" {
                eprintln!("Slow drift active");
            }
            if self.s.next <= now {
                self.s.next = now + Duration::from_millis(17)
            }
            self.reconcile()?;
        }
        let poll = Instant::now() + delay;
        Ok(if paused || synced {
            poll
        } else if self.s.helm.behind_icons {
            self.s.next.min(poll)
        } else {
            self.s.next
        })
    }
    fn check_food(&mut self) -> Result<(), String> {
        use crate::sim::BubbleKind;
        let has_food = |s: &Session| {
            s.core
                .world
                .bubbles
                .iter()
                .any(|b| b.kind == BubbleKind::Food && b.pop == 0.)
        };
        let p = (
            self.s.cfg.width as f32 * 0.5,
            self.s.cfg.height as f32 * 0.5,
        );
        let moved = (p.0 + 18., p.1);
        let mode = self.s.core.dive.status();
        let before = self.s.core.camera().view_proj;
        let now = Instant::now();
        if self.s.helm.behind_icons {
            self.desktop_middle(Some(p), false);
            self.desktop_tap(Some(p), false, now)?;
            self.desktop_tap(Some(p), true, now)?;
            self.desktop_tap(Some(moved), false, now + Duration::from_millis(70))?;
            if has_food(&self.s) {
                return Err("Desktop drag fed fish".into());
            }
            self.desktop_tap(Some(p), true, now)?;
            self.desktop_tap(Some(p), false, now + Duration::from_millis(70))?;
        } else {
            self.s.point(p.0, p.1);
            self.s.mouse(MouseButton::Left, true);
            self.s.point(moved.0, moved.1);
            self.s.mouse(MouseButton::Left, false);
            if has_food(&self.s) || self.s.delta == Vec2::ZERO {
                return Err("Look drag failed".into());
            }
            self.s.delta = Vec2::ZERO;
            self.s.point(p.0, p.1);
            self.s.mouse(MouseButton::Left, true);
            self.s.point(p.0 + 1., p.1);
            self.s.mouse(MouseButton::Left, false);
        }
        if !has_food(&self.s)
            || self.s.core.dive.status() != mode
            || before != self.s.core.camera().view_proj
        {
            return Err(format!("Feeding in {mode} failed or changed the camera"));
        }
        self.s.frame()?;
        if self.s.helm.behind_icons {
            self.desktop_middle(Some(moved), true);
            self.desktop_middle(Some(moved), false);
        } else {
            self.s.mouse(MouseButton::Middle, true);
            self.s.mouse(MouseButton::Middle, false);
            if has_food(&self.s) {
                return Err("Swim scatter left active food".into());
            }
            self.s.mouse(MouseButton::Right, true);
            self.s.mouse(MouseButton::Right, false);
            if !has_food(&self.s) {
                return Err("Right click failed".into());
            }
            self.s.mouse(MouseButton::Middle, true);
            self.s.mouse(MouseButton::Middle, false);
        }
        if has_food(&self.s) || self.s.core.dive.status() != mode {
            return Err(format!("Dispersal failed in {mode}"));
        }
        eprintln!("PASS {mode} feed, drag protection and middle-click disperse");
        Ok(())
    }
    fn check_pacing(&mut self) -> Result<(), String> {
        self.s.studio_button(42)?;
        self.s.frame()?;
        let original = self.s.core.hud.dock.tune;
        for enabled in [!original.vsync(), original.vsync()] {
            self.s.studio_button(56)?;
            self.s.frame()?;
            let t = self.s.core.hud.dock.tune;
            if t.vsync() != enabled
                || self.s.applied != t
                || t.0[tune::DYNAMIC] != original.0[tune::DYNAMIC]
                || (self.s.rt.is_none() && self.s.cfg.present_mode != t.surface_mode())
            {
                return Err(
                    "VSync failed to apply independently of dynamic frame generation".into(),
                );
            }
        }
        if original != self.s.core.hud.dock.tune {
            return Err("Pacing controls changed other settings".into());
        }
        eprintln!("PASS GPU Pacing VSync on/off, DX12={}", self.s.rt.is_some());
        Ok(())
    }
    // No system input is synthesized. Exercise the hit map, both real swap
    // chains, motion, both ways to hold the camera, restore and Home.
    fn check(&mut self) -> Result<(), String> {
        if !self.verify
            || self.s.core.is_demo()
            || self.s.core.world.snapshot.entries.is_empty()
            || self.s.core.world.fish.is_empty()
        {
            return Err("No live fish in wallpaper".into());
        }
        let tap = |h: &mut Host, act| {
            let p =
                h.s.helm
                    .center(act)
                    .ok_or_else(|| format!("Missing control {act:?}"))?;
            let now = Instant::now();
            h.desktop_tap(Some(p), false, now)?;
            h.desktop_tap(Some(p), true, now)?;
            h.desktop_tap(Some(p), false, now + Duration::from_millis(70))
        };
        self.check_food()?;
        let p = self.s.helm.center(Act::Swim).ok_or("Swim hidden")?;
        if p.1 + self.s.helm.taskbar >= self.s.cfg.height as f32 {
            return Err("Swim under taskbar".into());
        }
        self.desktop_tap(Some(p), true, Instant::now())?;
        self.desktop_tap(Some((p.0 + 15., p.1)), false, Instant::now())?;
        if !self.s.helm.behind_icons {
            return Err("Drag triggered swim".into());
        }
        tap(self, Act::Swim)?;
        if self.s.helm.behind_icons || handle(&self.s.window) == self.child {
            return Err("Swim did not take over".into());
        }
        self.check_food()?;
        let at = self.s.core.camera().pos;
        self.s.key(K::KeyW, true);
        for _ in 0..10 {
            self.s.last = Instant::now() - Duration::from_millis(33);
            self.s.frame()?;
        }
        self.s.key(K::KeyW, false);
        if self.s.core.camera().pos.distance(at) < 0.21 {
            return Err("No movement".into());
        }
        let chosen = self.s.core.camera().view_proj;
        self.s.key(K::Escape, true);
        self.reconcile()?;
        if !self.s.helm.behind_icons || handle(&self.s.window) != self.child {
            return Err("Escape did not restore desktop".into());
        }
        let assert_held = |h: &mut Host, expected: glam::Mat4| -> Result<(), String> {
            for _ in 0..900 {
                h.s.core.dive.tick(1. / 60., Vec3::ZERO, Vec2::ZERO, false);
            }
            let time = h.s.core.time;
            h.s.last = Instant::now() - Duration::from_millis(30);
            h.s.frame()?;
            if h.s.core.dive.status() != "Held"
                || h.s.core.camera().view_proj != expected
                || h.s.core.time <= time
                || !h.s.helm.behind_icons
            {
                return Err("Held wallpaper moved, paused, or changed the lens".into());
            }
            let mut reread = ViewMemory::new(true);
            h.s.core.dive.home();
            if !reread.restore(&mut h.s.core.dive) || h.s.core.camera().view_proj != expected {
                return Err("Camera did not survive save and restore".into());
            }
            Ok(())
        };
        assert_held(self, chosen)?;
        self.check_food()?;
        self.cmd(TrayCmd::EnsureWallpaper)?;
        assert_held(self, chosen)?;
        self.cmd(TrayCmd::OpenControls)?;
        if self.s.helm.panel != 2 {
            return Err("Shortcut failed to show controls".into());
        }
        self.s.frame()?;
        tap(self, Act::Graphs)?;
        self.s.frame()?;
        if !self.s.core.hud.dock.live.open {
            return Err("Process graphs missing".into());
        }
        tap(self, Act::Gpu)?;
        self.s.frame()?;
        if self.s.core.hud.dock.tab != 3 || self.s.core.hud.dock.live.open {
            return Err("GPU tab did not open".into());
        }
        self.check_pacing()?;
        if self.s.rt.is_some() {
            for (id, page) in [(42, 2), (54, 3), (41, 1), (40, 0)] {
                self.s.studio_button(id)?;
                self.s.frame()?;
                if self.s.core.hud.dock.page != page {
                    return Err(format!("GPU page {page} not selected"));
                }
                if page == 3 {
                    let was = self.s.core.hud.dock.tune.0[tune::RT_ON];
                    self.s.studio_button(55)?;
                    self.s.frame()?;
                    if was == self.s.core.hud.dock.tune.0[tune::RT_ON]
                        || self.s.core.hud.dock.tracing
                    {
                        return Err("Rays control failed to disable DXR".into());
                    }
                    self.s.studio_button(55)?;
                    self.s.frame()?;
                }
                if page == 1 && !self.s.core.hud.dock.standalone {
                    self.s.studio_button(45)?;
                    self.s.frame()?;
                    if self.s.core.hud.dock.tune.0[tune::STAGE] != 2 {
                        return Err("Could not select Post".into());
                    }
                    self.s.studio_button(611)?;
                    self.s.frame()?;
                    if self.s.core.hud.dock.tune.neural()[..6] != [1, 100, 100, 100, 1, 1] {
                        return Err("Vivid Pre was not applied".into());
                    }
                }
            }
        }
        tap(self, Act::Studio)?;
        self.s.frame()?;
        if self.s.helm.panel != 0 {
            return Err("Studio stayed open".into());
        }
        if self
            .s
            .core
            .world
            .bubbles
            .iter()
            .any(|b| b.kind == crate::sim::BubbleKind::Food && b.pop == 0.)
        {
            return Err("Menu interaction fed fish".into());
        }
        eprintln!("PASS CPU + GPU graphs, Studio and GPU tabs");
        tap(self, Act::Stop(3))?;
        let wreck = self.s.core.camera().view_proj;
        let p = self
            .s
            .helm
            .center(Act::Hold)
            .ok_or("Keep button unavailable")?;
        self.s.point(p.0, p.1);
        self.s.mouse(MouseButton::Left, true);
        self.s.mouse(MouseButton::Left, false);
        self.reconcile()?;
        assert_held(self, wreck)?;
        self.s.frame()?;
        tap(self, Act::Home)?;
        if self.s.core.dive.status() != "Drift" || self.view.file.exists() {
            return Err("Home did not clear saved view".into());
        }
        self.s.frame()?;
        tap(self, Act::Reef)?;
        if !self.s.core.dive.ruins() || self.view.drifting_reef != crate::scene::Reef::Ruins {
            return Err("Ruins selection did not persist".into());
        }
        self.s.core.dive.select_reef(false);
        if !ViewMemory::new(true).restore(&mut self.s.core.dive)
            || !self.s.core.dive.ruins()
            || self.s.core.dive.status() != "Drift"
        {
            return Err("Ruins drift restore failed".into());
        }
        self.s.frame()?;
        self.check_food()?;
        for index in [1, 4, 3] {
            self.s.frame()?;
            tap(self, Act::Places)?;
            self.s.frame()?;
            tap(self, Act::Stop(index))?;
            if !self.s.core.dive.ruins() || self.s.core.dive.status() != "Swim" {
                return Err("Wrong reef or stop".into());
            }
            let here = self.s.core.camera().view_proj;
            self.s.key(K::Escape, true);
            self.reconcile()?;
            assert_held(self, here)?;
            self.s.frame()?;
            tap(self, Act::Home)?;
            if !self.s.core.dive.ruins() || self.view.drifting_reef != crate::scene::Reef::Ruins {
                return Err("Home left the selected reef".into());
            }
        }
        use crate::scene::Reef as Site;
        for destination in [
            Site::Kelp,
            Site::Pacific,
            Site::Lagoon,
            Site::Ember,
            Site::Abyss,
        ] {
            self.s.frame()?;
            tap(self, Act::Reef)?;
            if self.s.core.dive.reef() != destination || self.view.drifting_reef != destination {
                return Err(format!("{destination:?} selection did not persist"));
            }
            self.s.core.dive.select_site(Site::Moonveil);
            if !ViewMemory::new(true).restore(&mut self.s.core.dive)
                || self.s.core.dive.reef() != destination
                || self.s.core.dive.status() != "Drift"
            {
                return Err(format!("{destination:?} drift restore failed"));
            }
            self.s.frame()?;
            self.check_food()?;
            for index in [1, 2, 3, 4, 5, 0] {
                self.s.frame()?;
                tap(self, Act::Places)?;
                self.s.frame()?;
                tap(self, Act::Stop(index))?;
                if self.s.core.dive.reef() != destination || self.s.core.dive.status() != "Swim" {
                    return Err(format!("Wrong {destination:?} stop"));
                }
                let here = self.s.core.camera().view_proj;
                self.s.key(K::Escape, true);
                self.reconcile()?;
                assert_held(self, here)?;
                self.s.frame()?;
                tap(self, Act::Home)?;
                if self.s.core.dive.reef() != destination || self.view.drifting_reef != destination
                {
                    return Err(format!("Home left {destination:?}"));
                }
            }
        }
        for site in [
            Site::Ember,
            Site::Lagoon,
            Site::Pacific,
            Site::Kelp,
            Site::Ruins,
            Site::Moonveil,
            Site::Abyss,
        ] {
            self.s.frame()?;
            tap(self, Act::PreviousReef)?;
            if self.s.core.dive.reef() != site {
                return Err("Previous reef went to wrong place".into());
            }
        }
        for (site, act) in [
            (Site::Ruins, Act::Visit(2)),
            (Site::Lagoon, Act::Visit(3)),
            (Site::Kelp, Act::Visit(5)),
            (Site::Abyss, Act::Visit(4)),
        ] {
            self.s.frame()?;
            tap(self, act)?;
            if self.s.core.dive.reef() != site {
                return Err("Direct reef button went to wrong place".into());
            }
        }
        eprintln!("PASS Kelp, Pacific, Lagoon, Ember and Abyss drift restore, feeding, 30 held views, return home, direct and reverse switches through all seven reefs");
        self.s.frame()?;
        tap(self, Act::Reef)?;
        if self.s.core.dive.reef() != Site::Moonveil || self.view.file.exists() {
            return Err("Could not get back to Moonveil".into());
        }
        eprintln!("PASS two-way reef switch, Ruins drift, camera reload at David, Jade Passage and galley, local Home");
        self.s.frame()?;
        tap(self, Act::Places)?;
        self.s.frame()?;
        tap(self, Act::Stop(5))?;
        let shell = self.s.core.camera().view_proj;
        self.had_focus = true;
        self.input(self.s.window.id(), WindowEvent::Focused(false))?;
        assert_held(self, shell)?;
        self.cmd(TrayCmd::SnapHome)?;
        if self.s.core.dive.status() != "Drift" || self.view.file.exists() {
            return Err("Tray home failed".into());
        }
        self.s.frame()?;
        tap(self, Act::Pause)?;
        self.s.frame()?;
        let t = self.s.core.time;
        let p = Some((
            self.s.cfg.width as f32 * 0.5,
            self.s.cfg.height as f32 * 0.5,
        ));
        let now = Instant::now();
        self.desktop_tap(p, true, now)?;
        self.desktop_tap(p, false, now + Duration::from_millis(50))?;
        if self
            .s
            .core
            .world
            .bubbles
            .iter()
            .any(|b| b.kind == crate::sim::BubbleKind::Food && b.pop == 0.)
        {
            return Err("Paused wallpaper accepted food".into());
        }
        self.s.frame()?;
        if t != self.s.core.time || !self.s.helm.paused {
            return Err("Pause failed".into());
        }
        tap(self, Act::Pause)?;
        self.s.frame()?;
        self.s.core.gpu.device.poll(wgpu::Maintain::Wait);
        eprintln!("PASS live fish, Swim, Escape, Keep, camera persistence, focus loss, controls, Home, pause");
        Ok(())
    }
}

struct DesktopApp {
    proxy: EventLoopProxy<TrayCmd>,
    host: Option<Host>,
    tray: Option<tray::Tray>,
    flags: Arc<AtomicU32>,
    err: Option<String>,
    verify: bool,
}
impl DesktopApp {
    fn finish(&mut self, el: &ActiveEventLoop, r: Result<(), String>) {
        if let Err(e) = r {
            self.err = Some(e);
            el.exit()
        }
        if self.host.as_ref().is_some_and(|h| h.s.quit) {
            el.exit()
        }
    }
}
impl ApplicationHandler<TrayCmd> for DesktopApp {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.host.is_some() {
            return;
        }
        let splash = loading::Splash::start(true, self.verify);
        let result = Host::launch(el, self.verify).and_then(|mut h| {
            splash.ready();
            loading::checkpoint()?;
            let bench = self.verify && std::env::args().any(|s| s == "--cove-bench");
            if !self.verify || bench {
                let wake = self.proxy.clone();
                h.ticker = sys::vsync::Ticker::spawn(move |_, _| {
                    let _ = wake.send_event(TrayCmd::OutputTick);
                });
                if let Some(t) = &h.ticker {
                    t.align_output(true);
                }
            }
            if bench {
                h.benchmark = Some(review::Benchmark::start(&mut h.s)?);
            } else if self.verify {
                if std::env::args().any(|s| s == "--cove-review") {
                    h.review()?;
                } else {
                    h.check()?;
                }
                el.exit();
            } else {
                self.flags.store(h.flags(), Ordering::Relaxed);
                let proxy = self.proxy.clone();
                self.tray = tray::Tray::spawn(
                    self.flags.clone(),
                    Box::new(move |cmd| {
                        let _ = proxy.send_event(cmd);
                    }),
                );
                if self.tray.is_none() {
                    return Err("Cove tray startup failed".into());
                }
                let intent = loading::intent();
                if intent == 2 || (intent == 0 && std::env::args().any(|s| s == "--swim")) {
                    h.cmd(TrayCmd::Fullscreen)?;
                } else if intent == 1 || std::env::args().any(|s| s == "--controls") {
                    h.cmd(TrayCmd::OpenControls)?;
                }
            }
            self.host = Some(h);
            Ok(())
        });
        drop(splash);
        if loading::cancelled() {
            el.exit();
            return;
        }
        self.finish(el, result);
    }
    fn user_event(&mut self, el: &ActiveEventLoop, cmd: TrayCmd) {
        if let Some(h) = &mut self.host {
            let r = h.cmd(cmd);
            self.finish(el, r)
        }
    }
    fn window_event(&mut self, el: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        if let Some(h) = &mut self.host {
            let r = h.input(id, event);
            self.finish(el, r)
        }
    }
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        if el.exiting() || self.verify && !self.host.as_ref().is_some_and(|h| h.benchmark.is_some())
        {
            return;
        }
        if let Some(h) = &mut self.host {
            let result = h.pump();
            self.flags.store(h.flags(), Ordering::Relaxed);
            match result {
                Err(e) => self.finish(el, Err(e)),
                Ok(t) => {
                    if h.s.quit {
                        el.exit();
                        return;
                    }
                    el.set_control_flow(ControlFlow::WaitUntil(
                        t.max(Instant::now() + Duration::from_micros(220)),
                    ));
                }
            }
        }
    }
    fn exiting(&mut self, _: &ActiveEventLoop) {
        if let Some(h) = &mut self.host {
            if !h.verify && !h.s.helm.behind_icons && h.s.tour.is_none() {
                h.s.core.dive.hold();
                h.remember();
            }
        }
        self.host = None;
        self.tray = None;
    }
}
pub(super) fn run() -> Result<(), String> {
    let verify = std::env::args().any(|s| s == "--verify-wallpaper");
    let _guard = if verify {
        None
    } else {
        let Some(guard) = tray::claim_wallpaper(
            std::env::args().any(|s| s == "--controls"),
            std::env::args().any(|s| s == "--swim"),
        ) else {
            return Ok(());
        };
        Some(guard)
    };
    let el = EventLoop::<TrayCmd>::with_user_event()
        .build()
        .map_err(|e| e.to_string())?;
    let mut app = DesktopApp {
        proxy: el.create_proxy(),
        host: None,
        tray: None,
        flags: Arc::new(AtomicU32::new(0)),
        err: None,
        verify,
    };
    el.run_app(&mut app).map_err(|e| e.to_string())?;
    app.err.map_or(Ok(()), Err)
}
