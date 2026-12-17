use super::*;

impl Site {
    pub(super) fn valid(self) -> bool {
        (205..=253).contains(&self.k)
            && self.rot < 4
            && (!self.open || matches!(self.k, 240 | 245))
            && self.p.is_finite()
            && self.p.x.abs().max(self.p.z.abs()) + self.half().max_element() <= world::bound()
            && self.p.y >= -120.
            && self.top() <= 108.
    }
    pub(super) fn overlaps(self, b: Self) -> bool {
        let gap = (self.p - b.p).abs() - self.half() - b.half();
        gap.x < -0.013 && gap.z < -0.013 && b.p.y < self.top() - 0.012 && self.p.y < b.top() - 0.012
    }
    fn edge_y(self, n: Vec3) -> Option<f32> {
        if !self.ramp() {
            return Some(self.top());
        }
        let x = n.dot(self.side());
        if x.abs() < 0.9 {
            None
        } else if x > 0. {
            Some(self.top())
        } else {
            Some(self.p.y)
        }
    }
    pub(super) fn join(self, n: Vec3, a: Self) -> Option<Self> {
        let h = a.edge_y(n)?;
        // Use the local height directly. Subtracting the old preview's
        // elevation loses a bit and makes the join depend on camera pitch.
        let own = Site {
            p: Vec3::ZERO,
            ..self
        }
        .edge_y(-n)?;
        let mut b = self;
        b.p = (a.p + n * (a.half() + self.half()).dot(n.abs())).with_y(h - own);
        Some(b)
    }
    // A butt joint only spans a drop if the walking heights meet and
    // enough edge is shared. Diagonal corner contact is never load bearing.
    fn butt(self, a: Self) -> bool {
        if !(self.walkway() && (a.walkway() || a.base())) {
            return false;
        }
        let v = self.p - a.p;
        let gap = v.abs() - self.half() - a.half();
        let n = if gap.x.abs() < 0.014 && gap.z < -0.37 {
            Vec3::X * v.x.signum()
        } else if gap.z.abs() < 0.014 && gap.x < -0.37 {
            Vec3::Z * v.z.signum()
        } else {
            return false;
        };
        self.edge_y(-n)
            .zip(a.edge_y(n))
            .is_some_and(|(u, v)| (u - v).abs() < 0.014)
    }
    fn fixed_to(self, a: Self) -> bool {
        if !matches!(self.k, 235 | 237) || !matches!(a.k, 208..=214 | 219 | 240 | 242 | 243) {
            return false;
        }
        let n = self.side();
        let d = self.p - a.p;
        let gap = d.dot(n) - a.half().dot(n.abs()) - size(self.k).z;
        gap.abs() < 0.014
            && d.dot(self.right()).abs() <= a.half().dot(self.right().abs())
            && self.p.y < a.top() - 0.09
            && self.top() > a.p.y + 0.09
    }
    fn sits_on(self, a: Self) -> bool {
        if self.fixed_to(a) {
            return true;
        }
        if self.k == 241 && a.k == 222 {
            return (self.p - a.p.with_y(a.top())).length() < 0.015;
        }
        if a.ramp()
            || !matches!(a.k,205..=219|236|238|240..=243|248|250|251|253)
            || (self.p.y - a.top()).abs() > 0.013
        {
            return false;
        }
        let gap = (self.p - a.p).abs() - a.half();
        gap.x < 0.012 && gap.z < 0.012
    }
    fn rise_at(self, u: f32) -> f32 {
        self.rise(u * size(self.k).z)
    }
    fn ground_y(self, q: Vec3) -> f32 {
        // On a two-storey bank the ceiling above the player is never soil.
        terrain::walking_height(q.with_y(self.p.y + 0.6))
    }
    fn samples(self) -> impl Iterator<Item = (Vec3, f32)> {
        let e = size(self.k);
        let resolution = if self.walkway() { 4 } else { 2 };
        (0..=resolution).flat_map(move |i| {
            (0..=resolution).map(move |j| {
                let x = (i as f32 * 2. / resolution as f32 - 1.) * 0.94;
                let z = (j as f32 * 2. / resolution as f32 - 1.) * 0.94;
                let q = self.p + self.right() * (x * e.x) + self.side() * (z * e.z);
                (q, self.rise_at(z))
            })
        })
    }
}

