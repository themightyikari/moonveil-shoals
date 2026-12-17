use super::*;
use crate::island::awakening::{self as shore, Action};

impl Workshop {
    fn panel_check(&self, c: Camera) -> Result<(), String> {
        self.build_check(494, c.eye)?;
        if !furnish::fits(&[shore::panel()]) {
            return Err("Clear the pier opening first".into());
        }
        self.payable(furnish::spec(494).cost)
    }
    pub(super) fn deck_preview(&mut self, c: Camera) {
        if !shore::active() || shore::action(c) != Some(Action::Fit) || self.bp_active().is_some() {
            return;
        }
        let ok = self.panel_check(c).is_ok();
        self.ghost.vtx.clear();
        self.ghost.idx.clear();
        furnish::draw(&mut self.ghost, &shore::panel());
        camp::color(&mut self.ghost, ok);
    }
    pub(super) fn shore_use(&mut self, c: Camera, act: Action) -> Result<String, String> {
        let mut s = shore::memory();
        let mut sound = 9;
        let note = match act {
            Action::Wake => {
                s.open = true;
                "Follow the bubbles. Rise for air under the pale seam."
            }
            Action::Talk => {
                s.met = true;
                "Neri   “Your wrist forks like our stitch. We say the ones below will come back.”"
            }
            Action::Stay => {
                s.shelter = true;
                "Neri   “Take the bed. My locker plan is by the reed door. The bench is for everyone.”"
            }
            Action::Note => {
                self.learn_locker()?;
                "Reed locker saved to Plans. Take the driftwood and old nets behind the house."
            }
            Action::Take(i) => {
                if s.loads & (1 << i) != 0 {
                    return Err("Already collected".into());
                }
                s.loads |= 1 << i;
                self.pay_marine(if i == 2 { [0, 0, 8, 0] } else { [5, 0, 0, 0] }, true);
                if i == 2 {
                    "Salvaged 8 fibre from the old nets"
                } else {
                    "Collected 5 driftwood logs"
                }
            }
            Action::Inspect => {
                if self.bp_active().is_some() {
                    return Err("Finish or cancel your current plan first".into());
                }
                s.preview = true;
                self.equip_hammer(c);
                "Use the hammer here to fit the panel. Lift it again to dive through."
            }
            Action::Fit => {
                self.panel_check(c)?;
                furnish::append(&[shore::panel()])?;
                self.pay_marine(furnish::spec(494).cost, false);
                s.preview = false;
                sound = 7;
                "Fitted the pine floor. Look down from the adjoining deck to lift it."
            }
            Action::Lift => {
                if (c.eye - shore::BAY).with_y(0.).abs().max_element() < 1.86 {
                    return Err("Step off the panel before lifting it".into());
                }
                let t = shore::tile().ok_or("The pier is already open")?;
                furnish::remove(t)?;
                self.pay_marine(furnish::spec(t.k).cost, true);
                s.preview = false;
                sound = 8;
                "Recovered 3 logs. Follow the line down to the ring."
            }
            Action::Turn(i) => {
                if s.turn(i) {
                    self.skills.prisms = self.skills.prisms.saturating_add(1);
                    "The channels run together. A deep prism comes free."
                } else {
                    sound = 7;
                    if s.bearing[i] == shore::STOPS[i] {
                        "The bubbling stops here. Try the other handle."
                    } else {
                        "The joint leaks. Follow the bubbles to the open seam."
                    }
                }
            }
            Action::Remember => "The chamber is quiet. Nothing else comes loose.",
        };
        shore::store(s);
        self.bag.invalidate();
        self.rebuild = matches!(act, Action::Fit | Action::Lift) || self.rebuild;
        self.sound = match act {
            Action::Wake => 18,
            Action::Turn(_) if s.claimed => 21,
            Action::Turn(i) if s.bearing[i] == shore::STOPS[i] => 20,
            Action::Turn(_) => 19,
            Action::Talk | Action::Stay | Action::Note | Action::Remember => 0,
            _ => sound,
        };
        Ok(note.into())
    }
}
