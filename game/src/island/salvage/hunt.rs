use super::*;
const SNAP: f32 = 0.24;
// Match the first full extension of crab_window in crabs.wgsl.
const CONTACT: f32 = SNAP * 0.15;
const REACH: f32 = 3.10;
const AUTO: f32 = 1.52;
const MANUAL: f32 = 2.56;
const HIDE: f32 = 0.26;
const FOLD: f32 = 0.52;

// The surface is touchable even where the player's centre cannot fit.
// Keep the last few centimetres clear of the sand contact itself.
pub(super) fn visible(eye: Vec3, p: Vec3) -> bool {
    let n = (eye.distance(p) * 3.5).ceil().clamp(3., 54.) as usize;
    (1..n).all(|k| {
        let x = eye.lerp(p, k as f32 / n as f32);
        terrain::sphere_clear(x, 0.045)
            && clearance::swimmable(x, 0.045)
            && construction::swimmable(x)
    })
}
fn hand(c: Camera) -> Vec3 {
    if c.motion.foot {
        c.eye - Y * 1.13
    } else {
        c.eye - Y * 0.17
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Phase {
    Recoil,
    Brace,
    Snap,
    Recover,
    BackOff,
    Fold,
}

#[derive(Clone, Copy)]
pub(super) struct Alert {
    p: Vec3,
    aim: Vec3,
    side: Vec3,
    up: Vec3,
    size: f32,
    species: u8,
    state: Phase,
    age: f32,
}
impl Alert {
    pub(super) fn folding(&self) -> bool {
        self.state == Phase::Fold
    }
    fn new(s: &Site, state: Phase, aim: Vec3) -> Self {
        let Kind::Walker { side, up, species } = s.kind else {
            unreachable!()
        };
        Self {
            p: s.p,
            aim,
            side,
            up,
            size: s.size,
            species,
            state,
            age: 0.,
        }
    }
    fn change(&mut self, state: Phase) {
        self.state = state;
        self.age = 0.;
    }
    fn pivot(self) -> Vec3 {
        self.p + self.up * (self.size * 0.41)
    }
    fn threat(self) -> f32 {
        0.76 + 1.53 * self.size
    }
    fn windup(self) -> f32 {
        match self.species {
            0 | 1 => 0.49,
            2 => 0.57,
            4 | 6 => 0.78,
            _ => 0.62,
        }
    }
    fn recovery(self) -> f32 {
        match self.species {
            0 | 1 => 0.94,
            4 | 6 => 1.47,
            _ => 1.14,
        }
    }
    fn facing_side(self) -> Vec3 {
        self.up
            .cross(self.aim - self.p)
            .try_normalize()
            .unwrap_or(self.side)
    }
    fn bite(self, d: Vec3) -> u32 {
        let alignment = (self.aim - self.pivot())
            .normalize_or_zero()
            .dot(d.normalize_or_zero());
        if d.length() > self.threat() || (alignment < 0.45 && d.length() >= 0.37) {
            return 0;
        }
        let base = match self.species {
            0 | 1 => 5,
            4 | 6 => 10,
            _ => 7,
        };
        if self.size > 0.56 {
            base + 3
        } else {
            base
        }
    }
    // A feint is avoidable. A snap is committed to the direction the player
    // occupied at the end of the warning. Pulling back or sidestepping works.
    fn advance(&mut self, dt: f32, to: Vec3) -> (bool, u32) {
        let was_open = self.state != Phase::Snap || self.age < CONTACT;
        self.age += dt;
        let d = to - self.pivot();
        let near = d.length() < self.threat() + 0.19;
        match self.state {
            Phase::Recoil if self.age >= HIDE => {
                if near {
                    self.aim = to;
                    self.change(Phase::Brace)
                } else {
                    self.change(Phase::BackOff)
                }
            }
            Phase::Brace => {
                let ready = self.windup();
                if self.age < ready * 0.68 {
                    self.aim = to;
                }
                if self.age >= ready {
                    self.state = Phase::Snap;
                    self.age -= ready;
                }
            }
            Phase::Recover if self.age >= self.recovery() => return (false, 0),
            Phase::BackOff if self.age >= 1.2 => return (false, 0),
            Phase::Fold => return (self.age < FOLD, 0),
            _ => {}
        }
        // Crossing this instant, not the preceding warning, consumes the
        // one hit. A low frame rate cannot deliver two or skip the pinch.
        if self.state == Phase::Snap {
            let damage = if was_open && self.age >= CONTACT {
                self.bite(d)
            } else {
                0
            };
            if self.age >= SNAP {
                self.change(Phase::Recover);
            }
            return (true, damage);
        }
        (true, 0)
    }
    // The nearest active residents temporarily borrow the last few local
    // memory slots. 0..1 is still reserved for ordinary learned caution.
    fn visual(self) -> [f32; 4] {
        let facing = self.aim - self.p;
        let yaw = facing
            .dot(self.side)
            .atan2(facing.dot(self.side.cross(self.up)));
        let bin = (yaw * 32. / std::f32::consts::PI).round().clamp(-32., 32.) + 32.;
        let (phase, t) = match self.state {
            Phase::Recoil => (0., self.age / HIDE),
            Phase::Brace => (1., self.age / self.windup()),
            Phase::Snap => (2., self.age / SNAP),
            Phase::Recover => (3., self.age / self.recovery()),
            Phase::BackOff => (4., self.age / 1.2),
            Phase::Fold => (5., self.age / FOLD),
        };
        self.p
            .extend(8. + bin * 8. + phase + t.clamp(0., 0.999))
            .to_array()
    }
}
pub(super) fn snapping(id: u64) -> bool {
    BOOK.with_borrow(|b| {
        b.alerts
            .get(&id)
            .is_some_and(|a| a.state == Phase::Snap && a.age >= CONTACT)
    })
}
impl Site {
    fn name(&self) -> &'static str {
        match self.kind {
            Kind::Walker { species, .. } => [
                "Squat lobster",
                "Swimming crab",
                "Kelp crab",
                "Reef crab",
                "Spiny lobster",
                "Vent crab",
                "Rock lobster",
            ][usize::from(species).min(6)],
            Kind::Shell => "Shell",
            Kind::Reef(name, _) => name,
            Kind::Kelp { .. } => "Kelp",
        }
    }
    fn hull(&self) -> u8 {
        if self.size > 0.58 {
            3
        } else {
            2
        }
    }
    fn pivot(&self) -> Vec3 {
        match self.kind {
            Kind::Walker { up, .. } => self.p + up * (0.41 * self.size),
            Kind::Kelp { guide } => guide[0],
            Kind::Shell => self.p + Y * 0.08,
            Kind::Reef(..) => self.p,
        }
    }
    // Sample a view ray against the curved stipe at its observed depth.
    // A diver can cut a frond high up without needing to reach its root.
    pub(super) fn aim(&self, eye: Vec3, dir: Vec3) -> Vec3 {
        let Kind::Kelp { guide } = self.kind else {
            return self.pivot();
        };
        let mut best = (self.p, f32::INFINITY);
        let foot = self.p.lerp(guide[0], 0.16);
        for (a, b) in [(foot, guide[0]), (guide[0], guide[1])] {
            let edge = b - a;
            let stride = edge - dir * edge.dot(dir);
            let start = a - eye;
            let perpendicular = start - dir * start.dot(dir);
            let t = (-(perpendicular.dot(stride) + 0.048 * start.dot(edge))
                / (stride.length_squared() + 0.048 * edge.length_squared()).max(0.0001))
            .clamp(0., 1.);
            let q = a + edge * t;
            let d = q - eye;
            let score = d.length_squared() * 1.048 - d.dot(dir).max(0.).powi(2);
            if score < best.1 {
                best = (q, score)
            }
        }
        best.0
    }
}
impl Book {
    pub(super) fn target(
        &self,
        c: Camera,
        lock: Option<u64>,
        seeking: bool,
    ) -> Option<(usize, &Site, Vec3)> {
        let dir = c.dir();
        let max = if seeking { 16. } else { REACH };
        let mut best: Option<(usize, &Site, Vec3)> = None;
        let mut score = f32::INFINITY;
        for (k, s) in self.live() {
            if lock.is_some_and(|id| s.id != id) || matches!(s.kind, Kind::Shell) {
                continue;
            }
            let kelp = matches!(s.kind, Kind::Kelp { .. });
            if seeking && kelp {
                continue;
            }
            let flat = (c.eye - s.p).with_y(0.);
            if flat.length_squared() > (max + 2.).powi(2) || !self.intact(s.id) {
                continue;
            }
            let p = s.aim(c.eye, dir);
            let v = p - c.eye;
            let range = v.length();
            let dot = dir.dot(v.normalize_or_zero());
            let alignment = if seeking {
                0.51
            } else if lock.is_some() {
                0.35
            } else if range < 1.45 || (c.motion.foot && range < 2.1) {
                0.43
            } else {
                0.69
            };
            let extra = if kelp { (0.36 * s.size).min(0.48) } else { 0. };
            if range > max + extra || dot < alignment {
                continue;
            }
            let cost = range * 0.43 + (1. - dot) * 8. + if kelp { 0.32 } else { 0. };
            if cost < score && visible(c.eye, p) {
                score = cost;
                best = Some((k, s, p));
            }
        }
        best
    }
    fn loose(&self, c: Camera, auto: bool) -> Option<(usize, u64, Drop)> {
        let base = hand(c);
        let mut best = None;
        let mut d2 = if auto { AUTO * AUTO } else { MANUAL * MANUAL };
        for (&id, d) in &self.ledger {
            let Some(drop) = d else { continue };
            if auto && drop.age < 0.62 {
                continue;
            }
            let dist = base.distance_squared(drop.p);
            if dist < d2 && visible(c.eye, drop.p) {
                d2 = dist;
                best = Some((usize::MAX, id, *drop))
            }
        }
        for (k, s) in self.live() {
            if !matches!(s.kind, Kind::Shell) {
                continue;
            }
            let p = s.pivot();
            let dist = base.distance_squared(p);
            if dist < d2 && self.intact(s.id) && visible(c.eye, p) {
                d2 = dist;
                best = Some((
                    k,
                    s.id,
                    Drop {
                        p,
                        kelp: 0,
                        shell: 1,
                        meat: 0,
                        age: 1.,
                    },
                ))
            }
        }
        best
    }
}
pub(in crate::island) fn lock_candidates(mut emit: impl FnMut(u64,Vec3)) {
    BOOK.with_borrow(|b| {
        for (_,s) in b.live() {
            if s.id & WALKER != 0 && b.intact(s.id) { emit(s.id,s.pivot()); }
        }
    });
}
pub(in crate::island) fn acquire(c: Camera) -> Option<u64> {
    BOOK.with_borrow(|b| b.target(c, None, true).map(|(_, s, _)| s.id))
}
pub(in crate::island) fn near_snap(id: u64, c: Camera) -> bool {
    BOOK.with_borrow(|b| {
        b.alerts.get(&id).is_some_and(|a| {
            a.state == Phase::Snap
                && a.age >= CONTACT
                && a.age < CONTACT + 0.095
                && a.pivot().distance(hand(c)) < a.threat() + 0.85
        })
    })
}
pub(in crate::island) fn tracked(id: u64, c: Camera) -> Option<(Vec3, f32, bool)> {
    BOOK.with_borrow(|b| {
        let (_, s) = b.live().find(|(_, s)| s.id == id)?;
        let p = s.pivot();
        if id & WALKER == 0
            || !b.intact(id)
            || c.eye.distance_squared(p) > 20. * 20.
            || !visible(c.eye, p)
        {
            return None;
        }
        let hp = s
            .hull()
            .saturating_sub(b.wounds.get(&id).copied().unwrap_or(0));
        let warn = b.alerts.get(&id).is_some_and(|a| a.state == Phase::Brace);
        Some((p, f32::from(hp) / f32::from(s.hull()), warn))
    })
}
pub(in crate::island) fn strike(c: Camera, lock: Option<u64>, combo: usize) -> Option<String> {
    BOOK.with_borrow_mut(|b| {
        let (k, s, p) = b.target(c, lock, false)?;
        let s = s.clone();
        let id = s.id;
        match s.kind {
            Kind::Shell | Kind::Reef(..) => None,
            Kind::Kelp { guide } => {
                let h = guide[1].y - s.p.y;
                let bundle = 1 + (h / 3.).clamp(0., 3.) as u32;
                // Keep the parcel within reach of the actual cut and above
                // its holdfast. It remains here if the player swims away.
                let drop = p.lerp(c.eye, 0.18) + Y * 0.12;
                b.harvest(
                    k,
                    id,
                    Some(Drop {
                        p: drop,
                        kelp: bundle,
                        shell: 0,
                        meat: 0,
                        age: 0.,
                    }),
                );
                Some(format!("Kelp cut   /   Collect {bundle} kelp"))
            }
            Kind::Walker { up, .. } => {
                let hits = b.wounds.get(&id).copied().unwrap_or(0) + if combo >= 2 { 2 } else { 1 };
                let spooked: Vec<_> = b
                    .live()
                    .filter(|(_, other)| {
                        other.id != id
                            && other.id & WALKER != 0
                            && other.p.distance_squared(p) < 3.5 * 3.5
                            && b.intact(other.id)
                    })
                    .take(3)
                    .map(|(_, other)| (other.id, Alert::new(other, Phase::BackOff, p)))
                    .collect();
                for (id, reaction) in spooked {
                    b.alerts.entry(id).or_insert(reaction);
                }
                if hits >= s.hull() {
                    let mut fold = b.alerts.get(&id).copied()
                        .unwrap_or_else(|| Alert::new(&s, Phase::Fold, hand(c)));
                    fold.change(Phase::Fold);
                    b.harvest(
                        k,
                        id,
                        Some(Drop {
                            p: s.p + up * 0.31,
                            kelp: 0,
                            shell: 1 + u32::from(s.size > 0.58),
                            meat: 1,
                            age: 0.,
                        }),
                    );
                    b.alerts.insert(id, fold);
                    Some(format!("{}   /   Collect meat and shell", s.name()))
                } else {
                    b.wounds.insert(id, hits);
                    b.alerts.insert(id, Alert::new(&s, Phase::Recoil, hand(c)));
                    Some(format!(
                        "{}   /   {} of {} health",
                        s.name(),
                        s.hull() - hits,
                        s.hull()
                    ))
                }
            }
        }
    })
}
pub(in crate::island) fn take(c: Camera, auto: bool) -> Option<(u32, u32, u32)> {
    BOOK.with_borrow_mut(|b| {
        let (k, id, d) = b.loose(c, auto)?;
        if k == usize::MAX {
            b.ledger.insert(id, None);
        } else {
            b.harvest(k, id, None)
        }
        Some((d.kelp, d.shell, d.meat))
    })
}
pub(in crate::island) fn prompt(c: Camera) -> Option<String> {
    BOOK.with_borrow(|b| {
        if b.alerts
            .values()
            .any(|a| a.state == Phase::Brace && hand(c).distance(a.pivot()) < a.threat() + 0.29)
        {
            return Some("Claws raised   /   Pull back!".into());
        }
        if let Some((_, _, d)) = b.loose(c, false) {
            return Some(if d.kelp > 0 {
                format!("Collect {} kelp", d.kelp)
            } else if d.meat > 0 {
                "Collect meat and shell".into()
            } else {
                "Gather shell".into()
            });
        }
        let Some((_, s, _)) = b.target(c, None, false) else {
            return b.sprout_hint(c);
        };
        Some(match s.kind {
            Kind::Walker { .. } => format!(
                "{}   /   {} of {} health",
                s.name(),
                s.hull().saturating_sub(*b.wounds.get(&s.id).unwrap_or(&0)),
                s.hull()
            ),
            Kind::Kelp { .. } => "Cut kelp with the machete".into(),
            Kind::Shell | Kind::Reef(..) => return None,
        })
    })
}
// Use the visible shell in the lunge, not the abandoned resting spot.
pub(in crate::island) fn separate(c: &mut Camera) {
    if c.motion.foot || c.eye.y > 0.5 {
        return;
    }
    let push = BOOK.with_borrow(|b| {
        let mut push = Vec3::ZERO;
        for (_, s) in b.live() {
            if s.id & WALKER == 0 || s.p.distance_squared(c.eye) > 9. || !b.intact(s.id) {
                continue;
            }
            let p = b.alerts.get(&s.id).map_or_else(|| s.pivot(), |a| a.pivot());
            let delta = hand(*c) - p;
            let r = 0.25 + 0.40 * s.size;
            if delta.length_squared() < r * r && visible(c.eye, p) {
                push += delta.normalize_or(Y) * (r - delta.length());
            }
        }
        push
    });
    if push.length_squared() > 1e-6 {
        let mut next = *c;
        next.eye += push.clamp_length_max(0.15);
        if crate::island::world::can_swim(next, &[])
            && crate::island::construction::swimmable(next.eye)
        {
            c.eye = next.eye;
        }
    }
}
pub(in crate::island) fn tick(dt: f32, c: Camera) -> u32 {
    BOOK.with_borrow_mut(|b| {
        b.renew(dt, c);
        for d in b.ledger.values_mut().flatten() {
            d.age = (d.age + dt).min(2.);
        }
        let to = hand(c);
        let mut damage = 0;
        let Book { alerts, tiles, changed, dirty, .. } = b;
        alerts.retain(|&id, a| {
            if a.folding() {
                let keep = a.advance(dt, to).0;
                if !keep {
                    // The ledger was updated on the blow. Retire the skin
                    // at the end of the fold even if loot was already taken.
                    dirty.extend(tiles.iter().filter_map(|(&k, tile)| {
                        tile.sites.iter().any(|s| s.id == id).then_some(k)
                    }));
                    *changed = true;
                }
                return keep;
            }
            if a.p.distance_squared(c.eye) > 64. {
                return false;
            }
            let (keep, bite) = a.advance(dt, to);
            if bite > 0 && visible(c.eye, a.pivot()) {
                damage = damage.max(bite)
            }
            keep
        });
        // Only the closest idle animal threatens at once. Give small
        // residents room to retreat. They only pinch if actually cornered.
        if !b
            .alerts
            .values()
            .any(|a| matches!(a.state, Phase::Brace | Phase::Snap))
        {
            let closest = b
                .live()
                .filter(|(_, s)| {
                    s.id & WALKER != 0
                        && s.p.distance_squared(c.eye) < 12.
                        && b.intact(s.id)
                        && !b.alerts.contains_key(&s.id)
                })
                .filter_map(|(_, s)| {
                    let dist = s.pivot().distance_squared(to);
                    let reach = if b.wounds.contains_key(&s.id) {
                        0.83 + 1.5 * s.size
                    } else {
                        0.24 + 1.22 * s.size
                    };
                    (dist < reach * reach && visible(c.eye, s.pivot())).then_some((s, dist))
                })
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(s, _)| (s.id, Alert::new(s, Phase::Brace, to)));
            if let Some((id, a)) = closest {
                b.alerts.insert(id, a);
            }
        }
        damage
    })
}
pub(in crate::island) fn telegraphs(out: &mut [[f32; 4]; 20]) {
    BOOK.with_borrow(|b| {
        // A cluster of fleeing neighbours must never hide the attacker’s
        // raised claws by consuming all the shader's temporary pose slots.
        let priority = |a: &&Alert| matches!(a.state, Phase::Brace | Phase::Snap | Phase::Fold);
        let poses = b
            .alerts
            .values()
            .filter(priority)
            .chain(b.alerts.values().filter(|a| !priority(a)));
        for (slot, a) in out.iter_mut().rev().take(6).zip(poses) {
            *slot = a.visual()
        }
    })
}
pub(in crate::island) fn draw(m: &mut Mesh, c: Camera) {
    BOOK.with_borrow(|b| {
        for (&id, d) in &b.ledger {
            if let Some(d) = d {
                if d.p.distance_squared(c.eye) < 24. * 24. {
                    art::parcel(m, c, *d, id);
                }
            }
        }
        for (_, s) in b.live() {
            if !b.elapsed.is_empty() && s.id & FROND != 0 {
                if let Some(&elapsed) = b.elapsed.get(&s.id) {
                    s.draw_shoot(m, c, elapsed);
                }
            }
            if matches!(s.kind, Kind::Shell)
                && s.p.distance_squared(c.eye) < 6. * 6.
                && b.intact(s.id)
            {
                art::gleam(m, c, s.p + Y * (0.11 + s.size * 0.29), s.id, 0.024)
            }
        }
        for a in b.alerts.values() {
            if a.state == Phase::Brace {
                art::warning(
                    m,
                    a.pivot(),
                    a.facing_side(),
                    a.up,
                    a.size,
                    a.age / a.windup(),
                    c.eye,
                );
            }
            if a.state == Phase::Snap || (a.state == Phase::Recover && a.age < 0.31) {
                let time = if a.state == Phase::Snap {
                    a.age
                } else {
                    a.age + SNAP
                };
                art::wake(m, a.p, a.facing_side(), a.up, a.size, time / (SNAP + 0.31));
            }
            if a.state == Phase::Recoil {
                art::chips(m, a.pivot(), a.age / HIDE, false);
            }
        }
    })
}