pub(super) fn line_clear(eye: Vec3, dir: Vec3, d: f32) -> bool {
    !terrain::digging::first_surface(eye, dir).is_some_and(|p| eye.distance(p) + 0.08 < d)
}
pub(super) fn measure(site: Site) -> Entry {
    let mut feet = [0.; 4];
    let grounded = if site.walkway() {
        let mut n = 0;
        for (i, p) in site.posts().into_iter().enumerate() {
            let gap = p.y - site.ground_y(p);
            if (-0.13..=3.20).contains(&gap) {
                feet[i] = gap.max(0.);
                n += 1;
            }
        }
        n >= 2
    } else {
        let gap = site.p.y - site.ground_y(site.p);
        (-0.26..=0.09).contains(&gap)
    };
    Entry {
        site,
        feet,
        grounded,
    }
}

// A grounded landing may carry up to two unsupported spans. Use a bounded
// propagation so loops of unsupported grates cannot support one another.
// An overhead course inherits its lower course's budget.
pub(super) fn supported(list: &[Entry]) -> Vec<bool> {
    let mut spans: Vec<u8> = list
        .iter()
        .map(|a| if a.grounded { 0 } else { u8::MAX })
        .collect();
    let mut wave: std::collections::VecDeque<usize> = list
        .iter()
        .enumerate()
        .filter(|(_, a)| a.grounded)
        .map(|(i, _)| i)
        .collect();
    while let Some(i) = wave.pop_front() {
        for (j, next) in list.iter().enumerate() {
            if spans[j] <= spans[i] {
                continue;
            }
            let n = if next.site.sits_on(list[i].site) {
                spans[i]
            } else if spans[i] < 2 && next.site.butt(list[i].site) {
                spans[i] + 1
            } else {
                continue;
            };
            if n < spans[j] {
                spans[j] = n;
                wave.push_back(j);
            }
        }
    }
    spans.into_iter().map(|u| u <= 2).collect()
}
pub(super) fn can_remove(list: &[Entry], i: usize) -> bool {
    let before = supported(list);
    let mut next = list.to_vec();
    next.remove(i);
    supported(&next)
        .into_iter()
        .enumerate()
        .all(|(j, ok)| ok || !before[if j < i { j } else { j + 1 }])
}
pub(in crate::island) fn remove(site: Site) -> Result<(), &'static str> {
    let mut list = write();
    let i = list
        .iter()
        .position(|a| a.site == site)
        .ok_or("Aim at a stone piece")?;
    if !can_remove(&list, i) {
        return Err("Brace the span or remove the upper pieces first");
    }
    list.remove(i);
    Ok(())
}

