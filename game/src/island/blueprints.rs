//! Reusable designs contain only placements. A funded project belongs to
//! one world and owns a snapshot so changes in another world cannot redirect
//! its deposit. No container inventory, cooking timer or crop yield is copied.
use super::Workshop;
use crate::island::{pilot::seafaring, *};
use serde_json::{json, Value};

#[path = "blueprints/archive.rs"]
mod archive;
#[path = "blueprints/layout.rs"]
mod layout;
#[path = "blueprints/materials.rs"]
mod materials;
#[path = "blueprints/preview.rs"]
mod preview;
#[cfg(test)]
#[path = "blueprints/tests.rs"]
mod tests;
#[path = "blueprints/variants.rs"]
mod variants;

use layout::Layout;
use materials::Bill;
const MAX_PLANS: usize = 64;
const MAX_PARTS: usize = 1024;

#[derive(Clone, PartialEq)]
struct Part {
    k: usize,
    p: Vec3,
    turn: u8,
    offset: Vec3,
    text: String,
}
impl Part {
    fn new(k: usize, p: Vec3, turn: u8) -> Self {
        Self {
            k,
            p,
            turn,
            offset: Vec3::ZERO,
            text: String::new(),
        }
    }
    fn timber(&self) -> bool {
        matches!(self.k,4..=8|10..=33|80..=150)
    }
    fn tile(&self) -> bool {
        matches!(self.k, 4 | 5 | 80..=89 | 134)
    }
}
#[derive(Clone, PartialEq)]
struct Design {
    name: String,
    parts: Vec<Part>,
}
#[derive(Clone, Copy, PartialEq)]
struct Pose {
    pos: Vec3,
    turn: u8,
}
struct Project {
    index: usize,
    pose: Pose,
    paid: Bill,
}
pub(in crate::island) struct Library {
    plans: Vec<Design>,
    active: Option<Project>,
    // Index hash for optimistic concurrency when two game windows edit.
    digest: Option<[u8; 32]>,
    read_only: bool,
    // Distinguish a recovered, world-local snapshot from a shared plan.
    local: Option<usize>,
    cache: std::cell::RefCell<Option<layout::Cache>>,
    variants: std::cell::RefCell<Option<variants::Catalog>>,
    draft: Option<variants::Draft>,
    selection: Option<(Vec<Part>, Mesh)>,
}

fn locker_plan()->Design{
    Design{name:"Reed locker".into(),parts:awakening::KIT.iter().map(|&(k,x,y,z,r)|Part::new(k,vec3(x,y+0.16,z),r)).collect()}
}
fn label(s: &str) -> String {
    s.trim()
        .chars()
        .filter(|c| !c.is_control())
        .take(32)
        .collect()
}
fn rotate(v: Vec3, r: u8) -> Vec3 {
    match r % 4 {
        1 => vec3(v.z, v.y, -v.x),
        2 => vec3(-v.x, v.y, -v.z),
        3 => vec3(-v.z, v.y, v.x),
        _ => v,
    }
}
fn select_point(c: Camera) -> Vec3 {
    construction::deck(c.eye, c.dir()).unwrap_or_else(|| camp::ground(c).0)
}
fn snapshot(c: Camera, radius: f32, work: &Workshop) -> Vec<Part> {
    let origin = select_point(c);
    let limit = radius.clamp(1., 48.);
    let mut list = vec![];
    let mut add = |part: Part| {
        let d = part.p - origin;
        if d.with_y(0.).length_squared() <= limit * limit && d.y.abs() <= 40. {
            list.push(part);
        }
    };
    for (k, p, r, offset) in construction::replica::snapshot() {
        add(Part {
            offset,
            ..Part::new(k, p, r)
        });
    }
    for &(p, forge) in &work.bag.sites {
        add(Part::new(if forge { 40 } else { 39 }, p, 0))
    }
    for b in &work.camp.list {
        add(Part::new(42 + b.k, b.p, b.r))
    }
    for b in &work.garden.beds {
        add(Part::new(b.k, b.p, b.rot))
    }
    for s in routes::all() {
        add(Part::new(s.k, s.p, s.rot))
    }
    for s in harbor::all() {
        add(Part::new(s.k, s.p, s.rot))
    }
    borough::capture(|s,text|add(Part{text,..Part::new(s.k,s.p,s.rot)}));
    for b in furnish::all() {
        add(Part {
            text: b.text,
            ..Part::new(b.s.k, b.s.p, b.s.rot)
        })
    }
    list
}
impl Design {
    fn project(&self, pose: Pose) -> Vec<Part> {
        self.parts
            .iter()
            .map(|item| Part {
                p: pose.pos + rotate(item.p, pose.turn),
                turn: (item.turn + pose.turn) % 4,
                offset: rotate(item.offset, pose.turn),
                ..item.clone()
            })
            .collect()
    }
    fn pose(&self, c: Camera, turn: u8) -> Pose {
        let dir = c.dir().with_y(0.).normalize_or(Vec3::NEG_Z);
        let reach = self
            .parts
            .iter()
            .map(|item| {
                let half = if item.tile() { 1.6 } else { 0.4 };
                half - rotate(item.p, turn).dot(dir)
            })
            .fold(0., f32::max);
        let d = select_point(c) - c.eye;
        let distance = d.dot(dir).max(reach + 1.5).max(3.2);
        let mut pos = ((c.eye + dir * distance) * 8.).round() / 8.;
        let floor = terrain::walking_height(pos.with_y(c.eye.y));
        pos.y = if self.parts.iter().any(Part::tile) {
            floor.max(0.)
        } else {
            floor
        };
        Pose {
            pos,
            turn: turn % 4,
        }
    }
}

