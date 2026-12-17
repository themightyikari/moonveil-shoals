//! Stonework uses the same timber and stone as the shore workshop.
//! Keep the four refined goods separate so a dismantle never rolls a new yield.
use super::*;
use serde_json::{json, Value};
struct Plan(&'static str, [u32; 6], &'static str);
const GOODS: [&str; 6] = ["log", "stone", "basalt", "ashlar", "brick", "fitting"];
#[rustfmt::skip]
const PLANS:[Plan;49]=[
    Plan("Rubble footing",[0,3,0,0,0,0],"Lay a rugged base on a sloping bank. Stack courses or a plinth above."),
    Plan("Square plinth",[0,0,2,0,0,0],"Use beneath a column or a press. Square faces line up with the next bay."),
    Plan("Long plinth",[0,0,3,1,0,0],"Carry a wall across uneven ground on a longer stone foundation."),
    Plan("Half course",[0,0,1,0,0,0],"Bridge a small rise with a low course of basalt."),
    Plan("Full course",[0,0,2,1,0,0],"Build a straight wall from a full course of split and dressed stone."),
    Plan("Corner block",[0,0,2,0,0,0],"Turn a wall through a right angle. Rotate before placing."),
    Plan("Curved block",[0,0,1,1,0,0],"Round off a bend in a passage with a curved course."),
    Plan("Battered wall",[0,1,3,0,0,0],"The face slopes back. Turn the broad foot towards the slope."),
    Plan("Capstone",[0,0,0,1,0,0],"Finish the top of a wall with a smooth stone coping."),
    Plan("Round column",[0,0,0,2,0,0],"Set on a plinth. The fluted shaft leaves room on both sides."),
    Plan("Column base",[0,0,2,0,0,0],"Start a pier for an arch with two pieces of split basalt."),
    Plan("Column capital",[0,0,0,1,0,0],"Finish a column with a wider carved head."),
    Plan("Arch springer",[0,0,1,1,0,0],"Start the curve of an arch above a stone pier."),
    Plan("Arch keystone",[0,0,0,1,0,0],"Finish the arch with a tapered block of dressed stone."),
    Plan("Arched lintel",[0,0,0,2,0,0],"Frame a passage with a carved stone head. Keep the span clear."),
    Plan("Quarry cradle",[3,2,0,0,0,0],"Split 3 stone into 3 basalt at the cradle. Hand splitting yields 2."),
    Plan("Stone saw",[3,1,0,0,0,0],"Saw 2 basalt into 2 ashlar. Hand cutting yields 1."),
    Plan("Lime kiln",[2,2,0,1,0,0],"Fire 2 stone with 1 charcoal for 4 bricks. Doubles as a cave forge."),
    Plan("Firing rack",[2,2,0,0,0,0],"Fire 2 stone with 1 charcoal for 3 bricks beside a forge."),
    Plan("Traveling hoist",[4,0,0,0,0,1],"Stand beside the winch to work a load of stone into basalt."),
    Plan("Ore bin",[2,2,0,0,0,0],"Sort the next batch of stone for the quarry."),
    Plan("Hopper cart",[3,0,0,0,0,1],"Unload stone and split a batch of basalt."),
    Plan("Sorting tray",[1,1,0,0,0,0],"Grade a load of stone by hand. A cradle improves the yield."),
    Plan("Slag trough",[0,1,0,0,1,0],"Recover a useful brick from the slag of each nearby kiln firing."),
    Plan("Quench vat",[2,1,0,0,0,0],"Quench the next batch of iron fittings here beside a forge."),
    Plan("Forge bellows",[3,0,0,0,1,0],"Mount near the forge to gain an extra fitting with each heat."),
    Plan("Swage block",[0,1,1,0,1,0],"Use beside the forge to turn 1 iron and 1 charcoal into fittings."),
    Plan("Rivet press",[3,0,0,1,0,0],"A press near the forge adds two extra fittings per batch."),
    Plan("Casting bed",[0,1,0,0,2,0],"Cast a batch of fittings within reach of a forge."),
    Plan("Mold shelf",[2,1,0,0,0,0],"Prepare molds and cast fittings near a forge."),
    Plan("Iron strap",[0,0,0,0,0,1],"Bind a support with forged iron."),
    Plan("Post shoe",[0,0,1,0,0,1],"Seat the foot of a post above damp ground."),
    Plan("Corner plate",[0,0,0,0,0,1],"Reinforce the corner of a framed opening."),
    Plan("Iron lintel",[0,0,0,1,0,2],"Span an opening with riveted metal and dressed stone."),
    Plan("Chain railing",[1,0,0,0,0,1],"Mark an exposed edge with a low chain rail."),
    Plan("Counterweight door",[2,0,0,1,0,2],"Face the door and interact to lift it. Close it from either side."),
    Plan("Smoke flue",[0,0,0,0,2,0],"Build a fired brick flue above a hot workshop."),
    Plan("Tunnel rib",[2,1,0,0,0,0],"Brace a narrow gallery with a timber frame. Keep the middle clear."),
    Plan("Sagging roof prop",[2,0,0,0,0,0],"Shore up a low chamber with a forked timber prop."),
    Plan("Drip collector",[1,1,0,0,0,0],"Catch drips in a dry cave. Interact to fill your watering flask."),
    Plan("Glowpot hook",[1,1,0,0,0,0],"Set a blue light beside a shaft. Interact to dim or relight it."),
    Plan("Wall marker",[0,1,0,0,0,0],"Leave a direction mark at a junction. Rotate to point the way home."),
    Plan("Rope anchor",[1,1,0,0,0,0],"Mark the top of a shaft with a mooring ring and a coil of rope."),
    Plan("Cave landing",[2,2,0,0,0,0],"Start a crossing here. Snap a stair or grating to its edge."),
    Plan("Chain ladder",[2,0,0,0,0,1],"Link two levels at a ledge. Approach the rungs to climb."),
    Plan("Chasm grating",[1,0,0,0,0,2],"Extend a landing over a gap. Snap to a supported edge."),
    Plan("Drain cover",[1,1,0,0,0,1],"Cover a drain with an open grate so you can see water below."),
    Plan("Stone stair",[0,0,2,1,0,0],"Join a low passage to a raised landing. Rotate to choose the climb."),
    Plan("Dry niche",[1,0,1,0,1,0],"Build a sheltered recess for the route back to camp."),
];
pub(super) fn name(k: usize) -> &'static str {
    PLANS[k - 205].0
}
pub(super) fn help(k: usize) -> &'static str {
    PLANS[k - 205].2
}
pub(super) fn cost(k: usize) -> (u32, u32) {
    let a = PLANS[k - 205].1;
    (a[0], a[1])
}
pub(super) fn inputs(k: usize) -> [u32; 6] {
    PLANS[k - 205].1
}
pub(super) fn charge(k: usize) -> String {
    PLANS[k - 205]
        .1
        .iter()
        .enumerate()
        .filter(|(_, n)| **n > 0)
        .map(|(i, n)| {
            format!(
                "{n} {}{}",
                GOODS[i],
                if *n > 1 && matches!(i, 0 | 4 | 5) {
                    "s"
                } else {
                    ""
                }
            )
        })
        .collect::<Vec<_>>()
        .join(" + ")
}

