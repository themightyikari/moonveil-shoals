//! A generated property is a list of real Plans placements plus a small
//! journal of player changes. The journal never duplicates a house mesh.
use super::*;
use glam::{vec3, Vec3};
use harbor::Site;
use serde_json::{json, Value};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
};
mod land;
mod net_court;
mod curtain;
pub(in crate::island) use curtain::fort_bay;
mod streets;
pub(in crate::island) use streets::{grass_reservations,shape,town_exit};
pub(in crate::island) mod life;
mod physics;
mod plans;
pub(super) use plans::round_course;
mod use_site;
pub(super) use physics::*;
mod art;
pub(super) use art::*;
pub(super) use use_site::*;
#[derive(Clone, Debug)]
struct Part {
    k: usize,
    p: Vec3,
    r: u8,
    text: String,
}
impl Part {
    fn new(k: usize, x: f32, y: f32, z: f32, r: u8) -> Self {
        Self {
            k,
            p: vec3(x, y, z),
            r,
            text: String::new(),
        }
    }
    fn sign(k: usize, x: f32, y: f32, z: f32, r: u8, text: &str) -> Self {
        Self {
            text: text.into(),
            ..Self::new(k, x, y, z, r)
        }
    }
    fn site(&self) -> Site {
        Site {
            k: self.k,
            p: self.p,
            rot: self.r,
        }
    }
    fn item(&self, open: bool) -> furnish::Item {
        furnish::Item {
            s: self.site(),
            open,
            text: self.text.clone(),
        }
    }
    fn at(&self, q: Vec3) -> Vec3 {
        self.p + rotate(q, self.r)
    }
}
fn rotate(p: Vec3, t: u8) -> Vec3 {
    match t % 4 {
        0 => p,
        1 => vec3(p.z, p.y, -p.x),
        2 => vec3(-p.x, p.y, -p.z),
        _ => vec3(-p.z, p.y, p.x),
    }
}
fn local(p: Vec3, t: u8) -> Vec3 {
    rotate(p, (4 - t % 4) % 4)
}
#[derive(Clone)]
pub(in crate::island) struct Home {
    pub id: u64,
    pub role: usize,
    pub bed: Vec3,
    pub bed_turn: u8,
    pub face: Vec3,
    pub counter: Vec3,
    pub door: Vec3,
    pub stock: bool,
    pub housed: bool,
    pub street_open: bool,
}
const PLAYER: usize = 25;

#[derive(Clone, Copy, Debug)]
pub(super) struct PlayerHome {
    pub id: u64,
    pub bed_key: u64,
    pub bed: Vec3,
    pub spawn: Vec3,
    pub face: Vec3,
    pub chest: Vec3,
    pub rack: Vec3,
}
pub(super) fn player_home() -> Option<PlayerHome> {
    if world::active().generator < 12 {
        return None;
    }
    ensure();
    COUNTY.with_borrow(County::player_home)
}

