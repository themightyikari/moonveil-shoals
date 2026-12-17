//! The pack and the HUD read the same stock. Each portion uses its original
//! cooking or gardening action so the two routes cannot spend different items.
use super::*;
use workshop::Workshop;

pub(super) const BAG_TABS: [&str; 12] = [
    "Gear", "Craft", "Garden", "Stone", "Sail", "Bench", "Trade", "Arms", "Brew", "Gems", "Skills", "Food",
];
pub(super) const FOOD_TAB: usize = BAG_TABS.len() - 1;
const BRASS: u32 = 0xc59b5d;
const RIM: u32 = 0x735638;
const MINT: u32 = 0x9cdec5;

#[derive(Clone, Copy)]
pub(super) enum Portion {
    Fresh,
    Preserves,
    Meal,
    Roast,
    Smoked,
    Kelp,
}
use Portion::*;
pub(super) const FOOD: [Portion; 6] = [Fresh, Preserves, Meal, Roast, Smoked, Kelp];

impl Portion {
    fn count(self, w: &Workshop) -> u32 {
        match self {
            Fresh => w.garden.food,
            Preserves => w.garden.jars,
            Meal => w.garden.meals,
            Roast => w.camp.meals[0],
            Smoked => w.camp.meals[1],
            Kelp => w.tides[0],
        }
    }
    fn details(self) -> (&'static str, u32, u32, &'static str) {
        match self {
            Fresh => ("Fresh produce", 12, 18, "Harvest a ripe crop from a garden bed."),
            Preserves => ("Preserves", 25, 40, "Preserve two portions of fresh produce."),
            Meal => ("Hearty meal", 55, 100, "Cook meat with produce for two meals."),
            Roast => ("Roast meat", 35, 0, "Cook raw meat on a spit and collect it."),
            Smoked => ("Smoked meat", 50, 0, "Use a smoking basket to preserve meat."),
            Kelp => ("Kelp", 0, 38, "Cut kelp underwater and collect the fronds."),
        }
    }
}
pub(in crate::island::pilot) fn portions(w: &Workshop) -> u64 {
    FOOD.iter().map(|item| u64::from(item.count(w))).sum()
}
impl Pilot {
    pub(super) fn eat(&mut self, i: usize) {
        let item = FOOD[i];
        if self.workshop.sea.sailing() {
            self.workshop.bag.notice = "Leave the helm to eat.".into();
            return;
        }
        let before = item.count(&self.workshop);
        match item {
            Roast => self.produce(5),
            Smoked => self.produce(7),
            Kelp => self.produce(9),
            Fresh | Preserves | Meal => {
                let w = &mut self.workshop;
                let recipe = match item {
                    Fresh => 1,
                    Preserves => 2,
                    _ => 3,
                };
                w.bag.notice = w
                    .garden
                    .use_item(recipe, &mut w.herd.hp, &mut w.controls.stamina, &mut w.bag.grass)
                    .into();
            }
        }
        let w = &mut self.workshop;
        let left = item.count(w);
        if left < before {
            w.bag.notice = format!("Ate {}.   {} left.", item.details().0.to_lowercase(), left);
            w.save_at = Some(self.clock + 0.35);
        }
        self.desk.food_notice = std::mem::take(&mut w.bag.notice);
    }
}

pub(in crate::island::pilot) fn fit(
    ui: &mut Controls,
    x: f32,
    y: f32,
    width: f32,
    size: f32,
    bold: bool,
    col: u32,
    text: &str,
) {
    let actual = ui.p.measure(size * ui.s, bold, text) / ui.s;
    let size = size * (width / actual.max(1.)).min(1.);
    ui.label(x, y, size, bold, col, text)
}
fn centered(ui: &mut Controls, x: f32, y: f32, width: f32, size: f32, color: u32, text: &str) {
    let measured = ui.p.measure(size * ui.s, true, text) / ui.s;
    let size = size * (width / measured.max(1.)).min(1.);
    let tw = ui.p.measure(size * ui.s, true, text) / ui.s;
    ui.label(x - tw * 0.5, y, size, true, color, text)
}
fn slab(ui: &mut Controls, x: f32, y: f32, w: f32, h: f32, r: f32, c: u32, a: f32) {
    let s = ui.s;
    ui.p.rect(x * s, y * s, w * s, h * s, r * s, rgba(c, a));
}

