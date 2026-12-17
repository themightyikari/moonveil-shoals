//! Per-world resources and stations. Stone IDs use world cells and a local
//! index. Only collected IDs are written to disk. A visit never rolls loot again.
use super::*;
use crate::util::Rng;
use serde_json::{json, Value};
use std::collections::BTreeSet;
const CELL: f32 = 5.2;
pub(super) const FIRE: usize = 39;
pub(super) const FORGE: usize = 40;
pub(super) const HOT: [usize; 10] = [0, 1, 34, 35, 36, 37, 38, 39, 41, 9];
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
    "Clear a patch, or choose seeds in Inventory to plant.",
    "Cut grass to gather seeds.",
    "Use a grass seed on clear soil with the hoe.",
    "Plant one tree seed on open ground with the hoe.",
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
        42..=79 => camp::COST[k - 42],
        FIRE => (3, 6),
        FORGE => (5, 10),
        4..=33 => (construction::COST[k - 4], 0),
        _ => (0, 0),
    }
}
pub(super) fn hand(k: usize) -> bool {
    k == 41 || k < 4 || (34..=38).contains(&k)
}
pub(super) fn charge(k: usize) -> String {
    let (l, s) = cost(k);
    match k {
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
pub(super) const RECIPES: [(&str, &str, &str); 9] = [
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
        "Smelt metal",
        "Forge   /   3 stone + 1 charcoal",
        "Extract 1 iron from the local stone.",
    ),
    (
        "Forged pick",
        "Forge   /   2 iron + 1 log",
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
        let seed = world::active().seed;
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
                (d < if remove { 6. } else { 3.8 } && dot > if remove { 0.966 } else { 0.55 })
                    .then_some((i, d - dot * 4.))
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
        [has(false), construction::bench(p), has(true)]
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
                Ok("Axe upgraded. Extra logs when felling.")
            }
            2 if self.stone >= 3 && self.coal > 0 => {
                self.stone -= 3;
                self.coal -= 1;
                self.ingots += 1;
                Ok("Smelted 1 iron")
            }
            3 if self.tempered => Err("Your pick is already forged"),
            3 if self.ingots >= 2 && *wood >= 1 => {
                self.ingots -= 2;
                *wood -= 1;
                self.tempered = true;
                Ok("Pick upgraded. More stone per cut.")
            }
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
            stone(m, p, r, key, Some(i) == focus, d.length_squared() < 64.);
        }
        hearth::draw(m, c, &self.sites)
    }
}
fn stone(m: &mut Mesh, root: Vec3, r: f32, key: u64, hot: bool, near: bool) {
    let mut g = Rng::new(key);
    let tint = vec3(0.42, 0.38, 0.32).lerp(vec3(0.51, 0.55, 0.56), g.f32()) * g.range(0.65, 1.17);
    let pivot = root + Vec3::Y * (r * 0.28);
    let n = if near { 10 } else { 6 };
    let bands = if near { 6 } else { 4 };
    let phase = g.range(0., 6.28);
    let y = g.range(0.52, 0.84);
    let first = m.vtx.len() as u32;
    for i in 0..=bands {
        let t = (i as f32 / bands as f32 - 0.5) * std::f32::consts::PI;
        for j in 0..n {
            let a = phase + j as f32 / n as f32 * std::f32::consts::TAU;
            let v = vec3(t.cos() * a.sin(), t.sin(), t.cos() * a.cos());
            let p = pivot + v * vec3(1.18, y, 0.84) * r * (1. + 0.10 * (a * 3. + t * 2.).cos());
            let normal = (v / vec3(1.18, y, 0.84)).normalize();
            let c = tint * (0.83 + 0.23 * v.y + 0.13 * (a * 3.).sin());
            m.v(
                p,
                normal,
                if hot {
                    c * 1.5 + vec3(0.23, 0.12, 0.0)
                } else {
                    c
                },
                if hot { 1. } else { 20. },
                0.,
            );
            if i > 0 {
                let b = first + (i - 1) * n;
                let u = b + j;
                let v = b + (j + 1) % n;
                m.quad(u, v, v + n, u + n)
            }
        }
    }
}
