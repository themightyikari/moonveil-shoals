use super::*;

const RANGE: f32 = 9.;
#[derive(Clone, Copy)]
struct Deck {
    p: Vec3,
    half: Vec3,
}
impl Deck {
    fn trace(self, c: Camera) -> Option<(f32, Vec3)> {
        let d = c.dir();
        if d.y >= -0.01 {
            return None;
        }
        let t = (self.p.y - c.eye.y) / d.y;
        let q = c.eye + d * t;
        let gap = (q - self.p).abs() - self.half;
        (t > 0. && t < RANGE && gap.x <= 0.04 && gap.z <= 0.04).then_some((t, q))
    }
    fn edge(self, target: Vec3, snap: u8) -> Vec3 {
        if (1..=4).contains(&snap) {
            return SIDES[snap as usize - 1];
        }
        let v = (target - self.p) / (self.half + Y);
        if v.x.abs() > v.z.abs() {
            Vec3::X * v.x.signum()
        } else {
            Vec3::Z * v.z.signum()
        }
    }
    fn fit(self, mut s: Site, target: Vec3, snap: u8) -> Site {
        let n = self.edge(target, snap);
        if s.deck() {
            s.rot = SIDES.iter().position(|a| *a == n).unwrap_or(0) as u8;
            let length = self.half.dot(n.abs()) + s.dims().z;
            s.p = self.p + n * length;
        } else if s.k == 273 {
            // The eye sits just inside the deck. The pad hangs over the rim.
            s.rot = SIDES.iter().position(|a| *a == n).unwrap_or(0) as u8;
            let tangent = s.right();
            let slide = (self.half.dot(tangent.abs()) - s.dims().x - 0.23).max(0.);
            s.p = self.p
                + n * (self.half.dot(n.abs()) - s.dims().z)
                + tangent * (target - self.p).dot(tangent).clamp(-slide, slide);
        } else {
            let lim = (self.half - s.half() - Vec3::splat(0.028)).max(Vec3::ZERO);
            let d = ((target - self.p) * 10.).round() / 10.;
            let offset = if (1..=4).contains(&snap) {
                n * lim
            } else {
                d.clamp(-lim, lim)
            };
            s.p = self.p + offset;
        }
        s
    }
}
fn deck(s: Site) -> Deck {
    Deck {
        p: s.p,
        half: s.half(),
    }
}
fn bearing(s: Site, a: Deck) -> bool {
    let q = s.p - a.p;
    if s.deck() {
        let gap = q.abs() - s.half() - a.half;
        q.y.abs() < 0.03
            && ((gap.x.abs() < 0.02 && gap.z < -0.45) || (gap.z.abs() < 0.02 && gap.x < -0.45))
    } else {
        q.y.abs() < 0.03
            && q.x.abs() + s.half().x <= a.half.x + 0.01
            && q.z.abs() + s.half().z <= a.half.z + 0.01
    }
}
fn bearings(s: Site, list: &[Entry]) -> bool {
    let mut any = false;
    construction::harbor_decks(|p| {
        any |= bearing(
            s,
            Deck {
                p,
                half: vec3(1.6, 0., 1.6),
            },
        )
    });
    any || list
        .iter()
        .any(|v| v.s != s && v.s.deck() && !v.s.ramp() && bearing(s, deck(v.s)))
}
fn overlaps(s: Site, v: Site) -> bool {
    let gap = (s.p - v.p).abs() - s.half() - v.half();
    if gap.x >= -0.009 || gap.z >= -0.009 {
        return false;
    }
    if s.deck() != v.deck() && !s.wet() && !v.wet() {
        let (item, d) = if s.deck() { (v, s) } else { (s, v) };
        if !d.ramp() && bearing(item, deck(d)) {
            return false;
        }
    }
    true
}
fn check(s: Site, list: &[Entry]) -> Result<(), &'static str> {
    check_with(s, list, &[])
}
fn check_with(s: Site, list: &[Entry], planned: &[Vec3]) -> Result<(), &'static str> {
    if !s.valid() {
        return Err("Outside the harbor area");
    }
    if list.len() >= LIMIT {
        return Err("Dismantle an old fitting first");
    }
    if list.iter().any(|a| overlaps(s, a.s)) {
        return Err("Leave space beside other dock fittings");
    }
    let p = s.p;
    let extent = s.half();
    let rad = extent.x.max(extent.z);
    let floor = terrain::floor(p.x, p.z);
    if s.wet() {
        let depth = if s.k >= 290 { 1.15 } else { 0.35 };
        if !floor.is_finite() || floor > -depth {
            return Err(if s.k >= 290 {
                "Find water at least 1.15 m deep"
            } else {
                "Move into the channel"
            });
        }
        if construction::dock_solid(p, rad) {
            return Err("Clear the edge of the pier");
        }
        return Ok(());
    }
    if routes::protects(p, rad * 0.76)
        || garden::protects(p, rad * 0.76)
        || logging::protects(p, rad * 0.60)
    {
        return Err("Leave room beside trees, beds and stonework");
    }
    if construction::occupied(p, rad * 0.80) {
        return Err("Clear the pier first");
    }
    let on_deck = bearings(s, list) || planned.iter().any(|&p| {
        bearing(s, Deck { p, half: vec3(1.6, 0., 1.6) })
    });
    if s.deck() {
        let mut overlap = false;
        construction::harbor_decks(|a| {
            let delta = (p - a).abs() - extent;
            if delta.x < 1.59 && delta.z < 1.59 {
                overlap = true;
            }
        });
        if overlap {
            return Err("Choose an exposed deck edge");
        }
        if !on_deck {
            if matches!(s.k, 266 | 267 | 276) {
                return Err("Aim at the edge of a pier or float");
            }
            if matches!(s.k, 268 | 277)
                && ((p.y - 0.34).abs() > 0.04 || floor > -0.12 || floor < -16.)
            {
                return Err("Anchor in coastal water or snap to a deck");
            }
            if matches!(s.k, 254 | 269) && (!(-0.10..=2.5).contains(&p.y) || floor < -2.4) {
                return Err("Fit the ramp at the waterline");
            }
        }
        for z in [-0.94, 0., 0.94] {
            for x in [-0.92, 0., 0.92] {
                let dz = z * s.dims().z;
                let point = s.p + s.right() * x * s.dims().x + s.side() * dz;
                let y = s.height(dz);
                if terrain::floor(point.x, point.z) > y + 0.10 {
                    return Err("Rotate toward open water");
                }
                if !terrain::safe(point.with_y(y + walking::EYE)) {
                    return Err("Check headroom above the landing");
                }
            }
        }
    } else if !on_deck {
        if matches!(s.k, 271..=273) {
            return Err("Aim at the top of a deck");
        }
        if floor < 0.03 || (floor - p.y).abs() > 0.18 {
            return Err("Build on dry ground or a deck");
        }
        if construction::timber_plot(p, rad * 0.85) {
            return Err("Keep the whole base on one bay");
        }
        for x in [-0.83, 0.83] {
            for z in [-0.83, 0.83] {
                let bed = terrain::floor(p.x + x * extent.x, p.z + z * extent.z);
                if (bed - p.y).abs() > 0.32 {
                    return Err("Level the ground first");
                }
            }
        }
    }
    if !terrain::safe(s.p + Y * (s.dims().y + 0.05)) {
        return Err("Clear the space above");
    }
    Ok(())
}
pub(in crate::island) fn place(s: Site) -> Result<(), &'static str> {
    check(s, &read())?;
    let mut list = write();
    if list.len() >= LIMIT || list.iter().any(|b| overlaps(s, b.s)) {
        return Err("Space already occupied");
    }
    list.push(Entry::new(s));
    Ok(())
}
pub(in crate::island) fn check_plan(sites: &[Site], planned: &[Vec3]) -> Result<(), &'static str> {
    let mut staged = read().clone();
    for &s in sites {
        check_with(s, &staged, planned)?;
        staged.push(Entry::new(s));
    }
    Ok(())
}
pub(in crate::island) fn remove(s: Site) -> Result<(), &'static str> {
    let old = read().clone();
    let index = old.iter().position(|v| v.s == s).ok_or("Already removed")?;
    if s.deck() && !s.ramp() {
        let mut next = old.clone();
        next.remove(index);
        for entry in &next {
            let b = entry.s;
            if bearing(b, deck(s))
                && !bearings(b, &next)
                && (!b.deck() || b.ramp() || (b.p.y - 0.34).abs() > 0.04)
            {
                return Err("Remove the supported fitting first");
            }
        }
    }
    let mut list = write();
    if list.get(index).map(|b| b.s) != Some(s) {
        return Err("Aim at the fitting again");
    }
    list.remove(index);
    drop(list);
    if s.k>=300 {super::super::settlement::forget(s)}else if s.k >= 290 {
        fishery::forget(s.k, s.p);
    }
    Ok(())
}
pub(in crate::island) fn plan(
    c: Camera,
    k: usize,
    rot: u8,
    snap: u8,
) -> (Site, Option<&'static str>) {
    let d = c.dir();
    let mut s = Site {
        k,
        p: c.eye + d * 3.6,
        rot: rot % 4,
    };
    let ground = terrain::digging::first_surface(c.eye, d);
    let sea = if d.y.abs() > 0.012 {
        let t = -c.eye.y / d.y;
        (0.15..RANGE).contains(&t).then_some(c.eye + d * t)
    } else {
        None
    };
    let mut anchor = None;
    let mut dist = ground.map(|p| p.distance(c.eye) + 0.1).unwrap_or(RANGE);
    if snap != 5 && !s.wet() {
        let mut visit = |a: Deck| {
            if let Some((t, q)) = a.trace(c) {
                if t <= dist {
                    anchor = Some((a, q));
                    dist = t;
                }
            }
        };
        construction::harbor_decks(|p| {
            visit(Deck {
                p,
                half: vec3(1.6, 0., 1.6),
            })
        });
        for item in read().iter() {
            if item.s.deck() && !item.s.ramp() {
                visit(deck(item.s))
            }
        }
    }
    if let Some((a, q)) = anchor {
        s = a.fit(s, q, snap);
    } else if s.wet() || matches!(k, 268 | 277) {
        let Some(p) =
            sea.or_else(|| (c.eye.y.abs() < 0.45 && d.y.abs() < 0.55).then_some(c.eye + d * 3.7))
        else {
            return (s, Some("Aim at the water surface"));
        };
        s.p = p.with_y(if s.wet() { 0. } else { 0.34 });
    } else if let Some(target) = ground {
        s.p = (target * 8.).round() / 8.;
        s.p.y = terrain::floor(s.p.x, s.p.z);
        if s.deck() {
            let mut top = s.p.y;
            for z in [-0.96, 0., 0.96] {
                let dz = z * s.dims().z;
                for x in [-0.95, 0.95] {
                    let q = s.p + s.right() * x * s.dims().x + s.side() * dz;
                    top = top.max(terrain::floor(q.x, q.z) + s.p.y - s.height(dz))
                }
            }
            s.p.y = top + 0.035;
        }
    } else {
        return (s, Some("Aim down at a shore or deck"));
    }
    if s.p.distance(c.eye) > RANGE {
        return (s, Some("Move closer"));
    }
    if s.blocks(c.eye, if c.motion.foot { walking::EYE } else { 0.23 }) {
        return (s, Some("Step clear of the fitting"));
    }
    let note = check(s, &read()).err();
    (s, note)
}