pub(in crate::island::pilot) fn panel(ui: &mut Controls, x: f32, y: f32, w: f32, h: f32) {
    let s = ui.s;
    slab(ui, x - 2., y + 2., w + 4., h + 2., 5., 0x080808, 0.44);
    ui.p.wood(x * s, y * s, w * s, h * s, 4. * s, rgba(0x211917, 0.94));
    slab(ui, x + 2., y + 2., w - 4., h - 4., 3., 0x090f17, 0.29);
    for corner in [x + 4., x + w - 8.] {
        for edge in [y + 4., y + h - 8.] {
            slab(ui, corner, edge, 4., 4., 2., BRASS, 0.88);
            slab(ui, corner + 0.5, edge + 0.5, 2., 1., 0.5, LIGHT, 0.74);
        }
    }
}
pub(in crate::island::pilot) fn slot(
    ui: &mut Controls,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    act: Action,
    on: bool,
) -> bool {
    let s = ui.s;
    let hit = Hit {
        x: x * s,
        y: y * s,
        w: w * s,
        h: h * s,
        a: act,
    };
    let hover = hit.has(ui.mouse);
    ui.hits.push(hit);
    let edge = if on {
        GOLD
    } else if hover {
        BRASS
    } else {
        RIM
    };
    let stroke = if on { 1.8 } else { 1. };
    slab(ui, x, y, w, h, 3., edge, 0.96);
    slab(
        ui,
        x + stroke,
        y + stroke,
        w - 2. * stroke,
        h - 2. * stroke,
        2.,
        if on {
            0x254542
        } else if hover {
            0x39332a
        } else {
            0x191919
        },
        1.,
    );
    slab(
        ui,
        x + 2.,
        y + 2.,
        w - 4.,
        h * 0.48,
        2.,
        if on { 0x426e63 } else { 0x523a28 },
        0.21,
    );
    if on {
        slab(ui, x + 4., y + 4., 2., h - 8., 1., GOLD, 1.);
    }
    hover
}

pub(super) fn row(ui: &mut Controls, x: f32, y: f32, w: f32, h: f32, label: &str, act: Action, on: bool) {
    slot(ui, x, y, w, h, act, on);
    let size = if h < 30. { 14. } else { 15. };
    let color = if on { GOLD } else { LIGHT };
    centered(
        ui,
        x + w * 0.5,
        y + (h - size * 1.32) * 0.5,
        w - 19.,
        size,
        color,
        label,
    );
}

fn gauge(ui: &mut Controls, x: f32, y: f32, width: f32, label: &str, value: f32, inc: u32, col: u32) {
    let after = (value + inc as f32).min(100.);
    let text = if after > value {
        format!("{value:.0}   +{:.0}", after - value)
    } else {
        format!("{value:.0} / 100")
    };
    ui.label(x, y, 14., true, LIGHT, label);
    let tw = ui.p.measure(14. * ui.s, true, &text) / ui.s;
    ui.label(
        x + width - tw,
        y,
        14.,
        true,
        if after > value { GOLD } else { MUTED },
        &text,
    );
    slab(ui, x, y + 24., width, 6., 1., 0x0c0c0e, 1.);
    if after > value {
        slab(ui, x, y + 24., after * width / 100., 6., 1., GOLD, 1.);
    }
    if value > 0. {
        slab(ui, x, y + 24., value * width / 100., 6., 1., col, 1.);
    }
}

