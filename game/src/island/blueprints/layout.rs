use super::*;

#[derive(Default)]
pub(super) struct Layout {
    wood: construction::replica::Batch,
    stone: Vec<routes::Site>,
    staged: Option<routes::Addition>,
    harbor: Vec<harbor::Site>,
    fittings: Vec<furnish::Item>,
    hearths: Vec<(Vec3, bool)>,
    camp: Vec<camp::Part>,
    garden: Vec<garden::Plot>,
}
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Mode {
    Selection,
    Free,
    Fixed,
}

fn flat(p: Vec3) -> f32 {
    p.with_y(0.).length()
}
fn flat_max(p: Vec3) -> f32 {
    p.x.abs().max(p.z.abs())
}
fn support_height(item: &Part) -> f32 {
    let d = furnish::spec(item.k).dims;
    let mut high = terrain::floor(item.p.x, item.p.z);
    for dx in [-0.93, 0.93] {
        for dz in [-0.93, 0.93] {
            let q = item.p + rotate(vec3(dx * d.x, 0., dz * d.z), item.turn);
            high = high.max(terrain::floor(q.x, q.z));
        }
    }
    high - 0.035
}
impl Layout {
    // Resolve the whole structure using one origin. Timber bearings use
    // terrain samples for every deck, then share a common vertical shift.
    // Loose beds and campfires instead follow the soil beneath each footprint.
    pub(super) fn prepare(
        &mut self,
        w: &Workshop,
        c: Camera,
        parts: &[Part],
        mode: Mode,
    ) -> Result<f32, String> {
        let mut issue = None;
        let mut wood = false;
        for a in parts {
            if a.timber() {
                wood = true;
                self.wood
                    .push(super::super::blueprint(a.k), a.p, a.turn, a.offset);
            }
        }
        let mut lift = 0.;
        if mode != Mode::Selection {
            if wood {
                issue = self.wood.fit(c.eye, mode == Mode::Free, &mut lift).err();
            } else if mode == Mode::Free {
                // Anchor the lowest ground course. Upper storeys retain their
                // exact relative heights even when the hillside changes.
                let high = parts
                    .iter()
                    .filter(|a| a.k >= 344 && furnish::spec(a.k).mode == furnish::Mode::Floor)
                    .map(|a| support_height(a) - a.p.y)
                    .reduce(f32::max);
                if let Some(y) = high {
                    lift = y;
                } else if let Some(root) = parts.iter().min_by(|a, b| a.p.y.total_cmp(&b.p.y)) {
                    lift = terrain::walking_height(root.p + Vec3::Y * 0.6) - root.p.y;
                }
            }
        }
        let tiles = self.wood.tiles();
        for a in parts {
            if a.timber() {
                continue;
            }
            let k = a.k;
            let mut p = a.p + Vec3::Y * lift;
            let rot = a.turn;
            if mode != Mode::Selection {
                let on_tile = tiles
                    .iter()
                    .any(|&q| flat_max(q - p) < 1.62 && (p.y - q.y).abs() < 0.03);
                if matches!(k,39|40|52..=55|151..=204) || ((42..=79).contains(&k) && !on_tile) {
                    p.y = terrain::rock_top(p.x, p.z);
                }
            }
            match k {
                39 | 40 => self.hearths.push((p, k == 40)),
                42..=79 => self.camp.push(camp::Part {
                    p,
                    k: k - 42,
                    r: rot,
                    left: None,
                }),
                151..=204 => self.garden.push(garden::Plot::new(0, k, p, rot, w.bag.day)),
                205..=253 => self.stone.push(routes::Site {
                    k,
                    p,
                    rot,
                    open: false,
                }),
                254..=343 => {
                    let mut s = harbor::Site { k, p, rot };
                    if s.wet() {
                        s.p.y = 0.;
                    }
                    self.harbor.push(s)
                }
                _ => self.fittings.push(furnish::Item {
                    s: harbor::Site { k, p, rot },
                    open: false,
                    text: a.text.clone(),
                }),
            }
        }
        if mode == Mode::Selection {
            return Ok(0.);
        }
        if let Some(problem) = issue {
            return Err(problem.into());
        }
        if parts.iter().any(|a| flat_max(a.p) + 1.7 >= world::bound()) {
            return Err("Outside the island boundary".into());
        }
        if parts.iter().any(|a| matches!(a.k, 113..=127)) && w.progress.level < 2 {
            return Err("Install bellows for bench III".into());
        }
        if parts.iter().any(|a| matches!(a.k,93..=99|105..=112)) && w.progress.level < 1 {
            return Err("Fit a tool rack for bench II".into());
        }
        for &p in &tiles {
            if w.bag.protects(p, 2.1)
                || w.camp.protected(p, 1.6)
                || furnish::on_tile(p)
                || logging::protects(p, 2.25)
            {
                return Err("Leave the foundation clear of trees and fittings".into());
            }
        }
        if !self.stone.is_empty() {
            self.staged = Some(routes::Addition::prepare(&self.stone, c.eye)?);
        }
        if !self.harbor.is_empty() {
            if self.harbor.iter().any(|s| s.blocks(c.eye, 1.62)) {
                return Err("Step clear of the dock".into());
            }
            harbor::check_plan(&self.harbor, &tiles)?;
        }
        self.validate_fittings(w, c.eye, &tiles)?;
        self.validate_camp(w, c, &tiles)?;
        w.garden.check_plan(&self.garden, c.eye)?;
        for b in &self.garden {
            if construction::plot(b.p, 0.4)
                || w.camp.protected(b.p, 0.5)
                || w.bag.protects(b.p, 0.5)
                || logging::protects(b.p, 0.5)
            {
                return Err("Clear the garden plot first".into());
            }
        }
        Ok(lift)
    }
    fn validate_fittings(&self, w: &Workshop, eye: Vec3, tiles: &[Vec3]) -> Result<(), String> {
        if !furnish::fits(&self.fittings) {
            return Err("A building piece is in the way".into());
        }
        for (j, item) in self.fittings.iter().enumerate() {
            let s = item.s;
            let a = furnish::spec(s.k);
            let r = a.dims.x.min(a.dims.z).min(0.34);
            if furnish::blocks(item, eye, 1.62) {
                return Err("Step clear of the marked building".into());
            }
            if construction::occupied(s.p, 0.06)
                || w.camp.protected(s.p, r)
                || w.bag.protects(s.p, r)
                || garden::protects(s.p, r)
                || routes::protects(s.p, r)
                || harbor::solid(s.p, r)
                || self.fittings[..j].iter().any(|b| furnish::overlaps(s, b.s))
            {
                return Err(format!("Leave room beside the {}", a.name));
            }
            let gap = s.p.y - terrain::floor(s.p.x, s.p.z);
            if gap < -0.25 || logging::protects(s.p, r) {
                return Err("Level the building site or clear nearby trees".into());
            }
            let on_deck = tiles.iter().any(|&tile| {
                let d = s.p - tile;
                flat_max(d) < 1.76
                    && (d.y.abs() < 0.08
                        || d.y > 2.1
                            && d.y < 2.8
                            && matches!(a.mode, furnish::Mode::Roof | furnish::Mode::Beam))
            });
            if gap > 0.43 && !on_deck {
                let rests = self.fittings.iter().any(|base| {
                    let d = s.p - base.s.p;
                    if d.y <= 0.01 {
                        return false;
                    }
                    let b = furnish::spec(base.s.k);
                    let over =
                        (d.y - b.dims.y).abs() < 0.30 || b.top > 0. && (d.y - b.top).abs() < 0.05;
                    let m = match a.mode {
                        furnish::Mode::Roof | furnish::Mode::Beam => 2.5,
                        furnish::Mode::Floor => a.dims.x.min(a.dims.z),
                        _ => 0.12,
                    };
                    over && d.dot(base.s.right()).abs() <= b.dims.x + m
                        && d.dot(base.s.side()).abs() <= b.dims.z + m
                });
                if !rests {
                    return Err(format!("Include the support below the {}", a.name));
                }
            }
        }
        Ok(())
    }
    fn validate_camp(&self, w: &Workshop, c: Camera, tiles: &[Vec3]) -> Result<(), String> {
        if w.bag.sites.len() + self.hearths.len() > 96 || w.camp.list.len() + self.camp.len() > 320
        {
            return Err("Camp limit reached".into());
        }
        for &(p, forge) in &self.hearths {
            if !(0.33..=104.).contains(&p.y)
                || w.bag.protects(p, 1.2)
                || w.camp.protected(p, 1.)
                || construction::plot(p, 0.9)
                || garden::protects(p, 1.)
                || logging::protects(p, 1.)
                || terrain::in_temple(p)
                || flat(p - c.eye) < 1.45
            {
                return Err("Choose a clear dry site for the fire".into());
            }
            let reach = if forge { 1.1 } else { 0.86 };
            for j in 0..10 {
                let a = j as f32 * std::f32::consts::TAU / 10.;
                let q = p + vec3(a.cos(), 0., a.sin()) * reach;
                if (terrain::rock_top(q.x, q.z) - p.y).abs() > 0.28 {
                    return Err("Level the ground around the hearth".into());
                }
            }
        }
        for b in &self.camp {
            let p = b.p;
            let r = campart::radius(b.k) * 0.68;
            if (10..=13).contains(&b.k) && !self.hearths.contains(&(p, false)) {
                return Err("Include the campfire beneath the cooking station".into());
            }
            if p.y < 0.0
                || p.y >= 109.
                || flat(p - c.eye) < r + 0.22
                || w.bag.protects(p, r)
                || w.camp.protected(p, r)
                || garden::protects(p, r)
                || routes::protects(p, r)
                || harbor::solid(p, r)
                || construction::occupied(p, r)
                || logging::protects(p, r)
                || w.camp.stores.contains_key(&b.id())
            {
                return Err("Move the camp clear of other structures".into());
            }
            if !tiles
                .iter()
                .any(|&q| flat_max(p - q) < 1.62 && (p.y - q.y).abs() < 0.03)
                && p.y < 0.22
            {
                return Err("Choose dry ground for the camp".into());
            }
        }
        Ok(())
    }
    pub(super) fn draw(&self, m: &mut Mesh, c: Camera) {
        let count = self.wood.count()
            + self.stone.len()
            + self.harbor.len()
            + self.fittings.len()
            + self.garden.len()
            + self.hearths.len()
            + self.camp.len();
        let mut ghost = super::preview::Batch::new(m, count);
        for i in 0..self.wood.count() {
            ghost.piece(|m| self.wood.draw(m, i));
        }
        for s in &self.stone {
            ghost.piece(|m| s.draw(m))
        }
        for s in &self.harbor {
            ghost.piece(|m| s.draw(m, c))
        }
        for item in &self.fittings {
            ghost.piece(|m| furnish::draw(m, item))
        }
        for b in &self.garden {
            ghost.piece(|m| b.render(m))
        }
        for &(p, forge) in &self.hearths {
            ghost.piece(|m| hearth::preview(m, p, forge))
        }
        for b in &self.camp {
            ghost.piece(|m| campart::draw(m, b.k, b.p, b.r, c.t, true, 0))
        }
    }
    pub(super) fn commit(self, w: &mut Workshop) -> Result<(), String> {
        // Only the workshop game thread can mutate these stores. All checks
        // finish before the first insertion. Only the first append can fail.
        if !self.fittings.is_empty() {
            furnish::append(&self.fittings)?;
        }
        self.wood.commit();
        if let Some(add) = self.staged {
            add.commit()
        }
        harbor::append_plan(self.harbor);
        for &(p, forge) in &self.hearths {
            husbandry::disturb(p, if forge { 1.1 } else { 0.86 })
        }
        w.bag.sites.extend(self.hearths);
        for b in &self.camp {
            husbandry::disturb(b.p, 0.78 * campart::radius(b.k))
        }
        w.camp.list.extend(self.camp);
        w.garden.append_plan(self.garden);
        Ok(())
    }
}

