use super::super::terrain::digging as dig;
use super::*;
use serde_json::{json, Value};

pub(in crate::island) mod skills;
pub(in crate::island) mod gems;
pub(in crate::island) mod brewing;
mod angling;
mod recovery;
mod masonry;
mod hammer;
mod fieldwork;
mod awakening_use;

fn station_near(k:usize,eye:Vec3)->bool {
    borough::near(k,eye,4.6) || furnish::all().iter().any(|i|i.s.k==k && i.s.p.distance_squared(eye)<4.6*4.6)
}
fn craft_name(k:usize)->Option<String> {
    (furnish::BREW..=furnish::LAPIDARY).contains(&k).then(||format!("Use {}",furnish::spec(k).name))
}
impl Pilot {
    fn craft_at(&mut self,k:usize){
        self.workshop.brew.page=if k==furnish::ENCHANT {2} else {0};
        self.open_bag(if k==furnish::LAPIDARY {9} else {8},0);
    }
}
mod deeds;
#[path = "../blueprints.rs"]
pub(in crate::island) mod blueprints;
mod drafting;
pub(super) use drafting::{BOOK, CAPTURE, ACTIONS, DESCRIPTIONS};
pub(in crate::island) mod armory;
pub(in crate::island) mod progress;
mod tests;
pub(in crate::island) use tests::review_site;
const START: u32 = 8;
const HAND: &[&str] = &["Wood axe", "Shovel", "Raise", "Level"];
const HELP: [&str; 10] = [
    "Fell the tree, cut the trunk into logs, split both and collect the wood.",
    "Aim down at the bank. Each scoop lowers the soil inside the ring.",
    "Add a layer of soil inside the ring. The edge blends into the bank.",
    "Select Level again to sample your footing. This height stays fixed while you move.",
    "Aim just beyond a deck to extend it over the water. Jump at an open side to board.",
    "Start on clear ground. Place the doorway on the side you want to enter.",
    "Aim at an edge of the floor. Rotate to choose another side.",
    "Face the floor at the entrance. Leave room to walk through the opening.",
    "Aim at the floor to cover it. Rotate to turn the ridge.",
    "Aim directly at a piece. Take off its roof and walls before removing the floor.",
];
fn blueprint(k: usize) -> usize {
    if k >= 80 {
        k - 49
    } else {
        k - 4
    }
}
pub(super) fn name(k: usize) -> &'static str {
    if k == garden::TILL { return "Till soil" }
    if k == garden::PATH { return "Dirt path" }
    if k == garden::GRADE { return "Level at aim" }
    if k == homestead::HAMMER { return "Hammer" }
    if k>=BOOK{return ACTIONS[k-BOOK]}
    if k>=furnish::FIRST{return furnish::spec(k).name}
    if k==36 && garrison::sites::relic_active(){return "Tideglass edge";}
    if k >= 254 {
        return seafaring::name(k);
    }
    if k >= 205 {
        return stone::name(k);
    }
    if k >= 151 {
        return garden::name(k);
    }
    if k >= 80 {
        construction::NAMES[blueprint(k)]
    } else if k >= 42 {
        campart::NAMES[k - 42]
    } else if k >= 34 {
        homestead::EXT[k - 34]
    } else if k < 4 {
        HAND[k]
    } else {
        construction::NAMES[k - 4]
    }
}

