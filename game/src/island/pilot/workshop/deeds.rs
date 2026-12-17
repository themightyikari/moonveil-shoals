use super::*;
use furnish::Mode;
impl Pilot {
    pub(in crate::island::pilot) fn visit_town(&mut self) {
        if self.workshop.sea.sailing() {
            return;
        }
        let n = terrain::districts()
            .into_iter()
            .find(|d| d.distance(self.cam.eye) < 5.)
            .map_or(0, |d| (d.kind + 1) % 3);
        if let Some((cam, label)) = borough::district_visit(self.cam, n) {
            self.travel(cam);
            self.workshop.controls = Default::default();
            self.workshop.bag.sitting = None;
            self.workshop.open = false;
            self.tell(format!("{label}   /   Aim at property signs to buy"))
        }
    }
    pub(super) fn local_action(&self) -> Option<(borough::Target, String)> {
        let t = borough::hit(self.cam, 4.3)?;
        let note = match t.k() {
            k if k>=furnish::BREW && k<=furnish::LAPIDARY=>craft_name(k)?,
            361 if t.owned=>"Open blanket chest".into(),
            548 if t.owned=>"Inspect armour and weapons".into(),
            357 | 62..=65 => borough::bed_hint(t.item.s.p),
            26 => "Use workbench".into(),
            39 => "Rest by the fire and save".into(),
            40 => "Use forge".into(),
            42..=51 if t.owned => format!("Open {}", name(t.k())),
            151..=162 if t.owned => format!("Harvest {}", name(t.k())),
            347 if t.owned => "Bake a loaf from garden produce".into(),
            352 | 415 if t.owned => "Cook one portion of raw meat".into(),
            _ if t.mode() == Some(Mode::Door) => if t.item.open {
                "Close door"
            } else {
                "Open door"
            }
            .into(),
            _ if t.mode() == Some(Mode::Sign) && t.owned => {
                format!("Edit sign   /   {}", t.item.text)
            }
            _ if t.deed() => t.prompt(),
            _ => return None,
        };
        Some((t, note))
    }
    pub(super) fn use_property(&mut self, t: borough::Target) {
        let p = t.item.s.p;
        let c = self.cam;
        let w = &mut self.workshop;
        let result = match t.k() {
            k if k>=furnish::BREW && k<=furnish::LAPIDARY=>return self.craft_at(k),
            361 if t.owned=>return self.station(camp::Focus::Store(t.key,7)),
            548 if t.owned=>{w.arms.page=0;return self.open_bag(7,6)},
            357 | 62..=65 => return self.station(camp::Focus::Sleep(p)),
            42..=51 if t.owned => return self.station(camp::Focus::Store(t.key, t.k() - 42)),
            26 | 40 => return self.open_bag(5, usize::from(t.k() == 26)),
            39 => {
                if !c.motion.foot || p.distance(c.eye) > 3.8 {
                    return self.tell("Stand closer on dry ground".into());
                }
                w.camp.refuge = Some(c.eye);
                w.bag.sitting = Some(p);
                self.book.current.drift = false;
                self.vel = Vec3::ZERO;
                self.save_now();
                return;
            }
            151..=162 if t.owned => t.harvest(w.bag.day).map(|_| {
                w.garden.food += 1;
                w.garden.seeds += 1;
                "Harvested food and seed".into()
            }),
            347 if t.owned => {
                if w.garden.food == 0 {
                    Err("Bring garden produce".into())
                } else if !borough::near(352, p, 5.) && !borough::near(39, p, 8.) {
                    Err("Restore the bakery fire or range first".into())
                } else {
                    w.garden.food -= 1;
                    w.garden.meals += 1;
                    Ok("Baked bread   /   +1 hearty meal".into())
                }
            }
            352 | 415 if t.owned => {
                if w.herd.meat == 0 {
                    Err("Bring raw meat to cook".into())
                } else {
                    w.herd.meat -= 1;
                    w.camp.meals[0] += 1;
                    Ok("Cooked one roast".into())
                }
            }
            _ if t.mode() == Some(Mode::Door) => t.toggle(c.eye),
            _ if t.mode() == Some(Mode::Sign) && t.owned => {
                return self.start_lettering(Some(t.item.s), t.item.text)
            }
            _ if t.deed() => {
                let mut money = w.progress.coins;
                let note = t.buy(c.t, &mut money, |id| w.progress.pending(id));
                w.progress.coins = money;
                note
            }
            _ => return,
        };
        if result.is_ok() {
            w.save_at = Some(self.clock + 0.25);
            w.bag.invalidate()
        }
        self.tell(result.unwrap_or_else(|e| e));
    }
}
