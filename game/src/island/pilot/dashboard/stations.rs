//! The floor station shares the inventory's pause and input handling. A tab
//! plus a local row resolves to one saved recipe ID, regardless of viewpoint.
use super::*;
use inventory::{fit, panel, row, slot};
use workshop::{progress::recipe, Workshop};

const OVERVIEW: usize = usize::MAX;
const CRAFT: usize = 5;
const UPGRADE: usize = 6;
const STATION: usize = 7;
const MINT: u32 = 0xa6e4bb;
const SHORT: u32 = 0xffac7d;
const DARK: u32 = 0x151517;

pub(in crate::island::pilot) struct View {
    forge: bool,
    from_bag: Option<(usize, usize)>,
    selection: [usize; 3],
    feedback: Option<(usize, &'static str)>,
}

fn rows(forge: bool, tab: usize) -> &'static [usize] {
    match (forge, tab) {
        (false, CRAFT) => &[11, 12, 13],
        (false, UPGRADE) => &[10, 2, 3, 6, 7, 9],
        (false, STATION) => &[OVERVIEW, 1, 5],
        (true, CRAFT) => &[0, 4],
        (true, UPGRADE) => &[8],
        _ => &[OVERVIEW],
    }
}

pub(super) fn craft_recipe(row: usize, work: &Workshop) -> Option<usize> {
    match row {
        1 => Some(10),
        2 => Some(4),
        3 => Some(if work.progress.pick == 0 { 2 } else { 6 }),
        4 => Some(11),
        6 => Some(12),
        8 => Some(13),
        _ => None,
    }
}

fn location(id: usize, forge: bool) -> Option<(usize, usize)> {
    (CRAFT..=STATION).find_map(|tab| {
        rows(forge, tab)
            .iter()
            .position(|&k| k == id)
            .map(|i| (tab, i))
    })
}
fn key(id: usize) -> usize {
    match id {
        0 | 4 => 40,
        2 | 6 => 34,
        3 | 7 | 10 => 0,
        8 => 36,
        11 => 37,
        1 => homestead::HAMMER,
        5 => 26,
        _ => 26,
    }
}
fn rank(w: &Workshop) -> &'static str {
    ["I", "II", "III"][w.progress.level.min(2) as usize]
}
fn station_name(forge: bool) -> &'static str {
    if forge {
        "Forge"
    } else {
        "Workbench"
    }
}
fn button(ui: &mut Controls, x: f32, y: f32, width: f32, title: &str, c: Cmd, active: bool) {
    row(ui, x, y, width, 36., title, Action::Desk(c), active)
}
fn rect(ui: &mut Controls, x: f32, y: f32, w: f32, h: f32, col: u32, alpha: f32) {
    let s = ui.s;
    ui.p.rect(x * s, y * s, w * s, h * s, s, rgba(col, alpha))
}

impl Pilot {
    pub(in crate::island::pilot) fn open_station(&mut self, forge: bool) {
        if self.workshop.sea.sailing() || !self.cam.motion.foot {
            self.tell("Stand beside the station on dry ground".into());
            return;
        }
        if !self.workshop.bag.stations(self.cam.eye)[if forge { 2 } else { 1 }] {
            self.tell(format!(
                "Move closer to the {}",
                if forge { "forge" } else { "workbench" }
            ));
            return;
        }
        let level = self.workshop.progress.level;
        let mut selected = [
            0,
            0,
            if forge {
                0
            } else {
                (level + 1).min(2) as usize
            },
        ];
        let mut tab = if forge || level >= 2 { CRAFT } else { STATION };
        if let Some(id) = self.workshop.progress.pin {
            if let Some((t, i)) = location(id, forge) {
                tab = t;
                selected[t - CRAFT] = i;
            }
        }
        self.open_bag(tab, selected[tab - CRAFT]);
        if self.desk.sheet == Some(Sheet::Bag) {
            self.desk.station = Some(View {
                forge,
                from_bag: None,
                selection: selected,
                feedback: None,
            });
        }
    }

