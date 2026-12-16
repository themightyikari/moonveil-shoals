//! Uygulamanın çekirdeği: veri kaynağı, simülasyon, çizim ve bilgi katmanı bir arada.
//!
//! Pencereden bağımsızdır; ekran dışı çizimde (`--shot`) de aynen kullanılır.

use crate::flags::FlagAtlas;
use crate::gfx::fishdraw::FishInstance;
use crate::gfx::renderer::{BubbleInstance, Frame, Renderer};
use crate::gfx::ui::Painter;
use crate::gfx::{Globals, Gpu};
use crate::fish::species::{SpeciesId, ALL_SPECIES};
use crate::hud::{self, Hud, Labels, ToastKind};
use crate::lang::{self, Msg};
use crate::scene::env::floor_height;
use crate::scene::{self, Camera, SURFACE_Y};
use crate::sim::World;
use crate::sys::demo::Demo;
use crate::sys::{self, procs, Category, Snapshot};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct Options {
    pub extras:crate::tune::studio::Extras,
    pub layout:crate::tune::Layout,
    pub tune:crate::tune::Tune,
    pub tab:usize,
    pub studio: scene::Studio,
    pub demo: bool,
    /// Günün saatini sabitler (0..24); yoksa bilgisayarın saati kullanılır.
    pub hour: Option<f32>,
    /// Elle seçilmiş gün saati (0 sabah .. 3 gece).
    pub tod: Option<usize>,
    pub labels: Labels,
    pub panel: bool,
    pub help: bool,
    /// İç çizim ölçeği (0.3..1); yoksa ekran boyutuna göre seçilir.
    pub scale: Option<f32>,
    pub ui_scale: Option<f32>,
    pub seed: u64,
}

enum Source {
    Real { rx: Receiver<Snapshot>, stop: Arc<AtomicBool>, paused: Arc<AtomicBool> },
    Demo { demo: Box<Demo>, acc: f32 },
}

impl Drop for Source {
    fn drop(&mut self) {
        if let Source::Real { stop, .. } = self {
            stop.store(true, Ordering::Relaxed);
        }
    }
}

fn real_source() -> Source {
    let (tx, rx) = channel();
    let stop = Arc::new(AtomicBool::new(false));
    let paused=Arc::new(AtomicBool::new(false));
    procs::spawn(tx, stop.clone(), paused.clone(), Duration::from_millis(1500), Box::new(|| {}));
    Source::Real { rx, stop, paused }
}

/// Gölgelendirici zamanı bu kadar saniyede bir başa döner (yaklaşık 9 saat). Bu aralıkta tek
/// duyarlıklı sayının adımı 4 ms'nin altında kalır; hareket pürüzsüz görünür.
const SHADER_TIME_WRAP: f64 = 32768.0;

/// Elle seçilebilen gün saatleri: (saat, adı).
const TIMES: [(f32, Msg); 4] = [(7.1, Msg::TimeMorning), (13.0, Msg::TimeNoon), (18.9, Msg::TimeSunset), (23.5, Msg::TimeNight)];

/// Çözünürlüğe göre başlangıç çizim ölçeği: çok büyük ekranlarda sahne biraz küçük çizilir.
pub fn default_scale(w: u32, h: u32) -> f32 {
    let pixels = (w as f32 * h as f32).max(1.0);
    (2_800_000.0 / pixels).sqrt().clamp(0.5, 1.0)
}

/// Only the previous deformation and transform are needed by the velocity pass.
#[derive(Clone, Copy)]
struct Pose {
    transform: [[f32; 4]; 4],
    bite: f32,
    gill:f32,
    species: SpeciesId,
    generation: bool,
}

#[derive(Default)]
struct PoseHistory {
    poses: HashMap<u64, Pose>,
    generation: bool,
}

