//! A recipe ID is stable across the inventory, station tabs and pinned HUD.
//! The first ten IDs are also used by older saves and the frontier playthrough.
use super::Workshop;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::island::pilot) enum Stock {
    Log,
    Stone,
    Grass,
    Hide,
    Fang,
    Bone,
    Hardwood,
    Copper,
    Iron,
    Silver,
    Malachite,
    Hematite,
    Coal,
}
use Stock::*;

impl Stock {
    pub fn label(self) -> &'static str {
        match self {
            Log => "Logs",
            Stone => "Stone",
            Grass => "Grass seed",
            Hide => "Hide",
            Fang => "Fangs",
            Bone => "Fish bones",
            Hardwood => "Hardwood",
            Copper => "Copper",
            Iron => "Iron",
            Silver => "Star silver",
            Malachite => "Malachite",
            Hematite => "Hematite",
            Coal => "Charcoal",
        }
    }
    pub fn source(self) -> &'static str {
        match self {
            Log => "Split fallen timber",
            Stone => "Gather stones along the shore",
            Grass => "Cut island grass",
            Hide => "Hunt boar or spiders",
            Fang => "Loot guards or spiders",
            Bone => "Catch common fish with a blade",
            Hardwood => "Fell ironwood with a bronze axe",
            Copper => "Smelt malachite at a forge",
            Iron => "Smelt hematite at a forge",
            Silver => "Mine high slopes with an iron pick",
            Malachite => "Mine green veins on lower slopes",
            Hematite => "Mine red veins with a bronze pick",
            Coal => "Burn logs at a campfire",
        }
    }
    pub fn count(self, w: &Workshop) -> u32 {
        match self {
            Log => w.timber,
            Stone => w.bag.stone,
            Grass => w.bag.grass,
            Hide => w.herd.hide,
            Fang => w.progress.fang,
            Bone => w.bones,
            Hardwood => w.progress.wood,
            Copper => w.progress.copper,
            Iron => w.bag.ingots,
            Silver => w.progress.ore[2],
            Malachite => w.progress.ore[0],
            Hematite => w.progress.ore[1],
            Coal => w.bag.coal,
        }
    }
    fn spend(self, w: &mut Workshop, n: u32) {
        match self {
            Log => w.timber -= n,
            Stone => w.bag.stone -= n,
            Grass => w.bag.grass -= n,
            Hide => w.herd.hide -= n,
            Fang => w.progress.fang -= n,
            Bone => w.bones -= n,
            Hardwood => w.progress.wood -= n,
            Copper => w.progress.copper -= n,
            Iron => w.bag.ingots -= n,
            Silver => w.progress.ore[2] -= n,
            Malachite => w.progress.ore[0] -= n,
            Hematite => w.progress.ore[1] -= n,
            Coal => w.bag.coal -= n,
        }
    }
}

pub(in crate::island::pilot) struct Recipe {
    pub name: &'static str,
    pub effect: &'static str,
    pub forge: bool,
    pub tier: u32,
    pub cost: &'static [(Stock, u32)],
}

const fn bench(
    name: &'static str,
    effect: &'static str,
    tier: u32,
    cost: &'static [(Stock, u32)],
) -> Recipe {
    Recipe {
        name,
        effect,
        forge: false,
        tier,
        cost,
    }
}
const fn forge(
    name: &'static str,
    effect: &'static str,
    tier: u32,
    cost: &'static [(Stock, u32)],
) -> Recipe {
    Recipe {
        name,
        effect,
        forge: true,
        tier,
        cost,
    }
}

