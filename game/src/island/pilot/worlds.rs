use super::*;
use crate::island::{
    library::{self, Save},
    world::{self, Spec, DEFAULT, LEGACY, MAP_H, MAP_W},
};
use std::thread::JoinHandle;
mod navigation;
// Keep all eight recorded dive addresses intact. The beach is an extra
// choice in Create, not a replacement for the original bay waypoint.
const BEACH: usize = PLACES.len();

fn start_view(spec: Spec, place: usize) -> Camera {
    if place == BEACH {
        terrain::lagoon::preview(spec.seed, spec.start(0))
    } else {
        spec.start(place)
    }
}

fn lagoon_start(args: &[String], test: bool) -> bool {
    if args.iter().any(|s| s == "--first-lagoon" || s == "--awakening") {
        return true;
    }
    if args.iter().any(|s| s.starts_with("--first-") && s != "--first-seed") {
        return false;
    }
    !test || args.iter().any(|s| s == "--new-lagoon")
}

fn unused_seed(mut seed: u64, existing: &[Save]) -> u64 {
    while existing.iter().any(|s| s.spec.seed == seed) {
        seed = seed.wrapping_add(1);
    }
    seed
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Launch<'a> {
    Preview(Spec),
    Open(&'a str),
    Fresh,
    Resume,
}

fn launch(args: &[String]) -> Launch<'_> {
    if let Some(spec) = world::spec_from(args) {
        Launch::Preview(spec)
    } else if let Some(pair) = args.windows(2).find(|a| a[0] == "--open-world") {
        Launch::Open(&pair[1])
    } else if args.iter().any(|s| s == "--new-lagoon" || s == "--awakening") {
        Launch::Fresh
    } else {
        Launch::Resume
    }
}

#[cfg(test)]
mod lagoon_tests {
    use super::*;

    fn args(s: &str) -> Vec<String> {
        s.split_ascii_whitespace().map(String::from).collect()
    }

    #[test]
    fn lagoon_launcher_honours_explicit_seeds_saves_and_other_landings() {
        assert_eq!(launch(&args("game")), Launch::Resume);
        assert_eq!(launch(&args("game --new-lagoon")), Launch::Fresh);
        assert_eq!(launch(&args("game --new-lagoon --open-world abc")), Launch::Open("abc"));
        let seed = args("game --new-lagoon --seed 81");
        assert_eq!(launch(&seed), Launch::Preview(Spec { seed: 81, ..DEFAULT }));
        assert!(lagoon_start(&seed, false));
        assert_eq!(launch(&args("game --seed 81 --v12")), Launch::Preview(Spec { seed: 81, ..world::V12 }));
        assert!(lagoon_start(&args("game --seed 81 --first-lagoon"), true));
        for entry in ["--first-workshop", "--first-town", "--first-pacific", "--first-island"] {
            let args = args(&format!("game --seed 81 {entry}"));
            assert!(!lagoon_start(&args, false));
            assert_eq!(launch(&args), Launch::Preview(Spec { seed: 81, ..DEFAULT }));
        }
    }

    #[test]
    fn awakening_is_opt_in_and_keeps_resume_priority() {
        assert_eq!(launch(&args("game --awakening")), Launch::Fresh);
        assert_eq!(launch(&args("game --awakening --open-world reef")), Launch::Open("reef"));
        assert_eq!(launch(&args("game --awakening --seed 128")), Launch::Preview(Spec{seed:128,..world::AWAKENING}));
        let review=args("game --awakening --island-review");
        assert_eq!(launch(&review),launch(&review));
        assert!(matches!(launch(&review), Launch::Preview(Spec{generator:15,..})));
        assert_eq!(DEFAULT.generator,14);
    }

