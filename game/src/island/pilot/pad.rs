//! XInput is sampled only by the focused swim window. Digital actions and
//! analogue motion share the same pilot, collision checks and save path as keys.
use super::*;
const UP: u16 = 1;
const DOWN: u16 = 2;
const LEFT: u16 = 4;
const RIGHT: u16 = 8;
// Two unused button bits carry debounced analog trigger edges.
const LT: u16 = 1024;
const RT: u16 = 2048;
const MENU: u16 = 16;
const VIEW: u16 = 32;
const LS: u16 = 64;
const RS: u16 = 128;
const LB: u16 = 256;
const RB: u16 = 512;
const A: u16 = 4096;
const B: u16 = 8192;
const X: u16 = 16384;
const Y: u16 = 32768;

#[derive(Default, Clone, Copy)]
#[repr(C)]
struct Raw {
    buttons: u16,
    lt: u8,
    rt: u8,
    lx: i16,
    ly: i16,
    rx: i16,
    ry: i16,
}
#[repr(C)]
#[derive(Default)]
struct Snapshot {
    packet: u32,
    pad: Raw,
}

#[cfg(windows)]
fn read(index: u32) -> Option<Raw> {
    #[link(name = "xinput9_1_0")]
    extern "system" {
        fn XInputGetState(index: u32, state: *mut Snapshot) -> u32;
    }
    let mut state = Snapshot::default();
    // SAFETY: repr(C) mirrors XINPUT_STATE and XINPUT_GAMEPAD. XInput only
    // writes this live buffer during this synchronous call.
    (unsafe { XInputGetState(index, &mut state) } == 0).then_some(state.pad)
}
#[cfg(not(windows))]
fn read(_: u32) -> Option<Raw> {
    None
}

fn stick(x: i16, y: i16, dead: f32) -> Vec2 {
    let p = vec2(x as f32, y as f32);
    let span = p.length();
    if span <= dead {
        return Vec2::ZERO;
    }
    let u = ((span - dead) / (32767. - dead)).min(1.);
    p / span * (u * (0.42 + 0.58 * u))
}
fn trigger(x: u8) -> f32 {
    x.saturating_sub(30) as f32 / 225.
}
#[derive(Default, Clone, Copy)]
pub(super) struct Motion {
    pub swim: Vec2,
    pub look: Vec2,
    pub lift: f32,
    pub fast: bool,
}
impl Raw {
    fn motion(self) -> Motion {
        let look = stick(self.rx, self.ry, 8689.);
        Motion {
            swim: stick(self.lx, self.ly, 7849.),
            look: vec2(look.x, -look.y),
            lift: trigger(self.rt) - trigger(self.lt),
            fast: self.buttons & (A | LS) != 0,
        }
    }
}

#[derive(Default)]
pub(super) struct Gamepad {
    slot: Option<u32>,
    next: Option<Instant>,
    previous: u16,
    sprint: bool,
    striking: Option<Instant>,
    rotated: bool,
    ready: bool,
    direction: u16,
    repeat: Option<Instant>,
    pub motion: Motion,
    pub selected: bool,
    pub menu_first: usize,
    focus: Option<Menu>,
    pub active: bool,
}
impl Gamepad {
    pub(super) fn release(&mut self) {
        self.motion = Motion::default();
        self.previous = 0;
        self.striking = None;
        self.sprint = false;
        self.rotated = false;
        self.ready = false;
        self.direction = 0;
        self.repeat = None;
        self.focus = None;
        self.selected = false;
        self.next = None;
        self.active = false;
    }
    fn edges(&mut self, buttons: u16) -> u16 {
        let v = if self.ready {
            buttons & !self.previous
        } else {
            0
        };
        self.previous = buttons;
        self.ready = true;
        v
    }
    fn nav(&mut self, b: u16, s: Vec2, now: Instant) -> u16 {
        let mut way = b & 15;
        if way == 0 && s.abs().max_element() > 0.38 {
            way = if s.x.abs() > s.y.abs() {
                if s.x > 0. {
                    RIGHT
                } else {
                    LEFT
                }
            } else if s.y > 0. {
                UP
            } else {
                DOWN
            };
        }
        if self.direction != way {
            self.direction = way;
            self.repeat = Some(now + Duration::from_millis(365));
            way
        } else if way != 0 && self.repeat.is_some_and(|v| now >= v) {
            self.repeat = Some(now + Duration::from_millis(131));
            way
        } else {
            0
        }
    }
}

