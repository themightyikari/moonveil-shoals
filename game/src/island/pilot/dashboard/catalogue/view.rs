use super::*;
use icons::icon;
use inventory::{fit, panel, row, slot};

const BRASS: u32 = 0xc8a563;
const HERB: u32 = 0xaedb97;

fn paint(ui: &mut Controls, x: f32, y: f32, w: f32, h: f32, c: u32, a: f32) {
    let s = ui.s;
    ui.p.rect(x * s, y * s, w * s, h * s, 1. * s, rgba(c, a))
}
fn event(e: Event) -> Action {
    Action::Desk(Cmd::Palette(e))
}
fn centered(ui: &mut Controls, x: f32, y: f32, w: f32, size: f32, col: u32, text: &str) {
    let width = ui.p.measure(size * ui.s, true, text) / ui.s;
    ui.label(
        x + (w - width).max(0.) * 0.5,
        y,
        size * (w / width.max(1.)).min(1.),
        true,
        col,
        text,
    )
}
fn help_text(ui: &mut Controls, x: f32, y: f32, w: f32, text: &str) {
    let mut line = String::new();
    let mut y = y;
    let mut rows = 0;
    for t in text.split_whitespace() {
        if rows < 2 && ui.p.measure(14. * ui.s, false, &format!("{line} {t}")) > w * ui.s {
            ui.label(x, y, 14., false, LIGHT, &line);
            line.clear();
            y += 18.;
            rows += 1;
        }
        if !line.is_empty() {
            line.push(' ')
        }
        line.push_str(t);
    }
    fit(ui, x, y, w, 14., false, LIGHT, &line);
}

