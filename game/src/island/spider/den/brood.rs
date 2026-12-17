use super::*;
pub(in crate::island::spider) struct Nest {
    pub(in crate::island::spider) p: Vec3,
    pub(in crate::island::spider) anchors: [Vec3; 8],
    pub(in crate::island::spider) hub: Vec3,
    pub(in crate::island::spider) ids: [u64; 3],
}
pub(super) fn occupied(p: Vec3) -> bool {
    let mut near = false;
    crate::island::garrison::sites::markers(|q, _| near |= p.distance_squared(q) < 11. * 11.);
    near
}
impl Web {
    pub(super) fn brood(&mut self, _isle: atoll::Island, slot: usize, h: Hunter) {
        let p = h.home;
        let id = h.id;
        let mut ids = [id, 0, 0];
        let count = if slot == 4 || unit(id ^ 225) > 0.74 {
            3
        } else if slot == 0 || unit(id ^ 892) > 0.43 {
            2
        } else {
            1
        };
        self.admit(h);
        let mut n = 1;
        for i in 0..12 {
            if n >= count {
                break;
            }
            let a = TAU * unit(id ^ 214) + i as f32 * 2.4;
            let q = p + heading(a) * (3.2 + 1.94 * unit(id ^ (67 + i)));
            let Some((q, up)) = footing(q, true, true) else {
                continue;
            };
            if (q.y - p.y).abs() > 1.25
                || !foragers::visible(h.center(), q + Y * 0.49)
                || self
                    .hunters
                    .iter()
                    .any(|b| ids.contains(&b.id) && b.home.distance_squared(q) < 6.5)
            {
                continue;
            }
            let child = ID | (world::mix(id ^ (0x59571a01 + n as u64)) & !MASK);
            let mut escort = Hunter::new(child, q, up, true);
            escort.scale *= 0.86;
            escort.plan.side = if n == 1 { -1. } else { 1. };
            self.admit(escort);
            ids[n] = child;
            n += 1;
        }
        let roof = terrain::soffit(p).unwrap_or(p.y + 2.);
        let hub = p.with_y(
            (roof - 1.12)
                .min(p.y + 3.06)
                .max(p.y + 1.96)
                .min(roof - 0.07),
        );
        let anchors = std::array::from_fn(|i| {
            let d = heading(unit(id) * TAU + i as f32 * TAU / 8.);
            for r in [2.21, 1.47, 0.89, 0.42] {
                let q = p + d * r;
                if let Some(top) = terrain::soffit(q) {
                    if top > hub.y + 0.08 && terrain::floor(q.x, q.z) + 1.96 < hub.y {
                        let point = q.with_y(top - 0.046);
                        if foragers::visible(hub, point) {
                            return point + Y * 0.071;
                        }
                    }
                }
            }
            p.with_y(roof + 0.01)
        });
        self.nests.push(Nest {
            p,
            anchors,
            hub,
            ids,
        })
    }
    // A warning reaches only members of the same clutch. They investigate
    // the last sighting and still need their own sightline before attacking.
    pub(in crate::island::spider) fn alert_nests(&mut self, eye: Vec3) {
        for nest in &self.nests {
            if nest.p.distance_squared(eye) > 18. * 18. {
                continue;
            }
            let Some(h) = self
                .hunters
                .iter()
                .find(|h| h.cave && h.hp > 0 && h.seen && nest.ids.contains(&h.id))
            else {
                continue;
            };
            let last = h.last;
            for ally in &mut self.hunters {
                if ally.cave
                    && ally.hp > 0
                    && !ally.seen
                    && ally.mode == Mode::Roam
                    && nest.ids.contains(&ally.id)
                {
                    ally.last = last;
                    ally.awareness = 2.2;
                    ally.sight = 0.;
                    ally.enter(Mode::Listen, 0.23 + unit(ally.id ^ 0x985) * 0.69);
                }
            }
        }
    }
    fn cave_approach(&self, c: Camera, groups: bool) -> Option<Camera> {
        let mut best = None;
        let mut score = 0.;
        for nest in &self.nests {
            let locals: Vec<_> = self
                .hunters
                .iter()
                .filter(|h| h.cave && h.hp > 0 && nest.ids.contains(&h.id))
                .collect();
            if locals.is_empty() || (groups && locals.len() < 2) {
                continue;
            }
            for i in 0..26 {
                let q = nest.p
                    + heading(unit(nest.ids[0]) * TAU + i as f32 * 2.4)
                        * (if i < 17 { 5.3 } else { 3.85 });
                let Some((feet, _)) = footing(q, true, false) else {
                    continue;
                };
                let target = locals[0].center();
                let view =
                    crate::island::garrison::sites::visit(c, feet, target.lerp(nest.hub, 0.28));
                if !walking::valid(view)
                    || (terrain::footing(feet + Y * 0.32) - feet.y).abs() > 0.15
                    || self
                        .hunters
                        .iter()
                        .any(|h| feet.distance_squared(h.p) < 3.22 * 3.22)
                    || !foragers::visible(view.eye, target)
                    || !foragers::visible(view.eye, nest.hub)
                {
                    continue;
                }
                let seen = locals
                    .iter()
                    .filter(|h| {
                        (h.center() - view.eye).normalize_or_zero().dot(view.dir()) > 0.69
                            && foragers::visible(view.eye, h.center())
                    })
                    .count();
                let q =
                    seen as f32 * 6. + (nest.hub.y - nest.p.y) + (if i < 17 { 0.5 } else { 0. });
                if q > score {
                    best = Some(view);
                    score = q
                }
            }
            if score > 14. {
                break;
            }
        }
        best
    }
}
pub(in crate::island::spider) fn cave_visit(c: Camera) -> Option<Camera> {
    WEB.with_borrow_mut(|s| {
        let mut choices = atoll::islands(world::active().seed)
            .into_iter()
            .collect::<Vec<_>>();
        choices.sort_by(|a, b| {
            a.o.distance_squared(c.eye)
                .total_cmp(&b.o.distance_squared(c.eye))
        });
        for groups in [true, false] {
            for isle in &choices {
                s.stream(isle.o);
                if let Some(v) = s.cave_approach(c, groups) {
                    s.stream(v.eye);
                    s.sample = None;
                    return Some(v);
                }
            }
        }
        s.stream(c.eye);
        None
    })
}