impl PoseHistory {
    fn update(&mut self, lists: &mut [Vec<FishInstance>], visible: impl Iterator<Item = (u32, SpeciesId)>) {
        // Reuse the same slots as fish move. Only scan for stale entries when a fish
        // actually disappeared, including changes to visibility and the lanternfish.
        self.generation = !self.generation;
        let mut indices = [0; ALL_SPECIES.len()];
        let mut count = 0;
        let mut track = |id, species, f: &mut FishInstance| {
            let current = Pose {
                transform: [f.m0, f.m1, f.m2, f.swim],
                bite: f.bite[0],
                gill:f.life[0],
                species,
                generation: self.generation,
            };
            // Inserting into a full table can grow it even when replacing an
            // existing key. Update resident poses directly on the steady path.
            let previous = if let Some(slot) = self.poses.get_mut(&id) {
                let old = std::mem::replace(slot, current);
                if old.species == species { old } else { current }
            } else {
                self.poses.insert(id, current);
                current
            };
            f.last = previous.transform;
            f.bite[1] = previous.bite;
            f.life[1] = previous.gill;
            count += 1;
        };
        for (id, species) in visible {
            let i = species.index();
            track(u64::from(id), species, &mut lists[i][indices[i]]);
            indices[i] += 1;
        }
        // Lanterns and the optional last cleaner follow process sardines, outside u32 IDs.
        let i = SpeciesId::Sardine.index();
        for (k, f) in lists[i][indices[i]..].iter_mut().enumerate() {
            let slot=if f.tint[3]==-2. {32}else{k as u64};
            track(u64::MAX-slot,SpeciesId::Sardine,f);
        }
        if self.poses.len() > count {
            self.poses.retain(|_, pose| pose.generation == self.generation);
        }
    }
}

pub struct Core {
    pub dive: crate::dive::Dive,
    pub(crate) shore:crate::scene::env::residents::Walker,
    pub studio: scene::Studio,
    pub gpu: Gpu,
    pub renderer: Renderer,
    pub painter: Painter,
    pub flags: FlagAtlas,
    pub world: World,
    pub hud: Hud,
    source: Source,
    /// Başlangıçtan beri geçen süre (sn). Çift duyarlıklı: tek duyarlıklı sayaç günler
    /// sonra kare süresinden iri adımlara düşer ve zaman takılırdı.
    pub time: f64,
    drift: f64,
    hour_fixed: Option<f32>,
    tod: Option<usize>,
    /// İmlecin pencere içindeki konumu (piksel).
    pub cursor: Option<(f32, f32)>,
    pub ui_scale: f32,
    pub wallpaper: bool,
    /// Yazıların yerleşeceği alan (pencere içi piksel: sol, üst, genişlik, yükseklik); `None` ise
    /// pencerenin tamamı. Birden çok ekrana yayılmış duvar kâğıdında ana ekrandır.
    pub hud_area: Option<(i32, i32, i32, i32)>,
    /// Dondurulmuşken zaman ilerlemez (duvar kâğıdı öz sınaması için).
    pub frozen: bool,
    pub render_scale: f32,
    last_swim_time: Option<f32>,
    history: PoseHistory,
    pub lists: Vec<Vec<FishInstance>>,
    pub(crate) art_study:usize,
    pub bubbles: Vec<BubbleInstance>,
    known: HashMap<String, String>,
    primed: bool,
    seed: u64,
}