pub(super) struct Cache {
    index: usize,
    variant: Option<(usize, usize)>,
    pose: Pose,
    fixed: bool,
    t: f32,
    mesh: Mesh,
    pub(super) problem: Option<String>,
}
impl Cache {
    pub(super) fn draw(&self, m: &mut Mesh) {
        append_mesh(&self.mesh, m)
    }
}
pub(super) fn append_mesh(src: &Mesh, m: &mut Mesh) {
    let off = m.vtx.len() as u32;
    m.vtx.extend_from_slice(&src.vtx);
    if off == 0 {
        m.idx.extend_from_slice(&src.idx)
    } else {
        m.idx.extend(src.idx.iter().map(|i| off + i))
    }
}
// Normalized, view-independent model space for the editor. Only the
// working copy is transformed. Placement and collision use world space.
pub(super) fn inspection_model(mesh: &mut Mesh) {
    if mesh.vtx.is_empty() {
        return;
    }
    let yaw = glam::Quat::from_rotation_y(-0.46);
    let pitch = glam::Quat::from_rotation_x(0.34);
    let orientation = pitch * yaw;
    let mut lo = Vec3::splat(f32::INFINITY);
    let mut hi = Vec3::splat(f32::NEG_INFINITY);
    for v in &mut mesh.vtx {
        let p = orientation * Vec3::from_array(v.p);
        lo = lo.min(p);
        hi = hi.max(p);
        v.n = (orientation * Vec3::from_array(v.n)).to_array();
        v.p = p.to_array();
    }
    let center = (lo + hi) * 0.5;
    let size = (hi - lo).max(Vec3::splat(0.001));
    for v in &mut mesh.vtx {
        v.p = (Vec3::from_array(v.p) - center).to_array();
        v.motion = [size.x, size.y, size.z, 0.];
        v.aux = 2.;
    }
}
pub(super) fn cached<'a>(
    w: &Workshop,
    cache: &'a mut Option<Cache>,
    c: Camera,
    i: usize,
    pose: Pose,
    fixed: bool,
    swap: Option<(&Design, usize, usize)>,
) -> &'a Cache {
    let variant = swap.map(|(_, from, to)| (from, to));
    let keep = cache.as_ref().is_some_and(|g| {
        g.index == i
            && g.variant == variant
            && g.pose == pose
            && g.fixed == fixed
            && (variant.is_some() || (c.t - g.t).abs() < if fixed { 1.0 } else { 0.24 })
    });
    if !keep {
        let mut batch = Layout::default();
        let design = swap.map_or(&w.blueprints.plans[i], |(plan, _, _)| plan);
        let parts = design.project(pose);
        let problem = batch
            .prepare(
                w,
                c,
                &parts,
                if variant.is_some() {
                    Mode::Selection
                } else if fixed {
                    Mode::Fixed
                } else {
                    Mode::Free
                },
            )
            .err();
        let mut mesh = Mesh::default();
        batch.draw(&mut mesh, c);
        if variant.is_some() {
            inspection_model(&mut mesh);
        } else {
            camp::color(&mut mesh, problem.is_none());
        }
        *cache = Some(Cache {
            index: i,
            variant,
            pose,
            fixed,
            t: c.t,
            mesh,
            problem,
        });
    }
    cache.as_ref().unwrap()
}

pub(super) fn ring(m: &mut Mesh, p: Vec3, radius: f32) {
    let n = 80;
    let point = |a: f32| {
        let ray = vec3(a.cos(), 0., a.sin());
        let pos = p + ray * radius;
        let h = terrain::walking_height(pos + Vec3::Y * 1.6);
        pos.with_y(h.max(p.y - 0.2) + 0.075)
    };
    let mut prev = point(0.);
    for i in 1..=n {
        let next = point(i as f32 * std::f32::consts::TAU / n as f32);
        let mut edge = |q: Vec3| m.v(q, Vec3::Y, Vec3::ONE, 1., 1.);
        let a = edge(prev);
        let b = edge(prev + Vec3::Y * 0.12);
        let d = edge(next);
        let e = edge(next + Vec3::Y * 0.12);
        m.quad(a, b, e, d);
        m.quad(d, e, b, a);
        prev = next;
    }
}