pub(in crate::island) fn count() -> (usize, usize, usize) {
    BOOK.with_borrow(|b| {
        let mut n = (0, 0, 0);
        for (_, s) in b.live().filter(|(_, s)| b.intact(s.id)) {
            match s.kind {
                Kind::Kelp { .. } => n.1 += 1,
                Kind::Walker { .. } => n.0 += 1,
                Kind::Shell => n.2 += 1,
                Kind::Reef(..) => {}
            }
        }
        n
    })
}
pub(in crate::island) fn focus(mut c: Camera, kelp: bool) -> Option<Camera> {
    BOOK.with_borrow(|b| {
        let mut candidates: Vec<_> = b
            .live()
            .filter(|(_, s)| {
                (if kelp {
                    s.id & FROND != 0
                } else {
                    s.id & WALKER != 0
                }) && b.intact(s.id)
                    && s.p.y < -2.2
            })
            .map(|(_, s)| s)
            .collect();
        candidates.sort_by(|a, b| {
            let score = |s: &Site| s.pivot().distance(c.eye) * 0.05 - s.size;
            score(a).total_cmp(&score(b))
        });
        for s in candidates {
            let p = s.pivot();
            let front = match s.kind {
                Kind::Walker { side, up, .. } => side.cross(up),
                _ => Vec3::Z,
            };
            for i in 0..10 {
                let angle = 2.4 * i as f32;
                let approach = front * angle.cos() + Y.cross(front) * angle.sin();
                let at = p + approach * 1.78 + Y * (0.82 + 0.15 * (i % 3) as f32);
                if at.y >= -0.52
                    || !terrain::safe(at)
                    || !clearance::swimmable(at, 0.33)
                    || !construction::swimmable(at)
                    || !visible(at, p)
                {
                    continue;
                }
                c.look(at, p);
                if b.target(c, None, false)
                    .is_some_and(|(_, chosen, _)| chosen.id == s.id)
                {
                    return Some(c);
                }
            }
        }
        None
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn attack_is_telegraphed_dodgeable_and_only_hits_once() {
        let p = vec3(-13., -23., 17.);
        let s = Site {
            id: WALKER | 1,
            p,
            size: 0.55,
            kind: Kind::Walker {
                up: Y,
                side: Vec3::X,
                species: 2,
            },
            body: 0..12,
            food: 0..0,
        };
        let foot = p + Vec3::Z + Y * 0.2;
        let mut a = Alert::new(&s, Phase::Brace, foot);
        for _ in 0..11 {
            assert_eq!(a.advance(0.05, foot), (true, 0))
        }
        assert_eq!(a.state, Phase::Brace);
        assert!(a.visual()[3] >= 8.);
        let mut missed = a;
        assert_eq!(missed.advance(0.08, p + Vec3::X), (true, 0));
        assert_eq!(missed.state, Phase::Snap);
        assert_eq!(a.advance(0.08, foot), (true, 7));
        assert_eq!(a.advance(0.08, foot), (true, 0));
        assert_eq!(a.advance(0.23, foot), (true, 0));
        assert_eq!(a.state, Phase::Recover);
        assert_eq!(a.advance(1.3, foot), (false, 0));
    }
    #[test]
    fn lunge_contact_is_consistent_across_species_and_frame_rates() {
        let p = vec3(12., -4., 18.);
        let face = p + Vec3::X + Y * 0.22;
        for species in 0..7 {
            let s = Site {
                id: WALKER | 25,
                p,
                size: 0.63,
                kind: Kind::Walker {
                    side: Vec3::X,
                    up: Y,
                    species,
                },
                body: 0..160,
                food: 0..0,
            };
            let initial = Alert::new(&s, Phase::Brace, face);
            let mut defeated = initial;
            defeated.change(Phase::Fold);
            assert_eq!(defeated.advance(FOLD * 0.5, face), (true, 0));
            assert_eq!((defeated.visual()[3] - 8.) % 8., 5.5);
            assert_eq!(defeated.advance(FOLD * 0.5, face), (false, 0));
            assert!(initial.facing_side().cross(Y).dot(Vec3::X) > 0.999);
            let mut enemy = initial;
            assert_eq!(enemy.advance(enemy.windup(), face).1, 0);
            assert_eq!(enemy.state, Phase::Snap);
            assert_eq!(enemy.advance(CONTACT * 0.87, face).1, 0);
            assert_eq!(enemy.advance(0.03, p + Vec3::Z).1, 0);
            assert_eq!(enemy.advance(0.05, face).1, 0);
            for dt in [1. / 144., 1. / 60., 1. / 25., 0.18, 1.2] {
                let mut enemy = initial;
                let mut hits = Vec::new();
                for _ in 0..600 {
                    let (alive, hit) = enemy.advance(dt, face);
                    if hit != 0 {
                        hits.push(hit)
                    }
                    if !alive {
                        break;
                    }
                }
                assert_eq!(
                    hits,
                    vec![match species {
                        0 | 1 => 8,
                        4 | 6 => 13,
                        _ => 10,
                    }]
                );
            }
        }
    }
    #[test]
    fn cuts_follow_the_bent_stipe_at_the_swimmers_depth() {
        let p = vec3(643., -17., 138.);
        let guide = [p + vec3(-0.35, 7., 0.), p + vec3(0.85, 14., 0.)];
        let s = Site {
            id: FROND | 2,
            p,
            size: 1.6,
            kind: Kind::Kelp { guide },
            body: 20..150,
            food: 0..0,
        };
        for t in [0., 0.25, 0.97] {
            let blade = guide[0].lerp(guide[1], t);
            let hit = s.aim(blade + Vec3::Z * 1.75, -Vec3::Z);
            assert!(hit.distance(blade) < 0.003);
        }
    }
}