impl Core {
    pub fn new(gpu: Gpu, out_format: wgpu::TextureFormat, w: u32, h: u32, opts: &Options) -> Core {
        sys::memory_mark("başlangıç", "start");
        // These generators use independent seeds. Build them while the GPU
        // prepares its shader pipelines, then join before submitting the scene.
        use crate::cove::loading::{complete, Step};
        let flags = FlagAtlas::new();
        let (mut renderer, scenery, dive) = std::thread::scope(|scope| {
            let models = scope.spawn(|| {
                let assets = crate::fish::build_assets();
                complete(Step::Models);
                assets
            });
            let reefs = scope.spawn(|| {
                let mut scenery = scene::env::build(7);
                complete(Step::Reefs);
                let (dive, sediment) = std::thread::scope(|work| {
                    let floor = work.spawn(|| {
                        use scene::env::bed;
                        let mips = crate::fish::texgen::mip_chain_owned(
                            bed::material(&scenery), bed::SIZE, false);
                        complete(Step::Sand);
                        mips
                    });
                    let dive = crate::dive::Dive::new(&scenery);
                    complete(Step::Routes);
                    (dive, floor.join().expect("seabed material"))
                });
                scenery.place_shoals(|p| dive.fish_clear(p));
                crate::sim::canopy::MAP.get_or_init(|| crate::sim::canopy::Canopy::bake(&scenery, true));
                complete(Step::Shoals);
                (scenery, sediment, dive)
            });
            Renderer::new(&gpu, out_format, w, h, models, reefs, &flags.pixels)
        });
        sys::memory_mark("çizici kuruldu", "renderer created");
        // Ekran kartına yüklenen üretim verisi (dokular, sahne geometrisi) artık gerekmez.
        let (obstacles, anemone) = (scenery.obstacles.clone(), scenery.anemone);
        let shore=crate::scene::env::residents::Walker::new(scenery.trails.clone());
        drop(scenery);
        sys::memory_mark("üretim verisi bırakıldı", "generation data released");
        let render_scale = opts.scale.unwrap_or_else(|| default_scale(w, h));
        renderer.resize(&gpu, w, h, render_scale);
        let mut world = World::new(opts.seed, w.max(1) as f32 / h.max(1) as f32, obstacles, anemone);
        world.fish_scale=opts.tune.factor(crate::tune::FISH);
        world.density=opts.tune.0[crate::tune::DENSITY];
        world.enter_cove(&dive);
        world.giant_scale = opts.tune.factor(crate::tune::GIANTS);
        world.giant_kind = opts.tune.0[crate::tune::GIANT_KIND];
        let mut hud = Hud::new();
        hud.dock.floating.layout=opts.layout;
        hud.dock.tune=opts.tune;
        hud.dock.live.open=opts.tab==8;
        hud.dock.tab=if hud.dock.live.open {1}else if opts.tab==9 {4}else{opts.tab};
        if opts.tab==9 {hud.dock.ocean_page=true;hud.dock.shore_camera=true;}
        hud.dock.window=(w,h);
        hud.dock.restore_extras(&opts.extras);
        hud.labels = opts.labels;
        hud.panel = opts.panel;
        if !opts.help {
            hud.help = 0.0;
        }
        let source = if opts.demo { Source::Demo { demo: Box::new(Demo::new(opts.seed)), acc: 10.0 } } else { real_source() };
        sys::memory_mark("dünya ve veri kaynağı", "world and data source");
        let painter = Painter::new();
        complete(Step::Life);
        sys::memory_mark("yazı tipleri", "fonts");
        Core {
            dive,
            shore,
            history: PoseHistory::default(),
            gpu,
            renderer,
            painter,
            flags,
            world,
            hud,
            source,
            time: 0.0,
            drift: 0.0,
            studio: opts.studio,
            hour_fixed: opts.hour,
            tod: opts.tod.filter(|i| *i < TIMES.len()),
            cursor: None,
            ui_scale: opts.ui_scale.unwrap_or(1.0),
            wallpaper: false,
            hud_area: None,
            frozen: false,
            render_scale,
            last_swim_time: None,
            lists: Vec::new(),
            art_study:0,
            bubbles: Vec::new(),
            known: HashMap::new(),
            primed: false,
            seed: opts.seed,
        }
    }

    pub fn pause_sampling(&self, pause:bool) {
        if let Source::Real{paused,..}=&self.source {paused.store(pause,Ordering::Relaxed);}
    }

    pub fn is_demo(&self) -> bool {
        matches!(self.source, Source::Demo { .. })
    }

    /// Gerçek süreçler ile gösterim verisi arasında geçiş yapar.
    pub fn set_demo(&mut self, on: bool) {
        if on == self.is_demo() {
            return;
        }
        self.hud.dock.live.reset();
        self.source = if on { Source::Demo { demo: Box::new(Demo::new(self.seed)), acc: 10.0 } } else { real_source() };
        // Balıkların hepsi değişeceği için tek tek bildirim gösterilmez.
        self.primed = false;
        let text = self.hud.t(if on { Msg::DemoData } else { Msg::RealProcesses });
        self.hud.say(text.to_string());
    }