    // Browsing a recipe never charges the player. Only a new confirmation
    // inside a station can commit, after checking reach again.
    pub(super) fn browse_station(&mut self, id: usize) {
        let Some(plan) = recipe(id) else { return };
        let forge = plan.forge;
        if !self.cam.motion.foot
            || !self.workshop.bag.stations(self.cam.eye)[if forge { 2 } else { 1 }]
        {
            self.workshop.bag.notice = format!(
                "Stand by the {} to craft. Press Y to pin.",
                station_name(forge).to_lowercase()
            );
            return;
        }
        let origin = (self.desk.tab, self.desk.focus);
        self.open_station(forge);
        if let Some(v) = self.desk.station.as_mut() {
            v.from_bag = Some(origin);
            if let Some((tab, row)) = location(id, forge) {
                v.selection[tab - CRAFT] = row;
                self.desk.tab = tab;
                self.desk.focus = row;
            }
        }
    }

    pub(in crate::island::pilot) fn pin_recipe(&mut self) -> bool {
        if self.desk.sheet != Some(Sheet::Bag) {
            return false;
        }
        let id = if let Some(v) = &self.desk.station {
            let Some(&selected) = rows(v.forge, self.desk.tab).get(self.desk.focus) else {
                return true;
            };
            selected
        } else if self.desk.tab == 5 {
            self.desk.focus
        } else if self.desk.tab == 1 {
            let Some(id) = craft_recipe(self.desk.focus, &self.workshop) else {
                return false;
            };
            id
        } else {
            return false;
        };
        let Some(plan) = recipe(id) else { return true };
        let w = &mut self.workshop;
        let msg = if w.progress.pin == Some(id) {
            w.progress.pin = None;
            "Removed pin"
        } else if w.finished(id) {
            "Already completed"
        } else {
            w.progress.pin = Some(id);
            "Pinned"
        };
        if let Some(v) = self.desk.station.as_mut() {
            v.feedback = Some((id, msg))
        } else {
            w.bag.notice = format!("{msg}    /    {}", plan.name)
        }
        w.save_at = Some(self.clock + 0.25);
        true
    }

    pub(in crate::island::pilot) fn station_action(&mut self, action: Cmd) -> bool {
        let Some(v) = self.desk.station.as_mut() else {
            return false;
        };
        let list = rows(v.forge, self.desk.tab);
        match action {
            Cmd::Back => {
                if let Some((tab, i)) = v.from_bag {
                    self.open_bag(tab, i)
                } else {
                    self.sheet(None)
                }
            }
            Cmd::PinRecipe => {
                self.pin_recipe();
            }
            Cmd::Tab(i) if (CRAFT..=STATION).contains(&i) => {
                self.desk.station_cycle(i as i32 - self.desk.tab as i32)
            }
            Cmd::Inspect(i) if i < list.len() => {
                self.desk.focus = i;
                v.feedback = None;
            }
            Cmd::Row(i) if i == self.desk.focus && i < list.len() => {
                let id = list[i];
                let Some(plan) = recipe(id) else { return true };
                if plan.forge != v.forge || self.workshop.sea.sailing() || !self.cam.motion.foot {
                    return true;
                }
                let w = &mut self.workshop;
                let near = w.bag.stations(self.cam.eye);
                if w.recipe_block(id, near).is_some() {
                    v.feedback = Some((id, "No materials spent"));
                    return true;
                }
                let note = w.metal(id, self.cam.eye);
                v.feedback = Some((id, note));
                w.sound = 9;
                w.save_at = Some(self.clock + 0.25);
            }
            _ => {}
        }
        true
    }
}

impl Desk {
    pub(super) fn station_size(&self) -> usize {
        self.station
            .as_ref()
            .map_or(1, |v| rows(v.forge, self.tab).len())
    }
    pub(super) fn station_cycle(&mut self, amount: i32) {
        let Some(v) = self.station.as_mut() else {
            return;
        };
        let from = self.tab.saturating_sub(CRAFT).min(2);
        v.selection[from] = self.focus;
        let dest = (from as i32 + amount).rem_euclid(3) as usize;
        self.tab = dest + CRAFT;
        self.focus = v.selection[dest].min(rows(v.forge, self.tab).len() - 1);
        v.feedback = None;
    }