fn cost(id: usize, eye: Vec3) -> String {
    match id {
        1 => "Shovel".into(),
        2 | 3 | 35 | garden::GRADE | garden::PATH => "Hoe".into(),
        garden::TILL => "Cultivator".into(),
        254..BOOK => seafaring::bill(seafaring::price_here(id, eye)),
        _ => homestead::charge(id),
    }
}
fn stock(work: &workshop::Workshop, id: usize, eye: Vec3, pad: bool) -> (String, u32) {
    if TERRAIN.contains(&id) {
        let guidance = if id == 1 {
            "Soft ground only     /     Switch to pickaxe for rock"
        } else if pad {
            "D-pad left / right changes the action after selection"
        } else {
            "Select a terrain action, then aim at the ground"
        };
        return (guidance.into(), HERB);
    }
    if id == garden::TILL {
        return (
            format!(
                "Planting seeds  {}      Grass  {}      Tree  {}      Water  {}",
                work.garden.seeds, work.bag.grass, work.bag.seeds, work.garden.flask
            ),
            HERB,
        );
    }
    let mut parts = Vec::with_capacity(4);
    let mut missing = false;
    let mut show = |name: &str, owned: u32, target: u32| {
        if target > 0 {
            parts.push(format!("{name}  {owned}/{target}"));
            missing |= owned < target;
        }
    };
    let stock = work.stock();
    match id {
        37 => show("Grass seed", stock[2], 1),
        38 => show("Tree seed", stock[3], 1),
        151..=162 => show(
            "Planting seeds",
            work.garden.seeds,
            work.row_count.clamp(1, 3) as u32,
        ),
        205..=253 => {
            let [basalt, ashlar, brick, fittings] = work.stone.goods;
            let have = [stock[0], stock[1], basalt, ashlar, brick, fittings];
            let names = ["Logs", "Stone", "Basalt", "Ashlar", "Brick", "Fittings"];
            for (i, n) in stone::inputs(id).into_iter().enumerate() {
                show(names[i], have[i], n)
            }
        }
        254..BOOK => {
            let cost = seafaring::price_here(id, eye);
            for (i, (name, slot)) in [("Logs", 0), ("Stone", 1), ("Fibre", 10), ("Iron", 5)]
                .into_iter()
                .enumerate()
            {
                show(name, stock[slot], cost[i]);
            }
        }
        _ => {
            let (wood, rock) = homestead::cost(id);
            show("Logs", stock[0], wood);
            show("Stone", stock[1], rock);
            if (42..=79).contains(&id) {
                let (slot, n) = camp::extra(id - 42);
                show(
                    match slot {
                        7 => "Hide",
                        11 => "Resin",
                        _ => "Fibre",
                    },
                    stock[slot],
                    n,
                )
            }
        }
    }
    (
        format!(
            "{}     {}",
            if missing { "Need more" } else { "In pack" },
            parts.join("    ")
        ),
        if missing { 0xffac7d } else { HERB },
    )
}
fn detail(id: usize) -> &'static str {
    match id {
        1=>"Scoop soil from the bank with your shovel. Bedrock needs a pickaxe.",
        35=>"Clear grass and undergrowth with the hoe. Use the cultivator to sow new grass.",
        151..=153|157|160|161=>"Till dry soil first. Each plot uses one planting seed. Leave room beside neighbouring plants.",
        _=>workshop::help(id),
    }
}
fn draw_pin(ui: &mut Controls, x: f32, y: f32) {
    let mut p = cutout(ui, x, y, 0.78);
    p(
        0xffcc66,
        &[
            (0, -8),
            (2, -3),
            (8, -3),
            (4, 1),
            (5, 7),
            (0, 4),
            (-5, 7),
            (-4, 1),
            (-8, -3),
            (-2, -3),
        ],
    );
}
impl Desk {
    pub(in crate::island::pilot::dashboard) fn plans(
        &self,
        ui: &mut Controls,
        w: f32,
        h: f32,
        work: &workshop::Workshop,
        pad: bool,
        eye: Vec3,
    ) {
        if self.catalogue.picker != Picker::Closed {
            self.pick_menu(ui, w, h, pad);
            return;
        }
        if self.tab == BOOK_TAB {
            self.drawings(ui, w, h, work, pad);
            return;
        }
        let rows = self.catalogue.visible(self.tab);
        let full = 456f32.min(w * 0.5 - 18.);
        let x = w - full - 14.;
        let wide = full - 28.;
        let tab = self.tab;
        let sec = section(tab);
        let title = title(tab);
        let start = self.focus / LIMIT * LIMIT;
        let count = rows.len().saturating_sub(start).min(LIMIT);
        let cells = count.div_ceil(2).max(2);
        let fh = cells as f32 * 57.;
        let height = fh + 279.;
        let y = (h - height) * 0.5;
        let id = self.palette_plan();
        let tag = if gardening(id) {
            "Cultivator"
        } else if TERRAIN.contains(&id) {
            "Hoe"
        } else {
            "Hammer"
        };
        panel(ui, x, y, full, height);
        fit(
            ui,
            x + 16.,
            y + 11.,
            wide - 194.,
            14.,
            true,
            BRASS,
            &format!("{}    /    {}", tag, SECTIONS[sec].0),
        );
        fit(ui, x + 16., y + 30., wide - 195., 22., true, LIGHT, title);
        row(
            ui,
            x + full - 204.,
            y + 15.,
            44.,
            36.,
            if pad { "LB" } else { "Q" },
            event(Event::Step(-1)),
            false,
        );
        row(
            ui,
            x + full - 156.,
            y + 15.,
            94.,
            36.,
            if pad { "LS  Groups" } else { "G  Groups" },
            event(Event::Groups),
            false,
        );
        row(
            ui,
            x + full - 58.,
            y + 15.,
            44.,
            36.,
            if pad { "RB" } else { "E" },
            event(Event::Step(1)),
            false,
        );
        let width = (wide - 6.) * 0.5;
        for (i, &k) in rows.iter().enumerate().skip(start).take(count) {
            let col = x + 14. + (i % 2) as f32 * (width + 6.);
            let line = y + 64. + ((i - start) / 2) as f32 * 57.;
            let on = i == self.focus;
            slot(ui, col, line, width, 52., Action::Desk(Cmd::Row(i)), on);
            icon(ui, col + 26., line + 26., k, 38.);
            let marked = self.catalogue.pinned.contains(&k);
            let area = width - 56.;
            if marked {
                draw_pin(ui, col + width - 12., line + 12.)
            }
            fit(
                ui,
                col + 50.,
                line + 6.,
                area - if marked { 14. } else { 0. },
                15.,
                true,
                if on { GOLD } else { LIGHT },
                short_name(k),
            );
            fit(
                ui,
                col + 50.,
                line + 28.,
                area,
                12.5,
                false,
                if on { LIGHT } else { MUTED },
                &if matches!(k, 151..=162) && work.row_count > 1 {
                    format!("{} planting seeds", work.row_count)
                } else {
                    cost(k, eye)
                },
            );
        }
        let info = y + fh + 67.;
        paint(ui, x + 14., info, wide, 1., BRASS, 0.50);
        if rows.is_empty() {
            centered(
                ui,
                x + 15.,
                y + 95.,
                wide - 2.,
                19.,
                GOLD,
                if tab == RECENT {
                    "No recent pieces"
                } else {
                    "No favourites yet"
                },
            );
            centered(
                ui,
                x + 15.,
                y + 126.,
                wide - 2.,
                15.,
                LIGHT,
                if tab == RECENT {
                    "Choose a plan to keep it here."
                } else if pad {
                    "Highlight a piece and press Y to pin it."
                } else {
                    "Highlight a piece and press F to pin it."
                },
            );
            row(
                ui,
                x + 14.,
                info + 25.,
                wide,
                46.,
                if pad {
                    "LS    Browse groups"
                } else {
                    "G    Browse groups"
                },
                event(Event::Groups),
                false,
            );
        } else {
            fit(
                ui,
                x + 16.,
                info + 9.,
                wide - 134.,
                18.,
                true,
                GOLD,
                short_name(id),
            );
            let filters = self.catalogue.filters(tab);
            if filters.len() > 1 {
                let label = format!(
                    "{}   {}",
                    if pad { "RS" } else { "V" },
                    if self.catalogue.filter == 0 {
                        "Material"
                    } else {
                        FILTERS[self.catalogue.filter]
                    }
                );
                row(
                    ui,
                    x + full - 140.,
                    info + 5.,
                    126.,
                    29.,
                    &label,
                    event(Event::Filter),
                    self.catalogue.filter != 0,
                )
            }
            help_text(ui, x + 16., info + 38., wide - 4., detail(id));
            let (materials, colour) = stock(work, id, eye, pad);
            fit(
                ui,
                x + 16.,
                info + 99.,
                wide - 4.,
                14.,
                true,
                colour,
                &materials,
            );
        }
        let last = info + 126.;
        if rows.len() > LIMIT {
            row(
                ui,
                x + 14.,
                last,
                55.,
                30.,
                "Prev",
                event(Event::Scroll(-1)),
                false,
            );
            centered(
                ui,
                x + 70.,
                last + 6.,
                wide - 112.,
                14.,
                LIGHT,
                &format!(
                    "Page  {} / {}      {} plans",
                    start / LIMIT + 1,
                    rows.len().div_ceil(LIMIT),
                    rows.len()
                ),
            );
            row(
                ui,
                x + full - 69.,
                last,
                55.,
                30.,
                "Next",
                event(Event::Scroll(1)),
                false,
            );
        } else {
            let hint = if self.catalogue.save_failed {
                "Could not save favourites. Changes last this session."
            } else if pad {
                if matches!(id, 151..=162) {
                    "A   Choose      LS / RS   Set row length after selecting"
                } else if tab == 0 {
                    "D-pad   Choose      A   Equip      Sticks   Move and aim"
                } else {
                    "D-pad   Choose      A   Select      Sticks   Move and aim"
                }
            } else {
                "Arrows   Choose      Enter   Select      WASD   Move"
            };
            fit(ui, x + 16., last + 5., wide - 4., 14., true, MUTED, hint);
        }
        let actions = last + 34.;
        let third = (wide - 12.) / 3.;
        let pin = if self.catalogue.pinned.contains(&id) {
            "Unpin"
        } else {
            "Pin"
        };
        if !rows.is_empty() {
            row(
                ui,
                x + 14.,
                actions,
                third,
                36.,
                &format!("{}    {pin}", if pad { "Y" } else { "F" }),
                event(Event::Pin),
                false,
            )
        }
        row(
            ui,
            x + 20. + third,
            actions,
            third,
            36.,
            if pad {
                "X  Blueprints"
            } else {
                "P  Blueprints"
            },
            Action::Desk(Cmd::Tab(BOOK_TAB)),
            false,
        );
        row(
            ui,
            x + 26. + 2. * third,
            actions,
            third,
            36.,
            if pad { "B   Back" } else { "Esc   Back" },
            Action::Desk(Cmd::Back),
            false,
        );
        let s = ui.s;
        ui.p.rect(
            (w * 0.5 - 2.) * s,
            (h * 0.5 - 2.) * s,
            4. * s,
            4. * s,
            s,
            rgba(LIGHT, 1.),
        );
        if !work.hint.is_empty() && !rows.is_empty() {
            let width = (ui.p.measure(14. * s, true, &work.hint) / s + 36.).min(x - 32.);
            let left = (x - width) * 0.5;
            panel(ui, left, h - 62., width, 36.);
            centered(ui, left + 14., h - 54., width - 28., 14., LIGHT, &work.hint)
        }
    }