// The nearest visible floor is the anchor. Looking through a tunnel rib or
// between the uprights of an open door can still select the deck beneath.
pub(super) fn snap_to(c: Camera, b: Site, snap: u8, anchor: Site, q: Vec3) -> Option<Site> {
    if snap == 5 {
        return None;
    }
    let delta = q - anchor.p;
    let edge = if snap > 0 && snap <= 4 {
        SIDES[(snap - 1) as usize]
    } else if delta.with_y(0.).length_squared() < 0.01 {
        *SIDES
            .iter()
            .max_by(|a, b| a.dot(c.dir()).total_cmp(&b.dot(c.dir())))
            .unwrap()
    } else {
        *SIDES
            .iter()
            .max_by(|a, b| a.dot(delta).total_cmp(&b.dot(delta)))
            .unwrap()
    };
    // Face straps and corner plates outward from a picked support.
    // Find the nearest face of its actual rectangle, not its longest axis.
    if matches!(b.k, 235 | 237) && matches!(anchor.k, 208..=214 | 219 | 240 | 242 | 243) {
        let n = if snap == 0 {
            *SIDES.iter().min_by(|a, b| {
                let gap = |v: Vec3| anchor.half().dot(v.abs()) - v.dot(delta);
                gap(**a).total_cmp(&gap(**b))
            })?
        } else {
            edge
        };
        let mut next = Site {
            rot: SIDES.iter().position(|&v| v == n)? as u8,
            ..b
        };
        let e = size(b.k);
        let width = anchor.half().dot(next.right().abs());
        let limit = (width - e.x).max(0.);
        let mut u = next.right().dot(delta).clamp(-limit, limit);
        if matches!(anchor.k, 219 | 240 | 242) && next.right().dot(anchor.right()).abs() > 0.90 {
            u = limit * u.signum();
        }
        let y = (delta.y - e.y * 0.5).clamp(0., (size(anchor.k).y - e.y).max(0.));
        next.p = anchor.p + n * (anchor.half().dot(n.abs()) + e.z) + UP * y + next.right() * u;
        return Some(next);
    }
    if b.walkway() && (anchor.walkway() || anchor.base()) {
        let n = if b.ramp() && snap == 0 && edge.dot(b.side()).abs() < 0.9 {
            b.side() * if c.dir().dot(b.side()) >= 0. { 1. } else { -1. }
        } else {
            edge
        };
        return b.join(n, anchor);
    }
    if anchor.ramp() {
        return None;
    }
    let mut next = b;
    // Courses stack by default. Pinned joins put the same course adjacent
    // at the previous height so free-standing walls can be extended.
    if (1..=4).contains(&snap) && (205..=219).contains(&b.k) && (205..=219).contains(&anchor.k) {
        next.p = anchor.p + edge * (anchor.half() + b.half()).dot(edge.abs());
    } else {
        let mut offset = Vec3::ZERO;
        if anchor.deck() {
            let lim = (anchor.half() - b.half() - Vec3::splat(0.02)).max(Vec3::ZERO);
            offset = ((delta.with_y(0.) * 8.).round() / 8.).clamp(-lim, lim);
            if matches!(b.k, 219 | 238..=240 | 242) {
                let axis = b.side();
                let sign = if edge.dot(axis) < 0. { -1. } else { 1. };
                offset = axis * sign * lim.dot(axis.abs());
            } else if (1..=4).contains(&snap) {
                offset = edge * lim.dot(edge.abs());
            }
        }
        next.p = anchor.p.with_y(anchor.top()) + offset;
    }
    Some(next)
}

fn check_clear(s: Site) -> Result<(), &'static str> {
    let mut max = -f32::INFINITY;
    let mut min = f32::INFINITY;
    for (p, h) in s.samples() {
        let bed = s.ground_y(p);
        max = max.max(bed);
        min = min.min(bed);
        if s.walkway() {
            if bed > p.y + h - 0.042 {
                return Err("The bank cuts through the treads");
            }
            for lift in [0.47, 1.08, walking::EYE] {
                let eye = p + UP * (h + lift);
                if !terrain::safe(eye) || !clearance::swimmable(eye, 0.19) {
                    return Err("Leave headroom above the crossing");
                }
            }
        } else {
            if bed > s.p.y + 0.22 {
                return Err("Level the footing first");
            }
            let hi = (h - 0.12).max(0.34);
            for lift in [0.39, hi * 0.55 + 0.14, hi] {
                let v = p + UP * lift;
                if !terrain::safe(v) || !clearance::swimmable(v, 0.13) {
                    return Err("Leave clearance beneath the roof and beside the wall");
                }
            }
        }
    }
    if !s.walkway() && s.p.y < max + 0.08 && max - min > 0.37 {
        return Err("Level this patch or build a cave landing");
    }
    Ok(())
}

