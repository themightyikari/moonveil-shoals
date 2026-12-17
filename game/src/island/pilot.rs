use super::*;
mod climate;
mod workshop;
pub(super) mod seafaring;
mod survival;
pub(in crate::island) use survival::duel::defeated;
mod tactics;
mod dashboard;
pub(super) use workshop::review_site;
use workshop::Command as Build;
mod compass;
mod world_map;
pub(super) use compass::beach_arrival;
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
    Map,
    Places,
    Herds(usize),
    Caves(usize),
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
    Desk(dashboard::Cmd),
    Build(Build),
    ScaleMap,
    Sanctuary,
    Chasm,
    Beach,
    Book(Cmd),
    Panel(Menu),
    Go(usize),
    Island(usize),
    SelectIsland(usize),
    Cavern(usize, usize),
    LandAnimal(usize, usize),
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
    desk: dashboard::Desk,
    workshop: workshop::Workshop,
    nav: compass::Navigator,
    map: world_map::Chart,
    cam: Camera,
    keys: HashSet<K>,
    cursor: Vec2,
    drag: bool,
    vel: Vec3,
    menu: Menu,
    hud: bool,
    hits: Vec<Hit>,
    island_stop: usize,
    selected_island: usize,
    land_scout: Option<(usize, usize)>,
    closeup: bool,
    watching_land: Option<(&'static str, &'static str)>,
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
            desk: Default::default(),
            workshop: Default::default(),
            nav: Default::default(),
            map: Default::default(),
            cam: world::active().start(0),
            keys: HashSet::new(),
            cursor: Vec2::splat(-10.),
            drag: false,
            vel: Vec3::ZERO,
            menu: Menu::None,
            hud: true,
            hits: Vec::new(),
            island_stop: 0,
            selected_island: 0,
            land_scout: None,
            closeup: false,
            watching_land: None,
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
        if !self.book.diagnostics && matches!(a, Action::Panel(Menu::Places|Menu::Expedition|Menu::Finds|Menu::Habitats|Menu::Caves(_)|Menu::Herds(_)) | Action::Sanctuary | Action::Beach | Action::Chasm) {
            self.open_map();
            return;
        }
        if matches!(a, Action::Panel(Menu::Map) | Action::Book(Cmd::Tab(Tab::Atlas))) {
            self.open_map();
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
            Action::Desk(a)=>self.desk_action(a,window),
            Action::Build(Build::Tool(k)) if self.desk.sheet.is_none()=>self.equip_from_gear(k),
            Action::Build(a) => self.build_action(a),
            Action::Book(c) => {
                if matches!(c, Cmd::Tab(_)) && self.menu != Menu::World {
                    self.menu_worlds();
                }
                self.invoke(c);
            }
            Action::Panel(Menu::World) => self.menu_worlds(),
            Action::Panel(Menu::Places) => {
                if let Menu::Herds(id) | Menu::Caves(id) = self.menu {
                    self.selected_island = id;
                } else if self.book.current.spec.generator >= 10 {
                    self.selected_island = atoll::islands(self.book.current.spec.seed)
                        .into_iter()
                        .min_by(|a, b| {
                            self.cam
                                .eye
                                .distance_squared(a.o)
                                .total_cmp(&self.cam.eye.distance_squared(b.o))
                        })
                        .map_or(0, |m| m.id);
                }
                self.toggle(Menu::Places);
            }
            Action::SelectIsland(id) => self.selected_island = id,
            Action::Panel(m) => self.toggle(m),
            Action::LandAnimal(id, kind) => {
                self.menu = Menu::None;
                self.land_scout = Some((id, kind));
            }
            Action::Cavern(id, k) => {
                let island = atoll::islands(self.book.current.spec.seed)[id];
                let cam = caverns::view(self.cam, island, k);
                self.travel(cam);
                self.selected_island = id;
                self.tell(format!(
                    "Island {}     ·     {}     ·     {}",
                    id + 1,
                    caverns::DISTRICTS[k / 3],
                    caverns::SITES[k]
                ));
            }
            Action::Island(i) => {
                let view = atoll::view(self.cam, i);
                self.travel(view);
                self.island_stop = (i + 1) % atoll::stops();
                let (id, k) = atoll::decode(i);
                let m = atoll::islands(self.book.current.spec.seed)[id];
                self.selected_island = id;
                self.tell(format!(
                    "Island {}    ·    {}    ·    {}    ·    Enter for next stop",
                    id + 1,
                    m.form().name(),
                    destination(id, k)
                ));
            }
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
                } else if self.cam.motion.foot {
                    if self.cam.motion.fall == 0. {
                        self.cam.motion.fall = 4.65;
                    }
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
            Action::ScaleMap => self.nav.resize(),
            Action::Sanctuary => self.jump_site(false),
            Action::Chasm => self.jump_site(true),
            Action::Beach => {
                self.jump_beach();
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
                self.sheet(if self.paused{None}else{Some(dashboard::Sheet::Pause)});
            }
        }
    }
    fn key(&mut self, k: K, down: bool, w: &Window) {
        if down && self.workshop.recovery.left>0.{return}
        if !down {
            self.keys.remove(&k);
            return;
        }
        if self.book.busy() {
            return;
        }
        if self.desk.sheet==Some(dashboard::Sheet::Plans) {
            if matches!(k,K::KeyW|K::KeyA|K::KeyS|K::KeyD){self.keys.insert(k);return}
            if k==K::KeyR{self.workshop.turn=(self.workshop.turn+1)%4;return}
        }
        if self.desk.sheet.is_some(){self.desk_key(k,w);return}
        if self.menu == Menu::Map {
            if matches!(k, K::Escape | K::KeyM | K::KeyP) { self.close_map(); }
            return;
        }
        if k == K::KeyM && self.menu == Menu::None && !self.keys.contains(&K::ShiftLeft) && !self.keys.contains(&K::ShiftRight) {
            self.open_map();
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
        if self.workshop.sea.sailing()&&self.menu==Menu::None {
            match k {
                KeyI|Tab|KeyE|KeyX|Space|KeyF|KeyQ=>{if !self.paused{self.sea_action(k)} return},
                KeyM=>{self.nav.resize();return},Escape|KeyP|F5|Backspace|F11|KeyH=>{},_=>return
            }
        }
        if self.menu==Menu::None&&self.book.current.spec.generator>=10&&(!matches!(k,KeyL|F1) || !(self.keys.contains(&ShiftLeft)||self.keys.contains(&ShiftRight))) {
            if k==F1 {self.camera_mode();return}
            if k==KeyL {self.target();return}
            if k==KeyE && (self.keys.contains(&ShiftLeft)||self.keys.contains(&ShiftRight)){self.survey();return}
            if self.workshop.controls.lock.is_some()&&matches!(k,ArrowLeft|ArrowRight){self.switch_target(if k==ArrowRight{1.}else{-1.});return}
            if k==AltLeft {
                let key=|k|self.keys.contains(&k)as u8 as f32;
                self.dodge(vec2(key(KeyD)-key(KeyA),key(KeyW)-key(KeyS)));return
            }
            if k==KeyQ&&self.workshop.tool==36&&self.workshop.open{self.parry();return}
            if k==KeyR&&self.workshop.tool==36&&self.workshop.open&&!self.paused{self.strike_input(true);return}
            if k==Space {self.workshop.controls.jump_queue=0.15;}
            if k==Enter && self.desk.tools.mouse_hold(){self.removal_input(true,false,true,Instant::now());return}
            if k==Enter && self.workshop.open && self.workshop.tool==9 { self.tell("Hold middle mouse to remove".into());return }
            if k==KeyI{self.desk_action(dashboard::Cmd::Inventory,w);return}
            if k==Tab{self.desk_action(dashboard::Cmd::Plans,w);return}
            if k==KeyX||k==KeyE{self.build_action(Build::Interact);return}
            if let Some(i)=[Digit1,Digit2,Digit3,Digit4,Digit5,Digit6,Digit7,Digit8,Digit9,Digit0].iter().position(|key|*key==k){
                self.equip_from_gear(homestead::HOT[i]);return
            }
        }
        if self.workshop.open && self.menu == Menu::None {
            if k==Tab {self.desk_action(dashboard::Cmd::Plans,w);return}
            let cmd = match k {
                KeyQ=>Some(Build::Snap(true)),
                KeyX=>Some(Build::Gate),
                Escape | KeyB => Some(Build::Toggle),
                Enter => Some(Build::Use),
                KeyR => Some(Build::Turn),

                KeyH | KeyG => Some(Build::Toggle),
                KeyK | KeyP | KeyO | KeyF | F5 | F11 | Backspace | KeyW | KeyS | KeyA | KeyD | Space
                | KeyC | ControlLeft => None,
                _ => return,
            };
            if let Some(a) = cmd {
                if !self.paused || !matches!(a, Build::Use) {
                    self.build_action(a)
                }
                return;
            }
        }
        // Keep the original camera tours for automated captures only.
        if !self.book.diagnostics && !matches!(k,
            KeyY | KeyO | KeyN | F5 | Escape | KeyR | KeyT | KeyF | F11 | KeyM |
            KeyH | KeyP | Backspace | KeyV | KeyB | Space | KeyC | ControlLeft |
            KeyW | KeyS | KeyA | KeyD | F1
        ) {return}
        let a = match k {
            Enter if self.book.current.spec.generator >= 6 => {
                Action::Island(self.island_stop % atoll::stops())
            }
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
            Escape => Action::Pause,
            KeyR => Action::Rain,
            KeyT => Action::Light,
            KeyF | F11 => Action::Full,
            KeyM if self.keys.contains(&ShiftLeft) || self.keys.contains(&ShiftRight) => {
                Action::ScaleMap
            }
            KeyM => Action::Panel(Menu::Map),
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
            KeyB if self.keys.contains(&ShiftLeft) || self.keys.contains(&ShiftRight) => {
                Action::Replay
            }
            KeyB => Action::Build(Build::Toggle),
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
    fn survey(&mut self){
        if self.paused || self.workshop.sea.sailing(){return}
        self.hud=true;
        let note=settlement::survey(self.cam);
        self.workshop.save_at=Some(self.clock+0.4);
        self.tell(note);
    }
    fn look(&mut self, m: Vec2) {
        if self.workshop.sea.sailing(){if !self.paused{self.workshop.sea.look+=m}return}
        if self.workshop.controls.lock.is_some(){return}
        self.cam.yaw += m.x;
        self.cam.pitch = (self.cam.pitch - m.y).clamp(-1.554, 1.554);
    }
    fn tick(&mut self, dt: f32, blocks: &[(Vec3, f32)]) {
        if self.workshop.recovery.left>0. {
            if !self.paused {self.clock+=dt;self.death_tick(dt)}
            return
        }
        if self.desk.sheet.is_some()&&self.desk.sheet!=Some(dashboard::Sheet::Plans){return}
        self.clock += dt;
        if self.desk.tools.mouse_hold(){self.removal_input(true,false,false,Instant::now())}
        if self.book.busy() || matches!(self.menu, Menu::World | Menu::Map) {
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
        let survival = self.book.current.spec.generator >= 10;
        let climb_held = survival && (analog.grip || self.keys.contains(&ControlLeft));
        let mut jump_edge = false;
        let dive = if survival { key(KeyC) } else { key(KeyC).max(key(ControlLeft)) };
        let mut z = (analog.lift + key(Space) - dive).clamp(-1., 1.);
        let axis = analog.swim + vec2(key(KeyD) - key(KeyA), key(KeyW) - key(KeyS));
        let speed = if analog.fast || key(ShiftLeft) + key(ShiftRight) > 0. {
            10.
        } else {
            3.7
        };
        let input=&mut self.workshop.controls;
        input.turn=if input.lock.is_some(){Vec2::ZERO}else{input.turn.lerp(turn,1.-(-dt*24.).exp())};
        let smooth=input.turn;if input.lock.is_none()&&!self.workshop.sea.sailing(){self.look(smooth*dt*1.60)}
        if self.paused {
            return;
        }
        // Stop both actors at contact without dropping input or delaying UI time.
        let dt=self.workshop.controls.hit_time(dt);
        if dt<=0.{return}
        if self.book.current.spec.generator>=10{
            fishery::tick(dt,self.cam);
            let guard=(analog.guard||self.keys.contains(&KeyQ)) && self.workshop.open&&self.workshop.tool==36 &&
                self.workshop.arms.active<4&&self.cam.motion.foot&&!climb_held&&self.workshop.bag.sitting.is_none();
            self.workshop.controls.ready_guard(guard);
            self.advance_survival(dt,axis,z);
            if self.workshop.recovery.left>0.{return}
            let ctrl=&mut self.workshop.controls;
            // The edge belongs to the wall, even if the mantle will finish
            // this tick. Do not replay that jump on the next foothold.
            if ctrl.grip.active() {
                jump_edge=ctrl.jump_queue>0.;
                ctrl.jump_queue=0.;
                ctrl.coyote=0.;
                z=z.min(0.);
            }
            if !self.cam.motion.foot||ctrl.grip.active(){ctrl.air_step=false;}
            if self.cam.motion.foot&&self.cam.motion.fall==0.{ctrl.air_step=false;ctrl.coyote=0.105}else{ctrl.coyote=(ctrl.coyote-dt).max(0.)}
            if ctrl.jump_queue > 0. && self.cam.float && !self.cam.motion.foot {
                z = 1.;
                ctrl.jump_queue = 0.;
            }
            if ctrl.jump_queue>0.&& self.cam.motion.foot{
                if self.cam.motion.fall==0.||ctrl.coyote>0.&&self.cam.motion.fall<0.{
                    self.cam.motion.fall=0.;self.cam.motion.jump_held=false;z=1.;ctrl.jump_queue=0.;ctrl.coyote=0.;
                    ctrl.air_step=!climb_held;
                }else if !climb_held{ctrl.jump_again(&mut self.cam);}
            }
            ctrl.jump_queue=(ctrl.jump_queue-dt).max(0.);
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
        if self.workshop.sea.sailing(){self.sail_tick(dt,axis,smooth,speed>5.);return}
        if self.climb != 0 {
            z = self.climb as f32;
        }
        let walking = c.motion.foot;
        let training = survival && !self.book.current.drift;
        let speed = if training {
            self.workshop.skills.speed(speed, walking, self.workshop.controls.stamina)
        } else { speed };
        if self.closeup && axis.length_squared() > 0.01 {
            c.fov += (73. - c.fov) * (1. - (-dt * 5.8).exp());
            if c.fov > 72.7 {
                c.fov = 73.;
                self.closeup = false;
            }
        }
        if walking {
            self.climb = 0;
        }
        self.workshop.controls.dive(c,&mut z,dt);
        if z < 0. && c.float {
            c.motion.fall=0.;c.motion.tracking=false;c.motion.jump_held=false;
            c.float = false;
            self.vel.y = -2.1;
        }
        let flat = self.workshop.controls.facing(*c);
        let right = flat.cross(Vec3::Y);
        let forward = if c.float || walking || z != 0. {
            flat
        } else {
            c.dir()
        };
        let steer = if walking {
            right * axis.x + flat * axis.y
        } else if self.book.current.drift && z == 0. && axis.length_squared() < 0.001 {
            right * 0.033 + flat * 0.009
        } else {
            right * axis.x + forward * axis.y + Vec3::Y * z
        };
        self.vel = self
            .vel
            .lerp(steer.clamp_length_max(1.) * speed, 1. - (-9. * dt).exp());
        let movement=&self.workshop.controls;
        let (pace, step_in) = movement.attack_motion();
        if pace < 1. {
            // Apply the impulse as a velocity target, never directly to position.
            // Land movement and swimming both use the ordinary collision solver.
            let dir=if walking {flat} else {forward};
            self.vel = self.vel.lerp(steer.clamp_length_max(1.) * speed * pace + dir * step_in,1.-(-24.*dt).exp());
        }
        if movement.rolling>0.{
            self.vel=movement.direction*(2.2+5.2*(movement.rolling*std::f32::consts::PI/0.60).sin()) * if walking {1.} else {0.68};
            z=0.;
        }
        if c.float || walking {
            self.vel.y = 0.;
        }
        if self.vel.length_squared() < 0.00001 {
            self.vel = Vec3::ZERO;
        }
        let old = c.eye;
        // Ease only the outward component. Swimming back toward land
        // and swimming parallel to the boundary retain their full speed.
        let mut step = movement.travel_step(*c,self.vel,axis,dt) + movement.recoil(dt);
        if self.book.current.spec.generator >= 3 {
            for axis in [0, 2] {
                let pos = c.eye[axis];
                if step[axis] * pos > 0. {
                    step[axis] *= ((world::bound() - pos.abs()) / 13.).clamp(0., 1.);
                }
            }
        }
        if self.book.current.spec.generator >= 6 {
            let gem_cost = if training && (climb_held || self.workshop.controls.grip.active()) {
                self.workshop.gem_stamina()
            } else { 1. };
            let ctrl=&mut self.workshop.controls;
            // Keep direct wall control even after a grip zeroes swim velocity.
            if ctrl.grip.active() {
                step=(right*axis.x+flat*axis.y)*dt*2.5;
            }
            let wall=climbing::WallInput{hold:climb_held && ctrl.rolling<=0. && ctrl.hurt<=0.60 && ctrl.attack<=0.,jump_edge};
            let stamina = ctrl.stamina;
            climbing::advance(c,step,dt,z,wall,blocks,&mut self.vel,&mut ctrl.grip,&mut ctrl.stamina,&mut ctrl.fatigue);
            if ctrl.stamina > 0. && ctrl.stamina < stamina {
                ctrl.stamina += (stamina-ctrl.stamina) * (1.-gem_cost);
            }
            if ctrl.grip.active(){ ctrl.release();ctrl.cancel();ctrl.rolling=0.; }
            if self.book.current.spec.generator>=10{
                self.workshop.herd.separate(c);
                spider::separate(c);
                garrison::separate(c);
                garrison::sites::bump(c,old);
                quarry::bump(c);
                salvage::separate(c);
                self.workshop.controls.turn_after_step(c,old);
            }
        } else {
            c.steer(step, blocks, z > 0.);
        }
        if self.book.current.spec.generator==world::AWAKENING.generator && !awakening::memory().open && old.distance(awakening::START)<0.9 {
            c.eye=awakening::START; c.float=false; c.motion=Default::default();self.vel=Vec3::ZERO;
        }
        if c.float && self.climb > 0
            || self.climb < 0 && c.eye.y < -2.2
            || (c.eye.y - old.y).abs() < dt * 0.01 && self.vel.y.abs() > 1.
        {
            self.climb = 0;
        }
        if training {
            let controlled = axis.length_squared()>0.008 || (!walking && z.abs()>0.08);
            let distance = if controlled {c.eye-old} else {Vec3::ZERO};
            self.workshop.practice_motion(dt,*c,distance,speed>5.,self.clock);
            if self.workshop.skills.out_of_air() {
                self.begin_death();
                return;
            }
        }
        self.workshop.actor.tick(dt,*c);
        self.track.sample(*c);
        self.remember();
    }
    pub(super) fn guide(&mut self, r: &mut Render, c: Camera, w: u32, h: u32) {
        self.book.current.spec = world::active();
        self.cam = c;
        self.menu = Menu::None;
        self.hud = true;
        self.draw(&mut r.painter, w as f32, h as f32);
    }
    pub(super) fn check_map(&mut self, r: &mut Render) -> Result<(), String> {
        let sites = terrain::sites();
        let Some(first) = sites.first() else {
            return Ok(());
        };
        self.guide(r, first.entry(Camera::new()), 1280, 720);
        if !self.hits.iter().any(|h| matches!(h.a,Action::Panel(Menu::Map))) ||
            self.hits.iter().any(|h| matches!(h.a,Action::Sanctuary | Action::Chasm | Action::Beach)) {
            return Err("Local chart must only link to the world map".into());
        }
        for site in sites.iter() {
            self.nav_jump_verify(false, &r.blocks)?;
            if self.cam.eye.distance(site.entry(Camera::new()).eye) > 0.25 {
                return Err("Temple selection skipped a site".into());
            }
        }
        if !trenches::routes().is_empty() {
            self.nav_jump_verify(true, &r.blocks)?;
            if self.cam.eye.y >= 0.0 {
                return Err("Trench selection stayed ashore".into());
            }
        }
        for _ in 0..3 {
            self.nav.resize();
            self.guide(r, self.cam, 1024, 576);
        }
        if !littoral::stops().is_empty() {
            for _ in 0..4 {
                if self.jump_beach().is_none()
                    || !self.cam.motion.foot
                    || !world::can_swim(self.cam, &r.blocks)
                {
                    return Err(format!("Bad beach arrival at {:?}", self.cam.eye));
                }
            }
        }
        eprintln!("Map travel and size controls verified");
        Ok(())
    }
    fn nav_jump_verify(&mut self, ocean: bool, blocks: &[(Vec3, f32)]) -> Result<(), String> {
        self.jump_site(ocean);
        if !world::can_swim(self.cam, blocks) || self.cam.motion.foot == ocean {
            return Err(format!("Map travel invalid at {:?}", self.cam.eye));
        }
        Ok(())
    }
    pub(super) fn review_caves(&mut self, r: &mut Render, cam: Camera, w: u32, h: u32) {
        self.book.current.spec = world::active();
        self.cam = cam;
        self.menu = Menu::Caves(0);
        self.hud = true;
        self.draw(&mut r.painter, w as f32, h as f32);
    }
    pub(super) fn review_places(&mut self, r: &mut Render, cam: Camera, id: usize, w: u32, h: u32) {
        self.book.current.spec = world::active();
        self.cam = cam;
        self.menu = Menu::Places;
        self.hud = true;
        self.selected_island = id;
        self.book.upload(r, true);
        self.draw(&mut r.painter, w as f32, h as f32);
    }
    pub(super) fn draw(&mut self, p: &mut Painter, w: f32, h: f32) {
        self.hits.clear();
        p.begin();
        if !self.hud && self.workshop.recovery.left<=0. {
            return;
        }
        let s = (w / 1180.).clamp(0.78, 1.55).min(h / 588.).min(w / 890.);
        let (w, h) = (w / s, h / s);
        let prompt=self.prompt();
        let mut ui = Controls {
            p,
            hits: &mut self.hits,
            s,
            mouse: self.cursor,
        };
        if self.workshop.recovery.left>0. {self.workshop.recovery.curtain(&mut ui,w,h,self.cam);return}
        if self.menu == Menu::Map {
            self.map.draw(&mut ui,w,h,self.cam,self.book.current.spec,self.pad.active,self.workshop.sea.sailing());
            return;
        }
        if self.desk.sheet.is_some(){self.desk.draw(&mut ui,w,h,&self.workshop,self.cam.eye,self.pad.active,self.book.transient);return}
        if self.workshop.sea.sailing()&&self.menu==Menu::None&&!self.book.busy(){
            self.nav.show(&mut ui,self.cam,self.book.current.spec,w,h,false,Some(&self.workshop.sea));
            self.workshop.sea.chart(&mut ui,w,h,self.cam,self.pad.active,(self.clock<self.expiry).then_some(self.notice.as_str()));
            return
        }
        if (self.workshop.open||self.book.current.spec.generator>=10&&!self.show_notes)&&self.menu==Menu::None&&!self.book.busy() {
            if !self.workshop.open {self.nav.show(&mut ui,self.cam,self.book.current.spec,w,h,self.book.transient,None);}
            self.workshop.hud(&mut ui,w,h,self.cam);
            self.workshop.bar(
                &mut ui,
                w,
                h,
                (self.clock < self.expiry).then_some(self.notice.as_str()),
                self.pad.active,self.desk.layout,
                self.book.transient,prompt.as_deref(),self.cam,self.desk.tools.cursor,
            );
            self.desk.recipe_hud(&mut ui,w,h,&self.workshop);
            self.desk.removal_hud(&mut ui,w,h);
            return;
        }
        let depth = (self.cam.sea() - self.cam.eye.y).max(0.);
        let state = if self.paused {
            "Paused".to_owned()
        } else if self.cam.motion.foot {
            if self.cam.eye.y < walking::EYE {
                "Wading".to_owned()
            } else {
                "On foot".to_owned()
            }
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
        ui.label(179., 34., 15., true, 0xf4b952, &state);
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
        if self.book.current.spec.generator >= 10 {
            let x = if w >= 1100. {
                w * 0.5 - 108.
            } else {
                w * 0.5 - 48.
            };
            ui.button(
                x,
                if w < 980. { 74. } else { 25. },
                96.,
                36.,
                "Build   B",
                Action::Build(Build::Toggle),
                false,
            );
        }
        if w >= 1100. {
            ui.button(
                w * 0.5 - 6.,
                25.,
                110.,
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
                0xffdc98,
                "Replay     Shift+B to stop",
            );
        }
        if self.book.current.spec.generator >= 7
            && (self.cam.motion.foot || self.book.current.spec.generator >= 10)
            && self.menu == Menu::None
            && !self.track.recording()
            && self.replay.is_none()
        {
            if let Some(m) =
                atoll::near(self.book.current.spec.seed, self.cam.eye.x, self.cam.eye.z)
            {
                let (u, v) = m.local(self.cam.eye);
                let label = if let Some(s) = temples::nearby(self.cam.eye) {
                    s.name()
                } else if karst::shelter(m, u, v, self.cam.eye.y) > 0.45 {
                    "Limestone caves"
                } else if (u + 29.).hypot(v - 28. * upland::sign(m)) < 8.55 {
                    upland::title(m.id, 2)
                } else if self.book.current.spec.generator >= 11 {
                    upland::district(m,u,v)
                } else if self.book.current.spec.generator >= 8 {
                    upland::zone(m, u, v).kind.name()
                } else {
                    upland::sample(m, u, v).habitat.name()
                };
                let district = (self.book.current.spec.generator >= 10)
                    .then(|| caverns::region(m, u, v, self.cam.eye.y))
                    .flatten();
                if let Some(k) = district {
                    ui.panel(21., h - 115., 340., 35.);
                    ui.label(
                        34.,
                        h - 106.,
                        14.,
                        true,
                        0xffdc98,
                        &format!(
                            "{}    ·    {}",
                            caverns::DISTRICTS[k / 3],
                            caverns::SITES[k]
                        ),
                    );
                } else if self.cam.motion.foot {
                    let district_label=if self.book.current.spec.generator>=11 {format!("{}   ·   {}",upland::province(m,u,v).name(),label)}else{label.into()};
                    let label=district_label.as_str();
                    ui.panel(21., h - 115., 387., 35.);
                    ui.label(34., h - 106., 14., true, 0xffdc98, label);
                }
                if let Some(line) =
                    district.and_then(|site| wildlife::colonies::observe(self.cam, m.id, site))
                {
                    ui.panel(21., h - 155., 355., 36.);
                    ui.label(34., h - 145., 14., true, 0xf3da96, &line);
                } else if let Some((name, mode)) = self.watching_land {
                    ui.panel(21., h - 155., 218., 36.);
                    ui.label(
                        34.,
                        h - 145.,
                        14.,
                        true,
                        0xf3da96,
                        &format!("{name}   ·   {mode}"),
                    );
                }
            }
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
            0xfff1d7,
            if self.cam.motion.foot {
                if w > 1000. {"WASD   Walk      Drag   Look      Shift   Run      Space   Jump      Ctrl   Climb      Shift M   Map"}else{"WASD   Walk      Shift   Run      Space   Jump      Ctrl   Climb"}
            } else if w > 1000. {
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
            } else if self.cam.motion.foot {
                "Jump"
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
            Menu::World | Menu::Map => {}
            Menu::Places if self.book.current.spec.generator >= 10 => {
                let left = (w - 828.) * 0.5;
                let top = y - 445.;
                ui.panel(left, top, 828., 436.);
                let islands = atoll::islands(self.book.current.spec.seed);
                let id = self.selected_island.min(islands.len() - 1);
                let px = left + 16.;
                let py = top + 49.;
                ui.label(
                    px,
                    top + 14.,
                    18.,
                    true,
                    0xfff1d7,
                    &format!("Islands    /    {}", self.book.current.spec.seed),
                );
                ui.label(px + 278., top + 17., 13., true, 0xf4b952, "Select a pin");
                ui.p.image(
                    px * s,
                    py * s,
                    384. * s,
                    272. * s,
                    [0., 0., 1., 1.],
                    rgba(0xffffff, 1.),
                    false,
                );
                let plot = |p: Vec3| (px + 192. + p.x / 1.94, py + 136. + (p.z - 3.) / 1.94);
                let (cx, cy) = plot(self.cam.eye);
                if (px..px + 384.).contains(&cx) && (py..py + 272.).contains(&cy) {
                    ui.p.rect(
                        (cx - 5.) * s,
                        (cy - 5.) * s,
                        10. * s,
                        10. * s,
                        5. * s,
                        rgba(0xffc475, 1.),
                    );
                }
                for m in islands {
                    let (x, z) = plot(m.o);
                    ui.button(
                        x - 15.,
                        z - 15.,
                        30.,
                        30.,
                        &(m.id + 1).to_string(),
                        Action::SelectIsland(m.id),
                        id == m.id,
                    );
                }
                ui.label(
                    px,
                    top + 338.,
                    20.,
                    true,
                    0xffdc98,
                    &format!("Island {}    /    {}", id + 1, islands[id].form().name()),
                );
                ui.label(
                    px,
                    top + 370.,
                    14.,
                    false,
                    0xdfbf95,
                    "Pick a destination to go there.",
                );
                ui.label(
                    px,
                    top + 397.,
                    14.,
                    false,
                    0xdfbf95,
                    "Enter    Next stop      1–8    Ocean      M    Close",
                );
                let x = left + 418.;
                ui.button(
                    x,
                    top + 7.,
                    190.,
                    34.,
                    "Caves",
                    Action::Panel(Menu::Caves(id)),
                    false,
                );
                ui.button(
                    x + 194.,
                    top + 7.,
                    190.,
                    34.,
                    "Land wildlife",
                    Action::Panel(Menu::Herds(id)),
                    true,
                );
                for (i, k) in (14..20).chain(6..14).chain(0..6).chain(20..22).enumerate() {
                    ui.button(
                        x + (i % 2) as f32 * 194.,
                        top + 49. + (i / 2) as f32 * 34.1,
                        190.,
                        30.8,
                        destination(id, k),
                        Action::Island(atoll::stop(id, k)),
                        false,
                    );
                }
            }
            Menu::Places if self.book.current.spec.generator >= 8 => {
                let left = (w - 812.) * 0.5;
                let top = y - 439.;
                ui.panel(left, top, 812., 430.);
                let islands = atoll::islands(self.book.current.spec.seed);
                for (id, m) in islands.iter().enumerate() {
                    let x = left + 14. + id as f32 * 397.;
                    let title = if m.o.x > 0. {
                        "East island"
                    } else {
                        "West island"
                    };
                    let expanded = self.book.current.spec.generator >= 9;
                    if expanded {
                        ui.label(
                            x + 6.,
                            top + 16.,
                            16.,
                            true,
                            0xffdc98,
                            &format!(
                                "{}   ·   {}",
                                if m.o.x > 0. { "East" } else { "West" },
                                m.form().name()
                            ),
                        );
                    } else {
                        ui.label(x + 6., top + 16., 18., true, 0xffdc98, title);
                    }
                    ui.button(
                        x + 191.,
                        top + 8.,
                        188.,
                        33.,
                        "Land wildlife",
                        Action::Panel(Menu::Herds(id)),
                        true,
                    );
                    for k in 0..if expanded { 22 } else { 20 } {
                        let (name, index) = if k >= 20 {
                            (
                                ["Spring steps", "Root grotto"][k - 20],
                                40 + 2 * id + k - 20,
                            )
                        } else if k < 6 {
                            (upland::INLAND[k], 28 + 6 * id + k)
                        } else if k < 14 {
                            (upland::title(id, k - 6), 12 + id * upland::COUNT + k - 6)
                        } else {
                            (atoll::STOPS[k - 14], id * 6 + k - 14)
                        };
                        ui.button(
                            x + (k % 2) as f32 * 193.,
                            top + 47. + (k / 2) as f32 * if expanded { 31.4 } else { 34.6 },
                            187.,
                            if expanded { 28.6 } else { 31. },
                            name,
                            Action::Island(index),
                            false,
                        );
                    }
                }
                ui.label(
                    left + 18.,
                    top + 400.,
                    14.,
                    false,
                    0xdfbf95,
                    "Enter    Next stop         1–8    Ocean views         M    Close",
                );
            }
            Menu::Caves(id) => {
                let left = (w - 714.) * 0.5;
                let top = y - 428.;
                let count = atoll::islands(self.book.current.spec.seed).len();
                ui.panel(left, top, 714., 418.);
                ui.label(
                    left + 18.,
                    top + 16.,
                    18.,
                    true,
                    0xffdc98,
                    &format!("Island {}    /    Caves", id + 1),
                );
                if count > 1 {
                    ui.button(
                        left + 418.,
                        top + 8.,
                        132.,
                        34.,
                        "Next island",
                        Action::Panel(Menu::Caves((id + 1) % count)),
                        false,
                    );
                }
                ui.button(
                    left + 561.,
                    top + 8.,
                    135.,
                    34.,
                    "All places",
                    Action::Panel(Menu::Places),
                    false,
                );
                for j in 0..4 {
                    let row = top + 61. + j as f32 * 89.;
                    ui.label(
                        left + 18.,
                        row,
                        16.,
                        true,
                        if j < 2 { 0xffd88f } else { 0xf4b952 },
                        caverns::DISTRICTS[j],
                    );
                    ui.label(
                        left + 212.,
                        row + 2.,
                        13.,
                        false,
                        0xdfbf95,
                        caverns::NOTES[j],
                    );
                    for a in 0..3 {
                        let k = j * 3 + a;
                        ui.button(
                            left + 18. + 229. * a as f32,
                            row + 28.,
                            219.,
                            38.,
                            caverns::SITES[k],
                            Action::Cavern(id, k),
                            false,
                        );
                    }
                }
            }
            Menu::Herds(id) => {
                let left = (w - 664.) * 0.5;
                let top = y - 438.;
                let isles = atoll::islands(self.book.current.spec.seed);
                ui.panel(left, top, 664., 427.);
                ui.label(
                    left + 21.,
                    top + 17.,
                    18.,
                    true,
                    0xffdc98,
                    &format!(
                        "Island {}    /    {} wildlife",
                        id + 1,
                        isles[id].form().name()
                    ),
                );
                if isles.len() > 1 {
                    ui.button(
                        left + 370.,
                        top + 9.,
                        136.,
                        34.,
                        "Next island",
                        Action::Panel(Menu::Herds((id + 1) % isles.len())),
                        false,
                    );
                }
                ui.button(
                    left + 514.,
                    top + 9.,
                    130.,
                    34.,
                    "All places",
                    Action::Panel(Menu::Places),
                    false,
                );
                for (i, k) in wildlife::KINDS.into_iter().enumerate() {
                    let y = top + 55. + i as f32 * 41.;
                    ui.button(
                        left + 18.,
                        y,
                        146.,
                        36.,
                        k.name(),
                        Action::LandAnimal(id, i),
                        false,
                    );
                    ui.label(left + 181., y + 10., 14., false, 0xdfbf95, k.note());
                }
                ui.label(
                    left + 21.,
                    top + 392.,
                    14.,
                    false,
                    0xffdc98,
                    "Choose an animal to visit. Choose it again to look for another individual.",
                );
            }
            Menu::Places if self.book.current.spec.generator >= 7 => {
                let left = (w - 812.) * 0.5;
                let top = y - 401.;
                ui.panel(left, top, 812., 391.);
                let islands = atoll::islands(self.book.current.spec.seed);
                for (id, m) in islands.iter().enumerate() {
                    let x = left + 14. + id as f32 * 397.;
                    let east = m.o.x > 0.;
                    let heading = if east { "East island" } else { "West island" };
                    ui.label(x + 6., top + 13., 18., true, 0xffdc98, heading);
                    for k in 0..14 {
                        let (name, index) = if k < 8 {
                            (upland::title(id, k), 12 + id * upland::COUNT + k)
                        } else {
                            (atoll::STOPS[k - 8], id * 6 + k - 8)
                        };
                        ui.button(
                            x + (k % 2) as f32 * 193.,
                            top + 46. + (k / 2) as f32 * 42.,
                            187.,
                            38.,
                            name,
                            Action::Island(index),
                            false,
                        );
                    }
                }
                ui.label(
                    left + 20.,
                    top + 352.,
                    14.,
                    false,
                    0xdfbf95,
                    "Enter    Next stop         1–8    Ocean views         M    Close",
                );
            }
            Menu::Places => {
                if self.book.current.spec.generator >= 6 {
                    ui.panel(a - 660., y - 358., 359., 349.);
                    ui.label(
                        a - 640.,
                        y - 342.,
                        15.,
                        true,
                        0xf4b952,
                        "Island routes    ·    Enter to cycle",
                    );
                    for (i, tag) in ["E", "W"].iter().enumerate() {
                        let east = atoll::islands(self.book.current.spec.seed)[0].o.x > 0.;
                        let id = if east { i } else { 1 - i };
                        for (k, name) in atoll::STOPS.iter().enumerate() {
                            ui.button(
                                a - 651. + i as f32 * 173.,
                                y - 304. + k as f32 * 48.,
                                168.,
                                43.,
                                &format!("{tag}  {name}"),
                                Action::Island(id * 6 + k),
                                false,
                            );
                        }
                    }
                }
                ui.panel(a - 292., y - 358., 264., 349.);
                ui.label(a - 272., y - 342., 15., true, 0xf4b952, "Jump to a view");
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
                ui.label(a - 431., top + 17., 19., true, 0xffdc98, "Swimming");
                if w > 931. {
                    let panel = a - 879.;
                    ui.panel(panel, top, 414., 422.);
                    ui.label(
                        panel + 20.,
                        top + 17.,
                        19.,
                        true,
                        0xffdc98,
                        "Xbox controller",
                    );
                    for (i, (k, help)) in [
                        ("Left stick", "Swim"),
                        ("Right stick", "Look around"),
                        ("LT", "Dive in water, parry or guard on land"),
                        ("Menu","Pause and controller settings"),
                        ("Y","Inventory. From Gear, LB opens Food"),
                        ("B / Classic A","Building plans"),
                        ("D-pad, A, B","Select, confirm or go back"),
                        ("LS / LB","Sprint / hold to climb"),
                        ("A / Classic B","Jump, jump again or rise in water"),
                        ("RB / RT","Light / heavy. Swap on Classic or Console 2"),
                        ("View","Hide controls"),
                        ("LB / RB","Tabs on pause and plans"),
                        ("LS / RS","Change snap point in Build"),
                        ("F12", "Dives and wildlife"),
                        ("-  /  =", "Moonveil view or next garden"),
                        ("`  /  '", "Moonveil guide or resident fish"),
                        ("9  /  0", "Sharks or dolphins"),
                    ]
                    .iter()
                    .enumerate()
                    {
                        let yy = top + 54. + i as f32 * 21.4;
                        ui.label(panel + 20., yy, 14., true, 0xf4b952, k);
                        ui.label(panel + 144., yy, 14., false, 0xfff1d7, help);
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
                    ("W A S D", "Swim or walk ashore. Space jumps on land"),
                    ("Drag or arrows", "Look around"),
                    ("Mouse wheel", "Zoom in or out"),
                    ("Space  /  C", "Rise to float or dive below the waves"),
                    ("Shift", "Swim faster or run on land"),
                    (
                        "M  /  Shift M",
                        "Places or map scale. Enter visits next stop",
                    ),
                    ("R  /  Y", "Weather and time / Graphics"),
                    ("F11  /  P", "Full screen or pause"),
                    ("H  /  F1", "Hide the dock or show controls"),
                    ("V  /  Shift+B", "Record or replay    B opens Build"),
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
                        0xf4b952,
                        k,
                    );
                    ui.label(
                        a - 298.,
                        top + 46. + 18.0 * i as f32,
                        14.,
                        false,
                        0xfff1d7,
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
            self.nav.show(
                &mut ui,
                self.cam,
                self.book.current.spec,
                w,
                h,
                self.book.transient,
                None,
            );
            if self.show_notes && self.book.current.spec.generator >= 5 {
                let y = if self.book.transient && w < 1110. {
                    225.
                } else {
                    125.
                };
                let lines = shoal::memory::field(self.cam, &mut self.focus_key);
                ui.panel(21., y, 407., 99.);
                ui.label(35., y + 9., 15., true, 0xf4b952, &lines[0]);
                ui.label(35., y + 35., 15., true, 0xfff1d7, &lines[1]);
                ui.label(35., y + 57., 14., false, 0xdfbf95, &lines[2]);
                ui.label(
                    35.,
                    y + 78.,
                    12.,
                    false,
                    0xdfbf95,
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
fn destination(id: usize, k: usize) -> &'static str {
    match k {
        0..=5 => atoll::STOPS[k],
        6..=13 => upland::title(id, k - 6),
        14..=19 => upland::INLAND[k - 14],
        _ => ["Spring steps", "Root grotto"][k - 20],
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
            .wood(s * x, s * y, w * s, h * s, 5. * s, rgba(0x351d12, 0.96));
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
                0xffdc98
            } else {
                0xf4b952
            }
        } else if hover {
            0x86522a
        } else {
            0x58311d
        };
        self.p.wood(
            hit.x,
            hit.y,
            hit.w,
            hit.h,
            s * 4.,
            rgba(bg, if on { 1. } else { 0.94 }),
        );
        let tw = self.p.measure(14. * s, true, txt) / s;
        self.label(
            x + (w - tw) * 0.5,
            y + (h - 17.) * 0.5,
            14.,
            true,
            if on { 0x1f1009 } else { 0xfff1d7 },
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
            .with_title("Moonveil   /   Shoals 40")
            .with_visible(false)
            .with_active(!smoke)
            .with_inner_size(winit::dpi::PhysicalSize::new(1920u32, 1080u32))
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
        // Choose the first view for a new world. Keep both the saved camera
        // and home on return, including when launched by a world shortcut.
        let first_beach = pilot.book.start_on_beach;
        let first_pacific = pilot.book.current.updated == 0
            && pilot.book.current.spec.generator >= 5
            && std::env::args().any(|a| a == "--first-pacific");
        let first_ruins = pilot.book.current.updated == 0
            && pilot.book.current.spec.generator >= 5
            && std::env::args().any(|a| a == "--first-ruins");
        let first_moon = !first_beach && pilot.book.current.updated == 0
            && pilot.book.current.spec.generator >= 5
            && (std::env::args().len() == 1 || std::env::args().any(|s| s == "--first-moonveil"));
        let first_abyss = pilot.book.current.updated == 0
            && pilot.book.current.spec.generator >= 5
            && std::env::args().any(|s| s == "--first-abyss");
        let first_ember = pilot.book.current.updated == 0
            && pilot.book.current.spec.generator >= 5
            && std::env::args().any(|s| s == "--first-ember");
        let landing = !first_beach && pilot.book.current.updated == 0
            && pilot.book.current.spec.generator >= 10
            && (std::env::args_os().len() == 1 || std::env::args().any(|s| matches!(s.as_str(),"--first-workshop"|"--first-town")));
        if landing {
            let site = (pilot.book.current.spec.generator>=12&&(std::env::args_os().len()==1 || std::env::args().any(|s|s=="--first-town")))
                .then(||{
                    walking::home(pilot.book.current.cam)
                        .or_else(||borough::district_visit(pilot.book.current.cam,0).map(|v|v.0))
                }).flatten()
                .or_else(||workshop::shore(pilot.book.current.cam))
                .unwrap_or_else(|| atoll::view(pilot.book.current.cam, 0));
            render.ensure(site)?;
            pilot.book.current.cam = site;
            pilot.book.current.home = site;
            pilot.book.current.drift = false;
        } else if pilot.book.current.updated == 0
            && pilot.book.current.spec.generator >= 6
            && std::env::args().any(|s| s == "--first-island" || s == "--first-upland")
        {
            let start = if pilot.book.current.spec.generator >= 7
                && std::env::args().any(|s| s == "--first-upland")
            {
                atoll::stop(0, 7)
            } else {
                0
            };
            let view = atoll::view(pilot.book.current.cam, start);
            render.ensure(view)?;
            pilot.book.current.cam = view;
            pilot.book.current.home = view;
            pilot.book.current.drift = false;
            pilot.island_stop = start + 1;
        } else if first_moon {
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
            && !first_beach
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
        pilot.workshop.load(&pilot.book.current.settlement);
        render.sync_site(true);
        pilot.land_on_beach(&mut render)?;
        pilot.restore(&render.blocks)?;
        if awakening::in_pod(pilot.cam){
            pilot.workshop.camp.first = true;
            pilot.tell("E or X   Release the catch. Swim toward the seam of light.".into());
            pilot.expiry=pilot.clock+12.;
        }
        if landing {
            pilot.workshop.choose(5,pilot.cam);
            pilot.tell("Hold LB or Ctrl to climb. Tap Jump on the wall to lunge.".into());
            pilot.expiry = pilot.clock + 11.;
        }
        if std::env::args().any(|s| s == "--first-island" || s == "--first-upland")
            && pilot.book.current.spec.generator >= 6
            && pilot.book.current.updated == 0
        {
            pilot.tell("WASD    Walk or swim       Space    Jump or rise       C    Dive       M    Places and wildlife".into());
            pilot.expiry = pilot.clock + 13.;
        } else if first_moon {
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
            && !first_beach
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
        if let Some((id, k)) = self.ctrl.land_scout.take() {
            if self.ctrl.book.current.spec.generator >= 8 {
                if let Some((view, notice)) =
                    self.render.land_animals().approach(self.ctrl.cam, k, id)
                {
                    self.ctrl.travel(view);
                    self.ctrl.closeup = true;
                    self.ctrl.tell(notice);
                    self.render.history_reset();
                } else {
                    self.ctrl
                        .tell("No clear view right now. Try the other island.".into());
                }
            }
        }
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
            self.ctrl.shown()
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
            let action = std::mem::take(&mut self.ctrl.workshop.sound);
            if play && action != 0 {
                self.sound.strike(action);
            }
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
        self.ctrl.watching_land = if self.ctrl.cam.motion.foot
            && self.ctrl.menu == Menu::None
            && self.ctrl.hud
            && self.ctrl.book.current.spec.generator >= 8
        {
            self.render.land_animals().observe(self.ctrl.cam)
        } else {
            None
        };
        self.ctrl.update_tools(&mut self.render, shown, ready);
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
        self.ctrl.desk.right_down=None;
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
                c.desk.tools.cancel_removal();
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
                    if c.desk.lettering.is_some() {
                        if event.state.is_pressed() && (!event.repeat || k==K::Backspace) {
                            c.letter_key(k,event.text.as_deref())
                        } else if !event.state.is_pressed(){c.keys.remove(&k);}
                    } else if c.menu == Menu::World && event.state.is_pressed() {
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
            WindowEvent::MouseInput{state,button:MouseButton::Middle,..}=>{
                if state==ElementState::Pressed && !self.render.waiting { c.removal_input(true,true,false,Instant::now()); }
                else {c.desk.tools.cancel_removal()}
            }
            WindowEvent::MouseInput {
                state,
                button: button @ (MouseButton::Left | MouseButton::Right),
                ..
            } => {
                if state == ElementState::Pressed {
                    if c.menu == Menu::Map {
                        c.pad.active=false;
                        if button==MouseButton::Right { c.close_map(); }
                        else { c.map_press(false, Instant::now()); }
                    } else if let Some(a) = c.hit() {
                        if button == MouseButton::Left {
                            c.action(a, &self.w);
                        }
                    } else if c.desk.sheet==Some(dashboard::Sheet::Plans) && button==MouseButton::Right {
                        c.drag=true;
                        c.desk.right_down=Some(c.cursor);
                    } else if c.desk.sheet.is_some() {
                        if button==MouseButton::Right{c.desk_action(dashboard::Cmd::Back,&self.w)}
                    } else if c.workshop.sea.sailing() && c.menu==Menu::None && button==MouseButton::Left && !c.paused && !self.render.waiting {
                        c.sea_action(K::KeyF);
                    } else if c.workshop.open
                        && c.menu == Menu::None
                        && button == MouseButton::Left
                        && !self.render.waiting
                        && !c.paused
                    {
                        if c.workshop.tool==9 {c.tell("Hold middle mouse to remove".into())}
                        else if !c.desk.tools.removing() {c.build_action(Build::Use);}
                    } else {
                        c.stop_replay();
                        c.menu = Menu::None;
                        if button==MouseButton::Right && c.workshop.open {c.desk.right_down=Some(c.cursor)}
                        c.drag = true;
                    }
                } else {
                    if button==MouseButton::Right && c.desk.right_down.take().is_some_and(|start|start.distance(c.cursor)<4.) && c.workshop.open && c.drag && !c.paused {
                        c.desk_action(if c.desk.sheet==Some(dashboard::Sheet::Plans){dashboard::Cmd::Back}else{dashboard::Cmd::Plans},&self.w)
                    }
                    c.drag = false;
                    self.w.set_cursor(CursorIcon::Default);
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                c.stop_replay();
                if matches!(c.menu, Menu::World | Menu::Map) || c.book.busy() {
                    return Ok(());
                }
                let amount = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(q) => q.y as f32 / 48.,
                };
                if c.desk.sheet==Some(dashboard::Sheet::Plans){c.workshop.turn=(c.workshop.turn+if amount>0.{1}else{3})%4}
                else if c.desk.sheet.is_some(){c.desk.cycle(if amount>0.{-1}else{1});}
                else if c.workshop.open&&c.menu==Menu::None{c.build_action(if amount>0.{Build::Turn}else{Build::Reverse})}
                else {c.closeup = false;
                c.cam.fov = (c.cam.fov - amount * 3.5).clamp(28., 92.);}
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
        if std::env::args().any(|x|x=="--awakening"){return self.check_cradle_keys()}
        if std::env::args().any(|x|x=="--workshop-smoke"){return self.check_build_keys()}
        use K::*;
        if std::env::args().any(|a| a == "--shore-check") {
            if std::env::var_os("MOONVEIL_WORLD_DIR").is_none() {
                return Err("Use an isolated test folder".into());
            }
            let ctrl = &mut self.ctrl;
            let start = ctrl.cam;
            if !start.motion.foot || !world::can_swim(start, &self.render.blocks) {
                return Err(format!("Unsafe initial quay at {:?}", start.eye));
            }
            ctrl.key(KeyM, true, &self.w);
            ctrl.key(KeyM, false, &self.w);
            let n = atoll::islands(world::active().seed).len();
            let mut seen = std::collections::BTreeSet::new();
            for id in 0..if world::active().generator >= 10 {
                n
            } else {
                1
            } {
                ctrl.draw(&mut self.render.painter, 1280., 720.);
                if world::active().generator >= 10 {
                    let a = ctrl
                        .hits
                        .iter()
                        .find(|h| matches!(h.a,Action::SelectIsland(i) if i==id))
                        .ok_or("Missing island pin")?
                        .a;
                    ctrl.action(a, &self.w);
                    ctrl.draw(&mut self.render.painter, 1024., 576.);
                }
                for h in &ctrl.hits {
                    if let Action::Island(i) = h.a {
                        if world::active().generator >= 10 && atoll::decode(i).0 != id {
                            return Err("Pin selected the wrong island".into());
                        }
                        seen.insert(i);
                    }
                }
            }
            if !seen.into_iter().eq(0..atoll::stops()) {
                return Err("Island destinations missing from Places".into());
            }
            if world::active().generator >= 8 {
                for id in 0..n {
                    if world::active().generator >= 10 {
                        ctrl.menu = Menu::Places;
                        ctrl.selected_island = id;
                        ctrl.draw(&mut self.render.painter, 1024., 576.);
                        let trigger = ctrl
                            .hits
                            .iter()
                            .find(|h| matches!(h.a,Action::Panel(Menu::Caves(i)) if i==id))
                            .ok_or("Caves button missing")?
                            .a;
                        ctrl.action(trigger, &self.w);
                        ctrl.draw(&mut self.render.painter, 1024., 576.);
                        let tours: Vec<_> = ctrl
                            .hits
                            .iter()
                            .filter_map(|h| match h.a {
                                Action::Cavern(i, k) if i == id => Some(k),
                                _ => None,
                            })
                            .collect();
                        if tours.len() != 12 {
                            return Err("Cave list incomplete".into());
                        }
                        for k in tours {
                            ctrl.action(Action::Cavern(id, k), &self.w);
                            if !world::can_swim(ctrl.cam, &self.render.blocks) {
                                return Err(format!("Cavern travel {id}/{k} failed"));
                            }
                        }
                        ctrl.remember();
                        let dive = library::roundtrip(&ctrl.book.current)?;
                        if dive.cam.motion.foot || dive.cam.eye.distance(ctrl.cam.eye) > 0.001 {
                            return Err(format!("Submerged cave save failed on island {id}"));
                        }
                        ctrl.travel(start);
                        eprintln!("Island {id} cave menu and 12 visits passed");
                    }
                    ctrl.action(Action::Panel(Menu::Herds(id)), &self.w);
                    ctrl.draw(&mut self.render.painter, 1024., 576.);
                    if ctrl
                        .hits
                        .iter()
                        .filter(|hit| matches!(hit.a, Action::LandAnimal(_, _)))
                        .count()
                        != 8
                    {
                        return Err("Land wildlife list missing".into());
                    }
                    for k in 0..8 {
                        let (pose, _) = self
                            .render
                            .land_animals()
                            .approach(start, k, id)
                            .ok_or("Wildlife could not be sighted")?;
                        if !world::can_swim(pose, &self.render.blocks) {
                            return Err("Invalid sighting".into());
                        }
                    }
                }
                eprintln!("Land wildlife menus and {} live approaches passed", 8 * n);
                if world::active().generator >= 9 {
                    wildlife::memory::verify(&ctrl.book.current.id, ctrl.book.current.spec)?;
                }
                if world::active().generator >= 11 {
                    wildlife::colonies::verify(&ctrl.book.current)?;
                }
            }
            ctrl.remember();
            let saved = library::roundtrip(&ctrl.book.current)?;
            if !saved.cam.motion.foot || saved.cam.eye.distance(start.eye) > 0.001 {
                return Err("Land stance lost on save".into());
            }
            if std::env::args().any(|s| s == "--first-upland") {
                if ctrl
                    .cam
                    .eye
                    .distance(atoll::view(start, atoll::stop(0, 7)).eye)
                    > 0.05
                {
                    return Err(format!("Incorrect landing point {:?}", ctrl.cam.eye));
                }
                ctrl.action(Action::Island(0), &self.w);
                self.render.ensure(ctrl.cam)?;
                eprintln!("Meadow start, screen controls and on-foot save passed");
            }
            let start = ctrl.cam;
            ctrl.key(KeyW, true, &self.w);
            let mut apex = start.eye.y;
            for n in 0..164 {
                if n == 20 {
                    ctrl.key(Space, true, &self.w);
                }
                if n == 30 {
                    ctrl.key(Space, false, &self.w);
                }
                if n == 110 {
                    ctrl.key(KeyC, true, &self.w);
                }
                ctrl.tick(1. / 60., &self.render.blocks);
                apex = apex.max(ctrl.cam.eye.y);
            }
            ctrl.key(KeyW, false, &self.w);
            ctrl.key(KeyC, false, &self.w);
            if apex < start.eye.y + 0.32 || ctrl.cam.motion.foot || ctrl.cam.eye.y > -0.5 {
                return Err(format!(
                    "Dive failed from {:?} peak {apex} end {:?}",
                    start.eye, ctrl.cam.eye
                ));
            }
            eprintln!(
                "Quay saved and restored. Jump apex {apex:.2}, dive depth {:.2}",
                -ctrl.cam.eye.y
            );
            for i in 1..=atoll::stops() {
                ctrl.key(Enter, true, &self.w);
                ctrl.key(Enter, false, &self.w);
                self.render.ensure(ctrl.cam)?;
                if !world::can_swim(ctrl.cam, &self.render.blocks)
                    || ctrl
                        .cam
                        .eye
                        .distance(atoll::view(start, i % atoll::stops()).eye)
                        > 0.9
                {
                    return Err(format!("Travel failed at stop {i} {:?}", ctrl.cam.eye));
                }
            }
            eprintln!(
                "All {} island stops passed with keyboard travel",
                atoll::stops()
            );
            self.frame()?;
            return Ok(());
        }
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
        let lagoon_check = std::env::args().any(|a| a == "--lagoon-check");
        if std::env::args().any(|a| a == "--first-lagoon") && (5..13).contains(&world::active().generator) {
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
        if lagoon_check || (world::active().generator >= 13
            && std::env::args().any(|a| a == "--first-lagoon" || a == "--new-lagoon"))
        {
            let start = self.ctrl.cam;
            let cay = terrain::lagoon::CENTRE;
            if !start.motion.foot || start.eye.distance(cay) > 14. || !walking::valid(start)
                || self.ctrl.book.current.home.eye.distance(start.eye) > 0.01 {
                return Err(format!("Unsafe lagoon landing at {:?}", start.eye));
            }
            self.ctrl.key(KeyW, true, &self.w);
            for _ in 0..960 {
                self.ctrl.tick(1. / 60., &self.render.blocks);
                if self.ctrl.cam.eye.x <= cay.x - 19. {
                    break;
                }
            }
            self.ctrl.key(KeyW, false, &self.w);
            let exit = self.ctrl.cam;
            if exit.motion.foot || exit.eye.x > cay.x - 19. || !world::can_swim(exit, &self.render.blocks) {
                return Err(format!("Lagoon passage blocked at {:?}", exit.eye));
            }
            eprintln!("Walked from {:?} and swam out at {:?}", start.eye, exit.eye);
            if lagoon_check {
                return Ok(());
            }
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
            if s.ctrl.desk.exit {el.exit();return}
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
