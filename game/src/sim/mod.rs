//! Akvaryumun canlı tarafı: her program bir balık, her bağlantı bir baloncuk.
//!
//! RAM balığın boyunu, işlemci kullanımı yüzme hızını belirler. Balıklar hedeften hedefe
//! gezer, birbirlerinden ve kayalardan sakınır, köpekbalığından kaçar, yeme koşar.

use crate::fish::species::{species, Species, SpeciesId, SwimMode, ALL_SPECIES};
use crate::gfx::fishdraw::FishInstance;
use crate::gfx::renderer::BubbleInstance;
use crate::scene::env::{floor_height, Obstacle};
use crate::scene::{Camera, CAM_Z, SURFACE_Y};
use crate::sys::{Category, ProcEntry, Snapshot};
use crate::util::*;
use glam::{Vec2, Vec3};
use std::collections::HashMap;

mod behavior;
pub(crate) mod canopy;
mod lantern;
mod cleaner;
mod creatures;
mod school;
mod cove;
use behavior::{Disposition, Visit};

// A small ventilatory movement for bony fish. Sharks hold a narrow gape.
// Cetaceans get rare jaw adjustments only, never a gill-pumping loop.
fn idle_jaw(id:SpeciesId,seed:u32,t:f32,activity:f32)->f32 {
    let phase=hash2(seed as i32,1,711);
    let rate=hash2(seed as i32,2,713);
    let pulse=|clock:f32| {
        let u=clock.fract();
        smoothstep(0.,0.32,u)*smoothstep(0.86,0.42,u)
    };
    let u=(t*(0.081+0.048*rate)+phase).fract()*8.;
    let occasional=if u<1. {pulse(u)} else {0.};
    match id {
        SpeciesId::Orca|SpeciesId::Whale=>0.19*occasional,
        SpeciesId::Shark|SpeciesId::Megalodon=>0.064+0.035*pulse(t*(0.28+rate*0.15)+phase)+0.16*occasional,
        SpeciesId::Manta=>0.12+0.13*pulse(t*0.38+phase)+0.21*occasional,
        _=>{
            let amplitude=if matches!(id,SpeciesId::Grouper|SpeciesId::Bonito){0.14}else{0.215};
            amplitude*pulse(t*(0.62+0.45*rate)+phase)*(0.83+0.36*activity)+0.29*occasional
        }
    }
}

pub const MAX_BUBBLES: usize = 420;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    Entering,
    Roaming,
    Leaving,
}

/// One synchronized strike per fish. The held flake is still part of the
/// bubble budget and cannot be chased by another fish.
#[derive(Clone, Copy)]
struct Bite {
    origin: Vec3,
    age: f32,
    duration: f32,
}
impl Bite {
    fn new(origin: Vec3, length: f32) -> Self {
        Self { origin, age: 0., duration: 0.38 + 0.052 * length.min(5.) }
    }

    fn opening(self) -> f32 {
        let t = self.age / self.duration;
        smoothstep(0., 0.32, t) * smoothstep(0.82, 0.48, t)
    }
}

pub struct Fish {
    pub id: u32,
    pub info: ProcEntry,
    pub species: SpeciesId,
    pub pos: Vec3,
    pub fwd: Vec3,
    pub speed: f32,
    /// Sağa-sola ve yukarı-aşağı dönüş hızı (rad/sn). Birden değişmezler: balığın eylemsizliği vardır.
    yaw_rate: f32,
    pitch_rate: f32,
    pub roll: f32,
    pub len: f32,
    pub target_len: f32,
    pub load_scale: f32,
    gpu_load: Option<f32>,
    pub spotlight:bool,
    pub phase: f32,
    pub effort: f32,
    pub bend: f32,
    pub pect: f32,
    pub activity: f32,
    pub state: State,
    pub age: f32,
    pub seed: u32,
    pub hover: f32,
    bite: Option<Bite>,
    traits: Disposition,
    visit: Visit,
    contact: f32,
    leg: u32,
    goal: Vec3,
    goal_timer: f32,
    /// Şimdiki hedefe ne zamandır gidildiği (sn).
    goal_age: f32,
    /// Balığın sevdiği yer (x: -1..1, y ve z: 0..1). Hedefler bunun çevresinde seçilir;
    /// böylece balıklar ortada toplanmaz, akvaryumun her yanına yayılır.
    home: [f32; 3],
    pool:usize,
    tint: [f32; 3],
    appearance: crate::tune::creatures::Look,
    within_cap: bool,
    bubble_timer: f32,
    exhaust_timer: f32,
    burst: f32,
    /// Tür değiştiren balık bu kadar saniye daha parlar: göz dönüşümü kaçırmasın.
    glow: f32,
    flee_from: Vec3,
    pending_flags: Vec<u16>,
    pub school: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BubbleKind {
    Flag,
    Plain,
    Food,
    Captured(u32),
    Lantern(usize),
    Ripple,
}

pub struct Bubble {
    pub pos: Vec3,
    pub vel: Vec3,
    pub r: f32,
    pub cell: i32,
    pub age: f32,
    pub life: f32,
    pub phase: f32,
    pub kind: BubbleKind,
    pub pop: f32,
}

/// Bayrak hücresini ülke kodundan bulan işlev (atlas arayüz katmanında tutulur).
pub type FlagLookup<'a> = &'a mut dyn FnMut(u16) -> i32;

/// Reuse the four emission queues across substeps. The fish vector stays
/// in its original order until all deferred interactions have been resolved.
#[derive(Default)]
struct Events {
    new_goals: Vec<usize>,
    emit: Vec<(Vec3, u16, f32)>,
    exhaust: Vec<(Vec3, f32)>,
    eaten: Vec<Vec3>,
}

pub struct World {
    pub observer:Option<Vec3>,
    routes:Option<cove::Routes>,
    cleaner:Option<cleaner::Cleaner>,
    lanterns_on:bool,
    lanterns:[lantern::Lantern;lantern::COUNT],
    lantern_style:crate::tune::creatures::Look,
    cleaner_style:crate::tune::creatures::Look,
    process_styles:[crate::tune::creatures::Look;ALL_SPECIES.len()],
    pub fish_scale:f32, pub density:u32,pub flags_size:f32,
    pub link:crate::tune::live::Link,
    pub giant_scale:f32, pub giant_kind:u32,
    next_giant: SpeciesId,
    pub fish: Vec<Fish>,
    pub bubbles: Vec<Bubble>,
    pub time: f32,
    pub snapshot: Snapshot,
    pub hovered: Option<u32>,
    /// Vurgulanan ülke: bu ülkeye bağlantısı olan bütün balıklar parlar (paneldeki bayrak).
    pub highlight: Option<u16>,
    /// Son görüntülerde tür değiştiren programlar: (anahtar, yeni tür). Arayüz okuyup boşaltır.
    pub evolved: Vec<(String, SpeciesId)>,
    species: Vec<Species>,
    rng: Rng,
    pub shore_food:Option<(f32,f32)>,
    pub(crate) obstacles: Vec<Obstacle>,
    pub(crate) anemone: Vec3,
    next_id: u32,
    by_key: HashMap<String, u32>,
    view: Camera,
    school_goal: Vec3,
    school_timer: f32,
    shoal: school::Shoal,
    neighbors: Vec<school::Neighbor>,
    day: f32,
    day_target: f32,
    steering: Vec<(Vec3,f32,f32)>,
    feeding: Vec<Vec3>,
    mouths: Vec<(usize, Vec3)>,
    events: Events,
    vent_timer: f32,
    first_snapshot: bool,
    /// Yumuşatılmış sistem yükü: akıntı ve bulanıklık bunlardan türetilir.
    pub cpu_smooth: f32,
    pub mem_smooth: f32,
}

/// Bu kadar bellek kullanan sıradan bir program da balina olur: "balina" en çok yer kaplayandır.
pub const WHALE_MB: f32 = 2000.0;

/// Çalışırken balinaya dönüşmüş bir program bunun altına inince eski türüne döner. Eşikten
/// düşüktür ki belleği 2 GB çevresinde oynayan program durmadan tür değiştirmesin.
pub const WHALE_BACK_MB: f32 = 1600.0;

/// Tanınmayan programların türleri: adın özetine göre hep aynısı seçilir.
const OTHERS: [SpeciesId; 7] = [SpeciesId::Bream, SpeciesId::BlueTang, SpeciesId::YellowTang, SpeciesId::Idol, SpeciesId::Bream, SpeciesId::Clown, SpeciesId::Bonito];

pub fn species_for(cat: Category, key: &str, mem_mb: f32) -> SpeciesId {
    let h = hash_str(key);
    let ordinary = matches!(cat, Category::Dev | Category::Chat | Category::Media | Category::Office | Category::Other);
    if mem_mb >= WHALE_MB && ordinary {
        return SpeciesId::Whale; // 2 GB'ı aşan her sıradan program balinadır
    }
    match cat {
        Category::Browser => SpeciesId::Whale,
        Category::Security => SpeciesId::Shark,
        Category::SystemHost => SpeciesId::Sardine,
        Category::Dev => SpeciesId::Bonito,
        Category::Chat => SpeciesId::Clown,
        Category::Media => [SpeciesId::BlueTang, SpeciesId::YellowTang, SpeciesId::Idol][(h % 3) as usize],
        Category::Office => SpeciesId::Bream,
        Category::Core => SpeciesId::Grouper,
        Category::Graphics => SpeciesId::Manta,
        Category::Other => OTHERS[(h % 7) as usize], // tanınmayan program hep aynı türü alır
    }
}

/// Yaşayan bir balığın, programının şimdiki belleğine göre olması gereken türü. Belleği büyüyüp
/// eşiği aşan program balinaya dönüşür; dönüşmüş olan, belleği `WHALE_BACK_MB` altına inene dek
/// balina kalır.
pub fn species_now(current: SpeciesId, cat: Category, key: &str, mem_mb: f32) -> SpeciesId {
    // Programın bellekten bağımsız, kendi türü. Tarayıcı gibi zaten balina olanlar geri dönmez.
    let own = species_for(cat, key, 0.0);
    if current.whale_class() && own != SpeciesId::Whale && mem_mb >= WHALE_BACK_MB {
        SpeciesId::Whale
    } else {
        species_for(cat, key, mem_mb)
    }
}

/// Bu kadar bellek kullanan program, türünün temel boyundadır. Bellek, Görev Yöneticisi'nin
/// gösterdiği sayıdır (özel çalışma kümesi); ortak sayfalar sayılmadığı için değerler küçüktür.
pub const BASE_MB: f32 = 50.0;

fn target_len(sp: &Species, mem_mb: f32) -> f32 {
    let k = (mem_mb.max(0.25) / BASE_MB).powf(0.3).clamp(sp.beh.min_scale, sp.beh.max_scale);
    sp.beh.base_len * k
}

// The usual 50 MB curve would saturate long before a visiting giant arrives.
// Keep the big silhouettes sensitive to changes even at several gigabytes.
fn process_length(sp: &Species, e: &ProcEntry) -> f32 {
    let mb = e.mem_mb.max(0.);
    let scale = if e.key == crate::sys::RESIDENT {
        0.42 + 0.73 * mb / (mb + 480.)
    } else if sp.id.giant() {
        0.64 + 0.56 * mb / (mb + 2800.)
    } else if sp.id == SpeciesId::Whale {
        0.70 + 2.2 * mb / (mb + 560.)
    } else {
        return target_len(sp, mb);
    };
    sp.beh.base_len * scale
}

fn activity_for(cpu: f32) -> f32 {
    1.0 - (-cpu.max(0.0) / 8.0).exp()
}

/// Hedefe "varıldı" sayılan uzaklık. Boyla doğru orantılı olsaydı balina için her hedef
/// hemen varılmış sayılır, balina saniyede birkaç kez hedef değiştirip titrerdi.
fn reach_radius(len: f32) -> f32 {
    (0.6 + len * 0.25).min(2.5)
}

/// En yüksek dönüş hızı (rad/sn): küçük balık kıvrak, balina ağırdır.
fn turn_limit(sp: &Species, len: f32) -> f32 {
    sp.beh.turn_rate / len.max(0.4).powf(0.55)
}

impl Fish {
    fn take_flake(&mut self, b: &mut Bubble) {
        let bite = Bite::new(b.pos, self.len);
        self.bite = Some(bite);
        b.kind = BubbleKind::Captured(self.id);
        b.age = 0.;
        b.life = bite.duration * 0.55;
    }

    fn up(&self) -> Vec3 {
        let right = self.fwd.cross(Vec3::Y).normalize_or_zero();
        let (s, c) = self.roll.sin_cos();
        right.cross(self.fwd) * c + right * s
    }