// Use the same post suppression on planning, restoration and terrain edits.
// A new prop standing directly on stonework must actually depend on it.
pub(super) fn contacts(s: Site, list: &[Entry]) -> Entry {
    let mut b = measure(s);
    if !s.walkway() {
        return b;
    }
    let mut n = 0;
    for (p, foot) in s.posts().into_iter().zip(b.feet.iter_mut()) {
        if list.iter().any(|a| {
            let q = a.site;
            p.y >= q.p.y && p.y - *foot < q.top() + 0.01 && q.surface(p, 0.13).is_some()
        }) {
            *foot = 0.;
        } else if *foot > 0. || (p.y - s.ground_y(p)).abs() < 0.13 {
            n += 1;
        }
    }
    b.grounded = n >= 2;
    b
}
pub(super) fn blocked_passage(a: Site, b: Site) -> bool {
    if !a.walkway()
        || b.p.y >= a.top() + 2.0
        || b.p.y <= a.top() + 0.015
        || matches!(b.k, 235 | 237)
    {
        return false;
    }
    let gap = (a.p - b.p).abs() - a.half() - b.half();
    gap.x < -0.01 && gap.z < -0.01
}
pub(super) fn check(s: Site, list: &[Entry]) -> Result<Entry, &'static str> {
    if !s.valid() {
        return Err("Outside building range");
    }
    if list.len() >= LIMIT {
        return Err("Dismantle old stonework first");
    }
    if list.iter().any(|b| s.overlaps(b.site)) {
        return Err("Stonework already occupies this space");
    }
    if list
        .iter()
        .any(|a| blocked_passage(a.site, s) || blocked_passage(s, a.site))
    {
        return Err("Leave headroom above the crossing");
    }
    if list.iter().any(|a| {
        a.site.walkway()
            && a.site.p.y > s.p.y
            && a.site
                .posts()
                .into_iter()
                .zip(a.feet)
                .any(|(post, height)| {
                    height > 0.06 && post.y - height < s.top() && s.surface(post, 0.15).is_some()
                })
    }) {
        return Err("Leave the landing posts clear");
    }
    let radius = s.half().max_element() * 0.90;
    if construction::timber_plot(s.p, radius) || logging::protects(s.p, radius * 0.78) {
        return Err("Move away from timber and trees");
    }
    if s.p.y < -0.15 && !matches!(s.k,205..=219|235..=240|242..=253) {
        return Err("Place this workshop above the tide");
    }
    check_clear(s)?;
    let b = contacts(s, list);
    if !b.grounded {
        let mut trial = list.to_vec();
        trial.push(b);
        if !supported(&trial).last().copied().unwrap_or(false) {
            return Err("Start on solid ground or brace a shorter span");
        }
    }
    Ok(b)
}

pub(in crate::island) fn plan(
    c: Camera,
    k: usize,
    rot: u8,
    snap: u8,
) -> (Site, Option<&'static str>) {
    let dir = c.dir();
    let mut b = Site {
        k,
        p: c.eye + dir * 3.5,
        rot: rot % 4,
        open: false,
    };
    if !(205..=253).contains(&k) {
        return (b, Some("Choose a stone piece"));
    }
    let list = read();
    let hit = terrain::digging::first_surface(c.eye, dir);
    let limit = hit.map(|p| p.distance(c.eye) + 0.08).unwrap_or(REACH);
    let anchor = list
        .iter()
        .map(|a| a.site)
        .filter_map(|s| s.trace(c.eye, dir).filter(|t| *t <= limit).map(|t| (s, t)))
        .min_by(|a, b| a.1.total_cmp(&b.1));
    if let Some((a, t)) = anchor.filter(|_| snap != 5) {
        if let Some(v) = snap_to(c, b, snap, a, c.eye + dir * t) {
            b = v;
        } else {
            return (b, Some("Rotate the steps to face a landing edge"));
        }
    } else if let Some(mut p) = hit {
        p.x = (p.x * 8.).round() / 8.;
        p.z = (p.z * 8.).round() / 8.;
        b.p = p.with_y(terrain::walking_height(p + UP * 0.38));
        if (b.p.y - p.y).abs() > 0.34 {
            return (b, Some("Aim at the floor beneath the arch"));
        }
        if b.walkway() {
            // Start on the high part of the bank. The low corners receive
            // individually measured supports, leaving the waterway open.
            let bottom = b.p.y;
            let y = b
                .samples()
                .map(|(q, rise)| b.ground_y(q) - (rise - 0.20).max(0.))
                .fold(bottom, f32::max);
            if y - bottom > 0.91 {
                return (b, Some("Choose a gentler bank or rotate the steps"));
            }
            b.p.y = y + SOLE;
        }
    } else {
        return (b, Some("Aim down at a floor or an existing landing"));
    }
    if b.p.distance(c.eye) > REACH + 0.5 {
        return (b, Some("Move closer to the join"));
    }
    if b.blocks(c.eye, if c.motion.foot { walking::EYE } else { 0.23 }) {
        return (b, Some("Step clear of this piece"));
    }
    let issue = check(b, &list).err();
    (b, issue)
}

pub(in crate::island) fn place(site: Site) -> Result<(), &'static str> {
    let b = check(site, &read())?;
    let mut list = write();
    if list.len() >= LIMIT || list.iter().any(|a| site.overlaps(a.site)) {
        return Err("Space already occupied");
    }
    list.push(b);
    Ok(())
}