    pub(in crate::island::pilot) fn recipe_hud(
        &self,
        ui: &mut Controls,
        w: f32,
        _h: f32,
        work: &Workshop,
    ) {
        let Some(id) = work.progress.pin else { return };
        let Some(plan) = recipe(id) else { return };
        if work.finished(id)
            || work.controls.lock.is_some()
            || work.bag.sitting.is_some()
            || work.controls.chain > 0
            || work.controls.guarding
            || work.controls.attack > 0.
        {
            return;
        }
        let x = w - 269.;
        // Keep the dropped-pack direction above the pin and the compass below.
        let y = if work
            .controls
            .lens
            .and_then(|c| work.recovery.distance(c))
            .is_some()
        {
            46.
        } else {
            14.
        };
        panel(ui, x, y, 253., 74.);
        fit(
            ui,
            x + 12.,
            y + 4.,
            228.,
            15.,
            true,
            GOLD,
            &format!("{}    /    {}", station_name(plan.forge), plan.name),
        );
        for (i, &(item, n)) in plan.cost.iter().enumerate() {
            let have = item.count(work);
            let dx = x + 12. + 116. * (i % 2) as f32;
            let dy = y + 27. + 21. * (i / 2) as f32;
            fit(
                ui,
                dx,
                dy,
                109.,
                14.,
                true,
                if have >= n { MINT } else { LIGHT },
                &format!("{}  {} / {}", item.label(), have, n),
            );
        }
    }

    pub(super) fn bench_preview(
        &self,
        ui: &mut Controls,
        x: f32,
        y: f32,
        work: &Workshop,
        eye: Vec3,
        pad: bool,
    ) {
        let id = if self.tab == 1 {
            let Some(id) = craft_recipe(self.focus, work) else {
                return;
            };
            id
        } else {
            self.focus
        };
        let Some(plan) = recipe(id) else { return };
        let near = work.bag.stations(eye);
        let reachable = near[if plan.forge { 2 } else { 1 }];
        detail(ui, x, y, work, near, id);
        let pin = if work.progress.pin == Some(id) {
            "Y    Unpin"
        } else {
            "Y    Pin"
        };
        if !work.finished(id) || work.progress.pin == Some(id) {
            button(ui, x, y + 291., 173., pin, Cmd::PinRecipe, false);
        }
        let key = if pad { "A" } else { "Enter" };
        if reachable {
            let action = format!("{}    Open {}", key, station_name(plan.forge));
            button(
                ui,
                x + 183.,
                y + 291.,
                311.,
                &action,
                Cmd::Row(self.focus),
                true,
            )
        } else {
            fit(
                ui,
                x + 196.,
                y + 299.,
                290.,
                15.,
                true,
                MUTED,
                &format!("{} is out of reach", station_name(plan.forge)),
            )
        }
    }