const NAMES: [&str; 29] = [
    "Chandlery",
    "Apothecary",
    "Blacksmith",
    "Harbour inn",
    "Farmhouse",
    "Fighters guild",
    "Bakery",
    "Mage guild",
    "Fortune teller",
    "Stables",
    "Farmers guild",
    "Church",
    "Cathedral",
    "Royal keep",
    "Dungeon",
    "Watchtower",
    "Kitchen garden",
    "Abandoned cottage",
    "Old armoury",
    "Castle gate",
    "Rampart",
    "Street garden",
    "Market stall",
    "Croft",
    "Gemologist",
    "Your home",
    "Net and Needle", "Reed locker", "Mending pier",
];
const TOWNS: [&str; 3] = ["Gullwatch Castle", "Port Saffron", "Reed End"];
struct Lot {
    id: u64,
    role: usize,
    district: usize,
    anchor: Vec3,
    turn: u8,
    parts: Vec<Part>,
    tenant: bool,
}
impl Lot {
    // Civic lot numbers and tenant professions occupy separate ranges.
    fn trade(&self) -> usize {
        if self.role == 24 {
            16
        } else {
            self.role
        }
    }
    fn at(&self, p: Vec3) -> Vec3 {
        self.anchor + rotate(p, self.turn)
    }
    fn name(&self) -> &'static str {
        NAMES[self.role]
    }
    fn approach(&self) -> Vec3 {
        self.at(vec3(0., -0.16, 5.38))
    }
    fn key(&self, j: usize) -> u64 {
        world::mix(self.id.wrapping_add(j as u64))
    }
    fn near(&self, p: Vec3, r: f32) -> bool {
        let d = (self.anchor - p).abs();
        d.x.max(d.z)
            < r + if self.role == 21 {
                3.75
            } else if matches!(self.role, 22..=23) {
                2.7
            } else {
                5.2
            }
    }
    fn price(&self) -> u32 {
        match self.role {
            17 | 18 => 0,
            19 => 145,
            20 => 12,
            21..=23 => 4,
            13 | 12 => 94,
            11 | 14 | 15 => 40,
            _ => [35, 26, 12][self.district],
        }
    }
}
#[derive(Default)]
struct Journal {
    deeds: BTreeSet<u64>,
    gone: BTreeSet<u64>,
    flipped: BTreeSet<u64>,
    labels: BTreeMap<u64, String>,
    bed: Option<[i32; 3]>,
    crops: BTreeMap<u64, u32>,
}
#[derive(Default)]
struct County {
    spec: Option<world::Spec>,
    lots: Vec<Lot>,
    log: Journal,
    rev: u64,
    changes: BTreeMap<u64, u64>,
    next: usize,
    confirm: Option<(u64, f32)>,
}
thread_local! {static COUNTY:RefCell<County>=RefCell::new(County::default());}
fn version() -> u64 {
    static VERSION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    VERSION.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1
}
fn ensure() {
    let spec = world::active();
    if spec.generator < 12 {
        return;
    }
    if COUNTY.with_borrow(|b| b.spec != Some(spec)) {
        let lots = land::lots(spec.seed);
        COUNTY.with_borrow_mut(|b| {
            b.spec = Some(spec);
            b.lots = lots;
            b.rev = version();
            if b.log.bed.is_none() {
                b.log.bed = b.player_home().map(|h| use_site::address(h.bed));
            }
        })
    }
}
pub(super) fn load(v: &Value) {
    let mut county = County::default();
    let restore = |k: &str| -> BTreeSet<u64> {
        v[k].as_array()
            .into_iter()
            .flatten()
            .filter_map(|s| s.as_u64())
            .take(20000)
            .collect()
    };
    if v["seed"].as_u64() == Some(world::active().seed) {
        county.log.deeds = restore("deeds");
        county.log.gone = restore("gone");
        county.log.flipped = restore("flipped");
        county.log.bed = serde_json::from_value(v["bed"].clone()).ok();
        county.log.labels = serde_json::from_value(v["labels"].clone()).unwrap_or_default();
        county.log.crops = serde_json::from_value(v["crops"].clone()).unwrap_or_default();
    }
    COUNTY.set(county)
}
pub(super) fn save() -> Value {
    COUNTY.with_borrow(|b|{let a=&b.log;json!({"seed":world::active().seed,"deeds":a.deeds,"gone":a.gone,"flipped":a.flipped,"bed":a.bed,"labels":a.labels,"crops":a.crops})})
}
impl County {
    fn invalidate(&mut self, id: u64) {
        self.changes.insert(id, version());
    }
    fn owned(&self, l: &Lot) -> bool {
        l.role == PLAYER || l.role == 27 || self.log.deeds.contains(&l.id)
    }
    fn player_home(&self) -> Option<PlayerHome> {
        let lot = self.lots.iter().find(|l| l.role == PLAYER)?;
        let index = |k| lot.parts.iter().position(|p| p.k == k);
        let bed = index(357)?;
        if !self.intact(lot, bed) {
            return None;
        }
        Some(PlayerHome {
            id: lot.id,
            bed_key: lot.key(bed),
            bed: lot.parts[bed].p,
            spawn: lot.at(vec3(0.18, 0., -0.65)),
            face: rotate(vec3(1.42, 0., 3.77).normalize(), lot.turn),
            chest: lot.parts[index(361)?].p,
            rack: lot.parts[index(furnish::ARMOUR_STAND)?].p,
        })
    }
    fn intact(&self, l: &Lot, j: usize) -> bool {
        !self.log.gone.contains(&l.key(j))
    }
    fn open(&self, l: &Lot, j: usize) -> bool {
        let p = &l.parts[j];
        p.k >= 344
            && furnish::spec(p.k).mode == furnish::Mode::Door
            && !self.log.flipped.contains(&l.key(j))
    }
    fn housing(&self, l: &Lot) -> Option<Home> {
        if !l.tenant || self.owned(l) {
            return None;
        }
        let (j, bed) = l
            .parts
            .iter()
            .enumerate()
            .find(|(_, a)| matches!(a.k, 357 | 62..=65))?;
        let stock = life::equipment(l.trade()).iter().all(|&id| {
            l.parts
                .iter()
                .enumerate()
                .any(|(z, p)| id == p.k && self.intact(l, z))
        });
        let street_open = l.parts.iter().enumerate().all(|(i, p)| {
            let q = local(p.p - l.anchor, l.turn);
            p.k < 344
                || furnish::spec(p.k).mode != furnish::Mode::Door
                || q.z < 2.9
                || q.x.abs() > 0.4
                || self.open(l, i)
        });
        Some(Home {
            id: l.id,
            role: l.trade(),
            street_open,
            bed: bed.p,
            bed_turn: bed.r,
            face: rotate(Vec3::Z, l.turn),
            counter: l.at(vec3(0., 0., 1.15)),
            door: l.approach(),
            stock,
            housed: self.intact(l, j),
        })
    }
}
pub(super) fn homes() -> Vec<Home> {
    ensure();
    COUNTY.with_borrow(|b| b.lots.iter().filter_map(|l| b.housing(l)).collect())
}
pub(super) fn next(c: Camera) -> Option<(Camera, usize)> {
    let mut h = homes();
    // Visit different trades and districts before repeating a profession.
    let mut seen = [0usize; life::TRADERS.len()];
    h.sort_by_cached_key(|v| {
        seen[v.role] += 1;
        (seen[v.role], v.role)
    });
    if h.is_empty() {
        return None;
    }
    let n = COUNTY.with_borrow_mut(|b| {
        let n = b.next;
        b.next += 1;
        n
    });
    let h = &h[n % h.len()];
    Some((
        garrison::sites::visit(c, h.door, h.counter + Vec3::Y * 1.18),
        h.role,
    ))
}
pub(super) fn firelight(m: &mut Mesh, c: Camera, personal: &[(Vec3, bool)]) {
    if world::active().generator < 12 {
        hearth::draw(m, c, personal);
        return;
    }
    ensure();
    COUNTY.with_borrow(|b| {
        let mut sources = Vec::new();
        let mut lamps = Vec::new();
        for l in b.lots.iter().filter(|s| s.near(c.eye, 48.)) {
            for (j, p) in l.parts.iter().enumerate() {
                if !b.intact(l, j) {
                    continue;
                }
                match p.k {
                    39 | 40 => sources.push((p.p, p.k == 40)),
                    72..=79 => lamps.push(p.p + Vec3::Y * campart::lamp(p.k - 42)),
                    411 => lamps.push(p.p + Vec3::Y * 0.29),
                    _ if art::fish_counter(l, p) => lamps.push(art::market_light(p)),
                    _ => {}
                }
            }
        }
        if sources.is_empty() {
            hearth::draw(m, c, personal)
        } else {
            sources.extend_from_slice(personal);
            hearth::draw(m, c, &sources)
        }
        for pos in lamps {
            hearth::lamp(pos, c, false)
        }
    })
}
pub(super) fn owner(id: u64, role: usize) -> &'static str {
    COUNTY.with_borrow(|b| owner_in(b, id, role))
}
fn owner_in(b: &County, id: u64, role: usize) -> &'static str {
    let common = life::TRADERS[role];
    let Some(l) = b.lots.iter().find(|l| l.id == id) else {
        return common;
    };
    match (l.district, role) {
        (1, 0) => "Kori  /  Shore trader",
        (1, 1) => "June  /  Apothecary",
        (1, 2) => "Merlo  /  Blacksmith",
        (1, 3) => "Lily  /  Innkeeper",
        (1, 6) => "Seda  /  Baker",
        (1, 7) => "Nira  /  Mage guild",
        (1, 8) => "Vel  /  Fortune teller",
        (2, 3) => "Rin  /  Innkeeper",
        (2, 4) => "Greta  /  Farmer",
        (2, 6) => "Faye  /  Baker",
        (2, 9) => "Bos  /  Stable master",
        (2, 10) => "Fern  /  Farmers guild",
        (0, 15) => match b
            .lots
            .iter()
            .filter(|p| p.role == 15)
            .position(|p| p.id == id)
        {
            Some(1) => "Sal  /  South watch",
            Some(2) => "Nico  /  East watch",
            Some(3) => "Dara  /  Gate watch",
            _ => common,
        },
        _ => common,
    }
}
pub(super) fn survey(district: usize, role: usize) -> Option<(Vec3, Vec3, Vec<Site>)> {
    ensure();
    COUNTY.with_borrow(|b| {
        b.lots
            .iter()
            .find(|a| a.role == role && a.district == district)
            .map(|l| {
                (
                    l.anchor,
                    rotate(Vec3::Z, l.turn),
                    l.parts.iter().map(Part::site).collect(),
                )
            })
    })
}
pub(super) fn courtyard(seed: u64, d: terrain::District) -> Option<(Vec3,Vec3)> {
    let town = streets::plan(seed,d.kind);
    let (_,p,t) = *town.sites.get(town.court_start)?;
    Some((d.p + rotate(vec3(p.x,0.,p.y),d.turn),rotate(Vec3::Z, t+d.turn)))
}
pub(super) fn expected_total(seed:u64)->usize{
    if world::active().generator<13 {return 77;}
    (0..3).map(|k|streets::plan(seed,k).sites.len()).sum()
}
pub(super) fn census() -> (usize, usize, u64) {
    ensure();
    COUNTY.with_borrow(|b| {
        (
            b.lots.len(),
            b.lots.iter().map(|l| l.parts.len()).sum(),
            b.lots.iter().fold(0, |hash, l| {
                world::mix(hash ^ l.id ^ l.anchor.x.to_bits() as u64)
            }),
        )
    })
}
pub(super) fn residents(m: &mut Mesh, c: Camera) {
    life::draw(m, c, &homes())
}
pub(super) fn district_visit(c: Camera, n: usize) -> Option<(Camera, &'static str)> {
    ensure();
    let d = terrain::districts().into_iter().find(|d| d.kind == n)?;
    let front = rotate(Vec3::Z, d.turn);
    let p = if world::active().generator>=13{
        let (x,z)=town_exit(d);
        let depth=if n==0 {z-15.45}else if n==1{8.55}else{z-0.94};
        d.p + front * depth + Vec3::Y.cross(front)*x
    }else{d.p + front * [24.4, 4.9, 5.9][n]};
    Some((garrison::sites::visit(c, p, d.p + Vec3::Y * 1.4), TOWNS[n]))
}
pub(super) fn reserved(p: Vec3) -> bool {
    COUNTY.with_borrow(|s| {
        s.lots
            .iter()
            .any(|l| l.near(p, 0.2) && l.parts.iter().enumerate().any(|(j, _)| s.intact(l, j)))
    })
}