    #[test]
    fn lagoon_fresh_roll_skips_used_seeds_and_keeps_both_generations_loadable() {
        let seed = world::roll();
        let mut old = make(Spec { seed, ..world::V12 }, 3, "Old coast");
        old.home = old.spec.start(5);
        let new = make(Spec { seed: seed + 1, ..DEFAULT }, BEACH, "New beach");
        let worlds = [old, new];
        assert_eq!(unused_seed(seed, &worlds), seed + 2);
        for (i, saved) in worlds.iter().enumerate() {
            let reopened = library::roundtrip(saved).unwrap();
            assert_eq!(reopened.spec, saved.spec);
            assert_eq!(reopened.cam.eye, saved.cam.eye);
            assert_eq!(reopened.home.eye, saved.home.eye);
            assert_eq!(reopened.cam.motion.foot, i == 1);
            assert_eq!(reopened.home.motion.foot, i == 1);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Tab {
    Library,
    Create,
    Views,
    Atlas,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Field {
    Seed,
    Name,
    View,
}
#[derive(Clone, Copy)]
pub(super) enum Cmd {
    Tab(Tab),
    Wide,
    Garden(usize),
    Basin(usize),
    Volcano(usize),
    District(usize),
    PacificBank(Vec3, usize),
    Locate(usize),
    Dive,
    Guide,
    Focus(Field),
    Back,
    Roll,
    Terrain,
    Start,
    Legacy,
    Choice(usize),
    Select(usize),
    Page(i32),
    Visit(usize),
    Restore,
    Keep,
    Discard,
    Save,
    Favorite,
    Copy,
    SetHome,
    Home,
    Drift,
    Add,
    Test,
    Original,
    Create,
    Close,
    Noop,
}
type Job = JoinHandle<Result<[Mesh; 3], String>>;
struct Switch {
    save: Save,
    trial: bool,
    back: bool,
    job: Option<Job>,
    upgrade: bool,
}
pub(super) struct Book {
    pub(super) current: Save,
    previous: Option<Save>,
    others: Vec<Save>,
    pub(super) transient: bool,
    pending: Option<Switch>,
    tab: Tab,
    page: usize,
    selected: usize,
    focus: Option<Field>,
    select_all: bool,
    seed: String,
    title: String,
    view: String,
    shape: u32,
    place: usize,
    legacy: Option<String>,
    upgrade: Option<String>,
    chart: Option<(Spec, bool)>,
    wide: bool,
    place_pin: usize,
    pub(super) course: Option<usize>,
    pub(super) traverse: Vec<(Vec3, &'static str)>,
    label_id: Option<usize>,
    stamp: f32,
    ready: bool,
    pub(super) diagnostics: bool,
    activity: Option<JoinHandle<u32>>,
    count: Option<u32>,
    pub(super) demo: bool,
    pub(super) start_on_beach: bool,
}
fn make(s: Spec, place: usize, name: &str) -> Save {
    library::new(
        s,
        if name.trim().is_empty() {
            s.title()
        } else {
            name.trim().to_string()
        },
        start_view(s, place),
    )
}
fn summary_line(s: &Save) -> String {
    format!(
        "{}    /    {}    /    v{}.{}",
        s.spec.seed,
        world::SHAPES[s.spec.relief as usize],
        s.spec.generator,
        s.spec.revision
    )
}
fn name(t: &str, max: usize) -> String {
    let mut a = t.chars().take(max).collect::<String>();
    if t.chars().count() > max {
        a.push('…');
    }
    a
}
impl Book {
    pub(super) fn init() -> Self {
        let spec = world::active();
        Self {
            current: make(spec, 0, ""),
            previous: None,
            others: Vec::new(),
            transient: false,
            pending: None,
            tab: Tab::Library,
            page: 0,
            selected: 0,
            focus: None,
            select_all: false,
            seed: "81".into(),
            title: String::new(),
            view: String::new(),
            shape: 1,
            place: BEACH,
            legacy: None,
            upgrade: None,
            chart: None,
            wide: false,
            place_pin: 0,
            course: None,
            traverse: Vec::new(),
            label_id: None,
            stamp: 0.,
            ready: false,
            diagnostics: true,
            activity: None,
            count: None,
            demo: false,
            start_on_beach: false,
        }
    }
    fn activity(&mut self) {
        if self.diagnostics {
            return;
        }
        self.count = None;
        let demo = self.demo;
        let seed = world::key(self.current.spec.seed, world::DEMO, 0, 0, 0);
        // Aggregate only, never serialized. A load is a new sample even for two
        // saves with identical geography. Live processes cannot change the coast.
        self.activity = Some(std::thread::spawn(move || {
            if demo {
                crate::sys::demo::Demo::new(seed).step(1.).proc_count
            } else {
                crate::sys::procs::Sampler::new().sample().proc_count
            }
        }));
    }
    fn draft(&self) -> Option<Spec> {
        if self.seed.is_empty() || !self.seed.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        Some(Spec {
            seed: self.seed.parse().ok()?,
            relief: self.shape,
            ..DEFAULT
        })
    }
    fn refresh(&mut self) -> Result<(), String> {
        if !self.diagnostics || std::env::var_os("MOONVEIL_WORLD_DIR").is_some() {
            self.others = library::list()?;
        }
        self.selected = self
            .others
            .iter()
            .position(|s| s.id == self.current.id)
            .unwrap_or(0);
        self.page = self.selected / 5;
        Ok(())
    }
    fn selected(&self) -> &Save {
        self.others.get(self.selected).unwrap_or(&self.current)
    }
    pub(super) fn busy(&self) -> bool {
        self.pending.is_some()
    }
    fn push(&mut self, save: Save, trial: bool, back: bool, upgrade: bool) {
        self.pending = Some(Switch {
            save,
            trial,
            back,
            job: None,
            upgrade,
        });
        self.focus = None;
    }
    fn field_mut(&mut self, f: Field) -> &mut String {
        match f {
            Field::Seed => &mut self.seed,
            Field::Name => &mut self.title,
            Field::View => &mut self.view,
        }
    }
    fn spec(&self) -> Spec {
        match self.tab {
            Tab::Create => self.draft().unwrap_or(self.current.spec),
            Tab::Library => self.selected().spec,
            Tab::Views | Tab::Atlas => self.current.spec,
        }
    }
    pub(super) fn upload(&mut self, r: &mut Render, places: bool) {
        let spec = if places {
            self.current.spec
        } else {
            self.spec()
        };
        let detail = !places && self.tab == Tab::Atlas;
        if self.chart == Some((spec, detail)) {
            return;
        }
        let pixels = if detail {
            navigation::chart_sea(self.wide)
        } else {
            chart(spec)
        };
        gfx::write_rgba8(&r.gpu.queue, &r.chart, 0, 0, 0, MAP_W, MAP_H, &pixels);
        self.chart = Some((spec, detail));
    }
    fn focus(&mut self, field: Field) {
        self.focus = Some(field);
        self.select_all = true;
    }
}
impl Pilot {
    pub(super) fn setup(&mut self, smoke: bool) -> Result<(), String> {
        let b = &mut self.book;
        let args: Vec<_> = std::env::args().collect();
        let test = smoke || args.iter().any(|s| s.ends_with(".mvisland"));
        b.diagnostics = test;
        b.demo = args.iter().any(|s| s == "--demo");
        let source = launch(&args);
        let reopen = smoke
            && args.iter().any(|a| a == "--recall-check")
            && std::env::var_os("MOONVEIL_WORLD_DIR").is_some();
        let resume = match source {
            _ if test && !reopen => None,
            Launch::Open(id) => Some(id.to_owned()),
            Launch::Resume => library::recent(),
            Launch::Preview(_) | Launch::Fresh => None,
        };
        let mut warning = None;
        if let Some(id) = resume {
            match library::load(&id) {
                Ok(s) => b.current = s,
                Err(e) => {
                    if matches!(source, Launch::Open(_)) {
                        return Err(e);
                    }
                    warning = Some(
                        "Could not reopen the last save. Its files are unchanged.".to_string(),
                    );
                    b.current = library::list()?
                        .into_iter()
                        .max_by_key(|s| s.updated)
                        .unwrap_or_else(|| {
                            b.start_on_beach = true;
                            make(DEFAULT, BEACH, "Moonveil")
                        });
                }
            }
        } else {
            // --seed is for transient previews. A launcher can instead suggest a
            // first world, keeping the usual save and resume behavior after that.
            let first = args
                .windows(2)
                .find(|a| a[0] == "--first-seed")
                .and_then(|a| a[1].parse::<u64>().ok());
            let seed = if let Some(seed) = first {
                seed
            } else if source == Launch::Fresh {
                let roll = world::roll();
                if test { roll } else { unused_seed(roll, &library::list()?) }
            } else if args.len() == 1 {
                693417
            } else {
                DEFAULT.seed
            };
            let spec = match source {
                Launch::Preview(spec) => spec,
                Launch::Fresh if args.iter().any(|a| a == "--awakening") => Spec {seed, ..world::AWAKENING},
                _ => Spec { seed, ..DEFAULT },
            };
            b.start_on_beach = spec.generator >= 13 && lagoon_start(&args, test);
            b.current = make(
                spec,
                if b.start_on_beach { BEACH } else { 0 },
                if spec == DEFAULT {
                    "Moonveil Shoals 45"
                } else {
                    ""
                },
            );
            if !test && matches!(source, Launch::Preview(_)) {
                b.transient = true;
                b.previous = library::recent().and_then(|id| library::load(&id).ok());
            }
        }
        if !test {
            b.legacy = library::legacy();
        }
        world::activate(b.current.spec);
        if let Some(note) = warning {
            self.tell(note);
        }
        Ok(())
    }
    pub(super) fn land_on_beach(&mut self, render: &mut Render) -> Result<(), String> {
        if self.book.start_on_beach {
            let save = &mut self.book.current;
            let site = if save.spec.generator == world::AWAKENING.generator {
                awakening::arrival(save.cam)
            } else {
                terrain::lagoon::arrival(save.cam).ok_or("Could not find clear sand on the lagoon beach")?
            };
            render.ensure(site)?;
            save.cam = site;
            save.home = site;
            save.drift = false;
            self.book.start_on_beach = false;
        }
        Ok(())
    }
    pub(super) fn remember(&mut self) {
        let current = &mut self.book.current;
        if self.replay.is_some() {
            return;
        }
        current.cam = self.cam;
        current.weather_clock = self.weather_clock;
        current.rain = self.rain;
        current.light = self.light;
        let bin = world::cell(self.cam.eye);
        if current.explored.last() != Some(&bin) && !current.explored.contains(&bin) {
            current.explored.push(bin);
        }
    }
    pub(super) fn persist(&mut self) -> Result<(), String> {
        if self.book.diagnostics || !self.book.ready || self.book.transient || self.book.busy() {
            return Ok(());
        }
        self.write_current_world()
    }
    pub(super) fn write_current_world(&mut self) -> Result<(), String> {
        self.remember();
        if let Some(v) = shoal::memory::snapshot(&self.book.current.id) {
            self.book.current.wildlife = v;
        }
        if let Some(v) = super::super::wildlife::memory::snapshot(&self.book.current.id) {
            self.book.current.herds = v;
        }
        if let Some(v) = super::super::wildlife::colonies::snapshot(&self.book.current.id) {
            self.book.current.colonies = v;
        }
        self.book.current.settlement = self.workshop.save();
        library::write(&mut self.book.current)?;
        self.book.stamp = self.clock;
        library::mark_recent(&self.book.current.id)
    }
    pub(super) fn save_now(&mut self) {
        if let Err(e) = self.persist() {
            self.tell(format!("Save failed   {}", name(&e, 58)));
        }
    }
    pub(super) fn restore(&mut self, blocks: &[(Vec3, f32)]) -> Result<(), String> {
        self.recent_foragers.clear();
        self.focus_key = None;
        let b = &mut self.book;
        let s = &mut b.current;
        shoal::memory::restore(&s.id, s.spec.seed, &s.wildlife);
        super::super::wildlife::memory::restore(&s.id, s.spec, &s.herds);
        super::super::wildlife::colonies::restore(&s.id, s.spec, &s.colonies);
        let mut moved = world::recover(&mut s.cam, blocks) as usize;
        moved += world::recover(&mut s.home, blocks) as usize;
        for (_, v) in &mut s.views {
            moved += world::recover(v, blocks) as usize;
        }
        self.cam = s.cam;
        if s.settlement.get("v").and_then(|x|x.as_u64()).unwrap_or(0)<2 && s.spec.generator>=10 && !self.cam.sky.locked {self.cam.sky.clock=1;}
        weather::restore(&mut self.cam, s.spec, s.rain, s.weather_clock);
        self.workshop.sea.fleet.resume(&mut self.cam);
        if self.workshop.sea.sailing(){self.workshop.open=false;s.drift=false;}
        if s.spec.generator >= 5 && s.updated == 0 && !s.cam.sky.active() {
            self.cam.sky.clock = 1;
        }
        self.activity = Default::default();
        self.weather_clock = s.weather_clock;
        self.rain = s.rain;
        self.light = s.light;
        self.vel = Vec3::ZERO;
        self.climb = 0;
        self.keys.clear();
        self.drag = false;
        self.paused = false;
        b.course = None;
        b.traverse.clear();
        self.pacific_stop = 0;
        self.ruin_stop = 0;
        self.moon_stop = 0;
        self.abyss_stop = 0;
        self.coral_seen.clear();
        self.pursuit = None;
        self.neighborhood = false;
        self.look_shoal = false;
        self.previous_shoal = None;
        self.pad.release();
        self.ember_stop = 0;
        self.scout = None;
        self.watching = None;
        self.refocus = None;
        b.label_id = None;
        b.wide = false;
        b.place_pin = 0;
        b.ready = true;
        b.activity();
        if moved > 0 {
            self.tell(format!("Moved {moved} saved positions into clear water"));
        }
        if !self.book.diagnostics && !self.book.transient {
            // Don't rotate a repaired backup until the first real change.
            if self.book.current.updated == 0 || library::imported(&self.book.current.id) {
                self.persist()?;
            } else {
                library::mark_recent(&self.book.current.id)?;
            }
        }
        Ok(())
    }
    pub(super) fn work(&mut self, r: &mut Render) -> Result<(), String> {
        if self.book.activity.as_ref().is_some_and(|j| j.is_finished()) {
            self.book.count = self.book.activity.take().and_then(|j| j.join().ok());
        }
        if let Some(p) = self.book.pending.as_mut() {
            if p.save.spec != self.book.current.spec {
                if p.job.is_none() {
                    r.stop_stream();
                    world::activate(p.save.spec);
                    p.job = Some(Render::spawn_meshes());
                    return Ok(());
                }
                if !p.job.as_ref().unwrap().is_finished() {
                    return Ok(());
                }
                let meshes = p
                    .job
                    .take()
                    .unwrap()
                    .join()
                    .map_err(|_| "Generation stopped")??;
                r.replace_meshes(meshes, p.save.cam)?;
            }
            let mut p = self.book.pending.take().unwrap();
            if p.trial && !self.book.transient {
                self.book.previous = Some(self.book.current.clone());
            }
            if !p.trial {
                self.book.previous = None;
            }
            self.book.upgrade = None;
            if p.upgrade {
                let mut shifted = Vec::new();
                for (label, c) in [("Position", p.save.cam), ("Home", p.save.home)]
                    .into_iter()
                    .chain(p.save.views.iter().map(|(title, c)| (title.as_str(), *c)))
                {
                    if !world::can_swim(c, &r.blocks) {
                        shifted.push(name(label, 14));
                    }
                }
                let msg = match shifted.len() {
                    0 => "All saved views are clear".to_string(),
                    1 | 2 => format!("Adjusted {}", shifted.join(", ")),
                    n => format!("Adjusted {} and {} more", shifted[0], n - 1),
                };
                self.book.upgrade = Some(msg);
                p.save.explored.clear();
            }
            self.book.current = p.save;
            self.book.transient = p.trial;
            self.menu = Menu::None;
            self.workshop.load(&self.book.current.settlement);
            r.sync_site(true);
            self.land_on_beach(r)?;
            self.restore(&r.blocks)?;
            if !p.trial && !p.back {
                self.tell(format!("Opened {}", self.book.current.name));
            }
            self.book.chart = None;
            self.hits.clear();
        }
        if self.menu == Menu::Map {
            let spec = self.book.current.spec;
            let wide = spec.generator >= 4;
            if self.book.wide != wide || self.book.chart != Some((spec, true)) {
                let pixels = navigation::chart_sea(wide);
                gfx::write_rgba8(&r.gpu.queue, &r.chart, 0, 0, 0, MAP_W, MAP_H, &pixels);
                self.book.wide = wide;
                self.book.chart = Some((spec, true));
            }
        } else if self.menu == Menu::World
            || self.menu == Menu::Places && self.book.current.spec.generator >= 10
        {
            self.book.upload(r, self.menu == Menu::Places);
        }
        if self.clock - self.book.stamp >= 14. && !self.book.transient && !self.book.diagnostics {
            self.book.stamp = self.clock;
            self.save_now();
        }
        Ok(())
    }
    pub(super) fn menu_worlds(&mut self) {
        if self.menu == Menu::World {
            self.menu = Menu::None;
            self.book.focus = None;
            return;
        }
        self.stop_replay();
        self.remember();
        self.save_now();
        self.hud = true;
        self.drag = false;
        self.keys.clear();
        self.climb = 0;
        self.vel = Vec3::ZERO;
        self.menu = Menu::World;
        self.book.focus = None;
        self.book.tab = if self.book.transient {
            Tab::Create
        } else {
            Tab::Library
        };
        if let Err(e) = self.book.refresh() {
            self.tell(e);
        }
    }
    pub(super) fn travel(&mut self, c: Camera) {
        self.workshop.sea.fleet.clear_helm();
        self.closeup = false;
        self.land_scout = None;
        self.scout = None;
        self.refocus = None;
        self.book.course = None;
        self.book.label_id = None;
        let weather = self.cam;
        self.cam = Camera {
            t: weather.t,
            rain: weather.rain,
            day: weather.day,
            band: weather.band,
            sky: weather.sky,
            ..c
        };
        self.cam.motion = Default::default();
        self.cam.motion.foot = c.motion.foot;
        self.cam.bob();
        self.vel = Vec3::ZERO;
        self.climb = 0;
        self.menu = Menu::None;
        self.book.focus = None;
        self.book.current.drift = false;
        self.paused = false;
    }
    pub(super) fn cmd(&mut self, a: Cmd) -> Result<(), String> {
        use Cmd::*;
        if self.book.busy() {
            return Ok(());
        }
        if !self.book.diagnostics && matches!(a,Tab(worlds::Tab::Atlas | worlds::Tab::Views) | Dive | Home | Visit(_) | Basin(_) | Garden(_) | Volcano(_) | District(_) | PacificBank(_,_) ) {
            self.open_map();
            return Ok(());
        }
        if !matches!(a, Noop) {
            self.book.focus = None;
        }
        if matches!(
            a,
            Restore | Discard | Create | Test | Copy | Keep | Legacy | Original
        ) && self.track.recording()
        {
            return Err("Stop recording with V before changing worlds".into());
        }
        self.remember();
        match a {
            Noop => {}
            Close => {
                self.menu = Menu::None;
                self.book.focus = None;
            }
            Wide => {
                if self.book.current.spec.generator >= 4 {
                    self.book.wide = !self.book.wide;
                    self.book.place_pin = 0;
                    self.book.chart = None;
                }
            }
            Garden(i) => {
                if let Some((v, n, total)) = nacre::visit(self.cam, 0, false, Some(i)) {
                    self.travel(v);
                    self.moon_stop = 1;
                    self.tell(format!(
                        "Pearl garden    ·    Garden {} of {}    ·    F12   Explore",
                        n + 1,
                        total
                    ));
                }
            }
            Basin(i) => {
                if let Some((v, n, total)) = midnight::visit(self.cam, 0, false, Some(i)) {
                    self.travel(v);
                    self.abyss_stop = 1;
                    self.tell(format!(
                        "Whale fall    ·    Basin {} of {}    ·    F12   Explore",
                        n + 1,
                        total
                    ));
                }
            }
            Volcano(i) => {
                if let Some((v, n, total)) = caldera::visit(self.cam, 0, false, Some(i)) {
                    self.travel(v);
                    self.ember_stop = 1;
                    self.tell(format!(
                        "Active fissure    ·    Field {} of {}    ·    F12   Explore",
                        n + 1,
                        total
                    ));
                }
            }
            District(i) => {
                if let Some((view, index, count)) = streets::visit(self.cam, 0, false, Some(i)) {
                    self.travel(view);
                    self.ruin_stop = 1;
                    self.tell(format!(
                        "Collapsed courtyard    ·    District {} of {}     ·     F6 to explore",
                        index + 1,
                        count
                    ));
                }
            }
            PacificBank(p, stop) => {
                let mut near = self.cam;
                near.eye = p;
                if let Some(a) = passage::visit(near, passage::Visit::Stop(stop)) {
                    self.travel(a.view);
                    self.pacific_stop = (a.stop + 1) % 3;
                    self.tell(format!(
                        "{}    ·    Bank {} of {}     ·     F4 for bearings",
                        passage::NAMES[a.stop],
                        a.index + 1,
                        a.total
                    ));
                    self.remember();
                } else {
                    self.tell("Could not find an open approach to this bank.".into());
                }
            }
            Locate(i) => {
                self.book.place_pin = i.min(if self.book.wide { 3 } else { 6 });
            }
            Dive => {
                let charts = atlas::points().ok_or("Preview an upgrade for the habitat chart")?;
                let pin = self.book.place_pin;
                self.travel(if self.book.wide {
                    world::offshore()[pin]
                } else {
                    charts[pin]
                });
                self.remember();
            }
            Guide => {
                let i = self.book.place_pin + if self.book.wide { 7 } else { 0 };
                self.book.course = if self.book.course == Some(i) {
                    None
                } else {
                    Some(i)
                };
                self.menu = Menu::None;
                self.paused = false;
            }
            Tab(t) => {
                if t == worlds::Tab::Atlas && self.book.current.spec.generator < 3 {
                    self.tell("Choose Preview upgrade for the habitat chart".into());
                    return Ok(());
                }
                if t == worlds::Tab::Atlas {
                    let large = self.book.current.spec.generator >= 4
                        && self.cam.eye.x.abs().max(self.cam.eye.z.abs()) > 250.;
                    if large != self.book.wide {
                        self.book.place_pin = 0;
                        self.book.wide = large;
                        self.book.chart = None;
                    }
                }
                self.book.tab = t;
                self.book.page = 0;
                if t == worlds::Tab::Library {
                    self.book.refresh()?;
                }
                if t == worlds::Tab::Create {
                    self.book.focus(Field::Seed);
                }
            }
            Focus(f) => self.book.focus(f),
            Roll => {
                self.book.seed = world::roll().to_string();
                self.book.title.clear();
            }
            Choice(i) => {
                self.book.seed = world::SEEDS[i].to_string();
                self.book.title.clear();
                self.book.shape = 1;
                self.book.place = BEACH;
            }
            Terrain => {
                self.book.shape = (self.book.shape + 1) % 3;
            }
            Start => {
                self.book.place = (self.book.place + 1) % (BEACH + 1);
            }
            Legacy => {
                let (theme, place) =
                    world::suggestion(self.book.legacy.as_deref().unwrap_or("Moonveil"));
                self.book.title.clear();
                self.book.shape = 1;
                self.book.seed = world::SEEDS[theme].to_string();
                self.book.place = place;
            }
            Select(i) => self.book.selected = i,
            Page(offset) => {
                let count = if self.book.tab == worlds::Tab::Views {
                    self.book.current.views.len()
                } else {
                    self.book.others.len()
                };
                self.book.page = (self.book.page as i32 + offset)
                    .clamp(0, count.saturating_sub(1) as i32 / 5)
                    as usize;
                if self.book.tab == worlds::Tab::Library {
                    self.book.selected = self.book.page * 5;
                }
            }
            Save => {
                if self.book.transient {
                    return self.cmd(Keep);
                }
                self.persist()?;
                self.tell("World saved".into());
            }
            Favorite => {
                let active = self.menu != Menu::World
                    || self.book.tab != worlds::Tab::Library
                    || self.book.selected().id == self.book.current.id;
                if active {
                    self.book.current.favorite = !self.book.current.favorite;
                    if self.book.transient {
                        return self.cmd(Keep);
                    }
                    self.persist()?;
                } else {
                    let mut target = self.book.selected().clone();
                    target.favorite = !target.favorite;
                    library::write(&mut target)?;
                    let id = target.id;
                    self.book.refresh()?;
                    self.book.selected = self
                        .book
                        .others
                        .iter()
                        .position(|s| s.id == id)
                        .unwrap_or(0);
                    self.book.page = self.book.selected / 5;
                    return Ok(());
                }
                self.book.refresh()?;
            }
            Home => {
                self.travel(self.book.current.home);
            }
            SetHome => {
                self.book.current.home = self.cam;
                self.persist()?;
                self.tell(
                    if self.book.transient {
                        "Keep world to save this home"
                    } else {
                        "Home set to this view"
                    }
                    .into(),
                );
            }
            Drift => {
                self.book.current.drift = !self.book.current.drift;
                self.paused = false;
                self.menu = Menu::None;
                self.persist()?;
            }
            Visit(i) => {
                if let Some((_, c)) = self.book.current.views.get(i) {
                    self.travel(*c);
                }
            }
            Add => {
                let text = self.book.view.trim();
                if text.is_empty() {
                    return Err("Name the view before saving".into());
                }
                if self
                    .book
                    .current
                    .views
                    .iter()
                    .any(|(n, _)| n.eq_ignore_ascii_case(text))
                {
                    return Err("That view name is already in use".into());
                }
                if self.book.current.views.len() >= 256 {
                    return Err("The current world has 256 named views".into());
                }
                self.book.current.views.push((text.into(), self.cam));
                self.book.page = (self.book.current.views.len() - 1) / 5;
                self.persist()?;
                self.book.view.clear();
                self.tell(
                    if self.book.transient {
                        "Keep world to save this view"
                    } else {
                        "View saved"
                    }
                    .into(),
                );
            }
            Create | Test => {
                let s = self
                    .book
                    .draft()
                    .ok_or("Use a numeric seed from 0 to 18446744073709551615")?;
                let save = make(s, self.book.place, &self.book.title);
                self.persist()?;
                self.book.start_on_beach = self.book.place == BEACH;
                self.book.push(save, matches!(a, Test), false, false);
            }
            Original => {
                self.persist()?;
                self.book
                    .push(make(LEGACY, 0, "Original island"), true, false, false);
            }
            Copy => {
                let old = self.book.selected().clone();
                let mut copy = make(
                    Spec {
                        seed: old.spec.seed,
                        relief: old.spec.relief,
                        ..DEFAULT
                    },
                    0,
                    &format!("{} copy", name(&old.name, 18)),
                );
                copy.cam = old.cam;
                copy.home = old.home;
                copy.views = old.views;
                copy.rain = old.rain;
                copy.light = old.light;
                copy.weather_clock = old.weather_clock;
                copy.drift = old.drift;
                copy.explored = old.explored;
                self.persist()?;
                self.book
                    .push(copy, true, false, old.spec.generator != DEFAULT.generator);
            }
            Restore => {
                let target = self.book.selected().clone();
                if target.id == self.book.current.id {
                    self.menu = Menu::None;
                    return Ok(());
                }
                self.persist()?;
                let save = library::load(&target.id)?;
                self.book.push(save, false, false, false);
            }
            Back | Discard => {
                if let Some(save) = self.book.previous.clone() {
                    self.book.push(save, false, true, false);
                } else {
                    self.menu = Menu::None;
                }
            }
            Keep => {
                if !self.book.transient {
                    return self.cmd(Save);
                }
                self.book.transient = false;
                if let Err(e) = self.persist() {
                    self.book.transient = true;
                    return Err(e);
                }
                self.book.previous = None;
                self.book.upgrade = None;
                self.menu = Menu::None;
                self.tell(format!("Saved {}", self.book.current.name));
            }
        }
        Ok(())
    }
}
// Bathymetric chart in the same coordinates as the swimming camera.
fn chart(spec: Spec) -> Vec<u8> {
    let n = (MAP_W * MAP_H) as usize;
    let mut heights = Vec::with_capacity(n);
    let mut pixels = Vec::with_capacity(n * 4);
    let scale = if spec.generator >= 10 {
        1.94
    } else if spec.generator >= 3 {
        1.43
    } else {
        0.54
    };
    let sample = |x: f32, z: f32| terrain::chart_height(spec, x, z);
    for j in 0..MAP_H {
        for i in 0..MAP_W {
            heights.push(sample(
                (i as f32 - 192.) * scale,
                (j as f32 - 136.) * scale + 3.,
            ));
        }
    }
    for k in 0..n {
        let h = heights[k];
        let west = heights[k.saturating_sub(1)];
        let north = heights[k.saturating_sub(MAP_W as usize)];
        let highlight = (1. + (h * 2. - west - north) * 0.24).clamp(0.64, 1.23);
        let rgb = if h < 0. {
            let shallow =
                vec3(37., 177., 177.).lerp(vec3(124., 227., 203.), ((h + 5.) / 5.).clamp(0., 1.));
            let ocean =
                vec3(5., 26., 56.).lerp(vec3(11., 79., 106.), ((h + 28.) / 18.).clamp(0., 1.));
            let contour = if ((h / 4.).rem_euclid(1.) < 0.03) && (h < -4.) {
                1.15
            } else {
                1.
            };
            ocean.lerp(shallow, ((h + 12.) / 9.).clamp(0., 1.)) * contour
        } else if h < 1.2 || west < 0. || north < 0. {
            vec3(249., 224., 161.)
        } else {
            vec3(107., 171., 111.).lerp(vec3(21., 68., 67.), ((h - 1.) / 14.).clamp(0., 1.))
        } * highlight;
        pixels.extend([(rgb.x) as u8, (rgb.y) as u8, (rgb.z) as u8, 255]);
    }
    pixels
}
const WHITE: u32 = 0xfff1d7;
const PALE: u32 = 0xdfbf95;
const GOLD: u32 = 0xf7d18b;
const MINT: u32 = 0xf4b952;
impl Controls<'_> {
    fn boxfill(&mut self, x: f32, y: f32, w: f32, h: f32, rad: f32, col: u32, alpha: f32) {
        let k = self.s;
        self.p
            .wood(x * k, y * k, w * k, h * k, rad.min(5.) * k, rgba(col, alpha));
    }
    fn link(&mut self, x: f32, y: f32, w: f32, h: f32, text: &str, cmd: Cmd, on: bool) {
        self.button(x, y, w, h, text, Action::Book(cmd), on);
    }
    fn hot(&mut self, x: f32, y: f32, w: f32, h: f32, a: Cmd) -> bool {
        let k = self.s;
        let hit = Hit {
            x: x * k,
            y: y * k,
            w: w * k,
            h: h * k,
            a: Action::Book(a),
        };
        self.hits.push(hit);
        hit.has(self.mouse)
    }
    fn field(&mut self, x: f32, y: f32, w: f32, text: &str, hint: &str, focus: Field, b: &Book) {
        let active = b.focus == Some(focus);
        let hover = self.hot(x, y, w, 40., Cmd::Focus(focus));
        self.boxfill(
            x,
            y,
            w,
            40.,
            9.,
            if active {
                MINT
            } else if hover {
                0x86522a
            } else {
                0x86522a
            },
            1.,
        );
        self.boxfill(x + 1.4, y + 1.4, w - 2.8, 37.2, 8., 0x341e13, 1.);
        let typed = if text.is_empty() { hint } else { text };
        let mut display = typed.to_owned();
        while self.p.measure(16. * self.s, true, &display) > (w - 26.) * self.s
            && !display.is_empty()
        {
            display.remove(0);
        }
        let tw = self.p.measure(16. * self.s, true, &display) / self.s;
        if active && !text.is_empty() {
            if b.select_all {
                self.boxfill(x + 9., y + 7., tw + 6., 26., 3., 0x86522a, 1.);
            } else {
                self.boxfill(x + 14. + tw, y + 10., 1.5, 20., 0., MINT, 1.);
            }
        }
        self.label(
            x + 12.,
            y + 10.,
            16.,
            true,
            if text.is_empty() { 0xbc9363 } else { WHITE },
            &display,
        );
    }
    fn chart(&mut self, x: f32, y: f32, spec: Spec, c: Camera, save: Option<&Save>) {
        let k = self.s;
        self.p.image(
            x * k,
            y * k,
            384. * k,
            272. * k,
            [0., 0., 1., 1.],
            rgba(0xffffff, 1.),
            false,
        );
        let scale = if spec.generator >= 10 {
            1.94
        } else if spec.generator >= 3 {
            1.43
        } else {
            0.54
        };
        let plot = |p: Vec3| (x + 192. + p.x / scale, y + 136. + (p.z - 3.) / scale);
        if let Some(s) = save {
            for &cell in &s.explored {
                let (u, v) = plot(navigation::visited(spec, cell));
                if u >= x + 6. && u <= x + 378. && v >= y + 6. && v <= y + 266. {
                    self.boxfill(u - 6., v - 6., 12., 12., 6., MINT, 0.33);
                }
            }
        }
        for (idx, text, dx, dy) in [
            (3, "Kelp", -64., -11.),
            (2, "Arch", 9., -12.),
            (
                4,
                "Blue hole",
                18.,
                if spec.generator >= 3 { 6. } else { -15. },
            ),
        ] {
            let (u, v) = plot(spec.start(idx).eye);
            self.boxfill(u - 3., v - 3., 6., 6., 3., WHITE, 0.94);
            let tw = self.p.measure(13. * k, true, text) / k;
            self.boxfill(u + dx, v + dy, tw + 18., 23., 6., 0x1f1009, 0.84);
            self.label(u + dx + 9., v + dy + 4., 13., true, WHITE, text);
        }
        let (u, v) = plot(c.eye);
        let a = u.clamp(x + 14., x + 370.);
        let b = v.clamp(y + 14., y + 258.);
        self.boxfill(a - 10., b - 10., 20., 20., 10., 0x1f1009, 0.75);
        self.boxfill(a - 6., b - 6., 12., 12., 6., GOLD, 1.);
        self.boxfill(
            a - 2. + c.yaw.sin() * 10.,
            b - 2. - c.yaw.cos() * 10.,
            4.,
            4.,
            2.,
            WHITE,
            1.,
        );
        self.label(x + 16., y + 12., 14., true, WHITE, "N");
        self.boxfill(x + 15., y + 246., 37., 2., 0., WHITE, 0.9);
        self.label(
            x + 15.,
            y + 224.,
            13.,
            true,
            WHITE,
            if spec.generator >= 10 {
                "72 m"
            } else if spec.generator >= 3 {
                "53 m"
            } else {
                "20 m"
            },
        );
    }
}
impl Book {
    pub(super) fn dock(&self, ui: &mut Controls, w: f32, h: f32, cam: Camera, open: bool) {
        if self.busy() {
            ui.boxfill(0., 0., w, h, 0., 0x1f1009, 0.67);
            ui.boxfill(w / 2. - 194., h / 2. - 52., 388., 104., 16., 0x341e13, 1.);
            ui.label(
                w / 2. - 166.,
                h / 2. - 27.,
                22.,
                true,
                WHITE,
                "Building the islands and reefs",
            );
            ui.label(
                w / 2. - 166.,
                h / 2. + 9.,
                15.,
                false,
                MINT,
                &format!("Seed {}", self.pending.as_ref().unwrap().save.spec.seed),
            );
            return;
        }
        if !open {
            if self.transient {
                let left = (w - 526.) * 0.5;
                ui.panel(
                    left,
                    83.,
                    526.,
                    if self.upgrade.is_some() { 82. } else { 51. },
                );
                ui.label(
                    left + 16.,
                    99.,
                    15.,
                    true,
                    WHITE,
                    &format!("Preview    {}", self.current.spec.seed),
                );
                ui.link(
                    left + 293.,
                    89.,
                    126.,
                    39.,
                    if self.upgrade.is_some() {
                        "Keep copy"
                    } else {
                        "Keep world"
                    },
                    Cmd::Keep,
                    true,
                );
                ui.link(left + 426., 89., 94., 39., "Back", Cmd::Discard, false);
                if let Some(note) = &self.upgrade {
                    ui.label(
                        left + 16.,
                        135.,
                        14.,
                        false,
                        GOLD,
                        &format!("Upgrade    /    {note}"),
                    );
                }
            }
            return;
        }
        let x = (w - 838.) * 0.5;
        let y = (h - 534.) * 0.5;
        ui.boxfill(0., 0., w, h, 0., 0x1f1009, 0.46);
        ui.hot(0., 0., w, h, Cmd::Close);
        ui.boxfill(x, y, 838., 534., 20., 0x341e13, 0.983);
        ui.hot(x, y, 838., 534., Cmd::Noop);
        if self.tab == Tab::Atlas {
            self.atlas_panel(ui, x, y, cam);
            return;
        }
        ui.label(x + 26., y + 20., 26., true, WHITE, "Worlds");
        if self.current.spec.generator >= 3 {
            ui.link(
                x + 489.,
                y + 16.,
                96.,
                35.,
                "Map",
                Cmd::Tab(Tab::Atlas),
                false,
            );
        }
        ui.label(
            x + 139.,
            y + 28.,
            14.,
            false,
            PALE,
            &format!(
                "{}    /    Seed {}",
                name(&self.current.name, 17),
                self.current.spec.seed
            ),
        );
        ui.button(
            x + 592.,
            y + 16.,
            133.,
            35.,
            "Classic Cove",
            Action::Classic,
            false,
        );
        ui.link(x + 732., y + 16., 82., 35., "Close", Cmd::Close, false);
        for (i, (t, name)) in [
            (Tab::Library, "Saved worlds"),
            (Tab::Create, "New world"),
        ]
        .into_iter()
        .enumerate()
        {
            ui.link(
                x + 25. + i as f32 * 133.,
                y + 69.,
                126.,
                36.,
                name,
                Cmd::Tab(t),
                self.tab == t,
            );
        }
        let left = x + 25.;
        let right = x + 429.;
        let s = if self.tab == Tab::Library {
            self.selected()
        } else {
            &self.current
        };
        let spec = self.spec();
        let eye = match self.tab {
            Tab::Library => s.cam,
            Tab::Views | Tab::Atlas => cam,
            Tab::Create => start_view(spec, self.place),
        };
        ui.label(
            right,
            y + 76.,
            17.,
            true,
            MINT,
            if spec.generator >= 3 {
                terrain::coast_type(spec.seed)
            } else {
                spec.theme()
            },
        );
        ui.label(
            right + 247.,
            y + 80.,
            13.,
            true,
            PALE,
            &format!("Generator {}.{}", spec.generator, spec.revision),
        );
        ui.chart(
            right,
            y + 122.,
            spec,
            eye,
            if self.tab == Tab::Create {
                None
            } else {
                Some(s)
            },
        );
        let pos = eye.eye;
        let seed = if self.tab == Tab::Create && self.draft().is_none() {
            "Enter a valid numeric seed".into()
        } else {
            format!(
                "Seed {}     /     {}",
                spec.seed,
                world::SHAPES[spec.relief as usize]
            )
        };
        ui.label(right, y + 406., 15., true, WHITE, &seed);
        let summary = if self.tab == Tab::Create && self.place == BEACH {
            format!("{}    •    On foot at the lagoon beach", spec.theme())
        } else if self.tab == Tab::Create && self.place == 0 {
            format!(
                "{}    •    {:.1} m deep at the bay",
                spec.theme(),
                (-pos.y).max(0.)
            )
        } else if self.tab == Tab::Create {
            format!(
                "Start at {}    •    {:.1} m deep",
                PLACES[self.place],
                (-pos.y).max(0.)
            )
        } else {
            format!(
                "{} named {}    •    {} {} explored",
                s.views.len(),
                if s.views.len() == 1 { "view" } else { "views" },
                s.explored.len(),
                if s.explored.len() == 1 {
                    "area"
                } else {
                    "areas"
                }
            )
        };
        ui.label(right, y + 433., 14., false, PALE, &summary);
        let pager = |ui: &mut Controls, count: usize| {
            let pages = count.saturating_sub(1) / 5 + 1;
            if pages > 1 {
                ui.link(left, y + 417., 84., 32., "Previous", Cmd::Page(-1), false);
                ui.label(
                    left + 146.,
                    y + 424.,
                    14.,
                    true,
                    PALE,
                    &format!("{}  /  {}", self.page + 1, pages),
                );
                ui.link(left + 298., y + 417., 84., 32., "Next", Cmd::Page(1), false);
            }
        };
        match self.tab {
            Tab::Atlas => {}
            Tab::Library => {
                for (j, item) in self.others.iter().enumerate().skip(self.page * 5).take(5) {
                    let top = y + 122. + (j % 5) as f32 * 58.;
                    let hover = ui.hot(left, top, 384., 52., Cmd::Select(j));
                    let active = j == self.selected;
                    ui.boxfill(
                        left,
                        top,
                        384.,
                        52.,
                        9.,
                        if active {
                            0x58311d
                        } else if hover {
                            0x58311d
                        } else {
                            0x341e13
                        },
                        1.,
                    );
                    if active {
                        ui.boxfill(left + 1., top + 9., 3., 34., 1.5, MINT, 1.);
                    }
                    ui.label(
                        left + 14.,
                        top + 5.,
                        16.,
                        true,
                        WHITE,
                        &name(&item.name, 23),
                    );
                    ui.label(left + 14., top + 28., 13., false, PALE, &summary_line(item));
                    if item.favorite {
                        ui.label(left + 303., top + 6., 13., true, GOLD, "Favorite");
                    }
                    if item.id == self.current.id {
                        ui.label(left + 309., top + 28., 12., true, MINT, "Current");
                    }
                }
                if self.others.is_empty() {
                    ui.label(left, y + 137., 16., false, PALE, "No saved worlds yet.");
                }
                pager(ui, self.others.len());
                ui.link(
                    left,
                    y + 466.,
                    177.,
                    43.,
                    "New world",
                    Cmd::Tab(Tab::Create),
                    false,
                );
                ui.link(
                    left + 185.,
                    y + 466.,
                    199.,
                    43.,
                    if s.spec.generator < DEFAULT.generator {
                        "Preview upgrade"
                    } else {
                        "Preview a copy"
                    },
                    Cmd::Copy,
                    false,
                );
                ui.link(
                    right,
                    y + 466.,
                    174.,
                    43.,
                    if s.favorite { "Unfavorite" } else { "Favorite" },
                    Cmd::Favorite,
                    false,
                );
                ui.link(
                    right + 182.,
                    y + 466.,
                    202.,
                    43.,
                    if s.id == self.current.id {
                        "Resume"
                    } else {
                        "Open world"
                    },
                    Cmd::Restore,
                    true,
                );
            }
            Tab::Create => {
                ui.label(left, y + 123., 14., true, PALE, "Numeric seed");
                ui.field(
                    left,
                    y + 146.,
                    262.,
                    &self.seed,
                    "Type a seed",
                    Field::Seed,
                    self,
                );
                ui.link(
                    left + 270.,
                    y + 146.,
                    114.,
                    40.,
                    "Roll seed",
                    Cmd::Roll,
                    false,
                );
                ui.label(left, y + 196., 14., true, PALE, "World name");
                ui.field(
                    left,
                    y + 218.,
                    384.,
                    &self.title,
                    &spec.title(),
                    Field::Name,
                    self,
                );
                ui.label(left, y + 273., 14., true, PALE, "Coastline");
                ui.label(left + 196., y + 273., 14., true, PALE, "Starting view");
                ui.link(
                    left,
                    y + 296.,
                    186.,
                    36.,
                    world::SHAPES[self.shape as usize],
                    Cmd::Terrain,
                    false,
                );
                ui.link(
                    left + 194.,
                    y + 296.,
                    190.,
                    36.,
                    if self.place == BEACH { "Lagoon beach" } else { PLACES[self.place] },
                    Cmd::Start,
                    false,
                );
                ui.label(left, y + 347., 14., true, PALE, "Try a starting habitat");
                for (j, txt) in ["Violet", "Lagoon", "Kelp", "Ember", "Pacific", "Abyss"]
                    .iter()
                    .enumerate()
                {
                    ui.link(
                        left + (j % 3) as f32 * 130.,
                        y + 369. + (j / 3) as f32 * 39.,
                        124.,
                        33.,
                        txt,
                        Cmd::Choice(j),
                        self.draft().is_some_and(|s| s.seed == world::SEEDS[j]),
                    );
                }
                ui.link(
                    left,
                    y + 466.,
                    242.,
                    43.,
                    &format!(
                        "From Cove   /   {}",
                        self.legacy.as_deref().unwrap_or("Moonveil")
                    ),
                    Cmd::Legacy,
                    false,
                );
                ui.link(
                    left + 250.,
                    y + 466.,
                    134.,
                    43.,
                    "Pilot island",
                    Cmd::Original,
                    false,
                );
                ui.link(right, y + 466., 174., 43., "Swim preview", Cmd::Test, false);
                ui.link(
                    right + 182.,
                    y + 466.,
                    202.,
                    43.,
                    "Create world",
                    Cmd::Create,
                    true,
                );
            }
            Tab::Views => {
                for (j, (text, c)) in s.views.iter().enumerate().skip(self.page * 5).take(5) {
                    let top = y + 122. + (j % 5) as f32 * 44.;
                    ui.link(
                        left,
                        top,
                        384.,
                        39.,
                        &format!("{}     /     {:.1} m", name(text, 24), (-c.eye.y).max(0.)),
                        Cmd::Visit(j),
                        false,
                    );
                }
                if s.views.is_empty() {
                    ui.label(
                        left,
                        y + 132.,
                        16.,
                        true,
                        WHITE,
                        "Save a spot to return to.",
                    );
                    ui.label(
                        left,
                        y + 165.,
                        14.,
                        false,
                        PALE,
                        "Choose a name below to bookmark this view.",
                    );
                    ui.label(
                        left,
                        y + 196.,
                        14.,
                        false,
                        PALE,
                        "Set home makes this spot your Home key destination.",
                    );
                    if let Some(n) = self.count {
                        ui.label(
                            left,
                            y + 261.,
                            14.,
                            false,
                            MINT,
                            &format!("{n} processes when this world opened"),
                        );
                    }
                }
                ui.field(
                    left,
                    y + 361.,
                    250.,
                    &self.view,
                    "Name this view",
                    Field::View,
                    self,
                );
                ui.link(
                    left + 258.,
                    y + 361.,
                    126.,
                    40.,
                    "Save view",
                    Cmd::Add,
                    true,
                );
                pager(ui, s.views.len());
                ui.link(left, y + 466., 180., 43., "Set home", Cmd::SetHome, false);
                ui.link(
                    left + 188.,
                    y + 466.,
                    196.,
                    43.,
                    "Go home",
                    Cmd::Home,
                    false,
                );
                ui.link(
                    right,
                    y + 466.,
                    174.,
                    43.,
                    if s.drift { "Stop drift" } else { "Start drift" },
                    Cmd::Drift,
                    false,
                );
                ui.link(
                    right + 182.,
                    y + 466.,
                    202.,
                    43.,
                    if self.transient {
                        "Keep world"
                    } else {
                        "Save world"
                    },
                    Cmd::Save,
                    true,
                );
            }
        }
    }
}
// winit delivers the text from the active keyboard layout. Keep edit events
// separate from movement keys, especially Space, digits and the weather keys.
impl Pilot {
    pub(super) fn type_key(&mut self, k: K, text: Option<&str>) {
        if self.book.busy() {
            return;
        }
        if k == K::Escape {
            self.book.focus = None;
            self.menu = Menu::None;
            return;
        }
        if self.book.tab == Tab::Atlas && self.menu == Menu::World {
            match k {
                K::Tab => {
                    self.menu = Menu::None;
                    return;
                }
                K::Space if self.book.current.spec.generator >= 4 => {
                    self.invoke(Cmd::Wide);
                    return;
                }
                K::ArrowDown | K::ArrowUp => {
                    let n = if self.book.wide { 4 } else { 7 };
                    self.book.place_pin =
                        (self.book.place_pin + if k == K::ArrowDown { 1 } else { n - 1 }) % n;
                    return;
                }
                K::Digit1
                | K::Digit2
                | K::Digit3
                | K::Digit4
                | K::Digit5
                | K::Digit6
                | K::Digit7 => {
                    // The outer chart lists four numbered destinations.
                    // Never silently clamp the other numbers to Ember.
                    if self.book.wide && matches!(k, K::Digit5 | K::Digit6 | K::Digit7) {
                        self.invoke(Cmd::Wide);
                    }
                    self.book.place_pin = [
                        K::Digit1,
                        K::Digit2,
                        K::Digit3,
                        K::Digit4,
                        K::Digit5,
                        K::Digit6,
                        K::Digit7,
                    ]
                    .iter()
                    .position(|&a| a == k)
                    .unwrap()
                    .min(if self.book.wide { 3 } else { 6 });
                    return;
                }
                _ => {}
            }
        }
        if self.book.focus.is_none() {
            if k == K::KeyO {
                self.menu = Menu::None;
            }
            if k == K::KeyN {
                self.invoke(Cmd::Tab(Tab::Create));
            }
            if k == K::Enter {
                self.invoke(match self.book.tab {
                    Tab::Library => Cmd::Restore,
                    Tab::Create => Cmd::Test,
                    Tab::Views => Cmd::Add,
                    Tab::Atlas => Cmd::Dive,
                });
            }
            return;
        }
        let f = self.book.focus.unwrap();
        if k == K::Tab {
            self.book.focus(if f == Field::Name {
                Field::Seed
            } else if f == Field::Seed {
                Field::Name
            } else {
                Field::View
            });
            return;
        }
        if matches!(k, K::Enter | K::NumpadEnter) {
            self.invoke(if f == Field::View {
                Cmd::Add
            } else {
                Cmd::Test
            });
            return;
        }
        if text == Some("\u{1}") {
            self.book.select_all = true;
            return;
        }
        let incoming = if text == Some("\u{16}") {
            paste()
        } else {
            text.unwrap_or("").to_owned()
        };
        let selected = self.book.select_all;
        if matches!(k, K::Backspace | K::Delete) {
            let target = self.book.field_mut(f);
            if selected || k == K::Delete {
                target.clear();
            } else {
                target.pop();
            }
            self.book.select_all = false;
            return;
        }
        if f == Field::Seed
            && incoming
                .chars()
                .any(|c| !c.is_ascii_digit() && !c.is_whitespace() && !c.is_control())
        {
            self.tell("Seeds use digits 0 through 9".into());
            return;
        }
        let filtered: String = incoming
            .chars()
            .filter(|v| !v.is_control() && (f != Field::Seed || v.is_ascii_digit()))
            .collect();
        if filtered.is_empty() {
            return;
        }
        if f == Field::Seed
            && (if selected { 0 } else { self.book.seed.len() }) + filtered.len() > 20
        {
            self.tell("A seed can have at most 20 digits".into());
            return;
        }
        let target = self.book.field_mut(f);
        if selected {
            target.clear();
        }
        let limit = if f == Field::Seed { 20usize } else { 28 };
        target.extend(
            filtered
                .chars()
                .take(limit.saturating_sub(target.chars().count())),
        );
        self.book.select_all = false;
    }
    pub(super) fn invoke(&mut self, a: Cmd) {
        if let Err(e) = self.cmd(a) {
            self.tell(name(&e, 75));
        }
    }
}
#[cfg(windows)]
fn paste() -> String {
    #[link(name = "user32")]
    extern "system" {
        fn OpenClipboard(h: isize) -> i32;
        fn CloseClipboard() -> i32;
        fn GetClipboardData(fmt: u32) -> isize;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalLock(h: isize) -> *const u16;
        fn GlobalSize(h: isize) -> usize;
        fn GlobalUnlock(h: isize) -> i32;
    }
    let mut s = String::new();
    unsafe {
        if OpenClipboard(0) != 0 {
            let h = GetClipboardData(13);
            if h != 0 {
                let n = (GlobalSize(h) / 2).min(128);
                let p = GlobalLock(h);
                if !p.is_null() {
                    let data = std::slice::from_raw_parts(p, n);
                    s = String::from_utf16_lossy(
                        &data[..data.iter().position(|&c| c == 0).unwrap_or(n)],
                    );
                    GlobalUnlock(h);
                }
            }
            CloseClipboard();
        }
    }
    s
}
#[cfg(not(windows))]
fn paste() -> String {
    String::new()
}

pub(in crate::island) fn capture_atlas(r: &mut Render, out: &wgpu::Texture) -> Result<(), String> {
    let mut p = Pilot::new();
    p.setup(true)?;
    p.restore(&r.blocks)?;
    p.menu_worlds();
    p.cmd(Cmd::Tab(Tab::Atlas))?;
    let capture = |p: &mut Pilot, r: &mut Render, label: &str| -> Result<(), String> {
        p.work(r)?;
        r.ensure(p.cam)?;
        p.draw(&mut r.painter, out.width() as f32, out.height() as f32);
        let cmd = r.draw(p.cam, &gfx::view(out), true);
        let bytes = review::readback(&r.gpu, cmd, out);
        r.check()?;
        gfx::renderer::save_png(
            std::path::Path::new(label),
            out.width(),
            out.height(),
            &bytes,
        )
    };
    capture(&mut p, r, "atlas.png")?;
    p.cmd(Cmd::Locate(6))?;
    p.cmd(Cmd::Guide)?;
    capture(&mut p, r, "bearing.png")?;
    for i in 0..7 {
        p.menu_worlds();
        p.cmd(Cmd::Tab(Tab::Atlas))?;
        p.cmd(Cmd::Locate(i))?;
        p.cmd(Cmd::Dive)?;
        if habitat::sample(p.cam.eye).dominant() != i || !world::can_swim(p.cam, &r.blocks) {
            return Err(format!("Invalid dive to {}", atlas::NAMES[i]));
        }
    }
    if world::active().generator >= 4 {
        p.menu_worlds();
        p.cmd(Cmd::Tab(Tab::Atlas))?;
        p.cmd(Cmd::Wide)?;
        capture(&mut p, r, "ocean.png")?;
        for i in 0..4 {
            p.cmd(Cmd::Locate(i))?;
            p.cmd(Cmd::Dive)?;
            r.ensure(p.cam)?;
            if !world::can_swim(p.cam, &r.blocks) {
                return Err(format!("Offshore dive {i} blocked"));
            }
            p.menu_worlds();
            p.cmd(Cmd::Tab(Tab::Atlas))?;
        }
        p.cmd(Cmd::Close)?;
    }
    p.cam.look(vec3(0., -2., 224.), vec3(0., -3., 232.));
    capture(&mut p, r, "outer.png")?;
    Ok(())
}
// This integration test is available to the headless survey only. It uses
// the production view model, saved JSON, map and world upload code.
pub(in crate::island) fn verify_worlds(r: &mut Render, out: &wgpu::Texture) -> Result<(), String> {
    let dir = std::env::var_os("MOONVEIL_WORLD_DIR").ok_or("Requires a separate test library")?;
    if !std::path::Path::new(&dir).ends_with("test-library") {
        return Err("Choose an isolated test-library directory".into());
    }
    let restart = std::env::args().any(|s| s == "--resume-check");
    if !restart && !library::list()?.is_empty() {
        return Err("Use a new test library for a fresh check".into());
    }
    let mut p = Pilot::new();
    let settle = |p: &mut Pilot, r: &mut Render| -> Result<(), String> {
        let start = Instant::now();
        while p.book.busy() {
            p.work(r)?;
            if start.elapsed().as_secs() > 55 {
                return Err("Swapping worlds timed out".into());
            }
            std::thread::sleep(Duration::from_millis(3));
        }
        Ok(())
    };
    let capture = |p: &mut Pilot, r: &mut Render, label: &str| -> Result<(), String> {
        p.work(r)?;
        p.expiry = 0.;
        p.draw(&mut r.painter, out.width() as f32, out.height() as f32);
        let cmd = r.draw(p.cam, &gfx::view(out), true);
        let bytes = review::readback(&r.gpu, cmd, out);
        r.check()?;
        gfx::renderer::save_png(
            std::path::Path::new(&format!("{label}.png")),
            out.width(),
            out.height(),
            &bytes,
        )
    };
    let start_id = world::active();
    r.stop_stream();
    p.setup(false)?;
    if p.book.current.spec != start_id {
        r.replace_meshes(
            Render::spawn_meshes()
                .join()
                .map_err(|_| "Could not resume")??,
            p.book.current.cam,
        )?;
    } else {
        r.restart_stream(p.book.current.cam)?;
    }
    p.land_on_beach(r)?;
    p.restore(&r.blocks)?;
    if restart {
        if p.book.current.spec.seed != 81
            || p.book.current.views.len() != 1
            || !p.book.current.favorite
            || !p.book.current.drift
            || p.rain != 1
            || p.light != 1
            || p.cam.eye.distance(vec3(40., -33., 51.)) > 0.1
            || p.book.current.home.eye.x != 52.
        {
            return Err(format!("Resume failed at {:?}", p.cam));
        }
        eprintln!("Reopened favorite with bookmark, drift, weather, home and previous camera");
        capture(&mut p, r, "resumed")?;
        return Ok(());
    }
    let first = p.book.current.id.clone();
    let base = world::fingerprint(DEFAULT, &r.blocks);
    capture(&mut p, r, "original")?;
    p.menu_worlds();
    p.cmd(Cmd::Tab(Tab::Create))?;
    p.type_key(K::Digit8, Some("8"));
    p.type_key(K::Digit1, Some("1"));
    if p.book.draft().map(|s| s.seed) != Some(81) {
        return Err("Seed entry failed".into());
    }
    p.type_key(K::Tab, None);
    p.type_key(K::KeyS, Some("South shoal"));
    capture(&mut p, r, "create")?;
    p.cmd(Cmd::Test)?;
    settle(&mut p, r)?;
    if library::list()?.len() != 1 || p.book.current.spec.seed != 81 || !p.book.transient {
        return Err("Preview contaminated library".into());
    }
    let beach = p.cam.eye;
    if !p.cam.motion.foot || !walking::valid(p.cam)
        || beach.distance(terrain::lagoon::CENTRE) > 14. {
        return Err(format!("Trial did not reach lagoon beach at {beach:?}"));
    }
    capture(&mut p, r, "trial")?;
    let saved = world::fingerprint(p.book.current.spec, &r.blocks);
    p.cmd(Cmd::Back)?;
    settle(&mut p, r)?;
    if p.book.current.id != first || base != world::fingerprint(DEFAULT, &r.blocks) {
        return Err("Preview changed the original coast".into());
    }
    p.menu_worlds();
    p.cmd(Cmd::Tab(Tab::Create))?;
    p.cmd(Cmd::Create)?;
    settle(&mut p, r)?;
    if saved != world::fingerprint(p.book.current.spec, &r.blocks) {
        return Err("New coast does not match preview".into());
    }
    let id = p.book.current.id.clone();
    let created = library::load(&id)?;
    if !created.cam.motion.foot || !created.home.motion.foot
        || created.cam.eye.distance(beach) > 0.01 || created.home.eye.distance(beach) > 0.01 {
        return Err("Saved beach camera or home differs from preview".into());
    }
    p.cam.goto(2);
    p.cmd(Cmd::SetHome)?;
    p.cam.goto(5);
    p.rain = 1;
    p.light = 1;
    p.cam.day = 0.21;
    p.cam.rain = 0.9;
    p.weather_clock = 36.;
    p.menu_worlds();
    p.cmd(Cmd::Tab(Tab::Views))?;
    p.cmd(Cmd::Focus(Field::View))?;
    p.type_key(K::KeyB, Some("Below the shelf"));
    p.cmd(Cmd::Add)?;
    capture(&mut p, r, "views")?;
    p.cmd(Cmd::Drift)?;
    p.cmd(Cmd::Favorite)?;
    p.menu_worlds();
    capture(&mut p, r, "saved")?;
    p.cmd(Cmd::Copy)?;
    settle(&mut p, r)?;
    p.cmd(Cmd::Keep)?;
    if id == p.book.current.id || library::list()?.len() != 3 {
        return Err("Copy shared progress".into());
    }
    // Exercise a generation-two save with its own named view. The new
    // terrain must only be assigned to the preview, never to that save.
    let mut v2 = make(world::V2, 0, "Original violet");
    v2.views.push(("Sill".into(), world::V2.start(5)));
    library::write(&mut v2)?;
    let prior = v2.id.clone();
    p.menu_worlds();
    p.cmd(Cmd::Select(
        p.book
            .others
            .iter()
            .position(|s| s.id == prior)
            .ok_or("Missing v2")?,
    ))?;
    p.cmd(Cmd::Restore)?;
    settle(&mut p, r)?;
    if p.book.current.spec != world::V2 || atlas::points().is_some() {
        return Err("Older coast loaded wrong".into());
    }
    p.menu_worlds();
    p.cmd(Cmd::Copy)?;
    settle(&mut p, r)?;
    if p.book.current.spec != DEFAULT || p.book.current.views.len() != 1 || p.book.upgrade.is_none()
    {
        return Err("Older world copy lost a view".into());
    }
    p.cmd(Cmd::Keep)?;
    if p.book.current.id == prior || library::load(&prior)?.spec != world::V2 {
        return Err("Older save changed".into());
    }
    eprintln!("Upgraded a v2 copy and retained its named view and the original world");
    p.menu_worlds();
    p.cmd(Cmd::Tab(Tab::Create))?;
    p.cmd(Cmd::Original)?;
    settle(&mut p, r)?;
    p.cmd(Cmd::Keep)?;
    let pilot = p.book.current.id.clone();
    p.menu_worlds();
    p.cmd(Cmd::Copy)?;
    settle(&mut p, r)?;
    capture(&mut p, r, "upgrade")?;
    if p.book.upgrade.is_none()
        || p.book.current.spec.generator != DEFAULT.generator
        || library::load(&pilot)?.spec != LEGACY
    {
        return Err("Upgrade replaced the original".into());
    }
    p.cmd(Cmd::Discard)?;
    settle(&mut p, r)?;
    p.menu_worlds();
    p.cmd(Cmd::Select(
        p.book
            .others
            .iter()
            .position(|s| s.id == id)
            .ok_or("Favorite missing")?,
    ))?;
    p.cmd(Cmd::Restore)?;
    settle(&mut p, r)?;
    if saved != world::fingerprint(p.book.current.spec, &r.blocks) {
        return Err("Coast changed after return".into());
    }
    if p.cam.eye.distance(vec3(40., -33., 51.)) > 0.1 || p.book.current.home.eye.x != 52. {
        return Err("Reopening the new world changed its saved camera or home".into());
    }
    p.persist()?;
    let mut bad = p.cam;
    bad.eye = vec3(0., -55., 0.);
    if !world::recover(&mut bad, &r.blocks) || !world::can_swim(bad, &r.blocks) {
        return Err("Invalid camera not recovered".into());
    }
    eprintln!("Preview, return, typed seed, save, favorite, copy, recovery and generator upgrade passed. Terrain {} / navigation {saved}",terrain::digest());
    Ok(())
}