fn center(h: &Hit) -> Vec2 {
    vec2(h.x + h.w * 0.5, h.y + h.h * 0.5)
}
fn navigate(hits: &[Hit], cur: Vec2, way: u16) -> Option<Vec2> {
    let Some(i) = hits.iter().rposition(|h| h.has(cur)) else {
        return hits.first().map(center);
    };
    let h = &hits[i];
    let from = center(h);
    let dir = match way {
        UP => -Vec2::Y,
        DOWN => Vec2::Y,
        LEFT => -Vec2::X,
        RIGHT => Vec2::X,
        _ => return Some(from),
    };
    let mut best = None;
    let mut score = f32::INFINITY;
    for (j, t) in hits.iter().enumerate() {
        if i == j {
            continue;
        }
        let target = center(t);
        if hits[j + 1..].iter().any(|h| h.has(target)) {
            continue;
        }
        let v = target - from;
        let along = v.dot(dir);
        if along < 4. {
            continue;
        }
        let lateral = v.perp_dot(dir).abs();
        let cost = along + 2.8 * lateral + lateral * lateral / (along + 30.);
        if cost < score {
            score = cost;
            best = Some(target);
        }
    }
    best.or(Some(from))
}

impl Pilot {
    fn controller(&mut self, raw: Raw, window: &Window, now: Instant) -> bool {
        let prev = self.menu;
        let mut held = raw.buttons & !(LT | RT);
        for (bit, value) in [(LT, raw.lt), (RT, raw.rt)] {
            if value
                >= if self.pad.previous & bit != 0 {
                    65
                } else {
                    128
                }
            {
                held |= bit
            }
        }
        let edge = self.pad.edges(held);
        self.pad.motion = Motion::default();
        if self.book.busy() {
            self.pad.striking = None;
            return false;
        }
        let mut m = raw.motion();
        m.look *= 0.60 + 0.2 * self.desk.sensitivity as f32;
        if self.desk.invert {
            m.look.y = -m.look.y
        }
        let has = |b: u16| edge & b != 0;
        let down = |b: u16| held & b != 0;
        let layout = self.desk.layout;
        let classic = layout == 2;
        let jump = if classic { B } else { A };
        let plan = if classic { A } else { B };
        let deep = self.book.current.spec.generator >= 5;
        let builder = self.book.current.spec.generator >= 10;
        let looking = m.look != Vec2::ZERO;
        if edge != 0 || m.swim != Vec2::ZERO || looking {
            self.pad.active = true
        }
        if self.desk.sheet.is_some() {
            self.pad.striking = None;
            self.pad.sprint = false;
            let plans = self.desk.sheet == Some(dashboard::Sheet::Plans);
            if plans {
                m.lift = 0.;
                m.fast = false;
                self.pad.motion = m;
                if has(LT | RT) {
                    self.workshop.turn = (self.workshop.turn + if has(LT) { 3 } else { 1 }) % 4
                }
            }
            let way = self
                .pad
                .nav(held, if plans { Vec2::ZERO } else { m.swim }, now);
            if has(MENU) {
                self.sheet(None)
            } else if has(B) || has(Y) && self.desk.sheet == Some(dashboard::Sheet::Bag) {
                self.desk_action(dashboard::Cmd::Back, window)
            } else if has(LB | RB) {
                self.desk.cycle(if has(LB) { -1 } else { 1 })
            } else if has(A) {
                self.desk_action(dashboard::Cmd::Row(self.desk.focus), window)
            } else if way != 0 {
                self.desk.move_by(
                    i32::from(way & RIGHT != 0) - i32::from(way & LEFT != 0),
                    i32::from(way & DOWN != 0) - i32::from(way & UP != 0),
                )
            }
            return edge != 0 || way != 0;
        }
        if !self.workshop.open || prev != Menu::None || has(MENU | Y | plan) {
            self.pad.striking = None
        }
        if prev == Menu::None && !has(MENU) && builder {
            let equipped = self.workshop.open;
            let hand = !equipped || homestead::hand(self.workshop.tool);
            let combat = equipped && self.workshop.tool == 36;
            if has(jump) {
                self.workshop.controls.jump_queue = 0.15;
            }
            if has(UP) {
                self.camera_mode();
                return true;
            }
            if hand && has(RS) {
                self.target();
                return true;
            }
            if hand
                && self.cam.motion.foot
                && (has(LB) && !classic || combat && has(plan) && !down(VIEW))
            {
                self.dodge(m.swim);
                self.pad.motion = m;
                return true;
            }
            if combat && has(plan) && down(VIEW) {
                self.desk_action(dashboard::Cmd::Plans, window);
                return true;
            }
            if has(Y) {
                self.desk_action(dashboard::Cmd::Inventory, window);
                return true;
            }
            if has(X) && !down(VIEW) && (self.workshop.open || self.prompt().is_some()) {
                self.build_action(Build::Interact);
                return true;
            }
            if (has(X) && down(VIEW)) || (has(DOWN) && self.workshop.open && self.cam.motion.foot) {
                self.pad.sprint = false;
                self.build_action(Build::Toggle);
                return true;
            }
            if has(plan) {
                if classic
                    && !self.workshop.open
                    && construction::gate_in_reach(self.cam.eye, self.cam.dir())
                {
                    self.build_action(Build::Gate)
                } else {
                    self.desk_action(dashboard::Cmd::Plans, window)
                }
                return true;
            }
        }
        if has(LS) && prev == Menu::None && !self.workshop.open {
            self.pad.sprint = !self.pad.sprint
        }
        if m.swim.length_squared() < 0.015 && !has(LS) {
            self.pad.sprint = false
        }
        m.fast = if classic {
            down(LB) && !self.workshop.open
        } else {
            self.pad.sprint || down(LS) && !self.workshop.open
        };
        if self.workshop.open && prev == Menu::None && !has(MENU) {
            if self.paused {
                return false;
            }
            m.lift = if down(jump) {
                1.
            } else if down(DOWN) {
                -1.
            } else {
                0.
            };
            let tool = self.workshop.tool;
            let use_key = if classic || layout == 1 && homestead::hand(tool) {
                RT
            } else {
                RB
            };
            let clear = if classic { RB } else { LB };
            let mut repeat = false;
            if !down(use_key) {
                self.pad.striking = None
            }
            if classic && down(LT) {
                if !self.pad.rotated && m.look.x.abs() > 0.46 {
                    self.build_action(if m.look.x > 0. {
                        Build::Turn
                    } else {
                        Build::Reverse
                    });
                    self.pad.rotated = true;
                }
                if m.look.x.abs() < 0.25 {
                    self.pad.rotated = false
                }
                m.look = Vec2::ZERO;
            } else {
                self.pad.rotated = false
            }
            if has(VIEW) && tool != 36 {
                self.action(Action::Book(Cmd::Save), window)
            } else if has(X) {
                self.build_action(Build::Gate)
            } else if has(LEFT | RIGHT) {
                let delta = if has(LEFT) { 9 } else { 1 };
                self.build_action(Build::Tool(
                    homestead::HOT[(homestead::HOT.iter().position(|&k| k == tool).unwrap_or(0)
                        + delta)
                        % 10],
                ))
            } else if has(LS | RS) {
                self.build_action(Build::Snap(has(RS)))
            } else if has(clear) && !homestead::hand(tool) {
                self.build_action(Build::Clear)
            } else if !classic && !homestead::hand(tool) && has(LT | RT) {
                self.build_action(if has(LT) { Build::Reverse } else { Build::Turn })
            } else if has(use_key)
                || (tool == 36 && has(RT | RB))
                || (layout == 1 && homestead::hand(tool) && has(RB))
                || self.pad.striking.is_some_and(|t| now >= t)
            {
                repeat = self.pad.striking.is_some();
                self.build_action(Build::Use);
                self.pad.striking =
                    if matches!(tool, 0..=3 | 34 | 36) && down(use_key) && (has(use_key) || repeat)
                    {
                        Some(
                            now + Duration::from_millis(if tool == 0 {
                                455
                            } else if repeat {
                                295
                            } else {
                                515
                            }),
                        )
                    } else {
                        None
                    };
            }
            if !down(use_key) || has(LEFT | RIGHT | clear | VIEW | X) {
                self.pad.striking = None
            }
            self.pad.motion = m;
            return edge != 0 || repeat;
        }
        if down(jump) {
            m.lift = 1.
        } else if down(DOWN) && !self.cam.motion.foot {
            m.lift = -1.
        }
        let moving = m.swim != Vec2::ZERO || m.lift != 0.;
        if has(X)
            && !classic
            && prev == Menu::None
            && builder
            && construction::gate_in_reach(self.cam.eye, self.cam.dir())
        {
            self.build_action(Build::Gate);
            return true;
        }
        if has(MENU) {
            self.action(Action::Pause, window);
        } else if has(VIEW) {
            self.action(Action::Show, window);
        } else if has(B) && prev != Menu::None {
            if prev == Menu::World {
                self.type_key(K::Escape, None)
            } else {
                self.menu = Menu::None
            }
        } else if has(X) || has(Y) {
            if prev == Menu::World {
                return false;
            }
            let to = if !deep {
                Menu::Places
            } else if has(X) {
                Menu::Expedition
            } else {
                Menu::Finds
            };
            self.action(Action::Panel(to), window);
        } else if prev != Menu::None {
            let way = self.pad.nav(raw.buttons, m.swim, now);
            if self.pad.focus != Some(prev) || !self.pad.selected {
                if way != 0 || has(A) || self.pad.focus != Some(prev) && self.pad.active {
                    let initial = if prev == Menu::Expedition {
                        self.hits
                            .iter()
                            .find(|h| matches!(h.a, Action::Moon(0, false)))
                    } else {
                        self.hits.get(self.pad.menu_first)
                    };
                    if let Some(hit) = initial {
                        self.cursor = center(hit);
                        self.pad.selected = true;
                        self.pad.focus = Some(prev);
                        return true;
                    }
                }
            } else if way != 0 {
                if let Some(p) = navigate(
                    &self.hits[self.pad.menu_first.min(self.hits.len())..],
                    self.cursor,
                    way,
                ) {
                    self.cursor = p;
                    return true;
                }
            } else if has(A) {
                if let Some(act) = self.hit() {
                    self.action(act, window)
                }
                self.pad.selected = self.menu == prev;
            } else {
                return false;
            }
        } else if has(B) && !builder {
            self.action(Action::Book(Cmd::Drift), window)
        } else if has(UP) {
            self.action(Action::Book(Cmd::Home), window)
        } else if has(DOWN) && (!builder || self.cam.motion.foot) {
            self.action(Action::Panel(Menu::World), window)
        } else if has(LEFT) && deep {
            self.action(Action::Pursuit(false), window)
        } else if has(RIGHT) && deep {
            self.action(Action::Pursuit(true), window)
        } else if has(LB) && deep && !classic {
            self.action(Action::Moon(self.moon_stop, false), window)
        } else if has(RB) && deep {
            self.action(Action::Moon(0, true), window)
        } else if has(RS) && deep {
            self.action(Action::Coral, window)
        } else if !self.paused {
            if looking || moving {
                self.stop_replay()
            }
            if moving {
                self.book.current.drift = false;
                self.climb = 0
            }
            self.pad.motion = m;
        }
        if self.menu != prev || self.menu == Menu::None {
            self.pad.selected = false;
            self.pad.focus = None;
            self.pad.direction = 0;
            if self.menu != prev {
                self.hits.clear();
            }
        }
        edge != 0 || self.menu != prev
    }
}
impl WindowState {
    pub(super) fn poll_controller(&mut self, now: Instant) {
        if !self.focused || self.occluded || self.covered || self.w.is_minimized() == Some(true) {
            return;
        }
        let pad = &mut self.ctrl.pad;
        if pad.next.is_some_and(|n| now < n) {
            return;
        }
        let value = if let Some(i) = pad.slot {
            read(i)
        } else {
            (0..4).find_map(|n| {
                read(n).map(|r| {
                    pad.slot = Some(n);
                    r
                })
            })
        };
        let Some(raw) = value else {
            if pad.slot.is_some() {
                pad.slot = None;
                pad.release()
            }
            pad.next = Some(now + Duration::from_millis(750));
            return;
        };
        pad.next = Some(now + Duration::from_millis(7));
        let paused = self.ctrl.paused;
        let changed = self.ctrl.controller(raw, &self.w, now);
        if paused != self.ctrl.paused {
            self.prev = now;
            self.last_present = now;
            self.render.history_reset();
            if self.ctrl.paused {
                self.sound.stop()
            }
        }
        if changed {
            self.w.request_redraw()
        }
    }
    pub(super) fn check_builder(&mut self) -> Result<(), String> {
        let now = Instant::now();
        let c = &mut self.ctrl;
        let step = |c: &mut Pilot, buttons: u16, lt: u8, rt: u8, rx: i16| {
            c.controller(
                Raw {
                    buttons,
                    lt,
                    rt,
                    rx,
                    ..Default::default()
                },
                &self.w,
                now,
            );
        };
        let tap = |c: &mut Pilot, b| {
            step(c, b, 0, 0, 0);
            step(c, 0, 0, 0, 0)
        };
        c.pad.release();
        step(c, 0, 0, 0, 0);
        let saved = c.desk.layout;
        let restore_tool = c.workshop.tool;
        for layout in 0..3 {
            tap(c, MENU);
            if !c.paused || c.desk.sheet != Some(dashboard::Sheet::Pause) {
                return Err("Menu did not pause".into());
            }
            let before = c.cam.eye;
            c.tick(0.1, &self.render.blocks);
            if c.cam.eye != before {
                return Err("Pause moved player".into());
            }
            tap(c, RB);
            for _ in 0..3 {
                if c.desk.focus != layout {
                    tap(c, DOWN)
                }
            }
            tap(c, A);
            if c.desk.layout != layout || dashboard::Desk::default().layout != layout {
                return Err("Preset not retained".into());
            }
            tap(c, B);
            if c.paused {
                return Err("B did not resume".into());
            }
            let plan = if layout == 2 { A } else { B };
            tap(c, plan);
            if c.desk.sheet != Some(dashboard::Sheet::Plans) {
                return Err("Missing plans".into());
            }
            for _ in 0..10 {
                if c.desk.tab != 2 {
                    tap(c, RB)
                }
            }
            if c.paused {
                return Err("Plan view froze movement".into());
            }
            c.controller(
                Raw {
                    ly: 25500,
                    rx: 21900,
                    ..Default::default()
                },
                &self.w,
                now,
            );
            if c.pad.motion.swim.length() < 0.24 || c.pad.motion.look.x < 0.12 || c.desk.focus != 0
            {
                return Err("Sticks did not move and aim in plans".into());
            }
            let start = c.cam;
            let eye = c.cam.eye;
            let yaw = c.cam.yaw;
            for _ in 0..8 {
                c.tick(1. / 60., &self.render.blocks);
            }
            if eye.distance(c.cam.eye) < 0.01 || (c.cam.yaw - yaw).abs() < 0.01 {
                return Err("Plans did not move the actual player and camera".into());
            }
            c.cam = start;
            c.vel = Vec3::ZERO;
            c.workshop.controls.turn = Vec2::ZERO;
            step(c, 0, 0, 0, 0);
            tap(c, RIGHT);
            c.workshop.turn = 0;
            step(c, 0, 0, 255, 0);
            step(c, 0, 0, 0, 0);
            c.draw(&mut self.render.painter, 1280., 720.);
            tap(c, A);
            if c.workshop.tool != 11 || !c.workshop.open || c.paused || c.workshop.turn != 1 {
                return Err("Plan selection lost".into());
            }
            if layout == 2 {
                step(c, 0, 255, 0, 32000)
            } else {
                step(c, 0, 0, 255, 0)
            }
            step(c, 0, 0, 0, 0);
            if c.workshop.turn != 2 {
                return Err("Turn failed".into());
            }
            tap(c, RS);
            tap(c, LS);
            if c.workshop.snap != 0 {
                return Err("Snap cycle failed".into());
            }
            let count = construction::len();
            tap(c, plan);
            let (b, rt) = if layout == 2 { (0, 255) } else { (RB, 0) };
            step(c, b, 0, rt, 0);
            step(c, b | B, 0, rt, 0);
            step(c, b, 0, rt, 0);
            step(c, 0, 0, 0, 0);
            if c.paused || construction::len() != count {
                return Err("Trigger bled through menu".into());
            }
            tap(c, Y);
            if c.desk.sheet != Some(dashboard::Sheet::Bag) {
                return Err("Inventory unavailable".into());
            }
            tap(c, RB);
            tap(c, LB);
            tap(c, RIGHT);
            tap(c, A);
            if c.workshop.tool != 1 {
                return Err("Shovel selection failed".into());
            }
            tap(c, VIEW | X);
            if c.workshop.open {
                return Err("View + X did not stow".into());
            }
            let view = c.workshop.camp.first;
            tap(c, UP);
            if view == c.workshop.camp.first {
                return Err("Camera button failed".into());
            }
            tap(c, UP);
            tap(c, Y);
            tap(c, RB);
            tap(c, LB);
            tap(c, LEFT);
            tap(c, A);
            if c.workshop.tool != 41 {
                return Err("Could not equip torch".into());
            }
            tap(c, VIEW | X);
            c.workshop.choose(5, c.cam);
            eprintln!("NATIVE PAD PASS layout {}", layout);
        }
        c.desk.layout = saved;
        c.desk.persist().map_err(|e| e.to_string())?;
        c.workshop.choose(restore_tool, c.cam);
        c.pad.release();
        Ok(())
    }
    pub(super) fn check_controller(&mut self) -> Result<(), String> {
        let now = Instant::now();
        let step = |this: &mut WindowState, b| {
            this.ctrl.controller(
                Raw {
                    buttons: b,
                    ..Default::default()
                },
                &this.w,
                now,
            )
        };
        step(self, 0);
        step(self, X);
        self.frame()?;
        step(self, 0);
        if self.ctrl.menu != Menu::Expedition || !self.ctrl.pad.selected {
            return Err("Controller did not focus the dive panel".into());
        }
        if !matches!(self.ctrl.hit(), Some(Action::Moon(0, false))) {
            return Err("Expected pearl garden on opening Xbox menu".into());
        }
        step(self, RIGHT);
        step(self, 0);
        if !matches!(self.ctrl.hit(), Some(Action::Moon(1, false))) {
            return Err("D-pad failed to select luminous cavern".into());
        }
        step(self, LEFT);
        step(self, 0);
        step(self, A);
        step(self, 0);
        if self.ctrl.menu != Menu::None || !self.ctrl.notice.contains(nacre::NAMES[0]) {
            return Err("Xbox visit failed".into());
        }
        step(self, X);
        self.frame()?;
        step(self, 0);
        step(self, DOWN);
        step(self, 0);
        if self.ctrl.hit().is_none() {
            return Err("Controller focus lost".into());
        }
        step(self, B);
        step(self, 0);
        step(self, MENU);
        step(self, MENU);
        if !self.ctrl.paused {
            return Err("Controller pause edge lost".into());
        }
        step(self, 0);
        step(self, MENU);
        step(self, 0);
        if self.ctrl.paused || self.ctrl.menu != Menu::None {
            return Err("Controller resume or close failed".into());
        }
        let start = self.ctrl.cam;
        self.ctrl.controller(
            Raw {
                ly: 20300,
                rx: 19000,
                rt: 130,
                ..Default::default()
            },
            &self.w,
            now,
        );
        self.ctrl.tick(0.045, &self.render.blocks);
        if self.ctrl.cam.eye.distance(start.eye) < 0.002 || self.ctrl.cam.yaw == start.yaw {
            return Err("Controller did not move".into());
        }
        self.ctrl.cam = start;
        self.ctrl.vel = Vec3::ZERO;
        self.ctrl.pad.release();
        eprintln!(
            "Xbox controller simulation passed. Connected slots: {:?}",
            (0..4).filter(|n| read(*n).is_some()).collect::<Vec<_>>()
        );
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_layout_axes_and_deadzones() {
        assert_eq!(std::mem::size_of::<Snapshot>(), 16);
        assert_eq!(stick(6000, -5000, 7849.), Vec2::ZERO);
        let top = stick(i16::MIN, 32767, 7849.);
        assert!(top.x < 0. && top.y > 0. && (top.length() - 1.).abs() < 0.001);
        let sample = Raw {
            ly: 16000,
            lt: 255,
            rt: 30,
            ry: 14000,
            ..Default::default()
        }
        .motion();
        assert!(sample.swim.y > 0. && sample.swim.y < 0.5 && sample.look.y < 0.);
        assert_eq!(sample.lift, -1.);
    }
    #[test]
    fn no_duplicate_actions_on_hold_disconnect_or_refocus() {
        let mut pad = Gamepad::default();
        assert_eq!(pad.edges(A), 0);
        assert_eq!(pad.edges(0), 0);
        assert_eq!(pad.edges(A), A);
        assert_eq!(pad.edges(A), 0);
        pad.release();
        assert_eq!(pad.edges(A), 0);
        let t = Instant::now();
        assert_eq!(pad.nav(DOWN, Vec2::ZERO, t), DOWN);
        assert_eq!(pad.nav(DOWN, Vec2::ZERO, t + Duration::from_millis(88)), 0);
        assert_eq!(
            pad.nav(DOWN, Vec2::ZERO, t + Duration::from_millis(401)),
            DOWN
        );
    }
    #[test]
    fn grid_prefers_same_column() {
        let hit = |x, y| Hit {
            x,
            y,
            w: 110.,
            h: 25.,
            a: Action::Pause,
        };
        let grid = [hit(0., 0.), hit(125., 0.), hit(0., 40.), hit(125., 40.)];
        assert_eq!(
            navigate(&grid, center(&grid[0]), DOWN),
            Some(center(&grid[2]))
        );
        assert_eq!(
            navigate(&grid, center(&grid[2]), RIGHT),
            Some(center(&grid[3]))
        );
    }
}
