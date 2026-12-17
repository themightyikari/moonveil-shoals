//! Cultivation runs on the same clock as the settlement. Soil, harvests and reservoir
//! levels belong to a world, even when the camera leaves a streamed sector.
use super::{
    construction::cultivation::{draw, size},
    *,
};
use serde_json::{json, Value};
use std::sync::RwLock;
mod irrigation;
mod soil;
mod tending;
pub(super) const TILL: usize = homestead::HAMMER + 1;
pub(super) const PATH: usize = TILL + 1;
pub(super) const GRADE: usize = PATH + 1;

pub(super) fn needs_tilling(k: usize) -> bool {
    matches!(k, 151..=153 | 157 | 160 | 161)
}
#[cfg(test)]
mod tests;

pub(super) const NAMES: [&str; 54] = [
    "Sweet potato mound",
    "Taro bed",
    "Yam stakes",
    "Breadfruit sapling",
    "Banana sucker",
    "Coconut sprout",
    "Pineapple crown",
    "Chili pot",
    "Sea grape cutting",
    "Pandan bed",
    "Wild ginger patch",
    "Turmeric tub",
    "Rain barrel",
    "Roof collector",
    "Clay cistern",
    "Overflow basin",
    "Cane flume",
    "Flume turn",
    "Flume split",
    "Closing sluice",
    "Soak trench",
    "Compost box",
    "Mulch crib",
    "Seed nursery",
    "Low wattle",
    "High wattle",
    "Weave gate",
    "Crop hoop",
    "Shade canopy",
    "Nursery screen",
    "Root barrier",
    "Rope trellis",
    "Bee shelter",
    "Water trough",
    "Stretch frame",
    "Tanning vat",
    "Hide scraper",
    "Coir comb",
    "Fiber spindle",
    "Cloth loom",
    "Netting frame",
    "Thread chest",
    "Dye bath",
    "Potter’s wheel",
    "Stone mortar",
    "Coconut press",
    "Drying shelf",
    "Steaming pit",
    "Herb rail",
    "Bread oven",
    "Brine crock",
    "Grinding table",
    "Curing cupboard",
    "Pantry rack",
];
pub(super) fn name(k: usize) -> &'static str {
    NAMES[k - 151]
}
pub(super) fn cost(k: usize) -> (u32, u32) {
    match k {
        151..=162 => (0, 0),
        163 => (2, 0),
        164 => (3, 0),
        165 => (2, 3),
        166 => (1, 2),
        167..=169 | 171 | 175 | 178 | 180 | 181 | 182 => (1, 0),
        170 | 172..=174 | 176 | 177 | 179 | 183 | 185 | 187..=189 | 191..=192 | 197 | 199 | 204 => {
            (2, 0)
        }
        190 | 196 | 202..=203 => (3, 1),
        200 => (2, 4),
        _ => (1, 2),
    }
}
pub(super) fn help(k: usize) -> &'static str {
    match k {
        151 | 153 | 157 | 158 => {
            "Plant in full sun on a drier inland bank. Interact to water and harvest."
        }
        152 | 160 => "Likes wet soil and partial shade. Run a soak trench beside the bed.",
        154 | 155 => "Grow in a sheltered sunny spot. Water well and pick fruit repeatedly.",
        156 | 159 => "Tolerates salt spray. Plant beside the beach in bright light.",
        161 | 162 => "Keep the roots moist. Place a shade canopy over the bed.",
        163..=166 => {
            "Collects rain. Rotate the outlet toward a flume. Interact to fill your flask."
        }
        167..=169 => {
            "Aim past an outlet to snap. Keep the next joint level or downhill. Rotate to align."
        }
        170 => "Fit along the flume. Interact to stop or release the water.",
        171 => "Fit at the end of a flume. Water seeps into beds within two metres.",
        172 | 173 => "Turn a kelp frond or two palm fibres into compost for a nearby crop.",
        174 => "Split a grass seed into three planting seeds or save seed from produce.",
        175..=177 => "Join wattle ends around ripe crops. Interact with the gate to open or close.",
        178 => "Set over a bed to screen salt spray and keep boars away.",
        179 => "Set above one bed for dappled shade. Reduces evaporation.",
        180 | 181 => "Shelters crops from salt spray within two metres.",
        182 => "Train vines alongside this support to accelerate growth.",
        183 => "Helps pollinate nearby crops for a larger harvest.",
        184 => "Fill your flask from rainwater. Moistens soil nearby.",
        185..=187 => "Work a hide into leather for protective gear.",
        188..=190 => "Weave three palm fibres or two fronds into cloth.",
        191 => "Knot cloth and leather into a wrist guard to soften hits.",
        192 => "Stitch two cloth into a bandage. Use it in Inventory under Garden.",
        193 => "Dip cloth in plant dye to make a field dressing.",
        194 => "Fire two stones into a larger watering flask.",
        195 | 197 | 199 | 201 | 202 | 203 => "Make travel preserves from two portions of produce.",
        196 => "Press one portion of fruit or greens for stamina.",
        198 | 200 => "Cook one portion of meat and produce for two hearty meals.",
        _ => "Pack one portion of produce with kelp as trail food.",
    }
}
fn flat(v: Vec3) -> f32 {
    v.with_y(0.).length()
}
#[derive(Clone, Copy, Debug)]
pub(super) struct Plot {
    pub id: u64,
    pub k: usize,
    pub p: Vec3,
    pub rot: u8,
    pub open: bool,
    pub growth: f32,
    pub health: f32,
    pub wet: f32,
    feed: f32,
    pub salt: f32,
    shade: f32,
    pub day: u32,
    pub picked: u32,
}
impl Plot {
    pub fn new(id: u64, k: usize, p: Vec3, rot: u8, day: u32) -> Self {
        Self {
            id,
            k,
            p,
            rot: rot % 4,
            open: k == 170,
            growth: 0.,
            health: 1.,
            wet: if k <= 162 { 0.61 } else { 0. },
            feed: 0.,
            salt: 0.,
            shade: 0.,
            day,
            picked: 0,
        }
    }
    fn side(self) -> Vec3 {
        [Vec3::Z, Vec3::X, -Vec3::Z, -Vec3::X][self.rot as usize]
    }
    fn right(self) -> Vec3 {
        Vec3::Y.cross(self.side())
    }
    fn crop(self) -> bool {
        self.k <= 162
    }
    fn link(self) -> bool {
        matches!(self.k, 167..=171)
    }
    fn cover(self) -> bool {
        matches!(self.k, 178 | 179)
    }
    fn barrier(self) -> bool {
        matches!(self.k,175..=177|180..=182)
    }
    fn bounds(self) -> Vec3 {
        let q = size(self.k);
        self.right().abs() * q.x + self.side().abs() * q.z + Vec3::Y * q.y
    }
    fn overlaps(self, b: Self) -> bool {
        if self.cover() && b.crop() || b.cover() && self.crop() {
            return false;
        }
        let span = self.bounds() + b.bounds();
        let delta = (self.p - b.p).abs();
        let pad = if self.barrier() && b.barrier() {
            0.155
        } else {
            0.025
        };
        delta.y < 1.6 && delta.x + pad < span.x && delta.z + pad < span.z
    }
    pub fn render(self, m: &mut Mesh) {
        draw(
            m,
            self.k,
            self.p,
            self.side(),
            self.growth,
            self.health,
            self.wet,
            self.open,
        )
    }
    fn blocks(self, eye: Vec3, body: f32) -> bool {
        if self.crop() || self.cover() || self.link() || self.open || self.k == 181 {
            return false;
        }
        let d = eye - self.p;
        if d.y < 0.0 || d.y > body + size(self.k).y {
            return false;
        }
        let s = self.bounds();
        d.x.abs() < s.x + 0.17 && d.z.abs() < s.z + 0.17
    }
}
static FOOTPRINTS: RwLock<Vec<Plot>> = RwLock::new(Vec::new());
// Snapshot the rotated planting beds once for the meadow pass. Their
// footprints remain stable as crops grow and irrigation levels change.
pub(super) fn bed_bounds() -> Vec<(Vec3, Vec3)> {
    FOOTPRINTS
        .read()
        .unwrap()
        .iter()
        .filter(|bed| bed.crop())
        .map(|bed| (bed.p, bed.bounds()))
        .collect()
}
pub(super) fn room(eye: Vec3, body: f32) -> bool {
    !FOOTPRINTS
        .read()
        .unwrap()
        .iter()
        .any(|v| v.blocks(eye, body))
}
pub(super) fn protects(p: Vec3, r: f32) -> bool {
    FOOTPRINTS.read().unwrap().iter().any(|v| {
        let d = (p - v.p).abs();
        let s = v.bounds();
        d.y < 1.8 && d.x < r + s.x && d.z < r + s.z
    })
}

