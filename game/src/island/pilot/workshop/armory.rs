//! Player equipment and the resources paid for it travel with the world save.
use super::*;
use crate::island::upland;
use glam::{vec3, Mat3};
use std::collections::BTreeMap;
pub(in crate::island) const MATERIAL: [&str; 7] = [
    "Unmade",
    "Stone",
    "Bronze",
    "Iron",
    "Steel",
    "Pearlsteel",
    "Stormglass",
];
pub(in crate::island) const ITEM: [&str; 11] = [
    "Machete",
    "Spear",
    "War axe",
    "Maul",
    "Recurve bow",
    "Rune staff",
    "Round shield",
    "Pick",
    "Wood axe",
    "Hoe",
    "Shovel",
];
const RES: [&str; 8] = [
    "Pine resin",
    "Bog myrtle",
    "Coal",
    "Sunbloom",
    "Coral",
    "Sea snail",
    "Swim bladder",
    "Mana tea",
];
const SPELL: [&str; 3] = ["Cinder", "Frost lance", "Chain spark"];
const TOOL: [usize; 11] = [36, 36, 36, 36, 36, 36, 36, 34, 0, 35, 1];
#[derive(Clone, Copy)]
struct Missile {
    p: Vec3,
    vel: Vec3,
    life: f32,
    kind: u8,
    power: u32,
}
#[derive(Default)]
pub(in crate::island) struct Arms {
    pub levels: [u8; 11],
    pub active: usize,
    pub shield: bool,
    pub page: usize,
    pub goods: [u32; 8],
    pub mana: f32,
    pub fed: f32,
    pub spell: usize,
    pub runes: u32,
    pub arrows: u32,
    pub venom: u32,
    pub poison: bool,
    pub heart: bool,
    used: BTreeMap<[i32; 3], f32>,
    shots: Vec<Missile>,
}
fn key(p: Vec3) -> [i32; 3] {
    (p * 8.).round().as_ivec3().to_array()
}
impl Arms {
    pub fn new() -> Self {
        Self {
            levels: [1, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1],
            ..Default::default()
        }
    }
    pub fn save(&self) -> Value {
        json!({"levels":self.levels,"held":self.active,"shield":self.shield,"goods":self.goods,"mana":self.mana,"buff":self.fed,"spell":self.spell,"runes":self.runes,"ammo":self.arrows,"venom":self.venom,"coated":self.poison,"heart":self.heart,"used":self.used.iter().collect::<Vec<_>>()})
    }
    pub fn load(v: &Value) -> Self {
        let mut a = Self::new();
        let n = |k: &str| v[k].as_u64().unwrap_or(0).min(1_000_000) as u32;
        if let Ok(r) = serde_json::from_value::<[u8; 11]>(v["levels"].clone()) {
            for (i, t) in r.into_iter().enumerate() {
                a.levels[i] = t.clamp(a.levels[i], 6);
            }
        }
        let i = n("held").min(5) as usize;
        if a.levels[i] > 0 {
            a.active = i
        }
        a.shield = v["shield"] == true && a.levels[6] > 0;
        a.heart = v["heart"] == true;
        a.goods = serde_json::from_value(v["goods"].clone()).unwrap_or_default();
        a.mana = (v["mana"].as_f64().unwrap_or(0.) as f32).clamp(0., 100.);
        a.fed = (v["buff"].as_f64().unwrap_or(0.) as f32).clamp(0., 600.);
        a.spell = (n("spell") % 3) as usize;
        a.runes = n("runes") & 7;
        a.arrows = n("ammo");
        a.venom = n("venom");
        a.poison = v["coated"] == true;
        for t in v["used"].as_array().into_iter().flatten().take(4096) {
            if let Ok((p, time)) = serde_json::from_value::<([i32; 3], f32)>(t.clone()) {
                if time > 0.0 {
                    a.used.insert(p, time.min(600.));
                }
            }
        }
        a
    }
    pub fn equipment(&self, k: usize) -> [u8; 4] {
        if k == homestead::HAMMER { return [0, 1, 0, 0]; }
        let i = match k {
            36 => self.active,
            34 => 7,
            0 => 8,
            35 | 37 | 38 => 9,
            1..=3 => 10,
            _ => 0,
        };
        [
            i as u8,
            self.levels[i],
            if self.shield && k == 36 && i < 4 {
                self.levels[6]
            } else {
                0
            },
            self.spell as u8,
        ]
    }
    pub fn label(&self) -> String {
        if self.active == 0 && garrison::sites::relic_active() {
            return "Tideglass edge".into();
        }
        let i = self.active;
        let rank = self.levels[i] as usize;
        let name = if i == 5 { SPELL[self.spell] } else { ITEM[i] };
        format!("{} {}", MATERIAL[rank], name)
    }
    pub fn reduction(&self) -> u32 {
        if self.shield && self.active < 4 {
            1 + self.levels[6] as u32
        } else {
            0
        }
    }
    pub fn option(&self, row: usize) -> String {
        match self.page {
            0 if row < 7 => format!("{}   {}", ITEM[row], MATERIAL[self.levels[row] as usize]),
            0 => ["Improve gear", "Tools", "Arrows and runes"][row - 7].into(),
            1 if row < 4 => format!(
                "{}   {}",
                ITEM[row + 7],
                MATERIAL[self.levels[row + 7] as usize]
            ),
            1 => [
                "Improve pick",
                "Improve wood axe",
                "Improve hoe",
                "Improve shovel",
                "Find dragon’s roost",
                "Weapons",
            ][row - 4]
                .into(),
            2 => [
                "Bind Cinder",
                "Bind Frost lance",
                "Bind Chain spark",
                "Brew mana tea",
                "Drink mana tea",
                "Fletch 12 arrows",
                "Coat 6 arrows",
                "Change arrow type",
                "Find dragon’s roost",
                "Weapons",
            ][row]
                .into(),
            _ if row < 7 => format!("{}   {}", ITEM[row], MATERIAL[self.levels[row] as usize]),
            _ => ["Weapons", "Tools", "Arrows and runes"][row - 7].into(),
        }
    }
    pub fn help(&self, row: usize) -> String {
        let i = match self.page {
            0 if row < 7 && self.levels[row] > 0 => {
                return if row == 6 {
                    "Toggle shield. Blocks part of frontal damage."
                } else {
                    "Equip this weapon in the machete slot."
                }
                .into()
            }
            0 | 3 if row < 7 => row,
            1 if row < 4 => return "Equip the tool. Use Improve below to upgrade.".into(),
            1 if row < 8 => row + 3,
            2 => {
                return match row {
                    0..=2 if self.runes & (1 << row) != 0 => "Equip this spell on your rune staff.",
                    0 => "Bench    1 pine resin + 1 coral",
                    1 => "Bench    1 bog myrtle + 2 shells",
                    2 => "Forge    Storm heart + 2 coral + 1 silver",
                    3 => "Fire    1 sunbloom + 1 kelp makes 3 teas",
                    4 => "One tea gives 100 mana and 5 min of regen.",
                    5 => "Bench    1 log + 1 stone",
                    6 => "6 arrows + 1 sea snail + 1 swim bladder",
                    7 => "Switch between plain and poison arrows.",
                    8 => "Visit a roost. Kill the dragon and loot its chest.",
                    _ => "Return to your weapons.",
                }
                .into()
            }
            _ => return "Select to open.".into(),
        };
        match self.levels[i] {
            0 => "Bench    2 stone + 1 log",
            1 if i == 7 || i == 8 => "Use Workshop for the first metal tools.",
            1 => "Bench II    2 copper + 1 pine resin",
            2 if i == 7 || i == 8 => "Use Workshop to fit the iron head.",
            2 => "Bench III    2 iron + 1 hardwood",
            3 => "Forge    2 iron + 2 charcoal + 1 coal",
            4 => "Forge    2 coral + 2 shells + 1 silver",
            5 => "Forge    Storm heart + 2 silver + 1 coral",
            _ => "Fully upgraded.",
        }
        .into()
    }
}
impl Workshop {
    pub(in crate::island) fn armory(&mut self, row: usize, c: Camera) -> (String, bool) {
        let [fire, bench, forge] = self.bag.stations(c.eye);
        let a = &mut self.arms;
        let page = a.page;
        let fail = |s: &str| (s.to_owned(), false);
        if (page == 0 || page == 3) && row >= 7 {
            a.page = match row {
                7 if page == 0 => 3,
                7 => 0,
                8 => 1,
                _ => 2,
            };
            return fail("");
        }
        if row == 9 {
            a.page = 0;
            return fail("");
        }
        if page == 2 {
            let note = match row {
                0..=2 => {
                    if a.levels[5] == 0 {
                        return fail("Make the rune staff under Weapons.");
                    }
                    if a.runes & (1 << row) == 0 {
                        match row {
                            0 if bench && a.goods[0] > 0 && a.goods[4] > 0 => {
                                a.goods[0] -= 1;
                                a.goods[4] -= 1;
                            }
                            1 if bench && a.goods[1] > 0 && self.tides[1] >= 2 => {
                                a.goods[1] -= 1;
                                self.tides[1] -= 2;
                            }
                            2 if forge
                                && a.heart
                                && a.goods[4] >= 2
                                && self.progress.ore[2] > 0 =>
                            {
                                a.goods[4] -= 2;
                                self.progress.ore[2] -= 1;
                            }
                            _ => return fail("Check the station and ingredients."),
                        }
                        a.runes |= 1 << row;
                    }
                    a.spell = row;
                    a.active = 5;
                    self.open = true;
                    self.choose(36, c);
                    return (format!("{} bound", SPELL[row]), true);
                }
                3 if fire && a.goods[3] > 0 && self.tides[0] > 0 => {
                    a.goods[3] -= 1;
                    self.tides[0] -= 1;
                    a.goods[7] += 3;
                    "Brewed three teas"
                }
                4 if a.goods[7] > 0 => {
                    a.goods[7] -= 1;
                    a.fed = 300.;
                    a.mana = 100.;
                    "Mana restored"
                }
                5 if bench && self.timber > 0 && self.bag.stone > 0 => {
                    self.timber -= 1;
                    self.bag.stone -= 1;
                    a.arrows += 12;
                    "Made 12 arrows"
                }
                6 if a.arrows >= 6 && a.goods[5] > 0 && a.goods[6] > 0 => {
                    a.arrows -= 6;
                    a.goods[5] -= 1;
                    a.goods[6] -= 1;
                    a.venom += 6;
                    a.poison = true;
                    "Poison arrows equipped"
                }
                7 => {
                    a.poison = !a.poison;
                    if a.poison {
                        "Using poison arrows"
                    } else {
                        "Using plain arrows"
                    }
                }
                _ => return fail("Check the ingredients or stand closer to the station."),
            };
            return fail(note);
        }
        let i = if page == 1 { row % 4 + 7 } else { row };
        if i >= 11 {
            return fail("Choose a tool");
        }
        if page == 1 && row < 4 || page == 0 && a.levels[i] > 0 {
            if i == 6 {
                a.shield = !a.shield;
                return fail(if a.shield {
                    "Shield equipped for melee"
                } else {
                    "Shield stowed"
                });
            }
            if i < 6 {
                a.active = i
            }
            self.open = true;
            self.choose(TOOL[i], c);
            return (format!("Equipped {}", ITEM[i]), true);
        }
        let lvl = a.levels[i];
        match lvl {
            0 if bench && self.bag.stone >= 2 && self.timber > 0 => {
                self.bag.stone -= 2;
                self.timber -= 1;
            }
            1 | 2 if matches!(i, 7 | 8) => return fail("Upgrade pick and axe in Workshop."),
            1 if bench
                && self.progress.level >= 1
                && self.progress.copper >= 2
                && a.goods[0] > 0 =>
            {
                self.progress.copper -= 2;
                a.goods[0] -= 1;
            }
            2 if bench
                && self.progress.level >= 2
                && self.bag.ingots >= 2
                && self.progress.wood > 0 =>
            {
                self.bag.ingots -= 2;
                self.progress.wood -= 1;
            }
            3 if forge && self.bag.ingots >= 2 && self.bag.coal >= 2 && a.goods[2] > 0 => {
                self.bag.ingots -= 2;
                self.bag.coal -= 2;
                a.goods[2] -= 1;
            }
            4 if forge && a.goods[4] >= 2 && self.tides[1] >= 2 && self.progress.ore[2] > 0 => {
                a.goods[4] -= 2;
                self.tides[1] -= 2;
                self.progress.ore[2] -= 1;
            }
            5 if forge && a.heart && self.progress.ore[2] >= 2 && a.goods[4] > 0 => {
                self.progress.ore[2] -= 2;
                a.goods[4] -= 1;
            }
            6 => return fail("Already at the final tier"),
            _ => return fail("Check the station, tier and ingredients."),
        }
        a.levels[i] += 1;
        (
            format!("Made {} {}", MATERIAL[a.levels[i] as usize], ITEM[i]),
            false,
        )
    }
}

