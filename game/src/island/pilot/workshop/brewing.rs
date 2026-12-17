//! One working cask per player. Its contents, the portable upgrades and
//! the currently worn inscription travel with the rest of the workshop.
use super::*;

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, PartialEq)]
enum Ingredient {
    Honey,
    Grain,
    Water,
    Bone,
    Kelp,
    Shell,
    Myrtle,
    Sunbloom,
    Coral,
    Copper,
    Silver,
    Prism,
    Bottle(usize),
}
use Ingredient::*;

type Cost = &'static [(Ingredient, u32)];

struct Recipe {
    name: &'static str,
    tier: u8,
    seconds: u32,
    yield_count: u32,
    cost: Cost,
    effect: &'static str,
}

// IDs double as indices in the cupboard and the saved cask. Append only.
const MEAD: usize = 0;
const BEER: usize = 1;
const MEND: usize = 2;
const MANA: usize = 3;
const LUNG: usize = 4;
const WARD: usize = 5;
const RECIPES: [Recipe; 6] = [
    Recipe {
        name: "Honey mead",
        tier: 1,
        seconds: 18,
        yield_count: 3,
        cost: &[(Honey, 2), (Water, 1)],
        effect: "Restore 20 health. Also a potion base.",
    },
    Recipe {
        name: "Malt beer",
        tier: 1,
        seconds: 24,
        yield_count: 3,
        cost: &[(Grain, 3), (Water, 1)],
        effect: "Refill stamina and recover faster for 90s.",
    },
    Recipe {
        name: "Myrtle tonic",
        tier: 2,
        seconds: 14,
        yield_count: 2,
        cost: &[(Bottle(MEAD), 1), (Myrtle, 1)],
        effect: "Restore 60 health.",
    },
    Recipe {
        name: "Moonwell",
        tier: 2,
        seconds: 18,
        yield_count: 2,
        cost: &[(Bottle(MEAD), 1), (Sunbloom, 1), (Coral, 1)],
        effect: "Fill mana and regenerate it for 8 minutes.",
    },
    Recipe {
        name: "Pearl lung",
        tier: 2,
        seconds: 20,
        yield_count: 2,
        cost: &[(Bottle(BEER), 1), (Shell, 1), (Kelp, 1)],
        effect: "Use half as much air underwater for 120s.",
    },
    Recipe {
        name: "Stormskin",
        tier: 3,
        seconds: 30,
        yield_count: 3,
        cost: &[(Bottle(BEER), 1), (Prism, 1), (Coral, 1)],
        effect: "Take 3 less damage per hit for 150s.",
    },
];

struct Inscription {
    name: &'static str,
    tier: u8,
    cost: Cost,
    effect: &'static str,
}

const EDGE: usize = 0;
const MAIL: usize = 1;
const LIGHT: usize = 2;
const WIND: usize = 3;
const CROWN: usize = 4;
const SIGILS: [Inscription; 5] = [
    Inscription {
        name: "Bone edge",
        tier: 1,
        cost: &[(Bone, 2), (Bottle(MEAD), 1)],
        effect: "+2 melee damage",
    },
    Inscription {
        name: "Reef mail",
        tier: 1,
        cost: &[(Kelp, 2), (Bottle(BEER), 1)],
        effect: "2 less damage per hit",
    },
    Inscription {
        name: "Moon script",
        tier: 2,
        cost: &[(Bottle(MANA), 1), (Coral, 2)],
        effect: "+12 mana/s while fed",
    },
    Inscription {
        name: "Trade wind",
        tier: 2,
        cost: &[(Bottle(LUNG), 1), (Copper, 1)],
        effect: "+9 stamina/s recovery",
    },
    Inscription {
        name: "Storm crown",
        tier: 3,
        cost: &[(Bottle(WARD), 1), (Silver, 1)],
        effect: "+3 melee, 2 less damage",
    },
];
const TIER: [&str; 3] = ["I", "II", "III"];

impl Ingredient {
    fn name(self) -> &'static str {
        match self {
            Honey => "honey",
            Grain => "grain",
            Water => "water",
            Bone => "fish bone",
            Kelp => "kelp",
            Shell => "shell",
            Myrtle => "bog myrtle",
            Sunbloom => "sunbloom",
            Coral => "coral",
            Copper => "copper",
            Silver => "star silver",
            Prism => "tide prism",
            Bottle(MEAD) => "mead",
            Bottle(BEER) => "beer",
            Bottle(i) => RECIPES[i].name,
        }
    }
    fn stock(self, w: &mut Workshop) -> &mut u32 {
        match self {
            Honey => &mut w.brew.honey,
            Grain => &mut w.brew.grain,
            Water => &mut w.garden.flask,
            Bone => &mut w.bones,
            Kelp => &mut w.tides[0],
            Shell => &mut w.tides[1],
            Myrtle => &mut w.arms.goods[1],
            Sunbloom => &mut w.arms.goods[3],
            Coral => &mut w.arms.goods[4],
            Copper => &mut w.progress.copper,
            Silver => &mut w.progress.ore[2],
            Prism => &mut w.skills.prisms,
            Bottle(i) => &mut w.brew.bottles[i],
        }
    }
}

