//! Camp objects are world-space placements. Fire fittings have an exact parent
//! coordinate; a storage key comes from its stable position and piece kind.
use super::*;
use serde_json::{json, Value};
use std::collections::BTreeMap;
pub(super) const FIRST: usize = 42;
pub(super) const STOCK: [&str; 12] = [
    "Logs",
    "Stone",
    "Grass seed",
    "Tree seed",
    "Charcoal",
    "Iron",
    "Raw meat",
    "Hide",
    "Roast meat",
    "Smoked meat",
    "Palm fibre",
    "Resin",
];
pub(super) const COST: [(u32, u32); 38] = [
    (2, 0),
    (2, 1),
    (1, 0),
    (2, 0),
    (2, 0),
    (1, 0),
    (3, 0),
    (4, 0),
    (4, 2),
    (3, 0),
    (2, 2),
    (2, 0),
    (3, 0),
    (3, 0),
    (1, 4),
    (2, 1),
    (1, 3),
    (1, 1),
    (2, 0),
    (2, 0),
    (1, 0),
    (3, 0),
    (4, 0),
    (5, 0),
    (2, 0),
    (1, 0),
    (4, 0),
    (4, 0),
    (2, 0),
    (2, 0),
    (1, 0),
    (1, 1),
    (2, 0),
    (1, 1),
    (0, 2),
    (2, 1),
    (2, 0),
    (1, 2),
];
pub(super) fn extra(k: usize) -> (usize, u32) {
    match k {
        28 => (7, 1),
        30..=37 => (11, 1),
        2 | 5 | 8 | 12 | 13 | 15 | 18..=24 | 26 | 27 | 29 => {
            (10, if matches!(k, 22 | 23 | 26) { 3 } else { 1 })
        }
        _ => (10, 0),
    }
}
pub(super) fn cost(k: usize) -> String {
    let (l, s) = COST[k];
    let (i, n) = extra(k);
    let mut a = Vec::new();
    if l > 0 {
        a.push(format!("{l} log{}", if l == 1 { "" } else { "s" }))
    }
    if s > 0 {
        a.push(format!("{s} stone"))
    }
    if n > 0 {
        a.push(format!(
            "{n} {}",
            match i {
                7 => "hide",
                11 => "resin",
                _ => "fibre",
            }
        ))
    }
    a.join(" + ")
}
pub(super) fn help(k: usize) -> &'static str {
    match k {
        0 => "Stores up to 40 logs. Interact to load or unload.",
        1 => "Keeps up to 40 stones beside the workshop.",
        2 => "A dry place for tree and grass seeds.",
        3 => "Stores charcoal. Make charcoal at a campfire.",
        4 => "Small supply shelf for spare parts and materials.",
        5..=7 | 9 => "Interact to deposit supplies. Empty before removing.",
        8 => "Store raw, cooked and smoked meat here.",
        10..=12 => "Aim at a fire. Interact with the rack to cook a portion of meat.",
        13 => "Aim at a fire to keep the flame hot through rain.",
        14 | 16 => "Place beside a fire and interact to cook game.",
        15 | 17 | 18 => "Preserve one portion of meat at a time beside a fire.",
        19 | 28 | 29 => "A shelter from rain for nearby sleepers and fires.",
        20..=23 => "Sleep to dusk or dawn under shelter. Furnishings improve rest.",
        24 | 26 | 27 => "Shelter a sleeping space or outdoor kitchen.",
        25 => "Sit down and recover beside your camp.",
        _ => "A resin light to mark a landing or a trail after dark.",
    }
}
pub(super) fn key(p: Vec3, k: usize) -> u64 {
    let mut x = k as u64;
    for n in p.to_array() {
        x = world::mix(x ^ (n.to_bits() as u64))
    }
    x
}
#[derive(Clone, Copy)]
pub(super) struct Part {
    pub p: Vec3,
    pub k: usize,
    pub r: u8,
    pub left: Option<f32>,
}
impl Part {
    pub fn id(self) -> u64 {
        key(self.p, self.k)
    }
    fn marker(self) -> Vec3 {
        self.p
            + Vec3::Y
                * match self.k {
                    0..=9 => 0.69,
                    10..=12 => 0.87,
                    13 => 1.83,
                    20..=23 => 0.42,
                    24 | 26 | 27 => 1.9,
                    30..=37 => campart::lamp(self.k).max(0.34),
                    _ => 0.68,
                }
    }
    fn preserves(self) -> bool {
        matches!(self.k, 15 | 17 | 18)
    }
    fn storage(self) -> bool {
        self.k < 10
    }
}
pub(super) fn capacity(k: usize) -> u32 {
    match k {
        0 | 1 => 40,
        2 => 60,
        3 => 32,
        4 => 12,
        5 => 18,
        6 => 30,
        7 => 56,
        8 => 20,
        9 => 24,
        _ => 48,
    }
}
#[derive(Default)]
pub(super) struct Camp {
    pub list: Vec<Part>,
    pub stores: BTreeMap<u64, [u32; 12]>,
    pub meals: [u32; 4],
    pub mantle: bool,
    pub first: bool,
    pub chest: Option<(u64, usize)>,
    pub refuge: Option<Vec3>,
}
fn point(v: &Value) -> Option<Vec3> {
    let p = Vec3::from_array(
        serde_json::from_value::<[u32; 3]>(v.clone())
            .ok()?
            .map(f32::from_bits),
    );
    (p.is_finite() && p.y >= -0.1 && p.y < 112. && p.x.abs().max(p.z.abs()) <= world::bound() + 1.)
        .then_some(p)
}
pub(super) enum Focus {
    Store(u64, usize),
    Cook(usize),
    Sleep(Vec3),
    Sit(Vec3),
}
impl Camp {
    pub fn save(&self) -> Value {
        json!({"pieces":self.list.iter().map(|v|json!([v.p.to_array().map(f32::to_bits),v.k,v.r,v.left.map(f32::to_bits)])).collect::<Vec<_>>(),
 "cargo":self.stores.iter().filter(|(_,v)|v.iter().any(|&x|x>0)).map(|(id,v)|json!([id,v])).collect::<Vec<_>>(),"supplies":self.meals,"first":self.first,"mantle":self.mantle,"refuge":self.refuge.map(|p|p.to_array().map(f32::to_bits))})
    }
    pub fn load(v: &Value) -> Self {
        let mut a = Self {
            meals: serde_json::from_value(v["supplies"].clone()).unwrap_or_default(),
            mantle: v["mantle"].as_bool() == Some(true),
            first: v["first"].as_bool() == Some(true),
            refuge: point(&v["refuge"]),
            ..Default::default()
        };
        for b in v["pieces"].as_array().into_iter().flatten().take(320) {
            let (Some(p), Some(k)) = (point(&b[0]), b[1].as_u64().filter(|&k| k < 38)) else {
                continue;
            };
            let left = b[3]
                .as_u64()
                .map(|n| f32::from_bits(n as u32))
                .filter(|n| (0.0..=120.).contains(n));
            a.list.push(Part {
                p,
                k: k as usize,
                r: b[2].as_u64().unwrap_or(0) as u8 % 4,
                left,
            });
        }
        for c in v["cargo"].as_array().into_iter().flatten().take(1024) {
            if let (Some(id), Ok(lot)) = (
                c[0].as_u64(),
                serde_json::from_value::<[u32; 12]>(c[1].clone()),
            ) {
                if lot.iter().map(|&n| n as u64).sum::<u64>() <= 60 {
                    a.stores.insert(id, lot);
                }
            }
        }
        a
    }
    pub fn full(&self, id: u64) -> bool {
        self.stores
            .get(&id)
            .is_some_and(|lot| lot.iter().any(|v| *v > 0))
    }
    pub fn transfer(
        &mut self,
        bag: &mut [u32; 12],
        slot: usize,
        deposit: bool,
    ) -> Result<&'static str, &'static str> {
        let (id, k) = self.chest.ok_or("Choose a chest first")?;
        if slot >= 12 {
            return Err("Unknown item");
        }
        let a = self.stores.entry(id).or_default();
        if deposit {
            if !match k {
                0 => slot == 0,
                1 => slot == 1,
                2 => matches!(slot, 2 | 3),
                3 => slot == 4,
                8 => matches!(slot, 6 | 8 | 9),
                _ => true,
            } {
                return Err("This holder takes a different supply");
            }
            if bag[slot] == 0 {
                return Err("None carried");
            }
            if a.iter().sum::<u32>() >= capacity(k) {
                return Err("No room left");
            }
            a[slot] += 1;
            bag[slot] -= 1;
            Ok("Stored one")
        } else {
            if a[slot] == 0 {
                return Err("None stored");
            }
            if bag[slot] == u32::MAX {
                return Err("Inventory full");
            }
            a[slot] -= 1;
            bag[slot] += 1;
            Ok("Took one")
        }
    }
    pub fn protected(&self, p: Vec3, r: f32) -> bool {
        self.list.iter().any(|q| {
            (q.p.y - p.y).abs() < 2.4
                && (q.p - p).with_y(0.).length() < r + campart::radius(q.k) * 0.76
        })
    }
    pub fn covered(&self, p: Vec3) -> bool {
        construction::roof_at(p)
            || self.list.iter().any(|q| {
                matches!(q.k, 13 | 19 | 24 | 26..=29)
                    && q.p.distance(p) < if q.k == 13 { 1.32 } else { 2.34 }
            })
    }
    fn hot(&self, p: Vec3, rain: f32, home: &homestead::Home) -> bool {
        home.sites
            .iter()
            .any(|&(q, f)| !f && q.distance(p) < 3.85 && (rain < 0.37 || self.covered(q)))
    }
    pub fn advance(&mut self, dt: f32, rain: f32, home: &homestead::Home) -> bool {
        let mut changed = false;
        for i in 0..self.list.len() {
            let a = self.list[i];
            if let Some(time) = a.left {
                if time > 0. && self.hot(a.p, rain, home) {
                    let left = (time - dt).max(0.);
                    self.list[i].left = Some(left);
                    changed |= left == 0.;
                }
            }
        }
        changed
    }
    pub fn cook(
        &mut self,
        i: usize,
        rain: f32,
        home: &homestead::Home,
        raw: &mut u32,
    ) -> Result<&'static str, &'static str> {
        let a = self.list[i];
        if a.left == Some(0.) {
            self.meals[a.preserves() as usize] += 1;
            self.list[i].left = None;
            return Ok(if a.preserves() {
                "Smoked meat packed"
            } else {
                "Roast meat packed"
            });
        }
        if !self.hot(a.p, rain, home) {
            return Err("Needs a fire nearby and a rain hood during showers");
        }
        if a.left.is_some() {
            return Err("Still cooking. You can leave and come back.");
        }
        if *raw == 0 {
            return Err("Collect meat from game first");
        }
        *raw -= 1;
        self.list[i].left = Some(if a.preserves() { 40. } else { 16. });
        Ok(if a.preserves() {
            "Preserving meat for 40 seconds"
        } else {
            "Cooking meat for 16 seconds"
        })
    }
    pub fn draw(&self, m: &mut Mesh, c: Camera) {
        let mut lamps = Vec::new();
        for &v in &self.list {
            let d = v.p - c.eye;
            let dist = d.length_squared();
            if dist > 94. * 94. {
                continue;
            }
            if v.k >= 30 {
                lamps.push(v.p + Vec3::Y * campart::lamp(v.k))
            }
            if d.dot(c.dir()) < -4. {
                continue;
            }
            let stock = if v.storage() {
                self.stores
                    .get(&v.id())
                    .map(|s| s.iter().sum())
                    .unwrap_or(0)
            } else {
                u32::from(v.left.is_some())
            };
            campart::draw(m, v.k, v.p, v.r, c.t, dist < 20. * 20., stock)
        }
        for p in lamps {
            hearth::lamp(p, c, false)
        }
    }
    pub fn closest(&self, c: Camera, remove: bool) -> Option<usize> {
        self.list
            .iter()
            .enumerate()
            .filter_map(|(i, a)| {
                let v = a.marker() - c.eye;
                let d = v.length();
                let t = v.dot(c.dir());
                let miss = v.cross(c.dir()).length();
                let r = if (10..=13).contains(&a.k) {
                    if remove {
                        0.43
                    } else {
                        0.37
                    }
                } else {
                    (campart::radius(a.k) * 0.78).clamp(0.42, 1.1)
                };
                (t > 0.15
                    && miss < r + 0.045 * d
                    && d < if remove { 6.0 } else { 4.35 }
                    && (remove || matches!(a.k,0..=12|14..=18|20..=23|25)))
                .then_some((i, miss + 0.18 * d))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|a| a.0)
    }
    pub fn focus(&self, c: Camera) -> Option<Focus> {
        if let Some(i) = self.closest(c, false) {
            let a = self.list[i];
            return Some(match a.k {
                0..=9 => Focus::Store(a.id(), a.k),
                20..=23 => Focus::Sleep(a.p),
                25 => Focus::Sit(a.p),
                _ => Focus::Cook(i),
            });
        }
        if let Some((kind, p)) = construction::utility(c.eye, c.dir()) {
            return Some(if kind == 20 {
                Focus::Sleep(p)
            } else {
                Focus::Store(key(p, 38), 38)
            });
        }
        None
    }
    pub fn prompt(&self, c: Camera, home: &homestead::Home) -> Option<String> {
        Some(match self.focus(c)? {
            Focus::Store(_, k) => format!(
                "Open {}",
                if k == 38 {
                    "Sea chest"
                } else {
                    campart::NAMES[k]
                }
            ),
            Focus::Sit(_) => "Sit and rest".into(),
            Focus::Sleep(p) => super::borough::bed_hint(p),
            Focus::Cook(i) => {
                let v = self.list[i];
                match v.left {
                    Some(0.) => "Collect cooked meat".into(),
                    Some(_) if !self.hot(v.p, c.rain, home) => {
                        "Cooking paused   /   Cover the fire".into()
                    }
                    Some(t) => format!("Cooking    {:.0} s", t.ceil()),
                    None => {
                        if v.preserves() {
                            "Preserve meat".into()
                        } else {
                            "Hang meat over fire".into()
                        }
                    }
                }
            }
        })
    }
    pub fn remove(&mut self, c: Camera, stock: &mut [u32; 12]) -> Option<Result<String, String>> {
        let i = self.closest(c, true)?;
        let v = self.list[i];
        if self.full(v.id()) {
            return Some(Err("Empty the storage first".into()));
        }
        if v.left.is_some() {
            return Some(Err("Collect the food first".into()));
        }
        if matches!(v.k,20..=23){super::borough::vacate(v.p)}
        self.list.remove(i);
        self.stores.remove(&v.id());
        let (l, s) = COST[v.k];
        let (j, n) = extra(v.k);
        stock[0] += l;
        stock[1] += s;
        stock[j] += n;
        Some(Ok(format!("Recovered {}", cost(v.k))))
    }
}

pub(super) fn color(m: &mut Mesh, valid: bool) {
    for v in &mut m.vtx {
        v.aux = if valid { 1. } else { 0. }
    }
}
pub(super) fn ground(c: Camera) -> (Vec3, bool) {
    let dir = c.dir();
    if let Ok(at) = terrain::digging::aim(c.eye, dir) {
        return (at, at.distance(c.eye) < 6.6);
    }
    let p = c.eye + dir.with_y(0.).normalize_or(Vec3::NEG_Z) * 3.4;
    (p.with_y(terrain::rock_top(p.x, p.z)), false)
}
impl Camp {
    pub fn site(
        &self,
        c: Camera,
        k: usize,
        r: u8,
        home: &homestead::Home,
        stock: [u32; 12],
    ) -> (Part, Result<(), &'static str>) {
        let mount = (10..=13).contains(&k);
        let (mut p, mut ok) = ground(c);
        let mut deck = false;
        if mount {
            let anchor = home
                .sites
                .iter()
                .filter_map(|&(q, f)| {
                    let v = q + Vec3::Y * 0.32 - c.eye;
                    (!f && v.length() < 5.6 && v.normalize_or_zero().dot(c.dir()) > 0.88)
                        .then_some((q, v.cross(c.dir()).length()))
                })
                .min_by(|a, b| a.1.total_cmp(&b.1));
            ok = anchor.is_some();
            if let Some((root, _)) = anchor {
                p = root
            }
        } else if let Some(q) = construction::deck(c.eye, c.dir()) {
            if q.distance(c.eye) < 6.6 {
                deck = true;
                p = q;
                ok = true
            }
        }
        let v = Part {
            k,
            p,
            r: r % 4,
            left: None,
        };
        let radius = campart::radius(k);
        let check = || {
            if !ok {
                return Err(if mount {
                    "Aim at a campfire"
                } else {
                    "Aim at nearby ground"
                });
            }
            if self.list.len() >= 320 {
                return Err("Camp limit reached");
            }
            if mount {
                if self
                    .list
                    .iter()
                    .any(|b| b.p == p && (10..=13).contains(&b.k) && (k == 13) == (b.k == 13))
                {
                    return Err("This fire fitting is already occupied");
                }
            } else {
                if !deck && p.y < 0.22 {
                    return Err("Choose dry ground");
                }
                if (c.eye - p).with_y(0.).length() < radius * 0.46 + 0.22 {
                    return Err("Step clear of the piece");
                }
                if super::routes::protects(p,radius*0.8){return Err("Leave room beside the stonework")}
                if !deck && super::garden::protects(p, radius*0.68){return Err("Leave room beside the garden")}
                if !deck && logging::protects(p, radius * 0.56)
                    || husbandry::protects(p, radius * 0.57)
                {
                    return Err("Clear nearby roots");
                }
                let canopy = matches!(k, 24 | 26 | 27);
                if !canopy && home.protects(p, radius * 0.68) {
                    return Err("Leave space beside the fire");
                }
                for a in &self.list {
                    let companion = |u: usize, w: usize| {
                        matches!(u, 24 | 26 | 27) && !matches!(w, 13 | 24 | 26 | 27)
                    };
                    if (p - a.p).with_y(0.).length() < (radius + campart::radius(a.k)) * 0.68
                        && (p.y - a.p.y).abs() < 1.65
                        && !companion(k, a.k)
                        && !companion(a.k, k)
                    {
                        return Err("Space already occupied");
                    }
                }
                if deck {
                    if construction::occupied(p, radius * 0.72) {
                        return Err("Move away from walls or furniture");
                    }
                } else {
                    for j in 0..8 {
                        let a = j as f32 * std::f32::consts::FRAC_PI_4;
                        let b = p + vec3(a.cos(), 0., a.sin()) * radius * 0.74;
                        if (terrain::rock_top(b.x, b.z) - p.y).abs() > 0.22 + 0.14 * radius {
                            return Err("Level this spot first");
                        }
                    }
                }
            }
            let (l, s) = COST[k];
            let (j, n) = extra(k);
            if l > stock[0] || s > stock[1] {
                return Err("Gather more logs or stone");
            }
            if stock[j] < n {
                return Err(match j {
                    7 => "Collect a hide first",
                    11 => "Fell a tree for resin",
                    _ => "Cut grass for palm fibre",
                });
            }
            Ok(())
        };
        (v, check())
    }
    pub fn place(
        &mut self,
        c: Camera,
        k: usize,
        r: u8,
        home: &homestead::Home,
        stock: &mut [u32; 12],
    ) -> Result<String, String> {
        let (a, res) = self.site(c, k, r, home, *stock);
        res?;
        let (l, s) = COST[k];
        let (i, n) = extra(k);
        stock[0] -= l;
        stock[1] -= s;
        stock[i] -= n;
        self.list.push(a);
        if !(10..=13).contains(&k) {
            husbandry::disturb(a.p, 0.78 * campart::radius(k))
        }
        Ok(format!("Built {}", campart::NAMES[k]))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chest_preserves_inventories_at_capacity_and_on_reload() {
        let mut c = Camp::default();
        let mut carry = [0; 12];
        carry[1] = 49;
        let id = key(vec3(12., 4., -17.), 38);
        c.chest = Some((id, 38));
        for _ in 0..48 {
            c.transfer(&mut carry, 1, true).unwrap();
        }
        assert!(c.transfer(&mut carry, 1, true).is_err());
        assert_eq!(carry[1], 1);
        c.chest = None;
        assert!(c.transfer(&mut carry, 1, false).is_err());
        let mut d = Camp::load(&c.save());
        assert!(d.full(id));
        d.chest = Some((id, 38));
        for _ in 0..48 {
            d.transfer(&mut carry, 1, false).unwrap();
        }
        assert_eq!(carry[1], 49);
        assert!(!d.full(id));
    }
    #[test]
    fn filled_storage_and_meals_block_removal() {
        let mut c = Camp::default();
        let mut carry = [0; 12];
        let mut view = Camera::new();
        view.pitch = 0.;
        view.yaw = 0.;
        let chest = Part {
            p: vec3(12., 3., 4.),
            k: 7,
            r: 2,
            left: None,
        };
        c.list.push(chest);
        let id = chest.id();
        c.chest = Some((id, 7));
        carry[1] = 1;
        c.transfer(&mut carry, 1, true).unwrap();
        view.eye = chest.marker() + Vec3::Z * 2.;
        let mut c = Camp::load(&c.save());
        assert!(c.remove(view, &mut carry).unwrap().is_err());
        assert_eq!(c.list.len(), 1);
        assert_eq!(carry, [0; 12]);
        c.chest = Some((id, 7));
        c.transfer(&mut carry, 1, false).unwrap();
        assert!(c.remove(view, &mut carry).unwrap().is_ok());
        assert!(c.list.is_empty());
        let full = Part {
            k: 11,
            left: Some(0.),
            ..chest
        };
        c.list.push(full);
        view.eye = full.marker() + Vec3::Z * 2.;
        assert!(c.remove(view, &mut carry).unwrap().is_err());
    }
    #[test]
    fn smoking_pauses_in_rain_and_resumes_under_cover() {
        let mut c = Camp::default();
        let mut h = homestead::Home::default();
        let fire = vec3(3., 4., 4.);
        h.sites.push((fire, false));
        c.list.push(Part {
            k: 15,
            r: 1,
            left: None,
            p: fire + Vec3::X * 2.,
        });
        let mut game = 2;
        c.cook(0, 0., &h, &mut game).unwrap();
        assert!(c.cook(0, 0., &h, &mut game).is_err());
        assert_eq!(game, 1);
        assert!(!c.advance(14., 0., &h));
        assert!(!c.advance(60., 0.8, &h));
        let mut c = Camp::load(&c.save());
        assert_eq!(c.list[0].left, Some(26.));
        c.list.push(Part {
            k: 13,
            r: 1,
            left: None,
            p: fire,
        });
        assert!(c.advance(26., 1., &h));
        c.cook(0, 1., &h, &mut game).unwrap();
        assert_eq!(game, 1);
        assert_eq!(c.meals, [0, 1, 0, 0]);
    }
    #[test]
    fn saved_meal_finishes_exactly_once() {
        let mut c = Camp::default();
        let mut h = homestead::Home::default();
        let p = Vec3::Y;
        h.sites.push((p, false));
        let mut meat = 1;
        c.list.push(Part {
            p,
            k: 11,
            r: 3,
            left: None,
        });
        c.cook(0, 0., &h, &mut meat).unwrap();
        c.advance(8., 0., &h);
        let mut d = Camp::load(&c.save());
        d.list.push(Part {
            p,
            k: 13,
            r: 0,
            left: None,
        });
        assert!(d.advance(8., 1., &h));
        d.cook(0, 1., &h, &mut meat).unwrap();
        assert!(d.cook(0, 0., &h, &mut meat).is_err());
        assert_eq!(d.meals[0], 1);
        assert_eq!(meat, 0)
    }
}
