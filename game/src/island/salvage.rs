//! Interactions are attached to the actual streamed models. Workers build
//! addresses and spans, while only the render thread owns the active world.
//! These coordinates are world-space. Vertex ranges belong to one upload.
use super::{clearance, construction, terrain, world, Camera, Mesh};
use glam::{vec3, Mat3, Vec3};
use serde_json::{json, Value};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    ops::Range,
};
mod art;
mod hunt;
mod renewal;
mod review;
pub(super) use hunt::{
    acquire, lock_candidates, count, draw, focus, near_snap, prompt, separate, strike, take, telegraphs, tick,
    tracked,
};
pub(super) use renewal::rest;
pub(super) use review::review_cycle;

const Y: Vec3 = Vec3::Y;
const WALKER: u64 = 1 << 63;
const FROND: u64 = 1 << 62;
const TESTA: u64 = 1 << 61;
const RESIDENT: usize = usize::MAX - 1;
fn key(p: Vec3, kind: u64) -> u64 {
    // Salting with depth also distinguishes two ledges in one column.
    let xyz = (p * 256.).round().as_ivec3();
    kind | (world::key(world::active().seed, kind, xyz.x, xyz.z, xyz.y as u64) & (TESTA - 1))
}
#[derive(Clone, Copy)]
enum Kind {
    Walker { up: Vec3, side: Vec3, species: u8 },
    Kelp { guide: [Vec3; 2] },
    Shell,
    Reef(&'static str, Rig),
}
#[derive(Clone, Copy)]
enum Rig {
    Local,
    Bell(f32, f32, f32),
    Tern(f32, f32),
}
#[derive(Clone)]
pub(super) struct Site {
    id: u64,
    p: Vec3,
    size: f32,
    kind: Kind,
    body: Range<usize>,
    food: Range<usize>,
}
impl Site {
    pub(super) fn remap_swimmers(&mut self, map: &[u32]) {
        // Each site owns only solid vertices. Skip fish that preceded it,
        // using the new position of its first vertex as the span base.
        for span in [&mut self.body, &mut self.food] {
            if span.start >= span.end {
                continue;
            }
            let i = map[span.start] as usize;
            debug_assert_ne!(i, u32::MAX as usize);
            debug_assert_eq!(map[span.end - 1] as usize + 1, i + span.len());
            *span = i..i + span.len();
        }
    }
    pub(super) fn shift(&mut self, offset: usize) {
        for span in [&mut self.body, &mut self.food] {
            span.start += offset;
            span.end += offset;
        }
    }
    fn register(m: &mut Mesh, p: Vec3, size: f32, kind: Kind, start: usize) {
        if start == m.vtx.len() {
            return;
        }
        let class = match kind {
            Kind::Walker { .. } => WALKER,
            Kind::Kelp { .. } => FROND,
            Kind::Shell => TESTA,
            Kind::Reef(..) => 1 << 60,
        };
        let id = key(p, class);
        m.harvest.push(Self {
            id: if matches!(kind, Kind::Reef(..)) {
                super::quarry::reef_id(id)
            } else {
                id
            },
            p,
            size,
            kind,
            body: start..m.vtx.len(),
            food: 0..0,
        });
    }
}
pub(super) fn crab(m: &mut Mesh, p: Vec3, frame: Mat3, size: f32, species: usize, first: usize) {
    Site::register(
        m,
        p,
        size,
        Kind::Walker {
            up: frame.y_axis,
            side: frame.x_axis,
            species: species as u8,
        },
        first,
    )
}
pub(super) fn morsel(m: &mut Mesh, p: Vec3, first: usize) {
    let id = key(p, WALKER);
    if let Some(site) = m.harvest.iter_mut().rev().find(|s| s.id == id) {
        site.food = first..m.vtx.len()
    }
}
pub(super) fn shell(m: &mut Mesh, p: Vec3, r: f32, first: usize) {
    Site::register(m, p, r, Kind::Shell, first)
}
pub(super) fn kelp(m: &mut Mesh, p: Vec3, guide: [Vec3; 2], r: f32, first: usize) {
    Site::register(m, p, r, Kind::Kelp { guide }, first)
}
pub(super) fn anchored(m: &mut Mesh, p: Vec3, r: f32, name: &'static str, first: usize) {
    let Some(v) = m.vtx.get(first) else { return };
    let [phase, speed, amp, rate] = v.motion;
    let wave = if v.mat == 12. {
        Rig::Bell(phase, speed, amp)
    } else if v.mat == 24. {
        Rig::Tern(amp, rate)
    } else {
        Rig::Local
    };
    Site::register(m, p, r, Kind::Reef(name, wave), first)
}
pub(super) fn sight(eye: Vec3, p: Vec3) -> bool {
    hunt::visible(eye, p)
}
pub(super) fn fish_drop(m: &mut Mesh, c: Camera, p: Vec3, meat: u32, flash: f32, id: u64) {
    if meat > 0 {
        art::parcel(
            m,
            c,
            Drop {
                p,
                meat,
                kelp: 0,
                shell: 0,
                age: 0.52 * (1. - flash / 0.34),
            },
            id,
        )
    } else if flash > 0. {
        art::chips(m, p, 1. - flash / 0.34, false)
    }
}
pub(super) fn maw(m: &mut Mesh, c: Camera, p: Vec3, axis: Vec3, r: f32, progress: f32) {
    let side = Y.cross(axis).normalize_or(Vec3::X);
    art::warning(m, p, side, Y, r.max(0.33), progress, c.eye);
}
pub(super) fn sync_reef() {
    BOOK.with_borrow_mut(|b| {
        b.dirty
            .extend(b.tiles.iter().filter_map(|(&k, t)| t.reef.then_some(k)));
        b.changed = true;
    })
}
pub(super) fn reef_targets(c: Camera, mut add: impl FnMut(u64, Vec3, f32, &'static str)) {
    BOOK.with_borrow(|b| {
        for t in b.tiles.values().filter(|t| t.reef && t.fine) {
            for s in &t.sites {
                if let Kind::Reef(name, rig) = s.kind {
                    if s.p.distance_squared(c.eye) < 30. * 30. {
                        // Match animated centres in shore.wgsl materials 12 and 24.
                        let p = match rig {
                            Rig::Local => s.p,
                            Rig::Bell(phase, speed, amp) => {
                                s.p + Y * (amp * (phase + speed * c.t).sin() + s.size * 0.3)
                            }
                            Rig::Tern(phase, rate) => {
                                let a = phase + c.t * rate;
                                let r = 5.31 / rate.abs();
                                s.p + vec3(
                                    a.cos() * r,
                                    0.51 * (a * 2. + phase).sin()
                                        + 0.28 * (c.t * 1.26 + phase).sin(),
                                    a.sin() * r,
                                )
                            }
                        };
                        add(s.id, p, s.size, name)
                    }
                }
            }
        }
    })
}

#[derive(Default)]
struct Tile {
    sites: Vec<Site>,
    fine: bool,
    reef: bool,
    // Only harvested vertex spans have a backup. Released with the tile.
    hidden: BTreeMap<usize, wgpu::Buffer>,
}

#[derive(Clone, Copy)]
struct Drop {
    p: Vec3,
    kelp: u32,
    shell: u32,
    meat: u32,
    age: f32,
}
#[derive(Default)]
struct Book {
    tiles: BTreeMap<usize, Tile>,
    changed: bool,
    // None is a picked parcel. Harvest does not wait for pickup to start recovery.
    ledger: BTreeMap<u64, Option<Drop>>,
    wounds: BTreeMap<u64, u8>,
    alerts: BTreeMap<u64, hunt::Alert>,
    dirty: BTreeSet<usize>,
    elapsed: BTreeMap<u64, f32>,
    next_check: f32,
}
thread_local! {
    static BOOK:RefCell<Book>=RefCell::new(Book::default());
}
impl Book {
    fn live(&self) -> impl Iterator<Item = (usize, &Site)> {
        self.tiles
            .iter()
            .filter(|(_, t)| t.fine)
            .flat_map(|(&k, t)| {
                t.sites
                    .iter()
                    .filter(|s| !matches!(s.kind, Kind::Reef(..)))
                    .map(move |s| (k, s))
            })
    }
    fn intact(&self, id: u64) -> bool {
        !self.ledger.contains_key(&id) || self.ready_to_cut(id)
    }
    fn harvest(&mut self, k: usize, id: u64, item: Option<Drop>) {
        self.dirty.insert(k);
        self.start_clock(id, 0.);
        self.changed = true;
        self.wounds.remove(&id);
        self.alerts.remove(&id);
        self.ledger.insert(id, item);
    }
    fn decode(&mut self, v: &Value) {
        self.changed = true;
        self.wounds.clear();
        self.alerts.clear();
        self.ledger.clear();
        self.elapsed.clear();
        self.next_check = 0.;
        if let Some(version @ (1 | 2)) = v["version"].as_u64() {
            for row in v["harvest"].as_array().into_iter().flatten() {
                let Some(id) = row[0].as_u64() else { continue };
                if !matches!(id & (FROND | TESTA | WALKER), WALKER | FROND | TESTA) {
                    continue;
                }
                let age = if version == 1 {
                    0.
                } else {
                    row[2].as_f64().unwrap_or(0.) as f32
                };
                self.start_clock(id, age);
                let item = row[1].as_array().and_then(|a| {
                    let f = |i: usize| a.get(i)?.as_f64().map(|n| n as f32);
                    let p = vec3(f(0)?, f(1)?, f(2)?);
                    if !p.is_finite()
                        || p.x.abs().max(p.z.abs()) > 1025.
                        || !(-126. ..=5.).contains(&p.y)
                    {
                        return None;
                    }
                    let n = |i: usize| a.get(i)?.as_u64().map(|q| q.min(8) as u32);
                    Some(Drop {
                        p,
                        kelp: n(3)?,
                        shell: n(4)?,
                        meat: n(5)?,
                        age: 2.,
                    })
                });
                self.ledger
                    .insert(id, item.filter(|_| !self.ready_to_cut(id)));
            }
            for row in v["wounds"].as_array().into_iter().flatten() {
                if let (Some(id), Some(n @ 1..=2)) = (row[0].as_u64(), row[1].as_u64()) {
                    if self.intact(id) && id & WALKER != 0 {
                        self.wounds.insert(id, n as u8);
                    }
                }
            }
        }
        self.dirty.extend(self.tiles.keys());
    }
    fn encode(&self) -> Value {
        let rows: Vec<_> = self
            .ledger
            .iter()
            .map(|(&id, item)| {
                let payload = item.map(|d| json!([d.p.x, d.p.y, d.p.z, d.kelp, d.shell, d.meat]));
                json!([id, payload, self.elapsed.get(&id)])
            })
            .collect();
        let wounds: Vec<_> = self
            .wounds
            .iter()
            .map(|(&id, &hits)| [id, u64::from(hits)])
            .collect();
        json!({"version":2,"harvest":rows,"wounds":wounds})
    }
}
pub(super) fn alive(p: Vec3) -> bool {
    BOOK.with_borrow(|b| b.intact(key(p, WALKER)))
}
pub(super) fn load(v: &Value) {
    BOOK.with_borrow_mut(|b| b.decode(v))
}
pub(super) fn save() -> Value {
    BOOK.with_borrow(Book::encode)
}
pub(super) fn clear_stream() {
    BOOK.with_borrow_mut(|b| {
        b.tiles.retain(|&k, _| k == RESIDENT);
        b.dirty.retain(|&k| k == RESIDENT);
        if b.alerts.values().any(hunt::Alert::folding) {
            b.dirty.insert(RESIDENT);
        }
        b.alerts.clear();
    })
}
pub(super) fn resident(m: &Mesh) {
    BOOK.with_borrow_mut(|b| {
        b.tiles.remove(&RESIDENT);
    });
    publish(RESIDENT, true, m.harvest.clone());
}
pub(super) fn changed() -> bool {
    BOOK.with_borrow_mut(|b| std::mem::take(&mut b.changed))
}
pub(super) fn publish(k: usize, fine: bool, sites: Vec<Site>) {
    if sites.is_empty() {
        return;
    }
    BOOK.with_borrow_mut(|b| {
        let reef = sites.iter().any(|s| matches!(s.kind, Kind::Reef(..)));
        b.tiles.insert(
            k,
            Tile {
                reef,
                fine,
                sites,
                hidden: Default::default(),
            },
        );
        if reef || !b.ledger.is_empty() {
            b.dirty.insert(k);
        }
    })
}
pub(super) fn retire(k: usize) {
    BOOK.with_borrow_mut(|b| {
        b.tiles.remove(&k);
        b.dirty.remove(&k);
    })
}
mod restore;
pub(super) use restore::{flush, resident_flush};

#[cfg(test)]
mod tests;