fn price(cost: Cost) -> String {
    cost.iter()
        .map(|(k, n)| format!("{n} {}", k.name()))
        .collect::<Vec<_>>()
        .join(" + ")
}

#[derive(Clone, Copy)]
struct Batch {
    recipe: usize,
    left: f32,
}

#[derive(Default)]
pub(in crate::island) struct Brewing {
    pub page: usize,
    grain: u32,
    honey: u32,
    hive_rest: f32,
    bottles: [u32; 6],
    cask: Option<Batch>,
    // Number of upgrades fitted, so an old save has both basic stations.
    upgrades: [u8; 2],
    learned: [bool; 5],
    worn: Option<usize>,
    malt: f32,
    pearl: f32,
    storm: f32,
}

impl Brewing {
    pub fn save(&self) -> Value {
        json!({
            "grain":self.grain, "honey":self.honey, "hive_rest":self.hive_rest,
            "stock":self.bottles, "cask":self.cask.map(|b| (b.recipe,b.left)),
            "upgrades":self.upgrades, "learned":self.learned, "worn":self.worn,
            "malt":self.malt, "pearl":self.pearl, "storm":self.storm
        })
    }
    pub fn load(v: &Value) -> Self {
        let time =
            |k: &str, limit: f32| (v[k].as_f64().unwrap_or_default() as f32).clamp(0., limit);
        let learned: [bool; 5] = serde_json::from_value(v["learned"].clone()).unwrap_or_default();
        let worn = v["worn"]
            .as_u64()
            .and_then(|i| usize::try_from(i).ok())
            .filter(|&i| learned.get(i) == Some(&true));
        let upgrades = std::array::from_fn(|i| v["upgrades"][i].as_u64().unwrap_or(0).min(2) as u8);
        let cask = serde_json::from_value::<(usize, f32)>(v["cask"].clone())
            .ok()
            .and_then(|(recipe, left)| {
                let r = RECIPES.get(recipe)?;
                (r.tier <= upgrades[0] + 1 && left.is_finite()).then_some(Batch {
                    recipe,
                    left: left.clamp(0., r.seconds as f32),
                })
            });
        Self {
            grain: serde_json::from_value(v["grain"].clone()).unwrap_or_default(),
            honey: serde_json::from_value(v["honey"].clone()).unwrap_or_default(),
            hive_rest: time("hive_rest", 75.),
            bottles: serde_json::from_value(v["stock"].clone()).unwrap_or_default(),
            cask,
            upgrades,
            learned,
            worn,
            malt: time("malt", 90.),
            pearl: time("pearl", 120.),
            storm: time("storm", 150.),
            ..Default::default()
        }
    }
    pub fn attack(&self, active: usize) -> u32 {
        if active >= 4 {
            return 0;
        }
        match self.worn {
            Some(EDGE) => 2,
            Some(CROWN) => 3,
            _ => 0,
        }
    }
    pub fn guard(&self) -> u32 {
        u32::from(matches!(self.worn, Some(MAIL | CROWN))) * 2 + u32::from(self.storm > 0.) * 3
    }
    pub fn breath(&self) -> bool {
        self.pearl > 0.
    }
    pub fn title(&self) -> &'static str {
        match self.page {
            1 => "Drinks and upgrades",
            2 => [
                "Enchanting table I",
                "Enchanting table II",
                "Enchanting table III",
            ][self.upgrades[1] as usize],
            _ => ["Brew house I", "Brew house II", "Brew house III"][self.upgrades[0] as usize],
        }
    }
    pub fn summary(&self) -> String {
        format!(
            "Grain {}   Honey {}   Mead {}   Beer {}",
            self.grain, self.honey, self.bottles[MEAD], self.bottles[BEER]
        )
    }
    pub fn completion(&self) -> Option<f32> {
        self.cask
            .map(|b| 1. - b.left / RECIPES[b.recipe].seconds as f32)
    }
    pub fn batch_label(&self) -> String {
        match self.cask {
            None => "Cask empty. Start a batch at a brew house.".into(),
            Some(b) if b.left > 0. => format!(
                "{}   /   {}s to bottle",
                RECIPES[b.recipe].name,
                b.left.ceil() as u32
            ),
            Some(b) => format!("Ready. Bottle {} at a brew house.", RECIPES[b.recipe].name),
        }
    }
    pub fn effects(&self) -> String {
        let mut s = self.worn.map_or("Unmarked", |i| SIGILS[i].name).to_owned();
        for (name, secs) in [
            ("beer", self.malt),
            ("air", self.pearl),
            ("ward", self.storm),
        ] {
            if secs > 0. {
                s.push_str(&format!("  {name} {}s", secs.ceil() as u32))
            }
        }
        s
    }

    pub fn option(&self, row: usize) -> String {
        match (self.page, row) {
            (0, 0) => "Thresh grain".into(),
            (0, 1) if self.hive_rest > 0. => {
                format!("Bees resting   {}s", self.hive_rest.ceil() as u32)
            }
            (0, 1) => "Gather honey".into(),
            (0, 2..=7) => {
                let i = row - 2;
                let recipe = &RECIPES[i];
                if self.cask.is_some_and(|b| b.recipe == i && b.left <= 0.) {
                    format!("Bottle {}", recipe.name)
                } else {
                    format!("{}   {}", recipe.name, TIER[usize::from(recipe.tier - 1)])
                }
            }
            (1, 0..=5) => format!("{}   x{}", RECIPES[row].name, self.bottles[row]),
            (2, 0..=4) => {
                let prefix = if self.worn == Some(row) {
                    "Worn"
                } else if self.learned[row] {
                    "Wear"
                } else {
                    "Etch"
                };
                format!("{} {}", prefix, SIGILS[row].name)
            }
            (2, 5) => "Remove inscription".into(),
            (1 | 2, 6 | 7) => {
                let level = row - 5;
                let station = if self.page == 1 { "Still" } else { "Table" };
                let fitted = if self.upgrades[self.page - 1] as usize >= level {
                    " fitted"
                } else {
                    ""
                };
                format!("{station} {}{fitted}", TIER[level])
            }
            (0, 8) => "Drinks and upgrades".into(),
            (1 | 2, 8) => "Brew house".into(),
            (0 | 1, 9) => "Enchanting table".into(),
            (2, 9) => "Drinks and upgrades".into(),
            _ => String::new(),
        }
    }
    pub fn help(&self, row: usize) -> String {
        match (self.page, row) {
            (0, 0) => "Brew house. 1 grass seed or 2 planting seeds makes 3 grain.".into(),
            (0, 1) => "Stand by a bee shelter. Plant crops nearby for extra honey.".into(),
            (0, 2..=7) => {
                let recipe = &RECIPES[row - 2];
                if let Some(b) = self.cask {
                    if b.left <= 0. {
                        return format!(
                            "Pick Bottle {} at the brew house.",
                            RECIPES[b.recipe].name
                        );
                    }
                }
                format!(
                    "{} for {} bottles in {}s",
                    price(recipe.cost),
                    recipe.yield_count,
                    recipe.seconds
                )
            }
            (1, 0..=5) => RECIPES[row].effect.into(),
            (2, 0..=4) => {
                let sigil = &SIGILS[row];
                if self.learned[row] {
                    format!("{}  /  Switch for free at the table.", sigil.effect)
                } else {
                    format!("{}   /   {}", price(sigil.cost), sigil.effect)
                }
            }
            (2, 5) => "Keep the pattern. Only one inscription can be worn.".into(),
            (1 | 2, 6 | 7) => {
                let upgrade = &UPGRADES[self.page - 1][row - 6];
                if self.upgrades[self.page - 1] as usize >= row - 5 {
                    return upgrade.benefit.into();
                }
                let bench = match upgrade.bench {
                    1 => "Bench II   ",
                    2 => "Bench III   ",
                    _ => "",
                };
                format!("{bench}{}", price(upgrade.cost))
            }
            (0, 8) | (2, 9) => "Use a bottle or upgrade the brew house.".into(),
            (1 | 2, 8) => "Start a batch or collect your bottles.".into(),
            (0 | 1, 9) => "Bind a lasting effect or upgrade the table.".into(),
            _ => String::new(),
        }
    }
}

