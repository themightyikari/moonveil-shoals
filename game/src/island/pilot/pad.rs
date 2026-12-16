//! XInput is sampled only by the focused swim window. Digital actions and
//! analogue motion share the same pilot, collision checks and save path as keys.
use super::*;
const UP: u16 = 1;
const DOWN: u16 = 2;
const LEFT: u16 = 4;
const RIGHT: u16 = 8;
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
        let edge = self.pad.edges(raw.buttons);
        self.pad.motion = Motion::default();
        if self.book.busy() {
            return false;
        }
        let m = raw.motion();
        let moving = m.swim != Vec2::ZERO || m.lift != 0.;
        let looking = m.look != Vec2::ZERO;
        if edge != 0 || moving || looking {
            self.pad.active = true
        }
        let deep = self.book.current.spec.generator >= 5;
        let has = |b: u16| edge & b != 0;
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
        } else if has(B) {
            self.action(Action::Book(Cmd::Drift), window)
        } else if has(UP) {
            self.action(Action::Book(Cmd::Home), window)
        } else if has(DOWN) {
            self.action(Action::Panel(Menu::World), window)
        } else if has(LEFT) && deep {
            self.action(Action::Pursuit(false), window)
        } else if has(RIGHT) && deep {
            self.action(Action::Pursuit(true), window)
        } else if has(LB) && deep {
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
