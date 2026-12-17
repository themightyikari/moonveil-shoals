//! Per-world resources and stations. Stone IDs use world cells and a local
//! index. Only collected IDs are written to disk. A visit never rolls loot again.
use super::*;
use crate::util::Rng;
use serde_json::{json, Value};
use std::collections::BTreeSet;
const CELL: f32 = 5.2;
pub(super) const FIRE: usize = 39;
pub(super) const FORGE: usize = 40;
// The hammer is equipment, separate from the Remove plan and the ten
// blueprint actions. Only the selected plan is stored as a recipe ID.
pub(super) const HAMMER: usize = furnish::END + 10;
pub(super) const HOT: [usize; 10] = [0, 1, 34, 35, 36, 37, 38, 39, 41, HAMMER];
pub(super) const EXT: [&str; 8] = [
    "Pickaxe",
    "Hoe",
    "Machete",
    "Sow grass",
    "Plant tree",
    "Campfire",
    "Forge",
    "Torch",
];
pub(super) const TIPS: [&str; 8] = [
    "Aim at bedrock. Fresh cuts can yield stone.",
    "Open Terrain to dig, raise, level, clear or make a path.",
    "Chain strikes, cut kelp, clear grass or hunt crabs while diving.",
    "Use a grass seed on clear soil with the cultivator.",
    "Plant one tree seed on open ground with the cultivator.",
    "Set on dry, level soil. Interact nearby to sit and save.",
    "Place on firm soil. Interact nearby to refine materials.",
    "Held light. Extinguishes under water and relights in air.",
];
#[derive(Default)]
pub(super) struct Home {
    pub stone: u32,
    pub grass: u32,
    pub seeds: u32,
    pub coal: u32,
    pub ingots: u32,
    pub tempered: bool,
    pub edge: bool,
    pub sites: Vec<(Vec3, bool)>,
    pub sitting: Option<Vec3>,
    pub rest: f32,
    pub day: u32,
    pub seen_hour: Option<f32>,