    /// Dil değiştikten sonra çağrılır: metinler hemen, program adları ilk veriyle yenilenir.
    pub fn language_changed(&mut self) {
        self.hud.lang = lang::current();
        if let Source::Demo { acc, .. } = &mut self.source {
            // Demo verisi beklemeden yeni dilde üretilsin.
            *acc = 10.0;
        }
        // Adlar değiştiği için "girdi / gitti" bildirimi üretilmesin; eski dilde yazılmış
        // bildirimler de ekranda kalmasın.
        self.primed = false;
        self.hud.toasts.clear();
        // Bildirim yeni dilde yazılır; dilin adı kendi dilindedir.
        let now = lang::current();
        let msg = if lang::choice().is_some() { Msg::LanguageIs } else { Msg::LanguageFollowsWindows };
        self.hud.say(lang::fill(lang::in_lang(msg, now), &[now.native_name()]));
    }

    pub fn hour(&self) -> f32 {
        match self.tod {
            Some(i) => TIMES[i].0,
            None => self.hour_fixed.unwrap_or_else(sys::local_hour),
        }
    }

    pub(crate) fn recall_time(&mut self, tod:Option<usize>){
        self.hour_fixed=None;
        self.tod=tod;
    }

    pub fn tod(&self) -> Option<usize> {
        self.tod
    }

    /// Günün saatini sabitler (tanıtım görüntülerinde gün döngüsünü göstermek için); `None`
    /// bilgisayarın saatine döner.
    pub fn set_hour(&mut self, hour: Option<f32>) {
        self.hour_fixed = hour;
        self.tod = None;
    }