pub(in crate::island::pilot) const PLANS: [Recipe; 10] = [
    forge(
        "Smelt copper",
        "Cast one copper bar for bronze tools.",
        1,
        &[(Malachite, 1), (Coal, 1)],
    ),
    bench(
        "Fit a tool rack",
        "Unlock joinery and bronze tools at every workbench.",
        1,
        &[(Log, 2), (Hide, 1), (Fang, 1), (Bone, 2)],
    ),
    bench(
        "Bronze pick",
        "Mine the rusty red seams of hematite.",
        2,
        &[(Copper, 2), (Log, 1)],
    ),
    bench(
        "Bronze axe",
        "Cut ironwood and gather hardwood.",
        2,
        &[(Copper, 2), (Log, 1)],
    ),
    forge(
        "Smelt iron",
        "Cast one iron bar for bellows and iron tools.",
        1,
        &[(Hematite, 1), (Coal, 1)],
    ),
    bench(
        "Install bellows",
        "Unlock fine walls, roofing and iron tools at every bench.",
        2,
        &[(Iron, 2), (Hardwood, 2), (Fang, 2)],
    ),
    bench(
        "Iron pick",
        "Mine star silver in the high country.",
        3,
        &[(Iron, 2), (Hardwood, 1)],
    ),
    bench(
        "Iron axe",
        "Cut old ironwood for an extra log.",
        3,
        &[(Iron, 2), (Hardwood, 1)],
    ),
    forge(
        "Silver machete",
        "Add two damage against guards.",
        3,
        &[(Silver, 3), (Coal, 2)],
    ),
    bench(
        "Knight's lining",
        "Reinforce your mantle to reduce incoming damage.",
        3,
        &[(Fang, 3), (Hide, 2), (Silver, 1)],
    ),
];
const BASIC: [Recipe; 4] = [
    bench(
        "Bound axe",
        "Increase the wood yield from split bundles.",
        1,
        &[(Log, 3), (Stone, 2)],
    ),
    bench(
        "Grass bundle",
        "Turn a cutting into three grass seeds.",
        1,
        &[(Log, 1), (Grass, 1)],
    ),
    bench(
        "Hide dressing",
        "Restore up to 20 health now.",
        1,
        &[(Hide, 1)],
    ),
    bench(
        "Hide mantle",
        "Wear a mantle to soften a charging attack.",
        1,
        &[(Hide, 2)],
    ),
];

pub(in crate::island::pilot) fn recipe(id: usize) -> Option<&'static Recipe> {
    if id < PLANS.len() {
        PLANS.get(id)
    } else {
        BASIC.get(id - PLANS.len())
    }
}

impl Workshop {
    pub(in crate::island::pilot) fn finished(&self, id: usize) -> bool {
        let a = &self.progress;
        match id {
            1 => a.level > 0,
            2 => a.pick > 0,
            3 => a.axe > 0,
            5 => a.level > 1,
            6 => a.pick > 1,
            7 => a.axe > 1,
            8 => a.silver,
            9 => a.lined,
            10 => self.bag.edge,
            13 => self.camp.mantle,
            _ => false,
        }
    }