    fn pick_menu(&self, ui: &mut Controls, w: f32, h: f32, pad: bool) {
        let mode = self.catalogue.picker;
        let n = self.palette_size();
        let filter = mode == Picker::Filters;
        let columns = if filter { 1 } else { 3 };
        let lines = n.div_ceil(columns);
        let step = if filter {
            62.
        } else if lines > 5 {
            53.
        } else {
            84.
        };
        let full = if filter { 384. } else { 650. };
        let height = step * lines as f32 + 124.;
        let x = (w - full) * 0.5;
        let y = (h - height) * 0.5;
        let width = (full - 36.) / columns as f32;
        panel(ui, x, y, full, height);
        let label = match mode {
            Picker::Sections => "Choose a group",
            Picker::Families(section) => SECTIONS[section].0,
            Picker::Filters => "Filter by required material",
            Picker::Closed => return,
        };
        fit(ui, x + 23., y + 17., full - 145., 23., true, LIGHT, label);
        row(
            ui,
            x + full - 125.,
            y + 16.,
            108.,
            34.,
            if pad { "B   Back" } else { "Esc   Back" },
            Action::Desk(Cmd::Back),
            false,
        );
        let choices = self.catalogue.filters(self.tab);
        for i in 0..n {
            let a = x + 19. + (i % columns) as f32 * width;
            let b = y + 62. + (i / columns) as f32 * step;
            let on = self.focus == i;
            slot(
                ui,
                a,
                b,
                width - 6.,
                step - 6.,
                Action::Desk(Cmd::Row(i)),
                on,
            );
            let (label, id, sub) = match mode {
                Picker::Sections => {
                    let Section(name, tabs, id) = &SECTIONS[i];
                    let count = self.catalogue.choices(tabs);
                    let sub = match tabs[0] {
                        BOOK_TAB => "Place or capture".to_owned(),
                        PINNED if count == 0 => if pad {
                            "Y pins a plan"
                        } else {
                            "F pins a plan"
                        }
                        .to_owned(),
                        RECENT if count == 0 => "No history yet".to_owned(),
                        _ => format!("{count} {}", if count == 1 { "choice" } else { "choices" }),
                    };
                    (*name, *id, sub)
                }
                Picker::Families(s) => {
                    let p = SECTIONS[s].1[i];
                    let entries = self.catalogue.items(p);
                    (title(p), entries[0], format!("{} choices", entries.len()))
                }
                Picker::Filters => {
                    let f = choices[i];
                    let count = self
                        .catalogue
                        .items(self.tab)
                        .iter()
                        .filter(|&&k| requires(k, f))
                        .count();
                    (FILTERS[f], 0, format!("{} matching", count))
                }
                Picker::Closed => return,
            };
            let fg = if on { GOLD } else { LIGHT };
            let mid = b + (step - 6.) * 0.5;
            if filter {
                fit(ui, a + 15., mid - 10., 150., 16., true, fg, label);
                fit(ui, a + 202., mid - 9., 125., 15., false, MUTED, &sub)
            } else {
                if id == BOOK || id == 0 {
                    icons::library(ui, a + 29., mid, SECTIONS[i].1[0]);
                } else {
                    icon(ui, a + 29., mid, id, if lines > 5 { 33. } else { 42. })
                }
                fit(
                    ui,
                    a + 57.,
                    mid - if lines > 5 { 10. } else { 21. },
                    width - 73.,
                    16.,
                    true,
                    fg,
                    label,
                );
                if lines <= 5 {
                    fit(ui, a + 57., mid + 4., width - 73., 14., false, MUTED, &sub)
                }
            }
        }
        centered(
            ui,
            x + 18.,
            y + height - 45.,
            full - 36.,
            14.,
            MUTED,
            if pad {
                "D-pad   Choose     A   Open     B   Back"
            } else {
                "Arrows   Choose     Enter   Open     Esc   Back"
            },
        )
    }
}
