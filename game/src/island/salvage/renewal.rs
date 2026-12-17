//! Keep biological time with the workshop, not with camera animation or
//! wall time. Site ages survive streaming, saving, bed rest and world changes.
use super::*;

// Stagger a whole clearing rather than restoring every site at once.
pub(super) fn delay(id: u64) -> f32 {
    let base = if id & FROND != 0 { 120. } else { 240. };
    base + (id % 61) as f32
}

impl Book {
    pub(super) fn start_clock(&mut self, id: u64, age: f32) {
        if id & (WALKER | FROND) != 0 {
            self.elapsed.insert(id, age.clamp(0., delay(id)));
        }
    }

    pub(super) fn ready_to_cut(&self, id: u64) -> bool {
        id & FROND != 0 && self.elapsed.get(&id).is_some_and(|&age| age >= delay(id))
    }

    pub(super) fn renew(&mut self, dt: f32, c: Camera) {
        if self.elapsed.is_empty() || !dt.is_finite() || dt <= 0. {
            return;
        }
        self.next_check -= dt;
        let mut check = false;
        for (&id, age) in &mut self.elapsed {
            let until = delay(id);
            let before = *age;
            *age = (before + dt).min(until);
            if *age >= until && (before < until || self.next_check <= 0.) {
                check = true;
            }
        }
        if !check {
            return;
        }
        // There is no need to scan streamed geometry until something is
        // actually due. The distance check also covers a third person
        // camera that is several metres behind the swimmer.
        self.next_check = 0.35;
        let mut due: BTreeSet<_> = self
            .elapsed
            .iter()
            .filter_map(|(&id, &age)| (age >= delay(id)).then_some(id))
            .collect();
        for tile in self.tiles.values() {
            for s in &tile.sites {
                if due.contains(&s.id) && s.in_view(c) {
                    due.remove(&s.id);
                    // A mature young plant can be cut while still being
                    // watched. The parcel from the previous cut has decayed.
                    if s.id & FROND != 0 {
                        self.ledger.insert(s.id, None);
                    }
                }
            }
        }
        if due.is_empty() {
            return;
        }
        for (&k, tile) in &self.tiles {
            if tile.sites.iter().any(|s| due.contains(&s.id)) {
                self.dirty.insert(k);
                self.changed = true;
            }
        }
        for id in due {
            self.elapsed.remove(&id);
            self.ledger.remove(&id);
        }
    }

    pub(super) fn sprout_hint(&self, c: Camera) -> Option<String> {
        if self.elapsed.is_empty() {
            return None;
        }
        self.live().find_map(|(_, s)| {
            let Kind::Kelp { guide } = s.kind else {
                return None;
            };
            let age = *self.elapsed.get(&s.id)?;
            let duration = delay(s.id);
            let t = age / duration;
            let left = (duration - age).ceil() as u32;
            let tip = super::super::botany::recruits_tip(s.p, guide, t);
            let dir = c.dir();
            let aim = s.aim(c.eye, dir);
            let offset = (if aim.y > tip.y { tip } else { aim }) - c.eye;
            (left > 0
                && offset.length_squared() < 3. * 3.
                && offset.normalize_or_zero().dot(dir) > 0.90
                && hunt::visible(c.eye, c.eye + offset))
            .then(|| format!("Kelp regrowing   /   {}m {:02}s", left / 60, left % 60))
        })
    }
}

impl Site {
    fn in_view(&self, c: Camera) -> bool {
        let front = c.dir();
        let near = |point: Vec3, inner: f32, outer: f32| {
            let dist = point - c.eye;
            dist.length_squared() < inner * inner
                || (dist.length_squared() < outer * outer && front.dot(dist) >= -1.5)
        };
        match self.kind {
            Kind::Walker { .. } => near(self.p, 6., 18.),
            Kind::Kelp { guide } => [self.p, guide[0], guide[1]]
                .iter()
                .any(|&q| near(q, 1.5, 36.)),
            Kind::Shell | Kind::Reef(..) => false,
        }
    }

    pub(super) fn draw_shoot(&self, m: &mut Mesh, c: Camera, elapsed: f32) {
        let Kind::Kelp { guide } = self.kind else {
            return;
        };
        let d2 = (self.p - c.eye).with_y(0.).length_squared();
        if d2 < 48. * 48. {
            super::super::botany::regrowth(
                m,
                self.p,
                guide,
                self.id,
                self.size,
                elapsed / delay(self.id),
                d2 < 13. * 13.,
            );
        }
    }
}

/// Jump the biological clock without iterating combat or causing a surprise
/// bite while the character is still asleep.
pub(in crate::island) fn rest(seconds: f32, c: Camera) {
    BOOK.with_borrow_mut(|b| b.renew(seconds, c))
}