    /// Approximate the lip center in the moving jaw's frame. Include the head
    /// sway and turning offsets from fish.wgsl, particularly visible on sharks.
    fn mouth_pos(&self, sp: &Species, scale: f32) -> Vec3 {
        let open = self.bite.map_or(0., Bite::opening);
        let (x, y) = match self.species {
            SpeciesId::Shark => (0.428 - 0.005 * open, -0.032 - 0.022 * open),
            SpeciesId::Manta => (0.422, 0.003 - 0.007 * open),
            SpeciesId::Orca => (0.499, -0.021-0.022*open),
            SpeciesId::Megalodon => (0.427-0.004*open, -0.050-0.021*open),
            SpeciesId::Whale => (0.501, -0.005 - 0.027 * open),
            SpeciesId::Grouper => (0.507 - 0.012 * open, -0.002 - 0.033 * open),
            SpeciesId::YellowTang | SpeciesId::Idol => (0.507, -0.002 - 0.010 * open),
            _ => (0.504 - 0.004 * open, -0.004 - 0.018 * open),
        };
        let s = 0.5 - x;
        let [a, b, c] = sp.swim.env;
        let wave = (TAU / sp.swim.wavelength * s - self.phase).sin()
            * sp.swim.tail_amp * self.effort * (a + b * s + c * s * s).max(0.) * 0.43;
        let turn = 0.5 * self.bend * (s - sp.swim.pivot).powi(2);
        let (y, z) = match sp.swim.mode {
            SwimMode::Lateral => (y, wave + turn),
            SwimMode::DorsoVentral => (y + wave, turn * 0.5),
            SwimMode::Ray => (y, 0.),
        };
        let up = self.up();
        self.pos + (self.fwd * x + up * y + self.fwd.cross(up) * z) * self.shown_len(scale)
    }

    pub fn shown_len(&self,scale:f32)->f32 { self.len * scale * self.appearance.scale() * self.load_scale }
    fn passes_density(&self,density:u32)->bool{self.species.giant() || hash_u32(self.seed)%100<density}
    pub fn visible(&self,density:u32)->bool {
        if self.appearance.cap==u8::MAX {self.spotlight || self.passes_density(density)} else {self.within_cap}
    }
    /// Balığın şu an yöneldiği hedef (tanılama ve sınamalar için).
    pub fn goal(&self) -> Vec3 {
        self.goal
    }
}

impl World {
    pub fn new(seed: u64, aspect: f32, obstacles: Vec<Obstacle>, anemone: Vec3) -> World {
        World {
            observer:None, routes:None,
            link:Default::default(),fish_scale:1.,density:100,flags_size:1.,giant_scale:0.80,giant_kind:0,next_giant:SpeciesId::Orca,
            fish: Vec::new(),
            bubbles: Vec::new(),
            time: 0.0,
            cleaner:None,
            lantern_style:crate::tune::creatures::Look::new(crate::tune::creatures::LANTERN),
            cleaner_style:crate::tune::creatures::Look::new(crate::tune::creatures::CLEANER),
            process_styles:std::array::from_fn(crate::tune::creatures::Look::new),
            lanterns_on:false,
            lanterns:[lantern::Lantern::default();lantern::COUNT],
            snapshot: Snapshot::default(),
            hovered: None,
            highlight: None,
            evolved: Vec::new(),
            species: ALL_SPECIES.iter().map(|id| species(*id)).collect(),
            rng: Rng::new(seed),
            shore_food:None,
            obstacles,
            anemone,
            next_id: 1,
            by_key: HashMap::new(),
            view: Camera::new(aspect, 0.0),
            school_goal: Vec3::new(0.0, 2.0, -3.0),
            school_timer: 0.0,
            shoal: school::Shoal::default(),
            neighbors: Vec::new(),
            day: 1.,
            day_target: 1.,
            steering: Vec::new(),
            feeding: Vec::new(),
            mouths: Vec::new(),
            events: Events::default(),
            vent_timer: 1.0,
            first_snapshot: true,
            cpu_smooth: 10.0,
            mem_smooth: 0.5,
        }
    }

    pub fn set_aspect(&mut self, aspect: f32) {
        self.view = Camera::new(aspect, 0.0);
    }

    /// Verilen derinlikte görüş alanının merkezi (y) ve yarı boyutları.
    fn frustum(&self, z: f32) -> (f32, f32, f32) {
        let (hw, hh) = self.view.half_extent(z);
        let t = (CAM_Z - z) / CAM_Z;
        let yc = lerp(self.view.pos.y, self.view.target.y, t);
        (yc, hw, hh)
    }

    fn pick_goal(&mut self, sp_index: usize, len: f32, around: Option<(Vec3, f32)>, home: Option<([f32; 3],f32)>) -> Vec3 {
        let beh = self.species[sp_index].beh;
        for _ in 0..12 {
            let (x, y, z);
            if let Some((c, r)) = around {
                let o = self.rng.in_sphere() * r;
                x = c.x + o.x;
                z = (c.z + o.z * 0.7).clamp(beh.z_range.0, beh.z_range.1);
                y = c.y + o.y.abs() * 0.7 + 0.2;
            } else {
                // Yuvası olan balık onun çevresinde, olmayan (sürü) her yerde gezer.
                // Büyük balık yuvasından daha uzağa açılır: akvaryumu boydan boya geçer. Yoksa
                // dönüş çemberi yuvasının çevresine sığmaz ve aynı yerde dönüp durur.
                let big = saturate((len - 2.0) / 4.0);
                let (sx, sy, sz) = (lerp(0.6, 1.4, big), lerp(0.4, 0.6, big), lerp(0.3, 0.6, big));
                let (fx, fy, fz) = match home {
                    Some((h,r)) => ((h[0] + self.rng.sym() * sx*r).clamp(-1.0, 1.0), (h[1] + self.rng.sym() * sy*r).clamp(0.0, 1.0), (h[2] + self.rng.sym() * sz*r).clamp(0.0, 1.0)),
                    None => (self.rng.sym(), self.rng.f32(), self.rng.f32()),
                };
                z = lerp(beh.z_range.0, beh.z_range.1, fz);
                let (_, hw, _) = self.frustum(z);
                x = fx * (hw * 0.9 - len * 0.5).max(1.5);
                y = lerp(crate::scene::FLOOR_Y + 0.6, SURFACE_Y - 0.6, lerp(beh.y_range.0, beh.y_range.1, fy));
            }
            let (yc, _, hh) = self.frustum(z);
            let lo = (floor_height(x, z) + 0.45 + len * 0.3).max(yc - hh * 0.93);
            let hi = (SURFACE_Y - 0.5 - len * 0.25).min(yc + hh * 0.9);
            if hi <= lo {
                continue;
            }
            let p = Vec3::new(x, y.clamp(lo, hi), z);
            if self.obstacles.iter().all(|o| o.pos.distance(p) > o.r + len * 0.6 + 0.3) {
                return p;
            }
        }
        Vec3::new(0.0, 1.0, -2.0)
    }

    /// In addition to the resident, one guest can wear a special whale-class model. Preserve its identity
    /// across snapshots, even when RAM rankings swap. Other whales keep their
    /// regular models. A departing giant must finish swimming out first.
    fn giant_assignment(&mut self, entries:&[ProcEntry])->Option<(usize,SpeciesId)> {
        if self.giant_kind==3 || self.giant_scale<=0. {return None}
        let eligible=|e:&ProcEntry| e.key != crate::sys::RESIDENT && !e.school && species_for(e.category,&e.name,WHALE_MB)==SpeciesId::Whale;
        let mut owner=None;
        if let Some(f)=self.fish.iter().find(|f|f.info.key != crate::sys::RESIDENT && f.species.giant()) {
            if f.state==State::Leaving{return None}
            if let Some(i)=entries.iter().position(|e|e.key==f.info.key && eligible(e) && e.mem_mb>=WHALE_BACK_MB) {
                owner=Some((i,f.species));
            }
        }
        let (index,auto)=if let Some(existing)=owner{existing}else{
            let (index,_)=entries.iter().enumerate().filter(|(_,e)|eligible(e) && e.mem_mb>=WHALE_MB)
                .max_by(|(_,a),(_,b)|a.mem_mb.total_cmp(&b.mem_mb).then_with(||b.key.cmp(&a.key)))?;
            (index, if entries.iter().any(|e| e.key == crate::sys::RESIDENT) { SpeciesId::Megalodon } else { self.next_giant })
        };
        let chosen=match self.giant_kind {1=>SpeciesId::Orca,2=>SpeciesId::Megalodon,_=>auto};
        self.next_giant=if chosen==SpeciesId::Orca{SpeciesId::Megalodon}else{SpeciesId::Orca};
        Some((index,chosen))
    }

    fn spawn(&mut self, info: ProcEntry, entering: bool, special:Option<SpeciesId>) {
        // Sürüye katılan her program sardalyadır; ötekiler ailesine göre tür alır.
        let sid = special.unwrap_or_else(||if info.school { SpeciesId::Sardine } else { species_for(info.category, &info.name, info.mem_mb) });
        let si = sid.index();
        let seed = (hash_str(&info.key) & 0xffff_ffff) as u32;
        let tlen = process_length(&self.species[si], &info);
        let initial=if sid.giant() && info.key != crate::sys::RESIDENT {tlen*self.giant_scale}else{tlen};
        let home = [hash2(seed as i32, 1, 11) * 2.0 - 1.0, hash2(seed as i32, 2, 11), hash2(seed as i32, 3, 11)];
        let pool=self.routes.as_ref().map_or(0,|r|r.allocate(&self.fish,seed,info.school,self.density,sid.whale_class()));
        let (pos,fwd,goal,state)=if let Some(routes)=&self.routes{
            let (pos,fwd,goal)=routes.start(pool,initial*self.fish_scale*self.process_styles[si].scale(),info.school,entering,&mut self.rng);
            (pos,fwd,goal,if entering{State::Entering}else{State::Roaming})
        }else{
        let goal = if info.school { self.school_goal + self.rng.in_sphere() * 2.5 } else { self.pick_goal(si, tlen, None, Some((home,1.))) };
        let (pos, fwd, state) = if entering {
            // Ekranın yan kenarının dışından yüzerek girer.
            let side = if self.rng.chance(0.5) { -1.0 } else { 1.0 };
            let (_, hw, _) = self.frustum(goal.z);
            let p = Vec3::new(side * (hw + tlen * 0.8 + 1.0), goal.y, goal.z);
            (p, Vec3::new(-side, 0.0, 0.0), State::Entering)
        } else {
            let a = self.rng.range(0.0, TAU);
            (goal, Vec3::new(a.cos(), 0.0, a.sin() * 0.4).normalize(), State::Roaming)
        };
        (pos,fwd,goal,state)
        };
        let mut r = Rng::new(seed as u64);
        let tint = [1.0 + r.sym() * 0.07, 1.0 + r.sym() * 0.06, 1.0 + r.sym() * 0.07];
        let id = self.next_id;
        self.next_id += 1;
        self.by_key.insert(info.key.clone(), id);
        let school = info.school;
        let activity = activity_for(info.cpu);
        self.fish.push(Fish {
            id,
            info,
            species: sid,
            pos,
            fwd,
            speed: 0.5,
            yaw_rate: 0.0,
            pitch_rate: 0.0,
            roll: 0.0,
            len: if entering { initial } else { initial * 0.97 },
            target_len: tlen,
            load_scale:1.,gpu_load:None,spotlight:false,
            phase: r.range(0.0, TAU),
            effort: 0.5,
            bend: 0.0,
            pect: r.range(0.0, TAU),
            activity,
            state,
            age: 0.0,
            seed,
            traits: Disposition::new(seed),
            visit: Visit::Cruise,
            contact: 0.,
            leg: 0,
            hover: 0.0,
            bite: None,
            pool,
            goal: if entering || self.routes.is_some() { goal } else { goal + Vec3::new(a_small(&mut r), 0.0, 0.0) },
            goal_timer: r.range(2.0, 9.0),
            goal_age: 0.0,
            home,
            tint,
            appearance:self.process_styles[si],
            within_cap:true,
            bubble_timer: r.range(1.0, 7.0),
            exhaust_timer: r.range(0.0, 2.0),
            burst: 0.0,
            glow: 0.0,
            flee_from: Vec3::ZERO,
            pending_flags: Vec::new(),
            school,
        });
    }

