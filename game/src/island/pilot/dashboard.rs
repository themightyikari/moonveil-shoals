//! Controller and mouse share a single focus index. Plans leaves the world
//! live and the sticks free. Inventory, chests and pause stop simulation.
use super::*;
const SEA: u32 = 0xf4b952;
const INK: u32 = 0x1f1009;
const LIGHT: u32 = 0xfff1d7;
const MUTED: u32 = 0xdfbf95;
const GOLD: u32 = 0xffce86;
const GROUPS: [&[usize]; 10] = [
    &[0, 1, 34, 35, 36, 2, 3, 9, 41],
    &[5, 4, 28, 29, 12, 13, 30],
    &[10, 11, 6, 31, 7, 14, 15, 16],
    &[8, 19, 20, 21, 17, 18, 32, 33],
    &[22, 23, 24, 25, 27],
    &[39, 26, 40, 37, 38],
    &[42, 43, 44, 45, 46, 47, 48, 49, 50, 51],
    &[52, 53, 54, 55, 56, 57, 58, 59, 60, 61],
    &[62, 63, 64, 65, 66, 67, 68, 69, 70, 71],
    &[72, 73, 74, 75, 76, 77, 78, 79],
];
const TABS: [&str; 10] = [
    "Tools",
    "Decks",
    "Walls",
    "Roof & frame",
    "Furniture",
    "Camp",
    "Storage",
    "Cooking",
    "Shelter",
    "Lighting",
];
const PACK: &[usize] = &[0, 1, 34, 35, 36, 37, 38, 41];
const PANELS: [&str; 4] = ["Game", "Controller", "Graphics", "Field guide"];
const PRESETS: [&str; 3] = ["Console 1", "Console 2", "Classic"];
const HOME: [&str; 8] = [
    "Resume",
    "Building plans",
    "Save world",
    "Worlds",
    "Travel",
    "Dives & wildlife",
    "Hide controls",
    "Quit to desktop",
];
const GUIDE: [&str; 6] = [
    "Find a tree",
    "Find a shore",
    "Return to camp",
    "Landmarks",
    "Drift",
    "Weather",
];
const VIDEO: [&str; 6] = [
    "Frame generation",
    "Ray tracing",
    "DLSS Super Resolution",
    "1920 × 1080 window",
    "1280 × 720 window",
    "Toggle full screen",
];
const VIDEO_BITS: [u32; 3] = [4, 1, 2];
pub(super) struct Bindings {
    pub hint: &'static str,
    pub plans: &'static str,
    pub jump: &'static str,
    pub use_key: &'static str,
    pub place: &'static str,
    pub rotate: &'static str,
    pub remove: &'static str,
    pub primary: &'static str,
    pub sprint: &'static str,
}
pub(super) fn bindings(layout: usize) -> Bindings {
    if layout == 2 {
        Bindings{plans:"A",jump:"B",use_key:"A",place:"RT",rotate:"LT + right stick",remove:"RB",primary:"RT",sprint:"Hold LB",
        hint:"A   Plans      RT   Use / place      LT + right stick   Rotate      RB   Remove      LS / RS   Snap      B   Jump      Y   Inventory"}
    } else {
        Bindings {
            plans: "B",
            jump: "A",
            use_key: "X",
            place: "RB",
            rotate: "LT / RT",
            remove: "LB",
            primary: if layout == 1 { "RT" } else { "RB" },
            sprint: "Press LS",
            hint: if layout == 1 {
                "B   Plans      RT   Tool      RB   Place      LT / RT   Rotate      LB   Remove      LS / RS   Snap      A   Jump      Y   Inventory"
            } else {
                "B   Plans      RB   Use / place      LT / RT   Rotate      LB   Remove      LS / RS   Snap      A   Jump      Y   Inventory"
            },
        }
    }
}
#[derive(Clone, Copy)]
pub(super) enum Cmd {
    Inventory,
    Plans,
    Tab(usize),
    Row(usize),
    Back,
}
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Sheet {
    Store,
    Bag,
    Pause,
    Plans,
    Quit,
}
pub(super) struct Desk {
    pub sheet: Option<Sheet>,
    pub layout: usize,
    pub tab: usize,
    pub focus: usize,
    pub exit: bool,
    pub sensitivity: usize,
    pub invert: bool,
    pub right_down: Option<Vec2>,
}
impl Default for Desk {
    fn default() -> Self {
        let saved = library::directory()
            .ok()
            .and_then(|p| std::fs::read_to_string(p.join("controller.txt")).ok())
            .unwrap_or_default();
        let mut it = saved.split_whitespace().map(|v| v.parse::<usize>().ok());
        Self {
            layout: it.next().flatten().unwrap_or(0).min(2),
            sensitivity: it.next().flatten().unwrap_or(2).min(4),
            invert: it.next().flatten() == Some(1),
            sheet: None,
            tab: 0,
            focus: 0,
            exit: false,
            right_down: None,
        }
    }
}
impl Desk {
    pub(super) fn persist(&self) -> std::io::Result<()> {
        let folder = library::directory().map_err(std::io::Error::other)?;
        std::fs::create_dir_all(&folder)?;
        std::fs::write(
            folder.join("controller.txt"),
            format!("{} {} {}", self.layout, self.sensitivity, self.invert as u8),
        )
    }
    pub(super) fn plan(&self) -> usize {
        GROUPS[self.tab][self.focus]
    }
    fn size(&self) -> usize {
        if self.sheet == Some(Sheet::Store) {
            return camp::STOCK.len();
        }
        match self.sheet {
            Some(Sheet::Plans) => GROUPS[self.tab].len(),
            Some(Sheet::Bag) => {
                if self.tab == 0 {
                    PACK.len()
                } else {
                    homestead::RECIPES.len()
                }
            }
            Some(Sheet::Quit) => 2,
            _ => [HOME.len(), 5, VIDEO.len(), GUIDE.len()][self.tab],
        }
    }
    pub fn move_by(&mut self, dx: i32, dy: i32) {
        let n = self.size() as i32;
        let width = match self.sheet {
            Some(Sheet::Plans) => 2,
            Some(Sheet::Store) => 3,
            Some(Sheet::Bag) if self.tab == 0 => 4,
            _ => 1,
        };
        let i = self.focus as i32;
        if width == 1 && dx != 0 {
            self.cycle(dx);
            return;
        }
        self.focus = if dx != 0 {
            (i + dx).rem_euclid(n)
        } else if i + dy * width >= n {
            if (i / width + 1) * width < n {
                n - 1
            } else {
                i % width
            }
        } else if i + dy * width < 0 {
            ((n - 1) / width * width + i % width).min(n - 1)
        } else {
            i + dy * width
        } as usize;
    }
    pub fn cycle(&mut self, amount: i32) {
        if self.sheet == Some(Sheet::Quit) {
            return;
        }
        let n = if self.sheet == Some(Sheet::Plans) {
            GROUPS.len() as i32
        } else if matches!(self.sheet, Some(Sheet::Bag | Sheet::Store)) {
            2
        } else {
            4
        };
        self.tab = (self.tab as i32 + amount).rem_euclid(n) as usize;
        self.focus = if self.sheet == Some(Sheet::Pause) && self.tab == 1 {
            self.layout
        } else {
            0
        };
    }
}
impl Pilot {
    pub(super) fn open_bag(&mut self, tab: usize, focus: usize) {
        if self.book.current.spec.generator < 10 {
            self.tell("Choose a new island to use survival gear".into());
            return;
        }
        self.sheet(Some(Sheet::Bag));
        self.desk.tab = tab;
        self.desk.focus = focus;
        self.workshop.bag.notice.clear();
    }
    pub(super) fn produce(&mut self, i: usize) {
        let w = &mut self.workshop;
        let res = match i {
            5 | 7 => {
                let idx = usize::from(i == 7);
                if w.camp.meals[idx] == 0 {
                    Err("Cook and collect a portion first")
                } else if w.herd.hp >= 100 {
                    Err("Already at full health")
                } else {
                    w.camp.meals[idx] -= 1;
                    w.herd.hp = (w.herd.hp + if idx == 0 { 35 } else { 50 }).min(100);
                    Ok("Meal eaten")
                }
            }
            8 if w.camp.mantle => Err("Already wearing a hide mantle"),
            8 if !w.bag.stations(self.cam.eye)[1] => Err("Stand beside a workbench"),
            8 if w.herd.hide < 2 => Err("Gather two hides first"),
            8 => {
                w.herd.hide -= 2;
                w.camp.mantle = true;
                Ok("Hide mantle equipped")
            }
            6 if !w.bag.stations(self.cam.eye)[1] => Err("Stand beside a placed workbench"),
            6 if w.herd.hide == 0 => Err("Gather hide first"),
            6 if w.herd.hp >= 100 => Err("Already at full health"),
            6 => {
                w.herd.hide -= 1;
                w.herd.hp = (w.herd.hp + 20).min(100);
                Ok("Bound a wound with a hide dressing")
            }
            _ => w.bag.craft(i, self.cam.eye, &mut w.timber),
        };
        w.bag.notice = match res {
            Ok(msg) => {
                w.save_at = Some(self.clock + 0.35);
                msg
            }
            Err(msg) => msg,
        }
        .into();
    }
    pub(super) fn sheet(&mut self, which: Option<Sheet>) {
        let moving = (which == Some(Sheet::Plans) && !self.paused)
            || (which.is_none() && self.desk.sheet == Some(Sheet::Plans));
        self.desk.sheet = which;
        self.desk.right_down = None;
        self.paused = which.is_some() && which != Some(Sheet::Plans);
        if which != Some(Sheet::Store) {
            self.workshop.camp.chest = None
        }
        self.drag = false;
        self.climb = 0;
        if moving {
            self.keys
                .retain(|k| matches!(k, K::KeyW | K::KeyA | K::KeyS | K::KeyD));
        } else {
            self.vel = Vec3::ZERO;
            self.pad.motion = pad::Motion::default();
            self.keys.clear();
        }
        self.menu = Menu::None;
        self.hits.clear();
        self.pad.selected = false;
        self.hud = true;
        self.desk.tab = 0;
        self.desk.focus = 0;
        if which == Some(Sheet::Plans) {
            if homestead::hand(self.workshop.tool) {
                self.desk.tab = 1;
                return;
            }
            for (tab, group) in GROUPS.iter().enumerate() {
                if let Some(k) = group.iter().position(|x| *x == self.workshop.tool) {
                    self.desk.tab = tab;
                    self.desk.focus = k;
                    break;
                }
            }
        }
    }
    pub(super) fn desk_action(&mut self, action: Cmd, w: &Window) {
        match action {
            Cmd::Inventory => self.open_bag(
                0,
                PACK.iter()
                    .position(|&k| k == self.workshop.tool)
                    .unwrap_or(0),
            ),
            Cmd::Back => {
                let back = if self.desk.sheet == Some(Sheet::Quit) {
                    Some(Sheet::Pause)
                } else {
                    None
                };
                self.sheet(back)
            }
            Cmd::Plans => {
                if !self.workshop.open {
                    self.sheet(None);
                    self.build_action(Build::Toggle)
                }
                if self.workshop.open {
                    self.sheet(Some(Sheet::Plans))
                }
            }
            Cmd::Tab(i) => {
                self.desk.tab = i;
                self.desk.focus = if self.desk.sheet == Some(Sheet::Pause) && i == 1 {
                    self.desk.layout
                } else {
                    0
                };
            }
            Cmd::Row(i) => {
                if i >= self.desk.size() {
                    return;
                }
                self.desk.focus = i;
                match self.desk.sheet {
                    None => {}
                    Some(Sheet::Store) => {
                        let w = &mut self.workshop;
                        let mut stock = w.stock();
                        let msg = match w.camp.transfer(&mut stock, i, self.desk.tab == 0) {
                            Ok(m) => {
                                w.apply_stock(stock);
                                w.save_at = Some(self.clock + 0.25);
                                m
                            }
                            Err(m) => m,
                        };
                        w.bag.notice = msg.into();
                    }
                    Some(Sheet::Bag) => {
                        if self.desk.tab == 0 {
                            self.sheet(None);
                            self.build_action(Build::Tool(PACK[i]))
                        } else {
                            self.produce(i)
                        }
                    }
                    Some(Sheet::Plans) => {
                        let k = GROUPS[self.desk.tab][i];
                        let turn = self.workshop.turn;
                        self.sheet(None);
                        self.build_action(Build::Tool(k));
                        self.workshop.turn = turn;
                    }
                    Some(Sheet::Quit) => {
                        if i == 1 {
                            if let Err(e) = self.persist() {
                                self.sheet(None);
                                self.tell(e);
                                return;
                            }
                            self.desk.exit = true;
                        } else {
                            self.sheet(Some(Sheet::Pause))
                        }
                    }
                    Some(Sheet::Pause) => match self.desk.tab {
                        1 => {
                            match i {
                                0..=2 => self.desk.layout = i,
                                3 => self.desk.sensitivity = (self.desk.sensitivity + 1) % 5,
                                _ => self.desk.invert = !self.desk.invert,
                            }
                            if self.desk.persist().is_err() {
                                self.sheet(None);
                                self.tell("Could not save controller settings".into())
                            }
                        }
                        2 => match i {
                            0..=2 => render::fx::toggle(VIDEO_BITS[i]),
                            3 | 4 => {
                                w.set_fullscreen(None);
                                let h = if i == 3 { 1080u32 } else { 720 };
                                let _ = w.request_inner_size(winit::dpi::PhysicalSize::new(
                                    h * 16 / 9,
                                    h,
                                ));
                            }
                            _ => self.action(Action::Full, w),
                        },
                        3 => {
                            self.sheet(None);
                            match i {
                                0..=2 => {
                                    if !self.workshop.open {
                                        self.build_action(Build::Toggle)
                                    }
                                    self.build_action([Build::Tree, Build::Shore, Build::Camp][i])
                                }
                                3 => self.action(Action::Panel(Menu::Finds), w),
                                4 => {
                                    self.workshop.open = false;
                                    self.action(Action::Book(worlds::Cmd::Drift), w)
                                }
                                _ => self.action(Action::Panel(Menu::Climate), w),
                            }
                        }
                        _ => {
                            self.sheet(None);
                            match i {
                                1 => self.desk_action(Cmd::Plans, w),
                                2 => self.action(Action::Book(worlds::Cmd::Save), w),
                                3 => self.action(Action::Panel(Menu::World), w),
                                4 => self.action(Action::Panel(Menu::Places), w),
                                5 => self.action(Action::Panel(Menu::Expedition), w),
                                6 => {
                                    self.workshop.open = false;
                                    self.action(Action::Show, w)
                                }
                                7 => self.sheet(Some(Sheet::Quit)),
                                _ => {}
                            }
                        }
                    },
                }
            }
        }
    }
    pub(super) fn desk_key(&mut self, k: K, w: &Window) {
        match k {
            K::KeyI | K::Escape | K::Backspace | K::KeyP => self.desk_action(Cmd::Back, w),
            K::KeyQ => self.desk.cycle(-1),
            K::Tab | K::KeyE => self.desk.cycle(1),
            K::ArrowLeft | K::KeyA => self.desk.move_by(-1, 0),
            K::ArrowRight | K::KeyD => self.desk.move_by(1, 0),
            K::ArrowUp | K::KeyW => self.desk.move_by(0, -1),
            K::ArrowDown | K::KeyS => self.desk.move_by(0, 1),
            K::Enter | K::Space => self.desk_action(Cmd::Row(self.desk.focus), w),
            _ => {}
        }
    }
}