pub(super) fn reef_items(c: Camera, mut f: impl FnMut(usize, Vec3)) {
    if c.eye.y > 3. || c.eye.y < -30. {
        return;
    }
    let ox = (c.eye.x / 4.8).floor() as i32;
    let oz = (c.eye.z / 4.8).floor() as i32;
    for i in ox - 3..=ox + 3 {
        for j in oz - 3..=oz + 3 {
            let z = world::key(world::active().seed, 0x4d4352, i, j, 0);
            if z % 5 == 0 {
                continue;
            }
            let x = (i as f32 + ((z >> 8) & 255) as f32 / 255.) * 4.8;
            let d = (j as f32 + ((z >> 18) & 255) as f32 / 255.) * 4.8;
            let h = terrain::rock_top(x, d);
            if !(-26.0..-0.34).contains(&h) {
                continue;
            }
            let p = vec3(x, h, d);
            if p.distance_squared(c.eye) < 15. * 15. {
                f(if z & 1 == 0 { 4 } else { 5 }, p)
            }
        }
    }
}
impl Arms {
    pub fn gather_at(&self, c: Camera) -> Option<(usize, Vec3)> {
        if c.motion.foot {
            return upland::gather(c).filter(|(_, p)| !self.used.contains_key(&key(*p)));
        }
        let mut n = 2.85;
        let mut chosen = None;
        reef_items(c, |i, p| {
            let ray = p + Vec3::Y * 0.15 - c.eye;
            if ray.length() < n
                && ray.normalize_or_zero().dot(c.dir()) > 0.45
                && !self.used.contains_key(&key(p))
                && foragers::visible(c.eye, p + Vec3::Y * 0.2)
            {
                chosen = Some((i, p));
                n = ray.length();
            }
        });
        chosen
    }
    pub fn gather_hint(&self, c: Camera) -> Option<String> {
        self.gather_at(c)
            .map(|(i, _)| format!("Gather {}    /    X or E", RES[i]))
    }
    pub fn gather(&mut self, c: Camera) -> Option<String> {
        let (i, p) = self.gather_at(c)?;
        self.used.insert(key(p), 300.);
        self.goods[i] += 1;
        Some(format!("{}  +1", RES[i]))
    }
    pub fn fire(&mut self, c: Camera, id: Option<u64>) -> Result<String, String> {
        self.fire_buffed(c,id,0,0.)
    }
    pub fn fire_buffed(&mut self,c:Camera,id:Option<u64>,bonus:u32,discount:f32)->Result<String,String>{
        let (kind, power) = if self.active == 4 {
            if self.poison && self.venom > 0 {
                self.venom -= 1;
                (1, 5)
            } else if self.arrows > 0 {
                self.arrows -= 1;
                (0, 2)
            } else if self.venom > 0 {
                self.venom -= 1;
                (1, 5)
            } else {
                return Err("No arrows. Fletch some at a workbench.".into());
            }
        } else {
            if self.runes & (1 << self.spell) == 0 {
                return Err("Bind a spell in Armory, Arrows and runes.".into());
            }
            let cost = ([14., 21., 33.][self.spell]-discount).max(1.);
            if self.mana < cost {
                return Err("Drink mana tea in Armory.".into());
            }
            self.mana -= cost;
            (self.spell as u8 + 2, [5, 6, 10][self.spell])
        };
        let p = c.eye - Vec3::Y * 0.16;
        let dir = id
            .and_then(|k| garrison::tracked(k, c))
            .map_or(c.dir(), |t| (t.0 - p).normalize_or_zero());
        self.shots.push(Missile {
            p,
            vel: dir * if kind < 2 { 28. } else { 20. },
            life: 1.41,
            kind,
            power: power + self.levels[self.active] as u32 + bonus,
        });
        Ok(if kind < 2 {
            format!("{} arrows   /   {} poison", self.arrows, self.venom)
        } else {
            format!("{}    {:.0} mana", SPELL[self.spell], self.mana)
        })
    }
    pub fn tick(&mut self, dt: f32, c: Camera) -> Option<String> {
        self.used.retain(|_, left| {
            *left -= dt;
            *left > 0.
        });
        self.fed = (self.fed - dt).max(0.);
        if self.fed > 0. {
            self.mana = (self.mana + 8. * dt).min(100.)
        } else {
            self.mana = 0.
        }

        let mut note = None;
        self.shots.retain_mut(|b| {
            b.life -= dt;
            if b.life < 0. || b.p.distance(c.eye) > 45. {
                return false;
            }
            let steps = (dt * 95.).ceil().clamp(1., 24.) as i32;
            let t = dt / steps as f32;
            for _ in 0..steps {
                if b.kind < 2 {
                    b.vel.y -= 1.45 * t;
                }
                let prev = b.p;
                b.p += b.vel * t;
                if garrison::sites::interior_wall(b.p)
                    || !terrain::safe(b.p)
                    || !construction::swimmable(b.p)
                    || !foragers::visible(prev, b.p)
                {
                    return false;
                }
                if let Some(hit) = garrison::missile(c, b.p, b.kind, b.power) {
                    note = Some(hit);
                    return false;
                }
            }
            true
        });
        note
    }
    pub fn draw(&self, m: &mut Mesh, c: Camera) {
        upland::draw_gatherables(m, c, |p| self.used.contains_key(&key(p)));
        let y = Vec3::Y;
        reef_items(c, |i, p| {
            if self.used.contains_key(&key(p)) {
                return;
            }
            let rot = Mat3::from_rotation_y(p.x * 1.2);
            let color = if i == 4 {
                vec3(1.8, 0.33, 0.62)
            } else {
                vec3(0.28, 1.39, 1.06)
            };
            let mut bead = |v: Vec3, s: Vec3, col: Vec3, hot: bool| {
                garrison::mineral(m, p + rot * v, rot, s, col, if hot { 110. } else { 20.25 })
            };
            if i == 4 {
                for j in 0..8 {
                    let a = j as f32 * 2.4;
                    let h = 0.18 + 0.14 * a.cos().abs();
                    let v = vec3(a.cos(), 0., a.sin()) * (0.04 + j as f32 * 0.019);
                    bead(
                        v + y * h * 0.49,
                        vec3(0.048, h * 0.65, 0.048),
                        color * 0.42,
                        false,
                    );
                    bead(v + y * h * 1.11, Vec3::splat(0.047), color, true);
                }
            } else {
                bead(
                    y * 0.04,
                    vec3(0.1, 0.052, 0.23),
                    vec3(0.21, 0.14, 0.08),
                    false,
                );
                for k in 0..14 {
                    let a = k as f32 * 0.61;
                    let r = 0.082 - 0.004 * k as f32;
                    bead(
                        y * 0.148 + vec3(k as f32 * 0.006, a.cos() * r, a.sin() * r),
                        Vec3::splat(0.08 - k as f32 * 0.0035),
                        color * if k % 2 == 0 { 0.43 } else { 0.22 },
                        false,
                    );
                }
            }
            bead(
                y * (0.52 + 0.04 * (c.t * 3. + p.x).sin()),
                Vec3::splat(0.024),
                color,
                true,
            )
        });
        for b in &self.shots {
            let tint = [
                vec3(1.3, 0.9, 0.32),
                vec3(0.39, 2., 0.27),
                vec3(3., 0.55, 0.08),
                vec3(0.26, 1.6, 3.),
                vec3(2., 0.52, 3.2),
            ][b.kind as usize];
            let dir = b.vel.normalize_or_zero();
            let axis = dir.any_orthonormal_vector();
            let side = dir.cross(axis);
            if b.kind < 2 {
                garrison::mineral(
                    m,
                    b.p - dir * 0.32,
                    Mat3::from_cols(axis, side, dir),
                    vec3(0.018, 0.018, 0.4),
                    vec3(0.65, 0.39, 0.12),
                    20.25,
                );
            }
            for j in 0..if b.kind < 2 { 3 } else { 14 } {
                let t = j as f32 / 14.;
                let a = 8. * t + 12. * c.t;
                let p = b.p - dir * t * 1.68 + (axis * a.sin() + side * a.cos()) * 0.16 * t;
                garrison::mineral(
                    m,
                    p,
                    Mat3::IDENTITY,
                    Vec3::splat((1. - t) * if b.kind < 2 { 0.036 } else { 0.125 }),
                    tint,
                    110.,
                );
            }
        }
    }
}
