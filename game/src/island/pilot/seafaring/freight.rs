use super::*;
use dashboard::Sheet;

pub(in crate::island::pilot) const ROUTES: [&str; 11] = [
    "Take the cutter",
    "Open cargo hold",
    "Select next boat",
    "Return to selected boat",
    "Boatyard",
    "Boats",
    "Piers and moorings",
    "Loading gear",
    "Channel markers",
    "Signals and charts",
    "Fishing gear",
];

impl Pilot {
    pub(in crate::island::pilot) fn cargo_open(&mut self) {
        let w = &mut self.workshop;
        if let Some(id) = w.sea.alongside(self.cam.eye) {
            w.sea.selected = Some(id);
            w.bag.notice.clear();
            self.sheet(Some(Sheet::Cargo));
        } else {
            w.bag.notice = "Move alongside a boat first.".into();
        }
    }
    fn move_freight(&mut self, i: usize, tab: usize) -> Result<String, &'static str> {
        let w = &mut self.workshop;
        let id = w.sea.selected.ok_or("Choose a boat first")?;
        if w.sea.alongside(self.cam.eye) != Some(id) {
            return Err("Move closer to this boat");
        }
        let b = *w.sea.fleet.get(id).ok_or("Boat unavailable")?;
        if tab == 2 {
            let k = *TOOLS.get(i).ok_or("Choose a tool")?;
            let label = workshop::name(k);
            if b.tool == Some(k) {
                w.sea.fleet.get_mut(id).unwrap().tool = None;
                return Ok(format!("{label} returned to your pack"));
            }
            if w.sea.holder(k).is_some() {
                return Err("That tool is aboard another boat");
            }
            if b.tool.is_some() {
                return Err("Retrieve the tool in the rack first");
            }
            w.sea.fleet.can_add(id, 1, self.cam)?;
            if w.tool == k {
                w.open = false;
                w.choose(5, self.cam);
            }
            w.sea.fleet.get_mut(id).unwrap().tool = Some(k);
            return Ok(format!("{label} stowed. Retrieve it here to use it again."));
        }
        let mut pack = w.stock();
        let available = if tab == 0 {
            pack[i].min(b.capacity().saturating_sub(b.load()))
        } else {
            b.cargo[i]
        };
        if tab == 0 && b.load() >= b.capacity() {
            return Err("The hold is full");
        }
        if available == 0 {
            return Err(if tab == 0 {
                "None in the pack"
            } else {
                "None in the hold"
            });
        }
        let lift = if harbor::nearest(b.p, 275, 10.).is_some() {
            10
        } else if harbor::nearest(b.p, 274, 10.).is_some() {
            5
        } else {
            1
        };
        let mut n = available.min(lift);
        if tab == 0 {
            while n > 1 && w.sea.fleet.can_add(id, n, self.cam).is_err() {
                n -= 1
            }
            w.sea.fleet.can_add(id, n, self.cam)?;
            pack[i] -= n;
            w.sea.fleet.get_mut(id).unwrap().cargo[i] += n;
        } else {
            pack[i] = pack[i].checked_add(n).ok_or("Pack is full")?;
            w.sea.fleet.get_mut(id).unwrap().cargo[i] -= n;
        }
        w.apply_stock(pack);
        Ok(format!(
            "{}  {}  {}",
            if tab == 0 { "Loaded" } else { "Unloaded" },
            n,
            camp::STOCK[i]
        ))
    }
    pub(in crate::island::pilot) fn cargo_transfer(&mut self, i: usize, tab: usize) {
        let msg = match self.move_freight(i, tab) {
            Err(e) => e.into(),
            Ok(m) => {
                self.workshop.save_at = Some(self.clock + 0.25);
                self.workshop.sound = 9;
                m
            }
        };
        self.workshop.bag.notice = msg;
    }
    pub(in crate::island::pilot) fn sailing_choice(&mut self, i: usize) {
        self.workshop.bag.notice.clear();
        let sea = &mut self.workshop.sea;
        match i {
            0 => {
                if let Some((to, _)) = sea.cutter_course() {
                    sea.destination = Some(to);
                    self.workshop.save_at = Some(self.clock + 0.4);
                    self.sheet(None);
                } else if let Err(e) = self.first_voyage() {
                    self.workshop.bag.notice = e.into()
                }
            }
            1 => self.cargo_open(),
            2 => {
                let fleet = &sea.fleet.boats;
                if fleet.is_empty() {
                    self.workshop.bag.notice = "Launch a boat first.".into();
                    return;
                }
                let idx = fleet
                    .iter()
                    .position(|b| Some(b.id) == sea.selected)
                    .map(|i| (i + 1) % fleet.len())
                    .unwrap_or(0);
                sea.selected = Some(fleet[idx].id);
                self.workshop.bag.notice =
                    format!("Selected {} #{}", name(fleet[idx].k), fleet[idx].id)
            }
            3 => {
                let Some(id) = sea.selected.or_else(|| sea.vessel().map(|b| b.id)) else {
                    self.workshop.bag.notice = "Launch a boat first.".into();
                    return;
                };
                if let Err(e) = self.take_helm(id, true) {
                    self.workshop.bag.notice = e.into()
                }
            }
            4..=10 => {
                if sea.sailing() {
                    self.workshop.bag.notice = "Leave the helm before building.".into();
                    return;
                }
                self.sheet(None);
                if !self.workshop.open {
                    self.build_action(Build::Toggle)
                }
                self.sheet(Some(Sheet::Plans));
                self.desk.palette_tab(35 + i - 4);
                self.desk.focus = 0;
            }
            _ => {}
        }
    }
}