// Small timber elevations, drawn in the same colours as the plan selection.
// Small cutout illustrations. Scan rows batch into the UI's existing atlas draw.
fn equipment(ui: &mut Controls, x: f32, y: f32, k: usize) {
    let s = ui.s;
    let mut poly = |color: u32, points: &[(i32, i32)]| {
        let lo = points.iter().map(|p| p.1).min().unwrap();
        let hi = points.iter().map(|p| p.1).max().unwrap();
        for row in lo..hi {
            let mut cuts = [0f32; 16];
            let mut n = 0;
            for j in 0..points.len() {
                let (a, b) = points[j];
                let (c, d) = points[(j + 1) % points.len()];
                if (b <= row) != (d <= row) {
                    cuts[n] = a as f32 + ((row - b) as f32 + 0.5) * (c - a) as f32 / (d - b) as f32;
                    n += 1
                }
            }
            cuts[..n].sort_by(f32::total_cmp);
            for pair in cuts[..n].chunks_exact(2) {
                ui.p.rect(
                    (x + pair[0]) * s,
                    (y + row as f32) * s,
                    (pair[1] - pair[0]) * s + 0.35,
                    1.33 * s,
                    0.,
                    rgba(color, 1.),
                )
            }
        }
    };
    let rim = 0x28190f;
    let metal = 0x90a7b0;
    let edge = 0xe5f4f0;
    if matches!(k, 0 | 1 | 34..=36) {
        poly(rim, &[(-17, 13), (9, -17), (14, -12), (-12, 18)]);
        poly(0xbe7031, &[(-16, 13), (9, -16), (12, -13), (-12, 17)]);
        poly(0xf2bf71, &[(-15, 13), (9, -15), (10, -14), (-14, 14)]);
    }
    match k {
        0 => {
            poly(
                rim,
                &[
                    (-4, -12),
                    (2, -18),
                    (17, -10),
                    (14, 3),
                    (10, 6),
                    (2, -1),
                    (3, -8),
                ],
            );
            poly(
                metal,
                &[(-2, -12), (2, -16), (15, -9), (12, 4), (4, -2), (5, -9)],
            );
            poly(edge, &[(3, -3), (8, -2), (14, 0), (12, 4), (3, -1)]);
            poly(0x495462, &[(1, -12), (3, -14), (7, -11), (5, -8)])
        }
        1 => {
            poly(rim, &[(-17, 16), (-16, 3), (-8, -4), (4, 7), (-5, 16)]);
            poly(metal, &[(-16, 15), (-14, 4), (-8, -2), (2, 7), (-6, 14)]);
            poly(edge, &[(-16, 15), (-14, 4), (-11, 1), (-13, 11), (-6, 13)]);
            poly(0x536672, &[(-14, 13), (-5, 0), (-2, 4)]);
            poly(0xe3a256, &[(3, -15), (5, -18), (16, -9), (13, -6)])
        }
        34 => {
            poly(
                rim,
                &[
                    (-15, -14),
                    (-4, -17),
                    (6, -15),
                    (15, -6),
                    (17, 6),
                    (8, -4),
                    (-1, -11),
                ],
            );
            poly(
                metal,
                &[
                    (-14, -14),
                    (-3, -16),
                    (6, -13),
                    (14, -5),
                    (16, 5),
                    (9, -5),
                    (-2, -12),
                ],
            );
            poly(
                edge,
                &[
                    (-13, -14),
                    (-3, -16),
                    (6, -13),
                    (14, -5),
                    (4, -11),
                    (-4, -14),
                ],
            );
            poly(0x5f7584, &[(2, -11), (6, -14), (11, -9), (7, -6)])
        }
        35 => {
            poly(
                rim,
                &[
                    (0, -13),
                    (4, -17),
                    (17, -6),
                    (16, 3),
                    (9, 9),
                    (4, 2),
                    (10, -5),
                ],
            );
            poly(
                metal,
                &[
                    (2, -13),
                    (4, -15),
                    (15, -6),
                    (14, 3),
                    (9, 7),
                    (6, 2),
                    (12, -5),
                ],
            );
            poly(edge, &[(6, 2), (14, 0), (14, 3), (9, 7)])
        }
        36 => {
            poly(
                rim,
                &[(-9, 4), (12, -18), (17, -16), (16, -7), (2, 9), (-4, 10)],
            );
            poly(metal, &[(-7, 4), (13, -16), (16, -15), (14, -8), (-1, 9)]);
            poly(edge, &[(-2, 7), (14, -11), (16, -15), (14, -7), (0, 9)]);
            poly(0xe89638, &[(-11, 3), (-8, 1), (2, 10), (-1, 12)])
        }
        37 | 38 => {
            if k == 38 {
                poly(
                    0xf3b669,
                    &[
                        (-5, 14),
                        (-1, 2),
                        (-4, -9),
                        (0, -5),
                        (7, -12),
                        (2, 0),
                        (4, 14),
                    ],
                );
                poly(0x52863c, &[(-2, -2), (-12, -5), (-17, -15), (-6, -14)]);
                poly(0x99d952, &[(-2, -2), (-14, -13), (-6, -11)]);
                poly(0x39804c, &[(2, 0), (4, -12), (16, -16), (13, -6)]);
                poly(0xb3e379, &[(3, -2), (6, -12), (16, -16), (10, -10)]);
                poly(0xc2e774, &[(-1, 6), (-11, 3), (-14, -3), (-5, -1)]);
            } else {
                for (j, col) in [0x46873c, 0x8ca735, 0xc7e767, 0x68ba58, 0x96d34c]
                    .iter()
                    .enumerate()
                {
                    let a = j as i32 - 2;
                    poly(
                        *col,
                        &[
                            (a * 4, 12),
                            (a * 5 - 2, -5),
                            (a * 8, -14 + 3 * a.abs()),
                            (a * 4 + 3, 3),
                            (a * 4 + 3, 12),
                        ],
                    )
                }
            }
            poly(0x92582b, &[(-16, 16), (-10, 10), (5, 9), (16, 16)]);
            poly(0xf0b059, &[(-15, 15), (-9, 10), (5, 9), (10, 12), (-5, 12)])
        }
        41 => {
            poly(0x5c2518, &[(-11, 15), (-3, -4), (4, -1), (-7, 17)]);
            poly(0xcf8440, &[(-10, 14), (-3, -2), (0, -1), (-8, 15)]);
            poly(0x632419, &[(-6, -4), (-5, -9), (10, -4), (5, 2), (-3, 2)]);
            poly(
                0xe24c19,
                &[
                    (-5, -6),
                    (-4, -13),
                    (0, -11),
                    (5, -20),
                    (8, -12),
                    (13, -14),
                    (10, -5),
                    (4, -1),
                ],
            );
            poly(
                0xffb02f,
                &[(-4, -6), (2, -11), (3, -8), (8, -13), (9, -5), (4, -2)],
            );
            poly(0xffef9c, &[(0, -6), (4, -10), (6, -4), (3, -3)]);
            poly(0xf3cc89, &[(-6, -4), (7, 0), (6, 2), (-6, -2)])
        }
        39 => {
            poly(0x923716, &[(-15, 14), (-13, 8), (14, 12), (12, 17)]);
            poly(0xefaa52, &[(-13, 12), (13, 8), (15, 12), (-12, 17)]);
            poly(
                0xd13f14,
                &[
                    (-7, 10),
                    (-13, 1),
                    (-9, -12),
                    (-6, -4),
                    (2, -18),
                    (7, -4),
                    (10, -9),
                    (13, 2),
                    (7, 10),
                ],
            );
            poly(
                0xff9529,
                &[
                    (-6, 10),
                    (-11, 1),
                    (-6, 3),
                    (1, -14),
                    (6, 2),
                    (10, -2),
                    (6, 10),
                ],
            );
            poly(
                0xffed83,
                &[(-3, 10), (-6, 3), (-3, 4), (1, -4), (5, 5), (3, 10)],
            )
        }
        _ => {}
    }
}