    /// Yeni sistem görüntüsünü balıklara yansıtır: doğanlar girer, kapananlar yüzüp gider.
    pub fn apply_snapshot(&mut self, snap: Snapshot) {
        let first = self.first_snapshot;
        self.first_snapshot = false;
        let mut seen: HashMap<&str, ()> = HashMap::with_capacity(snap.entries.len());
        for e in &snap.entries {
            seen.insert(e.key.as_str(), ());
        }
        // Artık olmayan programların balıkları ayrılır.
        for f in &mut self.fish {
            if f.state != State::Leaving && !seen.contains_key(f.info.key.as_str()) {
                f.state = State::Leaving;
                if self.routes.is_some(){f.age=0.;}
                f.burst = 0.0;
            }
        }
        self.by_key.retain(|k, _| seen.contains_key(k.as_str()));
        // Bu görüntüde tür değiştiren balıkların yeri ve boyu: kabarcık bulutu için.
        let mut changed: Vec<(Vec3, f32)> = Vec::new();
        let giant=self.giant_assignment(&snap.entries);
        for (index,e) in snap.entries.iter().enumerate() {
            let special = if e.key == crate::sys::RESIDENT {
                Some(SpeciesId::Orca)
            } else {
                giant.filter(|(slot,_)| *slot == index).map(|(_,species)| species)
            };
            match self.by_key.get(&e.key).copied() {
                Some(id) => {
                    if let Some(f) = self.fish.iter_mut().find(|f| f.id == id) {
                        // School membership belongs to this sample, not to the birth of the fish.
                        f.school = e.school;
                        let now = special.unwrap_or_else(|| if e.school { SpeciesId::Sardine }
                            else { species_now(f.species, e.category, &e.name, e.mem_mb) });
                        if now != f.species {
                            f.species = now;
                            f.bite = None;
                            f.visit = Visit::Cruise;
                            f.contact = 0.;
                            // Carry the current length across the change in either direction.
                            // Yeni türün gezdiği derinliğe gitsin diye hedefi hemen yenilenir.
                            f.goal_timer = 0.0;
                            f.glow = 3.5;
                            changed.push((f.pos, f.len));
                            self.evolved.push((e.key.clone(), now));
                        }
                        let sp = &self.species[f.species.index()];
                        f.target_len = process_length(sp, e);
                        f.activity = lerp(f.activity, activity_for(e.cpu), 0.6);
                        for c in &e.fresh {
                            if f.pending_flags.len() < 4 {
                                f.pending_flags.push(*c);
                            }
                        }
                        f.info = e.clone();
                    }
                }
                None => self.spawn(e.clone(), !first, special),
            }
        }
        // Dönüşüm bir kabarcık bulutunun içinde olur: model değişimi göze batmaz.
        for (pos, len) in changed {
            for _ in 0..(18 + (len * 4.0) as usize).min(44) {
                let o = self.rng.in_sphere() * (0.4 + len * 0.3);
                let r = self.rng.range(0.07, 0.22);
                self.plain_bubble(pos + o, r);
            }
        }
        for f in &mut self.fish { f.gpu_load=snap.gpu.app(&f.info.key); }
        self.snapshot = snap;
        self.refresh_caps();
    }

    /// Give the clicked fish the first flake at its lips. All other flakes
    /// scatter at the cursor, following the same rules as open-water feeding.
    pub fn feed_at(&mut self, at: Vec3, target: Option<u32>) {
        let first = self.bubbles.len();
        self.drop_food(at, target);
        let Some(id) = target else { return };
        let Some(f) = self.fish.iter_mut().find(|f| f.id == id) else { return };
        if f.bite.is_some() || !f.visible(self.density) || f.state == State::Leaving || f.burst > 0. {
            return;
        }
        let Some(flake) = self.bubbles[first..].iter_mut().find(|b| b.kind == BubbleKind::Food) else { return };
        let mouth = f.mouth_pos(&self.species[f.species.index()], self.fish_scale);
        let lead = 0.09 + flake.r + (f.speed * 0.15).min(0.45);
        flake.pos = mouth + f.fwd * lead + f.up() * flake.r * 0.4;
        flake.vel = f.fwd * f.speed * 0.25 - Vec3::Y * 0.12;
        f.take_flake(flake);
    }

    /// Yem at: tıklanan noktaya birkaç tane serpilir.
    pub fn feed(&mut self, at: Vec3) {
        self.drop_food(at, None);
    }

    fn drop_food(&mut self, at: Vec3, target: Option<u32>) {
        self.shore_food=Some((self.time,at.x));
        // Keep click bursts bounded, even under rapid input. Reserve space
        // for network bubbles, then fan out in a loose spiral.
        let available = (MAX_BUBBLES - 48).saturating_sub(self.bubbles.len());
        if available < 2 { return; }
        if let Some(r) = &mut self.routes {
            if !r.permit(at, at) { return; }
            // Move the gathering when the next handful is thrown. Existing
            // bites finish and uneaten leftovers dissolve over a few frames.
            for b in &mut self.bubbles {
                if b.kind == BubbleKind::Food {
                    b.pop = b.pop.max(0.001);
                }
            }
            r.gather(at, target, &mut self.fish, self.density, self.fish_scale);
        }
        self.bubbles.push(Bubble { pos: at, vel: Vec3::ZERO, r: 1.12, cell: -1, age: 0.0,
            life: 0.82, phase: 0.0, kind: BubbleKind::Ripple, pop: 0.0 });
        let start = self.rng.range(0.0,TAU);
        for i in 0..13.min(available-1) {
            let phase = start + i as f32 * 2.39996;
            let strength = self.rng.range(0.45,1.95);
            let offset = Vec3::new(phase.cos(),phase.sin()*0.67,self.rng.sym()*0.56);
            let o = offset * self.rng.range(0.08,0.34);
            let pos = if self.routes.as_ref().is_some_and(|r| !r.permit(at, at + o)) { at } else { at + o };
            self.bubbles.push(Bubble {
                pos,
                vel: offset * strength - Vec3::Y * 0.18,
                r: self.rng.range(0.066,0.139),
                cell: -1,
                age: 0.0,
                life: self.rng.range(9.0,15.0),
                phase: self.rng.range(0.0, TAU),
                kind: BubbleKind::Food,
                pop: 0.0,
            });
        }
        for _ in 0..5 {
            let p = at + self.rng.in_sphere()*0.31;
            let r = self.rng.range(0.026,0.064);
            self.plain_bubble(p,r);
        }
    }

    /// Ürküt: noktanın yakınındaki balıklar hızla kaçışır.
    pub fn startle(&mut self, at: Vec3, radius: f32) {
        if self.routes.is_some() {
            self.disperse(at);
            return;
        }
        for f in &mut self.fish {
            let d = Vec2::new(f.pos.x - at.x, f.pos.y - at.y).length();
            if d < radius + f.len * 0.5 && f.state == State::Roaming && f.len < 4.0 {
                f.burst = 1.1 + 0.6 * (1.0 - d / (radius + f.len * 0.5));
                f.flee_from = Vec3::new(at.x, at.y, f.pos.z);
            }
        }
        for _ in 0..10 {
            let o = self.rng.in_sphere() * 0.5;
            let r = self.rng.range(0.03, 0.08);
            self.plain_bubble(at + o, r);
        }
    }

    fn plain_bubble(&mut self, pos: Vec3, r: f32) {
        if self.bubbles.len() >= MAX_BUBBLES {
            return;
        }
        let phase = self.rng.range(0.0, TAU);
        self.bubbles.push(Bubble { pos, vel: Vec3::new(0.0, 0.6 + r * 6.0, 0.0), r, cell: -1, age: 0.0, life: 60.0, phase, kind: BubbleKind::Plain, pop: 0.0 });
    }