    pub(super) fn station_draw(
        &self,
        ui: &mut Controls,
        x: f32,
        y: f32,
        work: &Workshop,
        eye: Vec3,
        pad: bool,
    ) {
        let Some(view) = &self.station else { return };
        let forge = view.forge;
        let near = work.bag.stations(eye);
        let choices = rows(forge, self.tab);
        panel(ui, x, y, 838., 524.);
        let station = station_name(forge);
        glyph(ui, x + 44., y + 35., if forge { 40 } else { 26 }, GOLD);
        ui.label(x + 74., y + 16., 26., true, LIGHT, station);
        fit(
            ui,
            x + 263.,
            y + 23.,
            382.,
            16.,
            true,
            GOLD,
            &format!(
                "Bench {}      /      {} charcoal      {} iron",
                rank(work),
                work.bag.coal,
                work.bag.ingots
            ),
        );
        button(
            ui,
            x + 682.,
            y + 16.,
            132.,
            if pad { "B    Back" } else { "Esc    Back" },
            Cmd::Back,
            false,
        );
        for (i, label) in ["Craft", "Upgrade", "Station"].into_iter().enumerate() {
            let left = x + 24. + i as f32 * 265.;
            button(
                ui,
                left,
                y + 64.,
                260.,
                label,
                Cmd::Tab(CRAFT + i),
                self.tab == CRAFT + i,
            );
            if self.tab == CRAFT + i {
                rect(ui, left + 20., y + 99., 220., 2., GOLD, 1.)
            }
        }
        let id = choices[self.focus.min(choices.len() - 1)];
        for (i, &item) in choices.iter().enumerate() {
            let left = x + 24.;
            let top = y + 120. + i as f32 * 49.;
            let active = self.focus == i;
            slot(
                ui,
                left,
                top,
                262.,
                44.,
                Action::Desk(Cmd::Inspect(i)),
                active,
            );
            let title = recipe(item).map_or("Station guide", |p| p.name);
            let color = if active { GOLD } else { LIGHT };
            icon(ui, left + 26., top + 22., item, color, forge);
            let tag = if item == OVERVIEW {
                ""
            } else if work.finished(item) {
                "Done"
            } else if work.progress.pin == Some(item) {
                "Pin"
            } else if work.recipe_block(item, near).is_none() {
                "Ready"
            } else {
                ""
            };
            fit(ui, left + 53., top + 12., 149., 15., true, color, title);
            fit(
                ui,
                left + 207.,
                top + 14.,
                46.,
                12.,
                true,
                if tag == "Ready" { MINT } else { MUTED },
                tag,
            );
        }
        let right = x + 313.;
        if id == OVERVIEW {
            overview(ui, right, y + 120., work, forge, eye);
        } else {
            detail(ui, right, y + 116., work, near, id);
            if let Some((_, note)) = view.feedback.filter(|&(current, _)| current == id) {
                fit(ui, right, y + 409., 492., 15., true, SEA, note);
            }
            let pin = if work.progress.pin == Some(id) {
                "Y    Unpin"
            } else {
                "Y    Pin recipe"
            };
            if !work.finished(id) || work.progress.pin == Some(id) {
                button(ui, right, y + 431., 179., pin, Cmd::PinRecipe, false)
            }
            let key = if pad { "A" } else { "Enter" };
            let verb = match self.tab {
                STATION => "Install",
                UPGRADE => "Upgrade",
                _ if forge => "Smelt",
                _ if id == 12 => "Apply",
                _ => "Craft",
            };
            let title = if work.finished(id) {
                "Completed".into()
            } else {
                format!("{key}    {verb}")
            };
            button(
                ui,
                right + 191.,
                y + 431.,
                305.,
                &title,
                Cmd::Row(self.focus),
                work.recipe_block(id, near).is_none(),
            );
        }
        let tip = if forge {
            "Forge reach    4.45 m"
        } else {
            "Craft    4.3 m       Build    16 m"
        };
        let next = match work.progress.level {
            0 => "Next    /    Tool rack",
            1 => "Next    /    Bellows",
            _ => "Bench III learned",
        };
        fit(ui, x + 26., y + 421., 260., 14., true, GOLD, next);
        fit(ui, x + 26., y + 444., 260., 14., false, MUTED, tip);
        rect(ui, x + 24., y + 476., 790., 1., GOLD, 0.42);
        let hint = if pad {
            "LB / RB    Tabs        D-pad    Choose        A    Confirm        Y    Pin        B    Back"
        } else {
            "Q / E    Tabs        Arrows    Choose        Enter    Confirm        Y    Pin        Esc    Back"
        };
        fit(ui, x + 26., y + 487., 784., 15., true, LIGHT, hint);
    }
}