pub(super) fn help(k: usize) -> &'static str {
    if k == garden::TILL { return "Prepare a strip of dry soil. Plant root crops, pineapple or herbs here." }
    if k == garden::PATH { return "Press a dirt trail into dry ground. Sow grass to reclaim it." }
    if k == garden::GRADE { return "Sample the height under your aim. Re-select to set a new grade." }
    if k == homestead::HAMMER { return "Open Build. Place a floor or pier, then a workbench. Hold remove to salvage a piece." }
    if k == 26 { return "Place on a full floor or pier. Build within 16 m. Stand beside it to craft." }
    if k == 5 { return "Build with the hammer. Set a workbench on this floor to unlock nearby plans." }
    if k>=BOOK{return DESCRIPTIONS[k-BOOK]}
    if k>=furnish::FIRST{return furnish::spec(k).help}
    if k >= 80 {
        if k >= 254 {
            return seafaring::help(k);
        }
        if k >= 205 {
            return stone::help(k);
        }
        if k >= 151 {
            return garden::help(k);
        }
        return construction::advice(blueprint(k));
    }
    if k >= 42 {
        return camp::help(k - 42);
    }
    if k >= 34 {
        return homestead::TIPS[k - 34];
    }
    if k < 10 {
        return HELP[k];
    }
    match k - 4 {
        6 => "Full height boards with outside battens.",
        7 => "Close the lower half of an exposed edge.",
        8 => "Fit a low guard along a pier or balcony.",
        9 => "Fence an edge with upright timber stakes.",
        10 => "A wider passage for the front of a hall.",
        11 => "A slatted divider that lets light through.",
        12 => "Face this wall parallel to the thatch ridge ends.",
        13 => "An open bay with braced corners.",
        14 => "Diagonal struts across a whole bay.",
        15 => "A steep pitched roof with tied rushes.",
        16 => "Single slope. Rotate to turn the high side.",
        17 => "An open canopy with spaced rafters.",
        18..=23 => "Aim where it should stand. Leave a path to the door.",
        24 | 25 => "Choose the outer edge. Descends 1.36 m.",
        26 => "Double doors. Interact to open or shut.",
        27 => "Fixed shutters over a high window.",
        28 => "Single timber upright at the middle of an edge.",
        _ => "A header spanning the top of a bay.",
    }
}
#[derive(Clone, Copy)]
pub(super) enum Command {
    Toggle,
    Tool(usize),
    Turn,
    Reverse,
    Snap(bool),
    Clear,
    Gate,
    Interact,
    Use,
    Shore,
    Tree,
    Camp,
}
pub(super) struct Workshop {
    pub(super) recovery:recovery::Recovery,
    pub(in crate::island) skills: skills::Skills,
    pub(in crate::island) brew: brewing::Brewing,
    pub(in crate::island) gems: gems::Gems,
    pub(in crate::island) bones:u32,
    pub(in crate::island) harpoon:angling::Harpoon,
    pub(super) blueprints: blueprints::Library,
    pub(super) plan_index: usize,
    pub(super) survey_size: u8,
    pub(super) open: bool,
    pub(super) tool: usize,
    hammer: bool,
    last_plan: usize,
    pub(super) turn: u8,
    pub(super) snap: u8,
    pub(super) timber: u32,
    pub(in crate::island) arms:armory::Arms,
    pub(in crate::island) progress: progress::Progress,
    pub(super) tides: [u32; 2],
    pub(super) bag: homestead::Home,
    pub(super) sea: seafaring::Sea,
    pub(super) stone: stone::Stone,
    pub(super) garden: garden::Garden,
    pub(super) row_count: u8,
    pub(super) herd: foragers::Herd,
    pub(super) datum: Option<f32>,
    pub(super) hint: String,
    pub(super) rebuild: bool,
    pub(super) save_at: Option<f32>,
    pub(super) camp: camp::Camp,
    pub(super) actor: castaway::Actor,
    pub(super) controls: survival::Controls,
    pub(super) ghost: Mesh,
    sample:Option<((usize,u8),Mesh)>,
    guide: Mesh,
    pub(super) sound: u32,
}
impl Default for Workshop {
    fn default() -> Self {
        Self {
            recovery:Default::default(),skills:Default::default(), brew:Default::default(), gems:Default::default(), bones:0,harpoon:Default::default(),
            blueprints: Default::default(),
            plan_index: 0, survey_size: 1,
            open: false,
            tool: 0,
            hammer: false,
            last_plan: 5,
            turn: 0,
            snap: 0,
            timber: START,
            arms:armory::Arms::new(),
            progress: Default::default(),
            tides: [0; 2],
            bag: Default::default(),
            sea: Default::default(),
            stone: Default::default(),
            garden: Default::default(),
            row_count: 1,
            herd: Default::default(),
            datum: None,
            hint: String::new(),
            rebuild: false,
            save_at: None,
            camp: Default::default(),
            actor: Default::default(),
            controls: Default::default(),
            ghost: Default::default(),
            sample:None,
            guide: Mesh::default(),
            sound: 0,
        }
    }
}
impl Workshop {
    pub(super) fn plan_lock(&self)->Option<&'static str>{
        match self.tool{
            93..=99|105..=112 if self.progress.level<1=>Some("Needs bench II   /   Fit a tool rack"),
            113..=127 if self.progress.level<2=>Some("Needs bench III   /   Install bellows"),
            _=>None
        }
    }
    pub(super) fn load(&mut self, v: &Value) {
        *self = Self::default();
        self.timber = v["wood"]
            .as_u64()
            .and_then(|u| u.try_into().ok())
            .unwrap_or(START);
        survival::duel::reset_events();
        self.recovery=recovery::Recovery::load(&v["recovery45"]);
        self.skills=skills::Skills::load(&v["skills44"]);
        self.brew=brewing::Brewing::load(&v["brew"]);
        self.gems=gems::Gems::load(&v["gems"]);
        self.bones=v["fish_bones"].as_u64().unwrap_or(0).min(1_000_000) as u32;
        self.harpoon=angling::Harpoon::load(&v["harpoon"]);
        self.arms=armory::Arms::load(&v["equipment41"]);
        self.progress=progress::Progress::load(&v["frontier"]);
        logging::load(&v["trees"]);
        salvage::load(&v["reef"]);
        spider::load(&v["spiders"]);
        garrison::load(&v["forts"]);
        garrison::sites::load(&v["caches"]);
        quarry::load(&v["quarry"]);
        settlement::load(&v["settlement"]);
        self.tides = serde_json::from_value(v["tides"].clone()).unwrap_or_default();
        dig::load(&v["earth"]);
        construction::load(&v["structures"]);
        self.sea = seafaring::Sea::load(&v["seafaring"]);
        self.stone = stone::Stone::load(&v["stonework"]);
        self.camp = camp::Camp::load(&v["village"]);
        self.bag = homestead::Home::decode(&v["camp"]);
        self.herd = foragers::Herd::load(&v["foragers"]);
        husbandry::load(&v["gardens"]);
        self.garden = garden::Garden::load(&v["cultivation"]);
        furnish::load(&v["furniture42"]);
        borough::load(&v["borough"]);
        awakening::load(&v["awakening"]);
        self.blueprints=blueprints::Library::load(&v["blueprints"]);
        self.plan_index=self.bp_active().unwrap_or_else(||v["plan_index"].as_u64().unwrap_or(0) as usize).min(self.bp_list().len().saturating_sub(1));
        self.rebuild=true;
        self.last_plan = v["hammer_plan"].as_u64()
            .filter(|&k| k <= BOOK as u64 && hammer::uses_hammer(k as usize))
            .map_or(5, |k| k as usize);
        self.hammer = v["hammer"].as_bool().unwrap_or(false);
        self.choose(
            {
                let raw=v["selected"].as_u64().unwrap_or(0);
                let k=if (garden::TILL as u64..=garden::GRADE as u64).contains(&raw) {
                    raw as usize
                } else { raw.min(CAPTURE as u64) as usize };
                let version=v["v"].as_u64().unwrap_or(0);
                let k=if version<15 && k>=furnish::BREW {k+3}else{k};
                if version<16 && k>=548 {k+1}else{k}
            },
            Camera::new(),
        );
        self.restore_fieldwork(&v["fieldwork"]);
    }
    pub(super) fn save(&self) -> Value {
        let mut data=json!({"v":16,"hammer":self.hammer,"hammer_plan":self.last_plan,"recovery45":self.recovery.save(),"fish_bones":self.bones,"harpoon":self.harpoon.save(),"skills44":self.skills.save(),"brew":self.brew.save(),"gems":self.gems.save(),"borough":borough::save(),"furniture42":furnish::save(),"blueprints":self.blueprints.save(),"plan_index":self.plan_index,"equipment41":self.arms.save(),"frontier":self.progress.save(),"forts":garrison::save(),"caches":garrison::sites::save(),"settlement":settlement::save(),"quarry":quarry::save(),"spiders":spider::save(),"seafaring":self.sea.save(),"stonework":self.stone.save(),"cultivation":self.garden.save(),"tides":self.tides,"reef":salvage::save(),"village":self.camp.save(),"selected":self.tool,"gardens":husbandry::save(),"camp":self.bag.encode(),"foragers":self.herd.save(),"wood":self.timber,"trees":logging::save(),"earth":dig::save(),"structures":construction::save()});
        if awakening::active(){data["awakening"]=awakening::save();}
        data["fieldwork"]=self.save_fieldwork();
        data
    }
    pub(super) fn choose(&mut self, k: usize, c: Camera) {
        if k == homestead::HAMMER {
            self.equip_hammer(c);
            return;
        }
        self.controls.cancel();
        if k != 36 { self.controls.release(); }
        self.tool = if (garden::TILL..=garden::GRADE).contains(&k) { k } else { k.min(CAPTURE) };
        if homestead::hand(self.tool) {
            self.hammer = false;
        } else if hammer::uses_hammer(self.tool) {
            self.last_plan = self.tool;
        }
        self.snap = 0;
        self.turn = 0;
        self.datum = if self.tool == 3 && c.motion.foot {
            Some(terrain::walking_height(c.eye))
        } else {
            None
        };
        if self.tool == garden::GRADE { self.sample_grade(c); }
    }
    fn earth(&self, c: Camera) -> Result<Vec3, &'static str> {
        if !c.motion.foot && self.tool!=34 {return Err("Stand on land to shape the ground")}

        if !c.motion.foot && self.tool != 34 {
            return Err("Stand on land to shape the ground");
        }
        if self.sea.holder(homestead::equipment_for(self.tool)).is_some() {
            return Err("Retrieve the tool from your boat");
        }
        let p = if self.tool == 34 {
            dig::pick_target(c.eye, c.dir())?
        } else {
            dig::aim(c.eye, c.dir())?
        };
        if borough::reserved(p){return Err("Remove the building before changing its foundations")}
        if self.bag.protects(p, dig::RADIUS) || self.camp.protected(p, dig::RADIUS) {
            return Err("Move away from the fire ring");
        }
        if garden::protects(p, dig::RADIUS) {
            return Err("Move garden pieces before digging");
        }
        if construction::protects(p, dig::RADIUS) {
            return Err("Move away from the support posts");
        }
        if logging::protects(p, dig::RADIUS) {
            return Err("Chop the tree first to clear its roots");
        }
        if self.tool == 3 && self.datum.is_none() {
            return Err("Stand on land and select Level again");
        }
        if self.tool == garden::GRADE && self.datum.is_none() {
            return Err("Aim at open soil and select Level at aim again");
        }
        Ok(p)
    }
    fn trim(&mut self, c: Camera, seed: bool) -> Result<String, String> {
        let p = dig::aim(c.eye, c.dir())?;
        if p.distance(c.eye) > 4.6 {
            return Err("Move closer to the plants".into());
        }
        let harvested = husbandry::clear(p)?;
        self.sound = 1;
        let fibre=2+if self.tool==35{self.arms.levels[9].saturating_sub(1) as u32}else{0};
        self.camp.meals[2] += fibre;
        if harvested && seed {
            self.bag.grass += 1;
            self.garden.seeds += 1;
            Ok("Grass seed  +1   Planting seed  +1".into())
        } else {
            Ok(format!("Cleared ground   +{fibre} palm fibre"))
        }
    }
    pub(super) fn use_at(&mut self, c: Camera) -> Result<String, String> {
        if self.bag.sitting.is_some() {
            return Err("Stand up first".into());
        }
        if self.sea.holder(self.tool).is_some() {
            return Err("Retrieve the tool from the boat first".into());
        }
        if self.tool==34{
            if let Some(i)=self.progress.focus(c){
                self.sound=2;
                let mut msg=self.progress.mine(i)?;
                for _ in 3..self.arms.levels[7]{
                    if self.progress.veins[i].left==0{break}
                    msg.push_str(&format!("   {}",self.progress.mine(i)?));
                }
                return Ok(msg)
            }
        }
        if self.tool < BOOK { self.build_check(self.tool, c.eye)?; }
        if let Some(msg)=self.plan_lock(){return Err(msg.into())}
        match self.tool {
            garden::TILL | garden::PATH => return self.prepare_surface(c),
            garden::GRADE => (),
            151..=162 => return self.plant_row(c),
            BOOK.. => return self.use_draft(c),
            furnish::FIRST..BOOK => return self.use_furnishing(c),
            _ => (),
        }
        if self.tool==9{
            if let Some(item)=furnish::hit(c,5.8){
                let cost=furnish::spec(item.s.k).cost;
                furnish::remove(item.s)?;
                if item.s.k==357{borough::vacate(item.s.p)}
                self.pay_marine(cost,true);
                self.rebuild=true;
                self.sound=8;
                self.bag.invalidate();
                return Ok(format!("Recovered {}",seafaring::bill(cost)));
            }
            if let Some(t)=borough::hit(c,5.8){return self.recover_town_piece(t)}
        }
        if (254..=343).contains(&self.tool) {
            let note = self.marine_build(c)?;
            self.rebuild = true;
            return Ok(note);
        }
        if (205..=253).contains(&self.tool) {
            return self.start_masonry(c);
        }
        if (163..=204).contains(&self.tool) {
            let mut stock = self.stock();
            let (b, check) = self.garden.preview(
                c,
                self.tool,
                self.turn,
                self.bag.day,
                stock,
                &self.bag,
                &self.camp,
            );
            check?;
            let note = self.garden.place(b, &mut stock);
            self.apply_stock(stock);
            self.sound = 7;
            self.bag.invalidate();
            return Ok(note);
        }
        if self.tool == 9 {
            if let Some(site) = harbor::hit(c, 5.8) {
                let note = self.marine_remove(site)?;
                self.rebuild = true;
                return Ok(note);
            }
            if let Some(s) = routes::hit(c, 5.8) {
                return self.dismantle_masonry(s);
            }
            let mut stock = self.stock();
            if let Some(i) = self.garden.focus(c, true) {
                let note = self.garden.remove(i, &mut stock);
                self.apply_stock(stock);
                self.sound = 8;
                self.bag.invalidate();
                return Ok(note);
            }
            if let Some(res) = self.camp.remove(c, &mut stock) {
                self.apply_stock(stock);
                return res;
            }
            if let Some(i) = self.bag.near(c, true) {
                if self.camp.list.iter().any(|a| a.p == self.bag.sites[i].0) {
                    return Err("Remove the fire fittings first".into());
                }
                return Ok(self.bag.dismantle(i, &mut self.timber));
            }
        }
        if self.tool == 36 {
            let bonus=self.gem_damage()+self.brew.attack(self.arms.active)+if self.controls.heavy{[2,1,2,3,3,3][self.arms.active]}else{0};
            if self.arms.active>=4{return self.arms.fire_buffed(c,self.controls.lock,bonus,self.gem_mana())}
            if self.harpoon.ready() && self.arms.active==1 && !c.motion.foot && c.eye.y<0.30 {
                let tip=self.arms.levels[1] as u32;
                return self.harpoon.cast(c,self.controls.lock,bonus+tip.saturating_sub(1));
            }
            let ctrl = &self.controls;
            use tactics::Kind::*;
            if ctrl.lock.is_none() || ctrl.kind == Guard {
                if let Some(note)=garrison::strike_with(c,ctrl.lock,ctrl.combo,
                    bonus+self.arms.levels[self.arms.active].saturating_sub(1)as u32 +[0,0,1,2][self.arms.active]+if self.progress.silver{2}else{0},
                    if self.arms.active==1{1.49}else{0.},false){
                    self.controls.connect();
                    self.sound = 11;
                    return Ok(note);
                }
            }
            if ctrl.lock.is_none() || ctrl.kind == Spider {
                if let Some(msg) = spider::strike(c, ctrl.lock, ctrl.combo) {
                    self.controls.connect();
                    self.sound = 11;
                    return Ok(msg);
                }
            }
            if ctrl.lock.is_none() || ctrl.kind == Sentry {
                if let Some(ray) = wildlife::colonies::roost::strike(c, ctrl.lock, ctrl.combo) {
                    self.controls.connect();
                    self.sound = 11;
                    return Ok(if ray {
                        self.tides[1] = self.tides[1].saturating_add(2);
                        "Veil ray defeated. Found 2 shells in its wake."
                    } else {
                        self.bag.coal = self.bag.coal.saturating_add(1);
                        "Cave bat defeated. Dislodged 1 coal."
                    }
                    .into());
                }
                if ctrl.lock.is_some() {
                    return Err("Move closer to the cave defender".into());
                }
            }
            if ctrl.lock.is_none() || ctrl.kind == Crab {
                if let Some(note) = salvage::strike(c, ctrl.lock, ctrl.combo) {
                    self.controls.connect();
                    self.sound = 2;
                    return Ok(note);
                }
            }
            if ctrl.kind == Wild || ctrl.lock.is_none() {
                if let Some((msg,bones)) = quarry::strike(c,ctrl.lock,ctrl.combo,bonus) {
                    self.bones=self.bones.saturating_add(bones);
                    self.controls.connect();
                    self.sound = 2;
                    return Ok(msg);
                }
            }
            if ctrl.kind == Boar || ctrl.lock.is_none() {
                if let Some(note) = self.herd.strike_with(c, self.controls.lock, ctrl.combo) {
                    self.controls.connect();
                    self.sound = 2;
                    return Ok(note);
                }
            }
            if self.controls.lock.is_some() || !c.motion.foot {
                return Err("Out of reach".into());
            }
        }

        match self.tool {
            0 => {
                if logging::aim(c).is_none() && husbandry::aim(c).is_none() {
                    return self.trim(c, true);
                }
                let grade=if husbandry::aim(c).is_some(){0}else{logging::hardwood(c)};
                if grade>self.progress.axe{return Err(if grade==1{"Ironwood needs a bronze axe"}else{"Old ironwood needs an iron axe"}.into())}
                let (wood, mut note) = husbandry::fell(c, self.bag.edge)
                    .unwrap_or_else(|| logging::hit(c, self.bag.edge));
                if note.ends_with(" cuts") || note.contains("felled") || note.contains(" split ") {
                    self.skills.chop(self.progress.rested > 0.);
                }
                if note.contains("felled") {
                    if grade>0{self.progress.wood+=grade+1;note.push_str(&format!("   +{} hardwood",grade+1));}
                    if self.progress.axe==2 { let n=self.arms.levels[8].saturating_sub(2).max(1)as u32; self.timber+=n;note.push_str(&format!("   +{n} timber")); }
                    self.camp.meals[2] += 4;
                    self.camp.meals[3] += 3;
                    note.push_str("   +4 fibre   +3 resin");
                    self.bag.drops = self.bag.drops.wrapping_add(1);
                    if self.bag.drops == 1
                        || world::mix(world::active().seed ^ self.bag.drops as u64) % 3 == 0
                    {
                        self.bag.seeds += 1;
                        note.push_str("    Tree seed  +1");
                    }
                }
                note = note.replace("timber", "logs");
                {
                    self.sound = if note.contains("felled") {
                        4
                    } else if wood > 0 {
                        9
                    } else {
                        1 + (c.t * 100.) as u32 % 3
                    };
                }
                self.timber = self.timber.saturating_add(wood);
                Ok(note)
            }
            35 | 36 => self.trim(c, self.tool == 36),
            37 | 38 => self.sow(c),
            41 => Ok("The torch stays lit while equipped above water".into()),
            42..=79 => {
                let mut stock = self.stock();
                let note = self
                    .camp
                    .place(c, self.tool - 42, self.turn, &self.bag, &mut stock)?;
                self.apply_stock(stock);
                self.bag.invalidate();
                self.sound = 7;
                Ok(note)
            }
            39 | 40 => {
                let p = dig::aim(c.eye, c.dir())?;
                if self.camp.protected(p, 1.) || garden::protects(p, 1.) {
                    return Err("Clear space around the fire".into());
                }
                self.bag.build(c, self.tool, &mut self.timber)
            }
            1..=3 | 34 | garden::GRADE => {
                let p = self.earth(c)?;
                let (tool, msg) = match self.tool {
                    34 => (dig::Tool::Pick, "Chipped stone"),
                    1 => (dig::Tool::Dig, "Dug into the bank"),
                    2 => (dig::Tool::Raise, "Raised the bank"),
                    _ => (
                        dig::Tool::Level(self.datum.unwrap_or(p.y)),
                        "Graded the soil",
                    ),
                };
                let yield_count = dig::apply(p, tool)?;
                self.garden.erase_surface(p, dig::RADIUS + 1.12);
                self.bag.invalidate();
                husbandry::disturb(p, dig::RADIUS * 0.86);
                if self.tool == 34 {
                    self.sound = 2;
                    let n = yield_count as u32 + u32::from(self.bag.tempered && yield_count > 0);
                    self.bag.stone = self.bag.stone.saturating_add(n);
                    return Ok(format!("Stone  +{n}    /    {} carried", self.bag.stone));
                }
                self.sound = if self.tool == 1 { 5 } else { 6 };
                if self.tool==1 && self.arms.levels[10]>1 {let n=self.arms.levels[10]as u32-1;self.bag.stone=self.bag.stone.saturating_add(n);return Ok(format!("{msg}   /   Recovered {n} stone"))}
                Ok(msg.into())
            }
            k => {
                if matches!(k, 4 | 5 | 80..=89 | 134) && self.bag.sites.len() > 0 {
                    if let Some(pos) =
                        construction::focus_snap(c.eye, c.dir(), blueprint(k), self.turn, self.snap)
                    {
                        if self.bag.protects(pos, 2.1) {
                            return Err("Leave space around the fire".into());
                        }
                    }
                }
                if let Some(msg) = construction::protected(
                    &self.camp,
                    c.eye,
                    c.dir(),
                    blueprint(k),
                    self.turn,
                    self.snap,
                ) {
                    return Err(msg.into());
                }
                if k == 9
                    && construction::aimed_support(c.eye, c.dir()).is_some_and(|p| {
                        self.sea.fleet.boats.iter().any(|b| {
                            b.moor.is_some_and(|q| {
                                (q.x - p.x).abs() <= 1.60
                                    && (q.z - p.z).abs() <= 1.60
                                    && (q.y - p.y).abs() < 0.35
                            })
                        })
                    })
                {
                    return Err("Cast off before dismantling this deck".into());
                }
                let note = construction::act(
                    c.eye,
                    c.dir(),
                    blueprint(k),
                    self.turn,
                    &mut self.timber,
                    self.snap,
                )?;
                self.sound = if k == 9 { 8 } else { 7 };
                self.rebuild = true;
                self.bag.invalidate();
                Ok(note.into())
            }
        }
    }
    fn preview(&mut self, c: Camera, show: bool) {
        self.ghost.vtx.clear();
        self.ghost.idx.clear();
        self.ghost.soft.clear();
        self.ghost.blocks.clear();
        let mesh = &mut self.guide;
        mesh.vtx.clear();
        mesh.idx.clear();
        mesh.blocks.clear();
        mesh.soft.clear();
        logging::draw(mesh, c, show && self.tool == 0);
        if !show {
            return;
        }
        self.hint = match self.tool {
            garden::TILL | garden::PATH => self.surface_preview(c),
            BOOK..=homestead::HAMMER => self.draft_preview(c),
            furnish::FIRST..BOOK => self.furnishing_preview(c),
            9 if furnish::hit(c,5.8).is_some() => {
                let item=furnish::hit(c,5.8).unwrap();
                furnish::draw(&mut self.ghost,&item);
                camp::color(&mut self.ghost,false);
                format!("Remove {}",name(item.s.k))
            }
            254..=343 => self.marine_preview(c),
            205..=253 => self.stone_ghost(c),
            9 if borough::hit(c,5.8).is_some() => {
                let t=borough::hit(c,5.8).unwrap();
                if t.k()>=344{furnish::draw(&mut self.ghost,&t.item);camp::color(&mut self.ghost,t.owned)}
                if t.owned{format!("Dismantle {}   /   {}",name(t.k()),t.name())}else{format!("Claim {} first",t.name())}
            }
            9 if harbor::hit(c, 5.8).is_some() => {
                let site = harbor::hit(c, 5.8).unwrap();
                site.draw(&mut self.ghost, c);
                camp::color(&mut self.ghost, false);
                format!(
                    "Dismantle {}    /    {}",
                    name(site.k),
                    homestead::charge(site.k)
                )
            }
            9 if routes::hit(c, 5.8).is_some() => {
                let s = routes::hit(c, 5.8).unwrap();
                s.draw(&mut self.ghost);
                camp::color(&mut self.ghost, false);
                format!(
                    "{}    /    Recover {}",
                    stone::name(s.k),
                    stone::charge(s.k)
                )
            }
            151..=162 => self.crop_preview(c),
            k @ 163..=204 => {
                let (mut b, result) = self.garden.preview(
                    c,
                    k,
                    self.turn,
                    self.bag.day,
                    self.stock(),
                    &self.bag,
                    &self.camp,
                );
                b.growth = 0.54;
                b.render(&mut self.ghost);
                camp::color(&mut self.ghost, result.is_ok());
                result.unwrap_or_else(|s| s).into()
            }
            9 if self.garden.focus(c, true).is_some() => {
                let b = self.garden.beds[self.garden.focus(c, true).unwrap()];
                b.render(&mut self.ghost);
                camp::color(&mut self.ghost, false);
                format!("Remove {}", name(b.k))
            }
            0 => husbandry::aim(c)
                .or_else(|| logging::aim(c))
                .map(|(_, desc)| desc)
                .unwrap_or_else(|| "Aim at a tree or choose Find tree".into()),
            39 | 40 => {
                let (p, ok) = camp::ground(c);
                let result = if !ok {
                    Err("Aim at nearby ground")
                } else if self.camp.protected(p, 1.) {
                    Err("Clear space around the fire")
                } else {
                    self.bag.place(c, p, self.tool, self.timber)
                };
                hearth::preview(&mut self.ghost, p, self.tool == 40);
                camp::color(&mut self.ghost, result.is_ok());
                result.err().unwrap_or("Ready to build").into()
            }
            41 => "Carry above water to light the way".into(),
            42..=79 => {
                let (v, valid) =
                    self.camp
                        .site(c, self.tool - 42, self.turn, &self.bag, self.stock());
                campart::draw(&mut self.ghost, v.k, v.p, v.r, c.t, true, 0);
                camp::color(&mut self.ghost, valid.is_ok());
                valid.err().unwrap_or("Ready to build").into()
            }
            36 if self.controls.lock.is_some() => {
                "Locked on    /    Move sideways to circle".into()
            }
            36 if !c.motion.foot => "Dive    /    Aim at a kelp stem or lock onto a crab".into(),
            36 => "Time your next strike during recovery".into(),
            37 | 38 => self.seed_preview(c),
            35 => match dig::aim(c.eye, c.dir()) {
                Ok(p) => {
                    hearth::guide(&mut self.guide, p, p.y > 0.3, false);
                    help(self.tool).into()
                }
                Err(e) => e.into(),
            },
            9 if self.camp.closest(c, true).is_some() => {
                let v = self.camp.list[self.camp.closest(c, true).unwrap()];
                campart::draw(&mut self.ghost, v.k, v.p, v.r, c.t, true, 0);
                camp::color(&mut self.ghost, false);
                format!("Remove {}", campart::NAMES[v.k])
            }
            9 if self.bag.near(c, true).is_some() => {
                let i = self.bag.near(c, true).unwrap();
                let (p, f) = self.bag.sites[i];
                hearth::guide(&mut self.guide, p, false, f);
                "Dismantle and recover stone and logs".into()
            }
            1..=3 | 34 | garden::GRADE => {
                let check = self.earth(c);
                if let Some(at) = check.ok().or_else(|| dig::target(c.eye, c.dir())) {
                    let col = if check.is_ok() {
                        vec3(0.06, 2.7, 1.5)
                    } else {
                        vec3(3., 0.12, 0.03)
                    };
                    let first = self.guide.vtx.len() as u32;
                    for j in 0..48 {
                        let a = j as f32 * std::f32::consts::TAU / 48.;
                        for r in [0.963, 1.] {
                            let p = at + vec3(a.sin(), 0., a.cos()) * dig::RADIUS * r;
                            self.guide.v(
                                p.with_y(terrain::floor(p.x, p.z) + 0.045),
                                Vec3::Y,
                                col,
                                2.,
                                0.,
                            );
                        }
                        let s = first + 2 * j;
                        let t = first + 2 * ((j + 1) % 48);
                        self.guide.quad(s, t, t + 1, s + 1);
                        self.guide.quad(s + 1, t + 1, t, s);
                    }
                }
                match check {
                    Ok(p) if matches!(self.tool, 3 | garden::GRADE) => format!(
                        "Level to {:.2} m     Ground {:.2} m",
                        self.datum.unwrap_or(p.y),
                        p.y
                    ),
                    Ok(p) => format!(
                        "{}     Ground {:.2} m {} sea level",
                        name(self.tool),
                        p.y.abs(),
                        if p.y < 0. { "below" } else { "above" }
                    ),
                    Err(msg) => msg.into(),
                }
            }
            k => {
                let mut blocked = construction::protected(
                    &self.camp,
                    c.eye,
                    c.dir(),
                    blueprint(k),
                    self.turn,
                    self.snap,
                );
                if matches!(k, 4 | 5 | 80..=89 | 134)
                    && construction::focus_snap(c.eye, c.dir(), blueprint(k), self.turn, self.snap)
                        .is_some_and(|p| self.bag.protects(p, 2.1))
                {
                    blocked = Some("Leave space around the fire")
                }
                let blocked=self.plan_lock().or(blocked);
                construction::preview(
                    &mut self.ghost,
                    c.eye,
                    c.dir(),
                    blueprint(k),
                    self.turn,
                    self.timber,
                    self.snap,
                    blocked,
                )
                .into()
            }
        };
        self.hammer_preview(c.eye);
        if hammer::uses_hammer(self.tool) && !matches!(self.tool,9|BOOK..) {
            if let Some(base)=construction::nearest_bench(c.eye,19.) {
                let mesh=&mut self.guide;
                let color=if (c.eye-Vec3::Y*walking::EYE).distance(base)<=16. {vec3(0.36,0.82,0.52)}else{vec3(1.,0.42,0.13)};
                let first=mesh.vtx.len() as u32;
                for j in 0..96 {
                    let a=(std::f32::consts::TAU/96.)*j as f32;
                    let axis=vec3(a.sin(),0.,a.cos());
                    let p=base+axis*16.;
                    let point=p.with_y(terrain::floor(p.x,p.z).max(0.)+0.07);
                    for side in [-0.045,0.045] {mesh.v(point+axis*side,Vec3::Y,color,2.,0.);}
                    let a=first+2*j;let b=first+2*((j+1)%96);
                    mesh.quad(a,b,b+1,a+1);mesh.quad(a+1,b+1,b,a);
                }
            }
        }
    }
}
fn aim_from(mut c: Camera, eye: Vec3, target: Vec3) -> Camera {
    let d = (target - eye).normalize_or_zero();
    c.eye = eye;
    c.yaw = d.x.atan2(-d.z);
    c.pitch = d.y.asin();
    c.float = false;
    c.motion = Default::default();
    c.motion.foot = true;
    c.fov = 72.;
    c
}
fn at_tree(c: Camera) -> Option<Camera> {
    // Prefer a trunk with a clear apron. A valid standing point alone can
    // put the player on a thin ledge looking straight into a cliff.
    let mut fallback = None;
    for p in logging::approaches(c.eye) {
        let open = (0..8)
            .filter(|i| {
                let a = *i as f32 * std::f32::consts::FRAC_PI_4;
                let q = p + vec3(a.cos(), 0., a.sin()) * 1.45;
                (terrain::rock_top(q.x, q.z) - p.y).abs() < 1.08
            })
            .count()
            >= 6;
        if !open && fallback.is_some() {
            continue;
        }
        for r in [2.5, 3.25, 1.95, 3.85] {
            for i in 0..24 {
                let a = i as f32 * 2.399963;
                let foot = p + vec3(a.cos(), 0., a.sin()) * r;
                let y = terrain::height(foot.x, foot.z);
                if y < -0.58 || (y - p.y).abs() > 1.6 {
                    continue;
                }
                let test = aim_from(c, foot.with_y(y + walking::EYE), p + Vec3::Y * 1.14);
                if walking::valid(test) && logging::aim(test).is_some() {
                    fallback.get_or_insert(test);
                    if open && y > 0.24 && (y - p.y).abs() < 0.88 {
                        let d = (foot - p).with_y(0.).normalize_or_zero();
                        if [-3.7, -1.65, 1., 2.9, 4.7, 5.7].into_iter().all(|t| {
                            let q = p + d * t;
                            terrain::rock_top(q.x, q.z) < p.y + 1.05
                        }) {
                            return Some(test);
                        }
                    }
                }
            }
        }
    }
    fallback
}
pub(super) fn shore(c: Camera) -> Option<Camera> {
    let mut fallback = None;
    let mut best = None;
    let mut score = f32::MAX;
    for (_, p) in littoral::stops() {
        let Some(site) = beach_arrival(c, p) else {
            continue;
        };
        fallback.get_or_insert(site);
        let out = littoral::toward_water(p).normalize_or_zero();
        let dir = if out.x.abs() > out.z.abs() {
            Vec3::X * out.x.signum()
        } else {
            Vec3::Z * out.z.signum()
        };
        let d = logging::near(site.eye)
            .map_or(50., |t| t.distance(site.eye))
            .min(60.);
        if d * 0.08 > score {
            continue;
        }
        for shift in [0., -2., 2., -4., 4.] {
            for dist in [0., -1.25, 1.25, 2.5, -2.5] {
                let mut aim = p + dir * dist + dir.cross(Vec3::Y) * shift;
                aim.y = terrain::height(aim.x, aim.z);
                if !(-0.1..=3.).contains(&aim.y) {
                    continue;
                }
                let back = aim - dir * 3.;
                let y = terrain::height(back.x, back.z);
                if !(0.1..=5.).contains(&y) {
                    continue;
                }
                let test = aim_from(c, back.with_y(y + walking::EYE), aim);
                if !walking::valid(test) {
                    continue;
                }
                if let Some(fit) = construction::shore_fit(test.eye, test.dir(), dir) {
                    let cost = d * 0.08 + fit;
                    if cost < score {
                        score = cost;
                        best = Some(test)
                    }
                }
            }
        }
        if score < 1.35 {
            break;
        }
    }
    best.or(fallback)
}
impl Pilot {
    pub(super) fn build_action(&mut self, a: Command) {
        if matches!(a, Command::Clear) && self.desk.sheet.is_some() {
            return;
        }
        if self.workshop.recovery.left>0.{return}
        if self.workshop.sea.sailing() {
            self.tell("Leave the helm before using tools".into());
            return;
        }
        let equipped = match a {
            Command::Tool(i) => Some(i),
            Command::Toggle if !self.workshop.open => Some(self.workshop.tool),
            Command::Use => Some(self.workshop.tool),
            _ => None,
        };
        if let Some(b) = equipped.and_then(|k| self.workshop.sea.holder(k).or_else(|| self.workshop.sea.holder(homestead::equipment_for(k)))) {
            self.tell(format!("Retrieve the tool from {} #{}", name(b.k), b.id));
            return;
        }
        if self.book.busy() || self.menu == Menu::World {
            return;
        }
        if self.book.current.spec.generator < 10 {
            self.tell("Create a new island in Worlds to build on land".into());
            return;
        }
        self.stop_replay();
        self.drag = false;
        self.hud = true;
        self.menu = Menu::None;
        self.book.current.drift = false;
        self.climb = 0;
        self.paused = false;
        self.expiry = 0.;
        match a {
            Command::Toggle => {
                self.workshop.controls.cancel();
                self.workshop.open = !self.workshop.open;
                if !self.workshop.open {
                    self.workshop.controls.lock = None;
                }
                self.hits.clear()
            }
            Command::Tool(i) => {
                if i != 36 {
                    self.workshop.controls.lock = None;
                }
                self.workshop.open = true;
                self.workshop.choose(i, self.cam)
            }
            Command::Snap(next) if (151..=162).contains(&self.workshop.tool) => {
                let n = self.workshop.row_count.clamp(1,3);
                self.workshop.row_count = 1 + (n - 1 + if next {1} else {2}) % 3;
            }
            Command::Turn | Command::Reverse | Command::Snap(_) if self.workshop.tool==CAPTURE => {
                self.workshop.survey_size=(self.workshop.survey_size+if matches!(a,Command::Turn|Command::Snap(true)){1}else{4})%5;
            }
            Command::Turn => self.workshop.turn = (self.workshop.turn + 1) % 4,
            Command::Reverse => self.workshop.turn = (self.workshop.turn + 3) % 4,
            Command::Snap(next) => {
                if matches!(self.workshop.tool,4|5|6|7|10..=18|28..=33|80..=115|131..=142|205..=260|266..=544)
                {
                    let n = if matches!(self.workshop.tool, 4 | 5 | 80..=89 | 134 | 205..=544) {
                        6
                    } else {
                        5
                    };
                    self.workshop.snap = (self.workshop.snap + if next { 1 } else { n - 1 }) % n;
                    if self.workshop.tool < 205 {
                        self.workshop.turn = 0;
                    }
                } else {
                    self.workshop.turn = (self.workshop.turn + if next { 1 } else { 3 }) % 4
                }
            }
            Command::Clear => {
                if !self.workshop.open || self.workshop.controls.lock.is_some() {
                    return;
                }
                let old = self.workshop.tool;
                self.workshop.tool = 9;
                self.build_action(Command::Use);
                self.workshop.tool = old;
            }
            Command::Interact => {
                self.interact();
            }
            Command::Gate => {
                if let Some(msg) = construction::gate(self.cam.eye, self.cam.dir()) {
                    self.workshop.rebuild = true;
                    self.workshop.save_at = Some(self.clock + 0.6);
                    self.tell(msg.into());
                } else {
                    self.tell("Aim at a gate within 4 m".into());
                }
            }
            Command::Camp => {
                if let Some((origin, out)) = construction::landing() {
                    let c = aim_from(self.cam, origin, origin + out - Vec3::Y * 0.18);
                    if walking::valid(c) {
                        self.travel(c)
                    } else {
                        self.tell("The landing is obstructed".into())
                    }
                } else {
                    self.tell("Place a floor or pier to set your camp".into())
                }
            }
            Command::Shore => {
                if let Some(c) = shore(self.cam) {
                    self.travel(c);
                    self.workshop.choose(5, c)
                } else {
                    self.jump_beach();
                }
            }
            Command::Tree => {
                self.workshop.choose(0, self.cam);
                if let Some(c) = at_tree(self.cam) {
                    self.travel(c)
                } else {
                    self.tell(
                        "No clear approach here. Try the shore or move closer to a grove.".into(),
                    )
                }
            }
            Command::Use => {
                if !self.workshop.open {
                    return;
                }
                if self.workshop.controls.rolling > 0. && self.workshop.tool != 36 {
                    return;
                }
                if matches!(self.workshop.tool, 0 | 36) {
                    self.queue_strike();
                    return;
                }
                if matches!(self.workshop.tool,1..=3|34..=38|151..=162|garden::TILL|garden::PATH|garden::GRADE) {
                    self.workshop.actor.swing()
                }
                let hammer_strike = hammer::uses_hammer(self.workshop.tool);
                let msg = match self.workshop.use_at(self.cam) {
                    Ok(note) => {
                        if hammer_strike {
                            self.workshop.actor.swing();
                        }
                        self.workshop.save_at = Some(self.clock + 1.0);
                        note
                    }
                    Err(note) => note,
                };
                self.tell(msg);
                self.expiry = self.clock + 1.5;
            }
        }
    }
    pub(super) fn update_tools(&mut self, r: &mut Render, c: Camera, ready: bool) {
        r.under_roof = self.cam.eye.y > -0.5 && self.workshop.camp.covered(self.cam.eye);
        if self.book.busy() {
            return;
        }
        let dirty = std::mem::take(&mut self.workshop.rebuild);
        r.sync_site(dirty);
        borough::life::set_clock(self.cam);
        borough::dawn(self.workshop.bag.day);
        r.refresh_towns(self.cam.eye);
        let choosing = self.desk.sheet == Some(dashboard::Sheet::Plans);
        if self.desk.variant.is_none() && self.workshop.bp_staged()>0 {self.workshop.bp_discard()}
        let physical = self.cam;
        self.workshop.controls.lens = Some(c);
        r.combat_focus = self.workshop.controls.focus();
        let selected = self.workshop.tool;
        if self.desk.tools.removing(){self.workshop.tool=9}
        if choosing {
            let plan=self.desk.plan();
            self.workshop.tool = if self.desk.variant.is_some() {BOOK+2} else if (CAPTURE+1..BOOK+10).contains(&plan) {BOOK} else {plan}
        }
        let show_preview = ready
                && !self.paused
                && (choosing || self.workshop.open)
                && (!choosing || self.desk.palette_preview())
                && self.hud
                && self.menu == Menu::None
                && self.workshop.bag.sitting.is_none();
        self.workshop.preview(physical, show_preview);
        if choosing && show_preview && (furnish::FIRST..BOOK).contains(&self.workshop.tool){
            self.workshop.catalog_preview()
        }
        if let (true,Some((slot,k)))=(choosing && show_preview,self.desk.variant){
            let w=&mut self.workshop;
            w.hint=w.bp_variant_preview(physical,w.plan_index,slot,k,w.turn);
        }
        if self.workshop.bp_active().is_some() && (self.workshop.tool!=BOOK || !(choosing||self.workshop.open)) && !self.paused && ready {
            let mut preview=std::mem::take(&mut self.workshop.ghost);
            self.workshop.bp_draw_active(&mut preview,physical);
            self.workshop.ghost=preview;
        }
        self.workshop.tool = selected;
        if self.book.current.spec.generator >= 10 {
            let work = &mut self.workshop;
            work.deck_preview(physical);
            awakening::draw(&mut work.guide,c);
            husbandry::draw(&mut work.guide, c);
            work.garden.draw(&mut work.guide, c);
            harbor::draw(&mut work.guide, c);
            work.sea.fleet.draw(&mut work.guide, c);
            fishery::draw(&mut work.guide, c);
            work.progress.seed();
            work.progress.draw(&mut work.guide,c);
            work.skills.draw(&mut work.guide,c);
            work.recovery.draw(&mut work.guide,c);
            work.harpoon.draw(&mut work.guide,c);
            work.arms.draw(&mut work.guide,c);
            work.actor.gear=work.arms.equipment(work.held_tool());
            work.actor.set_combat(work.controls.guarding,work.controls.heavy,work.controls.attack);
            work.bag.draw(&mut work.guide, c);
            work.camp.draw(&mut work.guide, c);
            salvage::draw(&mut work.guide, c);
            quarry::draw(&mut work.guide, c);
            spider::draw(&mut work.guide, c);
            climbing::draw(&mut work.guide,c);
            garrison::sites::draw(&mut work.guide,c);
            garrison::draw(&mut work.guide,c);
            work.actor.climbing=work.controls.grip.active() ||
                (self.book.diagnostics && physical.motion.foot && (physical.motion.fall+0.001).abs()<1.0e-6);
            wildlife::colonies::roost::draw(&mut work.guide, c);
            work.herd.draw(&mut work.guide, c);
            work.actor.set_hide(work.camp.mantle);
            work.actor.set_targeted(work.controls.lock.is_some());
            if ready && !work.sea.sailing() {
                let held = (work.open && !choosing && !work.controls.grip.active()).then_some(work.held_tool());
                if let Some(tip) = work.actor.draw(
                    &mut work.guide,
                    physical,
                    c,
                    held,
                    work.bag.sitting.is_some(),
                ) {
                    hearth::lamp(tip, c, true)
                }
            }
        } else {
            hearth::draw(&mut self.workshop.guide, c, &[])
        }
        r.tool_mesh(&self.workshop.guide);
        r.placement_mesh(&self.workshop.ghost);
        if self.workshop.save_at.is_some_and(|t| self.clock >= t) {
            self.workshop.save_at = None;
            self.save_now();
        }
    }
}

