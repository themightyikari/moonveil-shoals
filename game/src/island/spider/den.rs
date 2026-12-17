use super::*;
mod brood;
pub(super) use brood::{cave_visit,Nest};
const CELL: f32 = 33.;
const CAVE_SLOTS: [usize; 6] = [0, 4, 2, 5, 1, 3];

fn ground(q: Vec3, cave: bool) -> f32 {
    if cave {
        terrain::floor(q.x, q.z)
    } else {
        terrain::rock_top(q.x, q.z)
    }
}
pub(super) fn footing(q: Vec3, cave: bool, at_home: bool) -> Option<(Vec3, Vec3)> {
    if q.x.abs().max(q.z.abs()) > world::bound() - 1. {
        return None;
    }
    let p = q.with_y(ground(q, cave));
    if !p.is_finite() || p.y < 0.19 {
        return None;
    }
    if cave && !terrain::soffit(p).is_some_and(|h| h > p.y + 1.91) {
        return None;
    }
    if !cave && at_home && p.y < 1.1 {
        return None;
    }
    let offset = if at_home { 0.75 } else { 0.43 };
    let x = Vec3::X * offset;
    let z = Vec3::Z * offset;
    let beds = [p + x, p - x, p + z, p - z].map(|pt| ground(pt, cave));
    if beds.iter().any(|&h| (h - p.y).abs() > offset * 0.71) {
        return None;
    }
    let up = vec3(beds[1] - beds[0], 2. * offset, beds[3] - beds[2]).normalize_or_zero();
    if up.y < 0.82 {
        return None;
    }
    let center = p + Y * 0.82;
    if !terrain::safe(center)
        || !clearance::swimmable(center, 0.46)
        || !construction::room(p + Y * EYE)
        || construction::supports_at(p, 0.46)
        || construction::protects(p, 0.42)
    {
        return None;
    }
    Some((p, up))
}
fn surface(seed: u64, i: i32, j: i32) -> Option<Hunter> {
    let id = ID | (world::key(seed, 0x737069646572, i, j, 0) & !MASK);
    let mut best = None;
    let mut score = -0.01;
    for pick in 0..11 {
        let x = (i as f32 + 0.16 + 0.68 * unit(id ^ (pick * 2 + 14))) * CELL;
        let z = (j as f32 + 0.16 + 0.68 * unit(id ^ (pick * 2 + 15))) * CELL;
        // The open ocean beyond the archipelago has no land dens. Avoid
        // sampling the expensive streamed ocean surface during a long sail.
        if x.abs().max(z.abs()) >= 252. || terrain::height(x, z) < 0.98 {
            continue;
        }
        let q = vec3(x, 0., z);
        let habitat = if let Some(m) = atoll::near(seed, x, z) {
            let (u, v) = m.local(q);
            let site = upland::sample(m, u, v);
            if matches!(site.habitat, upland::Habitat::Strand)
                || site.forest < 0.18 && site.light > 0.79
            {
                continue;
            }
            site.forest + 0.28 * site.moisture + 0.13 * site.trail
        } else if x.abs().max(z.abs()) < 86. && unit(id ^ 6) > 0.39 {
            0.34 + unit(id ^ pick) * 0.25
        } else {
            continue;
        };
        if habitat > score {
            if let Some((p, n)) = footing(q, false, true) {
                score = habitat;
                best = Some(Hunter::new(id, p, n, false));
                if habitat > 0.98 {
                    break;
                }
            }
        }
    }
    best
}
fn tunnel(m: atoll::Island, slot: usize) -> Option<Hunter> {
    let id = ID | (world::key(m.seed, 0x76656e6f6d, m.id as i32, slot as i32, 1) & !MASK);
    for i in 0..9 {
        let a = (unit(id ^ (25 + i * 2)) - 0.5) * 8.;
        let b = (unit(id ^ (26 + i * 2)) - 0.5) * 3.2;
        if let Some((p, n)) = footing(caverns::spine(m, slot, a, b), true, true) {
            return Some(Hunter::new(id, p, n, true));
        }
    }
    None
}
// Rehearse only on demand, never in the per-frame steering path.
// Simulate the two step sizes most likely to disagree at a narrow ledge.
fn can_reach(mut probe: Hunter, view: Camera, dt: f32) -> bool {
    probe.left = 0.; // Skip the stationary alert.
    let mut result = Contact::default();
    for _ in 0..(3. / dt).ceil() as u32 {
        probe.step(dt, view, false, true, true, &mut result);
        if result.damage > 0 {
            return true;
        }
        if matches!(probe.mode, Mode::BackOff | Mode::Search | Mode::Breathe)
            || probe.plan.obstructed
        {
            break;
        }
    }
    false
}
impl Web {
    fn admit(&mut self, mut h: Hunter) {
        if self.vacant.contains_key(&h.id)
            || self
                .hunters
                .iter()
                .any(|a| a.id == h.id || a.home.distance_squared(h.home) < if a.cave && h.cave {5.76}else{16.})
        {
            return;
        }
        if let Some((hp, _)) = self.injured.get(&h.id) {
            h.hp = *hp;
        }
        self.hunters.push(h)
    }
    pub(super) fn stream(&mut self, eye: Vec3) {
        let spec = world::active();
        if spec.generator < 10 {
            return;
        }
        let key = ((eye.x / CELL).floor() as i32, (eye.z / CELL).floor() as i32);
        let revision = terrain::digging::mask().map(|m| m.revision());
        let region = (spec.seed, key.0, key.1, revision);
        if self.visited == Some(region) {
            return;
        }
        let changed = self.visited.is_some_and(|old| old.3 != revision);
        self.visited = Some(region);
        self.nests.clear();
        if eye.x.abs().max(eye.z.abs()) > 252. + 2. * CELL {
            self.hunters.clear();
            return;
        }
        self.hunters.retain_mut(|h| {
            if flat(h.home - eye).length_squared() > 76. * 76. {
                return false;
            }
            if changed {
                let Some((p, n)) = footing(h.p, h.cave, true) else {
                    return false;
                };
                h.p = p;
                h.up = n;
            }
            true
        });
        for i in key.0 - 1..=key.0 + 1 {
            for j in key.1 - 1..=key.1 + 1 {
                if let Some(h) = surface(spec.seed, i, j) {
                    if !brood::occupied(h.home) { self.admit(h) }
                }
            }
        }
        for m in atoll::islands(spec.seed) {
            if flat(eye - m.o).length_squared() > 118. * 118. {
                continue;
            }
            for k in CAVE_SLOTS {
                if flat(eye - caverns::spine(m, k, 0., 0.)).length_squared() > 67. * 67. {
                    continue;
                }
                if let Some(h) = tunnel(m, k) {
                    self.brood(m,k,h)
                }
            }
        }
    }
    fn opening(&self, c: Camera, id: u64) -> Option<(Camera, Hunter)> {
        let h = self.hunters.iter().find(|h| h.id == id && h.hp > 0)?;
        for d in [5.7, 4.4, 3.65, 3.15, 2.8] {
            for j in 0..18 {
                let q = h.p + heading(h.yaw + j as f32 * TAU / 18.) * d;
                let feet = q.with_y(ground(q, h.cave));
                if feet.y < 0.19 || (feet.y - h.p.y).abs() > 1.25 {
                    continue;
                }
                let eye = feet + Y * EYE;
                let mut view = c;
                view.look(eye, h.center());
                view.float = false;
                view.motion.foot = true;
                view.eye = eye;
                if !walking::valid(view)
                    || !foragers::visible(eye, h.center())
                    || construction::supports_at(feet, 0.4)
                {
                    continue;
                }
                if self
                    .hunters
                    .iter()
                    .any(|a| feet.distance_squared(a.p) < 2.65 * 2.65)
                {
                    continue;
                }
                if !(1..6).all(|k| {
                    let q = h.p.lerp(feet, k as f32 / 6.);
                    (ground(q, h.cave) - q.y).abs() < 0.54
                        && clearance::swimmable(q + Y * 0.73, 0.37)
                }) {
                    continue;
                }
                // A clear sight line can hide a blocked lunge or a flank
                // into rocks. Try the actual foot and contact solver on a
                // private copy, once when the player requests a den.
                let route = if d >= 3.9 {
                    &[1., -1., 0.][..]
                } else {
                    &[0.][..]
                };
                for &side in route {
                    let mut opener = *h;
                    let delta = flat(feet - h.p);
                    opener.yaw = delta.x.atan2(delta.z);
                    opener.plan = Pursuit::new(h.id);
                    if side == 0. {
                        opener.plan.flank_delay = 4.;
                    } else {
                        opener.plan.side *= side;
                    }
                    opener.enter(Mode::Listen, 1.2);
                    opener.sight = 0.;
                    opener.last = feet;
                    opener.speed = 0.;
                    if can_reach(opener, view, MAX_STEP) && can_reach(opener, view, MAX_STEP * 0.5)
                    {
                        return Some((view, opener));
                    }
                }
            }
        }
        None
    }
    fn near_focus(&mut self, c: Camera, origin: Vec3) -> Option<Camera> {
        self.stream(origin);
        let mut ids = self
            .hunters
            .iter()
            .filter(|a| a.hp > 0)
            .map(|a| (a.id, a.p.distance(origin) + if a.cave { 8. } else { 0. }))
            .collect::<Vec<_>>();
        ids.sort_by(|a, b| a.1.total_cmp(&b.1));
        for (id, _) in ids {
            let Some((view, opener)) = self.opening(c, id) else {
                continue;
            };
            let h = self.hunters.iter_mut().find(|a| a.id == id)?;
            *h = opener;
            self.sample = None;
            return Some(view);
        }
        None
    }
}
pub(super) fn focus(c: Camera) -> Option<Camera> {
    WEB.with_borrow_mut(|s| {
        if let Some(v) = s.near_focus(c, c.eye) {
            return Some(v);
        }
        for m in atoll::islands(world::active().seed) {
            if let Some(v) = s.near_focus(c, m.o) {
                return Some(v);
            }
        }
        s.stream(c.eye);
        None
    })
}
pub(super) fn separate(c: &mut Camera) {
    if !c.motion.foot {
        return;
    }
    WEB.with_borrow_mut(|s| {
        for h in &mut s.hunters {
            if h.hp == 0 {
                continue;
            }
            let delta = c.eye - Y * EYE - h.p;
            let dist = flat(delta).length();
            let radius = 0.68 * h.scale + 0.28;
            if delta.y.abs() > 1.14 || dist >= radius {
                continue;
            }
            let n = flat(delta).normalize_or(heading(h.yaw));
            let step = n * (radius - dist);
            let mut shifted = *c;
            shifted.eye += step;
            let floor = terrain::walking_height(shifted.eye);
            let rise = floor + EYE - c.eye.y;
            if rise.abs() < 0.38 && c.motion.fall == 0. {
                shifted.eye.y += rise
            }
            if rise < 0.38 && walking::valid(shifted) {
                c.eye = shifted.eye;
            } else if let Some((p, n)) = footing(h.p - step, h.cave, false) {
                if (p.y - h.p.y).abs() < 0.35 {
                    h.p = p;
                    h.up = n;
                }
            }
        }
    })
}
pub(super) fn save() -> Value {
    WEB.with_borrow(|s| {
        json!({
            "vacant":s.vacant.iter().map(|(&id,&t)|(id,t)).collect::<Vec<_>>(),
            "hurt":s.injured.iter().map(|(&id,&hp)|(id,hp)).collect::<Vec<_>>(),
            "silk":s.drops.iter().map(|(&id,p)|(id,p.to_array())).collect::<Vec<_>>()
        })
    })
}
pub(super) fn load(v: &Value) {
    WEB.with_borrow_mut(|s| {
        *s = Web::default();
        for (id, t) in serde_json::from_value::<Vec<(u64, f32)>>(v["vacant"].clone())
            .unwrap_or_default()
            .into_iter()
            .take(2048)
        {
            if id & MASK == ID && (0.0..=345.).contains(&t) {
                s.vacant.insert(id, t);
            }
        }
        for (id, (hp, t)) in serde_json::from_value::<Vec<(u64, (u32, f32))>>(v["hurt"].clone())
            .unwrap_or_default()
            .into_iter()
            .take(2048)
        {
            if id & MASK == ID
                && (1..HP).contains(&hp)
                && (0.0..=121.).contains(&t)
                && !s.vacant.contains_key(&id)
            {
                s.injured.insert(id, (hp, t));
            }
        }
        for (id, pos) in serde_json::from_value::<Vec<(u64, [f32; 3])>>(v["silk"].clone())
            .unwrap_or_default()
            .into_iter()
            .take(2048)
        {
            let p = Vec3::from_array(pos);
            if id & MASK == ID && p.is_finite() && p.abs().max_element() < 2400. {
                s.drops.insert(id, p);
            }
        }
    })
}