    // Receives the same reach snapshot as the inventory. The transaction
    // always takes another snapshot immediately before consuming anything.
    pub(in crate::island::pilot) fn recipe_block(
        &self,
        id: usize,
        near: [bool; 3],
    ) -> Option<&'static str> {
        let Some(plan) = recipe(id) else {
            return Some("Choose a recipe");
        };
        if self.finished(id) {
            return Some("Already equipped or installed");
        }
        if plan.forge && !near[2] {
            return Some("Stand beside a forge");
        }
        if !plan.forge && !near[1] {
            return Some("Stand beside a workbench");
        }
        if self.progress.level + 1 < plan.tier {
            return Some(if self.progress.level == 0 {
                "Fit a tool rack at a workbench first"
            } else {
                "Install bellows at a workbench first"
            });
        }
        match id {
            6 if self.progress.pick != 1 => return Some("Make a bronze pick first"),
            7 if self.progress.axe != 1 => return Some("Make a bronze axe first"),
            12 if self.herd.hp >= 100 => return Some("Already at full health"),
            1 if self.bones < 2 => return Some("Hunt common fish for 2 fish bones"),
            _ => {}
        }
        plan.cost
            .iter()
            .find(|(item, n)| item.count(self) < *n)
            .map(|(item, _)| item.source())
    }

    pub(in crate::island) fn metal(&mut self, id: usize, eye: glam::Vec3) -> &'static str {
        self.make_recipe(id, self.bag.stations(eye))
    }

    fn make_recipe(&mut self, id: usize, near: [bool; 3]) -> &'static str {
        if let Some(reason) = self.recipe_block(id, near) {
            return reason;
        }
        let Some(plan) = recipe(id) else {
            return "Choose a recipe";
        };
        for &(item, n) in plan.cost {
            item.spend(self, n)
        }
        let a = &mut self.progress;
        if a.pin == Some(id) {
            a.pin = None;
        }
        match id {
            0 => {
                a.copper = a.copper.saturating_add(1);
                "Cast a copper bar"
            }
            1 => {
                a.level = 1;
                "Level 2 joinery learned at every bench"
            }
            2 => {
                a.pick = 1;
                self.arms.levels[7] = 2;
                "Bronze pick equipped"
            }
            3 => {
                a.axe = 1;
                self.arms.levels[8] = 2;
                self.bag.edge = true;
                "Bronze axe equipped"
            }
            4 => {
                self.bag.ingots = self.bag.ingots.saturating_add(1);
                "Cast an iron bar"
            }
            5 => {
                a.level = 2;
                "Level 3 metalwork learned at every bench"
            }
            6 => {
                a.pick = 2;
                self.arms.levels[7] = 3;
                self.bag.tempered = true;
                "Iron pick equipped"
            }
            7 => {
                a.axe = 2;
                self.arms.levels[8] = 3;
                "Iron axe equipped"
            }
            8 => {
                a.silver = true;
                "Silver edge fitted"
            }
            9 => {
                a.lined = true;
                self.camp.mantle = true;
                "Armour lining equipped"
            }
            10 => {
                self.bag.edge = true;
                "Bound axe equipped"
            }
            11 => {
                self.bag.grass = self.bag.grass.saturating_add(3);
                "Gathered three grass seeds"
            }
            12 => {
                self.herd.hp = (self.herd.hp + 20).min(100);
                "Bound a wound with a hide dressing"
            }
            13 => {
                self.camp.mantle = true;
                "Hide mantle equipped"
            }
            _ => unreachable!("validated station recipe"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const BENCH: [bool; 3] = [false, true, false];
    const FORGE: [bool; 3] = [false, false, true];

    #[test]
    fn workbench_inputs_are_atomic_and_legacy_saves_keep_tiers() {
        let mut w = Workshop::default();
        w.timber = 2;
        w.herd.hide = 1;
        w.progress.fang = 1;
        w.bones = 1;
        w.progress.pin = Some(1);
        w.progress = super::super::Progress::load(&w.progress.save());
        assert_eq!(w.progress.pin, Some(1));
        assert!(w.make_recipe(1, BENCH).contains("fish"));
        assert_eq!(
            (w.timber, w.herd.hide, w.progress.fang, w.bones),
            (2, 1, 1, 1)
        );
        w.bones += 1;
        assert!(w.make_recipe(1, FORGE).contains("workbench"));
        assert_eq!(w.progress.pin, Some(1));
        w.make_recipe(1, BENCH);
        assert_eq!(
            (w.timber, w.herd.hide, w.progress.fang, w.bones),
            (0, 0, 0, 0)
        );
        assert_eq!(w.progress.pin, None);
        assert!(w.finished(1));
        assert!(w.recipe_block(1, BENCH).is_some());
        let old = super::super::Progress::load(&serde_json::json!({"level":2}));
        assert_eq!(old.level, 2);
        assert_eq!(old.pin, None);
        assert_eq!(
            super::super::Progress::load(&serde_json::json!({"pinned_recipe":999})).pin,
            None
        );
    }

    #[test]
    fn every_recipe_has_one_station_and_unique_costs() {
        let mut w = Workshop::default();
        w.herd.hp = 50;
        for (id, plan) in PLANS.iter().chain(BASIC.iter()).enumerate() {
            assert!(!plan.cost.is_empty() && plan.cost.len() <= 4);
            assert!(w.recipe_block(id, [false; 3]).is_some());
            for (j, &(kind, n)) in plan.cost.iter().enumerate() {
                assert!(n > 0 && !plan.cost[..j].iter().any(|(other, _)| *other == kind));
            }
            assert!(w
                .recipe_block(id, if plan.forge { BENCH } else { FORGE })
                .is_some());
        }
    }

    #[test]
    fn smelting_and_prior_tool_gate_are_enforced_before_spending() {
        let mut w = Workshop::default();
        w.bag.coal = 1;
        w.progress.ore[0] = 1;
        w.make_recipe(0, BENCH);
        assert_eq!(w.progress.ore[0], 1);
        w.make_recipe(0, FORGE);
        assert_eq!(
            (w.progress.copper, w.progress.ore[0], w.bag.coal),
            (1, 0, 0)
        );
        w.make_recipe(0, FORGE);
        assert_eq!(w.progress.copper, 1);
        w.progress.level = 2;
        w.bag.ingots = 2;
        w.progress.wood = 1;
        assert!(w.make_recipe(6, BENCH).contains("bronze"));
        assert_eq!(w.bag.ingots, 2);
        w.progress.pick = 1;
        w.make_recipe(6, BENCH);
        assert_eq!(w.progress.pick, 2);
        assert_eq!((w.bag.ingots, w.progress.wood), (0, 0));
    }
}