// Resolve the same reticle hit for the prompt and the input. A nearby stone
// or a loose log must not intercept an intentional station interaction.
fn aimed_station(w: &Workshop, c: Camera) -> Option<bool> {
    if !c.motion.foot { return None; }
    let bench = construction::aimed_bench(c.eye, c.dir());
    let forge = w.bag.sites.iter()
        .filter(|(p, f)| *f && p.distance_squared(c.eye) < 4.45 * 4.45)
        .filter_map(|(p, _)| construction::ray_box(c.eye, c.dir(), *p + Vec3::Y * 0.67,
            Vec3::new(0.65, 0.67, 0.65)))
        .min_by(f32::total_cmp);
    match (bench, forge) {
        (Some(a), Some(b)) => Some(b < a),
        (Some(_), None) => Some(false),
        (None, Some(_)) => Some(true),
        _ => None,
    }
}

impl Pilot {
    pub(super) fn prompt(&self) -> Option<String> {
        if self.workshop.recovery.distance(self.cam).is_some_and(|d|d<2.85){return self.workshop.recovery.hint(self.cam)}
        let w = &self.workshop;
        if w.bag.sitting.is_some() {
            return Some("Stand up".into());
        }
        if let Some(act)=awakening::action(self.cam){return Some(act.hint().into())}
        if let Some(i)=furnish::hit(self.cam,4.3){
            if let Some(note)=craft_name(i.s.k){return Some(note)}
            if i.s.k==357{return Some(borough::bed_hint(i.s.p))}
            match furnish::spec(i.s.k).mode{
                furnish::Mode::Sign=>return Some(format!("Edit sign   /   {}",i.text)),
                furnish::Mode::Door=>return Some(if i.open{"Close door"}else{"Open door"}.into()),
                _=>{}
            }
        }
        if let Some((_,note))=self.local_action(){return Some(note)}
        if let Some(forge) = aimed_station(w, self.cam) {
            return Some(if forge { "Use forge" } else { "Use workbench" }.into())
        }
        if let Some(t)=borough::life::nearby(self.cam.eye){return Some(format!("Talk to {}",borough::owner(t.id,t.role)))}
        if let Some(note)=w.skills.gather_hint(self.cam){return Some(note)}
        if let Some(note)=w.arms.gather_hint(self.cam){return Some(note)}
        if w.tool==34&&w.open{
            if let Some(i)=w.progress.focus(self.cam){let v=w.progress.veins[i];return Some(format!("{}    /    {} pick    /    {} left",progress::ORES[v.kind],["Stone","Copper","Iron"][v.kind],v.left))}
        }
        if let Some(note)=garrison::sites::hint(self.cam).or_else(||garrison::prompt(self.cam)){return Some(note)}
        if let Some(msg) = fishery::hint() {
            return Some(msg);
        }
        if let Some(msg) = harbor::hit(self.cam, 4.3).and_then(harbor::action) {
            return Some(msg.into());
        }
        if let Some(b) = w
            .sea
            .fleet
            .nearest(self.cam.eye)
            .and_then(|id| w.sea.fleet.get(id))
        {
            return Some(format!("Board {} #{}", name(b.k), b.id));
        }
        if let Some(msg) = routes::hit(self.cam, 4.3).and_then(stone::action) {
            return Some(msg.into());
        }
        if let Some(msg) = w.garden.prompt(self.cam) {
            return Some(msg);
        }
        if let Some(prompt) = w.camp.prompt(self.cam, &w.bag) {
            return Some(prompt);
        }
        if let Some(i) = w.bag.near(self.cam, false) {
            return Some(
                if w.bag.sites[i].1 {
                    "Use forge"
                } else {
                    "Sit by fire and save"
                }
                .into(),
            );
        }
        if let Some(msg) = spider::prompt(self.cam).or_else(|| quarry::prompt(self.cam)) {
            return Some(msg);
        }
        if let Some(msg) = w.herd.prompt(self.cam) {
            if w.controls.lock.is_none() || !msg.starts_with("Shore boar") {
                return Some(msg);
            }
        }
        if construction::gate_in_reach(self.cam.eye, self.cam.dir()) {
            return Some("Open or close fitting".into());
        }
        if w.bag.stone_near(self.cam).is_some() {
            return Some("Pick up stone".into());
        }
        if let Some(prompt) = logging::pickup_hint(self.cam) {
            return Some(prompt);
        }
        if construction::bench(self.cam.eye) && self.cam.motion.foot {
            return Some("Use workbench".into());
        }
        salvage::prompt(self.cam)
    }
    pub(super) fn interact(&mut self) {
        if let Some(n)=self.workshop.recover_pack(self.cam){
            self.workshop.sound=9;
            self.workshop.save_at=Some(self.clock+0.05);
            self.tell(format!("Recovered {n} items"));
            return
        }
        let c = self.cam;
        let w = &mut self.workshop;
        if w.bag.sitting.take().is_some() {
            self.tell("Stood up".into());
            return;
        }
        if let Some(act)=awakening::action(c){
            let reply=w.shore_use(c,act);
            if reply.is_ok(){w.save_at=Some(self.clock+0.15);}
            self.tell(reply.unwrap_or_else(|e|e));self.expiry=self.clock+6.;
            return;
        }
        if let Some(i)=furnish::hit(c,4.3){
            if craft_name(i.s.k).is_some(){return self.craft_at(i.s.k)}
            if i.s.k==357{self.station(camp::Focus::Sleep(i.s.p));return}
            match furnish::spec(i.s.k).mode{
                furnish::Mode::Sign=>{self.start_lettering(Some(i.s),i.text);return}
                furnish::Mode::Door=>{
                    let msg=furnish::act(i.s,None,c.eye).unwrap_or_else(|e|e);
                    w.rebuild=true;
                    w.save_at=Some(self.clock+0.35);
                    self.tell(msg);return;
                }
                _=>{}
            }
        }
        if let Some((target,_))=self.local_action(){self.use_property(target);return}
        if let Some(forge) = aimed_station(&self.workshop, c) {
            self.open_station(forge);
            return
        }
        let w=&mut self.workshop;
        if garrison::sites::vendor(c.eye).is_some(){self.open_bag(6,0);return}
        if let Some((msg,n))=garrison::sites::open(c) {
            if n>0{
                if n==u32::MAX{w.arms.heart=true}else{w.progress.coins=w.progress.coins.saturating_add(n);}
                w.sound=9;
                w.save_at=Some(self.clock+0.18);
            }
            self.tell(msg);return;
        }
        if let Some(note)=w.skills.gather(c){w.sound=9;w.save_at=Some(self.clock+0.25);self.tell(note);return}
        if let Some(note)=w.arms.gather(c){w.sound=9;w.save_at=Some(self.clock+0.25);self.tell(note);return}
        if fishery::active() {
            let msg = w.fish(c, 0, c.eye);
            w.save_at = Some(self.clock + 0.35);
            self.tell(msg);
            return;
        }
        if let Some(site) = harbor::hit(c, 4.3).filter(|s| harbor::action(*s).is_some()) {
            let msg = if site.k>=300 {settlement::use_site(site,c)} else if site.k >= 290 {
                w.fish(c, site.k, site.p)
            } else {
                harbor::interact(site, c)
            };
            w.save_at = Some(self.clock + 0.35);
            self.tell(msg);
            return;
        }
        if let Some(id) = w.sea.fleet.nearest(c.eye) {
            if let Err(msg) = self.take_helm(id, false) {
                self.tell(msg.into())
            }
            return;
        }
        if let Some(s) = routes::hit(c, 4.3).filter(|&s| stone::action(s).is_some()) {
            let text = match w.stone_use(s, c) {
                Ok(s) => {
                    w.save_at = Some(self.clock + 0.28);
                    w.sound = 9;
                    s
                }
                Err(e) => e.into(),
            };
            self.tell(text);
            return;
        }
        if let Some(i) = w.garden.focus(c, false) {
            let mut s = w.stock();
            let note = match w.garden.tend(
                i,
                c,
                w.bag.day,
                &mut s,
                &mut w.tides[0],
                &mut w.controls.stamina,
            ) {
                Ok(note) => {
                    w.apply_stock(s);
                    w.save_at = Some(self.clock + 0.28);
                    w.sound = 9;
                    note
                }
                Err(msg) => msg.into(),
            };
            self.tell(note);
            return;
        }
        if let Some(action) = w.camp.focus(c) {
            self.station(action);
            return;
        }
        if let Some(i) = w.bag.near(c, false) {
            let (p, forge) = w.bag.sites[i];
            if forge {
                self.open_station(true);
                return;
            }
            if !c.motion.foot || p.distance(c.eye) > 3.8 || (c.eye - p).with_y(0.).length() < 0.92 {
                self.tell("Stand beside the fire on dry ground".into());
                return;
            }
            w.camp.refuge = Some(c.eye);
            w.bag.sitting = Some(p);
            self.cam = aim_from(c, c.eye, p + Vec3::Y * 1.10);
            self.vel = Vec3::ZERO;
            self.keys.clear();
            self.pad.motion = Default::default();
            self.book.current.drift = false;
            if self.book.transient {
                self.invoke(Cmd::Save)
            } else {
                let msg = match self.write_current_world() {
                    Ok(()) => "Resting by the fire    /    World saved".into(),
                    Err(e) => format!("Save failed   {e}"),
                };
                self.tell(msg);
            }
            return;
        }
        if let Some(msg) = w.herd.take(c) {
            w.save_at = Some(self.clock + 0.5);
            self.tell(msg);
            return;
        }
        if construction::gate_in_reach(c.eye, c.dir()) {
            self.build_action(Command::Gate);
            return;
        }
        w.bag.refresh(c.eye);
        if let Some((i, _)) = w.bag.stone_near(c) {
            let note = w.bag.pickup(i);
            w.save_at = Some(self.clock + 0.5);
            w.sound = 9;
            self.tell(note);
            return;
        }
        if logging::pickup_hint(c).is_none() && construction::bench(c.eye) && c.motion.foot {
            self.open_station(false);
            return;
        }
        if let Some(note) = w.gather(c, false) {
            w.sound = 9;
            w.save_at = Some(self.clock + 0.32);
            self.tell(note);
            return;
        }
        self.tell("Move closer to a pickup or face a station".into())
    }
}