struct Upgrade {
    bench: u32,
    cost: Cost,
    benefit: &'static str,
}
const UPGRADES: [[Upgrade; 2]; 2] = [
    [
        Upgrade {
            bench: 0,
            cost: &[(Bone, 2), (Kelp, 1)],
            benefit: "The bone filter unlocks tonic, Moonwell and Pearl lung.",
        },
        Upgrade {
            bench: 1,
            cost: &[(Copper, 2), (Prism, 1)],
            benefit: "The prism coil unlocks Stormskin.",
        },
    ],
    [
        Upgrade {
            bench: 1,
            cost: &[(Copper, 1), (Bone, 2), (Coral, 1)],
            benefit: "The inlay unlocks Moon script and Trade wind.",
        },
        Upgrade {
            bench: 2,
            cost: &[(Silver, 1), (Prism, 1)],
            benefit: "The silver lens unlocks Storm crown.",
        },
    ],
];

impl Workshop {
    // Costs are validated in full before touching either pantry. Each
    // ingredient appears once per recipe, checked in the recipe tests.
    fn brew_pay(&mut self, cost: Cost) -> Result<(), String> {
        for &(item, n) in cost {
            let stock = *item.stock(self);
            if stock < n {
                return Err(match item {
                    Bone => "Hunt common fish for fish bones.".into(),
                    Prism => "Dive to 24 m or deeper for tide prisms.".into(),
                    Water => "Fill the flask from a rain barrel.".into(),
                    _ => format!("Need {n} {}. Carrying {stock}.", item.name()),
                });
            }
        }
        for &(item, n) in cost {
            *item.stock(self) -= n;
        }
        Ok(())
    }
    fn malt_grain(&mut self) -> Result<String, String> {
        if self.brew.grain > u32::MAX - 3 {
            return Err("Grain sack full.".into());
        }
        if self.bag.grass > 0 {
            self.bag.grass -= 1
        } else if self.garden.seeds >= 2 {
            self.garden.seeds -= 2
        } else {
            return Err("Cut grass for seed or save two planting seeds.".into());
        }
        self.brew.grain += 3;
        Ok("Threshed 3 grain. Brew beer with 1 water.".into())
    }
    fn harvest_honey(&mut self, eye: Vec3) -> Result<String, String> {
        if self.brew.hive_rest > 0. {
            return Err("Wait for the comb to refill.".into());
        }
        let hive = self
            .garden
            .beds
            .iter()
            .filter(|p| p.k == 183 && p.p.distance_squared(eye) < 4.5 * 4.5)
            .min_by(|a, b| {
                a.p.distance_squared(eye)
                    .total_cmp(&b.p.distance_squared(eye))
            })
            .ok_or("Build a bee shelter under Orchard and stand near it.")?;
        let nectar = self.garden.beds.iter().any(|bed| {
            (151..=162).contains(&bed.k) && bed.health > 0. && bed.p.distance_squared(hive.p) < 16.
        });
        let amount = if nectar { 4 } else { 2 };
        self.brew.honey = self
            .brew
            .honey
            .checked_add(amount)
            .ok_or("Honey pot full.")?;
        self.brew.hive_rest = 75.;
        Ok(format!("Collected {amount} honey. Next harvest in 75s."))
    }
    fn brew_batch(&mut self, recipe: usize) -> Result<String, String> {
        let r = &RECIPES[recipe];
        if let Some(b) = self.brew.cask {
            if b.recipe != recipe || b.left > 0. {
                return Err(self.brew.batch_label());
            }
            self.brew.bottles[recipe] = self.brew.bottles[recipe]
                .checked_add(r.yield_count)
                .ok_or("Bottle rack full.")?;
            self.brew.cask = None;
            return Ok(format!(
                "Bottled {} {}. Open Drinks to use.",
                r.yield_count, r.name
            ));
        }
        if r.tier > self.brew.upgrades[0] + 1 {
            return Err(format!(
                "Fit Still {} under Drinks and upgrades.",
                TIER[(r.tier - 1) as usize]
            ));
        }
        self.brew_pay(r.cost)?;
        self.brew.cask = Some(Batch {
            recipe,
            left: r.seconds as f32,
        });
        Ok(format!(
            "{} started. Come back in {}s to bottle.",
            r.name, r.seconds
        ))
    }
    fn drink(&mut self, i: usize) -> Result<String, String> {
        if self.brew.bottles[i] == 0 {
            return Err(format!("Brew {} first.", RECIPES[i].name));
        }
        let note = match i {
            MEAD | MEND => {
                if self.herd.hp >= 100 {
                    return Err("Health already full.".into());
                }
                let gain = (100 - self.herd.hp).min(if i == MEAD { 20 } else { 60 });
                self.herd.hp += gain;
                format!("{}   +{gain} health", RECIPES[i].name)
            }
            BEER => {
                if self.brew.malt > 0. {
                    return Err("Beer is still active.".into());
                }
                self.controls.stamina = 100.;
                self.brew.malt = 90.;
                "Stamina restored. Faster recovery for 90s.".into()
            }
            MANA => {
                if self.arms.mana >= 100. && self.arms.fed >= 479. {
                    return Err("Mana already full.".into());
                }
                self.arms.fed = self.arms.fed.max(480.);
                self.arms.mana = 100.;
                "Mana restored. Regeneration for 8 minutes.".into()
            }
            LUNG => {
                if self.brew.breath() {
                    return Err("Pearl lung is still active.".into());
                }
                self.brew.pearl = 120.;
                "Air lasts twice as long for 120s.".into()
            }
            WARD => {
                if self.brew.storm > 0. {
                    return Err("Stormskin is still active.".into());
                }
                self.brew.storm = 150.;
                "Stormskin absorbs 3 damage per hit for 150s.".into()
            }
            _ => unreachable!(),
        };
        self.brew.bottles[i] -= 1;
        Ok(note)
    }
    fn inscribe(&mut self, i: usize) -> Result<String, String> {
        let s = &SIGILS[i];
        if s.tier > self.brew.upgrades[1] + 1 {
            return Err(format!(
                "Upgrade the table to {} first.",
                TIER[(s.tier - 1) as usize]
            ));
        }
        if !self.brew.learned[i] {
            self.brew_pay(s.cost)?;
            self.brew.learned[i] = true;
        }
        self.brew.worn = Some(i);
        Ok(format!("Wearing {}. {}", s.name, s.effect))
    }
    fn fit_brew_upgrade(&mut self, station: usize, index: usize) -> Result<String, String> {
        let current = self.brew.upgrades[station] as usize;
        if index < current {
            return Err("Already fitted.".into());
        }
        if index > current {
            return Err("Fit the previous upgrade first.".into());
        }
        let upgrade = &UPGRADES[station][index];
        if self.progress.level < upgrade.bench {
            return Err(format!(
                "Upgrade the workbench to {} first.",
                TIER[upgrade.bench as usize]
            ));
        }
        self.brew_pay(upgrade.cost)?;
        self.brew.upgrades[station] += 1;
        Ok(upgrade.benefit.into())
    }
    pub(in crate::island) fn brew_action(&mut self, row: usize, c: Camera) -> String {
        let page = self.brew.page;
        if row >= 10 || page > 2 {
            return "Choose a recipe.".into();
        }
        if row >= 8 {
            self.brew.page = match (page, row) {
                (0, 8) | (2, 9) => 1,
                (_, 8) => 0,
                _ => 2,
            };
            return String::new();
        }
        if page == 0 && row == 1 {
            return self.harvest_honey(c.eye).unwrap_or_else(|e| e);
        }
        if page == 1 && row < 6 {
            return self.drink(row).unwrap_or_else(|e| e);
        }
        if page == 2 && row == 5 {
            self.brew.worn = None;
            return "Removed the inscription. Patterns retained.".into();
        }
        let table = page == 2;
        if !station_near(
            if table {
                furnish::ENCHANT
            } else {
                furnish::BREW
            },
            c.eye,
        ) {
            return if table {
                "Stand by an enchanting table."
            } else {
                "Stand by a brew house."
            }
            .into();
        }
        match (page, row) {
            (0, 0) => self.malt_grain(),
            (0, 2..=7) => self.brew_batch(row - 2),
            (1 | 2, 6 | 7) => self.fit_brew_upgrade(page - 1, row - 6),
            (2, 0..=4) => self.inscribe(row),
            _ => unreachable!(),
        }
        .unwrap_or_else(|e| e)
    }
    pub(in crate::island) fn brew_tick(&mut self, dt: f32) -> Option<String> {
        if !dt.is_finite() || dt <= 0. {
            return None;
        }
        let b = &mut self.brew;
        if self.controls.fatigue <= 0. && (b.worn == Some(WIND) || b.malt > 0.) {
            let rate = if b.worn == Some(WIND) { 9. } else { 0. };
            self.controls.stamina =
                (self.controls.stamina + rate * dt + 8. * dt.min(b.malt)).min(100.);
        }
        if self.arms.fed > 0. && b.worn == Some(LIGHT) {
            self.arms.mana = (self.arms.mana + 12. * dt).min(100.);
        }
        for t in [&mut b.hive_rest, &mut b.malt, &mut b.pearl, &mut b.storm] {
            *t = (*t - dt).max(0.);
        }
        let cask = b.cask.as_mut()?;
        if cask.left > 0. {
            cask.left = (cask.left - dt).max(0.);
            if cask.left <= 0. {
                return Some(b.batch_label());
            }
        }
        None
    }
}
