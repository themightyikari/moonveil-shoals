use super::super::terrain::digging as dig;
use super::*;
use serde_json::{json, Value};

mod tests;
pub(in crate::island) use tests::review_site;
const START: u32 = 8;
const HAND: &[&str] = &["Wood axe", "Shovel", "Raise", "Level"];
const HELP: [&str; 10] = [
    "Aim at a trunk and strike again to fell it. Salvage the log for extra timber.",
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
pub(super) fn name(k: usize) -> &'static str {
    if k >= 42 {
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
    pub(super) open: bool,
    pub(super) tool: usize,
    pub(super) turn: u8,
    pub(super) snap: u8,
    pub(super) timber: u32,
    pub(super) bag: homestead::Home,
    pub(super) herd: foragers::Herd,
    datum: Option<f32>,
    pub(super) hint: String,
    rebuild: bool,
    pub(super) save_at: Option<f32>,
    pub(super) camp: camp::Camp,
    pub(super) actor: castaway::Actor,
    pub(super) controls: survival::Controls,
    pub(super) ghost: Mesh,
    guide: Mesh,
    pub(super) sound: u32,
}
impl Default for Workshop {
    fn default() -> Self {
        Self {
            open: false,
            tool: 0,
            turn: 0,
            snap: 0,
            timber: START,
            bag: Default::default(),
            herd: Default::default(),
            datum: None,
            hint: String::new(),
            rebuild: false,
            save_at: None,
            camp: Default::default(),
            actor: Default::default(),
            controls: Default::default(),
            ghost: Default::default(),
            guide: Mesh::default(),
            sound: 0,
        }
    }
}
impl Workshop {
    pub(super) fn load(&mut self, v: &Value) {
        *self = Self::default();
        self.timber = v["wood"]
            .as_u64()
            .and_then(|u| u.try_into().ok())
            .unwrap_or(START);
        logging::load(&v["trees"]);
        dig::load(&v["earth"]);
        construction::load(&v["structures"]);
        self.camp = camp::Camp::load(&v["village"]);
        self.bag = homestead::Home::decode(&v["camp"]);
        self.herd = foragers::Herd::load(&v["foragers"]);
        husbandry::load(&v["gardens"]);
        self.choose(
            v["selected"].as_u64().unwrap_or(0).min(79) as usize,
            Camera::new(),
        );
    }
    pub(super) fn save(&self) -> Value {
        json!({"v":3,"village":self.camp.save(),"selected":self.tool,"gardens":husbandry::save(),"camp":self.bag.encode(),"foragers":self.herd.save(),"wood":self.timber,"trees":logging::save(),"earth":dig::save(),"structures":construction::save()})
    }
    pub(super) fn choose(&mut self, k: usize, c: Camera) {
        self.tool = k.min(79);
        self.snap = 0;
        self.turn = 0;
        self.datum = if self.tool == 3 && c.motion.foot {
            Some(terrain::walking_height(c.eye))
        } else {
            None
        };
    }
    fn earth(&self, c: Camera) -> Result<Vec3, &'static str> {
        let p = if self.tool == 34 {
            dig::pick_target(c.eye, c.dir())?
        } else {
            dig::aim(c.eye, c.dir())?
        };
        if self.bag.protects(p, dig::RADIUS) || self.camp.protected(p, dig::RADIUS) {
            return Err("Move away from the fire ring");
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
        Ok(p)
    }
    fn trim(&mut self, c: Camera, seed: bool) -> Result<String, String> {
        let p = dig::aim(c.eye, c.dir())?;
        if p.distance(c.eye) > 4.6 {
            return Err("Move closer to the plants".into());
        }
        let harvested = husbandry::clear(p)?;
        self.sound = 1;
        self.camp.meals[2] += 2;
        if harvested && seed {
            self.bag.grass += 1;
            Ok("Grass seed  +1".into())
        } else {
            Ok("Cleared ground   +2 palm fibre".into())
        }
    }
    fn use_at(&mut self, c: Camera) -> Result<String, String> {
        if self.bag.sitting.is_some() {
            return Err("Stand up first".into());
        }
        if self.tool == 9 {
            let mut stock = self.stock();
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
            if let Some(note) = self.herd.strike(c, self.controls.lock) {
                return Ok(note);
            }
            if self.controls.lock.is_some() {
                return Err("Out of reach".into());
            }
        }

        match self.tool {
            0 => {
                if logging::aim(c).is_none() && husbandry::aim(c).is_none() {
                    return self.trim(c, true);
                }
                let (mut wood, mut note) = husbandry::fell(c).unwrap_or_else(|| logging::hit(c));
                if wood > 0 && note.contains("felled") {
                    if self.bag.edge {
                        wood += 3;
                        note.push_str("    +3 bonus logs")
                    }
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
                if logging::aim(c).is_some() || wood > 0 {
                    self.sound = if wood > 0 && note.contains("felled") {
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
            37 | 38 => {
                let tree = self.tool == 38;
                let stock = if tree { self.bag.seeds } else { self.bag.grass };
                if stock == 0 {
                    return Err(if tree {
                        "Fell trees to find seeds"
                    } else {
                        "Cut grass with the machete or axe"
                    }
                    .into());
                }
                let p = dig::aim(c.eye, c.dir())?;
                if self.bag.protects(p, 0.85)
                    || self.camp.protected(p, 0.85)
                    || construction::plot(p, 0.4)
                {
                    return Err("Leave space beside your camp".into());
                }
                husbandry::plant(p, tree)?;
                if tree {
                    self.bag.seeds -= 1
                } else {
                    self.bag.grass -= 1
                }
                Ok(if tree {
                    "Planted a sapling"
                } else {
                    "Sowed grass"
                }
                .into())
            }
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
                if self.camp.protected(p, 1.) {
                    return Err("Clear space around the fire".into());
                }
                self.bag.build(c, self.tool, &mut self.timber)
            }
            1..=3 | 34 => {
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
                self.bag.invalidate();
                husbandry::disturb(p, dig::RADIUS * 0.86);
                if self.tool == 34 {
                    self.sound = 2;
                    let n = yield_count as u32 + u32::from(self.bag.tempered && yield_count > 0);
                    self.bag.stone = self.bag.stone.saturating_add(n);
                    return Ok(format!("Stone  +{n}    /    {} carried", self.bag.stone));
                }
                self.sound = if self.tool == 1 { 5 } else { 6 };
                Ok(msg.into())
            }
            k => {
                if matches!(k, 4 | 5) && self.bag.sites.len() > 0 {
                    if let Some(pos) =
                        construction::focus_snap(c.eye, c.dir(), k - 4, self.turn, self.snap)
                    {
                        if self.bag.protects(pos, 2.1) {
                            return Err("Leave space around the fire".into());
                        }
                    }
                }
                if let Some(msg) =
                    construction::protected(&self.camp, c.eye, c.dir(), k - 4, self.turn, self.snap)
                {
                    return Err(msg.into());
                }
                let note = construction::act(
                    c.eye,
                    c.dir(),
                    k - 4,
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
            35..=38 => match dig::aim(c.eye, c.dir()) {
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
            1..=3 | 34 => {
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
                    Ok(p) if self.tool == 3 => format!(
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
                    k - 4,
                    self.turn,
                    self.snap,
                );
                if matches!(k, 4 | 5)
                    && construction::focus_snap(c.eye, c.dir(), k - 4, self.turn, self.snap)
                        .is_some_and(|p| self.bag.protects(p, 2.1))
                {
                    blocked = Some("Leave space around the fire")
                }
                construction::preview(
                    &mut self.ghost,
                    c.eye,
                    c.dir(),
                    k - 4,
                    self.turn,
                    self.timber,
                    self.snap,
                    blocked,
                )
                .into()
            }
        };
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
            Command::Turn => self.workshop.turn = (self.workshop.turn + 1) % 4,
            Command::Reverse => self.workshop.turn = (self.workshop.turn + 3) % 4,
            Command::Snap(next) => {
                if matches!(self.workshop.tool,4|5|6|7|10..=18|28..=33) {
                    let n = if matches!(self.workshop.tool, 4 | 5) {
                        6
                    } else {
                        5
                    };
                    self.workshop.snap = (self.workshop.snap + if next { 1 } else { n - 1 }) % n;
                    self.workshop.turn = 0;
                } else {
                    self.workshop.turn = (self.workshop.turn + if next { 1 } else { 3 }) % 4
                }
            }
            Command::Clear => {
                if !self.workshop.open {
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
                if self.workshop.controls.rolling > 0. {
                    return;
                }
                if matches!(self.workshop.tool,0..=3|34..=38) {
                    self.workshop.actor.swing()
                }
                let msg = match self.workshop.use_at(self.cam) {
                    Ok(note) => {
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
        if self.book.busy() {
            return;
        }
        let dirty = std::mem::take(&mut self.workshop.rebuild);
        r.sync_site(dirty);
        let choosing = self.desk.sheet == Some(dashboard::Sheet::Plans);
        let physical = self.cam;
        let selected = self.workshop.tool;
        if choosing {
            self.workshop.tool = self.desk.plan()
        }
        self.workshop.preview(
            physical,
            ready
                && !self.paused
                && (choosing || self.workshop.open)
                && self.hud
                && self.menu == Menu::None
                && self.workshop.bag.sitting.is_none(),
        );
        self.workshop.tool = selected;
        if self.book.current.spec.generator >= 10 {
            let work = &mut self.workshop;
            husbandry::draw(&mut work.guide, c);
            work.bag.draw(&mut work.guide, c);
            work.camp.draw(&mut work.guide, c);
            work.herd.draw(&mut work.guide, c);
            work.actor.set_hide(work.camp.mantle);
            work.actor.set_targeted(work.controls.lock.is_some());
            if ready {
                let held = (work.open && !choosing).then_some(work.tool);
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

impl Pilot {
    pub(super) fn prompt(&self) -> Option<String> {
        let w = &self.workshop;
        if w.bag.sitting.is_some() {
            return Some("Stand up".into());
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
        if let Some(msg) = w.herd.prompt(self.cam) {
            if w.controls.lock.is_none() || !msg.starts_with("Shore boar") {
                return Some(msg);
            }
        }
        if construction::gate_in_reach(self.cam.eye, self.cam.dir()) {
            return Some("Use gate".into());
        }
        if w.bag.stone_near(self.cam).is_some() {
            return Some("Pick up stone".into());
        }
        if construction::bench(self.cam.eye) {
            return Some("Use workbench".into());
        }
        None
    }
    pub(super) fn interact(&mut self) {
        let c = self.cam;
        let w = &mut self.workshop;
        if w.bag.sitting.take().is_some() {
            self.tell("Stood up".into());
            return;
        }
        if let Some(action) = w.camp.focus(c) {
            self.station(action);
            return;
        }
        if let Some(i) = w.bag.near(c, false) {
            let (p, forge) = w.bag.sites[i];
            if forge {
                self.open_bag(1, 2);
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
        if construction::bench(c.eye) {
            self.open_bag(1, 1);
            return;
        }
        self.tell("Move near a stone, gate, workbench or fire".into())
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
    ) {
        let ink = 0x2a170c;
        let light = 0xffefd0;
        let gold = 0xffcf78;
        let s = ui.s;
        let x = (w - 578.) * 0.5;
        let y = h - 122.;
        let b = dashboard::bindings(layout);
        let center = |ui: &mut Controls, y: f32, msg: &str, col: u32, size: f32| {
            let tw = ui.p.measure(size * s, true, msg) / s;
            ui.panel((w - tw) * 0.5 - 15., y - 6., tw + 30., size + 16.);
            ui.label((w - tw) * 0.5, y, size, true, col, msg)
        };
        let info = format!(
            "Day {}    {}     /     {} HP",
            self.bag.day.saturating_add(1),
            cam.sky.time(),
            self.herd.hp
        );
        ui.panel(14., 14., 253., 72.);
        ui.label(29., 24., 16., true, light, &info);
        ui.p.rect(29. * s, 49. * s, 221. * s, 4. * s, s, rgba(0x1a0b07, 1.));
        ui.p.rect(
            29. * s,
            49. * s,
            (2.21 * self.herd.hp as f32) * s,
            4. * s,
            s,
            rgba(0xe39353, 1.),
        );
        ui.label(
            29.,
            60.,
            14.,
            true,
            gold,
            &format!(
                "{} logs    {} stone    {} iron",
                self.timber, self.bag.stone, self.bag.ingots
            ),
        );
        if trial {
            ui.label(26., 94., 15., true, light, "Preview    /    Save to keep")
        }
        if self.bag.sitting.is_some() {
            if let Some(note) = notice {
                center(ui, 35., note, gold, 16.)
            }
            center(
                ui,
                h - 58.,
                if pad {
                    "X    Stand up       Y    Inventory"
                } else {
                    "E    Stand up       I    Inventory"
                },
                light,
                16.,
            );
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
        if let Some(msg) = prompt {
            center(
                ui,
                if self.open { y - 66. } else { y - 31. },
                &if msg.starts_with("Shore boar") || msg.starts_with("Boar ·") {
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
                ["Auto", "Edge 1", "Edge 2", "Edge 3", "Edge 4", "Free"][self.snap.min(5) as usize];
            let title = if homestead::hand(t) || t == 9 {
                format!("{}     /     {}", name(t), self.hint)
            } else if t >= 39 {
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
            center(ui, y - 30., &title, light, 15.);
        }
        ui.panel(x - 7., y - 4., 592., 64.);
        for (i, &k) in homestead::HOT.iter().enumerate() {
            let a = x + 58. * i as f32;
            let on = self.open && self.tool == k;
            ui.button(a, y, 55., 55., "", Action::Build(Build::Tool(k)), on);
            dashboard::glyph(
                ui,
                a + 28.,
                if k == 37 || k == 38 { y + 20. } else { y + 29. },
                k,
                if on {
                    ink
                } else if k == 39 {
                    0xff9a48
                } else if k == 37 || k == 38 {
                    0xccdb83
                } else {
                    light
                },
            );
            ui.label(
                a + 4.,
                y + 1.,
                11.,
                true,
                if on { ink } else { gold },
                &((i + 1) % 10).to_string(),
            );
            if k == 37 || k == 38 {
                ui.label(
                    a + 23.,
                    y + 38.,
                    12.,
                    true,
                    if on { ink } else { gold },
                    &if k == 37 {
                        self.bag.grass
                    } else {
                        self.bag.seeds
                    }
                    .to_string(),
                )
            }
        }
        let hint = if self.open && self.tool == 36 {
            if pad {
                match layout {
                    2 => "RS   Lock on     RT   Attack     A   Roll     View + A   Plans     X   Loot     Up   Camera",
                    1 => "RS   Lock on     RT   Attack     B   Roll     View + B   Plans     X   Loot     Up   Camera",
                    _ => "RS   Lock on     RB   Attack     B   Roll     View + B   Plans     X   Loot     Up   Camera"
                }
            } else {
                "L   Lock on      Click   Strike      Left Alt   Dodge       E   Loot      F1   Camera"
            }
        } else if pad {
            if self.open && homestead::hand(self.tool) {
                match layout {
                    2 => "Y   Inventory   A   Plans   X   Interact   RT   Use   Up   Camera   RS   Lock   View + X   Stow",
                    1 => "Y   Inventory   B   Plans   X   Interact   RT   Use   Up   Camera   RS   Lock   LB   Roll   View + X   Stow",
                    _ => "Y   Inventory   B   Plans   X   Interact   RB   Use   Up   Camera   RS   Lock   LB   Roll   View + X   Stow"
                }
            } else if self.open {
                b.hint
            } else {
                "Y   Inventory    B / Classic A   Plans    X   Interact    Up   Camera    RS   Lock    Menu   Pause"
            }
        } else if self.open {
            "I   Inventory      Tab   Plans      Click   Use      E   Interact      Wheel   Turn      Q   Snap      B   Stow      P   Pause"
        } else {
            "I   Inventory    Tab   Plans    E   Interact    F1   Camera    L   Lock    Alt   Roll    P   Pause"
        };
        center(ui, h - 43., hint, gold, 14.);
    }
}