pub(super) fn glyph(ui: &mut Controls, x: f32, y: f32, k: usize, col: u32) {
    if matches!(k, 0 | 1 | 34..=39 | 41) {
        equipment(ui, x, y, k);
        return;
    }
    let mut line = |a: f32, b: f32, c: f32, d: f32| {
        let s = ui.s;
        let n = ((a - c).abs().max((d - b).abs()) / 2.).ceil().max(1.) as usize;
        for j in 0..=n {
            let t = j as f32 / n as f32;
            ui.p.rect(
                (x + a + t * (c - a)) * s,
                (y + b + t * (d - b)) * s,
                2.7 * s,
                2.7 * s,
                s,
                rgba(col, 1.),
            );
        }
    };
    match k {
        40 => {
            line(-14., 14., 14., 14.);
            for i in [-1., 1.] {
                line(i * 13., 14., i * 13., -1.);
                line(i * 13., -1., i * 5., -10.);
                line(i * 5., -10., i * 5., -15.);
                line(i * 6., 11., i * 6., 5.);
                line(i * 6., 5., 0., 1.)
            }
            line(-7., -15., 7., -15.);
            line(-13., -2., 13., -2.)
        }
        0..=3 | 9 => {
            line(-10., 14., 9., -12.);
            match k {
                0 => {
                    for j in 0..6 {
                        line(6. - j as f32, -12., 16. - j as f32, -5.)
                    }
                }
                1 | 2 => {
                    line(5., -12., 12., -7.);
                    line(-12., 6., -4., 12.);
                    line(-12., 6., -15., 15.);
                    line(-15., 15., -4., 12.);
                    if k == 2 {
                        line(10., 3., 10., 13.);
                        line(5., 8., 15., 8.)
                    }
                }
                3 => {
                    line(-16., 12., 10., 12.);
                    line(-6., 7., 15., 7.)
                }
                _ => line(-10., -12., 10., 14.),
            }
        }
        4 | 5 | 28 | 29 => {
            for i in 0..5 {
                let z = i as f32 * 4.;
                let y = if k >= 28 { z - 9. } else { z - 12. };
                line(-16. + z * 0.58, y, 8. + z * 0.58, y);
            }
            if k == 4 || k == 5 {
                for u in [-6., 16.] {
                    line(u, 5., u, if k == 4 { 15. } else { 10. })
                }
            }
            if k == 29 {
                line(-16., -9., -6., 8.)
            }
        }
        8 | 19 | 20 | 21 => {
            let h = if k == 19 { -16. } else { -9. };
            for v in [-14., 14.] {
                line(v, 0., v, 14.);
                line(v * 1.33, 0., if k == 20 { 18. } else { 0. }, h)
            }
            if k == 21 {
                line(-17., 0., 17., 0.);
                line(-17., -5., 17., -5.)
            }
        }
        22..=27 => {
            let w = if k == 27 { 8. } else { 17. };
            let top = if k == 23 || k == 27 { 2. } else { -3. };
            line(-w, top, w, top);
            line(-w, top + 3., w, top + 3.);
            for v in [-w + 2., w - 2.] {
                line(v, top, v, 13.)
            }
            if k == 24 || k == 26 {
                line(-w, top, -w, -12.)
            }
            if k == 26 {
                line(-w, -12., w, -12.)
            }
            if k == 25 {
                line(-w, 11., w, 11.);
                line(0., 0., 0., 6.)
            }
        }
        32 => {
            line(0., -13., 0., 14.);
            line(-4., 12., 4., 12.);
            line(-4., -12., 4., -12.)
        }
        33 => {
            line(-17., 0., 17., 0.);
            line(-17., -4., 17., -4.)
        }
        _ => {
            let h = if matches!(k, 11 | 12) { -1. } else { -10. };
            line(-15., h, 15., h);
            line(-15., h, -15., 13.);
            line(15., h, 15., 13.);
            if matches!(k, 7 | 14 | 30) {
                for v in [-7., 7.] {
                    line(v, -5., v, 13.)
                }
                line(-7., -5., 7., -5.);
                if k == 30 {
                    line(0., -4., 0., 12.)
                }
            } else if k == 18 {
                line(-15., h, 15., 13.);
                line(-15., 13., 15., h)
            } else if k == 6 {
                for v in [-7., 7.] {
                    line(v, -6., v, 6.);
                    line(-7., v, 7., v)
                }
            } else if k != 17 {
                if matches!(k, 12 | 13 | 15) {
                    for i in -2..=2 {
                        let v = i as f32 * 5.;
                        line(v, h, v, 13.)
                    }
                }
                if k != 12 {
                    for i in 0..4 {
                        let v = h + (13. - h) * i as f32 / 3.;
                        line(-15., v, 15., v)
                    }
                }
                if k == 16 {
                    line(-15., h, 0., -17.);
                    line(0., -17., 15., h)
                }
            }
        }
    }
}
impl Desk {
    pub fn draw(
        &self,
        ui: &mut Controls,
        w: f32,
        h: f32,
        work: &workshop::Workshop,
        eye: Vec3,
        pad: bool,
        trial: bool,
    ) {
        let x = (w - 838.) * 0.5;
        let y = (h - 524.) * 0.5;
        let cmd = |c| Action::Desk(c);
        let fill = |ui: &mut Controls, x, y, w, h, r, col, alpha| {
            let s = ui.s;
            if r > 0. {
                ui.p.wood(x * s, y * s, w * s, h * s, 5. * s, rgba(col, alpha))
            } else {
                ui.p.rect(x * s, y * s, w * s, h * s, 0., rgba(col, alpha))
            }
        };
        if self.sheet == Some(Sheet::Plans) {
            self.plans(ui, w, h, work, pad);
            return;
        }
        fill(ui, 0., 0., w, h, 0., 0x140b06, 0.42);
        if self.sheet == Some(Sheet::Store) {
            self.store(ui, x, y, work, pad);
            return;
        }
        if self.sheet == Some(Sheet::Quit) {
            ui.panel(x + 164., y + 149., 510., 214.);
            ui.label(x + 191., y + 176., 24., true, LIGHT, "Quit to desktop?");
            ui.label(
                x + 191.,
                y + 221.,
                15.,
                false,
                MUTED,
                if trial {
                    "This preview is unsaved. Save it from Game first."
                } else {
                    "Your current world will be saved before closing."
                },
            );
            for (i, label) in ["Stay", "Quit"].iter().enumerate() {
                ui.button(
                    x + 192. + 234. * i as f32,
                    y + 278.,
                    218.,
                    52.,
                    label,
                    cmd(Cmd::Row(i)),
                    self.focus == i,
                )
            }
            return;
        }
        fill(ui, x, y, 838., 524., 18., 0x341e13, 0.98);
        let plans = false;
        let bag = self.sheet == Some(Sheet::Bag);
        let tabs: &[&str] = if plans {
            &TABS
        } else if bag {
            &["Equipment", "Crafting"]
        } else {
            &PANELS
        };
        ui.label(
            x + 26.,
            y + 18.,
            25.,
            true,
            LIGHT,
            if plans {
                "Building plans"
            } else if bag {
                "Inventory"
            } else {
                "Paused"
            },
        );
        ui.label(
            x + 250.,
            y + 25.,
            15.,
            true,
            SEA,
            &format!(
                "{} logs      {} stone      {} charcoal      {} iron",
                work.timber, work.bag.stone, work.bag.coal, work.bag.ingots
            ),
        );
        ui.button(
            x + 683.,
            y + 15.,
            130.,
            36.,
            if pad { "B    Back" } else { "Esc    Back" },
            cmd(Cmd::Back),
            false,
        );
        let width = 790. / tabs.len() as f32;
        for (i, t) in tabs.iter().enumerate() {
            ui.button(
                x + 25. + i as f32 * width,
                y + 66.,
                width - 5.,
                40.,
                t,
                cmd(Cmd::Tab(i)),
                i == self.tab,
            )
        }
        let mut pick = self.focus;
        if bag && self.tab == 1 {
            for (i, (item, _, _)) in homestead::RECIPES.iter().enumerate() {
                ui.button(
                    x + 25.,
                    y + 120. + i as f32 * 35.,
                    265.,
                    32.,
                    item,
                    cmd(Cmd::Row(i)),
                    self.focus == i,
                )
            }
            let (item, need, why) = homestead::RECIPES[self.focus];
            let pos = x + 323.;
            ui.label(pos, y + 132., 24., true, SEA, item);
            ui.label(pos, y + 180., 17., true, LIGHT, need);
            ui.label(pos, y + 213., 16., false, MUTED, why);
            let names = ["Campfire", "Workbench", "Forge"];
            let nearby = work.bag.stations(eye);
            for i in 0..3 {
                ui.label(
                    pos + i as f32 * 139.,
                    y + 280.,
                    15.,
                    true,
                    if nearby[i] { SEA } else { MUTED },
                    names[i],
                );
                ui.label(
                    pos + i as f32 * 139.,
                    y + 306.,
                    14.,
                    false,
                    if nearby[i] { LIGHT } else { MUTED },
                    if nearby[i] {
                        "In reach"
                    } else {
                        "Out of reach"
                    },
                )
            }
            ui.label(pos, y + 368., 15., true, SEA, &work.bag.notice);
            ui.label(x+27.,y+446.,15.,true,LIGHT,&format!("HP   {}      Raw   {}      Roast   {}      Smoked   {}      Hides   {}      Fibre   {}      Resin   {}",work.herd.hp,work.herd.meat,work.camp.meals[0],work.camp.meals[1],work.herd.hide,work.camp.meals[2],work.camp.meals[3]));
        } else if plans || bag {
            let pieces = if bag { PACK } else { GROUPS[self.tab] };
            for (i, &k) in pieces.iter().enumerate() {
                let a = x + 25. + 198. * (i % 4) as f32;
                let b = y + 123. + 116. * (i / 4) as f32;
                let hit = Hit {
                    x: a * ui.s,
                    y: b * ui.s,
                    w: 190. * ui.s,
                    h: 108. * ui.s,
                    a: cmd(Cmd::Row(i)),
                };
                let hover = !pad && hit.has(ui.mouse);
                if hover {
                    pick = i
                }
                ui.hits.push(hit);
                let chosen = i == self.focus;
                let ink = if chosen { INK } else { LIGHT };
                fill(
                    ui,
                    a,
                    b,
                    190.,
                    108.,
                    11.,
                    if chosen {
                        SEA
                    } else if hover {
                        0x86522a
                    } else {
                        0x58311d
                    },
                    1.,
                );
                glyph(ui, a + 93., b + 26., k, if chosen { INK } else { GOLD });
                let name = workshop::name(k);
                let tw = ui.p.measure(16. * ui.s, true, name) / ui.s;
                ui.label(a + 95. - tw * 0.5, b + 50., 16., true, ink, name);
                let desc = if k == work.tool && work.open {
                    "Equipped".into()
                } else if (k == 0 && work.bag.edge) || (k == 34 && work.bag.tempered) {
                    "Upgraded".into()
                } else {
                    homestead::charge(k)
                };
                let tw = ui.p.measure(13. * ui.s, false, &desc) / ui.s;
                ui.label(
                    a + 95. - tw * 0.5,
                    b + 77.,
                    13.,
                    false,
                    if chosen {
                        INK
                    } else if homestead::cost(k).0 > work.timber
                        || homestead::cost(k).1 > work.bag.stone
                    {
                        0xff987c
                    } else {
                        MUTED
                    },
                    &desc,
                );
            }
            let k = pieces[pick];
            ui.label(x + 29., y + 371., 21., true, SEA, workshop::name(k));
            ui.label(x + 29., y + 410., 16., false, LIGHT, workshop::help(k));
            let (logs, stone) = homestead::cost(k);
            ui.label(
                x + 576.,
                y + 375.,
                15.,
                true,
                if logs > work.timber || stone > work.bag.stone {
                    0xff987c
                } else {
                    GOLD
                },
                &homestead::charge(k),
            );
            ui.label(x+29.,y+448.,15.,true,MUTED,&format!("Tree seeds  {}      Grass seeds  {}      Meat  {}      Hide  {}      Health  {}",work.bag.seeds,work.bag.grass,work.herd.meat,work.herd.hide,work.herd.hp));
        } else {
            for i in 0..self.size() {
                let label = match self.tab {
                    1 => match i {
                        0..=2 => format!(
                            "{}{}",
                            PRESETS[i],
                            if self.layout == i {
                                "    /    Active"
                            } else {
                                ""
                            }
                        ),
                        3 => format!("Look speed    {}%", 60 + self.sensitivity * 20),
                        _ => format!("Invert Y    {}", if self.invert { "On" } else { "Off" }),
                    },
                    2 => {
                        if i >= 3 {
                            VIDEO[i].into()
                        } else {
                            let bit = VIDEO_BITS[i];
                            format!(
                                "{}    {}",
                                VIDEO[i],
                                if render::fx::available() & bit == 0 {
                                    "Unavailable"
                                } else if render::fx::flags() & bit != 0 {
                                    "On"
                                } else {
                                    "Off"
                                }
                            )
                        }
                    }
                    3 => GUIDE[i].into(),
                    _ => {
                        if trial && i == 2 {
                            "Keep preview".into()
                        } else {
                            HOME[i].into()
                        }
                    }
                };
                ui.button(
                    x + 25.,
                    y + 123. + i as f32 * 43.,
                    280.,
                    38.,
                    &label,
                    cmd(Cmd::Row(i)),
                    self.focus == i,
                );
            }
            let left = x + 335.;
            let info = if self.tab == 1 && self.focus < 3 {
                self.focus
            } else {
                self.layout
            };
            let b = bindings(info);
            ui.label(
                left,
                y + 129.,
                21.,
                true,
                SEA,
                match self.tab {
                    1 => PRESETS[info],
                    2 => "Display",
                    3 => "First shelter",
                    _ => "Moonveil Shoals",
                },
            );
            let pairs: &[(&str, &str)] = match self.tab {
                1 => &[
                    ("Move / look", "Left stick / right stick"),
                    ("Run", b.sprint),
                    ("Jump / rise", b.jump),
                    (
                        "Interact / gate",
                        if info == 2 { "X  /  A" } else { b.use_key },
                    ),
                    ("Tool strike", b.primary),
                    ("Plans", b.plans),
                    (
                        "Place / remove",
                        if info == 2 { "RT / RB" } else { "RB / LB" },
                    ),
                    ("Turn piece", b.rotate),
                    ("Snap point", "LS / RS"),
                    ("Inventory / stow", "Y  /  View + X"),
                    ("Swim down", "D-pad down or LT outside Build"),
                ],
                2 => &[
                    ("Frame generation", "Adds a motion-interpolated frame"),
                    ("", "between consecutive views."),
                    ("Ray tracing", "Adds underwater lighting via DXR."),
                    ("DLSS", "Renders at two thirds of the output"),
                    ("", "width and height before upscaling."),
                    ("Window", "Use a smaller size for more headroom."),
                    ("", "Full screen uses the desktop size."),
                ],
                3 => &[
                    ("01   Timber", "Use Find a tree, then strike the trunk."),
                    ("", "Collect the fallen logs for more wood."),
                    ("02   Soil", "Dig away plants or level a clear spot."),
                    ("", "The shovel stops at rock and roots."),
                    ("03   Floor", "Place a floor on the bank. Aim past"),
                    ("", "its edge to extend a pier."),
                    ("04   Walls", "Aim at a floor edge. Rotate to choose"),
                    ("", "another side or pin a snap point."),
                    ("05   Roof", "Aim at the floor to cover a bay."),
                    ("06   Camp", "3 logs and 6 stone. Sit to save."),
                ],
                _ => &[
                    ("Controller", PRESETS[info]),
                    ("Building plans", b.plans),
                    ("Use / place", b.place),
                    ("Remove", b.remove),
                    ("Turn piece", b.rotate),
                    ("Next / prior tab", "RB / LB"),
                    ("Camera / lock", "D-pad up / press RS with tools away"),
                    ("Jump / rise", b.jump),
                    (
                        "Dodge",
                        if info == 2 {
                            "A with machete"
                        } else {
                            "B with machete or LB with hand tools"
                        },
                    ),
                    ("Keyboard", "F1 view   /   Alt roll   /   L target"),
                ],
            };
            for (i, (k, v)) in pairs.iter().enumerate() {
                let top = y + 171. + i as f32 * 26.;
                ui.label(left, top, 14., true, MUTED, k);
                ui.label(left + 151., top, 15., false, LIGHT, v)
            }
        }
        fill(ui, x + 25., y + 473., 788., 1., 0., 0x86522a, 1.);
        ui.label(x+29.,y+489.,14.,true,MUTED,if pad{"LB / RB    Tabs          D-pad / stick    Move          A    Choose          B    Back          Menu    Resume"}else{"Q / E    Tabs          Arrow keys    Move          Enter    Choose          Esc    Back"});
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plans_cover_every_tool_once() {
        let mut keys = GROUPS
            .iter()
            .flat_map(|g| g.iter().copied())
            .collect::<Vec<_>>();
        keys.sort_unstable();
        assert_eq!(keys, (0..80).collect::<Vec<_>>());
        for k in keys {
            assert!(!workshop::help(k).is_empty());
            assert!(!workshop::name(k).is_empty());
        }
    }
    #[test]
    fn navigation_handles_short_final_rows() {
        let mut d = Desk::default();
        d.sheet = Some(Sheet::Plans);
        for t in 0..GROUPS.len() {
            d.tab = t;
            for i in 0..d.size() {
                for (x, y) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    d.focus = i;
                    d.move_by(x, y);
                    assert!(d.focus < d.size())
                }
            }
        }
    }
}