#[derive(Default, Clone, Debug, PartialEq)]
pub(super) struct Stone {
    pub goods: [u32; 4],
    pub issued: bool,
}
impl Stone {
    pub fn load(v: &Value) -> Self {
        routes::load(&v["placed"]);
        Self {
            goods: serde_json::from_value(v["goods"].clone()).unwrap_or_default(),
            issued: v["issued"] == true,
        }
    }
    pub fn save(&self) -> Value {
        json!({"placed":routes::save(),"goods":self.goods,"issued":self.issued})
    }
    pub fn status(&self) -> String {
        let [b, a, d, f] = self.goods;
        format!("{b} basalt    {a} ashlar    {d} brick    {f} fittings")
    }
    pub fn afford(&self, k: usize, logs: u32, stone: u32) -> Result<(), String> {
        let [b, a, d, f] = self.goods;
        for (i, n) in [logs, stone, b, a, d, f].into_iter().enumerate() {
            let need = PLANS[k - 205].1[i];
            if n < need {
                return Err(format!("Need {} more {}", need - n, GOODS[i]));
            }
        }
        Ok(())
    }
    pub fn transfer(&mut self, k: usize, logs: &mut u32, stone: &mut u32, refund: bool) {
        for (item, price) in [logs, stone]
            .into_iter()
            .chain(self.goods.iter_mut())
            .zip(PLANS[k - 205].1)
        {
            if refund {
                *item = item.saturating_add(price)
            } else {
                *item -= price
            }
        }
    }
    pub fn issue(&mut self) -> Result<String, &'static str> {
        if self.issued {
            return Err("Already collected in this world");
        }
        for (n, d) in self.goods.iter_mut().zip([4, 3, 2, 4]) {
            *n = n.saturating_add(d)
        }
        self.issued = true;
        Ok("Survey kit collected. Choose Find a dry cave to try the landing.".into())
    }
    pub fn craft(
        &mut self,
        recipe: usize,
        bag: &mut homestead::Home,
        p: Vec3,
    ) -> Result<String, &'static str> {
        let near = |k| routes::nearest(p, k, 4.5).is_some();
        let kiln = near(222);
        let forge = bag.stations(p)[2] || kiln;
        let count = match recipe {
            0 => {
                if bag.stone < 3 {
                    return Err("Gather 3 stones from shore or the quarry");
                }
                bag.stone -= 3;
                if near(220) {
                    3
                } else {
                    2
                }
            }
            1 => {
                if self.goods[0] < 2 {
                    return Err("Split stone into 2 basalt first");
                }
                self.goods[0] -= 2;
                if near(221) {
                    2
                } else {
                    1
                }
            }
            2 => {
                if !(kiln || forge && near(223)) {
                    return Err("Use a lime kiln or a firing rack beside a forge");
                }
                if bag.stone < 2 || bag.coal == 0 {
                    return Err("Firing takes 2 stone and 1 charcoal");
                }
                bag.stone -= 2;
                bag.coal -= 1;
                if kiln {
                    4 + u32::from(near(228))
                } else {
                    3
                }
            }
            3 => {
                if !forge {
                    return Err("Work within reach of a forge or lime kiln");
                }
                if bag.coal == 0 || bag.ingots == 0 {
                    return Err("Gather 1 iron and 1 charcoal");
                }
                bag.coal -= 1;
                bag.ingots -= 1;
                4 + u32::from(near(230)) + 2 * u32::from(near(232))
            }
            _ => return Err("Choose a material"),
        };
        self.goods[recipe] = self.goods[recipe].saturating_add(count);
        Ok(format!(
            "Made {count} {}{}",
            GOODS[2 + recipe],
            if recipe >= 2 { "s" } else { "" }
        ))
    }
}
pub(super) fn light(eye: Vec3) -> Option<Vec3> {
    routes::nearest_light(eye)
}
pub(super) fn action(s: routes::Site) -> Option<&'static str> {
    Some(match s.k {
        220 | 224..=227 => "Split stone",
        221 => "Saw ashlar",
        222 | 223 | 228 => "Fire brick",
        229..=234 => "Forge fittings",
        240 if s.open => "Lower gate",
        240 => "Raise gate",
        244 => "Fill flask",
        245 if s.open => "Relight glowpot",
        245 => "Cover glowpot",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_plans_have_recoverable_materials() {
        for k in 205..=253 {
            let mut w = Stone {
                goods: [9; 4],
                issued: false,
            };
            let (mut logs, mut rocks) = (9, 9);
            assert!(!charge(k).is_empty());
            assert!(Stone::default().afford(k, 0, 0).is_err());
            w.afford(k, logs, rocks).unwrap();
            w.transfer(k, &mut logs, &mut rocks, false);
            assert_ne!((logs, rocks, w.goods), (9, 9, [9; 4]));
            w.transfer(k, &mut logs, &mut rocks, true);
            assert_eq!((logs, rocks, w.goods), (9, 9, [9; 4]));
        }
    }
    #[test]
    fn trial_supplies_are_optional_and_once_only() {
        let mut w = Stone::default();
        w.issue().unwrap();
        let prev = w.clone();
        assert!(w.issue().is_err());
        assert_eq!(prev, w)
    }
}
