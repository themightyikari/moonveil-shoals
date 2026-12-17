//! Lapidary inventory. Every finished stone is either loose or in one setting.
//! Gear IDs match the armory's permanent weapon IDs, independent of its menu.
use super::*;
const SHIELD: usize = 6;
const STAFF: usize = 5;
const GEAR: usize = SHIELD + 1;
const RUBY: usize = 0;
const JADE: usize = 1;
const SAPPHIRE: usize = 2;
const TOPAZ: usize = 3;
const GEM: [&str; 4] = ["Ruby", "Jade", "Sapphire", "Topaz"];
const GRADE: [&str; 3] = ["I", "II", "III"];
const CUT: [&str; 4] = ["1 coral", "2 kelp", "1 swim bladder", "2 shells"];
const EFFECT: [&str; 4] = [
    "Red    +1 damage per grade on a weapon",
    "Green    6% less stamina per grade. Best applies.",
    "Blue    Staff spells cost 2 less mana per grade",
    "Gold    Shield blocks +1 per grade",
];

fn fits(item: usize, color: usize) -> bool {
    match color {
        RUBY => item < SHIELD,
        JADE => item <= SHIELD,
        SAPPHIRE => item == STAFF,
        TOPAZ => item == SHIELD,
        _ => false,
    }
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
enum Setting {
    #[default]
    Closed,
    Open,
    Set(usize, usize),
}
impl Setting {
    fn label(self) -> String {
        match self {
            Self::Closed => "Sealed".into(),
            Self::Open => "Empty".into(),
            Self::Set(c, r) => format!("{} {}", GEM[c], GRADE[r]),
        }
    }
    fn id(self) -> u8 {
        match self {
            Self::Closed => 0,
            Self::Open => 1,
            Self::Set(c, r) => (2 + c * 3 + r) as u8,
        }
    }
    fn decode(i: u8, item: usize) -> Self {
        match i {
            1 => Self::Open,
            2..=13 if fits(item, (i as usize - 2) / 3) => {
                Self::Set((i as usize - 2) / 3, (i as usize - 2) % 3)
            }
            _ => Self::Closed,
        }
    }
}

#[derive(Default)]
pub(in crate::island) struct Gems {
    pub(in crate::island::pilot) rough: u32,
    loose: [[u32; 3]; 4],
    sockets: [[Setting; 2]; GEAR],
    wheel: usize,
    item: usize,
    slot: usize,
    color: usize,
}
impl Gems {
    pub(in crate::island) fn save(&self) -> Value {
        json!({"rough":self.rough,"loose":self.loose,
            "sockets":self.sockets.map(|pair|pair.map(Setting::id)),
            "wheel":self.wheel,"item":self.item,"slot":self.slot,"color":self.color})
    }
    pub(in crate::island) fn load(data: &Value) -> Self {
        let n = |k: &str, cap: u64| data[k].as_u64().unwrap_or_default().min(cap) as usize;
        let mut g = Self {
            rough: n("rough", 1_000_000) as u32,
            loose: serde_json::from_value(data["loose"].clone()).unwrap_or_default(),
            wheel: n("wheel", 2),
            item: n("item", SHIELD as u64),
            slot: n("slot", 1),
            color: n("color", 3),
            ..Default::default()
        };
        for count in g.loose.iter_mut().flatten() {
            *count = (*count).min(1_000_000)
        }
        for (i, pair) in g.sockets.iter_mut().enumerate() {
            if let Ok(row) = serde_json::from_value::<[u8; 2]>(data["sockets"][i].clone()) {
                *pair = row.map(|v| Setting::decode(v, i));
                if pair[0] == Setting::Closed || g.wheel == 0 {
                    pair[1] = Setting::Closed
                }
                if let [Setting::Set(a, _), Setting::Set(b, _)] = *pair {
                    if a == b {
                        pair[1] = Setting::Open
                    }
                }
            }
        }
        g
    }
    fn power(&self, item: usize, color: usize) -> u32 {
        self.sockets
            .get(item)
            .and_then(|s| {
                s.iter().find_map(|&stone| match stone {
                    Setting::Set(c, r) if color == c => Some(r as u32 + 1),
                    _ => None,
                })
            })
            .unwrap_or(0)
    }
    fn best(&self) -> Option<usize> {
        self.loose[self.color].iter().rposition(|&count| count > 0)
    }
    fn swap(&mut self, i: usize, insert: bool) -> Result<String, String> {
        let old = self.sockets[i][self.slot];
        if old == Setting::Closed {
            return Err("Drill this socket first".into());
        }
        let mut next = Setting::Open;
        if insert {
            let c = self.color;
            if !fits(i, c) {
                return Err(EFFECT[c].into());
            }
            if matches!(self.sockets[i][1-self.slot],Setting::Set(k,_) if k==c) {
                return Err("Choose another colour for this gear".into());
            }
            let rank = self
                .best()
                .ok_or_else(|| format!("Cut a {} first", GEM[c]))?;
            if matches!(old,Setting::Set(k,r) if k==c && rank<=r) {
                return Err("An equal or stronger gem is already set".into());
            }
            self.loose[c][rank] -= 1;
            next = Setting::Set(c, rank);
        } else if old == Setting::Open {
            return Err("Socket is already empty".into());
        }
        if let Setting::Set(c, r) = old {
            self.loose[c][r] += 1;
        }
        self.sockets[i][self.slot] = next;
        Ok(if insert {
            format!("{} fitted to {}", next.label(), armory::ITEM[i])
        } else {
            format!("Recovered {}", old.label())
        })
    }
}

impl Workshop {
    pub(in crate::island) fn gem_damage(&self) -> u32 {
        self.gems.power(self.arms.active, RUBY)
    }
    pub(in crate::island) fn gem_guard(&self) -> u32 {
        if self.arms.reduction() > 0 {
            self.gems.power(SHIELD, TOPAZ)
        } else {
            0
        }
    }
    pub(in crate::island) fn gem_mana(&self) -> f32 {
        self.gems.power(self.arms.active, SAPPHIRE) as f32 * 2.
    }
    pub(in crate::island) fn gem_stamina(&self) -> f32 {
        let guard = if self.arms.reduction() > 0 {
            self.gems.power(SHIELD, JADE)
        } else {
            0
        };
        1. - 0.06 * self.gems.power(self.arms.active, JADE).max(guard) as f32
    }
    fn gem_item(&self) -> usize {
        if self.arms.levels[self.gems.item] != 0 {
            self.gems.item
        } else {
            0
        }
    }
    pub(in crate::island) fn gem_summary(&self) -> String {
        let g = &self.gems;
        let [a, b] = g.sockets[self.gem_item()];
        format!(
            "{} / {}   Rough {}  Prisms {}",
            a.label(),
            b.label(),
            g.rough,
            self.skills.prisms
        )
    }
    pub(in crate::island) fn gem_option(&self, row: usize) -> String {
        let g = &self.gems;
        let i = self.gem_item();
        let selected = g.sockets[i][g.slot];
        match row {
            0 => format!("Gear   {}", armory::ITEM[i]),
            1 => format!("Socket {}   {}", g.slot + 1, selected.label()),
            2 => format!(
                "{}   {} loose",
                GEM[g.color],
                g.loose[g.color].iter().sum::<u32>()
            ),
            3 => "Split malachite".into(),
            4 => format!("Cut {}", GEM[g.color]),
            5 => format!("Drill socket {}", g.slot + 1),
            6 => {
                if let Some(r) = g.best() {
                    format!("Fit {} {}", GEM[g.color], GRADE[r])
                } else {
                    "Fit selected gem".into()
                }
            }
            7 => "Remove gem".into(),
            8 => "Polish fitted gem".into(),
            _ => format!("Lapidary tools   {}", GRADE[g.wheel]),
        }
    }
    pub(in crate::island) fn gem_help(&self, row: usize) -> String {
        let g = &self.gems;
        match row {
            0 => "Cycle crafted weapons and shield. Equip in Arms.".into(),
            1 => "Change socket. Each colour fits once per item.".into(),
            2 => EFFECT[g.color].into(),
            3 => "1 malachite makes 2 rough. Suri also sells rough.".into(),
            4 => format!("1 rough + {} cuts a {} I.", CUT[g.color], GEM[g.color]),
            5 if g.slot == 0 => format!("1 fish bone to drill. You have {}.", self.bones),
            5 => "Bronze gear, tools II, 1 copper and 1 Tide prism.".into(),
            6 => "Fits best loose grade. Returns the old stone.".into(),
            7 => "Returns the gem at its current grade.".into(),
            8 => match g.sockets[self.gem_item()][g.slot] {
                Setting::Set(_, 0) => "Tools II, 2 rough and 1 coral.".into(),
                Setting::Set(_, 1) => "Tools III, 2 Tide prisms and 1 star silver.".into(),
                Setting::Set(_, _) => "Already polished to grade III.".into(),
                _ => "Fit a gem before polishing.".into(),
            },
            _ => match g.wheel {
                0 => "Bench II, 1 copper and 2 shells. Unlocks grade II.".into(),
                1 => "Bench III, 1 iron and 1 Tide prism from 24 m.".into(),
                _ => "Grade III reached. Upgrades apply at every lap.".into(),
            },
        }
    }
    pub(in crate::island) fn gem_action(
        &mut self,
        row: usize,
        c: Camera,
    ) -> Result<String, String> {
        if row >= 3 && !station_near(furnish::LAPIDARY, c.eye) {
            return Err("Use a lapidary bench. Try Tidecut Gems in Port Saffron.".into());
        }
        self.lapidary(row)
    }
    fn lapidary(&mut self, row: usize) -> Result<String, String> {
        let i = self.gem_item();
        let cost = self.gem_help(row);
        let g = &mut self.gems;
        let slot = g.slot;
        let old = g.sockets[i][slot];
        match row {
            0 => {
                g.item = (1..=GEAR)
                    .map(|n| (n + i) % GEAR)
                    .find(|&id| self.arms.levels[id] > 0)
                    .unwrap_or(0);
                g.slot = 0;
                Ok(format!("Inspecting {}", armory::ITEM[g.item]))
            }
            1 => {
                g.slot = 1 - slot;
                Ok(g.sockets[i][g.slot].label())
            }
            2 => {
                g.color = (g.color + 1) % GEM.len();
                Ok(EFFECT[g.color].into())
            }
            3 => {
                if self.progress.ore[0] == 0 {
                    return Err(cost);
                }
                self.progress.ore[0] -= 1;
                g.rough += 2;
                Ok("Split malachite into 2 rough crystals".into())
            }
            4 => {
                let (ingredient, need) = match g.color {
                    RUBY => (&mut self.arms.goods[4], 1),
                    JADE => (&mut self.tides[0], 2),
                    SAPPHIRE => (&mut self.arms.goods[6], 1),
                    _ => (&mut self.tides[1], 2),
                };
                if g.rough < 1 || *ingredient < need {
                    return Err(cost);
                }
                g.rough -= 1;
                *ingredient -= need;
                g.loose[g.color][0] += 1;
                Ok(format!("Cut {} I", GEM[g.color]))
            }
            5 => {
                if old != Setting::Closed {
                    return Err("Socket already drilled".into());
                }
                if slot == 0 {
                    if self.bones < 1 {
                        return Err(cost);
                    }
                    self.bones -= 1;
                } else {
                    if g.sockets[i][0] == Setting::Closed {
                        return Err("Drill socket 1 first".into());
                    }
                    if g.wheel < 1
                        || self.arms.levels[i] < 2
                        || self.progress.copper < 1
                        || self.skills.prisms < 1
                    {
                        return Err(cost);
                    }
                    self.progress.copper -= 1;
                    self.skills.prisms -= 1;
                }
                g.sockets[i][slot] = Setting::Open;
                Ok(format!(
                    "Drilled socket {} on {}",
                    slot + 1,
                    armory::ITEM[i]
                ))
            }
            6 | 7 => g.swap(i, row == 6),
            8 => {
                let Setting::Set(color, rank) = old else {
                    return Err(cost);
                };
                if rank == 0 && g.wheel >= 1 && g.rough >= 2 && self.arms.goods[4] > 0 {
                    g.rough -= 2;
                    self.arms.goods[4] -= 1;
                } else if rank == 1
                    && g.wheel >= 2
                    && self.skills.prisms >= 2
                    && self.progress.ore[2] > 0
                {
                    self.skills.prisms -= 2;
                    self.progress.ore[2] -= 1;
                } else {
                    return Err(cost);
                }
                g.sockets[i][slot] = Setting::Set(color, rank + 1);
                Ok(format!("Polished {}", g.sockets[i][slot].label()))
            }
            9 => {
                if g.wheel == 0
                    && self.progress.level >= 1
                    && self.progress.copper > 0
                    && self.tides[1] >= 2
                {
                    self.progress.copper -= 1;
                    self.tides[1] -= 2;
                } else if g.wheel == 1
                    && self.progress.level >= 2
                    && self.skills.prisms > 0
                    && self.bag.ingots > 0
                {
                    self.skills.prisms -= 1;
                    self.bag.ingots -= 1;
                } else {
                    return Err(cost);
                }
                g.wheel += 1;
                Ok(format!("Lapidary tools upgraded to {}", GRADE[g.wheel]))
            }
            _ => Err("Select a lapidary action".into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn socket_follows_its_gear_across_upgrades_reloads_and_removal() {
        let mut w = Workshop::default();
        assert!(w.lapidary(5).is_err());
        w.bones = 1;
        w.progress.ore[0] = 2;
        w.arms.goods[4] = 2;
        w.lapidary(3).unwrap();
        w.lapidary(4).unwrap();
        assert_eq!(w.gems.rough, 1);
        assert!(w.lapidary(6).is_err());
        w.lapidary(5).unwrap();
        assert_eq!(w.bones, 0);
        w.lapidary(6).unwrap();
        assert_eq!(w.gem_damage(), 1);
        assert_eq!(w.gems.best(), None);
        w.arms.levels[0] = 2;
        w.arms.levels[1] = 1;
        w.arms.active = 1;
        assert_eq!(w.gem_damage(), 0);
        w.arms.active = 0;
        w.progress.level = 1;
        w.progress.copper = 2;
        w.tides = [2, 2];
        w.lapidary(9).unwrap();
        w.lapidary(3).unwrap();
        w.lapidary(8).unwrap();
        assert_eq!(w.gem_damage(), 2);
        w.lapidary(1).unwrap();
        assert!(w.lapidary(5).is_err());
        assert_eq!(w.progress.copper, 1);
        w.skills.prisms = 4;
        w.lapidary(5).unwrap();
        w.lapidary(2).unwrap();
        w.lapidary(4).unwrap();
        w.lapidary(6).unwrap();
        w.gems = Gems::load(&w.gems.save());
        assert_eq!(w.gem_damage(), 2);
        assert!((w.gem_stamina() - 0.94).abs() < 0.001);
        w.lapidary(1).unwrap();
        w.progress.level = 2;
        w.bag.ingots = 1;
        w.progress.ore[2] = 1;
        w.lapidary(9).unwrap();
        w.lapidary(8).unwrap();
        assert_eq!(w.skills.prisms, 0);
        assert_eq!(w.gem_damage(), 3);
        assert!(w.lapidary(8).is_err());
        w.lapidary(7).unwrap();
        assert_eq!(w.gem_damage(), 0);
        assert!(w.lapidary(7).is_err());
        assert_eq!(w.gems.loose[RUBY], [0, 0, 1]);
        w.gems.color = RUBY;
        w.lapidary(6).unwrap();
        assert_eq!(w.gem_damage(), 3);
        assert_eq!(w.gems.loose[RUBY], [0; 3]);
    }

    #[test]
    fn invalid_swaps_cannot_spend_stones_or_stack_duplicates() {
        let mut w = Workshop::default();
        w.gems.sockets[0] = [Setting::Set(RUBY, 1), Setting::Open];
        w.gems.slot = 1;
        w.gems.loose[RUBY][0] = 1;
        w.gems.loose[JADE][0] = 1;
        w.gems.loose[SAPPHIRE][0] = 1;
        for k in [RUBY, SAPPHIRE] {
            w.gems.color = k;
            let before = w.gems.save();
            assert!(w.lapidary(6).is_err());
            assert_eq!(before, w.gems.save());
        }
        w.gems.color = JADE;
        w.gems.slot = 0;
        w.lapidary(6).unwrap();
        assert_eq!(w.gems.loose[RUBY], [1, 1, 0]);
        assert_eq!(w.gems.loose[JADE], [0; 3]);
        assert_eq!(w.gem_damage(), 0);
    }

    #[test]
    fn shield_and_staff_grants_follow_the_equipped_gear() {
        let mut w = Workshop::default();
        w.arms.levels[STAFF] = 1;
        w.arms.levels[SHIELD] = 1;
        w.gems.sockets[SHIELD] = [Setting::Set(TOPAZ, 1), Setting::Set(JADE, 1)];
        w.gems.sockets[0] = [Setting::Set(JADE, 0), Setting::Open];
        w.gems.sockets[STAFF] = [Setting::Set(SAPPHIRE, 2), Setting::Open];
        assert_eq!(w.gem_guard(), 0);
        assert_eq!(w.gem_mana(), 0.);
        w.arms.shield = true;
        assert_eq!(w.gem_guard(), 2);
        assert!((w.gem_stamina() - 0.88).abs() < 0.001);
        w.arms.active = STAFF;
        assert_eq!(w.gem_guard(), 0);
        assert_eq!(w.gem_mana(), 6.);
        assert_eq!(w.gem_stamina(), 1.);
    }

    #[test]
    fn stale_and_invalid_saves_have_no_unearned_effects() {
        let old = Gems::load(&Value::Null);
        assert_eq!(old.save(), Gems::default().save());
        let bad = Gems::load(&json!({"wheel":3,"item":500,"slot":5,"color":42,
            "sockets":[[255,1],[0,3],[8,9],[3,4]]}));
        assert_eq!(bad.sockets[0], [Setting::Closed; 2]);
        assert_eq!(bad.sockets[1], [Setting::Closed; 2]);
        assert_eq!(bad.sockets[2], [Setting::Closed; 2]);
        assert_eq!(bad.sockets[3], [Setting::Set(RUBY, 1), Setting::Open]);
        assert_eq!((bad.wheel, bad.item, bad.slot, bad.color), (2, 6, 1, 3));
    }
}