    fn tod_name(&self) -> &'static str {
        match self.tod {
            Some(i) => lang::text(TIMES[i].1),
            None => "",
        }
    }

    /// Günün saati: otomatik → sabah → öğle → gün batımı → gece → otomatik.
    pub fn cycle_time(&mut self) {
        self.tod = match self.tod {
            None => Some(0),
            Some(i) if i + 1 < TIMES.len() => Some(i + 1),
            Some(_) => None,
        };
        let text = match self.tod {
            Some(_) => self.tod_name().to_string(),
            None => self.hud.t(Msg::TimeSystemClock).to_string(),
        };
        self.hud.say(text);
    }

    pub fn out_size(&self) -> (u32, u32) {
        self.renderer.out_size()
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        let out=(w.max(8),h.max(8));
        let dock=&mut self.hud.dock;
        dock.window=out;
        let target=dock.tune.target(out,dock.rtx);
        let mut display=dock.tune;
        if !dock.rtx {display.0[crate::tune::ENABLE]=0;}
        let scene=display.scene(target);
        self.render_scale=scene.1 as f32/out.1 as f32;
        self.renderer.resize_scene(&self.gpu,out,scene);
        self.world.set_aspect(w.max(1) as f32 / h.max(1) as f32);
    }

    pub fn set_render_scale(&mut self, k: f32) {
        self.render_scale = k.clamp(0.3, 1.0);
        let (w, h) = self.out_size();
        self.renderer.resize(&self.gpu, w, h, self.render_scale);
    }

    pub fn camera(&self) -> Camera {
        let (w,h)=self.out_size();
        self.dive.camera(w as f32/h.max(1) as f32)
    }

    /// Anahtarı verilen programın balığının ekrandaki yeri (ör. "chrome").
    pub fn screen_pos_of(&self, key: &str) -> Option<(f32, f32)> {
        let (w, h) = self.out_size();
        let cam = self.camera();
        let f = self.world.fish.iter().find(|f| f.info.key.eq_ignore_ascii_case(key))?;
        cam.project(f.pos, w as f32, h as f32).map(|p| (p.0.x, p.0.y))
    }

    fn apply(&mut self, snap: Snapshot) {
        let mut now: HashMap<String, String> = HashMap::with_capacity(snap.entries.len());
        for e in &snap.entries {
            if e.category != Category::SystemHost {
                now.insert(e.key.clone(), e.title().to_string());
            }
        }
        if self.primed {
            let joined: Vec<&String> = now.iter().filter(|(k, _)| !self.known.contains_key(*k)).map(|(_, v)| v).collect();
            let left: Vec<&String> = self.known.iter().filter(|(k, _)| !now.contains_key(*k)).map(|(_, v)| v).collect();
            // Toplu değişimlerde (ör. veri kaynağı değişince) ekranı bildirimle doldurma.
            if joined.len() + left.len() <= 4 {
                for name in joined {
                    let text = lang::fill(self.hud.t(Msg::JoinedTank), &[name]);
                    self.hud.toast(text, ToastKind::Joined);
                }
                for name in left {
                    let text = lang::fill(self.hud.t(Msg::SwamAway), &[name]);
                    self.hud.toast(text, ToastKind::Left);
                }
            }
        }
        let primed = self.primed;
        self.known = now;
        self.primed = true;
        self.hud.dock.live.record(&snap);
        self.world.apply_snapshot(snap);
        // Çalışırken büyüyüp balinaya dönüşen program bildirilir (veri kaynağı değişirken değil).
        for (key, species) in std::mem::take(&mut self.world.evolved) {
            if let (true, true, Some(name)) = (primed, species.whale_class(), self.known.get(&key)) {
                let text = if species.giant(){format!("{name}  ·  {}",self.hud.t(species.name()))}else{lang::fill(self.hud.t(Msg::BecameWhale), &[name])};
                self.hud.toast(text, ToastKind::Grew);
            }
        }
    }

    /// Tanılama: örnek verideki bir programın belleğini (MB) değiştirir. Örnek veride değilse ya
    /// da program yoksa `false`.
    pub fn demo_memory(&mut self, key: &str, mem_mb: f32) -> bool {
        match &mut self.source {
            Source::Demo { demo, .. } => demo.set_memory(key, mem_mb),
            _ => false,
        }
    }

    fn poll_source(&mut self, dt: f32) -> Option<Snapshot> {
        match &mut self.source {
            Source::Real { rx, .. } => {
                let mut last = None;
                while let Ok(s) = rx.try_recv() {
                    last = Some(s);
                }
                last
            }
            Source::Demo { demo, acc } => {
                *acc += dt;
                if *acc >= 1.5 {
                    *acc = 0.0;
                    Some(demo.step(1.5))
                } else {
                    None
                }
            }
        }
    }

    /// Simülasyonu `dt` saniye ilerletir.
    pub fn tick(&mut self, dt: f32) {
        if self.frozen {
            return;
        }
        self.world.set_hour(self.hour());
        let dt = dt.clamp(0.0, 0.1);
        self.world.link=self.hud.dock.live.link;
        self.world.fish_scale=self.hud.dock.tune.factor(crate::tune::FISH);
        self.world.giant_scale=self.hud.dock.tune.factor(crate::tune::GIANTS);
        self.world.giant_kind=self.hud.dock.tune.0[crate::tune::GIANT_KIND];
        self.world.show_lanterns(self.studio.life);
        self.world.density=self.hud.dock.tune.0[crate::tune::DENSITY];
        self.world.apply_creatures(&mut self.hud.dock.creatures);
        self.world.flags_size=self.hud.dock.tune.factor(crate::tune::FLAGS);
        self.shore.step(&mut self.world,self.studio.reef,dt);
        self.time += dt as f64;
        self.drift += dt as f64 * (0.0035 + 0.012 * self.world.current() as f64);
        if let Some(snap) = self.poll_source(dt) {
            self.apply(snap);
        }
        let (w, h) = self.out_size();
        let cam = self.camera();
        self.world.observe_cove(&cam);
        // Panelin üstündeyken arkasındaki balık seçilmez; imleç bir bayrağın üstündeyse o
        // ülkeye bağlı balıklar vurgulanır.
        let over_panel = self.hud.over_panel(self.cursor);
        self.world.hovered = if over_panel { None } else { self.cursor.and_then(|c| self.world.pick(&cam, c.0, c.1, w as f32, h as f32)) };
        if self.hud.panel && self.hud.dock.live.open {
            if let Some(f)=self.world.hovered.and_then(|id|self.world.fish_by_id(id)) {
                self.hud.dock.live.follow(&f.info.key);
            }
        }
        // A pinned program may be filtered out by the global density slider.
        // Explicit species limits, including Hide, still take precedence.
        let live=&self.hud.dock.live;
        for f in &mut self.world.fish {
            f.spotlight=self.hud.panel && live.open && live.pinned &&
                f.info.key==live.selected && f.state!=crate::sim::State::Leaving;
        }
        self.world.highlight = match self.hud.flag_hover {
            Some(hud::FlagHover::Country(code)) if over_panel => Some(code),
            _ => None,
        };
        let flags = &mut self.flags;
        // Small bounded steering steps keep turns and feeding stable at low base rates.
        // Prepare a single set of GPU instances after all steps, even after a hitch.
        let span=dt*self.hud.dock.tune.factor(crate::tune::SPEED);
        let steps=(span*60.-0.01).ceil().clamp(1.,3.) as u32;
        for _ in 0..steps {
            self.world.update(span/steps as f32, &mut |code| flags.cell(code) as i32);
        }
        self.hud.update(dt);
    }

    /// Yazı alanı [sol, üst, sağ, alt]: seçilen alan pencerenin içindeyse o, değilse pencerenin tamamı.
    fn hud_rect(&self, w: u32, h: u32) -> [f32; 4] {
        match self.hud_area {
            Some((x, y, aw, ah)) if aw >= 320 && ah >= 240 && x >= 0 && y >= 0 && x + aw <= w as i32 && y + ah <= h as i32 => [x as f32, y as f32, (x + aw) as f32, (y + ah) as f32],
            _ => [0.0, 0.0, w as f32, h as f32],
        }
    }

    /// Ekran görüntüsü için: ilk veriyi bekler, sonra balıklar yerleşsin diye zamanı ileri sarar.
    pub fn warm_up(&mut self, seconds: f32) {
        if let Source::Real { rx, .. } = &self.source {
            if let Ok(snap) = rx.recv_timeout(Duration::from_secs(6)) {
                self.apply(snap);
            }
        } else if let Source::Demo { acc, .. } = &mut self.source {
            *acc = 10.0;
        }
        let steps = (seconds * 30.0) as u32;
        for _ in 0..steps {
            self.tick(1.0 / 30.0);
        }
    }

    /// Stills use the same lighting and wildlife as the live view without
    /// advancing animation history or changing the dock's hit regions.
    pub(crate) fn scene_globals(&self, cam: &Camera, hour: f32, (iw, ih): (u32, u32)) -> Globals {
        let look = scene::connected_look(hour, self.world.turbidity(), self.studio, cam.pos.z);
        // Gölgelendiriciler tek duyarlıklı çalışır; zaman, duyarlığın yettiği bir aralıkta sarılır.
        let shader_time = (self.time % SHADER_TIME_WRAP) as f32;
        let mut globals = scene::globals(cam, &look, shader_time, self.world.current(), (self.drift % 4096.0) as f32, iw, ih);
        use crate::tune::*;
        let t=self.hud.dock.tune;
        let prev=self.last_swim_time.filter(|t|(0.0..=0.18).contains(&(shader_time-*t))).unwrap_or(shader_time);
        self.shore.uniforms(&mut globals);
        globals.berth=scene::env::wreck::berth(self.studio.reef,t.0[WRECK]);
        globals.ocean=[t.0[WRECK] as f32,t.0[VISITORS] as f32,t.0[PREHISTORY] as f32,prev];
        self.hud.dock.creatures.style_visitors(&mut globals);
        if let Some(f)=self.world.fish.iter().filter(|f|f.species.whale_class() && f.visible(self.world.density))
            .min_by(|a,b|a.pos.y.total_cmp(&b.pos.y)) {
            globals.wake=[f.pos.x,f.pos.y,f.pos.z,f.shown_len(self.world.fish_scale)*if f.fwd.x<0.{-1.}else{1.}];
        }
        globals.misc[3]*=t.factor(LIGHT);
        for i in 0..3{globals.absorb[i]*=t.factor(HAZE);}
        globals.absorb[3]*=t.factor(GLOW);
        globals.coral=self.hud.dock.glows.uniforms(self.studio.reef,if self.studio.glow{t.factor(GLOW)}else{0.});
        globals.misc[2]*=t.factor(RAYS);
        globals.deep[1]=t.factor(JELLY);
        globals.deep[2]=t.factor(BLOOM);
        globals.deep[3]=t.factor(SHARP);
        globals
    }

    pub fn build(&mut self) -> Globals {
        let (ow, oh) = self.out_size();
        if (9..=15).contains(&self.art_study){self.shore.review(self.studio.reef,0.);}
        let cam = self.camera();
        let hour = self.hour();
        let size = self.renderer.size();
        let globals = self.scene_globals(&cam, hour, size);
        self.last_swim_time = Some(globals.cam_pos[3]);
        self.hud.dock.rendered = size;
        self.world.fill_fish(&mut self.lists);
        if self.hud.dock.rtx {
            let visible = self.world.fish.iter().filter(|f| f.visible(self.world.density)).map(|f| (f.id, f.species));
            self.history.update(&mut self.lists, visible);
        } else if !self.history.poses.is_empty() {
            self.history.poses.clear();
        }
        self.world.fill_bubbles(&mut self.bubbles);
        if self.art_study>=9 {
            for list in &mut self.lists{list.clear();}
            self.bubbles.clear();
            if (16..=17).contains(&self.art_study){
                let i=self.art_study-9;
                let mut f=FishInstance::new(glam::vec3(-0.68,-0.71,4.),glam::vec3(-1.,0.02,0.15).normalize(),glam::Vec3::Y,9.48,[3.5,0.68,0.,2.5],[1.,1.,1.,0.]);
                f.identify(ALL_SPECIES[i],143+i as u32,600.,1.);
                self.lists[i].push(f);
            }
        }
        self.painter.begin();
        self.hud.dock.scenes.hour=hour;
        self.hud.dock.scenes.reef=self.studio.reef;
        self.hud.dock.scenes.glow=self.studio.glow;
        self.hud.dock.scenes.garden=self.studio.garden;
        self.hud.dock.camera.guides(&mut self.painter,ow,oh);
        let area = self.hud_rect(ow, oh);
        let view = hud::View {
            world: &self.world,
            cam: &cam,
            w: ow as f32,
            h: oh as f32,
            area,
            scale: self.ui_scale.min((area[3] - area[1]) / (if self.wallpaper {595.} else {551.})).min((area[2] - area[0]) / 328.),
            cursor: self.cursor,
            hour,
            tod: self.tod_name(),
            demo: matches!(self.source, Source::Demo { .. }),
            wallpaper: self.wallpaper,
            studio: self.studio,
        };
        self.hud.draw(&mut self.painter, &mut self.flags, &view);
        for (cell, px) in self.flags.pending.drain(..) {
            self.renderer.write_flag_cell(&self.gpu, cell, &px);
        }
        globals
    }

    pub fn render(&mut self, view: &wgpu::TextureView) {
        let globals = self.build();
        let frame = Frame { globals, fish: &self.lists, bubbles: &self.bubbles };
        self.renderer.render(&self.gpu, &frame, Some(&mut self.painter), view);
    }

    /// Geçerli kareyi ekran dışında çizip RGBA piksel olarak verir.
    pub fn shot(&mut self) -> (u32, u32, Vec<u8>) {
        let globals = self.build();
        let frame = Frame { globals, fish: &self.lists, bubbles: &self.bubbles };
        let img = self.renderer.render_to_image(&self.gpu, &frame, Some(&mut self.painter));
        let (w, h) = self.renderer.out_size();
        (w, h, img)
    }

    /// Sol tık yem atar, sağ tık yakındaki balıkları ürkütür.
    pub fn click(&mut self, x: f32, y: f32, right: bool) {
        // Panele yapılan tıklama akvaryuma geçmez.
        if self.hud.over_panel(Some((x, y))) {
            if !right {
                if !self.wallpaper && self.hud.dock.floating.begin((x,y)) { return; }
                self.hud.dock.press((x,y));
                if self.wallpaper { self.hud.dock.drag=None; }
            }
            return;
        }
        let (w, h) = self.out_size();
        let cam = self.camera();
        let (ro, rd) = cam.ray(x, y, w as f32, h as f32);
        if rd.z.abs() < 1e-4 {
            return;
        }
        let hit = |zp: f32| ro + rd * ((zp - ro.z) / rd.z);
        if right {
            self.world.startle(hit(-1.0), 4.0);
            return;
        }
        // Use the same visible fish hit test as hover, at its actual depth.
        let target = self.world.pick(&cam, x, y, w as f32, h as f32);
        if self.world.feed_lantern(&cam,glam::Vec2::new(x,y),glam::Vec2::new(w as f32,h as f32),target){return;}
        let depth = target.and_then(|id| self.world.fish_by_id(id)).map_or(-1.5, |f| f.pos.z);
        let mut p = hit(depth);
        p.y = p.y.min(SURFACE_Y - 0.4).max(floor_height(p.x, p.z) + 0.6);
        self.world.feed_at(p, target);
    }
}