impl Desk {
    pub(super) fn frame(&self, ui: &mut Controls, x: f32, y: f32, work: &Workshop, pad: bool) {
        let bag = self.sheet == Some(Sheet::Bag);
        panel(ui, x, y, 838., 524.);
        // A brass wind rose, with the northern point picked out in ivory.
        {
            let mut p = cutout(ui, x + 42., y + 34., 1.);
            p(
                0xb38049,
                &[
                    (-11, -11),
                    (0, -5),
                    (11, -11),
                    (5, 0),
                    (11, 11),
                    (0, 5),
                    (-11, 11),
                    (-5, 0),
                ],
            );
            p(
                GOLD,
                &[
                    (0, -20),
                    (4, -4),
                    (17, 0),
                    (4, 4),
                    (0, 17),
                    (-4, 4),
                    (-17, 0),
                    (-4, -4),
                ],
            );
            p(LIGHT, &[(0, -20), (4, -4), (0, 0)]);
            p(INK, &[(0, -5), (5, 0), (0, 5), (-5, 0)]);
            p(MINT, &[(0, -3), (3, 0), (0, 3), (-3, 0)]);
        }
        ui.label(
            x + 71.,
            y + 15.,
            26.,
            true,
            LIGHT,
            if bag { "Inventory" } else { "Paused" },
        );
        let stock = format!(
            "{} logs      {} stone      {} charcoal      {} iron",
            work.timber, work.bag.stone, work.bag.coal, work.bag.ingots
        );
        centered(ui, x + 438., y + 23., 427., 15., GOLD, &stock);
        slot(ui, x + 683., y + 16., 130., 35., Action::Desk(Cmd::Back), false);
        centered(
            ui,
            x + 748.,
            y + 23.,
            120.,
            15.,
            LIGHT,
            if pad { "B    Back" } else { "Esc    Back" },
        );
        let tabs: &[&str] = if bag { &BAG_TABS } else { &PANELS };
        let step = 790. / tabs.len() as f32;
        slab(ui, x + 24., y + 61., 790., 42., 1., 0x0d1012, 0.78);
        for n in 0..tabs.len() {
            let i = if bag { (n + FOOD_TAB) % tabs.len() } else { n };
            let a = x + 24. + n as f32 * step;
            let s = ui.s;
            let hit = Hit {
                x: a * s,
                y: (y + 61.) * s,
                w: step * s,
                h: 42. * s,
                a: Action::Desk(Cmd::Tab(i)),
            };
            let selected = i == self.tab;
            let hover = hit.has(ui.mouse);
            ui.hits.push(hit);
            if selected || hover {
                slab(
                    ui,
                    a,
                    y + 61.,
                    step,
                    42.,
                    0.,
                    if selected { 0x294c47 } else { 0x443525 },
                    0.96,
                );
            }
            if selected {
                slab(ui, a, y + 100., step, 3., 0., GOLD, 1.);
            }
            centered(
                ui,
                a + step * 0.5,
                y + 71.,
                step - 6.,
                15.,
                if selected { GOLD } else { LIGHT },
                tabs[i],
            );
        }
        slab(ui, x + 24., y + 103., 790., 1., 0., RIM, 1.);
    }
    pub(super) fn footer(&self, ui: &mut Controls, x: f32, y: f32, pad: bool) {
        let bag = self.sheet == Some(Sheet::Bag);
        let action = if bag && self.tab == 0 {
            "Equip"
        } else if bag && self.tab == FOOD_TAB {
            "Eat"
        } else {
            "Choose"
        };
        slab(ui, x + 25., y + 473., 788., 1., 0., RIM, 1.);
        let keys = if pad {
            ["LB / RB", "D-pad", "A", "B"]
        } else {
            ["Q / E", "Arrows", "Enter", "Esc"]
        };
        for (i, label) in ["Tabs", "Move", action, "Back"].iter().enumerate() {
            let a = x + 25. + i as f32 * 161.;
            slab(ui, a, y + 484., 67., 27., 3., 0x100f0d, 0.96);
            centered(ui, a + 33.5, y + 487., 62., 14., GOLD, keys[i]);
            ui.label(a + 76., y + 487., 15., true, LIGHT, label);
        }
        if bag && self.tab == 0 {
            slot(
                ui,
                x + 665.,
                y + 482.,
                148.,
                31.,
                Action::Desk(Cmd::Tab(FOOD_TAB)),
                false,
            );
            centered(
                ui,
                x + 739.,
                y + 487.,
                140.,
                15.,
                MINT,
                if pad { "LB    Food" } else { "Q    Food" },
            );
        } else if pad {
            ui.label(x + 672., y + 487., 14., true, MUTED, "Menu    Resume");
        }
    }
    pub(super) fn gear(&self, ui: &mut Controls, x: f32, y: f32, work: &Workshop, pad: bool) {
        let mut pick = self.focus;
        for (i, &k) in PACK.iter().enumerate() {
            let a = x + 25. + 102. * (i % PACK_COLUMNS) as f32;
            let b = y + 119. + 109. * (i / PACK_COLUMNS) as f32;
            let on = self.focus == i;
            if slot(ui, a, b, 95., 102., Action::Desk(Cmd::Row(i)), on) && !pad {
                pick = i;
            }
            draw_item(ui, a + 47.5, b + 26., work, k);
            if !pad {
                let hot = homestead::HOT.iter().position(|&t| t == k).unwrap();
                ui.label(a + 9., b + 4., 12., true, MUTED, &((hot + 1) % 10).to_string());
            }
            let label=if k==37 {"Cultivator"} else {item_name(work,k)};
            centered(ui, a + 47.5, b + 48., 87., 15., LIGHT, label);
            let equipped = work.open && k == if work.tool==39 {39} else {homestead::equipment_for(work.held_tool())};
            let state = if equipped {
                "Equipped".into()
            } else if k == homestead::HAMMER {
                "Building".into()
            } else if k == 37 {
                format!("{} seeds", work.garden.seeds)
            } else if k == 38 {
                format!("{} seeds", work.bag.seeds)
            } else if k == 39 {
                "Build".into()
            } else if k == 35 {
                "Terrain".into()
            } else if k == 41 {
                "Light".into()
            } else if (k == 0 && work.bag.edge) || (k == 34 && work.bag.tempered) {
                "Upgraded".into()
            } else {
                workshop::armory::MATERIAL[work.arms.equipment(k)[1] as usize].into()
            };
            centered(
                ui,
                a + 47.5,
                b + 73.,
                86.,
                13.,
                if equipped { MINT } else { MUTED },
                &state,
            );
        }
        let a = x + 550.;
        gauge(ui, a, y + 119., 260., "Health", work.herd.hp as f32, 0, 0xd06b58);
        gauge(
            ui,
            a,
            y + 161.,
            260.,
            "Stamina",
            work.controls.stamina,
            0,
            0x83c79e,
        );
        fit(ui, a, y + 205., 260., 16., true, GOLD, &work.arms.label());
        ui.label(
            a,
            y + 231.,
            14.,
            true,
            LIGHT,
            if work.arms.shield && work.arms.active < 4 {
                "Round shield equipped"
            } else {
                "No shield in use"
            },
        );
        let protection = match (work.camp.mantle, work.garden.guard) {
            (true, true) => "Hide mantle and wrist guard",
            (true, false) => "Hide mantle",
            (false, true) => "Wrist guard",
            _ => "No armour worn",
        };
        ui.label(a, y + 255., 14., true, MUTED, protection);
        slot(
            ui,
            a,
            y + 289.,
            260.,
            39.,
            Action::Desk(Cmd::Tab(FOOD_TAB)),
            false,
        );
        centered(
            ui,
            a + 130.,
            y + 298.,
            248.,
            15.,
            MINT,
            &format!("Food     {} portions", portions(work)),
        );
        let k = PACK[pick];
        slab(ui, x + 25., y + 342., 788., 1., 0., RIM, 1.);
        ui.label(x + 26., y + 353., 21., true, GOLD, if k==37 {"Cultivator"}else{item_name(work, k)});
        let help = if k==37 {
            "Open Planting to till soil, plant crops and herbs, restore grass or sow tree seeds."
        } else if k == 36 && work.arms.active != 0 {
            "Choose a weapon in Arms. Equip it here or use the fifth quick slot."
        } else {
            workshop::help(k)
        };
        fit(ui, x + 26., y + 386., 780., 16., false, LIGHT, help);
        let stock=format!("Raw meat  {}      Hide  {}      Fibre  {}      Resin  {}      Kelp  {}      Shells  {}      Coins  {}",work.herd.meat,work.herd.hide,work.camp.meals[2],work.camp.meals[3],work.tides[0],work.tides[1],work.progress.coins);
        fit(
            ui,
            x + 26.,
            y + 430.,
            780.,
            15.,
            true,
            MUTED,
            if work.sea.sailing() {
                "Leave the helm to use equipment."
            } else {
                &stock
            },
        );
    }
    pub(super) fn food(&self, ui: &mut Controls, x: f32, y: f32, work: &Workshop, pad: bool) {
        for (i, item) in FOOD.iter().enumerate() {
            let a = x + 25.;
            let b = y + 118. + 58. * i as f32;
            let (label, hp, st, _) = item.details();
            let n = item.count(work);
            slot(
                ui,
                a,
                b,
                365.,
                52.,
                Action::Desk(Cmd::Inspect(i)),
                self.focus == i,
            );
            food_icon(ui, a + 32., b + 26., *item);
            ui.label(a + 62., b + 4., 16., true, LIGHT, label);
            let effect = match (hp, st) {
                (0, s) => format!("+{s} stamina"),
                (h, 0) => format!("+{h} health"),
                (h, 100) => format!("+{h} health    Full stamina"),
                (h, s) => format!("+{h} health    +{s} stamina"),
            };
            ui.label(a + 62., b + 26., 14., false, MUTED, &effect);
            centered(
                ui,
                a + 321.,
                b + 13.,
                72.,
                18.,
                if n > 0 { MINT } else { MUTED },
                &format!("× {n}"),
            );
        }
        let item = FOOD[self.focus];
        let (label, hp, st, source) = item.details();
        let a = x + 416.;
        let n = item.count(work);
        let recover = n > 0
            && !work.sea.sailing()
            && ((hp > 0 && work.herd.hp < 100)
                || (st > 0 && work.controls.stamina < if hp == 0 { 99.9 } else { 99.99 }));
        ui.label(a, y + 122., 23., true, GOLD, label);
        fit(ui, a, y + 160., 395., 16., false, LIGHT, source);
        gauge(
            ui,
            a,
            y + 203.,
            392.,
            "Health",
            work.herd.hp as f32,
            if recover { hp } else { 0 },
            0xd06b58,
        );
        gauge(
            ui,
            a,
            y + 257.,
            392.,
            "Stamina",
            work.controls.stamina,
            if recover { st } else { 0 },
            0x83c79e,
        );
        let state = if work.sea.sailing() {
            "Leave the helm to eat."
        } else if n == 0 {
            "None in your pack"
        } else if !recover {
            "Already recovered"
        } else if pad {
            "A     Eat"
        } else {
            "Enter     Eat"
        };
        slot(
            ui,
            a,
            y + 317.,
            392.,
            48.,
            Action::Desk(Cmd::Row(self.focus)),
            recover,
        );
        centered(
            ui,
            a + 196.,
            y + 329.,
            360.,
            17.,
            if recover { GOLD } else { MUTED },
            state,
        );
        fit(ui, a, y + 382., 392., 15., true, MINT, &self.food_notice);
        fit(
            ui,
            a,
            y + 432.,
            392.,
            15.,
            true,
            MUTED,
            &format!(
                "{} portions      {} raw meat to cook",
                portions(work),
                work.herd.meat
            ),
        );
    }
}