impl Workshop {
    // Tiny props can be hard to identify at real scale. Retain a single
    // cached model for the selected tile while the player browses Plans.
    pub(super) fn recover_town_piece(&mut self,t:borough::Target)->Result<String,String>{
        if self.camp.full(t.key){return Err("Empty the storage first".into())}
        let s=t.item.s;
        let cost=Design{name:String::new(),parts:vec![Part::new(s.k,s.p,s.rot)]}.cost();
        let mut stock=self.bp_wallet();
        if !stock.refund(cost){return Err("Make room in your pack".into())}
        t.remove()?;
        self.camp.stores.remove(&t.key);
        self.bp_balance(stock);self.bag.invalidate();self.sound=8;
        Ok(format!("Recovered {}",cost.describe()))
    }
    pub(super) fn learn_locker(&mut self) -> Result<(),String> {
        let plan=locker_plan();
        if self.blueprints.plans.iter().any(|p| p.parts==plan.parts){return Ok(())}
        if self.blueprints.plans.len()>=MAX_PLANS{return Err("Make room for the locker in Plans".into())}
        self.blueprints.edit(|plans|plans.push(plan))
    }
    pub(super) fn catalog_preview(&mut self) {
        let key = (self.tool, self.turn);
        if self.sample.as_ref().is_none_or(|s| s.0 != key) {
            let mut mesh = Mesh::default();
            let item = furnish::Item {
                s: harbor::Site {
                    k: self.tool,
                    p: Vec3::ZERO,
                    rot: self.turn,
                },
                open: false,
                text: if furnish::spec(self.tool).mode == furnish::Mode::Sign {
                    "OPEN".into()
                } else {
                    String::new()
                },
            };
            furnish::draw(&mut mesh, &item);
            layout::inspection_model(&mut mesh);
            for v in &mut mesh.vtx {
                v.aux = 3.
            }
            self.sample = Some((key, mesh));
        }
        if let Some((_, m)) = &self.sample {
            layout::append_mesh(m, &mut self.ghost)
        }
    }
    pub(in crate::island) fn bp_active(&self) -> Option<usize> {
        self.blueprints.active.as_ref().map(|p| p.index)
    }
    pub(in crate::island) fn bp_list(&self) -> Vec<String> {
        self.blueprints
            .plans
            .iter()
            .map(|p| format!("{}  ·  {}", p.name, p.parts.len()))
            .collect()
    }
    pub(in crate::island) fn bp_bill(&self, i: usize) -> String {
        let Some(plan) = self.blueprints.plans.get(i) else {
            return String::new();
        };
        let mut bill = plan.cost();
        if let Some(p) = self.blueprints.active.as_ref().filter(|a| a.index == i) {
            bill.subtract(&p.paid)
        }
        bill.describe()
    }
    pub(in crate::island) fn bp_capture(
        &mut self,
        c: Camera,
        radius: f32,
        name: &str,
    ) -> Result<String, String> {
        let mut parts = snapshot(c, radius, self);
        if parts.is_empty() {
            return Err("Aim at your building or widen the selection".into());
        }
        if parts.len() > MAX_PARTS {
            return Err("Select up to 1,024 pieces".into());
        }
        if self.blueprints.plans.len() >= MAX_PLANS {
            return Err("Delete an unused plan first".into());
        }
        let mut lo = parts[0].p;
        let mut hi = lo;
        for b in &parts {
            lo = lo.min(b.p);
            hi = hi.max(b.p);
        }
        let pivot = ((lo + hi) * 0.5).with_y(lo.y);
        for b in &mut parts {
            b.p -= pivot;
        }
        let mut name = label(name);
        if name.is_empty() {
            name = format!("Plan {}", self.blueprints.plans.len() + 1)
        }
        let result = format!("Saved {name} with {} pieces", parts.len());
        self.blueprints
            .edit(|plans| plans.push(Design { name, parts }))?;
        Ok(result)
    }
    pub(in crate::island) fn bp_rename(&mut self, i: usize, name: &str) -> Result<String, String> {
        let name = label(name);
        if name.is_empty() {
            return Err("Enter a name".into());
        }
        if i >= self.blueprints.plans.len() || self.blueprints.local == Some(i) {
            return Err("Choose a saved design".into());
        }
        self.blueprints.edit(|plans| plans[i].name = name.clone())?;
        Ok(format!("Renamed to {name}"))
    }
    pub(in crate::island) fn bp_delete(&mut self, i: usize) -> Result<String, String> {
        if self.bp_active() == Some(i) {
            return Err("Finish or cancel this project first".into());
        }
        if i >= self.blueprints.plans.len() {
            return Err("Choose a saved design".into());
        }
        self.blueprints.edit(|plans| {
            plans.remove(i);
        })?;
        if let Some(a) = &mut self.blueprints.active {
            if a.index > i {
                a.index -= 1;
            }
        }
        if let Some(j) = &mut self.blueprints.local {
            if *j > i {
                *j -= 1;
            }
        }
        Ok("Removed the saved plan".into())
    }
    pub(in crate::island) fn bp_select_preview(&mut self, c: Camera, radius: f32) -> String {
        let list = snapshot(c, radius, self);
        let n = list.len();
        let p = select_point(c);
        if n > 0 && n <= MAX_PARTS {
            // Only the selection ring moves when the cursor crosses the same house.
            if self
                .blueprints
                .selection
                .as_ref()
                .is_none_or(|(old, _)| *old != list)
            {
                let mut batch = Layout::default();
                let _ = batch.prepare(self, c, &list, layout::Mode::Selection);
                let mut mesh = Mesh::default();
                batch.draw(&mut mesh, c);
                camp::color(&mut mesh, true);
                self.blueprints.selection = Some((list, mesh));
            }
            if let Some((_, mesh)) = &self.blueprints.selection {
                layout::append_mesh(mesh, &mut self.ghost);
            }
        }
        let ring_start = self.ghost.vtx.len();
        layout::ring(&mut self.ghost, p, radius.clamp(1., 48.));
        for v in &mut self.ghost.vtx[ring_start..] {
            v.aux = if n > 0 && n <= MAX_PARTS { 1. } else { 0. };
        }
        format!("{n} pieces selected")
    }
    pub(in crate::island) fn bp_preview(&mut self, c: Camera, i: usize, r: u8) -> String {
        self.blueprints.selection = None;
        let Some(plan) = self.blueprints.plans.get(i) else {
            return "Capture a design first".into();
        };
        let fixed = self.blueprints.active.as_ref().filter(|a| a.index == i);
        let pose = fixed.map_or_else(|| plan.pose(c, r), |a| a.pose);
        let mut cache = self.blueprints.cache.take();
        let ghost = layout::cached(self, &mut cache, c, i, pose, fixed.is_some(), None);
        ghost.draw(&mut self.ghost);
        let text = if self.bp_active().is_some() && fixed.is_none() {
            "Finish or cancel your current project".into()
        } else if fixed.is_some()
            && !plan
                .parts
                .iter()
                .any(|p| (pose.pos + rotate(p.p, pose.turn)).distance_squared(c.eye) < 144.)
        {
            "Move closer to the marked building".into()
        } else if let Some(err) = &ghost.problem {
            err.clone()
        } else if fixed.is_some() {
            format!("Deposit   /   {}", self.bp_bill(i))
        } else {
            format!("Mark site   /   {}", self.bp_bill(i))
        };
        self.blueprints.cache.replace(cache);
        text
    }
    pub(in crate::island) fn bp_draw_active(&self, m: &mut Mesh, c: Camera) {
        let Some(a) = &self.blueprints.active else {
            return;
        };
        if a.pose.pos.distance_squared(c.eye) > 90. * 90. {
            return;
        }
        let mut cache = self.blueprints.cache.borrow_mut();
        layout::cached(self, &mut cache, c, a.index, a.pose, true, None).draw(m);
    }
    pub(in crate::island) fn bp_deposit(
        &mut self,
        c: Camera,
        i: usize,
        r: u8,
    ) -> Result<String, String> {
        if self.bag.sitting.is_some() || self.sea.fleet.helm.is_some() {
            return Err("Stand on land to build".into());
        }
        self.build_check(super::BOOK, c.eye)?;
        let plan = self
            .blueprints
            .plans
            .get(i)
            .ok_or("Choose a saved design")?;
        let mut build = Layout::default();
        let Some(a) = &self.blueprints.active else {
            let mut pose = plan.pose(c, r);
            let shift = build.prepare(self, c, &plan.project(pose), layout::Mode::Free)?;
            pose.pos.y += shift;
            // Revalidate the final stored transform, including float rounding.
            Layout::default().prepare(self, c, &plan.project(pose), layout::Mode::Fixed)?;
            self.blueprints.active = Some(Project {
                index: i,
                pose,
                paid: Bill::default(),
            });
            self.blueprints.cache.take();
            return Ok("Site marked. Deposit materials to build.".into());
        };
        if a.index != i {
            return Err("Finish or cancel your current project first".into());
        }
        let layout = plan.project(a.pose);
        if !layout
            .iter()
            .any(|p| p.p.distance_squared(c.eye) < 12. * 12.)
        {
            return Err("Move closer to the marked building".into());
        }
        build.prepare(self, c, &layout, layout::Mode::Fixed)?;
        let (left, paid, remaining) = plan.cost().contribute(a.paid, self.bp_wallet())?;
        if remaining.is_empty() {
            let name = plan.name.clone();
            build.commit(self)?;
            self.bp_balance(left);
            self.blueprints.close();
            self.plan_index = self
                .plan_index
                .min(self.blueprints.plans.len().saturating_sub(1));
            self.rebuild = true;
            self.bag.invalidate();
            self.sound = 7;
            Ok(format!("{name} complete"))
        } else {
            self.bp_balance(left);
            self.blueprints.active.as_mut().unwrap().paid = paid;
            self.sound = 9;
            Ok(format!("Still needed   /   {}", remaining.describe()))
        }
    }
    pub(in crate::island) fn bp_cancel(&mut self) -> String {
        let Some(a) = &self.blueprints.active else {
            return "No active project".into();
        };
        let mut wallet = self.bp_wallet();
        if !wallet.refund(a.paid) {
            return "Free some inventory space before cancelling".into();
        }
        self.bp_balance(wallet);
        self.blueprints.close();
        self.plan_index = self
            .plan_index
            .min(self.blueprints.plans.len().saturating_sub(1));
        "Project cancelled. Deposits returned.".into()
    }
}

pub(in crate::island::pilot) fn town_refund(t:&borough::Target)->String {
    let s=t.item.s;
    Design{name:String::new(),parts:vec![Part::new(s.k,s.p,s.rot)]}.cost().describe()
}