#[cfg(test)]
mod motion_tests {
    use super::*;

    fn sample(x: f32, bite: f32) -> FishInstance {
        let mut f = FishInstance::new(glam::Vec3::X * x, glam::Vec3::X, glam::Vec3::Y, 1., [x; 4], [1.; 4]);
        f.bite[0] = bite;
        f.life[0] = x * 0.125;
        f
    }

    #[test]
    fn process_giants_reset_velocity_and_jaw_on_species_change() {
        let mut history = PoseHistory::default();
        let mut lists = vec![Vec::new(); ALL_SPECIES.len()];
        let orca = SpeciesId::Orca.index();
        let meg = SpeciesId::Megalodon.index();
        lists[orca].push(sample(1., 0.1));
        history.update(&mut lists, [(37,SpeciesId::Orca)].into_iter());
        lists[orca][0] = sample(2., 0.2);
        history.update(&mut lists, [(37,SpeciesId::Orca)].into_iter());
        assert_eq!(lists[orca][0].last[0][3], 1.);
        assert_eq!(lists[orca][0].bite, [0.2, 0.1]);
        lists[orca].clear();
        lists[meg].push(sample(3., 0.3));
        history.update(&mut lists, [(37,SpeciesId::Megalodon)].into_iter());
        assert_eq!(lists[meg][0].last[0][3], 3.);
        assert_eq!(lists[meg][0].bite, [0.3, 0.3]);
        assert_eq!(history.poses.len(), 1);
        lists[meg].clear();
        history.update(&mut lists, std::iter::empty());
        assert!(history.poses.is_empty());
    }