// Copper and iron ingots, worked hide and a wrapped dressing are drawn with
// the same small cutout primitives as the equipment strip.
fn icon(ui: &mut Controls, x: f32, y: f32, id: usize, color: u32, forge: bool) {
    match id {
        OVERVIEW => glyph(ui, x, y, if forge { 40 } else { 26 }, color),
        0 | 4 => {
            let mut p = cutout(ui, x, y, 1.);
            let (face, top, edge) = if id == 0 {
                (0xc7754c, 0xffc187, 0x99452e)
            } else {
                (0x8998a7, 0xd8eced, 0x596879)
            };
            p(
                edge,
                &[(-18, 2), (3, 9), (18, 1), (18, 7), (3, 14), (-18, 7)],
            );
            p(face, &[(-18, 2), (-14, -5), (4, 0), (3, 9)]);
            p(top, &[(-14, -5), (0, -10), (14, -5), (4, 0)]);
            p(edge, &[(4, 0), (14, -5), (18, 1), (3, 9)]);
        }
        9 | 13 => {
            let mut p = cutout(ui, x, y, 1.);
            p(
                0x944b2c,
                &[
                    (-16, -10),
                    (-5, -15),
                    (0, -10),
                    (6, -15),
                    (16, -10),
                    (12, -2),
                    (14, 14),
                    (-14, 14),
                    (-12, -2),
                ],
            );
            p(
                if id == 13 { 0xdf9d58 } else { 0xa6b6bd },
                &[
                    (-16, -10),
                    (-5, -15),
                    (0, -10),
                    (6, -15),
                    (16, -10),
                    (12, -2),
                    (0, 0),
                    (-12, -2),
                ],
            );
            p(GOLD, &[(-3, -3), (0, -6), (3, -3), (0, 1)]);
        }
        12 => {
            let mut p = cutout(ui, x, y, 1.);
            p(0xcd9a6a, &[(-15, 3), (4, -13), (15, -4), (-5, 14)]);
            p(0xf6e4c0, &[(-8, -3), (-1, -8), (9, 1), (2, 8)]);
            p(
                0xac5132,
                &[
                    (-5, -1),
                    (-1, -1),
                    (-1, -4),
                    (2, -4),
                    (2, -1),
                    (5, -1),
                    (5, 2),
                    (2, 2),
                    (2, 5),
                    (-1, 5),
                    (-1, 2),
                    (-5, 2),
                ],
            );
        }
        _ => glyph(ui, x, y, key(id), color),
    }
}

fn detail(ui: &mut Controls, x: f32, y: f32, w: &Workshop, near: [bool; 3], id: usize) {
    let Some(plan) = recipe(id) else { return };
    let reachable = near[if plan.forge { 2 } else { 1 }];
    fit(ui, x, y, 287., 23., true, LIGHT, plan.name);
    let tier = match plan.tier {
        2 => "II",
        3 => "III",
        _ => "I",
    };
    fit(
        ui,
        x + 298.,
        y + 7.,
        193.,
        14.,
        true,
        if reachable { MINT } else { SHORT },
        &match (plan.forge, plan.tier) {
            (false, _) => format!("Workbench   /   Tier {tier}"),
            (true, 1) => "Forge".into(),
            (true, _) => format!("Forge   /   Bench {tier} learned"),
        },
    );
    fit(ui, x, y + 34., 490., 16., false, MUTED, plan.effect);
    rect(ui, x, y + 65., 496., 27., 0x53351e, 0.7);
    ui.label(x + 8., y + 68., 14., true, GOLD, "Material");
    ui.label(x + 126., y + 68., 14., true, GOLD, "Have / Need");
    ui.label(x + 235., y + 68., 14., true, GOLD, "Where to find it");
    for (i, &(item, n)) in plan.cost.iter().enumerate() {
        let top = y + 95. + i as f32 * 38.;
        let current = item.count(w);
        let tint = if current >= n { MINT } else { SHORT };
        rect(ui, x, top, 496., 35., DARK, 0.63);
        fit(ui, x + 8., top + 7., 112., 15., true, LIGHT, item.label());
        fit(
            ui,
            x + 126.,
            top + 4.,
            95.,
            15.,
            true,
            tint,
            &format!("{current} / {n}"),
        );
        rect(ui, x + 126., top + 26., 86., 3., 0x574437, 1.);
        if current > 0 {
            rect(
                ui,
                x + 126.,
                top + 26.,
                86. * current.min(n) as f32 / n as f32,
                3.,
                tint,
                1.,
            )
        }
        fit(
            ui,
            x + 235.,
            top + 7.,
            254.,
            14.,
            false,
            if current >= n { MUTED } else { LIGHT },
            item.source(),
        );
    }
    let gate = w.recipe_block(id, near);
    let status = if w.finished(id) {
        "Completed"
    } else {
        gate.unwrap_or("Ready to make")
    };
    let tint = if gate.is_none() || w.finished(id) {
        MINT
    } else {
        SHORT
    };
    fit(ui, x, y + 254., 492., 16., true, tint, status);
}