    pub fn update(&mut self, dt: f32, flag_cell: FlagLookup) {
        let dt = dt.clamp(0.0, 0.1);
        if dt <= 0.0 {
            return;
        }
        // Zaman yalnızca salınım evreleri için kullanılır; duyarlık yitmesin diye sarılır.
        self.time = (self.time + dt) % 32768.0;
        let t = self.time;
        if self.lanterns_on {
            for (i,f) in self.lanterns.iter_mut().take(self.lantern_style.cap as usize).enumerate(){
                f.update(t,i,self.fish_scale*self.lantern_style.scale(),dt,self.routes.is_some());
            }
        }
        self.cpu_smooth = lerp(self.cpu_smooth, self.snapshot.cpu_total, damp(0.5, dt));
        if self.snapshot.mem_total_gb > 0.0 {
            self.mem_smooth = lerp(self.mem_smooth, self.snapshot.mem_used_gb / self.snapshot.mem_total_gb, damp(0.5, dt));
        }

        self.day = lerp(self.day, self.day_target, damp(0.45, dt));
        self.school_timer -= dt;
        self.sample_neighbors(dt);

        // --- Yönelim: önce herkes için istenen yön ve hız hesaplanır -----------
        let n = self.fish.len();
        // (istenen yön, istenen hız, dönüş çarpanı)
        self.steering.clear();
        self.feeding.clear();
        self.feeding.extend(self.bubbles.iter().filter(|b| b.kind == BubbleKind::Food && b.pop == 0.0 && b.life - b.age >= 0.6).map(|b| b.pos));
        for i in 0..n {
            let f = &self.fish[i];
            let sp = &self.species[f.species.index()];
            let beh = &sp.beh;
            // Derinlik yönü bastırılır: balıklar çoğunlukla yandan görünür, kameraya dümdüz
            // yüzen balık (özellikle balina) karanlık bir top gibi görünürdü.
            let to_goal = f.goal - f.pos;
            let mut dir = if self.routes.is_some(){to_goal.normalize_or_zero()}else{Vec3::new(to_goal.x, to_goal.y, to_goal.z * 0.6).normalize_or_zero()};
            let mut speed_k = f.pace(self.day);

            if f.state == State::Leaving {
                let exit = if let Some(r) = &self.routes {
                    let away = self.observer.map_or(Vec3::ZERO, |p| (f.pos - p).normalize_or_zero());
                    let mut exit = f.fwd + away * 0.6;
                    r.avoid(f, f.shown_len(self.fish_scale), &mut exit);
                    exit.try_normalize().unwrap_or(f.fwd)
                } else {
                    let side = if f.pos.x >= 0.0 { 1.0 } else { -1.0 };
                    Vec3::new(side, 0.05, -0.1).normalize()
                };
                self.steering.push((exit, beh.speed_max * f.len * 1.5, 1.5));
                continue;
            }

            let visible = f.visible(self.density);
            if visible && f.state == State::Roaming && f.burst <= 0. && f.bite.is_none() {
                if f.school {
                    let (shoal,goal)=self.routes.as_ref().map_or((&self.shoal,self.school_goal),|r|r.shoal(f));
                    let (course, speed) = shoal.steer(f,goal);
                    dir = course;
                    speed_k *= speed;
                } else {
                    dir = f.approach(dir);
                }
            }

            if let Some(r)=&self.routes {if visible {dir+=r.curious(f);}}
            // Yem: en yakın taneye yönel.
            if self.routes.is_none() && !self.feeding.is_empty() && f.len < 5.0 && f.burst <= 0.0 && f.bite.is_none() && visible {
                let mut best: Option<(f32, Vec3)> = None;
                for p in &self.feeding {
                    let d = p.distance(f.pos);
                    if d < 11.0 && best.map(|b| d < b.0).unwrap_or(true) {
                        best = Some((d, *p));
                    }
                }
                if let Some((d, p)) = best {
                    dir = (p - f.mouth_pos(sp, self.fish_scale)).normalize_or_zero();
                    speed_k = 1.6 + 0.8 * (1.0 - d / 11.0);
                }
            }

            let mut push = Vec3::ZERO;
            let mut coh = Vec3::ZERO;
            let mut ali = Vec3::ZERO;
            let mut near = 0.0;
            let at_meal = self.routes.as_ref().is_some_and(|r| r.at_meal(f.id));
            for o in &self.neighbors {
                if !visible { break; }
                if o.id == f.id {
                    continue;
                }
                let d = f.pos - o.pos;
                let dist2 = d.length_squared();
                // A half-scale fish at a meal shouldn't be pushed out by
                // the invisible outline of a full-size neighbour.
                let range = if at_meal {
                    (f.shown_len(self.fish_scale) + o.shown_len) * 0.43 + 0.19
                } else if f.school && o.school { 0.42 * (f.len + o.len) } else { (f.len + o.len) * 0.36 + 0.25 };
                let flock = o.species == f.species && beh.schooling > 0.;
                let reach = if f.school { 2.4 } else { 5.0 };
                let threat = o.predator && beh.timid > 0. && o.len > f.len*1.5;
                if dist2 < 1e-8 || (dist2 >= range*range && (!flock || dist2 >= reach*reach) && !threat) {
                    continue;
                }
                let dist = dist2.sqrt();
                // Ayrılma: çarpışmamak için.
                // Küçük balık büyüğe yol verir; büyük balık küçüğü pek umursamaz.
                if dist < range {
                    push += d / dist * ((range - dist) / range) * (o.len / f.len).clamp(0.25, 3.0) * 2.4;
                }
                // Yırtıcıdan kaçış.
                if threat {
                    let fear = (2.5 + o.len)*(1.15 - 0.30*f.traits.bold);
                    if dist < fear {
                        let ahead = o.fwd.dot(d / dist).max(0.0);
                        push += d / dist * (1.0 - dist / fear) * beh.timid * (1.2 + 2.0 * ahead);
                        speed_k = speed_k.max(1.0 + 1.2 * (1.0 - dist / fear) * beh.timid);
                    }
                }
                // Sürü: aynı türden yakındakilerle hizalan ve bir arada kal.
                if flock {
                    if dist < reach {
                        coh += o.pos;
                        ali += o.fwd;
                        near += 1.0;
                    }
                }
            }
            if near > 0.0 {
                let center = coh / near;
                let w = beh.schooling * if f.school { self.routes.as_ref().map_or(&self.shoal, |r| r.shoal(f).0).cohesion() } else { 1. - 0.82*f.contact };
                dir += (center - f.pos).normalize_or_zero() * 0.55 * w + (ali / near).normalize_or_zero() * 0.9 * w;
            }
            // Eating takes precedence over rejoining the school. Keep the
            // body separation, camera clearance and obstacle steering below.
            let mut meal_speed = None;
            if let Some(r) = &self.routes {
                if visible {
                    if let Some((toward, speed)) = r.approach_meal(f, sp, self.fish_scale, &self.feeding) {
                        dir = toward;
                        meal_speed = Some(speed);
                    }
                }
                if f.burst > 0. {
                    dir = (f.pos - f.flee_from).normalize_or_zero();
                }
            }
            dir += push;
            if let Some(eye)=self.observer{
                // Anticipate the passing diver without pulling every shoal
                // when the camera is at its normal wallpaper position.
                let len=f.shown_len(self.fish_scale);
                let away=f.pos+f.fwd*(0.4*f.speed)-eye;
                let margin=1.38+len*0.61;
                let d=away.length();
                if d<margin {
                    dir+=away.normalize_or_zero()*(3.2*(1.-d/margin));
                }
            }

            let mut edge=0.0;
            if let Some(routes)=&self.routes {
                edge=routes.avoid(f,f.shown_len(self.fish_scale),&mut dir);
            }else{
            // Kayalar ve mercanlar.
            for o in &self.obstacles {
                let d = f.pos - o.pos;
                let range = if f.visit.reef() { o.r + f.shown_len(self.fish_scale)*0.35 + 0.13 } else { o.r + f.len * 0.55 + 0.4 };
                let dist2 = d.length_squared();
                if dist2 < range*range && dist2 > 1e-8 {
                    let dist = dist2.sqrt();
                    dir += d / dist * ((range - dist) / range) * 3.2;
                }
            }
            // Taban, yüzey ve görüş alanının kenarları. Ağır dönen balık duvarı geç fark ederse
            // dışarı taşar; bu yüzden sınırlar balığın dönüş yarıçapı kadar ilerisinden yoklanır.
            // Yoklama kısa tutulur: uzun olsaydı duvara yakın bir hedefe giden büyük balık, hedefe
            // varmadan geri itilir, sonra yeniden hedefe döner ve böyle gidip gelirdi.
            let radius = f.speed / turn_limit(sp, f.len).max(0.05);
            let probe = f.pos + f.fwd * (radius * 0.8).min(2.5);
            if let Some(map)=canopy::MAP.get().filter(|m|m.guide) {
                let ahead=f.pos+f.fwd*(0.55*f.speed+0.37).min(1.75);
                let approach=map.deficit(ahead,f,self.fish_scale);
                let now=map.deficit(f.pos,f,self.fish_scale);
                dir.y+=(approach.max(now)+0.6).clamp(0.,1.55)*1.86;
            }
            let (yc, hw, hh) = self.frustum(probe.z);
            let clearance = if f.visit.reef() { 0.20 + 0.26*f.shown_len(self.fish_scale) } else { 1.2 + f.len*0.22 };
            let floor = (floor_height(probe.x, probe.z) + clearance).max(yc - hh * 0.96 + 0.26);
            let low = floor - probe.y.min(f.pos.y);
            if low > 0.0 {
                dir.y += low * 1.6;
            }
            let top = (SURFACE_Y - 0.3 - f.len * 0.2).min(yc + hh * 0.9 - f.len * 0.14);
            let high = probe.y.max(f.pos.y) - (top - 0.6);
            if high > 0.0 {
                dir.y -= high * 1.6;
                edge += high * 0.3;
            }
            if f.state == State::Roaming {
                let lim = (hw * 0.95 - f.len * 0.45).max(1.0);
                let over = probe.x.abs().max(f.pos.x.abs()) - lim;
                if over > 0.0 {
                    let side = if probe.x.abs() > f.pos.x.abs() { probe.x.signum() } else { f.pos.x.signum() };
                    dir.x -= side * over * 2.0;
                    edge += over * 0.3;
                }
                let far = probe.z.max(f.pos.z) - (beh.z_range.1 + 0.3);
                if far > 0.0 {
                    dir.z -= far * 1.2;
                    edge += far * 0.25;
                }
                let near_z = (beh.z_range.0 - 0.3) - probe.z.min(f.pos.z);
                if near_z > 0.0 {
                    dir.z += near_z * 1.2;
                }
            }
            }
            // Duvara yaklaşan balık biraz yavaşlar: dönmesi kolaylaşır.
            speed_k *= 1.0 - 0.25 * edge.min(1.0);
            // Ürkme: kaynağından uzağa fırla.
            if f.burst > 0.0 && self.routes.is_none() {
                let away = (f.pos - f.flee_from).normalize_or_zero();
                dir = dir * 0.25 + away * 2.0 + Vec3::new(0.0, 0.0, -0.3);
                speed_k = speed_k.max(2.6);
            }

            let mut dir = dir.normalize_or_zero();
            if dir == Vec3::ZERO {
                dir = f.fwd;
            }
            // Balıklar dik yüzmez: yunuslama açısı sınırlıdır.
            // A feeding fish can bank down after a sinking flake. Use the
            // displayed size here, as we already do for clearance at a meal.
            let max_pitch = if meal_speed.is_some() {
                lerp(0.94, 0.49, smoothstep(1.0, 3.2, f.shown_len(self.fish_scale)))
            } else if f.len > 3.0 { 0.28 } else { 0.6 };
            let horiz = Vec2::new(dir.x, dir.z).length().max(1e-4);
            let pitch = (dir.y / horiz).atan().clamp(-max_pitch, max_pitch);
            dir = Vec3::new(dir.x / horiz * pitch.cos(), pitch.sin(), dir.z / horiz * pitch.cos());

            let vary = 0.82 + 0.36 * vnoise2(t * 0.13 + (f.seed & 1023) as f32, 3.7, f.seed);
            let cruise = lerp(beh.speed_idle, beh.speed_max, f.activity) * f.len * vary;
            let cap = beh.speed_max * f.len * 1.25;
            let mut speed = (cruise * speed_k).min(cap.max(cruise));
            let mut turn = 1.0 + 0.6 * edge.min(1.0);
            if let Some(arrival) = meal_speed {
                // Even a small fish on the outer bank can sprint along a
                // clear lane. Brake again as it approaches the gathering.
                let sprint = 1.55 + 1.85 * smoothstep(1.3, 3.15, arrival);
                speed = arrival.min(cap.max(sprint)) * (1. - edge.min(1.) * 0.35);
                turn *= 1.4 + 0.52 * (1. - smoothstep(0.7, 1.8, arrival));
            } else if self.routes.is_some() && f.burst > 0. {
                speed = cap.clamp(2.15, 3.8) * (1. - edge.min(1.) * 0.35);
            }
            self.steering.push((dir, speed, turn));
        }

        // --- Hareket ve canlandırma -------------------------------------------------
        let mut events = std::mem::take(&mut self.events);
        let Events { new_goals, emit, exhaust, eaten } = &mut events;
        for (i, f) in self.fish.iter_mut().enumerate() {
            let sp = &self.species[f.species.index()];
            let beh = &sp.beh;
            let (want, want_speed, turn_boost) = self.steering[i];
            let target=self.link.factor(f.info.cpu,f.gpu_load);
            f.load_scale=lerp(f.load_scale,target,damp(1.15,dt));
            f.age += dt;
            if let Some(mut bite) = f.bite {
                bite.age += dt;
                f.bite = (bite.age < bite.duration && f.state != State::Leaving && f.visible(self.density)).then_some(bite);
            }
            f.burst = (f.burst - dt).max(0.0);
            f.glow = (f.glow - dt).max(0.0);
            if f.species.giant() && f.info.key != crate::sys::RESIDENT {
                f.len=lerp(f.len,f.target_len*self.giant_scale.max(0.05),damp(2.8,dt));
            }else{
                let rate = if f.len > 1.1 * f.target_len { 2.4 } else { 0.85 };
                f.len = lerp(f.len, f.target_len, damp(rate, dt));
            }

            // Dönüş hızı boyla ters orantılıdır: küçük balık kıvrak, balina ağırdır.
            let mut max_turn = turn_limit(sp, f.len) * turn_boost;
            if f.burst > 0.0 {
                max_turn *= 2.5;
            }
            // Dönüş hızının kendisi de birden değişmez: balığın eylemsizliği vardır ve bu, boy
            // büyüdükçe artar. İstenen yön bir anda değişse bile (yeni hedef, başka bir balıktan
            // sakınma) balina yumuşak bir yay çizerek döner; sağa-sola titremez.
            let mut response = (7.0 / f.len.max(0.5).powf(0.8)).clamp(0.9, 12.0);
            let feeding_pass = self.routes.as_ref().is_some_and(|r| r.at_meal(f.id)) && f.burst <= 0.;
            if feeding_pass {
                response = response.max(7.5);
            }
            if f.burst > 0.0 {
                response = response.max(8.0);
            }
            // Düzeltme kazancı eylemsizliğe göre seçilir: böylece yön hedefi aşıp geri dönmez.
            let gain = (response / 4.0).min(2.2);
            // Sağa-sola dönüş ile yukarı-aşağı eğilme ayrı ayrı yapılır. Tek bir "en kısa yol"
            // dönüşü, geri dönen balığı dikine takla attırırdı; gerçek balık yatay döner.
            let max_pitch = if feeding_pass {
                lerp(0.94, 0.49, smoothstep(1.0, 3.2, f.shown_len(self.fish_scale)))
            } else if f.burst > 0.0 { 0.8 } else if f.len > 3.0 { 0.28 } else { 0.6 };
            let yaw0 = f.fwd.z.atan2(f.fwd.x);
            let pitch0 = f.fwd.y.clamp(-1.0, 1.0).asin();
            let dyaw = wrap_angle(want.z.atan2(want.x) - yaw0);
            let dpitch = want.y.clamp(-1.0, 1.0).asin().clamp(-max_pitch, max_pitch) - pitch0;
            let ang = dyaw.abs().max(dpitch.abs());
            f.yaw_rate = lerp(f.yaw_rate, (dyaw * gain).clamp(-max_turn, max_turn), damp(response, dt));
            f.pitch_rate = lerp(f.pitch_rate, (dpitch * gain).clamp(-max_turn * 0.7, max_turn * 0.7), damp(response, dt));
            let yaw = yaw0 + f.yaw_rate * dt;
            let bound = max_pitch.max(pitch0.abs());
            let pitch = (pitch0 + f.pitch_rate * dt).clamp(-bound, bound);
            f.fwd = Vec3::new(pitch.cos() * yaw.cos(), pitch.sin(), pitch.cos() * yaw.sin());
            // Artı değer: balık kendi sağına dönüyor.
            let turn = f.yaw_rate;

            // Keskin dönüşte balık yavaşlar (büyük balık daha çok): dönüş çemberi daralır.
            // Hız da boya göre ağırlaşır: balina yavaş hızlanır, yavaş durur.
            let slow = 1.0 - lerp(0.35, 0.5, saturate((f.len - 2.0) / 4.0)) * (ang / 1.6).min(1.0);
            let accel = (if want_speed > f.speed { 2.4 } else { 1.1+1.2*f.contact }) * f.traits.pace / f.len.max(1.0).powf(0.45);
            let prev_speed = f.speed;
            // Short bouts alternate with gliding for small schooling fish only.
            // Keep mouth tracking and escape manoeuvres in control during a strike.
            let intermittent=matches!(f.species,SpeciesId::Sardine|SpeciesId::Bream|SpeciesId::BlueTang|SpeciesId::YellowTang|SpeciesId::Clown);
            let glide=if intermittent && f.burst<=0. && f.bite.is_none() && f.state==State::Roaming && self.feeding.is_empty() {
                let k=hash2(f.seed as i32,3,77);
                let cycle=(f.age*(1.16+0.88*k)+k).fract();
                smoothstep(0.32,0.61,cycle)*smoothstep(1.0,0.86,cycle)*(1.-0.68*f.activity.min(1.))
            }else{0.};
            let drive=if intermittent && f.burst<=0. && f.bite.is_none() && self.feeding.is_empty(){1.065-0.19*glide}else{1.};
            f.speed = lerp(f.speed, want_speed * slow * drive, damp(accel, dt));
            if let Some(r) = &self.routes {
                let len=f.shown_len(self.fish_scale);
                r.advance(f,len,dt);
            } else {
                f.pos += f.fwd * f.speed * dt;
                if let Some(map) = canopy::MAP.get().filter(|m|m.guide) {
                    f.pos.y += map.deficit(f.pos,f,self.fish_scale).max(0.);
                }
            }
            // Kuyruk vuruşu kat edilen yola bağlıdır; duran balık da hafifçe kıpırdar.
            let beat = f.speed / (sp.swim.stride * f.len) + 0.3;
            f.phase = (f.phase + TAU * beat * dt*(1.-0.74*glide)) % (TAU * 64.0);
            let max_abs = beh.speed_max * f.len;
            let surge = ((f.speed - prev_speed) / dt / max_abs.max(0.1)).max(0.0);
            let effort = (0.42 + 0.7 * (f.speed / max_abs.max(0.1)).min(1.3) + 0.5 * surge.min(1.5)).min(1.5);
            f.effort = lerp(f.effort, effort*(1.-0.68*glide), damp(if intermittent{9.}else{4.}, dt));
            let curvature = (turn * f.len / f.speed.max(0.25 * f.len)).clamp(-1.5, 1.5);
            f.bend = lerp(f.bend, curvature, damp(5.0, dt));
            f.roll = lerp(f.roll, f.bank(turn), damp(response.clamp(1.5,4.6), dt));
            let scull = 2.2 + 3.5 * (1.0 - (f.speed / max_abs.max(0.1)).min(1.0));
            f.pect += (scull+0.6*turn.abs().min(2.)+0.38*glide+1.7*f.contact)*dt;
            let lit = f.spotlight || Some(f.id) == self.hovered || f.glow > 0.0 || self.highlight.map(|c| f.info.countries.iter().any(|x| x.0 == c)).unwrap_or(false);
            let target_hover = if lit { 1.0 } else { 0.0 };
            f.hover = lerp(f.hover, target_hover, damp(9.0, dt));

            match f.state {
                State::Entering => {
                    let (_, hw, _) = {
                        let (hw, hh) = self.view.half_extent(f.pos.z);
                        (0.0, hw, hh)
                    };
                    if self.routes.is_some() && f.age>0.6 || self.routes.is_none() && (f.pos.x.abs() < hw * 0.85 || f.age > 12.0) {
                        f.state = State::Roaming;
                    }
                }
                State::Roaming => {
                    f.goal_timer -= dt;
                    f.goal_age += dt;
                    if f.school {
                        f.goal = self.routes.as_ref().map_or(self.school_goal,|r|r.shoal(f).1);
                    } else {
                        // Follow the partner's live course, retaining a side
                        // gap and easing off if the process closes or evolves.
                        if let Visit::Play(id) = f.visit {
                            if let Some(o) = self.neighbors.iter().find(|o| o.id == id && o.species == f.species) {
                                let lane = o.fwd.cross(Vec3::Y) * f.traits.slot.z.signum() * (0.42 + 0.35*(o.len+f.len));
                                f.goal = f.goal.lerp(o.pos + o.fwd*1.6 + lane, damp(2.7, dt));
                            } else {
                                f.goal_timer = 0.;
                            }
                        }
                        // Hedef, balığın dönüş çemberinin içinde ve yanında/arkasında kalıyorsa balık
                        // ona hiç varamaz; çevresinde daire çizip durur. O zaman yeni hedef seçilir
                        // (birkaç saniyede bir en çok bir kez: art arda hedef değiştirmesin).
                        let to = f.goal - f.pos;
                        let dist = to.length();
                        f.at_station(dt,dist,self.fish_scale);
                        let radius = f.speed / turn_limit(sp, f.len).max(0.05);
                        let off_course = dist > 1e-3 && f.fwd.dot(to / dist) < 0.5;
                        let orbiting = f.goal_age > 4.0 && off_course && dist < radius * 1.8;
                        let visiting = f.visit.reef() || f.visit == Visit::Investigate;
                        if f.goal_timer <= 0.0 || (!visiting && (dist < reach_radius(f.len) || orbiting)) {
                            new_goals.push(i);
                        }
                    }
                }
                State::Leaving => {}
            }

            // Bağlantı baloncukları: ağızdan çıkar.
            let mouth = f.pos + f.fwd * f.shown_len(self.fish_scale) * 0.48;
            if f.visible(self.density) && f.state != State::Leaving {
                if let Some(c) = f.pending_flags.pop() {
                    emit.push((mouth, c, f.len));
                    f.bubble_timer = f.bubble_timer.max(1.5);
                } else if !f.info.countries.is_empty() {
                    f.bubble_timer -= dt;
                    if f.bubble_timer <= 0.0 {
                        // Bağlantısı çok olan daha sık baloncuk çıkarır.
                        let total: u32 = f.info.countries.iter().map(|c| c.1).sum();
                        let mut pick = (hash_u32(f.seed ^ (t * 1000.0) as u32) % total.max(1)) as i64;
                        let mut code = f.info.countries[0].0;
                        for (c, k) in &f.info.countries {
                            pick -= *k as i64;
                            if pick < 0 {
                                code = *c;
                                break;
                            }
                        }
                        emit.push((mouth, code, f.len));
                        f.bubble_timer = (9.0 / (total as f32).sqrt().max(1.0)).clamp(2.2, 9.0) * (0.7 + 0.6 * hash2(f.id as i32, (t * 10.0) as i32, 5));
                    }
                }
                // İşlemciyi yoran program "soluk soluğa" kalır: solungaçlardan küçük kabarcıklar.
                if f.activity > 0.5 {
                    f.exhaust_timer -= dt * (f.activity - 0.3) * 3.0;
                    if f.exhaust_timer <= 0.0 {
                        f.exhaust_timer = 0.35;
                        exhaust.push((f.pos + (f.fwd*0.25 + Vec3::Y*0.05)*f.shown_len(self.fish_scale), (0.02 + f.len * 0.012).min(0.07)));
                    }
                }
            }
        }
        for i in new_goals.drain(..) {
            self.fish[i].leg = self.fish[i].leg.wrapping_add(1);
            if let Some((visit,goal,wait)) = self.visit(i).filter(|(_,g,_)|
                self.routes.as_ref().is_none_or(|r|r.permit(self.fish[i].pos,*g))) {
                let f = &mut self.fish[i];
                f.visit = visit;
                f.goal = goal;
                f.goal_age = 0.;
                f.goal_timer = wait;
                continue;
            }
            if let Some(r)=&self.routes {
                let f=&mut self.fish[i];
                f.goal=r.goal(f,f.shown_len(self.fish_scale),&mut self.rng);
                f.visit=Visit::Cruise;
                f.goal_timer=self.rng.range(6.,15.);
                f.goal_age=0.;
                continue;
            }
            let (si, len, is_clown, home, pos, fwd) = {
                let f = &self.fish[i];
                (f.species.index(), f.len, f.species == SpeciesId::Clown, f.territory(self.day), f.pos, f.fwd)
            };
            // Palyaço balıkları anemondan pek uzaklaşmaz.
            let around = if is_clown && self.rng.chance(0.8) { Some((self.anemone, 2.6)) } else { None };
            // Birkaç aday arasından, yeterince uzakta ve balığın önüne düşen seçilir. Böylece
            // balık olduğu yerde dönüp durmaz; özellikle büyük balıklar uzun yaylar çizer.
            let min_dist = (len * 0.9).max(3.0);
            let turn_weight = (len / 4.0).clamp(0.2, 1.5);
            let mut best: Option<(f32, Vec3)> = None;
            for _ in 0..6 {
                let g = self.pick_goal(si, len, around, Some(home));
                let to = g - pos;
                let dist = to.length();
                let ahead = if dist > 1e-3 { fwd.dot(to / dist) } else { -1.0 };
                let mut score = ahead * turn_weight + dist.min(12.0) / 12.0;
                if dist < min_dist {
                    score -= 2.0;
                }
                if best.map(|b| score > b.0).unwrap_or(true) {
                    best = Some((score, g));
                }
            }
            let g = best.map(|b| b.1).unwrap_or(pos);
            let wait = self.rng.range(8.0, 19.0);
            let f = &mut self.fish[i];
            f.visit = Visit::Cruise;
            f.goal = g;
            f.goal_timer = wait;
            f.goal_age = 0.0;
        }
        for (pos, code, len) in emit.drain(..) {
            if self.bubbles.len() >= MAX_BUBBLES {
                break;
            }
            let cell = flag_cell(code);
            let r = (0.17 + len * 0.035).min(0.36) * self.rng.range(0.9, 1.1);
            let phase = self.rng.range(0.0, TAU);
            self.bubbles.push(Bubble { pos, vel: Vec3::new(0.0, 0.5, 0.0), r, cell, age: 0.0, life: 60.0, phase, kind: BubbleKind::Flag, pop: 0.0 });
        }
        for (pos, r) in exhaust.drain(..) {
            self.plain_bubble(pos, r);
        }

        // Görüş alanından çıkan ayrılmış balıklar silinir.
        let view = &self.view;
        self.fish.retain(|f| {
            if f.state != State::Leaving {
                return true;
            }
            if self.routes.is_some(){return f.age<7.;}
            let (hw, _) = view.half_extent(f.pos.z);
            f.pos.x.abs() < hw + f.len + 2.0 && f.age < 3600.0
        });

        // Kumdan sızan hava kabarcıkları.
        self.vent_timer -= dt;
        if self.vent_timer <= 0.0 {
            self.vent_timer = self.rng.range(0.12, 0.6);
            let vents = [Vec3::new(-6.2, 0.0, -7.0), Vec3::new(8.6, 0.0, -9.5), Vec3::new(1.0, 0.0, -13.0)];
            let v = vents[self.rng.below(vents.len())];
            let p = Vec3::new(v.x + self.rng.sym() * 0.15, floor_height(v.x, v.z) + 0.05, v.z + self.rng.sym() * 0.15);
            let r = self.rng.range(0.02, 0.06);
            // Keep decorative vents from crowding out network flags and
            // feeding strikes when several release bursts coincide.
            if self.bubbles.iter().filter(|b| b.kind == BubbleKind::Plain).take(32).count() < 32 {
                self.plain_bubble(p, r);
            }
        }

        // --- Baloncuklar ve yem -------------------------------------------------------
        let current = self.current();
        // Compute jaw anchors once per eligible fish, not once per flake.
        // Giants cruise past food instead of chasing it, but can still filter it.
        self.mouths.clear();
        if !self.feeding.is_empty() {
            for (i, f) in self.fish.iter().enumerate() {
                if f.visible(self.density) && f.state != State::Leaving && f.bite.is_none() && f.burst <= 0. {
                    self.mouths.push((i, f.mouth_pos(&self.species[f.species.index()], self.fish_scale)));
                }
            }
        }
        for b in &mut self.bubbles {
            b.age += dt;
            if b.pop > 0.0 {
                b.pop += dt * 6.0;
                continue;
            }
            match b.kind {
                BubbleKind::Ripple => {}
                BubbleKind::Food => {
                    let flutter = t * 3.4 + b.phase;
                    if let Some(r) = &self.routes {
                        r.drift_flake(b, dt, flutter, current);
                    } else {
                        let drift = Vec3::new(current*0.31+0.34*flutter.sin(), -0.26-b.r*2.1+0.085*(2.0*flutter).sin(),0.16*flutter.cos());
                        b.vel = b.vel.lerp(drift,damp(1.95,dt));
                        let floor = floor_height(b.pos.x, b.pos.z) + b.r;
                        if b.pos.y > floor {
                            b.pos += b.vel * dt;
                        } else {
                            b.pos.y = floor;
                            b.life = b.life.min(b.age + 1.8);
                        }
                    }
                    // A dissolving flake shouldn't reappear at full opacity.
                    if b.life - b.age < 0.6 {
                        if b.age > b.life { b.pop = 1.; }
                        continue;
                    }
                    let mut nearest = None;
                    let mut best = f32::INFINITY;
                    for &(i, mouth) in &self.mouths {
                        let f = &self.fish[i];
                        let size = f.shown_len(self.fish_scale);
                        let reach = (0.09 + b.r * 0.55 + size * 0.11).min(0.56);
                        let delta = b.pos - mouth;
                        let d = delta.length_squared();
                        if d < best && d < reach * reach && f.bite.is_none() && delta.dot(f.fwd) > -reach * 0.45 {
                            best = d;
                            nearest = Some(i);
                        }
                    }
                    if let Some(i) = nearest {
                        self.fish[i].take_flake(b);
                    } else if self.lanterns_on {
                        if let Some((i,f))=self.lanterns.iter_mut().take(self.lantern_style.cap as usize).enumerate().find(|(_,f)|f.close_to(b)) {
                            f.eat(i,b);
                        }
                    }
                }
                BubbleKind::Lantern(index) => {
                    if let Some(p)=self.lanterns[index].follow(b){eaten.push(p);}
                }
                BubbleKind::Captured(id) => {
                    let owner = self.fish.iter().find(|f| f.id == id && f.visible(self.density));
                    if let Some((f, bite)) = owner.and_then(|f| f.bite.map(|bite| (f, bite))) {
                        let mouth = f.mouth_pos(&self.species[f.species.index()], self.fish_scale);
                        let k = smoothstep(0., 0.86, b.age / b.life);
                        b.pos = (bite.origin + b.vel * b.age).lerp(mouth, k);
                        if b.age >= b.life {
                            b.pop = 1.;
                            eaten.push(mouth);
                        }
                    } else {
                        b.pop = 1.;
                    }
                }
                _ => {
                    // Büyük kabarcık hızlı yükselir; yükselirken sağa sola yalpalar.
                    let rise = 0.75 + b.r * 2.6;
                    b.vel.y = lerp(b.vel.y, rise, damp(2.5, dt));
                    let wob = b.r.min(0.25) * 1.6;
                    b.vel.x = (t * 2.3 + b.phase).sin() * wob + current * 0.35;
                    b.vel.z = (t * 1.9 + b.phase * 1.7).cos() * wob * 0.5;
                    b.pos += b.vel * dt;
                    if b.pos.y > SURFACE_Y - b.r * 0.6 {
                        b.pop = 0.001;
                    }
                }
            }
            if b.age > b.life {
                b.pop = b.pop.max(0.001);
            }
        }
        self.bubbles.retain(|b| b.pop < 1.0);
        for mouth in eaten.drain(..) {
            self.plain_bubble(mouth, 0.035);
        }
        self.tend_station(dt);
        self.events = events;
    }