    #[test]
    fn pose_history_stays_with_fish_and_resets_on_return() {
        let mut history = PoseHistory::default();
        let mut lists = vec![Vec::new(); ALL_SPECIES.len()];
        let s = SpeciesId::Sardine;
        let i = s.index();
        let a = (42, s);
        let b = (u32::MAX, s);
        lists[i] = vec![sample(1., 0.1), sample(2., 0.2), sample(3., 0.3)];
        history.update(&mut lists, [a, b].into_iter());
        let capacity = history.poses.capacity();
        assert_eq!(lists[i][0].bite, [0.1, 0.1]);

        // Two process fish swap order. The third is an independent lanternfish.
        lists[i] = vec![sample(4., 0.4), sample(5., 0.5), sample(6., 0.6)];
        history.update(&mut lists, [b, a].into_iter());
        assert_eq!(lists[i][0].last[0][3], 2.);
        assert_eq!(lists[i][0].bite, [0.4, 0.2]);
        assert_eq!(lists[i][0].life[..2], [0.50, 0.25]);
        assert_eq!(lists[i][1].life[..2], [0.625, 0.125]);
        assert_eq!(lists[i][1].last[3], [1.; 4]);
        assert_eq!(lists[i][2].bite, [0.6, 0.3]);
        assert_eq!(history.poses.capacity(), capacity);

        lists[i].truncate(1);
        history.update(&mut lists, [b].into_iter());
        assert_eq!(history.poses.len(), 1);
        lists[i][0] = sample(7., 0.);
        history.update(&mut lists, [a].into_iter());
        assert_eq!(lists[i][0].last[0][3], 7.);
        assert_eq!(lists[i][0].bite, [0., 0.]);

        lists[i].clear();
        let j = SpeciesId::Whale.index();
        lists[j].push(sample(8., 0.8));
        history.update(&mut lists, [(a.0, SpeciesId::Whale)].into_iter());
        assert_eq!(lists[j][0].bite, [0.8, 0.8]);
        assert_eq!(lists[j][0].life[..2], [1., 1.]);
    }
}
