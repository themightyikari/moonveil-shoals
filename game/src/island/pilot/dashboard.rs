//! Controller and mouse share a single focus index. Plans leaves the world
//! live and the sticks free. Inventory, chests and pause stop simulation.
use super::*;
const SEA: u32 = 0xf4b952;
const INK: u32 = 0x1f1009;
const LIGHT: u32 = 0xfff1d7;
const MUTED: u32 = 0xdfbf95;
const GOLD: u32 = 0xffce86;
mod drawings;
mod feedback;
pub(super) mod inventory;
use inventory::{FOOD, FOOD_TAB, BAG_TABS};
use workshop::BOOK;
pub(super) const BOOK_TAB:usize=69;
pub(super) const PLAN_PAGES:usize=BOOK_TAB+1;
const GROUPS: [&[usize]; PLAN_PAGES] = [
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
    &[80, 81, 82, 83, 84, 85],
    &[86, 87, 88, 89, 90, 91],
    &[92, 93, 94, 95, 96, 97],
    &[98, 99, 100, 101, 102, 103],
    &[104, 105, 106, 107, 108, 109],
    &[110, 111, 112, 113, 114, 115],
    &[116, 117, 118, 119, 120, 121, 122],
    &[123, 124, 125, 126, 127, 128, 129, 130],
    &[131, 132, 133, 134, 135, 136, 137, furnish::LADDER],
    &[138, 139, 140, 141, 142],
    &[143, 144, 145, 146, 147, 148, 149, 150],
    &[151, 152, 153, 154, 155, 156],
    &[157, 158, 159, 160, 161, 162],
    &[163, 164, 165, 166, 167, 168, 169, 170, 171],
    &[172, 173, 174, 175, 176, 177, 178, 179],
    &[180, 181, 182, 183, 184],
    &[185, 186, 187, 188, 189, 190, 191, 192, 193, 194],
    &[195, 196, 197, 198, 199, 200, 201, 202, 203, 204],
    &[205, 206, 207, 208, 209, 210, 211, 212],
    &[213, 214, 215, 216, 217, 218, 219],
    &[220, 221, 222, 223, 224, 225, 226, 227, 228, 229],
    &[230, 231, 232, 233, 234],
    &[235, 236, 237, 238, 239, 240, 241],
    &[242, 243, 244, 245, 246, 247],
    &[248, 249, 250, 251, 252, 253],
    &[254, 255, 256, 257, 258, 259, 260],
    &[261, 262, 263, 264, 265],
    &[266, 267, 268, 269, 270, 271],
    &[272, 273, 274, 275, 276, 277],
    &[278, 279, 280, 281, 282, 283],
    &[284, 285, 286, 287, 288, 289],
    &[290, 291, 292, 293, 294, 295, 296, 297, 298, 299],
    &[300,301,302,303,304,305],
    &[306,307,308,309,310,311],
    &[312,313,314,315,316,317],
    &[318,319,320,321,322,323],
    &[324,325,326,327,328,329,330,331,332,333],
    &[334,335,336,337,338,339,340,341,342,343],
    &[344,345,346,347,348,349,350,351,352,353],
    &[354,355,356,357,358,359,360,361,362,363],
    &[364,365,366,367,368,369,370,371,372,373],
    &[374,375,376,377,378,379,380,381,382,383],
    &[384,385,386,387,388,389,390,391,392,393],
    &[394,395,396,397,398,399,400,401,402,403],
    &[404,405,406,407,408,409,410,411,412,413],
    &[414,415,416,417,418,419,420,421,422,423],
    &[424,425,426,427,428,429,430,431,432,433],
    &[434,435,436,437,438,439,440,441,442,443],
    &[444,445,446,447,448,449,450,451,452,453],
    &[454,455,456,457,458,459,460,461,462,463],
    &[464,465,466,467,468,469,470,471,472,473],
    &[474,475,476,477,478,479,480,481,482,483],
    &[484,485,486,487,488,489,490,491,492,493],
    &[494,495,496,497,498,499,500,501,502,503],
    &[504,505,506,507,508,509,510,511,512,513],
    &[514,515,516,517,518,519,520,521,522,523],
    &[524,525,526,527,528,529,530,531,532,533],
    &[534,535,536,537,538,539,540,541,542,543],
    &[furnish::BREW, furnish::ENCHANT, furnish::LAPIDARY, furnish::ARMOUR_STAND],
    &[BOOK, BOOK+1, BOOK+2, BOOK+3, BOOK+4, BOOK+5, BOOK+6, BOOK+7, BOOK+8, BOOK+9],
];
const TABS: [&str; PLAN_PAGES] = [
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
    "Bay shapes",
    "Deck finish",
    "Pilings",
    "Bracing",
    "Openings",
    "Partitions",
    "Roof joins",
    "Roof details",
    "Access",
    "Rails",
    "Carpentry",
    "Island crops",
    "Herbs & fruit",
    "Irrigation",
    "Garden",
    "Orchard",
    "Small crafts",
    "Preserving",
    "Masonry",
    "Cut stone",
    "Quarry",
    "Smithy",
    "Ironwork",
    "Tunnel gear",
    "Crossings",
    "Boatyard",
    "Boats",
    "Moorings",
    "Loading",
    "Channel",
    "Signals",
    "Fishing",
    "Cabin","Study","Island colours","Carvings","Expeditions","Courtyard",
    interiors::TABS[0],
    interiors::TABS[1],
    interiors::TABS[2],
    interiors::TABS[3],
    interiors::TABS[4],
    interiors::TABS[5],
    interiors::TABS[6],
    interiors::TABS[7],
    joinery::TABS[0],
    joinery::TABS[1],
    joinery::TABS[2],
    joinery::TABS[3],
    joinery::TABS[4],
    joinery::TABS[5],
    joinery::TABS[6],
    joinery::TABS[7],
    joinery::TABS[8],
    joinery::TABS[9],
    joinery::TABS[10],
    joinery::TABS[11],
    "Artisans",
    "Blueprints",
];
mod sailing;
mod stone_panel;
const GARDEN: &[&str] = &[
    "Open crop plans",
    "Eat fresh produce",
    "Eat preserves",
    "Eat a hearty meal",
    "Use a bandage",
    "Save planting seeds",
];
const PACK: &[usize] = &[0, 1, 34, 35, 36, 37, 38, homestead::HAMMER, 41];
const PACK_COLUMNS: usize = 5;
const PANELS: [&str; 4] = ["Game", "Controller", "Graphics", "Field guide"];
const PRESETS: [&str; 3] = ["Console 1", "Console 2", "Classic"];
const HOME: [&str; 10] = [
    "Resume",
    "Building plans",
    "Save world",
    "Worlds",
    "Travel",
    "Dives & wildlife",
    "Hide controls",
    "Report a bug",
    "Share feedback",
    "Quit to desktop",
];
const GUIDE: [&str; 10] = [
    "Find a tree",
    "Find a shore",
    "Return to camp",
    "Landmarks",
    "Drift",
    "Weather",
    "Next stronghold",
    "Climb to a vault",
    "Meet a trader","Find an ore seam",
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
    pub heavy: &'static str,
    pub primary: &'static str,
    pub sprint: &'static str,
}
pub(super) fn bindings(layout: usize) -> Bindings {
    if layout == 2 {
        Bindings{plans:"A",jump:"B",use_key:"A",place:"RT",rotate:"LT + right stick",remove:"RB",primary:"RT",heavy:"RB",sprint:"LS",
        hint:"A   Plans      RT   Use / place      LT + right stick   Rotate      RB   Remove      LS / RS   Snap      B   Jump"}
    } else {
        Bindings {
            plans: "B",
            jump: "A",
            use_key: "X",
            place: "RB",
            rotate: "LT / RT",
            remove: "LB",
            heavy: if layout == 1 { "RB" } else { "RT" },
            primary: if layout == 1 { "RT" } else { "RB" },
            sprint: "Press LS",
            hint: if layout == 1 {
                "B   Plans      RT   Tool      RB   Place      LT / RT   Rotate      LB   Remove      LS / RS   Snap      A   Jump"
            } else {
                "B   Plans      RB   Use / place      LT / RT   Rotate      LB   Remove      LS / RS   Snap      A   Jump"
            },
        }
    }
}
#[derive(Clone, Copy)]
pub(super) enum Cmd {
    Letter(usize),
    Inventory,
    Plans,
    Tab(usize),
    Row(usize),
    Inspect(usize),
    Back,
}
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Sheet {
    Store,
    Cargo,
    Bag,
    Pause,
    Plans,
    Quit,
}
pub(super) struct Desk {
    pub(super) lettering:Option<drawings::Lettering>,
    pub(super) draft_notice:String,
    confirm_action:Option<(usize,usize)>,
    food_notice: String,
    report_notice: &'static str,
    pub(super) variant:Option<(usize,usize)>,
    pub sheet: Option<Sheet>,
    pub layout: usize,
    pub tab: usize,
    pub focus: usize,
    pub exit: bool,
    pub sensitivity: usize,
    pub invert: bool,
    pub auto_pickup: bool,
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
            auto_pickup: it.next().flatten() == Some(1),
            sheet: None,
            lettering:None,
            draft_notice:String::new(),
            confirm_action:None,
            food_notice: String::new(),
            report_notice: "",
            variant:None,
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
            format!(
                "{} {} {} {}",
                self.layout, self.sensitivity, self.invert as u8, self.auto_pickup as u8
            ),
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
            Some(Sheet::Cargo) => {
                if self.tab == 2 {
                    6
                } else {
                    12
                }
            }
            Some(Sheet::Plans) if self.variant.is_some()=>6,
            Some(Sheet::Plans) => GROUPS[self.tab].len(),
            Some(Sheet::Bag) => match self.tab {
                0 => PACK.len(),
                1 => homestead::RECIPES.len(),
                2 => GARDEN.len(),
                3 => stone_panel::ACTIONS.len(),
                4 => seafaring::freight::ROUTES.len(),
                5 => workshop::progress::PLANS.len(),
                6 => workshop::progress::GOODS.len(),
                7..=9 => 10,
                10 => 6,
                FOOD_TAB => FOOD.len(),
                _ => unreachable!("invalid inventory tab"),
            },
            Some(Sheet::Quit) => 2,
            _ => [HOME.len(), 6, VIDEO.len(), GUIDE.len()][self.tab],
        }
    }
    pub fn move_by(&mut self, dx: i32, dy: i32) {
        let n = self.size() as i32;
        let width = match self.sheet {
            Some(Sheet::Plans) => 2,
            Some(Sheet::Store | Sheet::Cargo) => 3,
            Some(Sheet::Bag) if self.tab == 0 => PACK_COLUMNS as i32,
            _ => 1,
        };
        let i = self.focus as i32;
        if width == 1 && dx != 0 {
            self.cycle(dx);
            return;
        }
        self.food_notice.clear();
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
        self.variant=None;
        self.confirm_action=None;
        self.draft_notice.clear();
        self.food_notice.clear();
        if self.sheet == Some(Sheet::Quit) {
            return;
        }
        let n = if self.sheet == Some(Sheet::Plans) {
            GROUPS.len() as i32
        } else if self.sheet == Some(Sheet::Cargo) {
            3
        } else if self.sheet == Some(Sheet::Bag) {
            BAG_TABS.len() as i32
        } else if self.sheet == Some(Sheet::Store) {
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
            9 if w.tides[0] < 1 => Err("Cut and collect kelp first"),
            9 if w.controls.stamina >= 99.9 => Err("Stamina is full"),
            9 => {
                w.tides[0] -= 1;
                w.controls.stamina = (w.controls.stamina + 38.).min(100.);
                Ok("Ate kelp and restored stamina")
            }
            10 if w.tides[1] < 2 => Err("Collect two shells first"),
            10 => {
                w.tides[1] -= 2;
                w.bag.stone = w.bag.stone.saturating_add(3);
                Ok("Crushed shells into three pieces of lime stone")
            }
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
        self.desk.lettering=None;
        self.desk.variant=None;
        self.workshop.bp_discard();
        self.desk.confirm_action=None;
        self.desk.draft_notice.clear();
        self.desk.food_notice.clear();
        self.desk.report_notice = "";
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
            Cmd::Letter(i)=>self.letter_action(i),
            Cmd::Inventory => self.open_bag(
                0,
                PACK.iter()
                    .position(|&k| k == self.workshop.held_tool())
                    .unwrap_or(0),
            ),
            Cmd::Back if self.desk.variant.take().is_some() => {
                self.workshop.bp_discard();
                self.desk.draft_notice.clear();
                self.desk.focus=7
            }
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
                self.workshop.bp_discard();
                self.desk.variant=None;
                self.desk.tab = i;
                self.desk.food_notice.clear();
                self.desk.confirm_action=None;
                self.desk.draft_notice.clear();
                self.desk.focus = if self.desk.sheet == Some(Sheet::Pause) && i == 1 {
                    self.desk.layout
                } else {
                    0
                };
            }
            Cmd::Inspect(i) => {
                if self.desk.sheet == Some(Sheet::Bag) && self.desk.tab == FOOD_TAB && i < FOOD.len() {
                    self.desk.food_notice.clear();
                    self.desk.focus=i;
                }
            }
            Cmd::Row(i) => {
                if i >= self.desk.size() {
                    return;
                }
                self.desk.focus = i;
                match self.desk.sheet {
                    None => {}
                    Some(Sheet::Cargo) => self.cargo_transfer(i, self.desk.tab),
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
                        if self.desk.tab == FOOD_TAB {
                            self.eat(i);
                        } else if self.desk.tab>=8 && !self.workshop.sea.sailing(){
                            let w=&mut self.workshop;
                            let old=w.brew.page;
                            let message=match self.desk.tab{
                                8=>w.brew_action(i,self.cam),
                                9=>w.gem_action(i,self.cam).unwrap_or_else(|e|e),
                                _ if i==4||i==5=>{
                                    let res=w.rig_harpoon(i==5,self.cam);
                                    if let Ok(note)=res {
                                        w.save_at=Some(self.clock+0.25);self.sheet(None);self.tell(note);return;
                                    }
                                    res.unwrap_err()
                                }
                                _=>w.skills.help(i),
                            };
                            if w.brew.page!=old{self.desk.focus=0}
                            w.bag.notice=message;
                            w.save_at=Some(self.clock+0.3);
                        }else if self.desk.tab==7 && !self.workshop.sea.sailing(){
                            let old=self.workshop.arms.page;
                            if matches!(old,1|2)&&i==8 {
                                if let Some(c)=garrison::sites::dragon(self.cam){
                                    self.sheet(None);self.travel(c);
                                    self.workshop.bag.sitting=None;
                                    self.workshop.open=true;self.workshop.choose(36,c);
                                    self.workshop.controls=Default::default();
                                    self.tell("Defeat the dragon and search its hoard for a storm heart.".into());
                                }else{self.workshop.bag.notice="No accessible roost in this world.".into()}
                            }else{
                                let(msg,equip)=self.workshop.armory(i,self.cam);
                                if self.workshop.arms.page!=old{self.desk.focus=0;}
                                self.workshop.save_at=Some(self.clock+0.35);
                                if equip{self.sheet(None);self.tell(msg)}else{self.workshop.bag.notice=msg;}
                            }
                        }else if self.desk.tab>=5 && !self.workshop.sea.sailing(){
                            let w=&mut self.workshop;
                            let msg=if self.desk.tab==5 {w.metal(i,self.cam.eye).into()}else{w.market(i,self.cam.eye)};
                            w.bag.notice=msg; w.save_at=Some(self.clock+0.3);
                        } else if self.desk.tab == 4 {
                            self.sailing_choice(i);
                        } else if self.workshop.sea.sailing() {
                            self.workshop.bag.notice = "Leave the helm to use equipment".into();
                        } else if self.desk.tab == 0 {
                            self.sheet(None);
                            self.build_action(Build::Tool(PACK[i]))
                        } else if self.desk.tab == 3 {
                            self.stone_choice(i);
                        } else if self.desk.tab == 2 {
                            if i == 0 {
                                self.sheet(None);
                                self.desk_action(Cmd::Plans, w);
                                if self.desk.sheet == Some(Sheet::Plans) {
                                    self.desk.tab = 21;
                                    self.desk.focus = 0
                                }
                            } else {
                                let v = &mut self.workshop;
                                let note = v.garden.use_item(
                                    i,
                                    &mut v.herd.hp,
                                    &mut v.controls.stamina,
                                    &mut v.bag.grass,
                                );
                                v.bag.notice = note.into();
                                v.save_at = Some(self.clock + 0.3);
                            }
                        } else {
                            if i==2||i==3 {self.open_bag(5,if i==2{4}else if self.workshop.progress.pick==0{2}else{6})}
                            else {self.produce(i)}
                        }
                    }
                    Some(Sheet::Plans) => {
                        let k = GROUPS[self.desk.tab][i];
                        if k>=workshop::BOOK && self.drawing_action(i){return}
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
                                4 => self.desk.invert = !self.desk.invert,
                                _ => self.desk.auto_pickup = !self.desk.auto_pickup,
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
                                6 => self.find_fort(),
                                7 => self.find_vault(),
                                8 => self.find_trader(),9 => self.find_vein(),
                                _ => self.action(Action::Panel(Menu::Climate), w),
                            }
                        }
                        _ if matches!(i,7|8) => {
                            let spec = self.book.current.spec;
                            self.desk.report_notice = if feedback::open(self.cam,spec.seed,spec.generator,self.desk.layout,i==8) {
                                "Draft opened. Review it in your browser."
                            } else {
                                "Open Issues from the Start menu instead."
                            };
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
                                9 => self.sheet(Some(Sheet::Quit)),
                                _ => {}
                            }
                        }
                    },
                }
            }
        }
    }
    pub(super) fn desk_key(&mut self, k: K, w: &Window) {
        if self.desk.sheet == Some(Sheet::Plans) && k == K::Digit0 {
            self.build_action(Build::Tool(homestead::HAMMER));
            return;
        }
        if self.desk.sheet==Some(Sheet::Plans) && k==K::KeyP {
            self.desk_action(Cmd::Tab(BOOK_TAB),w);return
        }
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

// Small cutout illustrations. Scan rows batch into the UI's existing atlas draw.
fn cutout<'a>(ui: &'a mut Controls, x: f32, y: f32, scale: f32) -> impl FnMut(u32, &[(i32, i32)]) + 'a {
    let s = ui.s * scale;
    let (x,y)=(x/scale, y/scale);
    let painter=&mut *ui.p;
    move |color: u32, points: &[(i32, i32)]| {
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
                painter.rect(
                    (x + pair[0]) * s,
                    (y + row as f32) * s,
                    (pair[1] - pair[0]) * s + 0.35,
                    1.33 * s,
                    0.,
                    rgba(color, 1.),
                )
            }
        }
    }
}
fn equipment(ui: &mut Controls, x: f32, y: f32, k: usize) {
    let mut poly = cutout(ui, x, y, 1.);
    let rim = 0x28190f;
    let metal = 0x90a7b0;
    let edge = 0xe5f4f0;
    if matches!(k, 0 | 1 | 34..=36 | homestead::HAMMER) {
        poly(rim, &[(-17, 13), (9, -17), (14, -12), (-12, 18)]);
        poly(0xbe7031, &[(-16, 13), (9, -16), (12, -13), (-12, 17)]);
        poly(0xf2bf71, &[(-15, 13), (9, -15), (10, -14), (-14, 14)]);
    }
    match k {
        homestead::HAMMER => {
            poly(rim, &[(-6, -14), (-4, -18), (7, -15), (19, -4), (11, 5), (0, -6)]);
            poly(metal, &[(-5, -14), (-3, -16), (6, -14), (17, -4), (11, 3), (1, -7)]);
            poly(0x536672, &[(1, -7), (5, -9), (14, 0), (11, 3)]);
            poly(0xf0b75e, &[(2, -6), (9, -12), (11, -10), (4, -4)]);
            poly(edge, &[(10, 2), (16, -5), (18, -3), (12, 4)]);
        }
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
    if matches!(k, 0 | 1 | 34..=39 | 41 | homestead::HAMMER) {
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
        if let Some(editor)=&self.lettering{
            editor.draw(ui,w,h,pad);
            return;
        }
        if self.sheet == Some(Sheet::Plans) {
            self.plans(ui, w, h, work, pad, eye);
            return;
        }
        fill(ui, 0., 0., w, h, 0., 0x140b06, 0.42);
        if self.sheet == Some(Sheet::Cargo) {
            self.cargo(ui, x, y, work, pad);
            return;
        }
        if self.sheet == Some(Sheet::Store) {
            self.store(ui, x, y, work, pad);
            return;
        }
        if self.sheet == Some(Sheet::Quit) {
            inventory::panel(ui, x + 164., y + 149., 510., 214.);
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
                inventory::row(ui,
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
        let bag = self.sheet == Some(Sheet::Bag);
        self.frame(ui, x, y, work, pad);
        if bag && self.tab == FOOD_TAB {
            self.food(ui, x, y, work, pad);
        } else if bag && self.tab>=8{
            let right=x+309.;
            let tab=self.tab;
            let i=self.focus;
            for j in 0..self.size(){
                let row=match tab{
                    8=>work.brew.option(j),
                    9=>work.gem_option(j),
                    _ if j==4=>work.harpoon.label().into(),
                    _ if j==5=>"Reinforce harpoon".into(),
                    _=>work.skills.option(j)
                };
                inventory::row(ui, x+23.,y+113.+j as f32*33.,270.,30.,&row,cmd(Cmd::Row(j)),i==j);
                if tab==10 && j<4{
                    let frac=work.skills.progress(j);
                    fill(ui,x+29.,y+139.+j as f32*33.,258.,2.,1.,0x28140c,0.85);
                    if frac>0. {fill(ui,x+29.,y+139.+j as f32*33.,258.*frac,2.,1.,0xffcb70,1.)}
                }
            }
            let (title,help,stock)=match tab{
                8=>(work.brew.title(),work.brew.help(i),work.brew.summary()),
                9=>("Lapidary",work.gem_help(i),work.gem_summary()),
                _=>("Sea and field",if i<4{work.skills.help(i)}else{work.harpoon.help(i==5).into()},work.skills.summary())
            };
            ui.label(right,y+122.,23.,true,SEA,title);
            let line=|ui:&mut Controls, yy:f32,t:&str|{
                let mut row=String::new();let mut off=yy;
                for word in t.split(' '){
                    let width=ui.p.measure(15.*ui.s,false,&format!("{row} {word}"))/ui.s;
                    if width>500. {
                        ui.label(right,y+off,15.,false,LIGHT,&row);
                        row.clear();off+=18.;
                    }
                    if !row.is_empty(){row.push(' ')}
                    row.push_str(word)
                }
                ui.label(right,y+off,15.,false,LIGHT,&row);
            };
            line(ui,158.,&help);
            line(ui,208.,&stock);
            line(ui,254.,&format!("Fish bones {}     Prisms {}     Kelp {}     Shells {}",work.bones,work.skills.prisms,work.tides[0],work.tides[1]));
            let g=work.arms.goods;
            if tab==8 {
                line(ui,286.,&format!("Myrtle {}   Sunbloom {}   Coral {}   Water {}",g[1],g[3],g[4],work.garden.flask));
                line(ui,319.,&work.brew.batch_label());
                if let Some(fraction)=work.brew.completion(){
                    fill(ui,right,y+345.,484.,6.,3.,0x22130c,0.9);
                    if fraction>0.{fill(ui,right,y+345.,484.*fraction.clamp(0.,1.),6.,3.,0xffbe59,1.)}
                }
                line(ui,365.,&work.brew.effects());
                line(ui,411.,"Close inventory to ferment. Plans > Artisans builds stations.");
            }else if tab==9{
                line(ui,288.,&format!("{}    +{} damage    +{} guard",work.arms.label(),work.gem_damage(),work.gem_guard()));
                line(ui,331.,&format!("Stamina cost {:.0}%    Mana discount {:.0}",work.gem_stamina()*100.,work.gem_mana()));
                line(ui,373.,"Visit the gemologist at Port Saffron or build a lapidary bench from Plans > Artisans.");
            }else{
                line(ui,288.,"Strike small reef fish to recover bones. Follow the coral down past 24 m to find tide prisms.");
                line(ui,342.,"At a bench, use 2 fish bones with the tool rack ingredients to unlock Bench II.");
                line(ui,395.,"Return to the surface for air. A Pearl Lung potion slows your air use.");
            }
            ui.label(x+25.,y+452.,15.,true,SEA,&work.bag.notice);
        }else if bag&&self.tab==7 {
            let a=&work.arms;let right=x+305.;
            for i in 0..10 {
                inventory::row(ui, x+23.,y+113.+i as f32*33.,263.,30.,&a.option(i),cmd(Cmd::Row(i)),self.focus==i)
            }
            let line=|ui:&mut Controls,yy:f32,t:&str|ui.label(right,y+yy,16.,false,LIGHT,t);
            ui.label(right,y+124.,23.,true,SEA,["Weapons","Tools","Arrows and runes","Improve gear"][a.page]);
            line(ui,165.,&a.help(self.focus));
            line(ui,203.,&format!("{}    •    Shield {}",a.label(),if a.shield{"ready"}else{"off"}));
            let g=a.goods;
            line(ui,234.,&format!("Pine resin {}     Bog myrtle {}     Coal {}",g[0],g[1],g[2]));
            line(ui,264.,&format!("Sunbloom {}     Coral {}     Sea snail {}",g[3],g[4],g[5]));
            line(ui,294.,&format!("Swim bladder {}     Tea {}     Mana {:.0}",g[6],g[7],a.mana));
            line(ui,324.,&format!("Arrows {}     Poison {}     Using {}",a.arrows,a.venom,if a.poison{"poison"}else{"plain"}));
            line(ui,354.,if a.heart{"Storm heart recovered"}else{"The roost chest holds a storm heart."});
            line(ui,393.,"Gather with X or E. Fish for swim bladders.");
            line(ui,423.,"Skills lets you craft a harpoon for the spear slot.");
            ui.label(x+25.,y+452.,15.,true,SEA,&work.bag.notice);
        }else if bag && self.tab>=5{
            use workshop::progress::*;
            let p=&work.progress; let right=x+315.;
            let label=|ui:&mut Controls,y0:f32,t:&str|ui.label(right,y+y0,16.,false,LIGHT,t);
            let shop = if self.tab==6 {work.trade_info(eye,self.focus)}else{None};
            for i in 0..self.size(){
                let text=if self.tab==5 {PLANS[i].0}else{shop.as_ref().map_or(GOODS[i],|s|s.rows[i].as_str())};
                inventory::row(ui, x+23.,y+113.+i as f32*33.,263.,30.,text,cmd(Cmd::Row(i)),self.focus==i)
            }
            if self.tab==5{
                let (title,needs,desc)=PLANS[self.focus];
                ui.label(right,y+126.,23.,true,SEA,title);
                label(ui,171.,needs);label(ui,198.,desc);
                label(ui,250.,&format!("Bench {}     Pick {}     Axe {}",p.level+1,["Stone","Bronze","Iron"][p.pick as usize],["Wood","Bronze","Iron"][p.axe as usize]));
                label(ui,281.,&format!("Malachite {}    Hematite {}    Silver {}",p.ore[0],p.ore[1],p.ore[2]));
                label(ui,312.,&format!("Copper {}    Hardwood {}    Hide {}    Fangs {}",p.copper,p.wood,work.herd.hide,p.fang));
                label(ui,344.,&format!("Comfort {}    Rested {} seconds",work.comfort(eye),p.rested as u32));
                label(ui,381.,"Field guide   /   Find an ore seam");
                label(ui,409.,"Green first. Dig under the outcrop for more.");
            }else{
                let night=crate::island::borough::life::night();
                let intro=if night{"Shops are closed"}else{"Find a trader"};
                ui.label(right,y+126.,23.,true,SEA,shop.as_ref().map_or(intro,|s|s.title));
                label(ui,171.,shop.as_ref().map_or("View + Down or Shift+T visits a trader.",|s|s.greeting));
                label(ui,207.,&format!("Purse    {} coins     Health    {} / 100",p.coins,work.herd.hp));
                label(ui,235.,&format!("Logs {}    Stone {}    Hide {}    Kelp {}",work.timber,work.bag.stone,work.herd.hide,work.tides[0]));
                if let Some(shop)=shop {
                    label(ui,274.,&shop.status);
                    label(ui,305.,&shop.detail);
                    ui.label(right,y+340.,16.,true,SEA,&shop.order);
                    if let Some(order)=work.order_locator(eye) {
                        label(ui,391.,&order);
                    }else if let Some(hint)=garrison::sites::roost_hint(eye) {
                        label(ui,388.,&hint);
                        label(ui,413.,"The dragon guards a Storm heart.");
                    }
                }else{
                    if crate::island::world::active().generator>=12 {
                        label(ui,279.,"Trading hours    06:00 to 22:00");
                    }
                    label(ui,312.,"Enter a shop or meet its owner by the door.");
                    label(ui,345.,"Each shop takes one work order at a time.");
                    if crate::island::world::active().generator>=12{
                        label(ui,368.,"View + Y or Shift+N visits the next town.");
                    }
                    if let Some(order)=work.order_locator(eye) {label(ui,391.,&order);}
                }
            }
            ui.label(x+25.,y+452.,16.,true,SEA,&work.bag.notice);
        }else if bag && self.tab == 4 {
            self.sailing(ui, x, y, eye, work);
        } else if bag && self.tab == 3 {
            self.stone_panel(ui, x, y, eye, work);
        } else if bag && self.tab == 2 {
            let g = &work.garden;
            for (i, label) in GARDEN.iter().enumerate() {
                inventory::row(ui,
                    x + 25.,
                    y + 124. + i as f32 * 47.,
                    265.,
                    42.,
                    label,
                    cmd(Cmd::Row(i)),
                    self.focus == i,
                );
            }
            let ready = g
                .beds
                .iter()
                .filter(|b| b.k <= 162 && b.growth >= 1.)
                .count();
            let n = g.beds.iter().filter(|b| b.k <= 162).count();
            let pos = x + 315.;
            ui.label(
                pos,
                y + 127.,
                23.,
                true,
                SEA,
                &format!("{} beds     {} ready to harvest", n, ready),
            );
            for (j, v) in [
                format!(
                    "Planting seeds  {}       Water  {} / {}       Grass seeds  {}",
                    g.seeds,
                    g.flask,
                    if g.large { 9 } else { 4 },
                    work.bag.grass
                ),
                format!(
                    "Produce  {}       Preserves  {}       Meals  {}",
                    g.food, g.jars, g.meals
                ),
                format!(
                    "Cloth  {}       Leather  {}       Bandages  {}",
                    g.cloth, g.leather, g.wraps
                ),
                format!(
                    "HP  {}      Stamina  {:.0}      Wrist guard  {}",
                    work.herd.hp,
                    work.controls.stamina,
                    if g.guard { "Worn" } else { "None" }
                ),
            ]
            .iter()
            .enumerate()
            {
                ui.label(pos, y + 174. + j as f32 * 32., 16., true, LIGHT, v)
            }
            ui.label(
                pos,
                y + 323.,
                16.,
                true,
                GOLD,
                [
                    "Spend one seed to start a crop on dry soil.",
                    "Restore 12 health and 18 stamina.",
                    "Restore 25 health and 40 stamina.",
                    "Restore 55 health and refill stamina.",
                    "Restore 32 health.",
                    "Convert one produce or one grass seed into two seeds.",
                ][self.focus],
            );
            ui.label(
                pos,
                y + 365.,
                15.,
                false,
                MUTED,
                "Face a bed and interact to water it or pick ripe food.",
            );
            ui.label(
                pos,
                y + 391.,
                15.,
                false,
                MUTED,
                "Cut grass to find seeds. Fence the garden before dusk.",
            );
            ui.label(x + 29., y + 440., 16., true, SEA, &work.bag.notice);
        } else if bag && self.tab == 1 {
            for (i, (item, _, _)) in homestead::RECIPES.iter().enumerate() {
                inventory::row(ui,
                    x + 25.,
                    y + 116. + i as f32 * 29.,
                    265.,
                    27.,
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
            ui.label(
                pos,
                y + 396.,
                16.,
                true,
                LIGHT,
                &format!(
                    "Kelp   {}         Shells   {}",
                    work.tides[0], work.tides[1]
                ),
            );
            ui.label(pos, y + 368., 15., true, SEA, &work.bag.notice);
            ui.label(x+27.,y+446.,15.,true,LIGHT,&format!("HP   {}      Raw   {}      Roast   {}      Smoked   {}      Hides   {}      Fibre   {}      Resin   {}",work.herd.hp,work.herd.meat,work.camp.meals[0],work.camp.meals[1],work.herd.hide,work.camp.meals[2],work.camp.meals[3]));
        } else if bag {
            self.gear(ui, x, y, work, pad);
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
                        4 => format!("Invert Y    {}", if self.invert { "On" } else { "Off" }),
                        _ => format!(
                            "Auto pickup    {}",
                            if self.auto_pickup { "On" } else { "Off" }
                        ),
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
                inventory::row(ui,
                    x + 25.,
                    y + 115. + i as f32 * 35.,
                    280.,
                    32.,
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
                    0 if matches!(self.focus,7|8) => "Public GitHub issue",
                    1 => PRESETS[info],
                    2 => "Display",
                    3 if self.focus>=6 => "Strongholds and climbing",
                    3 => "First shelter",
                    _ => "Moonveil Shoals",
                },
            );
            let strikes=format!("{} / {}    or    Enter / R", b.primary, b.heavy);
            let tools=format!("{}    /    {}",b.place,b.remove);
            let pairs: &[(&str, &str)] = match self.tab {
                0 if matches!(self.focus,7|8) => &[
                    ("Open draft","Your game stays paused."),
                    ("Included","Build, seed, location, camera angle"),
                    ("","and controller preset."),
                    ("Screenshot","Backspace during play saves to"),
                    ("","Pictures / Moonveil. Attach it yourself."),
                    ("Privacy","Check details before posting publicly."),
                    ("","No files are attached automatically."),
                    ("",self.report_notice),
                ],
                1 if self.focus == 5 => &[
                    ("Auto pickup", if self.auto_pickup { "On" } else { "Off" }),
                    ("", "Collect wood, hides, meat, stone,"),
                    ("", "shells and kelp as you pass."),
                    ("Manual pickup", "X on Xbox or E on keyboard"),
                    ("", "Face a station to use it first."),
                    ("Underwater", "Equip a machete. Cut kelp or"),
                    ("", "lock onto a crab with RS."),
                    ("Dodge", "B with a machete, A on Classic"),
                    ("", "Or use Left Alt on the keyboard."),
                ],
                1 => &[
                    ("Move / look", "Left stick / right stick"),
                    ("Run / jump", if info==2 {"LS / B"} else {"LS / A"}),
                    ("Interact / gate", if info == 2 { "X  /  A" } else { b.use_key }),
                    ("Inventory", "Y or I     then LB or Q for Food"),
                    ("Light / heavy", &strikes),
                    ("Parry / hold guard", "LT or Q on land with a weapon"),
                    ("Roll / lock", if info==2 {"A / RS    or    Alt / L"}else{"B / RS    or    Alt / L"}),
                    ("Climb / dive", "LB / LT    or    Ctrl / C"),
                    ("Plans", if info==2 {"A     View + A with a weapon"}else{"B     View + B with a weapon"}),
                    ("Place / remove", &tools),
                    ("Turn / snap", if info==2 {"LT + right stick / LS or RS"}else{"LT or RT / LS or RS"}),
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
                3 if self.focus>=8 => &[("Trader","View + Down   /   Shift+T"),("Towns","View + Y   /   Shift+N"),("Trades","Use X or E beside the green light."),("Mining","Find a seam with Shift+J. Aim low."),("","Equip the pick to break ore."),("Bench","Open Inventory, then Bench."),("Fangs","Recover them from fallen guards."),("Rest","Claim a sheltered bed, then use it to sleep.")],
                3 if self.focus>=6 => &[
                    ("Next site", "View + Left   /   Shift+G"),
                    ("Red rings", "Enemy camps on the local map"),
                    ("Lock", "RS or L within seven metres"),
                    ("Chest", "Clear the guards, then X or E."),
                    ("Water exit", "Walk into the shallows to stand."),
                    ("Climb", "Hold LB or left Ctrl at a wall."),
                    ("Jump", "Lunge up for 28 stamina."),
                    ("Rest", "Hold still at an amber seam."),
                    ("Vault", "Cross the bridge. Climb the ledges"),
                    ("", "in the choir for a tideglass edge."),
                ],
                3 => &[
                    ("01   Timber", "Use Find a tree, then strike the trunk."),
                    ("", "Cut trunk, split logs, pick up wood."),
                    ("02   Soil", "Dig away plants or level a clear spot."),
                    ("03   Hammer", "In Plans, press 0 or Y to equip."),
                    ("04   Floor", "Spend 3 logs on a full floor or pier."),
                    ("05   Workbench", "Choose Camp in Plans. Place the"),
                    ("", "workbench on your floor for 4 logs."),
                    ("", "Build within 16 m of a workbench."),
                    ("06   Walls", "Aim at a floor edge. Rotate to turn."),
                    ("07   Roof", "Aim at the floor to cover a bay."),
                    ("08   Campfire", "3 logs and 6 stone. Sit to save."),
                ],
                _ => &[
                    ("Controller", PRESETS[info]),
                    ("Inventory", "Y or I     then LB or Q for Food"),
                    ("Light / heavy", &strikes),
                    ("Parry / hold guard", "LT or Q with a weapon on land"),
                    ("Climb / dive", "Hold LB / LT    or    Ctrl / C"),
                    ("Run", b.sprint),
                    ("Jump / rise", b.jump),
                    ("Building plans", if info == 2 { "A or Tab    then Y or 0 for hammer" } else { "B or Tab    then Y or 0 for hammer" }),
                    ("Place / remove", &tools),
                    ("Turn piece", b.rotate),
                    ("Stow", "View + X    or    B on keyboard"),
                ],
            };
            for (i, (k, v)) in pairs.iter().enumerate() {
                let top = y + 171. + i as f32 * 26.;
                ui.label(left, top, 14., true, MUTED, k);
                inventory::fit(ui, left + 151., top, 326., 15., false, LIGHT, v)
            }
        }
        self.footer(ui,x,y,pad);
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
        assert_eq!(keys, (0..workshop::BOOK+10).collect::<Vec<_>>());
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
    fn plans(
        &self,
        ui: &mut Controls,
        w: f32,
        h: f32,
        work: &workshop::Workshop,
        pad: bool,
        eye: Vec3,
    ) {
        let a = w - 366.;
        let b = (h - 552.) * 0.5;
        let cmd = |c| Action::Desk(c);
        let n = TABS.len();
        if self.tab==BOOK_TAB{
            self.drawings(ui,w,h,work,pad);
            return
        }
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
        let title = format!("{}  {}/{}", TABS[self.tab], self.tab + 1, n);
        let fs=(18.0f32).min(18.*198.*s/ui.p.measure(18.*s,true,&title));
        let tw=ui.p.measure(fs*s,true,&title)/s;
        ui.label(a+175.-tw*0.5,b+18.,fs,true,GOLD,&title);
        for (i, &k) in GROUPS[self.tab].iter().enumerate() {
            let x = a + 11. + 166. * (i % 2) as f32;
            let y = b + 58. + 57. * (i / 2) as f32;
            let on = i == self.focus;
            ui.button(x, y, 162., 53., "", cmd(Cmd::Row(i)), on);
            let price = if k >= 254 {
                seafaring::bill(seafaring::price_here(k, eye))
            } else {
                homestead::charge(k)
            };
            for (j, label) in [workshop::name(k), &price].iter().enumerate() {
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
            &if id >= 254 {
                format!(
                    "Wood {}    Stone {}    Fibre {}    Iron {}",
                    work.timber, work.bag.stone, work.camp.meals[2], work.bag.ingots
                )
            } else if id >= 205 {
                work.stone.status()
            } else if id >= 151 {
                format!(
                    "Seeds {}    Logs {}    Stone {}    Water {}",
                    work.garden.seeds, work.timber, work.bag.stone, work.garden.flask
                )
            } else {
                format!(
                    "Logs {}    Stone {}    Fibre {}    Resin {}",
                    work.timber, work.bag.stone, work.camp.meals[2], work.camp.meals[3]
                )
            },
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
        ui.button(a+14.,b+514.,127.,30.,if pad{"X   Blueprints"}else{"P   Blueprints"},cmd(Cmd::Tab(BOOK_TAB)),false);
        ui.button(a+146.,b+514.,110.,30.,if pad{"Y   Hammer"}else{"0   Hammer"},
            Action::Build(Build::Tool(homestead::HAMMER)), work.held_tool() == homestead::HAMMER);
        ui.button(a+261.,b+514.,72.,30.,"Back",cmd(Cmd::Back),false);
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
        let width = ui.p.measure(14. * s, true, msg) / s;
        let t = width.min((a - 52.).max(1.));
        ui.panel(x - t * 0.5 - 15., h - 63., t + 30., 37.);
        ui.label(x - t * 0.5, h - 54., 14. * t / width.max(1.), true, LIGHT, msg)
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