    /// Akıntı gücü: işlemci ne kadar doluysa su o kadar hareketli.
    pub fn current(&self) -> f32 {
        0.12 + 0.88 * smoothstep(5.0, 85.0, self.cpu_smooth)
    }

    /// Bulanıklık: bellek dolmaya yaklaştıkça su bulanır.
    pub fn turbidity(&self) -> f32 {
        smoothstep(0.72, 0.97, self.mem_smooth)
    }

    #[cfg(test)]
    pub fn fish_instances(&self) -> Vec<Vec<FishInstance>> {
        let mut lists=Vec::new();
        self.fill_fish(&mut lists);
        lists
    }

    pub fn fill_fish(&self,lists:&mut Vec<Vec<FishInstance>>) {
        lists.resize_with(ALL_SPECIES.len(),Vec::new);
        for list in lists.iter_mut(){list.clear();}
        for f in &self.fish {
            if !f.visible(self.density){continue}
            let up = f.up();
            let sp = &self.species[f.species.index()];
            // Balina ve vatoz dönerken gövdelerini daha az büker.
            let bend = if sp.swim.mode == SwimMode::Lateral { f.bend } else { f.bend * 0.5 };
            let mut instance = FishInstance::new(f.pos, f.fwd, up, f.shown_len(self.fish_scale), [f.phase, f.effort, bend, f.pect], [f.tint[0], f.tint[1], f.tint[2], f.hover]);
            f.appearance.tint(&mut instance.tint);
            let rest=idle_jaw(f.species,f.seed,self.time,f.activity);
            instance.bite = [rest.max(0.68*f.peck()).max(f.bite.map_or(0., Bite::opening)); 2];
            instance.identify(f.species, f.seed, f.age, self.time);
            lists[f.species.index()].push(instance);
        }
        if self.lanterns_on {
            for (i,fish) in self.lanterns.iter().take(self.lantern_style.cap as usize).enumerate(){
                let mut instance=fish.draw(self.time,i);
                self.lantern_style.tint(&mut instance.tint);
                lists[SpeciesId::Sardine.index()].push(instance);
            }
            if let Some(wrasse)=&self.cleaner {
                let mut instance=wrasse.draw(self.fish_scale*self.cleaner_style.scale());
                self.cleaner_style.tint(&mut instance.tint);
                lists[SpeciesId::Sardine.index()].push(instance);
            }
        }
    }