    pub drops: u32,
    pub notice: String,
    collected: BTreeSet<u64>,
    cells: Option<(i32, i32)>,
    pub(super) loose: Vec<(u64, Vec3, f32)>,
}
pub(super) fn cost(k: usize) -> (u32, u32) {
    match k {
        254..=544 => {let p=super::pilot::seafaring::price(k);(p[0],p[1])},
        205..=253 => super::stone::cost(k),
        151..=204 => super::garden::cost(k),
        80..=150 => (construction::COST[k - 49], 0),
        42..=79 => camp::COST[k - 42],
        FIRE => (3, 6),
        FORGE => (5, 10),
        4..=33 => (construction::COST[k - 4], 0),
        _ => (0, 0),
    }
}
pub(super) fn hand(k: usize) -> bool {
    k == 41 || k < 4 || (34..=38).contains(&k) || planting(k) || terrain_mode(k)
}
pub(super) fn planting(k: usize) -> bool {
    matches!(k, 37 | 38 | 151..=162 | garden::TILL)
}
pub(super) fn terrain_mode(k: usize) -> bool {
    matches!(k, 1..=3 | 35 | garden::PATH | garden::GRADE)
}
pub(super) fn equipment_for(k: usize) -> usize {
    match k {
        2 | 3 | garden::PATH | garden::GRADE => 35,
        151..=162 | garden::TILL => 37,
        _ => k,
    }
}
pub(super) fn charge(k: usize) -> String {
    let (l, s) = cost(k);
    match k {
        254..=544 => super::pilot::seafaring::bill(super::pilot::seafaring::price(k)),
        205..=253 => super::stone::charge(k),
        151..=162 => "1 planting seed".into(),
        42..=79 => camp::cost(k - 42),
        37 => "1 grass seed".into(),
        38 => "1 tree seed".into(),
        9 => "Refund".into(),
        _ if s > 0 => format!("{l} logs  +  {s} stone"),
        _ if l == 1 => "1 log".into(),
        _ if l > 0 => format!("{l} logs"),
        _ => "Tool".into(),
    }
}
pub(super) const RECIPES: [(&str, &str, &str); 11] = [
    (
        "Charcoal",
        "Fire   /   1 log",
        "Make 2 charcoal for the forge.",
    ),
    (
        "Bound axe",
        "Bench   /   3 logs + 2 stone",
        "Improve the log yield of felled trees.",
    ),
    (
        "Smelt iron",
        "Forge   /   1 hematite + 1 charcoal",
        "Use the Workshop tab to process ore.",
    ),
    (
        "Forged pick",
        "Workshop   /   Copper then iron",
        "Gain extra stone from new quarry cuts.",
    ),
    (
        "Grass bundle",
        "Bench   /   1 log + 1 grass seed",
        "Split and dry a cutting for 3 grass seeds.",
    ),
    (
        "Eat roast",
        "Pack   /   1 roast meat",
        "Cook on a spit first. Recover up to 35 health.",
    ),
    (
        "Hide dressing",
        "Bench   /   1 hide",
        "Patch up and recover up to 20 health.",
    ),
    (
        "Eat smoked meat",
        "Pack   /   1 smoked meat",
        "Recover 50 health. Preserve meat on a smoking basket.",
    ),
    (
        "Hide mantle",
        "Bench   /   2 hide",
        "Wear a mantle to reduce the damage from a rush.",
    ),
    ("Eat kelp", "Pack   /   1 kelp", "Restore up to 38 stamina."),
    (
        "Crush shells",
        "Pack   /   2 shells",
        "Make three pieces of limestone for building.",
    ),
];
impl Home {
    pub fn encode(&self) -> Value {
        json!({
           "stone":self.stone,"grass":self.grass,"seeds":self.seeds,"coal":self.coal,"metal":self.ingots,
           "tempered":self.tempered,"edge":self.edge,"day":self.day,"drops":self.drops,"collected":self.collected,
           "stations":self.sites.iter().map(|(p,f)|json!([p.to_array().map(f32::to_bits),f])).collect::<Vec<_>>()
        })
    }
    pub fn decode(v: &Value) -> Self {
        let val = |k: &str| v[k].as_u64().unwrap_or(0).min(u32::MAX as u64) as u32;
        let mut x = Self {
            stone: val("stone"),
            grass: val("grass"),
            seeds: val("seeds"),
            coal: val("coal"),
            ingots: val("metal"),
            tempered: v["tempered"].as_bool() == Some(true),
            edge: v["edge"].as_bool() == Some(true),
            day: val("day"),
            drops: val("drops"),
            ..Default::default()
        };
        x.collected = v["collected"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_u64)
            .take(120000)
            .collect();
        for row in v["stations"].as_array().into_iter().flatten().take(96) {
            if let (Ok(bits), Some(f)) = (
                serde_json::from_value::<[u32; 3]>(row[0].clone()),
                row[1].as_bool(),
            ) {
                let p = Vec3::from_array(bits.map(f32::from_bits));
                if p.is_finite()
                    && p.y >= 0.
                    && p.y < 109.
                    && p.x.abs().max(p.z.abs()) <= world::bound()
                {
                    x.sites.push((p, f))
                }
            }
        }
        x
    }
    pub fn invalidate(&mut self) {
        self.cells = None
    }
    pub fn clock(&mut self, dt: f32, c: Camera) {
        if c.sky.active()
            && c.sky.clock == 1
            && self
                .seen_hour
                .is_some_and(|h| h > 23.95 && c.sky.hour < 0.05)
        {
            self.day = self.day.saturating_add(1)
        }
        self.seen_hour = Some(c.sky.hour);
        if self
            .sitting
            .is_some_and(|p| p.distance(c.eye) > 4.15 || !c.motion.foot)
        {
            self.sitting = None
        }
        self.rest = if self.sitting.is_some() {
            (self.rest + dt * 2.8).min(75.)
        } else {
            (self.rest - dt).max(0.)
        };
    }
    pub fn refresh(&mut self, eye: Vec3) {
        let a = (eye.x / CELL).floor() as i32;
        let b = (eye.z / CELL).floor() as i32;
        if self.cells == Some((a, b)) {
            return;
        }
        self.cells = Some((a, b));
        self.loose.clear();
        if eye.y < -20. {
            self.cells = None;
            return;
        }
        let spec = world::active();
        let seed = spec.seed;
        let districts = if spec.generator >= 12 { terrain::districts() } else { vec![] };
        for j in b - 4..=b + 4 {
            for i in a - 4..=a + 4 {
                let id = world::key(seed, 0x53484f5245, i, j, 41);
                let mut rng = Rng::new(id);
                let x = (i as f32 + rng.range(0.15, 0.85)) * CELL;
                let z = (j as f32 + rng.range(0.15, 0.85)) * CELL;
                let y = terrain::height(x, z);
                if !(0.23..96.).contains(&y) {
                    continue;
                }
                let edge = y < 4.8;
                if !rng.chance(if edge { 0.82 } else { 0.49 }) {
                    continue;
                }
                let count = if edge {
                    2 + rng.below(3)
                } else {
                    1 + rng.below(3)
                };
                for k in 0..count {
                    let key = world::key(seed, 0x53484f5245, i, j, k as u64);
                    let x = x + rng.range(-0.89, 0.89);
                    let z = z + rng.range(-0.86, 0.86);
                    let r = rng.range(0.105, 0.216);
                    if self.collected.contains(&key) {
                        continue;
                    }
                    let (p, n) = terrain::bed_contact(x, z);
                    if n.y < 0.76
                        || p.y < 0.25
                        || (p.y - y).abs() > 0.69
                        || districts.iter().any(|d| d.distance(p) < r + 0.4)
                        || terrain::in_temple(p)
                        || self.protects(p, 0.14)
                    {
                        continue;
                    }
                    if self
                        .loose
                        .iter()
                        .rev()
                        .take(8)
                        .any(|(_, q, s)| p.distance(*q) < r + s)
                    {
                        continue;
                    }
                    if construction::plot(p, 0.1) {
                        continue;
                    }
                    self.loose.push((key, p, r));
                }
            }
        }
    }
    pub fn stone_near(&self, c: Camera) -> Option<(usize, Vec3)> {
        self.loose
            .iter()
            .enumerate()
            .filter_map(|(i, (_, p, r))| {
                let v = *p + Vec3::Y * (*r * 0.46) - c.eye;
                let d = v.length();
                let ahead = v.normalize_or_zero().dot(c.dir());
                (d <= 3.95 && ahead > 0.40).then_some((i, *p, d - ahead * 4.))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .map(|(i, p, _)| (i, p))
    }
    pub fn pickup(&mut self, i: usize) -> String {
        let (id, _, _) = self.loose.swap_remove(i);
        if self.collected.insert(id) {
            self.stone = self.stone.saturating_add(1)
        }
        format!("Stone  +1     /     {} carried", self.stone)
    }
    pub fn protects(&self, p: Vec3, r: f32) -> bool {
        self.sites.iter().any(|(q, f)| {
            (q.y - p.y).abs() < r + 1.6
                && (*q - p).with_y(0.).length() < r + if *f { 1.1 } else { 0.86 }
        })
    }
    pub fn near(&self, c: Camera, remove: bool) -> Option<usize> {
        self.sites
            .iter()
            .enumerate()
            .filter_map(|(i, (p, f))| {
                let v = *p + Vec3::Y * if *f { 0.72 } else { 0.29 } - c.eye;
                let d = v.length();
                let dot = v.normalize_or_zero().dot(c.dir());
                let base = (*p - c.eye).normalize_or_zero().dot(c.dir());
                (d < if remove { 6. } else { 3.8 } && dot > if remove { 0.966 } else { 0.55 })
                    .then_some((i, d * 0.08 - dot.max(base) * 5.))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|a| a.0)
    }
    pub fn stations(&self, p: Vec3) -> [bool; 3] {
        let has = |kind| {
            self.sites
                .iter()
                .any(|(q, f)| *f == kind && q.distance(p) < 4.45)
        };
        [
            has(false) || borough::near(FIRE, p, 4.45) || routes::nearest(p, 222, 4.45).is_some(),
            construction::bench(p),
            has(true) || borough::near(FORGE, p, 4.45) || routes::nearest(p, 222, 4.45).is_some(),
        ]
    }
    pub fn craft(
        &mut self,
        i: usize,
        p: Vec3,
        wood: &mut u32,
    ) -> Result<&'static str, &'static str> {
        let [fire, bench, forge] = self.stations(p);
        match i {
            0 if !fire => Err("Move within 4 m of a campfire"),
            1 | 4 if !bench => Err("Stand beside a placed workbench"),
            2 | 3 if !forge => Err("Stand beside a forge"),
            0 if *wood >= 1 => {
                *wood -= 1;
                self.coal += 2;
                Ok("Made 2 charcoal")
            }
            1 if self.edge => Err("Your axe is already bound"),
            1 if *wood >= 3 && self.stone >= 2 => {
                *wood -= 3;
                self.stone -= 2;
                self.edge = true;
                Ok("Axe upgraded. Split wood bundles yield more.")
            }
            2|3 => Err("Open the Workshop tab to improve tools or smelt ore"),
            4 if self.grass > 0 && *wood >= 1 => {
                *wood -= 1;
                self.grass += 2;
                Ok("Dried 3 seeds from one grass cutting")
            }
            _ => Err("Gather the missing materials first"),
        }
    }
    pub fn place(&self, c: Camera, p: Vec3, k: usize, logs: u32) -> Result<(), &'static str> {
        let r = if k == FORGE { 1.1 } else { 0.86 };
        if p.y < 0.33 || p.y > 104. {
            return Err("Choose dry ground above the tide");
        }
        if (c.eye - p).with_y(0.).length() < r + 0.34 {
            return Err("Aim a little farther from your feet");
        }
        if self.sites.len() >= 96 {
            return Err("Station limit reached");
        }
        if self.protects(p, r + 0.18)
            || construction::plot(p, r)
            || logging::protects(p, r)
            || terrain::in_temple(p)
        {
            return Err("Clear space around the station");
        }
        for i in 0..10 {
            let a = std::f32::consts::TAU * i as f32 / 10.;
            let q = p + vec3(a.sin(), 0., a.cos()) * r;
            if (terrain::rock_top(q.x, q.z) - p.y).abs() > 0.28
                || !clearance::swimmable(q + Vec3::Y * 0.3, 0.14)
            {
                return Err("Find a flatter spot or level the ground");
            }
        }
        let (l, s) = cost(k);
        if logs < l {
            return Err("Chop a tree for logs");
        }
        if self.stone < s {
            return Err("Pick up loose stones uphill from the beach");
        }
        Ok(())
    }
    pub fn build(&mut self, c: Camera, k: usize, wood: &mut u32) -> Result<String, String> {
        let p = terrain::digging::aim(c.eye, c.dir())?;
        self.place(c, p, k, *wood)?;
        let (l, s) = cost(k);
        *wood -= l;
        self.stone -= s;
        self.sites.push((p, k == FORGE));
        self.invalidate();
        husbandry::disturb(p, if k == FORGE { 1.1 } else { 0.86 });
        Ok(if k == FIRE {
            "Campfire lit. Interact to sit and save."
        } else {
            "Forge built. Interact to craft."
        }
        .into())
    }
    pub fn dismantle(&mut self, i: usize, wood: &mut u32) -> String {
        let (_, f) = self.sites.remove(i);
        let (l, s) = cost(if f { FORGE } else { FIRE });
        *wood += l;
        self.stone += s;
        self.sitting = None;
        self.invalidate();
        format!("Recovered {l} logs and {s} stone")
    }
    pub fn view(&self, mut c: Camera) -> Camera {
        if self.sitting.is_some() {
            c.eye.y -= 0.68;
        }
        c
    }
    pub fn draw(&mut self, m: &mut Mesh, c: Camera) {
        self.refresh(c.eye);
        let focus = self.stone_near(c).map(|(i, _)| i);
        for (i, &(key, p, r)) in self.loose.iter().enumerate() {
            let d = p - c.eye;
            if d.length_squared() > 18. * 18. || d.dot(c.dir()) < -0.5 {
                continue;
            }
            pebbles::stone(m, p, r, key, Some(i) == focus,d.length_squared()<36.);
        }
        super::borough::firelight(m,c,&self.sites)
    }
}
mod pebbles;
pub(super) use pebbles::stone_review;