impl Desk {
    fn plans(&self, ui: &mut Controls, w: f32, h: f32, work: &workshop::Workshop, pad: bool) {
        let a = w - 366.;
        let b = (h - 552.) * 0.5;
        let cmd = |c| Action::Desk(c);
        let n = TABS.len();
        let s = ui.s;
        ui.panel(a, b, 351., 552.);
        ui.button(
            a + 11.,
            b + 11.,
            55.,
            36.,
            if pad { "LB" } else { "Q" },
            cmd(Cmd::Tab((self.tab + n - 1) % n)),
            false,
        );
        ui.button(
            a + 285.,
            b + 11.,
            55.,
            36.,
            if pad { "RB" } else { "E" },
            cmd(Cmd::Tab((self.tab + 1) % n)),
            false,
        );
        let title = format!("{}    {}/{}", TABS[self.tab], self.tab + 1, n);
        let tw = ui.p.measure(18. * s, true, &title) / s;
        ui.label(a + 175. - tw * 0.5, b + 18., 18., true, GOLD, &title);
        for (i, &k) in GROUPS[self.tab].iter().enumerate() {
            let x = a + 11. + 166. * (i % 2) as f32;
            let y = b + 58. + 57. * (i / 2) as f32;
            let on = i == self.focus;
            ui.button(x, y, 162., 53., "", cmd(Cmd::Row(i)), on);
            for (j, label) in [workshop::name(k), &homestead::charge(k)]
                .iter()
                .enumerate()
            {
                let mut size = if j == 0 { 14.5 } else { 12.5 };
                let mut tw = ui.p.measure(size * s, j == 0, label) / s;
                if tw > 154. {
                    size *= 154. / tw;
                    tw = 154.
                }
                ui.label(
                    x + 81. - tw * 0.5,
                    y + 6. + 22. * j as f32,
                    size,
                    j == 0,
                    if on {
                        INK
                    } else if j == 0 {
                        LIGHT
                    } else {
                        MUTED
                    },
                    label,
                )
            }
        }
        let id = self.plan();
        ui.label(a + 15., b + 351., 18., true, SEA, workshop::name(id));
        let mut line = String::new();
        let mut y = b + 378.;
        for word in workshop::help(id).split_whitespace() {
            if ui.p.measure(14. * s, false, &format!("{line} {word}")) > s * 320. {
                ui.label(a + 15., y, 14., false, LIGHT, &line);
                line.clear();
                y += 19.
            }
            if !line.is_empty() {
                line.push(' ')
            }
            line.push_str(word);
        }
        ui.label(a + 15., y, 14., false, LIGHT, &line);
        ui.label(
            a + 15.,
            b + 438.,
            14.,
            true,
            GOLD,
            &format!(
                "Logs {}    Stone {}    Fibre {}    Resin {}",
                work.timber, work.bag.stone, work.camp.meals[2], work.camp.meals[3]
            ),
        );
        ui.label(
            a + 15.,
            b + 470.,
            14.,
            true,
            MUTED,
            if pad {
                "D-pad   Select     •     Both sticks   Move / look"
            } else {
                "Arrows   Select      WASD   Move"
            },
        );
        ui.label(
            a + 15.,
            b + 491.,
            14.,
            true,
            MUTED,
            if pad {
                "A   Equip      B   Back      Triggers   Rotate"
            } else {
                "Enter   Equip      Esc   Back      R   Rotate"
            },
        );
        ui.button(a + 14., b + 514., 320., 30., "Back", cmd(Cmd::Back), false);
        let x = ((a - 15.) * 0.5).max(10.);
        ui.p.rect(
            (w * 0.5 - 2.) * s,
            (h * 0.5 - 2.) * s,
            4. * s,
            4. * s,
            s,
            rgba(LIGHT, 1.),
        );
        let msg = &work.hint;
        let t = ui.p.measure(14. * s, true, msg) / s;
        ui.panel(x - t * 0.5 - 15., h - 63., t + 30., 37.);
        ui.label(x - t * 0.5, h - 54., 14., true, LIGHT, msg)
    }
    fn store(&self, ui: &mut Controls, x: f32, y: f32, w: &workshop::Workshop, pad: bool) {
        let Some((id, k)) = w.camp.chest else { return };
        let stock = w.stock();
        let saved = w.camp.stores.get(&id).copied().unwrap_or_default();
        ui.panel(x, y, 838., 524.);
        ui.label(
            x + 25.,
            y + 16.,
            26.,
            true,
            LIGHT,
            if k == 38 {
                "Sea chest"
            } else {
                campart::NAMES[k]
            },
        );
        ui.label(
            x + 411.,
            y + 22.,
            16.,
            true,
            GOLD,
            &format!(
                "Stored    {} / {}",
                saved.iter().sum::<u32>(),
                camp::capacity(k)
            ),
        );
        let cmd = |c| Action::Desk(c);
        ui.button(x + 675., y + 13., 138., 38., "Back", cmd(Cmd::Back), false);
        for (i, t) in ["Deposit one", "Take one"].iter().enumerate() {
            ui.button(
                x + 25. + 396. * i as f32,
                y + 65.,
                388.,
                41.,
                t,
                cmd(Cmd::Tab(i)),
                i == self.tab,
            )
        }
        for i in 0..12 {
            let a = x + 26. + 264. * (i % 3) as f32;
            let b = y + 123. + 75. * (i / 3) as f32;
            let on = i == self.focus;
            ui.button(a, b, 255., 68., "", cmd(Cmd::Row(i)), on);
            ui.label(
                a + 16.,
                b + 8.,
                17.,
                true,
                if on { INK } else { LIGHT },
                camp::STOCK[i],
            );
            ui.label(
                a + 16.,
                b + 37.,
                14.,
                false,
                if on { INK } else { GOLD },
                &format!("Pack  {}          Stored  {}", stock[i], saved[i]),
            )
        }
        ui.label(x + 26., y + 435., 16., true, SEA, &w.bag.notice);
        ui.label(
            x + 26.,
            y + 483.,
            15.,
            true,
            MUTED,
            if pad {
                "LB / RB    Transfer direction        A    Move item        B    Leave"
            } else {
                "Q / E   Transfer direction      Enter   Move item      Esc   Leave"
            },
        );
    }
}