    pub fn fill_bubbles(&self,instances:&mut Vec<BubbleInstance>) {
        instances.clear();
        // Cove's inspection spot is close to the lens. Scale the rendered
        // flakes with fish size and cap their apparent size on a close pass.
        // Leave the swimming, contact and bite radii in world units.
        let food_scale = if self.routes.is_some() {
            (0.19 + self.fish_scale * 0.34).clamp(0.26, 0.52)
        } else { 1. };
        let close_up = |p: Vec3| self.observer.map_or(1., |eye| (p.distance(eye) / 3.8).min(1.));
        instances.extend(self.bubbles
            .iter()
            .filter(|b|b.kind!=BubbleKind::Flag || self.flags_size>0.)
            .map(|b| {
                if b.kind == BubbleKind::Ripple {
                    let k = saturate(b.age / b.life);
                    let size = if self.routes.is_some() {0.52 * close_up(b.pos)} else {1.};
                    let r = b.r * size * (0.15 + (1.0 - (1.0-k).powi(3)));
                    return BubbleInstance { pos_r: [b.pos.x,b.pos.y,b.pos.z,r], par: [-1.0,(1.0-k).powi(2),k,2.0] };
                }
                if matches!(b.kind, BubbleKind::Food | BubbleKind::Captured(_) | BubbleKind::Lantern(_)) {
                    let alpha = if matches!(b.kind, BubbleKind::Captured(_) | BubbleKind::Lantern(_)) {
                        smoothstep(1., 0.48, b.age / b.life)
                    } else {
                        (1.0-b.pop).max(0.0)*smoothstep(0.0,0.6,b.life-b.age)
                    };
                    let radius = b.r * food_scale * alpha.sqrt() * close_up(b.pos);
                    return BubbleInstance { pos_r: [b.pos.x,b.pos.y,b.pos.z,radius], par: [-1.0,alpha,b.phase,1.0] };
                }
                let fade_in = smoothstep(0.0, 0.25, b.age);
                let (r, alpha) = if b.pop > 0.0 { (b.r * (1.0 + 0.5 * b.pop), (1.0 - b.pop).max(0.0)) } else { (b.r * (0.5 + 0.5 * fade_in), 1.0) };
                BubbleInstance { pos_r: [b.pos.x, b.pos.y, b.pos.z, if b.kind==BubbleKind::Flag{r*self.flags_size}else{r}], par: [b.cell as f32, alpha, b.phase, 0.0] }
            }));
    }

    /// Fare imlecinin altındaki balığı bulur (kameraya en yakın olanı).
    pub fn pick(&self, cam: &Camera, px: f32, py: f32, w: f32, h: f32) -> Option<u32> {
        let mut best: Option<(f32, u32)> = None;
        for f in &self.fish {
            if !f.visible(self.density){continue}
            let Some((c, depth)) = cam.project(f.pos, w, h) else { continue };
            let px_per_unit = h / (2.0 * depth * (cam.fov_y * 0.5).tan());
            // Balığın ekrandaki izdüşümü: boyu yönüne göre kısalır.
            let along = Vec2::new(f.fwd.dot(cam.right()), -f.fwd.dot(cam.up()));
            let half_len = (f.shown_len(self.fish_scale) * 0.5 * px_per_unit * along.length()).max(9.0);
            let half_h = (f.shown_len(self.fish_scale) * 0.17 * px_per_unit).max(9.0);
            let axis = if along.length() > 0.05 { along.normalize() } else { Vec2::X };
            let d = Vec2::new(px - c.x, py - c.y);
            let (lx, ly) = (d.dot(axis), d.dot(Vec2::new(-axis.y, axis.x)));
            if (lx / (half_len + 4.0)).powi(2) + (ly / (half_h + 4.0)).powi(2) <= 1.0 && best.map(|b| depth < b.0).unwrap_or(true) {
                best = Some((depth, f.id));
            }
        }
        best.map(|b| b.1)
    }