fn overview(ui: &mut Controls, x: f32, y: f32, w: &Workshop, forge: bool, eye: Vec3) {
    let title = if forge {
        "Smelting and silverwork"
    } else {
        "Shared workbench upgrades"
    };
    fit(ui, x, y, 490., 23., true, GOLD, title);
    let info = if forge {
        [
            (
                "Fuel",
                "Burn a log at a campfire for two pieces of charcoal.",
            ),
            ("Copper", "Mine green malachite veins with your first pick."),
            ("Iron", "Upgrade to a bronze pick to mine red hematite."),
            (
                "Silver",
                "Take an iron pick into the hills. Upgrade at Bench III.",
            ),
        ]
    } else {
        [
            (
                "Tool rack",
                "Learn joinery and bronze tools at all workbenches.",
            ),
            ("Bellows", "Unlock iron tools, advanced walls and roofs."),
            ("Tools", "Upgrade the bronze tool before moving to iron."),
            (
                "Safety",
                "Aiming at a station will take priority over loose loot.",
            ),
        ]
    };
    for (i, (heading, description)) in info.iter().enumerate() {
        let top = y + 43. + i as f32 * 57.;
        rect(ui, x, top, 496., 53., DARK, 0.68);
        fit(ui, x + 10., top + 4., 466., 15., true, GOLD, heading);
        fit(ui, x + 10., top + 25., 466., 15., false, LIGHT, description);
    }
    let reach = if forge {
        "Forge reach    4.45 m"
    } else {
        "Crafting    4.3 m       Building    16 m"
    };
    fit(ui, x, y + 285., 490., 16., true, MINT, reach);
    fit(
        ui,
        x,
        y + 314.,
        490.,
        14.,
        false,
        MUTED,
        &format!(
            "Comfort {}      /      Rested {} seconds",
            w.comfort(eye),
            w.progress.rested as u32
        ),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use workshop::progress::PLANS;
    #[test]
    fn station_catalogue_covers_recipes_once_in_the_right_place() {
        let mut ids = vec![];
        for forge in [false, true] {
            for tab in CRAFT..=STATION {
                assert!(!rows(forge, tab).is_empty());
                for (index, &id) in rows(forge, tab).iter().enumerate() {
                    if id == OVERVIEW {
                        continue;
                    }
                    let plan = recipe(id).expect("unknown station recipe");
                    assert_eq!(forge, plan.forge);
                    assert_eq!(location(id, forge), Some((tab, index)));
                    assert_eq!(location(id, !forge), None);
                    ids.push(id);
                }
            }
        }
        ids.sort_unstable();
        assert_eq!(ids, (0..14).collect::<Vec<_>>());
        assert_eq!(PLANS.iter().filter(|r| r.forge).count(), 3);
    }
    #[test]
    fn station_tabs_remember_their_row_and_wrap() {
        let mut d = Desk::default();
        d.sheet = Some(Sheet::Bag);
        d.tab = STATION;
        d.focus = 1;
        d.station = Some(View {
            forge: false,
            from_bag: None,
            selection: [0, 0, 1],
            feedback: None,
        });
        d.cycle(1);
        assert_eq!((d.tab, d.focus), (CRAFT, 0));
        d.move_by(0, -1);
        assert_eq!(d.focus, 2);
        d.move_by(1, 0);
        assert_eq!(d.tab, UPGRADE);
        d.cycle(1);
        assert_eq!((d.tab, d.focus), (STATION, 1));
        d.cycle(1);
        assert_eq!((d.tab, d.focus), (CRAFT, 2));
        d.cycle(-1);
        assert_eq!((d.tab, d.focus), (STATION, 1));
    }

    #[test]
    fn station_costs_fit_details_at_720p_and_stock_is_safe_to_preview() {
        let mut painter = Painter::new();
        let mut hits = Vec::new();
        let mut w = Workshop::default();
        w.timber = 123_456;
        w.bones = 1;
        let scale = 1280. / 1180.;
        for id in 0..14 {
            painter.begin();
            let mut ui = Controls {
                p: &mut painter,
                hits: &mut hits,
                s: scale,
                mouse: Vec2::splat(-1.),
            };
            detail(&mut ui, 2., 3., &w, [false, true, true], id);
            assert!(
                painter
                    .verts
                    .iter()
                    .filter(|v| v.par[0] == 1.)
                    .all(|v| { v.pos[0] < 501. * scale && v.pos[1] < 285. * scale }),
                "recipe {id} overflows the detail pane"
            );
        }
        assert_eq!((w.timber, w.bones), (123_456, 1));
    }
}
