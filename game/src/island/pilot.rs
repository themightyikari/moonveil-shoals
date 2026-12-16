use super::*;
mod climate;
mod dives;
mod pad;
mod phase;
mod surge;
mod tides;
pub(super) use climate::weather_check;
mod worlds;
use render::Render;
use std::{collections::HashSet, time::Duration};
pub(super) use surge::test_surf;
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{KeyCode as K, PhysicalKey},
    window::{CursorIcon, Fullscreen, Icon, Window, WindowId},
};
pub(super) use worlds::{capture_atlas, verify_worlds};
use worlds::{Book, Cmd, Tab};
#[derive(Clone, Copy, PartialEq)]
enum Menu {
    None,
    World,
    Places,
    Finds,
    Expedition,
    Habitats,
    Water,
    Climate,
    Graphics,
    Help,
}
#[derive(Clone, Copy)]
enum Action {
    Book(Cmd),
    Panel(Menu),
    Go(usize),
    Visit(usize, bool),
    Forage,
    Residents,
    Shoal,
    Notes,
    Feature(bool),
    VisitDeep,
    Lagoon(usize),
    NextCove,
    Ruins(usize, bool),
    Watch(bool),
    Pacific(usize),
    NextBank,
    Traverse,
    RuinGuide,
    Moon(usize, bool),
    MoonGuide,
    Abyss(usize, bool),
    AbyssGuide,
    Coral,
    Pursuit(bool),
    EmberGuide,
    Ember(usize, bool),
    Scout(usize),
    Water(u8),
    Change(climate::Set),
    Fx(u32),
    Classic,
    Rain,
    Light,
    Rise,
    Show,
    Snapshot,
    Habitat(usize),
    Record,
    Replay,
    Full,
    Pause,
}
#[derive(Clone, Copy)]
struct Hit {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    a: Action,
}
impl Hit {
    fn has(self, p: Vec2) -> bool {
        p.x >= self.x && p.y >= self.y && p.x < self.x + self.w && p.y < self.y + self.h
    }
}
const PLACES: [&str; 8] = [
    "Lagoon",
    "Beach",
    "Sea arch",
    "Kelp forest",
    "Blue hole",
    "Lower passage",
    "Headland",
    "Outer wall",
];
const SKY: [&str; 3] = ["Passing rain", "Rain", "Clear"];
const HOUR: [&str; 3] = ["Day", "Sunset", "Night"];
pub(super) struct Pilot {
    book: Book,
    cam: Camera,
    keys: HashSet<K>,
    cursor: Vec2,
    drag: bool,
    vel: Vec3,
    menu: Menu,
    hud: bool,
    hits: Vec<Hit>,
    recent_foragers: Vec<Vec3>,
    lagoon_stop: usize,
    ruin_stop: usize,
    moon_stop: usize,
    abyss_stop: usize,
    coral_seen: Vec<Vec3>,
    pursuit: Option<bool>,
    neighborhood: bool,
    look_shoal: bool,
    last_habitat: Option<usize>,
    snapshot: bool,
    previous_shoal: Option<u64>,
    show_notes: bool,
    focus_key: Option<u64>,
    pad: pad::Gamepad,
    ember_stop: usize,
    scout: Option<(usize, u8)>,
    watching: Option<bool>,
    refocus: Option<bool>,
    pacific_stop: usize,
    rain: usize,
    light: usize,
    climb: i8,
    clock: f32,
    paused: bool,
    weather_clock: f32,
    activity: weather::Activity,
    notice: String,
    expiry: f32,
    track: track::Track,
    replay: Option<(Vec<Camera>, f32)>,
}
impl Pilot {
    pub(super) fn new() -> Self {
        Self {
            book: Book::init(),
            cam: world::active().start(0),
            keys: HashSet::new(),
            cursor: Vec2::splat(-10.),
            drag: false,
            vel: Vec3::ZERO,
            menu: Menu::None,
            hud: true,
            hits: Vec::new(),
            recent_foragers: Vec::with_capacity(6),
            lagoon_stop: 0,
            ruin_stop: 0,
            moon_stop: 0,
            abyss_stop: 0,
            coral_seen: Vec::new(),
            pursuit: None,
            neighborhood: false,
            look_shoal: false,
            last_habitat: None,
            snapshot: false,
            previous_shoal: None,
            show_notes: false,
            focus_key: None,
            pad: Default::default(),
            ember_stop: 0,
            scout: None,
            watching: None,
            refocus: None,
            pacific_stop: 0,
            rain: 0,
            light: 0,
            climb: 0,
            clock: 0.,
            paused: false,
            weather_clock: 0.,
            activity: Default::default(),
            notice: String::new(),
            expiry: 0.,
            track: track::Track::default(),
            replay: None,
        }
    }
    fn tell(&mut self, s: String) {
        self.notice = s;
        self.expiry = self.clock + 3.5;
    }
    fn toggle(&mut self, panel: Menu) {
        self.hud = true;
        self.menu = if self.menu == panel {
            Menu::None
        } else {
            panel
        };
    }
    fn hit(&self) -> Option<Action> {
        if !self.hud {
            return None;
        }
        self.hits
            .iter()
            .rev()
            .find(|h| h.has(self.cursor))
            .map(|h| h.a)
    }
    fn stop_replay(&mut self) {
        if self.replay.take().is_some() {
            // Older swims only recorded a daylight value. Restore the sky
            // controls when taking over, without snapping a live sky to noon.
            weather::restore(
                &mut self.cam,
                self.book.current.spec,
                self.rain,
                self.weather_clock,
            );
            if self.cam.sky.active() {
                self.weather_clock = self.cam.sky.age;
                return;
            }
            self.light = if self.cam.day > 0.6 {
                0
            } else if self.cam.day > 0.14 {
                1
            } else {
                2
            };
            self.cam.day = [1., 0.21, 0.04][self.light];
        }
    }
    fn action(&mut self, a: Action, window: &Window) {
        if self.book.busy() {
            return;
        }
        if !matches!(
            a,
            Action::Notes
                | Action::Snapshot
                | Action::Replay
                | Action::Full
                | Action::Show
                | Action::Pause
                | Action::Panel(_)
        ) {
            self.stop_replay();
        }
        match a {
            Action::Book(c) => {
                if matches!(c, Cmd::Tab(_)) && self.menu != Menu::World {
                    self.menu_worlds();
                }
                self.invoke(c);
            }
            Action::Panel(Menu::World) => self.menu_worlds(),
            Action::Panel(m) => self.toggle(m),
            Action::Ember(stop, next) => {
                if let Some((view, i, count)) = caldera::visit(self.cam, stop, next, None) {
                    self.travel(view);
                    self.ember_stop = (stop + 1) % 3;
                    self.tell(format!(
                        "{}    ·    Field {} of {}    ·    F12   Explore",
                        caldera::NAMES[stop],
                        i + 1,
                        count
                    ));
                } else {
                    self.tell("No clear dive site here.".into());
                }
            }
            Action::Moon(stop, next) => {
                if let Some((view, i, count)) = nacre::visit(self.cam, stop, next, None) {
                    self.travel(view);
                    self.moon_stop = (stop + 1) % 3;
                    self.tell(format!(
                        "{}    ·    Garden {} of {}    ·    F12   Explore",
                        nacre::NAMES[stop],
                        i + 1,
                        count
                    ));
                } else {
                    self.tell("No clear dive site here.".into());
                }
            }
            Action::Abyss(stop, next) => {
                if let Some((view, i, count)) = midnight::visit(self.cam, stop, next, None) {
                    self.travel(view);
                    self.abyss_stop = (stop + 1) % 3;
                    self.tell(format!(
                        "{}    ·    Basin {} of {}    ·    F12   Explore",
                        midnight::NAMES[stop],
                        i + 1,
                        count
                    ));
                } else {
                    self.tell("No clear dive site here.".into());
                }
            }
            Action::Pursuit(dolphin) => {
                self.menu = Menu::None;
                self.paused = false;
                self.pursuit = Some(dolphin);
            }
            Action::Coral => self.coral_view(),
            Action::Scout(i) => {
                self.scout = Some((i, 0));
                self.menu = Menu::None;
                self.paused = false;
            }
            Action::Traverse
            | Action::RuinGuide
            | Action::EmberGuide
            | Action::AbyssGuide
            | Action::MoonGuide => {
                let moon = matches!(a, Action::MoonGuide);
                let deep = matches!(a, Action::AbyssGuide);
                let heat = matches!(a, Action::EmberGuide);
                let ruin = matches!(a, Action::RuinGuide);
                let guide = if moon {
                    nacre::GUIDE
                } else if deep {
                    midnight::GUIDE
                } else if heat {
                    caldera::GUIDE
                } else if ruin {
                    streets::GUIDE
                } else {
                    passage::GUIDE
                };
                self.menu = Menu::None;
                self.paused = false;
                if self.book.course == Some(guide) {
                    self.book.course = None;
                    self.book.traverse.clear();
                    self.tell("Swim guide off".into());
                } else {
                    self.book.traverse = if moon {
                        nacre::guide(self.cam)
                    } else if deep {
                        midnight::guide(self.cam)
                    } else if heat {
                        caldera::guide(self.cam)
                    } else if ruin {
                        streets::guide(self.cam)
                    } else {
                        passage::guide(self.cam)
                    };
                    if self.book.traverse.is_empty() {
                        self.tell("No clear approach found.".into());
                    } else {
                        self.hud = true;
                        self.book.course = Some(guide);
                        self.book.current.drift = false;
                        self.tell("Follow the bearing. It updates as you reach each stop.".into());
                    }
                }
            }
            Action::Ruins(stop, next) => {
                if let Some((view, index, n)) = streets::visit(self.cam, stop, next, None) {
                    self.travel(view);
                    self.ruin_stop = (stop + 1) % 3;
                    self.tell(format!(
                        "{}    ·    District {} of {}     ·     F6 to explore",
                        streets::NAMES[stop],
                        index + 1,
                        n
                    ));
                } else {
                    self.tell("Could not find a clear path to the ruins.".into());
                }
            }
            Action::Watch(giant) => {
                self.watching = Some(giant);
                self.menu = Menu::None;
            }
            Action::Pacific(_) | Action::NextBank => {
                let which = if let Action::Pacific(i) = a {
                    passage::Visit::Stop(i)
                } else {
                    passage::Visit::Next
                };
                if let Some(place) = passage::visit(self.cam, which) {
                    self.travel(place.view);
                    self.pacific_stop = (place.stop + 1) % 3;
                    self.tell(format!(
                        "{}     ·     Bank {} of {}     ·     F4 for bearings",
                        passage::NAMES[place.stop],
                        place.index + 1,
                        place.total
                    ));
                } else {
                    self.tell("No other clear approach found here.".into());
                }
            }
            Action::NextCove => {
                if let Some((view, index, count)) = coast::next(self.cam, false) {
                    self.travel(view);
                    self.lagoon_stop = 1;
                    self.tell(format!(
                        "Lagoon {} of {}     ·     Q for tidal channel",
                        index + 1,
                        count
                    ));
                } else {
                    self.tell("No other sheltered inlet found in this world.".into());
                }
            }
            Action::Lagoon(kind) => {
                if let Some(view) = coast::visit(self.cam, kind) {
                    self.travel(view);
                    self.tell(coast::NAMES[kind].into());
                } else if let Some(entry) = atlas::points().map(|chart| chart[1]) {
                    self.travel(entry);
                    self.tell("Tropical Lagoon    /    No clear approach here".into());
                }
                self.lagoon_stop = (kind + 1) % 3;
            }
            Action::VisitDeep => {
                if let Some((view, name)) = discoveries::deep_visit(self.cam.eye) {
                    self.travel(view);
                    self.tell(format!(
                        "{name}     /     {:.0} m      ·      I for next site",
                        -view.eye.y
                    ));
                } else {
                    self.tell("No deep sites in this world.".into());
                }
            }
            Action::Feature(vents) => {
                let mut places = clearance::features();
                let here = self.cam.eye;
                let biome = habitat::sample(here).dominant();
                places.retain(|a| a.3 < 8 && (a.3 == 7) == vents && a.0.distance(here) < 101.);
                let priority = |a: &clearance::Feature| {
                    let d = a.0.distance(here);
                    d + if d < 1.65 * a.2 + 0.71 { 60. } else { 0. }
                        + if a.3 == biome { 0. } else { 31. }
                };
                places.sort_by(|a, b| priority(a).total_cmp(&priority(b)));
                if let Some((view, k)) = places
                    .into_iter()
                    .find_map(|a| clearance::observe(self.cam, a).map(|c| (c, a.3)))
                {
                    self.travel(view);
                    self.tell(
                        [
                            "Moon anemones",
                            "Fluted giant clam",
                            "Golden bladder kelp",
                            "Scarlet tube worms",
                            "Harp gorgonian",
                            "Glass basket sponge",
                            "Ammonite bed",
                            "Hydrothermal chimney",
                        ][k]
                            .into(),
                    );
                } else if vents && atlas::points().is_some() {
                    self.travel(atlas::points().unwrap()[3]);
                    self.tell("Ember Reef     /     Press Z again once the reef loads for a vent close-up".into());
                } else {
                    self.tell("Swim further along the slope for a clear view".into())
                }
            }
            Action::Notes => {
                self.menu = Menu::None;
                self.show_notes = !self.show_notes;
                self.focus_key = None;
                self.hud = true;
            }
            Action::Shoal => {
                self.menu = Menu::None;
                self.paused = false;
                self.look_shoal = true;
            }
            Action::Residents => {
                self.menu = Menu::None;
                self.paused = false;
                self.neighborhood = true;
            }
            Action::Forage => {
                if let Some((view, marker, title)) =
                    botany::benthic::encounter(self.cam, &self.recent_foragers)
                {
                    self.recent_foragers.push(marker);
                    if self.recent_foragers.len() > 6 {
                        self.recent_foragers.remove(0);
                    }
                    self.travel(view);
                    self.tell(title.into());
                    return;
                }
                let mut local = clearance::animals();
                // Prefer fresh sightings. Keep a stable order when several
                // animals share a ledge and their tiles streamed in together.
                let score = |p: Vec3| {
                    let seen = self.recent_foragers.iter().position(|&q| p == q);
                    let distance = p.distance(self.cam.eye);
                    (seen.map_or(0, |i| i + 1), (distance < 2.6) as u8, distance)
                };
                local.sort_by(|a, b| {
                    let (s, n, d) = score(a.0);
                    let (t, m, e) = score(b.0);
                    (s, n)
                        .cmp(&(t, m))
                        .then_with(|| d.total_cmp(&e))
                        .then_with(|| a.0.x.total_cmp(&b.0.x))
                        .then_with(|| a.0.z.total_cmp(&b.0.z))
                });
                let next = local
                    .iter()
                    .find_map(|&a| clearance::watch(self.cam, a).map(|view| (view, a.3, a.0)));
                if let Some((view, id, p)) = next {
                    self.recent_foragers.retain(|&q| q != p);
                    if self.recent_foragers.len() >= 6 {
                        self.recent_foragers.remove(0);
                    }
                    self.recent_foragers.push(p);
                    self.travel(view);
                    self.tell(
                        [
                            "Lyra, squat lobster",
                            "Poppy, swimming crab",
                            "Moss, decorator crab",
                            "Clinker, rock crab",
                            "Skipper, spiny lobster",
                            "Tuft, yeti crab",
                            "Regent, clawed lobster",
                        ][id]
                            .into(),
                    );
                } else {
                    self.tell("No crabs or lobsters close by. Try the next shelf.".into());
                }
            }
            Action::Visit(key, guide) => {
                if let Some(s) = discoveries::all().iter().find(|s| s.key == key) {
                    if guide {
                        self.book.course = if self.book.course == Some(key + 11) {
                            None
                        } else {
                            Some(key + 11)
                        };
                        self.menu = Menu::None;
                        self.paused = false;
                    } else {
                        self.travel(s.camera());
                        self.tell(discoveries::NAMES[key].into());
                    }
                }
            }
            Action::Change(set) => {
                self.change_weather(set);
            }
            Action::Fx(bit) => {
                if render::fx::available() & bit != 0 {
                    render::fx::toggle(bit);
                } else {
                    self.tell("This option is unavailable on this device".into());
                }
            }
            Action::Water(which) => {
                if surface::change(which).is_err() {
                    self.tell("Could not save this preference".into());
                }
            }
            Action::Go(i) => {
                let start = self.book.current.spec.start(i);
                self.cam = Camera {
                    t: self.cam.t,
                    day: self.cam.day,
                    rain: self.cam.rain,
                    band: self.cam.band,
                    sky: self.cam.sky,
                    ..start
                };
                self.cam.bob();
                self.book.current.drift = false;
                self.vel = Vec3::ZERO;
                self.climb = 0;
                self.menu = Menu::None;
                self.paused = false;
            }
            Action::Classic => {
                self.menu = Menu::None;
                match std::env::current_exe()
                    .and_then(|e| std::process::Command::new(e).arg("--classic").spawn())
                {
                    Ok(_) => {
                        self.paused = true;
                        self.tell("Cove opened in a separate window".into());
                    }
                    Err(e) => self.tell(format!("Couldn't launch Cove ({e})")),
                }
            }
            Action::Rain if self.cam.sky.active() => self.toggle(Menu::Climate),
            Action::Light if self.cam.sky.active() => self.toggle(Menu::Climate),
            Action::Rain => {
                self.paused = false;
                self.rain = (self.rain + 1) % 3;
                self.weather_clock = if self.rain == 0 { 12. } else { 0. };
            }
            Action::Light => {
                self.light = (self.light + 1) % 3;
                self.cam.day = [1., 0.21, 0.04][self.light];
            }
            Action::Rise => {
                self.paused = false;
                if self.climb != 0 {
                    self.climb = 0;
                } else if self.cam.float {
                    self.climb = -1;
                    self.cam.float = false;
                } else {
                    self.climb = 1;
                }
            }
            Action::Show => {
                self.hud = !self.hud;
                self.menu = Menu::None;
                self.hits.clear();
            }
            Action::Habitat(k) => {
                if let Some(c) = tides::habitat(k, self.cam) {
                    self.travel(c);
                    self.last_habitat = Some(k);
                    let (area, name, _) = tides::HABITATS[k];
                    self.tell(format!(
                        "{area}    ·    {name}    ·    Page Down for the next habitat"
                    ));
                } else {
                    self.menu = Menu::None;
                    self.tell(
                        "No clear approach in this world. Choose another habitat from F12.".into(),
                    );
                }
            }
            Action::Snapshot => self.snapshot = true,
            Action::Record => {
                let status = self.track.toggle().unwrap_or_else(|e| e);
                self.track.sample(self.cam);
                self.tell(status);
            }
            Action::Replay => {
                if self.replay.is_some() {
                    self.stop_replay();
                } else if self.track.recording() {
                    self.tell("Press V to finish recording first".into());
                } else {
                    match track::latest() {
                        Ok(frames) => {
                            self.paused = false;
                            self.vel = Vec3::ZERO;
                            self.climb = 0;
                            self.menu = Menu::None;
                            self.replay = Some((frames, 0.));
                        }
                        Err(e) => self.tell(e),
                    }
                }
            }
            Action::Full => window.set_fullscreen(if window.fullscreen().is_some() {
                None
            } else {
                Some(Fullscreen::Borderless(None))
            }),
            Action::Pause => {
                self.paused = !self.paused;
                self.vel = Vec3::ZERO;
            }
        }
    }
    fn key(&mut self, k: K, down: bool, w: &Window) {
        if !down {
            self.keys.remove(&k);
            return;
        }
        if self.book.busy() {
            return;
        }
        if self.menu == Menu::World {
            self.type_key(k, None);
            return;
        }
        if !self.keys.insert(k) {
            return;
        }
        use K::*;
        if matches!(
            k,
            KeyW | KeyA
                | KeyS
                | KeyD
                | KeyC
                | Space
                | ControlLeft
                | ArrowLeft
                | ArrowRight
                | ArrowUp
                | ArrowDown
                | Escape
        ) {
            self.stop_replay();
        }
        if matches!(k, KeyW | KeyA | KeyS | KeyD | Space | KeyC | ControlLeft) {
            self.book.current.drift = false;
        }
        let a = match k {
            Insert if self.book.current.spec.generator >= 5 => Action::Notes,
            End if self.book.current.spec.generator >= 5 => Action::Shoal,
            KeyY => Action::Panel(Menu::Graphics),
            F12 if self.book.current.spec.generator >= 5 => Action::Panel(Menu::Expedition),
            Minus if self.book.current.spec.generator >= 5 => Action::Moon(self.moon_stop, false),
            Equal if self.book.current.spec.generator >= 5 => Action::Moon(0, true),
            Backquote if self.book.current.spec.generator >= 5 => Action::MoonGuide,
            Quote if self.book.current.spec.generator >= 5 => Action::Residents,
            Comma if self.book.current.spec.generator >= 5 => Action::Abyss(self.abyss_stop, false),
            Period if self.book.current.spec.generator >= 5 => Action::Abyss(0, true),
            Slash if self.book.current.spec.generator >= 5 => Action::AbyssGuide,
            Semicolon if self.book.current.spec.generator >= 5 => Action::Coral,
            Digit9 if self.book.current.spec.generator >= 5 => Action::Pursuit(false),
            Digit0 if self.book.current.spec.generator >= 5 => Action::Pursuit(true),
            BracketLeft if self.book.current.spec.generator >= 5 => {
                Action::Ember(self.ember_stop, false)
            }
            BracketRight if self.book.current.spec.generator >= 5 => Action::Ember(0, true),
            Backslash if self.book.current.spec.generator >= 5 => Action::EmberGuide,
            F10 if self.book.current.spec.generator >= 5 => Action::RuinGuide,
            F6 if self.book.current.spec.generator >= 5 => Action::Ruins(self.ruin_stop, false),
            F7 if self.book.current.spec.generator >= 5 => Action::Ruins(0, true),
            F8 if self.book.current.spec.generator >= 5 => Action::Watch(false),
            F9 if self.book.current.spec.generator >= 5 => Action::Watch(true),
            F2 if self.book.current.spec.generator >= 5 => Action::Pacific(self.pacific_stop),
            F3 if self.book.current.spec.generator >= 5 => Action::NextBank,
            F4 if self.book.current.spec.generator >= 5 => Action::Traverse,
            KeyE if self.book.current.spec.generator >= 5 => Action::NextCove,
            KeyQ if self.book.current.spec.generator >= 5 => Action::Lagoon(self.lagoon_stop),
            KeyI if self.book.current.spec.generator >= 5 => Action::VisitDeep,
            KeyX if self.book.current.spec.generator >= 5 => Action::Feature(false),
            KeyZ if self.book.current.spec.generator >= 5 => Action::Feature(true),
            KeyK if self.book.current.spec.generator >= 5 => Action::Forage,
            KeyL if self.book.current.spec.generator >= 5 => Action::Panel(Menu::Finds),
            KeyU if self.book.current.spec.generator >= 5 => Action::Panel(Menu::Water),
            KeyO => Action::Panel(Menu::World),
            Tab if self.book.current.spec.generator >= 3 => {
                Action::Book(Cmd::Tab(worlds::Tab::Atlas))
            }
            KeyN => {
                self.menu_worlds();
                self.invoke(Cmd::Tab(worlds::Tab::Create));
                return;
            }
            KeyJ => {
                self.menu_worlds();
                self.invoke(Cmd::Tab(worlds::Tab::Views));
                return;
            }
            KeyG => Action::Book(Cmd::Drift),
            F5 => Action::Book(Cmd::Save),
            Home => Action::Book(Cmd::Home),
            Escape if self.menu != Menu::None => {
                self.menu = Menu::None;
                return;
            }
            Escape if !self.hud => Action::Show,
            Escape if w.fullscreen().is_some() => Action::Full,
            Escape => {
                self.drag = false;
                self.climb = 0;
                return;
            }
            KeyR => Action::Rain,
            KeyT => Action::Light,
            KeyF | F11 => Action::Full,
            KeyM => Action::Panel(Menu::Places),
            KeyH => Action::Show,
            F1 => Action::Panel(Menu::Help),
            KeyP => Action::Pause,
            PageDown if self.book.current.spec.generator >= 5 => {
                Action::Habitat(self.last_habitat.map_or(0, |k| (k + 1) % 7))
            }
            PageUp if self.book.current.spec.generator >= 5 => {
                Action::Habitat(self.last_habitat.map_or(6, |k| (k + 6) % 7))
            }
            Backspace => Action::Snapshot,
            KeyV => Action::Record,
            KeyB => Action::Replay,
            Digit1 => Action::Go(0),
            Digit2 => Action::Go(1),
            Digit3 => Action::Go(2),
            Digit4 => Action::Go(3),
            Digit5 => Action::Go(4),
            Digit6 => Action::Go(5),
            Digit7 => Action::Go(6),
            Digit8 => Action::Go(7),
            Space | KeyC | ControlLeft => {
                self.climb = 0;
                self.paused = false;
                return;
            }
            KeyW | KeyS | KeyA | KeyD => {
                self.paused = false;
                self.menu = Menu::None;
                return;
            }
            _ => return,
        };
        self.action(a, w);
    }
    fn look(&mut self, m: Vec2) {
        self.cam.yaw += m.x;
        self.cam.pitch = (self.cam.pitch - m.y).clamp(-1.554, 1.554);
    }
    fn tick(&mut self, dt: f32, blocks: &[(Vec3, f32)]) {
        self.clock += dt;
        if self.book.busy() || self.menu == Menu::World {
            return;
        }
        use K::*;
        let key = |k| self.keys.contains(&k) as u8 as f32;
        let analog = self.pad.motion;
        let turn = analog.look * vec2(1.42, 1.08) * self.cam.fov / 64.
            + vec2(
                key(ArrowRight) - key(ArrowLeft),
                key(ArrowDown) - key(ArrowUp),
            );
        let mut z = (analog.lift + key(Space) - key(KeyC).max(key(ControlLeft))).clamp(-1., 1.);
        let axis = analog.swim + vec2(key(KeyD) - key(KeyA), key(KeyW) - key(KeyS));
        let speed = if analog.fast || key(ShiftLeft) + key(ShiftRight) > 0. {
            10.
        } else {
            3.7
        };
        self.look(turn * dt * 1.45);
        if self.paused {
            return;
        }
        if let Some((frames, frame)) = self.replay.as_mut() {
            let i = *frame as usize;
            if i < frames.len() {
                let a = frames[i];
                let b = frames[(i + 1).min(frames.len() - 1)];
                self.cam = a;
                if a.eye.distance(b.eye) < 1. && (b.t - a.t).abs() < 0.1 {
                    let v = *frame - i as f32;
                    self.cam.eye = a.eye.lerp(b.eye, v);
                    let dy = b.yaw - a.yaw;
                    self.cam.yaw += v * dy.sin().atan2(dy.cos());
                    self.cam.pitch += v * (b.pitch - a.pitch);
                    self.cam.t += v * (b.t - a.t);
                    self.cam.fov += v * (b.fov - a.fov);
                }
                *frame += 30. * dt;
                return;
            }
            self.stop_replay();
        }
        let c = &mut self.cam;
        self.weather_clock += dt;
        c.t += dt;
        if c.sky.active() {
            let load = if self.book.diagnostics || self.book.demo {
                0.
            } else {
                self.activity.sample(self.clock)
            };
            weather::advance(c, self.book.current.spec, dt, load, false);
            self.weather_clock = c.sky.age;
        } else {
            let phase = self.weather_clock * self.book.current.spec.weather_speed();
            let (amount, front) = match self.rain {
                1 => (1., c.eye.x + 0.18 * c.eye.z + 14. * (phase * 0.14).sin()),
                2 => (0., c.band),
                _ => {
                    let f = (phase % 104. - 10.) / 72.;
                    let intensity = ((f.min(1. - f)) * 4.).clamp(0., 1.);
                    (intensity, -157. + f.clamp(0., 1.) * 327.)
                }
            };
            let ease = 1. - (-dt * 1.5).exp();
            c.rain += (amount - c.rain) * ease;
            c.band += (front - c.band) * ease;
        }
        if self.climb != 0 {
            z = self.climb as f32;
        }
        if z < 0. && c.float {
            c.float = false;
            self.vel.y = -2.1;
        }
        let right = vec3(c.yaw.cos(), 0., c.yaw.sin());
        let flat = vec3(c.yaw.sin(), 0., -c.yaw.cos());
        let forward = if c.float || z != 0. { flat } else { c.dir() };
        let steer = if self.book.current.drift && z == 0. && axis.length_squared() < 0.001 {
            right * 0.033 + flat * 0.009
        } else {
            right * axis.x + forward * axis.y + Vec3::Y * z
        };
        self.vel = self
            .vel
            .lerp(steer.clamp_length_max(1.) * speed, 1. - (-9. * dt).exp());
        if c.float {
            self.vel.y = 0.;
        }
        if self.vel.length_squared() < 0.00001 {
            self.vel = Vec3::ZERO;
        }
        let old = c.eye;
        // Ease only the outward component. Swimming back toward land
        // and swimming parallel to the boundary retain their full speed.
        let mut step = self.vel * dt;
        if self.book.current.spec.generator >= 3 {
            for axis in [0, 2] {
                let pos = c.eye[axis];
                if step[axis] * pos > 0. {
                    step[axis] *= ((world::bound() - pos.abs()) / 13.).clamp(0., 1.);
                }
            }
        }
        c.steer(step, blocks, z > 0.);
        if c.float && self.climb > 0
            || self.climb < 0 && c.eye.y < -2.2
            || (c.eye.y - old.y).abs() < dt * 0.01 && self.vel.y.abs() > 1.
        {
            self.climb = 0;
        }
        self.track.sample(*c);
        self.remember();
    }
    pub(super) fn draw(&mut self, p: &mut Painter, w: f32, h: f32) {
        self.hits.clear();
        p.begin();
        if !self.hud {
            return;
        }
        let s = (w / 1180.).clamp(0.78, 1.55).min(h / 588.).min(w / 890.);
        let (w, h) = (w / s, h / s);
        let mut ui = Controls {
            p,
            hits: &mut self.hits,
            s,
            mouse: self.cursor,
        };
        let depth = (self.cam.sea() - self.cam.eye.y).max(0.);
        let state = if self.paused {
            "Paused".to_owned()
        } else if self.cam.float {
            "Surface".to_owned()
        } else {
            format!("{depth:.1} m")
        };
        ui.panel(21., 20., 412., 46.);
        ui.button(
            26.,
            25.,
            137.,
            36.,
            "Worlds     O",
            Action::Panel(Menu::World),
            self.menu == Menu::World,
        );
        ui.label(179., 34., 15., true, 0x9ef4de, &state);
        ui.button(
            254.,
            25.,
            79.,
            36.,
            if self.book.transient { "Keep" } else { "Save" },
            Action::Book(Cmd::Save),
            false,
        );
        ui.button(
            337.,
            25.,
            91.,
            36.,
            "Views    J",
            Action::Book(Cmd::Tab(worlds::Tab::Views)),
            false,
        );
        let right = w - 21.;
        if w >= 1000. {
            ui.button(
                w * 0.5 - 57.,
                25.,
                115.,
                36.,
                "Screenshot",
                Action::Snapshot,
                false,
            );
        }
        ui.panel(right - 402., 20., 402., 46.);
        let time = self.cam.sky.time();
        ui.button(
            right - 397.,
            25.,
            143.,
            36.,
            if self.cam.sky.active() {
                "Weather    R"
            } else {
                SKY[self.rain]
            },
            Action::Rain,
            self.menu == Menu::Climate,
        );
        ui.button(
            right - 250.,
            25.,
            103.,
            36.,
            if self.cam.sky.active() {
                &time
            } else {
                HOUR[self.light]
            },
            Action::Light,
            false,
        );
        ui.button(
            right - 143.,
            25.,
            83.,
            36.,
            if self.paused { "Resume" } else { "Pause" },
            Action::Pause,
            false,
        );
        ui.button(right - 56., 25., 51., 36., "F11", Action::Full, false);
        if self.track.recording() {
            ui.panel(21., h - 115., 167., 35.);
            ui.label(35., h - 106., 14., true, 0xff967b, "Recording swim path");
        }
        if self.replay.is_some() {
            ui.panel(21., h - 115., 198., 35.);
            ui.label(
                35.,
                h - 106.,
                14.,
                true,
                0xaefcea,
                "Replaying     B to swim",
            );
        }
        let y = h - 70.;
        let span = if w > 1000. { 937. } else { 814. };
        let x = (w - span) * 0.5;
        ui.panel(x, y, span, 50.);
        ui.label(
            x + 17.,
            y + 16.,
            14.,
            true,
            0xe4f9fc,
            if w > 1000. {
                "WASD   Swim      Drag   Look      Shift   Fast      Space   Rise      C   Dive"
            } else {
                "WASD   Swim     Drag   Look     Space   Rise     C   Dive"
            },
        );
        let a = x + span;
        ui.button(
            a - 399.,
            y + 6.,
            102.,
            38.,
            if self.climb != 0 {
                "Stop"
            } else if self.cam.float {
                "Dive"
            } else {
                "Surface"
            },
            Action::Rise,
            true,
        );
        ui.button(
            a - 292.,
            y + 6.,
            95.,
            38.,
            "Places",
            Action::Panel(Menu::Places),
            self.menu == Menu::Places,
        );
        ui.button(
            a - 192.,
            y + 6.,
            105.,
            38.,
            "Controls",
            Action::Panel(Menu::Help),
            self.menu == Menu::Help,
        );
        ui.button(a - 82., y + 6., 76., 38., "Hide  H", Action::Show, false);
        self.pad.menu_first = if self.menu == Menu::World {
            0
        } else {
            ui.hits.len()
        };
        match self.menu {
            Menu::None => {
                if self.book.current.spec.generator >= 5 {
                    let z = if self.book.transient && w < 1110. {
                        174.
                    } else {
                        74.
                    };
                    ui.panel(right - 591., z, 591., 43.);
                    ui.button(
                        right - 586.,
                        z + 5.,
                        186.,
                        33.,
                        "Dives + Wildlife   F12",
                        Action::Panel(Menu::Expedition),
                        false,
                    );
                    ui.button(
                        right - 397.,
                        z + 5.,
                        134.,
                        33.,
                        "Graphics    Y",
                        Action::Panel(Menu::Graphics),
                        false,
                    );
                    ui.button(
                        right - 259.,
                        z + 5.,
                        143.,
                        33.,
                        "Landmarks    L",
                        Action::Panel(Menu::Finds),
                        false,
                    );
                    ui.button(
                        right - 112.,
                        z + 5.,
                        107.,
                        33.,
                        "Water    U",
                        Action::Panel(Menu::Water),
                        false,
                    );
                }
            }
            Menu::Climate => climate::draw(&mut ui, w, h, self.cam),
            Menu::Graphics => climate::graphics(&mut ui, w, h),
            Menu::Habitats => tides::habitats(&mut ui, w, h),
            Menu::Expedition => tides::expedition(&mut ui, w, h, self.book.course, self.show_notes),
            Menu::Finds => tides::finds(&mut ui, w, h, self.cam, self.book.course),
            Menu::Water => tides::options(&mut ui, w, h),
            Menu::World => {}
            Menu::Places => {
                ui.panel(a - 292., y - 358., 264., 349.);
                ui.label(a - 272., y - 342., 15., true, 0x9cf5de, "Jump to a view");
                for (k, name) in PLACES.iter().enumerate() {
                    ui.button(
                        a - 283.,
                        y - 309. + k as f32 * 36.6,
                        246.,
                        33.,
                        &format!("{}    {name}", k + 1),
                        Action::Go(k),
                        false,
                    );
                }
            }
            Menu::Help => {
                let top = y - 432.;
                ui.panel(a - 455., top, 455., 422.);
                ui.label(a - 431., top + 17., 19., true, 0xaffae6, "Swimming");
                if w > 931. {
                    let panel = a - 879.;
                    ui.panel(panel, top, 414., 422.);
                    ui.label(
                        panel + 20.,
                        top + 17.,
                        19.,
                        true,
                        0xaffae6,
                        "Xbox controller",
                    );
                    for (i, (k, help)) in [
                        ("Left stick", "Swim"),
                        ("Right stick", "Look around"),
                        ("RT  /  LT", "Rise or dive"),
                        ("Hold A or LS", "Swim faster"),
                        ("X  /  Y", "Dives and wildlife or landmarks"),
                        ("D-pad, A, B", "Select, confirm or go back"),
                        ("B in water", "Toggle drift"),
                        ("Up  /  Down", "Home or saved worlds"),
                        ("Left  /  Right", "Sharks or dolphins"),
                        ("LB  /  RB", "Next Moonveil view or garden"),
                        ("RS click", "Coral close-up"),
                        ("Menu  /  View", "Pause or hide controls"),
                        ("F12", "Dives and wildlife"),
                        ("-  /  =", "Moonveil view or next garden"),
                        ("`  /  '", "Moonveil guide or resident fish"),
                        ("9  /  0", "Sharks or dolphins"),
                    ]
                    .iter()
                    .enumerate()
                    {
                        let yy = top + 54. + i as f32 * 21.4;
                        ui.label(panel + 20., yy, 14., true, 0x94f1d9, k);
                        ui.label(panel + 144., yy, 14., false, 0xe5f8ff, help);
                    }
                }
                for (i, (k, help)) in [
                    ("O  /  N  /  F5", "Saved worlds, new world or save now"),
                    ("J  /  G", "Named views or toggle drift"),
                    ("Q  /  E", "Lagoon views or visit the next bay"),
                    ("F2  /  F3  /  F4", "Pacific views, next bank or swim guide"),
                    ("F6  /  F7", "Explore ruins or visit the next district"),
                    ("F8  /  F9", "Nearby lanternfish or giants"),
                    ("L  /  K", "Landmarks or find a crab or lobster"),
                    ("W A S D", "Move in the direction you look"),
                    ("Drag or arrows", "Look around"),
                    ("Mouse wheel", "Zoom in or out"),
                    ("Space  /  C", "Rise to float or dive below the waves"),
                    ("Shift", "Swim faster"),
                    ("Home  /  1–8", "Return home or jump to a view"),
                    ("R  /  Y", "Weather and time / Graphics"),
                    ("F11  /  P", "Full screen or pause"),
                    ("H  /  F1", "Hide the dock or show controls"),
                    ("V  /  B", "Record or replay in this world"),
                    ("Backspace", "Save a screenshot to Pictures / Moonveil"),
                    ("Page Up / Down", "Previous or next habitat"),
                ]
                .iter()
                .enumerate()
                {
                    ui.label(
                        a - 431.,
                        top + 46. + 18.0 * i as f32,
                        14.,
                        true,
                        0x95e5dd,
                        k,
                    );
                    ui.label(
                        a - 298.,
                        top + 46. + 18.0 * i as f32,
                        14.,
                        false,
                        0xecf6fb,
                        help,
                    );
                }
                ui.button(
                    a - 438.,
                    top + 359.,
                    210.,
                    43.,
                    if self.track.recording() {
                        "Stop and save"
                    } else {
                        "Record swim path"
                    },
                    Action::Record,
                    false,
                );
                ui.button(
                    a - 220.,
                    top + 359.,
                    204.,
                    43.,
                    if self.replay.is_some() {
                        "Stop replay"
                    } else {
                        "Replay last swim"
                    },
                    Action::Replay,
                    false,
                );
            }
        }
        if self.menu == Menu::None && !self.book.busy() {
            self.book.navigation_bar(&mut ui, w, h, self.cam);
            if self.show_notes && self.book.current.spec.generator >= 5 {
                let y = if self.book.transient && w < 1110. {
                    225.
                } else {
                    125.
                };
                let lines = shoal::memory::field(self.cam, &mut self.focus_key);
                ui.panel(21., y, 407., 99.);
                ui.label(35., y + 9., 15., true, 0x9ef4de, &lines[0]);
                ui.label(35., y + 35., 15., true, 0xecfffb, &lines[1]);
                ui.label(35., y + 57., 14., false, 0xc1dce4, &lines[2]);
                ui.label(
                    35.,
                    y + 78.,
                    12.,
                    false,
                    0x9bc6cf,
                    "Insert    Hide field notes",
                );
            }
        }
        if self.menu == Menu::World || self.book.busy() {
            ui.hits.clear();
            ui.p.begin();
        }
        if !matches!(
            self.menu,
            Menu::Water
                | Menu::Habitats
                | Menu::Finds
                | Menu::Expedition
                | Menu::Climate
                | Menu::Graphics
        ) {
            self.book
                .dock(&mut ui, w, h, self.cam, self.menu == Menu::World);
        }
        if self.pad.selected && self.menu != Menu::None {
            if let Some(h) = ui.hits.iter().rev().find(|v| v.has(self.cursor)) {
                let q = 2. * s;
                for y in [h.y - q, h.y + h.h] {
                    ui.p.rect(h.x, y, h.w, q, q * 0.5, rgba(0xffcb75, 1.));
                }
                for x in [h.x - q, h.x + h.w] {
                    ui.p.rect(x, h.y, q, h.h, q * 0.5, rgba(0xffcb75, 1.));
                }
            }
        }
        if self.clock < self.expiry
            && !self.book.busy()
            && !matches!(
                self.menu,
                Menu::Finds | Menu::Habitats | Menu::Expedition | Menu::Climate | Menu::Graphics
            )
        {
            let tw = ui.p.measure(15. * s, true, &self.notice) / s + 44.;
            ui.panel(
                w * 0.5 - tw * 0.5,
                if self.menu == Menu::World { 8. } else { 140. },
                tw,
                40.,
            );
            ui.label(
                w * 0.5 - tw * 0.5 + 22.,
                if self.menu == Menu::World { 18. } else { 150. },
                15.,
                true,
                0xffffff,
                &self.notice,
            );
        }
    }
}
struct Controls<'a> {
    p: &'a mut Painter,
    hits: &'a mut Vec<Hit>,
    s: f32,
    mouse: Vec2,
}
impl Controls<'_> {
    fn panel(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let s = self.s;
        self.p
            .rect(s * x, s * y, w * s, h * s, 14. * s, rgba(0x061924, 0.88));
    }
    fn label(&mut self, x: f32, y: f32, size: f32, bold: bool, col: u32, txt: &str) {
        self.p.text(
            x * self.s,
            y * self.s,
            size * self.s,
            bold,
            rgba(col, 1.),
            txt,
        );
    }
    fn button(&mut self, x: f32, y: f32, w: f32, h: f32, txt: &str, a: Action, on: bool) {
        let s = self.s;
        let hit = Hit {
            x: s * x,
            y: s * y,
            w: s * w,
            h: s * h,
            a,
        };
        let hover = hit.has(self.mouse);
        let bg = if on {
            if hover {
                0xccfff5
            } else {
                0x94f1d9
            }
        } else if hover {
            0x3d6972
        } else {
            0x183541
        };
        self.p.rect(
            hit.x,
            hit.y,
            hit.w,
            hit.h,
            s * 9.,
            rgba(bg, if on { 1. } else { 0.94 }),
        );
        let tw = self.p.measure(14. * s, true, txt) / s;
        self.label(
            x + (w - tw) * 0.5,
            y + (h - 17.) * 0.5,
            14.,
            true,
            if on { 0x052a33 } else { 0xeaf8f7 },
            txt,
        );
        self.hits.push(hit);
    }
}
struct WindowState {
    w: Arc<Window>,
    surface: wgpu::Surface<'static>,
    cfg: wgpu::SurfaceConfiguration,
    view: wgpu::TextureFormat,
    render: Render,
    ctrl: Pilot,
    prev: Instant,
    last_present: Instant,
    occluded: bool,
    covered: bool,
    probe: Instant,
    focused: bool,
    sound: surf_audio::Surf,
    audio_error: bool,
    smoke: bool,
}
impl WindowState {
    fn create(el: &ActiveEventLoop, smoke: bool) -> Result<Self, String> {
        let t = Instant::now();
        let splash = loading::Splash::start(false, smoke);
        let attrs = Window::default_attributes()
            .with_title("Moonveil   /   Shoals 17")
            .with_visible(false)
            .with_active(!smoke)
            .with_inner_size(LogicalSize::new(1440., 810.))
            .with_min_inner_size(LogicalSize::new(760., 460.))
            .with_window_icon(Icon::from_rgba(crate::sys::icon_rgba(64), 64, 64).ok());
        let w = Arc::new(el.create_window(attrs).map_err(|e| e.to_string())?);
        if let Some(m) = w.current_monitor() {
            let r = m.size();
            let initial = w.inner_size();
            let k = (r.width as f32 * 0.87 / initial.width as f32)
                .min(r.height as f32 * 0.83 / initial.height as f32)
                .min(1.);
            if k < 1. {
                let _ = w.request_inner_size(winit::dpi::PhysicalSize::new(
                    (initial.width as f32 * k) as u32,
                    (initial.height as f32 * k) as u32,
                ));
            }
            let origin = m.position();
            let sz = w.outer_size();
            w.set_outer_position(winit::dpi::PhysicalPosition::new(
                origin.x + r.width.saturating_sub(sz.width) as i32 / 2,
                origin.y + r.height.saturating_sub(sz.height) as i32 / 2,
            ));
        }
        let size = w.inner_size();
        let instance = gfx::new_instance();
        let surface = instance
            .create_surface(w.clone())
            .map_err(|e| e.to_string())?;
        let gpu = Gpu::new(&instance, Some(&surface), false)?;
        let mut cfg = surface
            .get_default_config(&gpu.adapter, size.width, size.height)
            .ok_or("No display configuration")?;
        let view = cfg.format.add_srgb_suffix();
        if view != cfg.format {
            cfg.view_formats.push(view);
        }
        if surface
            .get_capabilities(&gpu.adapter)
            .usages
            .contains(wgpu::TextureUsages::COPY_SRC)
        {
            cfg.usage |= wgpu::TextureUsages::COPY_SRC;
        }
        cfg.present_mode = wgpu::PresentMode::AutoVsync;
        surface.configure(&gpu.device, &cfg);
        complete(Step::Display);
        let mut pilot = Pilot::new();
        pilot.setup(smoke)?;
        let mut render = Render::new(gpu, cfg.width, cfg.height, view, pilot.book.current.cam)?;
        // Only the first visit through the playtest shortcut starts here.
        // Reopening worlds must preserve both the last view and the saved home.
        let first_pacific = pilot.book.current.updated == 0
            && pilot.book.current.spec.generator >= 5
            && std::env::args().any(|a| a == "--first-pacific");
        let first_ruins = pilot.book.current.updated == 0
            && pilot.book.current.spec.generator >= 5
            && std::env::args().any(|a| a == "--first-ruins");
        let first_moon = pilot.book.current.updated == 0
            && pilot.book.current.spec.generator >= 5
            && (std::env::args().len() == 1 || std::env::args().any(|s| s == "--first-moonveil"));
        let first_abyss = pilot.book.current.updated == 0
            && pilot.book.current.spec.generator >= 5
            && std::env::args().any(|s| s == "--first-abyss");
        let first_ember = pilot.book.current.updated == 0
            && pilot.book.current.spec.generator >= 5
            && std::env::args().any(|s| s == "--first-ember");
        if first_moon {
            if let Some((approach, index, _)) =
                nacre::visit(pilot.book.current.cam, 0, false, Some(0))
            {
                render.ensure(approach)?;
                if let Some((v, _, _)) = nacre::visit(approach, 0, false, Some(index)) {
                    pilot.book.current.cam = v;
                    pilot.book.current.home = v;
                    eprintln!(
                        "Moonveil arrival {:?} {:?} {}",
                        v.eye,
                        v.eye + v.dir() * 10.,
                        v.fov
                    );
                }
            }
        } else if first_abyss {
            if let Some((approach, index, _)) =
                midnight::visit(pilot.book.current.cam, 0, false, Some(0))
            {
                render.ensure(approach)?;
                if let Some((v, _, _)) = midnight::visit(approach, 0, false, Some(index)) {
                    pilot.book.current.cam = v;
                    pilot.book.current.home = v;
                    eprintln!(
                        "Abyss arrival {:?} {:?} {}",
                        v.eye,
                        v.eye + v.dir() * 10.,
                        v.fov
                    );
                }
            }
        } else if first_ember {
            if let Some((approach, index, _)) =
                caldera::visit(pilot.book.current.cam, 0, false, Some(0))
            {
                render.ensure(approach)?;
                if let Some((v, _, _)) = caldera::visit(approach, 0, false, Some(index)) {
                    pilot.book.current.cam = v;
                    pilot.book.current.home = v;
                    eprintln!(
                        "Ember arrival {:?} {:?} {}",
                        v.eye,
                        v.eye + v.dir() * 10.,
                        v.fov
                    );
                }
            }
        } else if first_ruins {
            if let Some((approach, index, _)) =
                streets::visit(pilot.book.current.cam, 0, false, Some(0))
            {
                render.ensure(approach)?;
                let (view, _, _) = streets::visit(approach, 0, false, Some(index))
                    .ok_or("Ruins approach unavailable")?;
                pilot.book.current.cam = view;
                pilot.book.current.home = view;
                eprintln!(
                    "Ruins arrival {:?} {:?} {}",
                    view.eye,
                    view.eye + view.dir() * 10.,
                    view.fov
                );
            }
        } else if first_pacific {
            if let Some(start) = passage::visit(pilot.book.current.cam, passage::Visit::First) {
                render.ensure(start.view)?;
                // Streaming adds the exact crown silhouettes and collision shapes.
                let view = passage::visit(start.view, passage::Visit::Stop(0))
                    .map_or(start.view, |v| v.view);
                pilot.book.current.cam = view;
                pilot.book.current.home = view;
                eprintln!(
                    "Mid-Pacific arrival {:?} {:?} {} bank {} of {}",
                    view.eye,
                    view.eye + view.dir() * 10.,
                    view.fov,
                    start.index + 1,
                    start.total
                );
            } else if let Some(view) = atlas::points().map(|a| a[4]) {
                render.ensure(view)?;
                pilot.book.current.cam = view;
                pilot.book.current.home = view;
            }
        } else if pilot.book.current.updated == 0
            && pilot.book.current.spec.generator >= 5
            && std::env::args().any(|arg| arg == "--first-lagoon" || arg == "--first-kelp")
        {
            let index = if std::env::args().any(|arg| arg == "--first-lagoon") {
                1
            } else {
                2
            };
            if let Some(view) = atlas::points().map(|a| a[index]) {
                let view = if index == 1 {
                    coast::next(view, true).map_or(view, |v| v.0)
                } else {
                    view
                };
                render.ensure(view)?;
                pilot.book.current.cam = view;
                pilot.book.current.home = view;
                eprintln!("{} arrival {:?}", atlas::NAMES[index], view.eye);
            }
        }
        pilot.restore(&render.blocks)?;
        if first_moon {
            pilot.moon_stop = 1;
            pilot.tell("F12   Dives and wildlife      -   Change view      =   Next garden      `   Swim guide".into());
            pilot.expiry = pilot.clock + 12.;
        } else if first_abyss {
            pilot.abyss_stop = 1;
            pilot.tell("F12   Dives and wildlife      ,   Change view      .   Next basin      /   Swim guide".into());
            pilot.expiry = pilot.clock + 12.;
        } else if first_ember {
            pilot.ember_stop = 1;
            pilot.tell("F12   Ember and wildlife      [   Change view      ]   Next field      L   Landmarks".into());
            pilot.expiry = pilot.clock + 12.;
        } else if first_ruins {
            pilot.ruin_stop = 1;
            pilot.tell(
                "F10   Swim guide      F6   Ruins views      F7   Next district      L   Landmarks"
                    .into(),
            );
            pilot.expiry = pilot.clock + 12.;
        } else if first_pacific {
            pilot.pacific_stop = 1;
            pilot.tell(
                "F2   Pacific views      F3   Next bank      F4   Swim guide      L   Landmarks"
                    .into(),
            );
            pilot.expiry = pilot.clock + 12.;
        }
        if pilot.book.current.updated == 0
            && pilot.book.current.spec.generator >= 5
            && std::env::args().any(|arg| arg == "--first-lagoon")
        {
            pilot.tell("Q   Lagoon views      E   Next bay      L   Landmarks".into());
            pilot.expiry = pilot.clock + 10.;
        }
        if let Some(file) = std::env::args_os().find(|s| {
            std::path::Path::new(s)
                .extension()
                .is_some_and(|ext| ext == "mvisland")
        }) {
            pilot.replay = Some((track::load(std::path::Path::new(&file))?, 0.));
        }
        if !smoke {
            surface::restore();
        }
        let mut s = Self {
            smoke,
            sound: Default::default(),
            audio_error: false,
            w,
            surface,
            cfg,
            view,
            render,
            ctrl: pilot,
            prev: Instant::now(),
            last_present: Instant::now(),
            occluded: false,
            covered: false,
            probe: Instant::now(),
            focused: true,
        };
        if !loading::cancelled() {
            s.frame()?;
            s.render.gpu.device.poll(wgpu::Maintain::Wait);
            s.render.check()?;
            eprintln!(
                "Island presented in {:.3}s on {:?}",
                t.elapsed().as_secs_f32(),
                s.render.gpu.adapter.get_info()
            );
            splash.ready();
            drop(splash);
            if !smoke {
                s.w.set_visible(true);
                s.w.focus_window();
            }
            s.prev = Instant::now();
        }
        Ok(s)
    }
    fn frame(&mut self) -> Result<(), String> {
        if self.covered || self.occluded {
            return Ok(());
        }
        let now = Instant::now();
        // Midpoints use their own presentation deadline. Keep the simulation
        // timestamp until the next real frame, or a 2x cadence halves time.
        self.last_present = now;
        if self.ctrl.paused || self.ctrl.book.busy() {
            self.render.history_reset();
        } else if self.render.has_pending() {
            let f = match self.surface.get_current_texture() {
                Ok(f) => f,
                Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                    self.surface.configure(&self.render.gpu.device, &self.cfg);
                    self.render.history_reset();
                    return Ok(());
                }
                Err(wgpu::SurfaceError::Timeout) => return Ok(()),
                Err(e) => return Err(e.to_string()),
            };
            let view = f.texture.create_view(&wgpu::TextureViewDescriptor {
                format: Some(self.view),
                ..Default::default()
            });
            let cmd = self.render.present_pending(&view, self.ctrl.hud);
            self.render.gpu.queue.submit(Some(cmd.finish()));
            self.w.pre_present_notify();
            f.present();
            return self.render.check();
        }
        let dt = (now - self.prev).as_secs_f32().clamp(0., 0.1);
        self.prev = now;
        self.ctrl.work(&mut self.render)?;
        let f = match self.surface.get_current_texture() {
            Ok(x) => x,
            Err(wgpu::SurfaceError::Outdated | wgpu::SurfaceError::Lost) => {
                self.surface.configure(&self.render.gpu.device, &self.cfg);
                return Ok(());
            }
            Err(wgpu::SurfaceError::Timeout) => return Ok(()),
            Err(e) => return Err(e.to_string()),
        };
        if let Some((k, 0)) = self.ctrl.scout {
            let here = self.ctrl.cam;
            let dest = if k < 8 {
                self.render.school.seek(here, k)
            } else {
                tidepool::exact(here, k - 8).or_else(|| tidepool::approach(here, k - 8))
            };
            if let Some(v) = dest {
                self.ctrl.travel(v);
                self.ctrl.scout = Some((k, 1));
            } else {
                self.ctrl.scout = None;
                self.ctrl
                    .tell("No clear approach. Try the wildlife panel in another reef.".into());
            }
        }
        if std::mem::take(&mut self.ctrl.look_shoal) {
            if let Some((view, n, key)) = self
                .render
                .school
                .shoal_view(self.ctrl.cam, self.ctrl.previous_shoal)
            {
                self.ctrl.travel(view);
                self.ctrl.previous_shoal = Some(key);
                self.ctrl.tell(format!(
                    "{n} baitfish    ·    Watch the turns ripple through the school"
                ));
            } else {
                self.ctrl
                    .tell("No large school in clear water nearby. Try another reef.".into());
            }
        }
        if std::mem::take(&mut self.ctrl.neighborhood) {
            if let Some(view) = self.render.school.neighborhood(self.ctrl.cam) {
                self.ctrl.travel(view);
                self.ctrl
                    .tell("Reef residents    ·    Watch the gaps between the branches".into());
            } else {
                self.ctrl
                    .tell("No residents nearby. Try another reef.".into());
            }
        }
        if let Some(dolphin) = self.ctrl.pursuit.take() {
            if let Some(view) = self.render.school.pursuit(self.ctrl.cam, dolphin) {
                self.ctrl.travel(view);
                self.ctrl.tell(
                    if dolphin {
                        "Dolphins    ·    Watch the edge of the school"
                    } else {
                        "Shark    ·    Watch the smaller fish turn"
                    }
                    .into(),
                );
            } else {
                self.ctrl
                    .tell("None nearby. Try a different reef or deeper water.".into());
            }
        }
        if let Some(giant) = self.ctrl.watching.take() {
            if let Some(camera) = self.render.school.watch(self.ctrl.cam, giant) {
                self.ctrl.travel(camera);
                self.ctrl.refocus = Some(giant);
                self.ctrl.tell(
                    if giant {
                        "Deep water visitor"
                    } else {
                        "Lanternfish"
                    }
                    .into(),
                );
            } else {
                self.ctrl.tell(
                    if giant {
                        "No whales or megalodons nearby. Try deeper water."
                    } else {
                        "No nearby lanternfish. Try a courtyard at dusk."
                    }
                    .into(),
                );
            }
        }
        let ready = self.ctrl.book.busy() || self.render.advance(self.ctrl.cam, self.ctrl.vel)?;
        if ready {
            if self.render.waiting && !self.ctrl.book.busy() {
                world::recover(&mut self.ctrl.cam, &self.render.blocks);
                self.render.waiting = false;
                self.ctrl.tell("Ready to swim".into());
            }
            // For long jumps the initial position is a seeded estimate. Wait for
            // the site's actual swimmers, including any obstacle corrections.
            if !self.ctrl.book.busy() {
                if let Some((k, pass)) = self.ctrl.scout.take() {
                    let name = if k < 8 {
                        shoal::VISITORS[k]
                    } else {
                        tidepool::NAMES[k - 8]
                    };
                    let here = self.ctrl.cam;
                    let actual = if k < 8 {
                        self.render.species_view(here, k)
                    } else {
                        tidepool::exact(here, k - 8)
                    };
                    if let Some(v) = actual {
                        self.ctrl.travel(v);
                        self.ctrl.tell(format!("{name}    ·    F12   Wildlife"));
                    } else if pass < 4 {
                        let move_to = if k < 8 {
                            self.render.school.seek(here, k)
                        } else {
                            tidepool::approach(here, k - 8)
                        };
                        if let Some(v) = move_to {
                            self.ctrl.travel(v);
                            self.ctrl.scout = Some((k, pass + 1));
                            self.ctrl
                                .tell(format!("Looking for {}", name.to_lowercase()));
                        } else {
                            self.ctrl
                                .tell(format!("{name} is out of view. Try another reef."));
                        }
                    } else {
                        self.ctrl
                            .tell(format!("No clear view of {} here.", name.to_lowercase()));
                    }
                }
                if let Some(giant) = self.ctrl.refocus.take() {
                    if let Some(camera) = self.render.refocus(self.ctrl.cam, giant) {
                        self.ctrl.travel(camera);
                        self.ctrl.tell(
                            if giant {
                                "Deep water visitor"
                            } else {
                                "Lanternfish"
                            }
                            .into(),
                        );
                    } else {
                        self.ctrl
                            .tell("No clear view here. Try another school.".into());
                    }
                }
            }
            self.ctrl.tick(dt, &self.render.blocks);
        } else if !self.render.waiting {
            self.ctrl.tell("Loading the next stretch of reef…".into());
            self.render.waiting = true;
        }
        let shown = if ready {
            self.ctrl.cam
        } else {
            self.render.previous
        };
        if !self.smoke {
            let play = surface::enabled()
                && self.focused
                && !self.occluded
                && !self.ctrl.paused
                && !self.ctrl.book.busy()
                && self.ctrl.book.current.spec.generator >= 5;
            let available = !self.audio_error;
            self.sound.update(
                play,
                surface::immersion(shown),
                if shown.sky.active() {
                    shown.sky.local_rain
                } else {
                    shown.rain
                },
                (shown.sea() - shown.eye.y).max(0.),
                shown.sky.thunder,
            );
            self.audio_error = self.sound.unavailable();
            if play && available && self.audio_error {
                self.ctrl.tell("Could not open the audio device".into());
            }
        }
        let view = f.texture.create_view(&wgpu::TextureViewDescriptor {
            format: Some(self.view),
            ..Default::default()
        });
        self.ctrl.draw(
            &mut self.render.painter,
            self.cfg.width as f32,
            self.cfg.height as f32,
        );
        if self.ctrl.snapshot && ready {
            self.ctrl.snapshot = false;
            // Use the real resolved image, before drawing the menu. Some
            // Windows surfaces disallow reading their backbuffer directly.
            let fallback = (!self.cfg.usage.contains(wgpu::TextureUsages::COPY_SRC)).then(|| {
                self.render
                    .gpu
                    .device
                    .create_texture(&wgpu::TextureDescriptor {
                        label: Some("Moonveil photograph"),
                        size: f.texture.size(),
                        mip_level_count: 1,
                        sample_count: 1,
                        dimension: wgpu::TextureDimension::D2,
                        format: self.view,
                        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                            | wgpu::TextureUsages::COPY_SRC,
                        view_formats: &[],
                    })
            });
            let target = fallback.as_ref().unwrap_or(&f.texture);
            let lens = target.create_view(&wgpu::TextureViewDescriptor {
                format: Some(self.view),
                ..Default::default()
            });
            let cmd = self.render.draw(shown, &lens, false);
            let rgb = review::readback(&self.render.gpu, cmd, target);
            let result = screenshot::save(shown, target.width(), target.height(), &rgb);
            self.ctrl.tell(match result {
                Ok(p) => format!("Saved   {p}"),
                Err(e) => format!("Screenshot failed   {e}"),
            });
            if fallback.is_some() {
                self.w.request_redraw();
                return self.render.check();
            }
        } else {
            let cmd = self.render.draw(shown, &view, self.ctrl.hud);
            self.render.gpu.queue.submit(Some(cmd.finish()));
        }
        self.w.pre_present_notify();
        f.present();
        self.render.check()
    }
    fn release(&mut self) {
        self.render.history_reset();
        self.sound.stop();
        self.ctrl.keys.clear();
        self.ctrl.pad.release();
        self.ctrl.drag = false;
        self.ctrl.vel = Vec3::ZERO;
        self.ctrl.climb = 0;
    }
    fn coverage(&mut self, covered: bool) {
        if self.covered != covered {
            self.covered = covered;
            self.release();
            self.prev = Instant::now();
            self.last_present = self.prev;
            if !covered {
                self.w.request_redraw();
            }
        }
    }
    fn event(&mut self, el: &ActiveEventLoop, event: WindowEvent) -> Result<(), String> {
        let c = &mut self.ctrl;
        let was_paused = c.paused;
        match event {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(size) => {
                if size.width > 0
                    && size.height > 0
                    && (self.cfg.width, self.cfg.height) != (size.width, size.height)
                {
                    self.cfg.width = size.width;
                    self.cfg.height = size.height;
                    self.surface.configure(&self.render.gpu.device, &self.cfg);
                    self.render.resize(size.width, size.height);
                    self.w.request_redraw();
                }
            }
            WindowEvent::Occluded(hit) => {
                self.occluded = hit;
                if hit {
                    self.release();
                } else {
                    self.prev = Instant::now();
                    self.w.request_redraw();
                }
            }
            WindowEvent::Focused(hit) => {
                if hit {
                    self.covered = false;
                    self.render.history_reset();
                    self.probe = Instant::now();
                } else {
                    self.covered = climate::covered(&self.w);
                }
                if !hit {
                    c.save_now();
                }
                self.focused = hit;
                if !hit {
                    self.release();
                }
                self.prev = Instant::now();
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(k) = event.physical_key {
                    if c.menu == Menu::World && event.state.is_pressed() {
                        if !event.repeat || k == K::Backspace {
                            c.type_key(k, event.text.as_deref());
                        }
                    } else if !event.repeat {
                        c.key(k, event.state.is_pressed(), &self.w);
                    }
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                let cur = vec2(position.x as f32, position.y as f32);
                if c.drag {
                    c.look((cur - c.cursor) * (0.0037 * c.cam.fov / 64.));
                }
                c.pad.selected = false;
                c.pad.active = false;
                c.cursor = cur;
                self.w.set_cursor(if c.drag {
                    CursorIcon::Grabbing
                } else if c.hit().is_some() {
                    CursorIcon::Pointer
                } else {
                    CursorIcon::Default
                });
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left | MouseButton::Right,
                ..
            } => {
                if state == ElementState::Pressed {
                    if let Some(a) = c.hit() {
                        c.action(a, &self.w);
                    } else {
                        c.stop_replay();
                        c.menu = Menu::None;
                        c.drag = true;
                    }
                } else {
                    c.drag = false;
                    self.w.set_cursor(CursorIcon::Default);
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                c.stop_replay();
                if c.menu == Menu::World || c.book.busy() {
                    return Ok(());
                }
                let amount = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(q) => q.y as f32 / 48.,
                };
                c.cam.fov = (c.cam.fov - amount * 3.5).clamp(28., 92.);
            }
            WindowEvent::RedrawRequested => {
                if !self.occluded && !self.covered && self.w.is_minimized() != Some(true) {
                    self.frame()?;
                }
                return Ok(());
            }
            _ => return Ok(()),
        }
        if self.ctrl.paused != was_paused {
            // A pause may have lasted hours. Use the first input as the
            // simulation origin, keeping an old interpolated frame out.
            self.prev = Instant::now();
            self.last_present = self.prev;
            self.render.history_reset();
            if self.ctrl.paused {
                self.sound.stop();
            }
        }
        if !self.occluded && !self.covered {
            self.w.request_redraw();
        }
        Ok(())
    }
    fn ember_check(&mut self) -> Result<(), String> {
        use K::*;
        self.frame()?;
        let start = self.ctrl.cam;
        if !world::can_swim(start, &self.render.blocks) {
            return Err("Blocked Ember start".into());
        }
        self.ctrl.key(F12, true, &self.w);
        self.ctrl.key(F12, false, &self.w);
        self.frame()?;
        if self.ctrl.menu != Menu::Expedition
            || self
                .ctrl
                .hits
                .iter()
                .filter(|h| matches!(h.a, Action::Scout(_)))
                .count()
                != 15
        {
            return Err("Wildlife panel missing controls".into());
        }
        self.ctrl.key(F12, true, &self.w);
        self.ctrl.key(F12, false, &self.w);
        self.ctrl.key(Backslash, true, &self.w);
        self.ctrl.key(Backslash, false, &self.w);
        if self.ctrl.book.course != Some(caldera::GUIDE) || self.ctrl.book.traverse.len() < 4 {
            return Err("Missing Ember bearings".into());
        }
        let mut p = start.eye;
        let mut probes = 0;
        let mut blocked = 0;
        for &(q, name) in self.ctrl.book.traverse.iter().rev() {
            let steps = (p.distance(q) * 3.).ceil() as usize;
            for i in 1..=steps {
                let pt = p.lerp(q, i as f32 / steps as f32);
                if !terrain::sphere_clear(pt, 0.21) || !clearance::swimmable(pt, 0.21) {
                    if blocked < 3 {
                        eprintln!("Obstruction on {name} at {pt:?}");
                    }
                    blocked += 1;
                }
                probes += 1;
            }
            p = q;
        }
        eprintln!("Ember guide {probes} samples {blocked} blocked");
        self.ctrl.key(Backslash, true, &self.w);
        self.ctrl.key(Backslash, false, &self.w);
        for (j, key) in [
            BracketLeft,
            BracketLeft,
            BracketLeft,
            BracketRight,
            BracketLeft,
            BracketLeft,
        ]
        .into_iter()
        .enumerate()
        {
            self.ctrl.key(key, true, &self.w);
            self.ctrl.key(key, false, &self.w);
            self.render.ensure(self.ctrl.cam)?;
            self.frame()?;
            let v = self.ctrl.cam;
            eprintln!(
                "Ember stop {j} {:?} {:?} {} {}",
                v.eye,
                v.eye + v.dir() * 10.,
                v.fov,
                self.ctrl.notice
            );
            if !world::can_swim(v, &self.render.blocks)
                || !self
                    .ctrl
                    .notice
                    .contains(caldera::NAMES[[1, 2, 0, 0, 1, 2][j]])
                || j == 3 && start.eye.distance(v.eye) < 30.
            {
                return Err(format!("Unreachable Ember site {j}"));
            }
        }
        if std::env::args().any(|a| a == "--fauna-check") {
            for k in [10usize, 12, 13, 9, 3, 4, 2, 7, 0, 1, 5, 6, 11, 14, 8] {
                let name = if k < 8 {
                    shoal::VISITORS[k]
                } else {
                    tidepool::NAMES[k - 8]
                };
                self.ctrl.action(Action::Scout(k), &self.w);
                for _ in 0..6 {
                    self.render.ensure(self.ctrl.cam)?;
                    self.frame()?;
                    if self.ctrl.scout.is_none() {
                        break;
                    }
                }
                let v = self.ctrl.cam;
                let valid = world::can_swim(v, &self.render.blocks)
                    && self.ctrl.notice.contains("F12")
                    && self.ctrl.notice.starts_with(name);
                eprintln!(
                    "Wildlife test {k} {valid} {:?} {:?} {} {} {}",
                    v.eye,
                    v.eye + v.dir() * 10.,
                    v.fov,
                    v.t,
                    self.ctrl.notice
                );
            }
        }
        self.ctrl.travel(start);
        self.render.ensure(start)?;
        self.frame()?;
        Ok(())
    }
    fn smoke_test(&mut self) -> Result<(), String> {
        use K::*;
        if std::env::args().any(|a| a == "--sites-check") {
            if std::env::var_os("MOONVEIL_WORLD_DIR").is_none() {
                return Err("Supply an isolated review folder".into());
            }
            self.ctrl.action(Action::Panel(Menu::Expedition), &self.w);
            self.ctrl.draw(&mut self.render.painter, 1080., 607.);
            if !self
                .ctrl
                .hits
                .iter()
                .any(|h| matches!(h.a, Action::Panel(Menu::Habitats)))
            {
                return Err("Habitat tab missing from dive panel".into());
            }
            self.ctrl.action(Action::Panel(Menu::Habitats), &self.w);
            self.ctrl.draw(&mut self.render.painter, 1080., 607.);
            if self
                .ctrl
                .hits
                .iter()
                .filter(|h| matches!(h.a, Action::Habitat(_)))
                .count()
                != 7
            {
                return Err("Missing habitat entries".into());
            }
            self.ctrl.action(Action::Panel(Menu::Water), &self.w);
            self.ctrl.draw(&mut self.render.painter, 1080., 607.);
            if !self
                .ctrl
                .hits
                .iter()
                .any(|h| matches!(h.a, Action::Water(4)))
            {
                return Err("Missing caustic control".into());
            }
            for _ in 0..3 {
                self.ctrl.action(Action::Water(4), &self.w);
            }
            if surface::caustics() != 0 {
                return Err("Light mode cycle".into());
            }
            let seed = world::active().seed;
            let mut failed = 0usize;
            for k in 0..7 {
                self.ctrl.key(PageDown, true, &self.w);
                self.ctrl.key(PageDown, false, &self.w);
                if self.ctrl.last_habitat != Some(k) {
                    eprintln!("Missing jump {k} for seed {seed}");
                    failed += 1;
                    self.ctrl.last_habitat = Some(k);
                    continue;
                }
                let mut c = self.ctrl.cam;
                self.render.ensure(c)?;
                let mut safe = world::can_swim(c, &self.render.blocks);
                let v = c.dir();
                let eye = c.eye;
                let focus = eye + v * 10.;
                let mut travel = 0.;
                for _ in 0..100 {
                    c.t += 1. / 60.;
                    c.swim(v * 0.05, &self.render.blocks);
                    safe &= world::can_swim(c, &self.render.blocks);
                    travel = (c.eye - eye).dot(v)
                }
                eprintln!("Site17 {k} eye {eye:?} at {focus:?} fov {} seed {seed} clear {safe} travel {travel}",c.fov);
                if !safe {
                    failed += 1;
                }
                self.ctrl.cam.t = 20.;
                self.ctrl.cam.sky = Default::default();
                self.ctrl.cam.day = 1.;
                self.ctrl.cam.rain = 0.;
                self.ctrl.hud = false;
                self.ctrl.key(Backspace, true, &self.w);
                self.ctrl.key(Backspace, false, &self.w);
                self.frame()?;
                if self.ctrl.snapshot || !self.ctrl.notice.starts_with("Saved   ") {
                    return Err("Habitat photo not saved".into());
                }
            }
            eprintln!("Site17 summary {seed} failed {failed}");
            if failed != 0 {
                return Err("Blocked habitat jump".into());
            }
            return Ok(());
        }
        if std::env::args().any(|a| a == "--photo-check") {
            if std::env::var_os("MOONVEIL_WORLD_DIR").is_none() {
                return Err("Use a review world".into());
            }
            self.ctrl.key(Backspace, true, &self.w);
            self.ctrl.key(Backspace, false, &self.w);
            for _ in 0..8 {
                self.frame()?;
                if !self.ctrl.snapshot {
                    break;
                }
            }
            eprintln!("Screenshot check {}", self.ctrl.notice);
            if !self.ctrl.notice.starts_with("Saved   ") {
                return Err("No photo".into());
            }
            return Ok(());
        }
        if std::env::args().any(|a| a == "--recall-check") {
            if std::env::var_os("MOONVEIL_WORLD_DIR").is_none() {
                return Err("Use a review world for this test".into());
            }
            let frame = &self.ctrl.book.current;
            if library::recent().as_ref() != Some(&frame.id) || frame.updated == 0 {
                return Err("Did not resume the previous save".into());
            }
            let active =
                shoal::memory::snapshot(&frame.id).ok_or("No animal memory after restart")?;
            if active["encounters"].as_u64().unwrap_or(0) == 0 || active != frame.wildlife {
                return Err("Animal memory differs after restart".into());
            }
            eprintln!(
                "Restored after restart   seed {}   {}",
                frame.spec.seed,
                shoal::memory::summary()
            );
            self.frame()?;
            return Ok(());
        }
        if std::env::args().any(|a| a == "--abyss-check" || a == "--moon-check") {
            return self.abyss_check();
        }
        if std::env::args().any(|a| a == "--first-ember") && world::active().generator >= 5 {
            self.ember_check()?;
            if std::env::args().any(|a| a == "--ember-check" || a == "--fauna-check") {
                return Ok(());
            }
        }
        if std::env::args().any(|a| a == "--first-ruins") && world::active().generator >= 5 {
            let start = self.ctrl.cam;
            if !world::can_swim(start, &self.render.blocks) {
                return Err("Start blocked".into());
            }
            self.frame()?;
            self.ctrl.key(F10, true, &self.w);
            self.ctrl.key(F10, false, &self.w);
            if self.ctrl.book.course != Some(streets::GUIDE) || self.ctrl.book.traverse.len() < 5 {
                return Err("Missing ruin guidance".into());
            }
            let mut p = start.eye;
            let mut checked = 0;
            let mut blocked = 0;
            for &(q, name) in self.ctrl.book.traverse.iter().rev() {
                let n = (p.distance(q) * 3.).ceil() as usize;
                for i in 1..=n {
                    let sample = p.lerp(q, i as f32 / n as f32);
                    checked += 1;
                    if !terrain::sphere_clear(sample, 0.21) || !clearance::swimmable(sample, 0.21) {
                        if blocked < 3 {
                            eprintln!("Guide obstruction {name} at {sample:?}");
                        }
                        blocked += 1;
                    }
                }
                p = q;
            }
            eprintln!("Ruins guide {checked} samples {blocked} blocked");
            self.ctrl.key(F10, true, &self.w);
            self.ctrl.key(F10, false, &self.w);
            for (j, key) in [F6, F6, F6, F7, F6, F6, F6, F8, F9].into_iter().enumerate() {
                self.ctrl.key(key, true, &self.w);
                self.ctrl.key(key, false, &self.w);
                self.render.ensure(self.ctrl.cam)?;
                self.frame()?;
                if self.ctrl.refocus.is_some() {
                    self.render.ensure(self.ctrl.cam)?;
                    self.frame()?;
                }
                let v = self.ctrl.cam;
                eprintln!(
                    "Ruins stop {j} {:?} {:?} {} {}",
                    v.eye,
                    v.eye + v.dir() * 10.,
                    v.fov,
                    self.ctrl.notice
                );
                if !world::can_swim(v, &self.render.blocks)
                    || j == 7 && self.ctrl.notice != "Lanternfish"
                    || j == 8 && self.ctrl.notice != "Deep water visitor"
                    || j < 7
                        && !self
                            .ctrl
                            .notice
                            .contains(streets::NAMES[[1, 2, 0, 0, 1, 2, 0][j]])
                    || j == 3 && v.eye.distance(start.eye) < 30.
                {
                    return Err(format!("Ruins stop {j} unavailable"));
                }
            }
            if std::env::args().any(|a| a == "--ruins-check") {
                return Ok(());
            }
            self.ctrl.travel(start);
            self.render.ensure(start)?;
            self.frame()?;
        }
        if std::env::args().any(|a| a == "--first-pacific") && world::active().generator >= 5 {
            let start = self.ctrl.cam;
            if !world::can_swim(start, &self.render.blocks) {
                return Err("Pacific start is obstructed".into());
            }
            self.ctrl.key(F4, true, &self.w);
            self.ctrl.key(F4, false, &self.w);
            self.frame()?;
            if self.ctrl.book.course != Some(passage::GUIDE) || self.ctrl.book.traverse.len() < 2 {
                return Err("Missing Pacific bearings".into());
            }
            let mut previous = start.eye;
            let mut probes = 0;
            let mut blocked = 0;
            for &(dest, name) in self.ctrl.book.traverse.iter().rev() {
                let count = (dest.distance(previous) / 0.18).ceil().max(1.) as usize;
                for i in 1..=count {
                    let p = previous.lerp(dest, i as f32 / count as f32);
                    if !terrain::sphere_clear(p, 0.23) || !clearance::swimmable(p, 0.19) {
                        blocked += 1;
                    }
                    probes += 1;
                }
                eprintln!("Pacific bearing {name} {dest:?}");
                previous = dest;
            }
            eprintln!("Pacific guide checked {probes} points, {blocked} obstructed");
            self.ctrl.key(F4, true, &self.w);
            self.ctrl.key(F4, false, &self.w);
            if self.ctrl.book.course.is_some() {
                return Err("Could not clear Pacific guide".into());
            }
            for (j, key) in [F2, F2, F2, F3].into_iter().enumerate() {
                self.ctrl.key(key, true, &self.w);
                self.ctrl.key(key, false, &self.w);
                self.render.ensure(self.ctrl.cam)?;
                self.frame()?;
                let view = self.ctrl.cam;
                let label = &self.ctrl.notice;
                eprintln!(
                    "Pacific stop {j} {:?} {:?} {} {label}",
                    view.eye,
                    view.eye + view.dir() * 10.,
                    view.fov
                );
                if !world::can_swim(view, &self.render.blocks)
                    || !label.contains(passage::NAMES[[1, 2, 0, 0][j]])
                    || j == 3 && start.eye.distance(view.eye) < 30.
                {
                    return Err(format!("Pacific stop {j} was unavailable"));
                }
            }
            self.ctrl.travel(start);
            self.render.ensure(start)?;
            self.frame()?;
        }
        if std::env::args().any(|a| a == "--first-lagoon") && world::active().generator >= 5 {
            let start = self.ctrl.cam;
            if !world::can_swim(start, &self.render.blocks) {
                return Err("Lagoon start is obstructed".into());
            }
            for stop in 0..3 {
                self.ctrl.key(KeyQ, true, &self.w);
                self.ctrl.key(KeyQ, false, &self.w);
                self.render.ensure(self.ctrl.cam)?;
                self.frame()?;
                let view = self.ctrl.cam;
                eprintln!(
                    "Lagoon stop {stop} {:?} {:?} {:?}",
                    view.eye,
                    view.eye + view.dir() * 10.,
                    self.ctrl.notice
                );
                if !world::can_swim(view, &self.render.blocks)
                    || self.ctrl.lagoon_stop != (stop + 1) % 3
                {
                    return Err(format!("Lagoon stop {stop} was blocked"));
                }
            }
            if lagoon::coves(world::active().seed).len() > 1 {
                self.ctrl.key(KeyE, true, &self.w);
                self.ctrl.key(KeyE, false, &self.w);
                self.render.ensure(self.ctrl.cam)?;
                self.frame()?;
                if !world::can_swim(self.ctrl.cam, &self.render.blocks)
                    || self.ctrl.cam.eye.distance(start.eye) < 32.
                {
                    return Err("Offshore lagoon arrival failed".into());
                }
                eprintln!(
                    "Verified offshore bay {:?} {:?}",
                    self.ctrl.cam.eye, self.ctrl.notice
                );
            }
            self.ctrl.travel(start);
            self.render.ensure(self.ctrl.cam)?;
            self.frame()?;
        }
        // Starting water depth varies by seed. Allow normal-speed ascent
        // plus 2 s for acceleration and the changing height of the waves.
        let steps = (100. + (-self.ctrl.cam.eye.y).max(0.) / (0.02 * 3.7)).ceil() as usize;
        for _ in 0..steps {
            self.ctrl.key(Space, true, &self.w);
            self.ctrl.tick(0.02, &self.render.blocks);
        }
        if !self.ctrl.cam.float {
            return Err(format!(
                "Did not surface after {steps} steps at {:?}",
                self.ctrl.cam.eye
            ));
        }
        self.ctrl.key(Space, false, &self.w);
        self.ctrl.key(KeyC, true, &self.w);
        for _ in 0..40 {
            self.ctrl.tick(0.02, &self.render.blocks);
        }
        self.ctrl.key(KeyC, false, &self.w);
        if self.ctrl.cam.eye.y > -1.5 {
            return Err("Dive did not leave the surface".into());
        }
        eprintln!("Verified ascent and dive at {:?}", self.ctrl.cam.eye);
        if std::env::args().any(|a| a == "--pacific-check") {
            return Ok(());
        }
        for k in [
            KeyR, Digit2, KeyT, F1, KeyM, Digit5, Digit6, Digit7, Digit8, Digit4, Home, KeyH, KeyH,
        ] {
            self.ctrl.key(k, true, &self.w);
            self.ctrl.key(k, false, &self.w);
            self.frame()?;
        }
        if world::active().generator >= 3 {
            self.ctrl.key(Tab, true, &self.w);
            self.ctrl.key(Tab, false, &self.w);
            self.frame()?;
            if self.ctrl.menu != Menu::World {
                return Err("Chart shortcut failed".into());
            }
            if std::env::args().any(|a| a == "--first-pacific") {
                let mut found = [false; 2];
                for hit in &self.ctrl.hits {
                    if let Action::Book(Cmd::PacificBank(_, k)) = hit.a {
                        found[k] = true;
                    }
                }
                if !found.into_iter().all(|f| f) {
                    return Err("Missing outer Pacific markers".into());
                }
                eprintln!("Verified clickable tower and aircraft markers on the outer chart.");
            }
            self.ctrl.key(Digit7, true, &self.w);
            self.ctrl.key(Digit7, false, &self.w);
            self.ctrl.key(Enter, true, &self.w);
            self.ctrl.key(Enter, false, &self.w);
            self.frame()?;
            if self.ctrl.menu != Menu::None || habitat::sample(self.ctrl.cam.eye).dominant() != 6 {
                return Err("Chart did not land in the Ruins".into());
            }
            eprintln!("Verified Tab -> 7 -> Enter dives into the Ruins.");
        }
        if world::active().generator >= 5 {
            self.ctrl.key(KeyR, true, &self.w);
            self.ctrl.key(KeyR, false, &self.w);
            if self.ctrl.menu != Menu::Climate {
                return Err("Weather control missing".into());
            }
            self.ctrl
                .action(Action::Change(climate::Set::Mode(4)), &self.w);
            self.frame()?;
            self.ctrl.key(KeyY, true, &self.w);
            self.ctrl.key(KeyY, false, &self.w);
            if self.ctrl.menu != Menu::Graphics {
                return Err("Graphics control missing".into());
            }
            self.frame()?;
            let held = self.ctrl.cam;
            self.coverage(true);
            self.prev = Instant::now() - Duration::from_secs(45);
            self.frame()?;
            if held.t != self.ctrl.cam.t
                || held.sky != self.ctrl.cam.sky
                || self.render.has_pending()
            {
                return Err("Covered window advanced simulation or kept a stale frame".into());
            }
            self.coverage(false);
            self.frame()?;
            if self.ctrl.cam.t - held.t > 0.10 || self.ctrl.cam.eye.distance(held.eye) > 0.16 {
                return Err("Uncovering advanced the simulation".into());
            }
            eprintln!("Occlusion, history reset and simulated 45-second cover passed");
            for (k, menu) in [(KeyU, Menu::Water), (KeyL, Menu::Finds)] {
                self.ctrl.key(k, true, &self.w);
                self.ctrl.key(k, false, &self.w);
                self.frame()?;
                if self.ctrl.menu != menu {
                    return Err("Missing Tides panel".into());
                }
            }
            if !self.ctrl.hits.iter().any(|h| matches!(h.a, Action::Forage)) {
                return Err("Missing Landmarks wildlife control".into());
            }
            for index in 0..3 {
                if !self
                    .ctrl
                    .hits
                    .iter()
                    .any(|h| matches!(h.a, Action::Lagoon(i) if i==index))
                {
                    return Err("Missing lagoon control".into());
                }
                if !self
                    .ctrl
                    .hits
                    .iter()
                    .any(|h| matches!(h.a,Action::Pacific(i) if i==index))
                {
                    return Err("Missing Pacific control".into());
                }
            }
            if !self
                .ctrl
                .hits
                .iter()
                .any(|h| matches!(h.a, Action::VisitDeep))
            {
                return Err("Missing deep landmark control".into());
            }
            let jump = self
                .ctrl
                .hits
                .iter()
                .find(|h| matches!(h.a, Action::Visit(4, false)))
                .map(|x| x.a)
                .ok_or("No flying boat")?;
            self.ctrl.action(Action::Visit(4, true), &self.w);
            if self.ctrl.book.course != Some(15) {
                return Err("Guidance missing".into());
            }
            self.ctrl.action(jump, &self.w);
            self.render.ensure(self.ctrl.cam)?;
            self.frame()?;
            if self.ctrl.book.course.is_some()
                || self.ctrl.menu != Menu::None
                || !world::can_swim(self.ctrl.cam, &self.render.blocks)
            {
                return Err("Plane arrival failed".into());
            }
            eprintln!("Verified U, L, guidance and visit to Mid-Pacific flying boat.");
            if clearance::animals()
                .iter()
                .any(|&a| clearance::watch(self.ctrl.cam, a).is_some())
            {
                let last = self.ctrl.cam.eye;
                self.ctrl.key(KeyK, true, &self.w);
                self.ctrl.key(KeyK, false, &self.w);
                self.render.ensure(self.ctrl.cam)?;
                self.frame()?;
                if self.ctrl.cam.eye == last || !world::can_swim(self.ctrl.cam, &self.render.blocks)
                {
                    return Err("Forager close-up failed".into());
                }
                eprintln!("Verified K and a clear view of a seafloor resident.");
            }
            for _ in 0..2 {
                let last = self.ctrl.cam.eye;
                self.ctrl.key(KeyI, true, &self.w);
                self.ctrl.key(KeyI, false, &self.w);
                self.render.ensure(self.ctrl.cam)?;
                self.frame()?;
                if self.ctrl.cam.eye == last || !world::can_swim(self.ctrl.cam, &self.render.blocks)
                {
                    return Err("Deep site arrival failed".into());
                }
                eprintln!("Verified I at {:?}", self.ctrl.cam.eye);
            }
        }
        self.render.gpu.device.poll(wgpu::Maintain::Wait);
        self.render.check()?;
        eprintln!("Verified visible rendering path and controls.");
        Ok(())
    }
}
#[derive(Default)]
struct App {
    state: Option<WindowState>,
    error: Option<String>,
    smoke: bool,
}
impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.state.is_some() {
            return;
        }
        match WindowState::create(el, self.smoke) {
            Err(e) => {
                self.error = Some(e);
                el.exit();
            }
            Ok(_) if loading::cancelled() => el.exit(),
            Ok(mut state) if self.smoke => {
                self.error = state.smoke_test().err();
                el.exit();
            }
            Ok(s) => {
                s.w.request_redraw();
                self.state = Some(s);
            }
        }
    }
    fn exiting(&mut self, _: &ActiveEventLoop) {
        if let Some(s) = self.state.as_mut() {
            s.ctrl.save_now();
        }
    }
    fn window_event(&mut self, el: &ActiveEventLoop, _id: WindowId, e: WindowEvent) {
        if let Some(s) = self.state.as_mut() {
            if let Err(msg) = s.event(el, e) {
                self.error = Some(msg);
                el.exit();
            }
        }
    }
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        if let Some(s) = self.state.as_mut() {
            if !s.focused && !s.occluded && s.probe.elapsed() >= Duration::from_millis(225) {
                s.probe = Instant::now();
                let covered = climate::covered(&s.w);
                s.coverage(covered);
            }
            s.poll_controller(Instant::now());
            if s.covered {
                el.set_control_flow(ControlFlow::WaitUntil(
                    Instant::now() + Duration::from_millis(230),
                ));
            } else if s.occluded
                || s.w.is_minimized() == Some(true)
                || (s.ctrl.paused && !s.ctrl.book.busy() && s.ctrl.menu != Menu::World)
            {
                if s.ctrl.paused && s.focused && !s.occluded && s.w.is_minimized() != Some(true) {
                    // Poll for Menu to resume without scheduling render work.
                    el.set_control_flow(ControlFlow::WaitUntil(
                        Instant::now() + Duration::from_millis(48),
                    ));
                } else {
                    el.set_control_flow(ControlFlow::Wait);
                }
            } else {
                let next = s.last_present
                    + Duration::from_secs_f64(
                        1. / if s.focused {
                            if s.ctrl.menu == Menu::World {
                                24.
                            } else {
                                61.
                            }
                        } else {
                            12.
                        },
                    );
                if Instant::now() >= next {
                    s.w.request_redraw();
                }
                el.set_control_flow(ControlFlow::WaitUntil(next));
            }
        }
    }
}
pub fn run() -> Result<(), String> {
    let el = EventLoop::new().map_err(|e| e.to_string())?;
    let mut app = App {
        smoke: std::env::args().any(|a| a == "--island-smoke"),
        ..Default::default()
    };
    el.run_app(&mut app).map_err(|e| e.to_string())?;
    if let Some(e) = app.error {
        return Err(e);
    }
    Ok(())
}