    pub fn fish_by_id(&self, id: u32) -> Option<&Fish> {
        self.fish.iter().find(|f| f.id == id)
    }
}

fn a_small(r: &mut Rng) -> f32 {
    r.sym() * 0.01
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sys::demo::Demo;

    mod behavior;

    pub(super) fn entry(key: &str, cat: Category, mem_mb: f32, cpu: f32) -> ProcEntry {
        ProcEntry { key: key.to_string(), name: format!("{key}.exe"), detail: String::new(), category: cat, school: false, mem_mb, cpu, procs: 1, pid: 1, conns: 0, countries: Vec::new(), fresh: Vec::new() }
    }

    pub(super) fn snapshot(entries: Vec<ProcEntry>) -> Snapshot {
        Snapshot { gpu: Default::default(), entries, cpu_total: 10.0, mem_used_gb: 8.0, mem_total_gb: 16.0, proc_count: 10, conn_count: 0 }
    }

    fn run(world: &mut World, seconds: f32) {
        for _ in 0..(seconds * 30.0) as u32 {
            world.update(1.0 / 30.0, &mut |_| 0);
        }
    }

    #[test]
    fn food_spreads_and_expires_without_filling_the_bubble_pool() {
        let mut w = World::new(7, 1.778, vec![], Vec3::ZERO);
        w.feed(Vec3::ZERO);
        run(&mut w, 1.2);
        assert!(w.bubbles.iter().any(|b| b.kind == BubbleKind::Food && b.pos.x.abs()>0.35));
        assert!(w.bubbles.iter().all(|b| b.kind != BubbleKind::Ripple));
        for _ in 0..100 { w.feed(Vec3::ZERO); }
        assert!(w.bubbles.len() < MAX_BUBBLES);
        run(&mut w, 16.0);
        assert!(w.bubbles.iter().all(|b| b.kind != BubbleKind::Food && b.kind != BubbleKind::Ripple));
    }

    #[test]
    fn programs_map_to_the_promised_species() {
        assert_eq!(species_for(Category::Browser, "chrome.exe", 300.0), SpeciesId::Whale);
        assert_eq!(species_for(Category::Security, "MsMpEng.exe", 300.0), SpeciesId::Shark);
        assert_eq!(species_for(Category::SystemHost, "svchost.exe", 20.0), SpeciesId::Sardine);
        // Çok bellek kullanan sıradan bir program da balinadır; sistem ve güvenlik süreçleri değil.
        assert_eq!(species_for(Category::Dev, "code.exe", 3000.0), SpeciesId::Whale);
        assert_eq!(species_for(Category::Dev, "code.exe", 500.0), SpeciesId::Bonito);
        assert_eq!(species_for(Category::Security, "MsMpEng.exe", 3000.0), SpeciesId::Shark);
        assert_eq!(species_for(Category::Core, "Memory Compression", 3000.0), SpeciesId::Grouper);
    }

    #[test]
    fn scale_preserves_proportions_and_density_keeps_the_monitor_intact(){
        let mut world=World::new(8,1.778,vec![],Vec3::ZERO);
        world.apply_snapshot(snapshot((0..40).map(|i|entry(&format!("test{i}"),Category::Office,50.+20.*i as f32,1.)).collect()));
        let original=world.fish_instances();
        world.fish_scale=0.45;
        let small=world.fish_instances();
        for (a,b) in original.iter().flatten().zip(small.iter().flatten()){
            for (prev,now) in [(a.m0,b.m0),(a.m1,b.m1),(a.m2,b.m2)] {
                assert_eq!(prev[3],now[3]);
                for i in 0..3 {assert!((prev[i]*0.45-now[i]).abs()<0.00001);}
            }
        }
        world.density=40;
        let visible=world.fish_instances().iter().flatten().count();
        assert!(visible>0&&visible<40);
        world.fish.reverse();
        assert_eq!(world.fish_instances().iter().flatten().count(),visible);
        assert_eq!(world.snapshot.entries.len(),40);
        world.density=100;
        assert_eq!(world.fish_instances().iter().flatten().count(),40);
    }

    #[test]
    fn each_species_has_small_independent_idle_movements() {
        for id in ALL_SPECIES {
            let mut peak=0.0f32;
            let mut difference=0.0f32;
            for frame in 0..900 {
                let t=frame as f32/60.;
                let value=idle_jaw(id,23,t,0.6);
                assert!((0.0..0.6).contains(&value));
                peak=peak.max(value);
                difference=difference.max((value-idle_jaw(id,442,t,0.6)).abs());
            }
            assert!(peak>0.12 && difference>0.04,"{id:?}");
        }
    }

    #[test]
    fn each_process_species_opens_on_capture_and_closes_after_the_flake_disappears() {
        for id in ALL_SPECIES {
            for dt in [1. / 24., 1. / 60., 1. / 120.] {
                let mut w = World::new(8, 1.778, vec![], Vec3::ZERO);
                w.apply_snapshot(snapshot(vec![entry("fish", Category::Office, 60., 0.)]));
                let f = &mut w.fish[0];
                f.species = id;
                f.pos = Vec3::ZERO;
                f.fwd = Vec3::X;
                f.len = if id == SpeciesId::Whale { 6.0 } else { 1.5 };
                f.target_len = f.len;
                let at = f.mouth_pos(&w.species[id.index()], w.fish_scale);
                let owner = f.id;
                w.bubbles.push(Bubble {
                    kind: BubbleKind::Food, pop: 0., pos: at + Vec3::X * 0.04,
                    r: 0.08, phase: 1., age: 0., life: 10., vel: Vec3::ZERO, cell: -1,
                });
                let jaw = |w: &World| w.fish_instances()[id.index()][0].bite[0];
                assert_eq!(jaw(&w),idle_jaw(id,w.fish[0].seed,w.time,w.fish[0].activity));
                w.update(dt, &mut |_| 0);
                let held = |w: &World| w.bubbles.iter().any(|b| b.kind == BubbleKind::Captured(owner));
                assert!(held(&w), "{id:?} failed to catch a flake");
                let mut max_gape = 0.0f32;
                let mut draws = Vec::new();
                while held(&w) {
                    w.fill_bubbles(&mut draws);
                    assert!(draws.iter().any(|b| b.par[3] == 1.));
                    max_gape = max_gape.max(jaw(&w));
                    w.update(dt, &mut |_| 0);
                    assert!(w.time < 1.);
                }
                assert!(max_gape > 0.98, "{id:?} didn't open");
                assert!(jaw(&w) > 0.40, "{id:?} closed too soon");
                run(&mut w, 1.);
                assert_eq!(jaw(&w),idle_jaw(id,w.fish[0].seed,w.time,w.fish[0].activity));
            }
        }
    }

    #[test]
    fn one_bite_takes_one_flake_and_tracks_only_its_owner() {
        let mut w = World::new(9, 1.778, vec![], Vec3::ZERO);
        w.apply_snapshot(snapshot(vec![entry("fish", Category::Office, 60., 0.)]));
        let f = &mut w.fish[0];
        f.pos = Vec3::ZERO;
        f.fwd = Vec3::X;
        let at = f.mouth_pos(&w.species[f.species.index()], w.fish_scale);
        w.feed(at);
        for b in &mut w.bubbles { b.pos = at; }
        w.update(0.01, &mut |_| 0);
        assert_eq!(w.bubbles.iter().filter(|b| matches!(b.kind, BubbleKind::Captured(_))).count(), 1);
        assert_eq!(w.bubbles.iter().filter(|b| b.kind == BubbleKind::Food).count(), 12);
        w.density = 0;
        w.update(0.01, &mut |_| 0);
        assert!(!w.bubbles.iter().any(|b| matches!(b.kind, BubbleKind::Captured(_))));
    }

    #[test]
    fn direct_feeding_uses_the_selected_fish_and_respects_the_budget() {
        let mut w = World::new(11, 1.778, vec![], Vec3::ZERO);
        w.apply_snapshot(snapshot(vec![
            entry("distant", Category::Office, 60., 0.),
            entry("near", Category::Core, 200., 0.),
        ]));
        let cam = Camera::new(1.778, 0.);
        let (origin, dir) = cam.ray(640., 360., 1280., 720.);
        w.fish[0].pos = origin + dir * 23.;
        w.fish[1].pos = origin + dir * 13.;
        let target = w.pick(&cam, 640., 360., 1280., 720.).unwrap();
        assert_eq!(target, w.fish[1].id);
        let at = w.fish[1].pos;
        w.feed_at(at, Some(target));
        assert!(w.fish[0].bite.is_none());
        assert!(w.fish[1].bite.is_some());
        let held = w.bubbles.iter().find(|b| b.kind == BubbleKind::Captured(target)).unwrap();
        let f = &w.fish[1];
        let mouth = f.mouth_pos(&w.species[f.species.index()], w.fish_scale);
        assert!(f.fwd.dot(held.pos - mouth) > 0.);
        assert!(w.bubbles.iter().any(|b| b.kind == BubbleKind::Ripple && b.pos == at));
        for _ in 0..64 { w.feed_at(at, Some(target)); }
        assert!(w.bubbles.len() <= MAX_BUBBLES);
        assert_eq!(w.bubbles.iter().filter(|b| b.kind == BubbleKind::Captured(target)).count(), 1);
        w.update(0.1, &mut |_| 0);
        assert!(w.fish[1].bite.unwrap().opening() > 0.3);
        assert!(w.fish[0].bite.is_none());
    }

    #[test]
    fn hidden_fish_cannot_be_picked_or_eat(){
        let mut world=World::new(8,1.778,vec![],Vec3::ZERO);
        world.apply_snapshot(snapshot(vec![entry("editor",Category::Office,60.,0.)]));
        world.fish[0].pos=Vec3::ZERO;
        let cam=Camera::new(1.778,0.);
        let (p,_)=cam.project(Vec3::ZERO,1280.,720.).unwrap();
        assert!(world.pick(&cam,p.x,p.y,1280.,720.).is_some());
        world.density=0;
        assert!(world.pick(&cam,p.x,p.y,1280.,720.).is_none());
        world.feed(world.fish[0].fwd*world.fish[0].len*0.46);
        let flakes=world.bubbles.iter().filter(|b|b.kind==BubbleKind::Food).count();
        world.update(0.001,&mut |_|0);
        assert_eq!(world.bubbles.iter().filter(|b|b.kind==BubbleKind::Food&&b.pop==0.).count(),flakes);
    }

    #[test]
    fn memory_sets_size_and_cpu_sets_speed() {
        let sp = species(SpeciesId::Bream);
        let sizes: Vec<f32> = [20.0, 100.0, 400.0, 1500.0].iter().map(|m| target_len(&sp, *m)).collect();
        assert!(sizes.windows(2).all(|w| w[1] > w[0]), "bellek arttıkça boy büyümeli: {sizes:?}");
        assert!((target_len(&sp, BASE_MB) - sp.beh.base_len).abs() < 1e-4, "50 MB = türün temel boyu");
        assert!(activity_for(0.0) < 0.01 && activity_for(5.0) > 0.3 && activity_for(50.0) > 0.95);

        // Aynı türden iki balık: işlemciyi kullanan belirgin biçimde hızlı yüzer.
        let mut world = World::new(3, 16.0 / 9.0, Vec::new(), Vec3::new(4.4, -4.0, -3.4));
        world.apply_snapshot(snapshot(vec![entry("tembel", Category::Office, 100.0, 0.0), entry("caliskan", Category::Office, 100.0, 40.0)]));
        let (mut slow, mut fast) = (0.0, 0.0);
        for _ in 0..900 {
            world.update(1.0 / 30.0, &mut |_| 0);
            slow += world.fish.iter().find(|f| f.info.key == "tembel").unwrap().speed;
            fast += world.fish.iter().find(|f| f.info.key == "caliskan").unwrap().speed;
        }
        assert!(fast > slow * 2.0, "ortalama hız: boşta {:.2}, yüklü {:.2}", slow / 900.0, fast / 900.0);
    }

    #[test]
    fn fish_stay_inside_the_tank_and_never_loop() {
        let scenery = crate::scene::env::build(7);
        let mut world = World::new(11, 16.0 / 9.0, scenery.obstacles.clone(), scenery.anemone);
        let mut demo = Demo::new(11);
        let mut worst = (0.0f32, String::new());
        for step in 0..(150 * 30) {
            if step % 45 == 0 {
                world.apply_snapshot(demo.step(1.5));
            }
            world.update(1.0 / 30.0, &mut |_| 0);
            if step < 20 * 30 {
                continue;
            }
            for f in world.fish.iter().filter(|f| f.state == State::Roaming) {
                assert!(f.pos.is_finite() && f.fwd.is_finite() && f.speed.is_finite(), "{}: sayı bozuldu", f.info.key);
                // Dikine takla yok: balık hiçbir zaman dimdik yukarı ya da aşağı bakmaz.
                assert!(f.fwd.y.abs() < 0.75, "{} dikleşti: {:?}", f.info.key, f.fwd);
                assert!(f.pos.y < SURFACE_Y + 0.2, "{} sudan çıktı: {:?}", f.info.key, f.pos);
                assert!(f.pos.y > floor_height(f.pos.x, f.pos.z) - 0.5, "{} kuma gömüldü: {:?}", f.info.key, f.pos);
                let (hw, _) = world.view.half_extent(f.pos.z);
                let out = f.pos.x.abs() - hw;
                if out > worst.0 {
                    worst = (out, f.info.key.clone());
                }
            }
        }
        // Gövdenin ortası görüş alanının kenarından en çok birkaç birim taşabilir (ağır dönen balina).
        assert!(worst.0 < 4.0, "{} görüş alanından {:.1} birim taştı", worst.1, worst.0);
    }

    #[test]
    fn big_fish_glide_instead_of_twitching() {
        // Balina hedefini ikide bir değiştirmemeli, sağa-sola titrememeli; dönüşü yumuşak olmalı.
        #[derive(Default)]
        struct Track {
            last_step: u32,
            goal: Option<Vec3>,
            yaw: Option<f32>,
            rate: Option<f32>,
            sign: f32,
            steps: u32,
            goals: u32,
            reversals: u32,
            jump: f32,
        }
        let scenery = crate::scene::env::build(7);
        let mut world = World::new(11, 16.0 / 9.0, scenery.obstacles.clone(), scenery.anemone);
        let mut demo = Demo::new(11);
        let mut tracks: std::collections::HashMap<String, Track> = std::collections::HashMap::new();
        let dt = 1.0 / 30.0;
        for step in 0..(140 * 30) {
            if step % 45 == 0 {
                world.apply_snapshot(demo.step(1.5));
            }
            world.update(dt, &mut |_| 0);
            if step < 20 * 30 {
                continue;
            }
            for f in world.fish.iter().filter(|f| f.state == State::Roaming && !f.school && f.len > 4.0) {
                let t = tracks.entry(f.info.key.clone()).or_default();
                if t.last_step + 1 != step {
                    // İzleme kesildi (balık küçüldü ya da yeni geldi): baştan başla.
                    (t.goal, t.yaw, t.rate, t.sign) = (None, None, None, 0.0);
                }
                t.last_step = step;
                t.steps += 1;
                if t.goal.map(|g| g.distance(f.goal) > 0.5).unwrap_or(false) {
                    t.goals += 1;
                }
                t.goal = Some(f.goal);
                let yaw = f.fwd.z.atan2(f.fwd.x);
                if let Some(prev) = t.yaw {
                    let rate = wrap_angle(yaw - prev) / dt;
                    if let Some(before) = t.rate {
                        t.jump = t.jump.max((rate - before).abs() / dt);
                    }
                    if rate.abs() > 0.03 {
                        if t.sign != 0.0 && rate.signum() != t.sign {
                            t.reversals += 1;
                        }
                        t.sign = rate.signum();
                    }
                    t.rate = Some(rate);
                }
                t.yaw = Some(yaw);
            }
        }
        let mut checked = 0;
        for (key, t) in &tracks {
            let minutes = t.steps as f32 / 30.0 / 60.0;
            if minutes < 0.5 {
                continue;
            }
            checked += 1;
            assert!((t.goals as f32) < 25.0 * minutes, "{key}: {:.1} dakikada {} kez hedef değiştirdi", minutes, t.goals);
            assert!((t.reversals as f32) < 30.0 * minutes, "{key}: {:.1} dakikada {} kez dönüş yönü değiştirdi", minutes, t.reversals);
            assert!(t.jump < 8.0, "{key}: dönüş hızı bir karede {:.1} rad/sn² sıçradı", t.jump);
        }
        assert!(checked >= 2, "sınanacak büyük balık çıkmadı ({checked})");
    }

    #[test]
    fn opened_programs_swim_in_and_closed_ones_swim_away() {
        let mut world = World::new(5, 16.0 / 9.0, Vec::new(), Vec3::new(4.4, -4.0, -3.4));
        world.apply_snapshot(snapshot(vec![entry("eski", Category::Office, 75.0, 1.0)]));
        run(&mut world, 2.0);
        // İlk görüntüdeki programlar doğrudan akvaryumdadır.
        assert_eq!(world.fish.len(), 1);
        assert_eq!(world.fish[0].state, State::Roaming);

        // Yeni açılan program kenardan girer.
        world.apply_snapshot(snapshot(vec![entry("eski", Category::Office, 75.0, 1.0), entry("yeni", Category::Media, 40.0, 5.0)]));
        let newcomer = world.fish.iter().find(|f| f.info.key == "yeni").expect("yeni balık yok");
        assert_eq!(newcomer.state, State::Entering);
        let (hw, _) = world.view.half_extent(newcomer.pos.z);
        assert!(newcomer.pos.x.abs() > hw, "yeni balık görüş alanının dışından başlamalı");
        run(&mut world, 14.0);
        assert_eq!(world.fish.iter().find(|f| f.info.key == "yeni").unwrap().state, State::Roaming);

        // Kapanan program yüzüp gider ve sonunda akvaryumdan çıkar.
        world.apply_snapshot(snapshot(vec![entry("yeni", Category::Media, 40.0, 5.0)]));
        assert_eq!(world.fish.iter().find(|f| f.info.key == "eski").unwrap().state, State::Leaving);
        run(&mut world, 40.0);
        assert!(world.fish.iter().all(|f| f.info.key != "eski"), "kapanan programın balığı hâlâ burada");
        assert_eq!(world.fish.len(), 1);
    }

    #[test]
    fn high_memory_promotions_belong_to_one_process_and_alternate() {
        let mut w=World::new(5,16./9.,Vec::new(),Vec3::ZERO);
        let feeds=|a,b|snapshot(vec![entry("editor",Category::Dev,a,1.),entry("video",Category::Media,b,0.),entry("server",Category::Core,7000.,0.)]);
        w.apply_snapshot(feeds(1999.,400.));
        let id=w.fish[0].id;
        assert!(!w.fish.iter().any(|f|f.species.giant()));
        w.apply_snapshot(feeds(2000.,300.));
        assert_eq!((w.fish[0].id,w.fish[0].species),(id,SpeciesId::Orca));
        w.apply_snapshot(feeds(1600.,9000.));
        assert_eq!(w.fish[0].species,SpeciesId::Orca);
        assert_eq!(w.fish[1].species,SpeciesId::Whale);
        w.apply_snapshot(feeds(1599.,9000.));
        assert_eq!(w.fish[0].species,SpeciesId::Bonito);
        assert_eq!(w.fish[1].species,SpeciesId::Megalodon);
        assert_eq!(w.fish[2].species,SpeciesId::Grouper);
        assert_eq!(w.fish.len(),3);
        assert_eq!(w.fish.iter().filter(|f|f.species.giant()).count(),1);
        w.apply_snapshot(feeds(1900.,1000.));
        assert!(!w.fish.iter().any(|f|f.species.giant()));
    }
    #[test]
    fn browser_needs_high_memory_and_giants_support_feeding() {
        let mut w=World::new(9,16./9.,Vec::new(),Vec3::ZERO);
        let browser=|mem|snapshot(vec![entry("web",Category::Browser,mem,1.)]);
        w.giant_kind=2;
        w.apply_snapshot(browser(1200.));
        assert_eq!(w.fish[0].species,SpeciesId::Whale);
        w.apply_snapshot(browser(4020.));
        assert_eq!(w.fish[0].species,SpeciesId::Megalodon);
        for kind in [2,1] {
            w.giant_kind=kind;
            w.apply_snapshot(browser(2250.));
            let f=&w.fish[0];
            let mouth=f.mouth_pos(&w.species[f.species.index()],w.fish_scale);
            w.feed_at(mouth,Some(f.id));
            run(&mut w,0.20);
            assert!(w.fish[0].bite.is_some());
            run(&mut w,1.5);
            assert!(w.fish[0].bite.is_none());
        }
        w.apply_snapshot(browser(1500.));
        assert_eq!(w.fish[0].species,SpeciesId::Whale);
        w.giant_scale=0.;
        w.apply_snapshot(browser(5700.));
        assert_eq!(w.fish[0].species,SpeciesId::Whale);
    }
    #[test]
    fn no_timed_visits_or_double_giants_on_process_exit(){
        let mut w=World::new(8,16./9.,Vec::new(),Vec3::ZERO);
        let a=entry("one",Category::Office,4100.,0.);
        let b=entry("two",Category::Media,3000.,0.);
        w.apply_snapshot(snapshot(vec![a,b.clone()]));
        w.apply_snapshot(snapshot(vec![b.clone()]));
        assert_eq!(w.fish.iter().filter(|f|f.species.giant()).count(),1);
        assert_eq!(w.fish[0].state,State::Leaving);
        run(&mut w,30.);
        w.apply_snapshot(snapshot(vec![b]));
        assert_eq!(w.fish.len(),1);
        assert_eq!(w.fish[0].species,SpeciesId::Megalodon);
        w.apply_snapshot(snapshot(vec![]));
        run(&mut w,60.);
        assert!(w.fish.is_empty());
    }
    #[test]
    fn a_program_that_outgrows_the_limit_turns_into_a_whale_and_back() {
        let mut world = World::new(5, 16.0 / 9.0, Vec::new(), Vec3::new(4.4, -4.0, -3.4));
        world.giant_kind=3; // exercise the original humpback-only option
        let snap = |mem: f32| snapshot(vec![entry("derleyici", Category::Dev, mem, 1.0), entry("tarayici", Category::Browser, 300.0, 1.0), entry("koruyucu", Category::Security, mem, 1.0)]);
        let fish = |w: &World, key: &str| w.fish.iter().find(|f| f.info.key == key).map(|f| (f.species, f.len)).unwrap();
        let swim = |w: &mut World, ticks: u32| {
            for _ in 0..ticks {
                w.update(1.0 / 30.0, &mut |_| 0);
            }
        };
        world.apply_snapshot(snap(900.0));
        swim(&mut world, 60);
        let (species, before) = fish(&world, "derleyici");
        assert_eq!(species, SpeciesId::Bonito);
        assert!(world.evolved.is_empty());

        // Eşiği aşınca olduğu yerde balinaya dönüşür: boy sıçramaz, kabarcık çıkar, sonra büyür.
        let bubbles = world.bubbles.len();
        world.apply_snapshot(snap(2100.0));
        let (species, len) = fish(&world, "derleyici");
        assert_eq!(species, SpeciesId::Whale);
        assert!((len - before).abs() < 0.05, "boy sıçradı: {before} -> {len}");
        assert!(world.bubbles.len() >= bubbles + 14, "dönüşümde kabarcık çıkmadı");
        assert_eq!(world.evolved, vec![("derleyici".to_string(), SpeciesId::Whale)]);
        swim(&mut world, 240);
        assert!(fish(&world, "derleyici").1 > before * 1.6, "balina büyümedi");
        // Türü belleğe bağlı olmayanlar olduğu gibi kalır.
        assert_eq!(fish(&world, "koruyucu").0, SpeciesId::Shark);
        assert_eq!(fish(&world, "tarayici").0, SpeciesId::Whale);

        // Eşiğin biraz altında hâlâ balinadır: gidip gelmez.
        world.evolved.clear();
        world.apply_snapshot(snap(1800.0));
        assert_eq!(fish(&world, "derleyici").0, SpeciesId::Whale);
        assert!(world.evolved.is_empty());

        // Yeterince küçülünce eski türüne döner ve o türün boyuna iner.
        let previous = fish(&world, "derleyici").1;
        world.apply_snapshot(snap(1500.0));
        assert_eq!(fish(&world, "derleyici").1, previous);
        swim(&mut world, 240);
        let (species, len) = fish(&world, "derleyici");
        assert_eq!(species, SpeciesId::Bonito);
        let bonito = super::species(SpeciesId::Bonito).beh;
        assert!(len <= bonito.base_len * bonito.max_scale + 1e-3, "palamut balina boyunda kaldı: {len}");
        assert_eq!(world.evolved, vec![("derleyici".to_string(), SpeciesId::Bonito)]);
        assert_eq!(fish(&world, "tarayici").0, SpeciesId::Whale);
    }

    #[test]
    fn resident_and_former_school_member_change_independently() {
        let mut w = World::new(5, 1.78, Vec::new(), Vec3::ZERO);
        let sample = |ram, guest, school| {
            let own = entry(crate::sys::RESIDENT, Category::Other, ram, 0.);
            let mut app = entry("chat", Category::Chat, guest, 1.);
            app.school = school;
            snapshot(vec![own, app])
        };
        w.apply_snapshot(sample(90., 8., true));
        let id = w.fish[1].id;
        let small = w.fish[0].target_len;
        assert_eq!(w.fish[1].species, SpeciesId::Sardine);
        w.apply_snapshot(sample(900., 2000., false));
        assert_eq!(w.fish[0].species, SpeciesId::Orca);
        assert!(w.fish[0].target_len > small);
        assert_eq!(w.fish[1].species, SpeciesId::Megalodon);
        w.apply_snapshot(sample(90., 1600., false));
        assert_eq!(w.fish[0].target_len, small);
        assert_eq!(w.fish[1].species, SpeciesId::Megalodon);
        w.apply_snapshot(sample(60., 1599., false));
        assert_eq!(w.fish[1].species, SpeciesId::Clown);
        assert_eq!(w.fish[1].id, id);
        w.giant_kind = 3;
        w.giant_scale = 0.;
        w.apply_snapshot(sample(2500., 4000., false));
        assert_eq!(w.fish[0].species, SpeciesId::Orca);
        assert_eq!(w.fish[1].species, SpeciesId::Whale);
    }

    #[test]
    fn connections_become_flag_bubbles() {
        let mut world = World::new(9, 16.0 / 9.0, Vec::new(), Vec3::new(4.4, -4.0, -3.4));
        let mut e = entry("tarayici", Category::Browser, 450.0, 2.0);
        e.conns = 3;
        e.countries = vec![(crate::sys::cc("TR"), 2), (crate::sys::cc("DE"), 1)];
        world.apply_snapshot(snapshot(vec![e.clone()]));
        // Yeni açılan bağlantı hemen bir baloncuk çıkarır; hücre numarası bayrak atlasından gelir.
        e.fresh = vec![crate::sys::cc("DE")];
        world.apply_snapshot(snapshot(vec![e]));
        let mut asked = Vec::new();
        let mut seen = false;
        for _ in 0..900 {
            world.update(1.0 / 30.0, &mut |code| {
                asked.push(code);
                42
            });
            seen |= world.bubbles.iter().any(|b| b.kind == BubbleKind::Flag && b.cell == 42);
        }
        assert!(asked.contains(&crate::sys::cc("DE")) && asked.contains(&crate::sys::cc("TR")), "sorulan ülkeler: {asked:?}");
        assert!(seen, "bayraklı baloncuk hiç görünmedi");
        // Baloncuklar yükselir ve yüzeyde patlar: sonsuza dek birikmezler.
        for _ in 0..3000 {
            world.update(1.0 / 30.0, &mut |_| 42);
        }
        assert!(world.bubbles.len() < 40, "baloncuklar birikiyor: {}", world.bubbles.len());
        assert!(world.bubbles.iter().all(|b| b.pos.y <= SURFACE_Y + 0.1));
    }
}
#[cfg(test)]
#[path="tests/cove_census.rs"]
mod cove_census;