pub(in crate::island::pilot) fn item_name(work: &Workshop, k: usize) -> &'static str {
    if k == 36 && work.arms.active != 0 {
        workshop::armory::ITEM[work.arms.active]
    } else {
        workshop::name(k)
    }
}
pub(in crate::island::pilot) fn draw_item(ui: &mut Controls, x: f32, y: f32, w: &Workshop, k: usize) {
    if k != 36 || w.arms.active == 0 {
        glyph(ui, x, y, k, LIGHT);
        return;
    }
    let mut p = cutout(ui, x, y, 1.);
    let steel = 0xadc4c9;
    let edge = 0xe0f9fd;
    let wood = 0xbc7742;
    if w.arms.active != 4 {
        p(wood, &[(-17, 14), (10, -13), (13, -10), (-14, 17)]);
        p(GOLD, &[(-17, 14), (10, -13), (11, -12), (-16, 15)]);
    }
    match w.arms.active {
        1 => {
            p(steel, &[(1, -8), (17, -17), (10, -1), (3, 0)]);
            p(edge, &[(1, -8), (17, -17), (4, -4)]);
            p(GOLD, &[(0, -7), (6, 0), (4, 2), (-2, -5)]);
        }
        2 => {
            p(
                steel,
                &[
                    (-12, -7),
                    (-6, -16),
                    (12, -12),
                    (16, 6),
                    (7, 12),
                    (3, 3),
                    (5, -4),
                    (-3, -3),
                ],
            );
            p(edge, &[(4, 4), (15, 1), (16, 6), (7, 12)]);
            p(edge, &[(-12, -7), (-6, -16), (-1, -15), (-6, -4)]);
        }
        3 => {
            p(steel, &[(-8, -10), (1, -19), (19, -1), (10, 8)]);
            p(0x597886, &[(-8, -10), (-3, -13), (14, 4), (10, 8)]);
            p(GOLD, &[(-2, -15), (1, -19), (19, -1), (15, 2)]);
        }
        4 => {
            p(0xf0dec4, &[(-16, 14), (14, -16), (15, -15), (-15, 15)]);
            p(
                wood,
                &[
                    (-16, 15),
                    (-10, 14),
                    (1, 14),
                    (14, 1),
                    (14, -10),
                    (15, -16),
                    (10, -9),
                    (10, 0),
                    (0, 10),
                    (-9, 10),
                ],
            );
            p(GOLD, &[(3, 8), (9, 2), (12, 5), (6, 11)]);
            p(0xc4e7ee, &[(-8, -3), (-8, -8), (-3, -8), (15, 10), (10, 15)]);
        }
        _ => {
            p(BRASS, &[(-3, -13), (2, -8), (7, -3), (16, -5), (8, 2), (-2, -1)]);
            p(0x7c65c3, &[(2, -13), (12, -18), (16, -9), (7, -4)]);
            p(0xc6d8ff, &[(2, -13), (12, -18), (8, -11), (7, -4)]);
        }
    }
}
fn food_icon(ui: &mut Controls, x: f32, y: f32, item: Portion) {
    let mut p = cutout(ui, x, y, 1.);
    match item {
        Fresh => {
            p(
                0x9a3028,
                &[
                    (-15, -2),
                    (-10, -9),
                    (8, -10),
                    (15, -3),
                    (12, 9),
                    (6, 16),
                    (-7, 16),
                    (-14, 8),
                ],
            );
            p(
                0xf17736,
                &[
                    (-15, -2),
                    (-10, -9),
                    (8, -10),
                    (10, -3),
                    (5, 10),
                    (-6, 13),
                    (-13, 7),
                ],
            );
            p(0xffc96b, &[(-13, 1), (-9, -6), (-4, -5), (-10, 2)]);
            p(0x819e44, &[(0, -7), (-12, -13), (-15, -18), (-4, -16)]);
            p(0xb4d969, &[(0, -7), (5, -15), (16, -17), (11, -10)]);
            p(0xdaa158, &[(-2, -6), (0, -19), (3, -18), (1, -6)]);
        }
        Preserves => {
            p(
                0x9ac8c6,
                &[
                    (-12, -8),
                    (-8, -11),
                    (8, -11),
                    (12, -8),
                    (12, 14),
                    (8, 17),
                    (-9, 17),
                    (-12, 14),
                ],
            );
            p(
                0x912f45,
                &[(-10, -4), (10, -4), (10, 13), (7, 15), (-8, 15), (-10, 12)],
            );
            p(0xf15958, &[(-10, -4), (9, -4), (-6, 11), (-10, 10)]);
            p(
                GOLD,
                &[
                    (-13, -10),
                    (-10, -16),
                    (10, -16),
                    (13, -10),
                    (9, -7),
                    (0, -10),
                    (-7, -6),
                ],
            );
            p(0xffebbd, &[(-10, -15), (10, -15), (9, -13), (-10, -13)]);
            p(0xffddae, &[(-8, 2), (8, 2), (8, 10), (-8, 10)]);
            p(0x8e342a, &[(0, 3), (4, 6), (0, 9), (-4, 6)]);
        }
        Meal => {
            p(
                0x8b4930,
                &[(-19, -3), (-13, 10), (-7, 15), (7, 15), (13, 10), (19, -3)],
            );
            p(
                0xd29951,
                &[(-19, -3), (-11, -8), (11, -8), (19, -3), (12, 2), (-12, 2)],
            );
            p(
                0xef8134,
                &[(-15, -3), (-9, -6), (9, -6), (15, -3), (9, 0), (-9, 0)],
            );
            p(0xa3d164, &[(-7, -5), (-3, -10), (3, -6), (1, -3)]);
            p(0xffdd97, &[(-16, 3), (15, 3), (13, 6), (-14, 6)]);
            p(0xe4d7c4, &[(4, -9), (9, -16), (6, -19), (12, -15), (7, -9)]);
        }
        Roast => {
            p(
                0xffdfb0,
                &[
                    (-18, 10),
                    (-15, 7),
                    (-12, 8),
                    (-5, 2),
                    (-2, 6),
                    (-9, 12),
                    (-8, 15),
                    (-12, 18),
                    (-15, 14),
                ],
            );
            p(
                0x9c4024,
                &[
                    (-10, 5),
                    (-6, -8),
                    (3, -15),
                    (11, -14),
                    (17, -7),
                    (15, 3),
                    (8, 9),
                    (-5, 11),
                ],
            );
            p(
                0xe8803a,
                &[(-10, 5), (-6, -8), (3, -15), (11, -14), (15, -7), (3, 4), (-6, 8)],
            );
            p(0xffcf82, &[(-6, -3), (3, -12), (9, -11), (4, -8)]);
        }
        Smoked => {
            for j in [-7, 0, 7] {
                p(
                    0x873d2d,
                    &[(-15, j + 2), (-9, j - 3), (14, j - 8), (16, j - 2), (-9, j + 8)],
                );
                p(
                    0xe48553,
                    &[(-15, j + 2), (-9, j - 3), (14, j - 8), (10, j - 5), (-13, j + 5)],
                );
                p(0xffd3a2, &[(-15, j + 3), (-7, j), (1, j - 1), (-13, j + 5)]);
            }
        }
        Kelp => {
            p(
                0x498964,
                &[
                    (-4, 14),
                    (-15, 3),
                    (-10, -12),
                    (-9, -4),
                    (-3, -7),
                    (-5, 3),
                    (0, 9),
                ],
            );
            p(
                0x90cb77,
                &[
                    (-3, 16),
                    (1, 5),
                    (-2, -7),
                    (4, -19),
                    (9, -14),
                    (4, -5),
                    (7, 4),
                    (1, 16),
                ],
            );
            p(
                0xbad97e,
                &[(0, 15), (9, 3), (10, -6), (16, -10), (15, 3), (5, 15)],
            );
            p(0xe4c175, &[(-7, 9), (6, 12), (4, 15), (-5, 13)]);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inventory_and_controls_fit_at_720p() {
        let mut painter = Painter::new();
        let mut hits = Vec::new();
        let s = 1280. / 1180.;
        let mut d = Desk::default();
        let w = Workshop::default();
        for layout in 0..3 {
            d.layout = layout;
            for (sheet, tab, focus) in [
                (Sheet::Bag, 0, 4),
                (Sheet::Bag, FOOD_TAB, 5),
                (Sheet::Pause, 1, layout),
            ] {
                d.sheet = Some(sheet);
                d.tab = tab;
                d.focus = focus;
                for pad in [true, false] {
                    painter.begin();
                    hits.clear();
                    let mut ui = Controls {
                        p: &mut painter,
                        hits: &mut hits,
                        s,
                        mouse: Vec2::splat(-1.),
                    };
                    d.draw(&mut ui, 1280. / s, 720. / s, &w, Vec3::ZERO, pad, false);
                    assert!(hits
                        .iter()
                        .all(|h| h.x >= 0. && h.y >= 0. && h.x + h.w <= 1280. && h.y + h.h <= 720.));
                    for (i, h) in hits.iter().enumerate() {
                        let center = Vec2::new(h.x + h.w * 0.5, h.y + h.h * 0.5);
                        assert!(!hits.iter().enumerate().any(|(j, t)| i != j && t.has(center)));
                    }
                    assert!(
                        painter.verts.iter().filter(|v| v.par[0] == 1.).all(|v| {
                            let [x, y] = v.pos;
                            (184.0..1096.).contains(&x) && (74.0..646.).contains(&y)
                        }),
                        "text outside menu, tab {tab} layout {layout}"
                    );
                }
            }
        }
    }
    #[test]
    fn food_skips_non_edibles_and_totals_every_stack() {
        let mut w = Workshop::default();
        w.garden.food = 1;
        w.garden.jars = 2;
        w.garden.meals = 3;
        w.camp.meals[0] = 4;
        w.camp.meals[1] = 5;
        w.tides[0] = 6;
        w.herd.meat = 50;
        w.tides[1] = 80;
        assert_eq!(FOOD.map(|item| item.count(&w)), [1, 2, 3, 4, 5, 6]);
        assert_eq!(portions(&w), 21);
    }
    #[test]
    fn food_reachable_from_gear_for_each_layout() {
        for layout in 0..3 {
            let mut d = Desk::default();
            d.sheet = Some(Sheet::Bag);
            d.layout = layout;
            d.cycle(-1);
            assert_eq!(d.tab, FOOD_TAB);
            d.move_by(0, -1);
            assert_eq!(d.focus, FOOD.len() - 1);
            d.cycle(1);
            assert_eq!((d.tab, d.focus), (0, 0));
            let b = bindings(layout);
            assert_eq!(
                (b.primary, b.heavy),
                if layout == 0 { ("RB", "RT") } else { ("RT", "RB") }
            );
        }
    }
}