#[derive(Clone)]
pub(super) struct Garden {
    soil: soil::Soil,
    pub beds: Vec<Plot>,
    next: u64,
    fraction: f64,
    pub elapsed: u64,
    pub seeds: u32,
    pub food: u32,
    pub jars: u32,
    pub meals: u32,
    pub cloth: u32,
    pub leather: u32,
    pub wraps: u32,
    pub guard: bool,
    pub flask: u32,
    pub large: bool,
    cache: std::collections::BTreeMap<u64, ([u16; 4], Arc<Mesh>)>,
    pub crops: Vec<(u64, Vec3)>,
    pub fences: Vec<(Vec3, Vec3)>,
}
impl Default for Garden {
    fn default() -> Self {
        Self {
            soil: Default::default(),
            cache: Default::default(),
            beds: Vec::new(),
            next: 1,
            fraction: 0.,
            elapsed: 0,
            seeds: 8,
            food: 0,
            jars: 0,
            meals: 0,
            cloth: 0,
            leather: 0,
            wraps: 0,
            guard: false,
            flask: 4,
            large: false,
            crops: Vec::new(),
            fences: Vec::new(),
        }
    }
}
impl Garden {
    pub(super) fn check_plan(&self, beds: &[Plot], eye: Vec3) -> Result<(), &'static str> {
        if self.beds.len()+beds.len()>160 || self.next.checked_add(beds.len() as u64).is_none_or(|n| n>=u64::MAX-1) {
            return Err("Garden limit reached");
        }
        for (i,&b) in beds.iter().enumerate() {
            if b.p.y < 0.2 || b.blocks(eye, 1.62) || self.beds.iter().chain(&beds[..i]).any(|&q| b.overlaps(q)) {
                return Err("Choose an open, dry spot for the garden");
            }
        }
        Ok(())
    }
    pub(super) fn append_plan(&mut self, beds: Vec<Plot>) {
        if beds.is_empty() { return; }
        for mut b in beds {
            b.id = self.next;
            self.next += 1;
            if needs_tilling(b.k) {
                self.soil.prepare_existing(b.p);
            }
            husbandry::disturb(b.p, if b.barrier() { 0.43 } else { size(b.k).x + 0.38 });
            self.beds.push(b);
        }
        self.sync();
    }
    pub fn save(&self) -> Value {
        let beds = self
            .beds
            .iter()
            .map(|v| {
                json!([
                    v.id,
                    v.k,
                    v.p.to_array(),
                    v.rot,
                    v.open,
                    v.growth,
                    v.health,
                    v.wet,
                    v.feed,
                    v.salt,
                    v.shade,
                    v.day,
                    v.picked
                ])
            })
            .collect::<Vec<_>>();
        json!({"v":2,"soil":self.soil.save(),"beds":beds,"next":self.next,"elapsed":self.elapsed,"micros":(self.fraction*1_000_000.).round().min(999999.) as u32,
        "kit":[self.seeds,self.food,self.jars,self.meals,self.cloth,self.leather,self.wraps,self.flask],"guard":self.guard,"large":self.large})
    }
    pub fn load(v: &Value) -> Self {
        let mut g = Self::default();
        g.soil = soil::Soil::load(&v["soil"]);
        if let Ok([seeds, food, jars, meals, cloth, leather, wraps, flask]) =
            serde_json::from_value::<[u32; 8]>(v["kit"].clone())
        {
            g.seeds = seeds;
            g.food = food;
            g.jars = jars;
            g.meals = meals;
            g.cloth = cloth;
            g.leather = leather;
            g.wraps = wraps;
            g.flask = flask;
        }
        g.guard = v["guard"] == true;
        g.large = v["large"] == true;
        g.elapsed = v["elapsed"].as_u64().unwrap_or(0);
        g.fraction = v["micros"].as_u64().unwrap_or(0).min(999999) as f64 / 1_000_000.;
        g.next = v["next"].as_u64().unwrap_or(1).clamp(1, u64::MAX - 1);
        for a in v["beds"].as_array().into_iter().flatten().take(160) {
            let id = a[0].as_u64().unwrap_or(0);
            let k = a[1].as_u64().unwrap_or(0) as usize;
            let Ok(pos) = serde_json::from_value::<[f32; 3]>(a[2].clone()) else {
                continue;
            };
            let p = Vec3::from_array(pos);
            if !(151..=204).contains(&k)
                || id == 0
                || id >= u64::MAX - 1
                || !p.is_finite()
                || p.abs().max_element() > 4096.
                || g.beds.iter().any(|b| b.id == id)
            {
                continue;
            }
            let mut b = Plot::new(
                id,
                k,
                p,
                a[3].as_u64().unwrap_or(0) as u8,
                a[11].as_u64().unwrap_or(0) as u32,
            );
            b.open = matches!(k, 170 | 177) && a[4] == true;
            let unit = |i: usize| a[i].as_f64().unwrap_or(0.).clamp(0., 1.) as f32;
            b.growth = unit(5);
            b.health = unit(6);
            b.wet = unit(7);
            b.feed = unit(8);
            b.salt = unit(9);
            b.shade = unit(10);
            b.picked = a[12].as_u64().unwrap_or(0) as u32;
            if v["soil"].is_null() && needs_tilling(b.k) {
                g.soil.prepare_existing(b.p);
            }
            g.next = g.next.max(id + 1);
            g.beds.push(b)
        }
        g.sync();
        g
    }
    fn targets(&mut self) {
        self.crops.clear();
        for b in self.beds.iter().filter(|b| b.crop() && b.growth >= 0.56) {
            if !self
                .beds
                .iter()
                .any(|q| q.k == 178 && flat(q.p - b.p) < 0.78)
            {
                self.crops.push((b.id, b.p))
            }
        }
    }
    pub fn sync(&mut self) {
        self.cache
            .retain(|id, _| self.beds.iter().any(|b| b.id == *id));
        self.targets();
        self.fences.clear();
        for b in &self.beds {
            if b.barrier() && !b.open && matches!(b.k, 175..=177) {
                let span = b.right() * 0.85;
                self.fences.push((b.p - span, b.p + span));
            }
        }
        FOOTPRINTS.write().unwrap().clone_from(&self.beds);
    }
    pub fn raid(&mut self, id: u64) {
        if let Some(b) = self.beds.iter_mut().find(|b| b.id == id && b.crop()) {
            b.growth = 0.19;
            b.health = 0.48;
        }
        self.targets()
    }
    pub fn draw(&mut self, m: &mut Mesh, c: Camera) {
        self.soil.draw(m, c);
        for b in &self.beds {
            let d = b.p - c.eye;
            if d.length_squared() > 65. * 65. || d.dot(c.dir()) < -4. {
                continue;
            }
            // Keep authored vertex motion. Only rebuild models after a visible state
            // change, rather than doing the entire garden's tessellation each frame.
            let key = [
                (b.growth * 100.) as u16,
                (b.health * 48.) as u16,
                (b.wet * 50.) as u16,
                b.open as u16,
            ];
            let (_, mesh) = self
                .cache
                .entry(b.id)
                .and_modify(|(prior, mesh)| {
                    if *prior != key {
                        if Arc::get_mut(mesh).is_none() {
                            *mesh = Arc::new(Mesh::default())
                        }
                        let g = Arc::get_mut(mesh).unwrap();
                        g.idx.clear();
                        g.vtx.clear();
                        b.render(g);
                        *prior = key;
                    }
                })
                .or_insert_with(|| {
                    let mut geom = Mesh::default();
                    b.render(&mut geom);
                    (key, Arc::new(geom))
                });
            let base = m.vtx.len() as u32;
            m.vtx.extend_from_slice(&mesh.vtx);
            m.idx.extend(mesh.idx.iter().map(|i| base + *i));
        }
    }
}
