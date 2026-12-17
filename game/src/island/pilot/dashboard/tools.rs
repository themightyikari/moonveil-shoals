//! Tool selection and placement are separate from opening a menu or moving its cursor.
use super::*;

#[derive(Default)]
pub(in crate::island::pilot) struct ToolState {
    pub(super) entry_turn: u8,
    pub(in crate::island::pilot) cursor: Option<usize>,
    return_to: Option<(usize, u8, u8, Option<f32>)>,
    removal: Option<Removal>,
}
struct Removal {
    target: (usize, Vec3, bool),
    since: Instant,
    confirm: bool,
    label: String,
    mouse: bool,
}
impl ToolState {
    pub(in crate::island::pilot) fn cancel_removal(&mut self) {
        self.removal = None;
    }
    pub(in crate::island::pilot) fn removing(&self) -> bool {
        self.removal.is_some()
    }
    pub(in crate::island::pilot) fn mouse_hold(&self) -> bool {
        self.removal.as_ref().is_some_and(|v| v.mouse)
    }
}
impl Pilot {
    pub(in crate::island::pilot) fn quick_slot(&self) -> usize {
        if let Some(i) = self.desk.tools.cursor.filter(|_| !self.workshop.open) {
            return homestead::HOT[i];
        }
        if self.workshop.tool == homestead::FIRE {
            return homestead::FIRE;
        }
        homestead::equipment_for(self.workshop.held_tool())
    }
    fn gear_available(&mut self, k: usize) -> bool {
        let sea = &self.workshop.sea;
        let required = if !homestead::hand(k) {
            homestead::HAMMER
        } else {
            homestead::equipment_for(k)
        };
        if let Some(b) = sea.holder(required).or_else(|| sea.holder(k)) {
            self.tell(format!(
                "Retrieve {} from {} #{}",
                workshop::name(required),
                workshop::name(b.k),
                b.id
            ));
            return false;
        }
        true
    }
    pub(in crate::island::pilot) fn equip_from_gear(&mut self, k: usize) {
        if self.workshop.sea.sailing() || self.workshop.recovery.left > 0. || self.book.busy() {
            return;
        }
        if !self.gear_available(k) {
            return;
        }
        self.desk.tools.cursor = None;
        self.desk.tools.return_to = None;
        self.desk.tools.cancel_removal();
        if k == homestead::FIRE {
            self.accept_operation(k);
            return;
        }
        let equip = if k == 37 { garden::TILL } else { k };
        self.build_action(Build::Tool(equip));
        if self.workshop.open && matches!(k, homestead::HAMMER | 35 | 37) {
            self.sheet(Some(Sheet::Plans));
            self.desk.palette_open(equip);
        }
    }
    pub(in crate::island::pilot) fn draw_or_stow_weapon(&mut self) {
        self.desk.tools.cursor = None;
        self.desk.tools.cancel_removal();
        if self.workshop.open && self.workshop.tool == 36 {
            self.build_action(Build::Toggle);
            if let Some((k, turn, snap, level)) = self.desk.tools.return_to.take() {
                self.accept_operation(k);
                if self.workshop.open && self.workshop.tool == k {
                    self.workshop.turn = turn;
                    self.workshop.snap = snap;
                    self.workshop.datum = level;
                }
            }
        } else if self.gear_available(36) {
            self.desk.tools.return_to = self.workshop.open.then_some((
                self.workshop.tool,
                self.workshop.turn,
                self.workshop.snap,
                self.workshop.datum,
            ));
            self.build_action(Build::Tool(36));
        }
    }
    pub(in crate::island::pilot) fn field_menu(&mut self) {
        if let Some(i) = self
            .desk
            .tools
            .cursor
            .take()
            .filter(|_| !self.workshop.open)
        {
            self.equip_from_gear(homestead::HOT[i]);
            return;
        }
        if !self.workshop.open
            || !(homestead::planting(self.workshop.tool)
                || homestead::terrain_mode(self.workshop.tool)
                || !homestead::hand(self.workshop.tool))
        {
            self.equip_from_gear(homestead::HAMMER);
        } else {
            self.sheet(Some(Sheet::Plans));
        }
    }
    pub(in crate::island::pilot) fn accept_operation(&mut self, k: usize) {
        if !self.gear_available(k) {
            return;
        }
        let turn = self.workshop.turn;
        if self.desk.sheet.is_some() {
            self.sheet(None)
        }
        self.desk.tools.cursor = None;
        self.desk.tools.cancel_removal();
        if k != 36 {
            self.desk.tools.return_to = None;
        }
        if !homestead::hand(k) && self.workshop.held_tool() != homestead::HAMMER {
            self.build_action(Build::Tool(homestead::HAMMER));
            if self.workshop.held_tool() != homestead::HAMMER {
                return;
            }
        }
        self.build_action(Build::Tool(k));
        self.workshop.turn = turn;
    }
    pub(in crate::island::pilot) fn cycle_operation(&mut self, dir: i32) {
        let t = self.workshop.tool;
        if self.workshop.open {
            let k = if homestead::terrain_mode(t) {
                Some(next_terrain(t, dir))
            } else if homestead::planting(t) {
                self.desk
                    .palette_recent(t, dir)
                    .or_else(|| Some(if t == garden::TILL { 151 } else { garden::TILL }))
            } else if !homestead::hand(t) {
                self.desk.palette_recent(t, dir)
            } else {
                None
            };
            if let Some(k) = k {
                let snap = self.workshop.snap;
                self.accept_operation(k);
                if self.workshop.tool == k && !homestead::hand(k) && snap <= 4 {
                    self.workshop.snap = snap
                }
                return;
            }
            if !homestead::hand(t) {
                self.tell("Choose another piece in Build to add to recent pieces".into());
                return;
            }
        }
        let slot = self.quick_slot();
        let i = homestead::HOT.iter().position(|&k| k == slot).unwrap_or(0);
        let n = (i as i32 + dir).rem_euclid(homestead::HOT.len() as i32) as usize;
        if self.workshop.open {
            self.equip_from_gear(homestead::HOT[n])
        } else {
            self.desk.tools.cursor = Some(n)
        }
    }
}
fn next_terrain(t: usize, dir: i32) -> usize {
    let modes = super::catalogue::TERRAIN;
    let i = modes.iter().position(|&v| v == t).unwrap_or(0);
    modes[(i as i32 + dir).rem_euclid(modes.len() as i32) as usize]
}

