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
    pub grip: bool,
    pub guard:bool,
}
impl Raw {
    fn motion(self) -> Motion {
        let look = stick(self.rx, self.ry, 8689.);
        Motion {
            swim: stick(self.lx, self.ly, 7849.),
            look: vec2(look.x, -look.y),
            lift: trigger(self.rt) - trigger(self.lt),
            fast: self.buttons & (A | LS) != 0,
            grip: false,guard:false,
        }
    }
}

#[derive(Default)]
pub(super) struct Gamepad {
    slot: Option<u32>,
    next: Option<Instant>,
    previous: u16,
    blocked: u16,
    neutral: bool,
    view_tap:bool,
    flick_armed: bool,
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
    pub(super) fn boundary(&mut self,paused:bool) {
        self.blocked |= self.previous;
        self.neutral |= paused;
        self.striking=None;
        self.sprint=false;
        self.view_tap=false;
        self.direction=0;
        self.repeat=None;
        self.motion=Motion::default();
    }
    pub(super) fn release(&mut self) {
        self.neutral=false;
        self.blocked=0;
        self.motion = Motion::default();
        self.previous = 0;
        self.view_tap=false;
        self.flick_armed=false;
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
    // Sample the dead-zoned stick before applying camera sensitivity. Do
    // this even in menus so a held look cannot become a new target switch.
    fn flick(&mut self, look: Vec2) -> Option<f32> {
        if look.length_squared() < 0.20 * 0.20 {
            self.flick_armed = true;
        }
        if self.flick_armed && look.length_squared() > 0.54 * 0.54 {
            self.flick_armed = false;
            if look.x.abs() > look.y.abs() {
                return Some(look.x.signum());
            }
        }
        None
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
        if !self.pad.ready { self.pad.blocked=held; }
        self.pad.blocked &= held;
        let mut edge = self.pad.edges(held) & !self.pad.blocked;
        held &= !self.pad.blocked;
        let flick = self.pad.flick(raw.motion().look);
        // Only open the map on a clean View tap. Chords keep their own actions.
        if self.desk.sheet.is_none() && prev == Menu::None && !self.workshop.sea.sailing() && self.book.current.spec.generator>=10 {
            if edge & VIEW !=0 { self.pad.view_tap=true;edge&=!VIEW; }
            if held & !VIEW !=0 {self.pad.view_tap=false;}
            if held & VIEW==0 && std::mem::take(&mut self.pad.view_tap){edge|=VIEW}
        }else{self.pad.view_tap=false;}
        self.pad.motion = Motion::default();
        if self.workshop.recovery.left>0. || self.book.busy() {
            self.pad.striking = None;
            return false;
        }
        let mut m = raw.motion();
        if self.pad.neutral {
            if m.swim.length_squared()<0.015 {self.pad.neutral=false}
            m.swim=Vec2::ZERO;
        }
        m.look *= 0.60 + 0.2 * self.desk.sensitivity as f32;
        if self.desk.invert {
            m.look.y = -m.look.y
        }
        let has = |b: u16| edge & b != 0;
        let down = |b: u16| held & b != 0;
        if prev == Menu::Map {
            if has(B | VIEW | MENU) {
                self.close_map();
            } else {
                if self.map.steer(m.swim, now) || has(A) { self.pad.active=true; }
                if has(A) { self.map_press(true, now); }
            }
            return true;
        }
        let layout = self.desk.layout;
        let classic = layout == 2;
        let jump = if classic { B } else { A };
        let plan = if classic { A } else { B };
        let builder = self.book.current.spec.generator >= 10;
        let looking = m.look != Vec2::ZERO;
        if edge != 0 || m.swim != Vec2::ZERO || looking {
            self.pad.active = true
        }
        if self.desk.sheet.is_some() {
            self.pad.striking = None;
            self.pad.sprint = false;
            if self.desk.lettering.is_some() {
                let way=self.pad.nav(held,m.swim,now);
                let dx=i32::from(way&RIGHT!=0)-i32::from(way&LEFT!=0);
                let dy=i32::from(way&DOWN!=0)-i32::from(way&UP!=0);
                self.letter_pad(dx,dy,has(A),has(B),has(X),has(Y),has(MENU));
                return edge!=0||way!=0
            }
            let plans = self.desk.sheet == Some(dashboard::Sheet::Plans);
            if has(Y) && self.pin_recipe() { return true }
            if plans && self.desk.variant.is_none() {
                if has(Y) { self.desk.palette_pin();return true; }
                if has(LS) { self.desk.palette_groups();return true; }
                if has(RS) { self.desk.palette_filter();return true; }
            }
            if plans && has(X) {
                self.desk_action(dashboard::Cmd::Tab(dashboard::BOOK_TAB),window);
                return true
            }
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
        if prev == Menu::None && has(VIEW) {
            self.open_map();
            return true;
        }
        if prev == Menu::None && self.workshop.sea.sailing() && !has(MENU) {
            self.pad.striking = None;
            self.pad.motion = m;
            if !self.paused {
                if has(Y) {
                    self.sea_action(K::KeyI)
                } else if has(B) {
                    self.sea_action(K::Tab)
                } else if has(X) {
                    self.sea_action(K::KeyE)
                } else if has(LB) {
                    self.sea_action(K::Space)
                } else if has(RB) {
                    self.sea_action(K::KeyF)
                } else if has(LEFT | RIGHT) {
                    self.sea_course(has(RIGHT))
                } else if has(UP) {
                    self.nav.resize()
                }
            }
            return true;
        }
        if !self.workshop.open || prev != Menu::None || has(MENU | Y | plan) {
            self.pad.striking = None
        }
        if prev == Menu::None && !has(MENU) && builder {
            let equipped = self.workshop.open;
            let hand = !equipped || homestead::hand(self.workshop.tool);
            let combat = equipped && self.workshop.tool == 36;
            let remove=if classic{RB}else{LB};
            let removing=if self.workshop.tool==9 {
                remove | if classic { RT } else { RB }
            }else{remove};
            if !hand && down(removing) && !down(VIEW) {
                self.pad.striking=None;
                self.pad.motion=m;
                self.removal_input(false,has(removing),has(A),now);
                return true
            }else if !self.desk.tools.mouse_hold(){self.desk.tools.cancel_removal()}
            m.guard=combat && self.cam.motion.foot && down(LT);
            if m.guard && has(LT){self.parry()}
            if down(VIEW) && has(DOWN) {self.survey();return true}
            if has(UP) {
                if down(VIEW) {
                    self.camera_mode();
                } else {
                    self.pad.striking = None;
                    self.draw_or_stow_weapon();
                }
                return true;
            }
            if hand && self.workshop.controls.lock.is_some() && !down(VIEW) && !has(RS | LEFT | RIGHT) {
                if let Some(dir) = flick { self.switch_target(dir); }
            }
            if has(jump) {
                self.workshop.controls.jump_queue = 0.15;
            }
            // LB is a continuous grip input. Keep its construction and menu
            // actions available, and never interpret a held grip as a roll.
            if hand && down(LB) && !down(VIEW | plan | Y) {
                m.grip = true;
                m.lift = if down(jump) { 1. } else { 0. };
                m.fast = false;
                self.pad.striking = None;
                self.pad.sprint = false;
                self.pad.motion = m;
                self.book.current.drift = false;
                self.climb = 0;
                self.stop_replay();
                return edge != 0 || m.swim != Vec2::ZERO || looking;
            }
            if hand && self.workshop.controls.lock.is_some() && has(LEFT | RIGHT) && !down(VIEW) {
                self.switch_target(if has(RIGHT) { 1. } else { -1. });
                return true;
            }
            if !equipped && has(LEFT|RIGHT) && !down(VIEW) {
                self.cycle_operation(if has(LEFT){-1}else{1});
                return true;
            }
            if hand && has(RS|LS) && equipped && (151..=162).contains(&self.workshop.tool) && !down(VIEW) {
                self.build_action(Build::Snap(has(RS))); return true;
            }
            if hand && has(RS) {
                self.target();
                return true;
            }
            if hand
                && (self.cam.motion.foot || combat)
                && (has(LB) && down(VIEW) || combat && has(plan) && !down(VIEW))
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
                self.desk.tools.cursor=None;
                self.build_action(Build::Toggle);
                return true;
            }
            if has(plan) {
                self.desk_action(dashboard::Cmd::Plans, window);
                return true;
            }
        }
        if has(LS) && prev == Menu::None && !self.workshop.open {
            self.pad.sprint = !self.pad.sprint
        }
        if m.swim.length_squared() < 0.015 && !has(LS) {
            self.pad.sprint = false
        }
        m.fast = if classic && !builder {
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
            } else if down(DOWN)
                || (!self.cam.motion.foot && homestead::hand(self.workshop.tool) && down(LT))
            {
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
            if classic && down(LT) && !homestead::hand(tool) {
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
            if has(X) {
                self.build_action(Build::Gate)
            } else if has(LEFT | RIGHT) {
                self.cycle_operation(if has(LEFT){-1}else{1});
            } else if has(LS | RS) {
                self.build_action(Build::Snap(has(RS)))
            } else if (151..=162).contains(&tool) && self.cam.motion.foot && has(LT) {
                self.build_action(Build::Turn)
            } else if !classic && !homestead::hand(tool) && has(LT | RT) {
                self.build_action(if has(LT) { Build::Reverse } else { Build::Turn })
            } else if tool==36 && has(if use_key==RB{RT}else{RB}) {
                self.pad.striking=None;
                self.strike_input(true);
            } else if has(use_key)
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
        } else if (down(DOWN) || down(LT)) && !self.cam.motion.foot {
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
                self.ctrl.desk.tools.cancel_removal();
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
        let restore_hammer = c.workshop.held_tool() == homestead::HAMMER;
        let restore_open = c.workshop.open;
        let restore_view = c.workshop.camp.first;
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
            let previous = c.desk.auto_pickup;
            for _ in layout..5 {
                tap(c, DOWN)
            }
            for chosen in [!previous, previous] {
                tap(c, A);
                if c.desk.auto_pickup != chosen || dashboard::Desk::default().auto_pickup != chosen
                {
                    return Err("Auto pickup setting did not persist".into());
                }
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
            tap(c,LS);
            if c.desk.palette_preview() {return Err("LS did not open groups".into())}
            tap(c,B);
            if !c.desk.palette_preview() {return Err("Could not return from groups".into())}
            c.desk.palette_tab(1);
            tap(c,RB);
            if c.desk.tab!=2 {return Err("Decks to Walls bumper failed".into())}
            tap(c,LB);
            if c.desk.tab!=1 {return Err("Walls back to Decks failed".into())}
            eprintln!("PAD PLANS PASS layout {layout} including blueprints");
            tap(c,X);
            if c.desk.plan()!=workshop::BOOK{return Err("X did not open Blueprints".into())}
            tap(c,RIGHT);
            tap(c,A);
            if c.workshop.tool!=workshop::CAPTURE{return Err("Capture not equipped".into())}
            let old_size=c.workshop.survey_size;
            tap(c,RS);
            if c.workshop.survey_size==old_size{return Err("Capture resize failed".into())}
            tap(c,plan);tap(c,X);
            tap(c,DOWN);tap(c,DOWN);tap(c,A);
            if c.desk.lettering.is_none(){return Err("Rename editor did not open".into())}
            tap(c,RIGHT);tap(c,A);tap(c,B);
            if c.desk.lettering.is_some()||c.desk.plan()!=workshop::BOOK{return Err("Editor cancel failed".into())}
            let choice=c.workshop.plan_index;
            c.workshop.plan_index=1;
            for button in [DOWN,DOWN,DOWN,RIGHT,A] {tap(c,button)}
            if c.desk.variant.is_none(){return Err("Edit design did not open".into())}
            for button in [DOWN,RIGHT,A,DOWN,LEFT,A] {tap(c,button)}
            if c.workshop.bp_staged()!=1{return Err(format!("Swap failed {}",c.desk.draft_notice))}
            tap(c,B);
            if c.workshop.bp_staged()!=0 || c.desk.variant.is_some(){return Err("Failed to discard edits".into())}
            tap(c,X);
            c.workshop.plan_index=choice;
            eprintln!("PAD BLUEPRINT PASS layout {layout}");
            c.desk.palette_tab(2);
            c.desk.focus=0;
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
            tap(c,Y);
            tap(c,Y);
            if c.desk.plan() != 11 {
                return Err("Pinning lost the highlighted plan".into());
            }
            c.draw(&mut self.render.painter, 1280., 720.);
            tap(c, A);
            if c.workshop.held_tool()!=homestead::HAMMER || c.workshop.tool != 11 || !c.workshop.open || c.paused || c.workshop.turn != 1 {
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
            tap(c,plan);
            if c.desk.plan()!=1{return Err("Shovel did not open Terrain".into())}
            tap(c,RIGHT);
            tap(c,A);
            if c.workshop.tool!=2 || c.workshop.held_tool()!=35{return Err("Terrain raise not active".into())}
            tap(c,LEFT);
            if c.workshop.tool!=1{return Err("Raise to Dig took more than one tap".into())}
            tap(c,RIGHT);
            tap(c,UP);tap(c,UP);
            if c.workshop.tool!=2 || !c.workshop.open{return Err("Weapon return lost terrain mode".into())}
            tap(c,Y);
            if c.desk.focus!=3{return Err("Hoe Gear highlight missing".into())}
            for _ in 0..4{tap(c,LEFT)}
            tap(c,A);
            if c.workshop.held_tool()!=homestead::HAMMER || c.desk.sheet!=Some(dashboard::Sheet::Plans) || c.desk.plan()!=11 {
                return Err(format!("Hammer equip lost the catalogue or recent wall, plan {}",c.desk.plan()));
            }
            tap(c,B);
            tap(c, VIEW | X);
            if c.workshop.open {return Err("View + X did not stow".into());}
            let on_arrival=c.cam;
            c.cam.motion.foot=true;
            c.cam.float=false;
            let buildings=construction::save();
            let mut demo=construction::replica::Batch::default();
            let pos=c.cam.eye+2.*Vec3::X-walking::EYE*Vec3::Y;
            demo.push(1,pos,0,Vec3::ZERO);
            demo.push(22,pos,0,Vec3::ZERO);
            demo.commit();
            c.workshop.bag.sites.push((pos-Vec3::X*4.,true));
            c.open_station(false);
            if c.desk.station.is_none()||c.desk.tab!=7{return Err(format!("Workbench opened wrong page {} {}",c.desk.tab,c.notice))}
            tap(c,RB);
            if c.desk.tab!=5{return Err("Workbench craft page missing".into())}
            tap(c,Y);tap(c,Y);
            tap(c,B);
            c.open_station(true);
            if c.desk.station.is_none()||c.desk.tab!=5{return Err("Forge opened wrong page".into())}
            tap(c,B);
            c.workshop.bag.sites.pop();
            construction::load(&buildings);
            c.cam=on_arrival;
            eprintln!("PAD TOOLS PASS layout {layout} groups, favourites, hammer, terrain, weapon return and station menus");
            let view = c.workshop.camp.first;
            tap(c, VIEW | UP);
            if view == c.workshop.camp.first {
                return Err("Camera button failed".into());
            }
            tap(c, VIEW | UP);
            tap(c, Y);
            tap(c, RB);
            tap(c, LB);
            tap(c, LEFT);tap(c, LEFT);
            tap(c, A);
            if c.workshop.tool != 41 {
                return Err("Could not equip torch".into());
            }
            tap(c, VIEW | X);
            c.workshop.choose(5, c.cam);
            tap(c, Y);
            tap(c, LB);
            if c.desk.tab != 11 || c.desk.focus != 0 {
                return Err("Food tab unreachable".into());
            }
            let before = (c.workshop.garden.food, c.workshop.herd.hp, c.workshop.controls.stamina);
            c.workshop.garden.food = 1;
            c.workshop.herd.hp = 70;
            c.workshop.controls.stamina = 40.;
            c.draw(&mut self.render.painter, 1280., 720.);
            tap(c, A);
            tap(c, A);
            if (c.workshop.garden.food, c.workshop.herd.hp, c.workshop.controls.stamina) != (0,82,58.) {
                return Err("One portion should restore 12 health and 18 stamina once".into());
            }
            (c.workshop.garden.food, c.workshop.herd.hp, c.workshop.controls.stamina) = before;
            eprintln!("PAD FOOD PASS layout {layout} Y, LB, A, empty stack");
            for tab in [10,9,8] {
                tap(c,LB);
                if c.desk.tab!=tab||c.desk.focus!=0{return Err(format!("Artisan tabs inaccessible {tab}"))}
                tap(c,DOWN);tap(c,UP);
                if c.desk.focus!=0{return Err("Artisan tab navigation failed".into())}
            }
            eprintln!("PAD ARTISANS PASS layout {layout} Skills, Gems, Brew");
            tap(c, LB);
            if c.desk.tab!=7||c.desk.focus!=0 {return Err("Armory tab unreachable".into());}
            tap(c, LB);
            if c.desk.tab!=6||c.desk.focus!=0 {return Err("Trade tab unreachable".into());}
            tap(c,DOWN);
            if c.desk.focus!=1 {return Err("Cannot select a sale".into());}
            tap(c, LB);
            if c.desk.tab!=5||c.desk.focus!=0 {return Err("Workshop tab unreachable".into());}
            tap(c,DOWN);
            if c.desk.focus!=1 {return Err("Cannot select the tool rack".into());}
            tap(c, LB);
            eprintln!("PAD TRADE PASS layout {layout} sale and tool rack selection, return to Sailing");
            if c.desk.tab != 4 {
                return Err("Sailing tab unreachable".into());
            }
            for _ in 0..5 {
                tap(c, DOWN);
            }
            tap(c, A);
            if c.desk.sheet != Some(dashboard::Sheet::Plans) || c.desk.plan() != 261 {
                return Err("Boat plan shortcut failed".into());
            }
            tap(c, A);
            if c.workshop.tool != 261 {
                return Err("Canoe selection failed".into());
            }
            tap(c, VIEW | X);
            c.workshop.choose(5, c.cam);
            tap(c, Y);
            for _ in 0..3 {tap(c,RB);}
            if c.desk.tab != 3 || c.desk.focus != 0 {
                return Err("Stonework tab unreachable".into());
            }
            tap(c, A);
            if c.desk.sheet != Some(dashboard::Sheet::Plans) || c.desk.plan() != 248 {
                return Err("No cave landing plan".into());
            }
            tap(c, A);
            if c.workshop.tool != 248 {
                return Err("Cave landing was not equipped".into());
            }
            tap(c, VIEW | X);
            c.workshop.choose(5, c.cam);
            tap(c, Y);
            for _ in 0..2 {tap(c,RB);}
            if c.desk.tab != 2 || c.desk.focus != 0 {
                return Err("Garden tab unreachable".into());
            }
            tap(c, A);
            if c.desk.sheet != Some(dashboard::Sheet::Plans) || c.desk.plan() != 151 || c.paused {
                return Err("Garden plan shortcut failed".into());
            }
            tap(c, RIGHT);
            tap(c, A);
            if c.workshop.tool != 152 {
                return Err("Taro selection failed".into());
            }
            let old_count=c.workshop.row_count;
            tap(c,RS);
            if c.workshop.row_count==old_count{return Err("Row length unchanged".into())}
            tap(c,LS);
            if c.workshop.row_count!=old_count{return Err("Row decrement failed".into())}
            tap(c,Y);
            if c.desk.focus!=5{return Err("Missing cultivator gear slot".into())}
            tap(c,A);
            if c.desk.sheet!=Some(dashboard::Sheet::Plans)||c.desk.plan()!=152{return Err("Cultivator did not recall taro".into())}
            tap(c,B);
            tap(c, VIEW | X);
            c.workshop.choose(5, c.cam);
            // Exercise the same input edges as XInput, including resuming after a paused hold.
            let base = c.cam;
            let logs = c.workshop.timber;
            tap(c, Y);
            // Sailing is four tabs forward from Gear, independent of appended tabs.
            for _ in 0..4 { tap(c, RB); }
            if c.desk.tab!=4||c.desk.focus!=0{return Err("Trial boat row unreachable".into())}
            tap(c, A);
            if !c.workshop.sea.sailing() {
                return Err(format!("No trial on pad {}", c.workshop.bag.notice));
            }
            tap(c, Y);
            if c.desk.sheet != Some(dashboard::Sheet::Cargo) {
                return Err("No cargo on Y".into());
            }
            tap(c, A);
            if c.workshop.timber + 1 != logs {
                return Err("Failed to load log on pad".into());
            }
            tap(c, RB);
            tap(c, A);
            tap(c, B);
            if c.workshop.timber != logs || c.paused {
                return Err("Failed to unload or resume".into());
            }
            let old = c.workshop.sea.helm().unwrap().p;
            step(c, 0, 0, 255, 0);
            for _ in 0..25 {
                c.tick(0.04, &self.render.blocks)
            }
            if old.distance(c.workshop.sea.helm().unwrap().p) < 0.5 {
                return Err("Right trigger did not drive".into());
            }
            step(c, 0, 0, 0, 0);
            for _ in 0..45 {
                c.tick(0.04, &self.render.blocks)
            }
            tap(c, LB);
            if c.workshop.sea.helm().unwrap().moor.is_none() {
                return Err("LB did not anchor".into());
            }
            tap(c, B);
            if c.desk.sheet != Some(dashboard::Sheet::Bag) || c.desk.tab != 4 {
                return Err("B did not reach Sailing".into());
            }
            tap(c, B);
            tap(c, X);
            if c.workshop.sea.sailing() {
                return Err("X did not leave boat".into());
            }
            c.workshop.sea = Default::default();
            c.workshop.open = true;
            c.workshop.choose(36, c.cam);
            c.cam.motion = Default::default();
            c.cam.float = true;
            c.cam.eye.y = c.cam.sea() + 0.42;
            c.cam.pitch = 0.;
            c.vel = Vec3::ZERO;
            step(c, 0, 255, 0, 0);
            c.tick(1. / 60., &self.render.blocks);
            step(c, 0, 0, 0, 0);
            for _ in 0..34 {
                c.tick(1. / 60., &self.render.blocks);
            }
            if c.cam.float || c.cam.eye.y > -0.45 {
                return Err(format!(
                    "LT dive failed layout {} y={} float={}",
                    layout, c.cam.eye.y, c.cam.float
                ));
            }
            eprintln!("PAD DIVE PASS layout {} y={}", layout, c.cam.eye.y);
            // Use actual debounced controller events. A held Jump cannot
            // trigger the next stroke until the player lets go and taps again.
            let jump=if layout==2 {B}else{A};
            c.workshop.controls.jump_queue=0.;
            step(c,LB,0,0,0);
            if !c.pad.motion.grip || c.workshop.controls.jump_queue>0. || c.workshop.controls.rolling>0. {
                return Err(format!("Grip doubles as jump or roll in layout {layout}"));
            }
            step(c,LB|jump,0,0,0);
            if !c.pad.motion.grip || c.workshop.controls.jump_queue<=0. {
                return Err(format!("Missed wall jump edge in layout {layout}"));
            }
            c.workshop.controls.jump_queue=0.;
            step(c,LB|jump,0,0,0);
            if c.workshop.controls.jump_queue>0. {
                return Err(format!("Held wall jump repeated in layout {layout}"));
            }
            step(c,0,0,0,0);
            step(c,jump,0,0,0);
            if c.pad.motion.grip || c.workshop.controls.jump_queue<=0. {
                return Err(format!("Jump unexpectedly grabbed the wall in layout {layout}"));
            }
            c.workshop.controls.jump_queue=0.;
            step(c,0,0,0,0);
            eprintln!("PAD CLIMB PASS layout {layout} separate LB, Jump, single lunge edge");
            let swim_cam=c.cam;
            c.cam.float=false;c.cam.motion.foot=true;
            c.workshop.controls=Default::default();
            step(c,0,255,0,0);
            if !c.pad.motion.guard||c.workshop.controls.stamina>=100. {
                return Err(format!("Guard / parry edge missing on {layout}"))
            }
            step(c,0,0,0,0);
            for power in [false,true] {
                c.workshop.controls=Default::default();
                let shoulder=(layout==0)!=power;
                step(c,if shoulder{RB}else{0},0,if shoulder{0}else{255},0);
                if c.workshop.controls.attack<=0.||c.workshop.controls.heavy!=power{
                    return Err(format!("Attack mismatch heavy={power} on layout {layout}"))
                }
                step(c,0,0,0,0);
            }
            c.workshop.controls=Default::default();
            c.cam=swim_cam;
            eprintln!("PAD DUEL PASS layout {layout} guard, light and heavy");
            let hud=c.hud;
            step(c,VIEW,0,0,0);
            step(c,VIEW|UP,0,0,0);
            step(c,0,0,0,0);
            if c.hud!=hud {return Err("Survey toggled HUD".into())}
            let prior=c.cam.eye;
            for chord in [VIEW|LEFT,VIEW|RIGHT,VIEW|DOWN,VIEW|Y,LB] {
                tap(c,chord);
                if c.desk.sheet.is_some(){c.sheet(None)}
                if c.cam.eye!=prior {return Err("Controller shortcut teleported player".into())}
            }
            c.find_hunter();
            tap(c, RS);
            let mark = c
                .workshop
                .controls
                .focus()
                .ok_or("RS did not acquire lock")?;
            if c.workshop.controls.kind != tactics::Kind::Spider {
                return Err("Spider approach chose another target".into());
            }
            let pos = c.cam.eye;
            let lateral = c.workshop.controls.facing(c.cam).cross(Vec3::Y);
            c.controller(
                Raw {
                    lx: 26000,
                    ..Default::default()
                },
                &self.w,
                now,
            );
            for _ in 0..7 {
                c.tick(1. / 60., &self.render.blocks)
            }
            step(c, 0, 0, 0, 0);
            let shift = lateral.dot(c.cam.eye - pos);
            let radius_error =
                ((pos - mark).with_y(0.).length() - (c.cam.eye - mark).with_y(0.).length()).abs();
            if shift < 0.005 || radius_error > 0.15 {
                return Err(format!(
                    "Lock strafe layout {layout} shift {shift} radius error {radius_error}"
                ));
            }
            tap(c, RS);
            if c.workshop.controls.lock.is_some() {
                return Err("RS failed to release".into());
            }
            eprintln!(
                "PAD LOCK PASS layout {layout} shift {shift:.4} radius error {radius_error:.5}"
            );
            c.cam = base;
            c.workshop.choose(5, base);
            c.vel = Vec3::ZERO;
            eprintln!(
                "NATIVE PAD PASS layout {} sailing, cargo, anchor, disembark, stonework and cultivation",
                layout
            );
        }
        c.desk.layout = saved;
        c.desk.persist().map_err(|e| e.to_string())?;
        c.workshop.choose(restore_tool, c.cam);
        if restore_hammer {
            c.workshop.choose(homestead::HAMMER, c.cam);
        }
        c.workshop.open = restore_open;
        c.workshop.camp.first = restore_view;
        c.pad.release();
        Ok(())
    }
    pub(super) fn check_travel_input(&mut self) -> Result<(), String> {
        let now=Instant::now();
        let step=|s:&mut Self,buttons:u16| {
            s.ctrl.controller(Raw{buttons,..Default::default()},&s.w,now);
        };
        let tap=|s:&mut Self,b|{step(s,b);step(s,0)};
        let original=self.ctrl.cam.eye;
        let layout=self.ctrl.desk.layout;
        for idx in 0..3 {
            self.ctrl.desk.layout=idx;
            self.ctrl.pad.release();
            step(self,0);
            for key in [LB,RB,LEFT,RIGHT,VIEW|LEFT,VIEW|RIGHT,X] {tap(self,key)}
            if self.ctrl.cam.eye!=original || self.ctrl.menu!=Menu::None {return Err("Shortcut moved the player".into())}
            tap(self,UP);
            if !self.ctrl.workshop.open || self.ctrl.workshop.tool!=36 {return Err("Weapon not drawn".into())}
            tap(self,UP);
            if self.ctrl.workshop.open{return Err("Weapon not stowed".into())}
            tap(self,VIEW);
            self.frame()?;
            tap(self,A);
            if self.ctrl.menu!=Menu::Map || self.ctrl.cam.eye!=original{return Err("Single A travelled".into())}
            tap(self,B);
            if self.ctrl.menu!=Menu::None{return Err("Map did not close".into())}
        }
        self.ctrl.desk.layout=layout;
        self.ctrl.key(K::KeyM,true,&self.w);
        self.ctrl.key(K::KeyM,false,&self.w);
        self.frame()?;
        self.ctrl.check_map_landing()?;
        eprintln!("MAP PASS all layouts, weapon draw/stow, no instant travel, double-click to sea");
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
        step(self,VIEW);
        step(self,0);
        self.frame()?;
        if self.ctrl.menu!=Menu::Map {return Err("View did not open the map".into())}
        let prior=self.ctrl.cam.eye;
        step(self,A);
        step(self,0);
        if self.ctrl.cam.eye!=prior || self.ctrl.menu!=Menu::Map {return Err("Single press travelled".into())}
        step(self,B);
        step(self,0);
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

#[cfg(test)]
mod flick_tests {
    use super::*;
    #[test]
    fn one_switch_per_deliberate_horizontal_flick() {
        let mut pad=Gamepad::default();
        for x in [1.,0.,0.12,0.45] { assert_eq!(pad.flick(vec2(x,0.)),None); }
        assert_eq!(pad.flick(Vec2::X),Some(1.));
        for x in [1.,0.51,0.8,-1.,0.21] { assert_eq!(pad.flick(vec2(x,0.)),None); }
        pad.flick(Vec2::ZERO);
        assert_eq!(pad.flick(-Vec2::X),Some(-1.));
        pad.flick(Vec2::ZERO);
        assert_eq!(pad.flick(Vec2::Y),None);
        assert_eq!(pad.flick(Vec2::X),None);
    }
}