// The same slot number selects the same tool with mouse, keys and gamepad.
impl Workshop {
    pub(super) fn bar(
        &self,
        ui: &mut Controls,
        w: f32,
        h: f32,
        notice: Option<&str>,
        pad: bool,
        layout: usize,
        trial: bool,
        prompt: Option<&str>,
        cam: Camera,
        cursor: Option<usize>,
    ) {
        use dashboard::inventory::{draw_item, fit, item_name, panel, portions, slot};
        let ink = 0x2a170c;
        let light = 0xffefd0;
        let gold = 0xffcf78;
        let s = ui.s;
        let x = (w - 714.) * 0.5;
        let y = h - 122.;
        let b = dashboard::bindings(layout);
        let center = |ui: &mut Controls, y: f32, msg: &str, col: u32, size: f32| {
            let limit = if y < 80. { w - 578. } else { w - 72. };
            let size = size * (limit / (ui.p.measure(size * s, true, msg) / s).max(1.)).min(1.);
            let tw = ui.p.measure(size * s, true, msg) / s;
            panel(ui, (w - tw) * 0.5 - 15., y - 6., tw + 30., size + 16.);
            ui.label((w - tw) * 0.5, y, size, true, col, msg)
        };
        let info = format!(
            "Day {}    {}     /     {} HP",
            self.bag.day.saturating_add(1),
            cam.sky.time(),
            self.herd.hp
        );
        panel(ui, 14., 14., 253., 72.);
        fit(ui, 29., 22., 221., 16., true, light, &info);
        ui.p.rect(29. * s, 49. * s, 221. * s, 4. * s, s, rgba(0x1a0b07, 1.));
        ui.p.rect(
            29. * s,
            49. * s,
            (2.21 * self.herd.hp as f32) * s,
            4. * s,
            s,
            rgba(0xda7059, 1.),
        );
        if self.controls.hurt>0.{
            let remaining=(self.controls.hurt*2.).min(1.)*self.controls.harm as f32;
            ui.p.rect((29.+2.21*self.herd.hp as f32)*s,49.*s,remaining*2.21*s,4.*s,s,rgba(0xffe0ad,1.));
        }
        let stock = format!("{} logs    {} stone    {} iron", self.timber, self.bag.stone, self.bag.ingots);
        fit(ui, 29., 57., 221., 14., true, gold, &stock);
        if trial {
            center(ui, 89., "Preview    /    Save to keep", light, 14.);
        }
        if self.bag.sitting.is_some() {
            if let Some(note) = notice {
                center(ui, 35., note, gold, 16.)
            }
            let keys = if pad { "X    Stand up       Y    Inventory" } else { "E    Stand up       I    Inventory" };
            center(ui, h - 58., &format!("{keys}       Food   {}", portions(self)), light, 16.);
            return;
        }
        if self.open || prompt.is_some() {
            let cx = w * 0.5;
            let cy = h * 0.5;
            ui.p.rect(
                (cx - 3.) * s,
                (cy - 3.) * s,
                6. * s,
                6. * s,
                3. * s,
                rgba(ink, 0.85),
            );
            ui.p.rect(
                (cx - 2.) * s,
                (cy - 2.) * s,
                4. * s,
                4. * s,
                2. * s,
                rgba(0xfff0cf, 1.),
            );
        }
        if let Some(msg) =
            prompt.filter(|m| !(self.controls.lock.is_some() && m.ends_with(" health")))
        {
            center(
                ui,
                if self.open { y - 66. } else { y - 31. },
                &if msg.starts_with("Claws raised") {
                    msg.to_owned()
                } else if msg.starts_with("Cut kelp") {
                    if self.open && self.tool == 36 {
                        format!("{}    Cut kelp", if pad { b.primary } else { "Click" })
                    } else if pad {
                        "Y    Equip the machete to cut kelp".into()
                    } else {
                        "5    Equip the machete to cut kelp".into()
                    }
                } else if msg.starts_with("Shore boar")
                    || msg.starts_with("Boar ·")
                    || msg.ends_with(" health")
                {
                    if self.controls.lock.is_some() {
                        msg.to_owned()
                    } else {
                        format!(
                            "{}    Lock on     /     {}",
                            if pad { "RS" } else { "L" },
                            msg
                        )
                    }
                } else {
                    format!("{}    {}", if pad { "X" } else { "E" }, msg)
                },
                light,
                16.,
            )
        }
        if let Some(note) = notice {
            center(ui, 35., note, gold, 16.)
        }
        if self.open {
            let t = self.tool;
            let snap =
                ["Auto", "South", "East", "North", "West", "Free"][self.snap.min(5) as usize];
            let title = if homestead::hand(t) || t == 9 || t>=BOOK {
                format!("{}     /     {}", item_name(self, t), self.hint)
            } else if t >= 254 {
                format!(
                    "{}   /   {}   /   {}°    {}   /   {}",
                    name(t),
                    seafaring::bill(seafaring::price_here(t, cam.eye)),
                    self.turn as u32 * 90,
                    snap,
                    self.hint
                )
            } else if t >= 205 {
                format!(
                    "{}   /   {}   /   {}°   {}   /   {}",
                    name(t),
                    stone::charge(t),
                    self.turn as u32 * 90,
                    snap,
                    self.hint
                )
            } else if t >= 151 {
                format!(
                    "{}    /    {}    /    {}°    /    {}",
                    name(t),
                    homestead::charge(t),
                    self.turn as u32 * 90,
                    self.hint
                )
            } else if (39..80).contains(&t) {
                format!(
                    "{}    /    {}    /    {}",
                    name(t),
                    homestead::charge(t),
                    self.hint
                )
            } else {
                format!(
                    "{}     /     {}°    {}     /     {}",
                    name(t),
                    self.turn as u32 * 90,
                    snap,
                    self.hint
                )
            };
            let width=ui.p.measure(15.*s,true,&title)/s;
            center(ui,y-30.,&title,light,15.*((w-48.)/width.max(1.)).min(1.));
        }
        panel(ui, x - 8., y - 7., 730., 69.);
        for (i, &k) in homestead::HOT.iter().enumerate() {
            let a = x + 58. * i as f32;
            let on = if self.open {
                if self.tool == homestead::FIRE {k==homestead::FIRE}
                else {homestead::equipment_for(self.held_tool())==k}
            } else { cursor==Some(i) };
            slot(ui, a, y, 55., 55., Action::Build(Build::Tool(k)), on);
            let seed = matches!(k, 37 | 38);
            draw_item(ui, a + 28., if seed { y + 20. } else { y + 29. }, self, k);
            if !pad {
                ui.label(a + 6., y + 1., 11., true, gold, &((i + 1) % 10).to_string());
            }
            if seed {
                let n = if k == 37 { self.garden.seeds } else { self.bag.seeds };
                fit(ui, a + 19., y + 37., 33., 12., true, light, &n.to_string());
            }
        }
        let a = x + 584.;
        slot(ui, a, y, 130., 55., Action::Desk(dashboard::Cmd::Inventory), false);
        ui.label(a + 12., y + 5., 16., true, gold, if pad {"Y   Inventory"} else {"I   Inventory"});
        fit(ui, a + 12., y + 30., 110., 14., true, 0x9cdec5, &format!("Food    {}", portions(self)));
        let locked = self.controls.lock.is_some();
        let hand = !self.open || homestead::hand(self.tool);
        let weapon = self.open && self.tool == 36;
        let hint = if !cam.motion.foot && hand {
            if pad {
                format!("LT   Dive     {}   Rise     D-pad Up   Weapon     RS   Lock / flick to switch     {}   Use     View   Map",b.jump,b.primary)
            } else {
                "C   Dive     Space   Rise     L   Lock     Enter   Use     E   Collect     F1   Camera".into()
            }
        } else if weapon {
            if pad {
                let lock = if locked { "RS   Release     Flick RS   Switch" } else { "RS   Lock" };
                format!("Up   Stow    {}   Light    {}   Heavy    LT   Parry / guard    {}   Roll    {lock}", b.primary, b.heavy, b.plans)
            } else {
                let lock = if locked { "L   Release     Left / Right   Switch" } else { "L   Lock" };
                format!("Enter   Light     R   Heavy     Q   Parry / hold guard     Alt   Roll     {lock}")
            }
        } else if homestead::terrain_mode(self.tool) && self.open {
            if pad {format!("Left / Right   Terrain mode     {}   Terrain menu     {}   Use     Down   Stow     Y   Gear", b.plans,b.primary)}
            else {"Tab   Terrain     Enter   Use     B   Stow     I   Gear".into()}
        } else if homestead::planting(self.tool) && self.open {
            if pad {format!("Left / Right   Recent     {}   Planting     {}   Use     LS / RS   Row size     LT   Turn     Down   Stow",b.plans,b.primary)}
            else {"Tab   Planting     Q   Row size     R   Turn     Enter   Use     B   Stow".into()}
        } else if !hand {
            if pad {format!("{}   Build     {}   Place     {}   Rotate     LS / RS   Snap     Hold {}   Remove     Down   Stow",b.plans,b.place,b.rotate,b.remove)} else {
                "0   Hammer    Tab   Plans    Enter   Place    Hold middle   Remove    R   Turn    Q   Snap    B   Stow".into()
            }
        } else if pad && !self.open && cursor.is_some() {
            let k=homestead::HOT[cursor.unwrap()];
            let label=if k==37 {"Cultivator"}else{item_name(self,k)};
            format!("Left / Right   Choose gear      {}   Equip {label}      Y   Inventory      Up   Weapon",b.plans)
        } else if pad && self.open {
            format!("{}   Use     Left / Right   Tools     X   Interact     Up   Weapon     {}   Build     Down   Stow",b.primary,b.plans)
        } else if pad {
            format!("D-pad Up   Weapon     Left / Right   Gear     X   Interact     LB   Climb     {}   Build     Y   Inventory     View   Map",b.plans)
        } else if self.open {
            "Enter   Use     E   Interact     Ctrl   Climb     Tab   Plans     B   Stow     P   Pause".into()
        } else {
            "0   Hammer    Tab   Plans    E   Interact    Ctrl   Climb    M   Map    L   Lock    P   Pause".into()
        };
        center(ui, h - 43., &hint, gold, 14.);
    }
}