const HOLD: f32 = 0.58;
impl Pilot {
    fn salvage_target(&self) -> Option<((usize, Vec3, bool), String, bool)> {
        let c = self.cam;
        let w = &self.workshop;
        let piece = |k: usize, p: Vec3, bill: String, structural: bool| {
            Some((
                (k, p, true),
                format!("{}    /    Recover {}", workshop::name(k), bill),
                structural,
            ))
        };
        if let Some(v) = furnish::hit(c, 5.8) {
            let k = v.s.k;
            return piece(
                k,
                v.s.p,
                seafaring::bill(furnish::spec(k).cost),
                matches!(k,344..=348|424..=544),
            );
        }
        if let Some(t) = borough::hit(c, 5.8) {
            let k = t.k();
            if !t.owned {
                return Some((
                    (k, t.item.s.p, false),
                    format!("Claim {} first", t.name()),
                    true,
                ));
            }
            return piece(k, t.item.s.p, workshop::blueprints::town_refund(&t), true);
        }
        if let Some(s) = harbor::hit(c, 5.8) {
            return piece(s.k, s.p, seafaring::bill(seafaring::price(s.k)), true);
        }
        if let Some(s) = routes::hit(c, 5.8) {
            return piece(s.k, s.p, stone::charge(s.k), true);
        }
        if let Some(i) = w.garden.focus(c, true) {
            let b = w.garden.beds[i];
            let (logs, stone) = garden::cost(b.k);
            let seed = if (151..=162).contains(&b.k) && b.picked == 0 {
                " + 1 seed"
            } else {
                ""
            };
            return piece(
                b.k,
                b.p,
                format!("{logs} logs + {stone} stone{seed}"),
                false,
            );
        }
        if let Some(i) = w.camp.closest(c, true) {
            let v = w.camp.list[i];
            return piece(v.k + 42, v.p, camp::cost(v.k), matches!(v.k, 20..=23));
        }
        if let Some(i) = w.bag.near(c, true) {
            let (p, forge) = w.bag.sites[i];
            let k = if forge { 40 } else { 39 };
            return piece(k, p, homestead::charge(k), true);
        }
        let (k, p, logs) = construction::salvage_at(c.eye, c.dir())?;
        piece(k, p, format!("{logs} timber"), true)
    }
    pub(in crate::island::pilot) fn removal_input(
        &mut self,
        mouse: bool,
        start: bool,
        confirm: bool,
        now: Instant,
    ) {
        if !self.workshop.open
            || self.workshop.held_tool() != homestead::HAMMER
            || self.desk.sheet.is_some()
            || self.book.busy()
            || self.paused
            || self.menu != Menu::None
            || self.workshop.recovery.left > 0.
        {
            self.desk.tools.cancel_removal();
            return;
        }
        if !start && !self.desk.tools.removing() {
            return;
        }
        let Some((target, label, structural)) = self.salvage_target() else {
            self.desk.tools.cancel_removal();
            if start {
                self.tell("Aim at a piece to dismantle it".into());
            }
            return;
        };
        if start {
            if !target.2 {
                self.tell(label);
                return;
            }
            self.desk.tools.removal = Some(Removal {
                target,
                label,
                since: now,
                confirm: structural,
                mouse,
            });
            return;
        }
        let Some(r) = self.desk.tools.removal.as_ref() else {
            return;
        };
        if r.target != target || mouse != r.mouse {
            self.desk.tools.cancel_removal();
            return;
        }
        if now.saturating_duration_since(r.since).as_secs_f32() >= HOLD && (!r.confirm || confirm) {
            self.desk.tools.cancel_removal();
            self.build_action(Build::Clear);
        }
    }
}
impl Desk {
    pub(in crate::island::pilot) fn removal_hud(&self, ui: &mut Controls, w: f32, h: f32) {
        let Some(r) = &self.tools.removal else { return };
        let f = (r.since.elapsed().as_secs_f32() / HOLD).min(1.);
        let x = (w - 496.) * 0.5;
        let y = h * 0.55;
        inventory::panel(ui, x, y, 496., 81.);
        inventory::fit(ui, x + 15., y + 9., 466., 16., true, LIGHT, &r.label);
        let msg = if f < 1. {
            "Hold to dismantle     /     Release to cancel"
        } else if r.mouse {
            "Keep holding and press Enter to confirm"
        } else {
            "Keep holding and press A to confirm"
        };
        inventory::fit(ui, x + 15., y + 36., 466., 15., true, GOLD, msg);
        let s = ui.s;
        ui.p.rect(
            (x + 15.) * s,
            (y + 64.) * s,
            466. * s,
            4. * s,
            1.,
            rgba(0x25160f, 1.),
        );
        ui.p.rect(
            (x + 15.) * s,
            (y + 64.) * s,
            466. * f * s,
            4. * s,
            1.,
            rgba(0xf0ac65, 1.),
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn terrain_switches_are_reversible() {
        assert_eq!(next_terrain(2, -1), 1);
        for t in [1, 2, 3, 35, garden::GRADE, garden::PATH] {
            assert_eq!(next_terrain(next_terrain(t, 1), -1), t);
            assert!(homestead::hand(t));
        }
        assert_eq!(PACK, homestead::HOT);
    }
}
