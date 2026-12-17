//! A route reserves two shopkeepers and a clear line between their doorsteps.
//! Both participants, the interaction picker and the stock ledger sample the
//! same schedule. Drawing extra frames must never transfer goods.
use super::super::{County, COUNTY};
use super::*;
use std::{cell::RefCell, rc::Rc};

const PERIOD: f32 = 96.;
const EXCHANGE: f32 = 6.;
pub(super) const REACH: f32 = 1.12;
pub(super) const HANDOFF: f32 = 4.10;

pub(super) fn length(path: &[Vec3]) -> f32 {
    path.windows(2).map(|p| p[0].distance(p[1])).sum()
}

pub(super) struct Visit {
    ends: [Trader; 2],
    // Paths start at the private counter. The buyer approaches the other
    // front door from the street. The seller stops just inside that threshold.
    paths: [Vec<Vec3>; 2],
    offsets: [f32; 2],
    offset: f32,
}

impl Visit {
    pub(super) fn time(&self, c: Clock) -> f32 {
        (c.t + self.offset).rem_euclid(PERIOD)
    }
    fn buyer(&self, c: Clock) -> usize {
        ((c.t + self.offset) / PERIOD).floor() as usize % 2
    }
    fn arrival(&self, c: Clock) -> f32 {
        self.offsets[self.buyer(c)]
    }
    fn duration(&self, c: Clock) -> f32 {
        2. * self.arrival(c) + EXCHANGE
    }
    pub(super) fn animate(&self, a: &mut Pose, h: &Home, c: Clock, t: f32) {
        let arrival = self.arrival(c);
        let total = self.duration(c);
        if t >= total || !c.fits(t, total) {
            return;
        }
        let i = self.buyer(c);
        let buying = self.ends[i].id == h.id;
        let mut serve = porch(h);
        serve[3] -= h.face * REACH;
        let path = if buying {
            self.paths[i].as_slice()
        } else {
            &serve
        };
        let span = length(path);
        let back = t >= arrival + EXCHANGE;
        let u = if back { total - t } else { t };
        let transit = if buying { arrival - 0.55 } else { 3.3 };
        // A short acceleration ramp followed by a constant street speed.
        let s = ((u - 0.32) / (transit - 0.32)).clamp(0., 1.);
        let ramp = 0.09;
        let edge = s.min(1. - s);
        let progress = if edge < ramp {
            edge * edge / (2. * ramp)
        } else {
            edge - ramp * 0.5
        } / (1. - ramp);
        let d = span * if s <= 0.5 { progress } else { 1. - progress };
        travelling(a, path, d, back);
        let away_face = if buying {
            let b = &self.paths[1 - i];
            (b[0] - b[1]).with_y(0.).normalize_or(-h.face)
        } else {
            h.face
        };
        a.face = pivot(a.face, away_face, (u - transit) / 0.5);
        if back {
            a.face = pivot(h.face, a.face, u / 0.32);
        }
        a.buying = buying;
        a.trade_t = (t - arrival).clamp(0., EXCHANGE);
        a.trade_bread = self.ends[1 - i].role == 6;
        a.trade = smooth(a.trade_t / 0.39) * smooth((EXCHANGE - a.trade_t) / 0.4);
    }

    fn delivery(&self, c: Clock) -> Option<(Trader, Trader)> {
        let t = self.time(c) - 24.;
        let hand = t - self.arrival(c);
        // The parcel actually changes hands during the second gesture.
        if !(HANDOFF..5.60).contains(&hand) || !c.fits(t, self.duration(c)) {
            return None;
        }
        let i = self.buyer(c);
        Some((self.ends[i], self.ends[1 - i]))
    }
}

#[derive(Default)]
pub(super) struct Routes {
    visits: Vec<Visit>,
    makers: Vec<Home>,
}

impl Routes {
    pub(super) fn start(&self, h: &Home) -> f32 {
        if let Some(v) = self
            .visits
            .iter()
            .find(|v| v.ends.iter().any(|t| t.id == h.id))
        {
            PERIOD - v.offset
        } else {
            84. - ((h.id ^ (h.id >> 32)) % 997) as f32 / 997. * 40.
        }
    }
    pub(super) fn handover(&self) -> Option<(Vec3, Vec3, f32)> {
        let v = self
            .visits
            .iter()
            .find(|v| v.ends.iter().any(|t| t.role == 6))
            .or_else(|| self.visits.first())?;
        let seller = usize::from(v.ends[0].role != 6);
        let p = &v.paths[seller];
        let f = (p[1] - p[0]).with_y(0.).normalize_or(Vec3::Z);
        let t = PERIOD * (2 + 1 - seller) as f32 - v.offset + 24. + v.offsets[1 - seller];
        Some((p[3] - f * (REACH * 0.5), f, t))
    }

    pub(super) fn actor(&self, h: &Home, c: Clock) -> Pose {
        let route = self
            .visits
            .iter()
            .find(|v| v.ends.iter().any(|e| e.id == h.id));
        if let Some(v) = route {
            resident(h, c, Some(v))
        } else {
            pose(h, c)
        }
    }

    fn connect(a: &Home, b: &Home, mut lane: Vec<Vec3>) -> Visit {
        let trader = |h: &Home| Trader {
            id: h.id,
            role: h.role,
            housed: h.housed,
            stock: h.stock,
        };
        let mut left = porch(a)[..3].to_vec();
        left.extend_from_slice(&lane);
        let mut right = porch(b)[..3].to_vec();
        lane.reverse();
        right.extend_from_slice(&lane);
        let time = |p: &[Vec3]| 0.88 + length(p) / 1.34;
        Visit {
            ends: [trader(a), trader(b)],
            offsets: [time(&left), time(&right)],
            paths: [left, right],
            offset: (world::mix(a.id ^ b.id) % 9600) as f32 * 0.01,
        }
    }

    fn build(county: &County) -> Self {
        let mut out = Self::default();
        let mut candidates = Vec::new();
        let shops: Vec<_> = county
            .lots
            .iter()
            .filter_map(|l| {
                let h = county.housing(l)?;
                if h.stock && h.housed && matches!(h.role, 2 | 6) {
                    out.makers.push(h.clone());
                }
                (h.street_open && h.stock && h.housed && (h.role <= 12 || h.role == 16))
                    .then_some((l.district, h))
            })
            .collect();
        for (i, (district, a)) in shops.iter().enumerate() {
            for (j, (other, b)) in shops.iter().enumerate().skip(i + 1) {
                let d = a.door.distance(b.door);
                if district != other || a.role == b.role || !(1.65..=16.8).contains(&d) {
                    continue;
                }
                let priority = match (a.role, b.role) {
                    (4 | 10, 6) | (6, 4 | 10) | (2, 5) | (5, 2) | (3, 6) | (6, 3) => 0,
                    (6 | 2, _) | (_, 6 | 2) => 1,
                    _ => 2,
                };
                candidates.push((priority, (100. * d) as u32, i, j));
            }
        }
        candidates.sort_unstable();
        // Door passages are shared between all candidate destinations.
        let mut clear: Vec<Option<bool>> = vec![None; shops.len()];
        let mut busy = vec![false; shops.len()];
        for (_, _, i, j) in candidates {
            if busy[i] || busy[j] {
                continue;
            }
            if [i, j].iter().any(|&index| {
                !*clear[index].get_or_insert_with(|| {
                    porch(&shops[index].1)
                        .windows(2)
                        .all(|w| Self::segment(county, w[0], w[1]))
                })
            }) {
                continue;
            }
            let a = &shops[i].1;
            let b = &shops[j].1;
            if let Some(lane) = Self::lane(county, a, b) {
                busy[i] = true;
                busy[j] = true;
                out.visits.push(Self::connect(a, b, lane));
            }
        }
        out
    }

    fn segment(c: &County, x: Vec3, y: Vec3) -> bool {
        let n = (x.distance(y) / 0.12).ceil().max(1.) as usize;
        (0..=n).all(|i| !c.blocked(x.lerp(y, i as f32 / n as f32) + Y * 1.62, 1.62))
    }

    fn lane(c: &County, a: &Home, b: &Home) -> Option<Vec<Vec3>> {
        let p = a.door;
        let q = b.door;
        let tangent = Y.cross(q - p).normalize_or(Vec3::X);
        let mid = (p + q) * 0.5;
        let segment = |x, y| Self::segment(c, x, y);
        if segment(p, q) {
            return Some(vec![p, q]);
        }
        // Route past the sides of market stalls and planters. Decline the
        // appointment if the town has no continuous pedestrian aisle.
        for bend in [
            p.with_x(q.x),
            p.with_z(q.z),
            mid + tangent * 1.6,
            mid - tangent * 1.6,
            mid + tangent * 3.2,
            mid - tangent * 3.2,
            mid + tangent * 5.,
            mid - tangent * 5.,
        ] {
            let points = [p, bend, q];
            if length(&points) <= 18.7 && segment(p, bend) && segment(bend, q) {
                return Some(points.to_vec());
            }
        }
        None
    }
}

type Cache = ((u64, u64, usize), Rc<Routes>);
thread_local! { static CACHE: RefCell<Option<Cache>> = const {RefCell::new(None)}; }

pub(super) fn routes() -> Rc<Routes> {
    COUNTY.with_borrow(|c| {
        if c.spec.is_none() {
            return Rc::default();
        }
        let revision = (
            c.rev,
            c.changes.values().copied().max().unwrap_or(0),
            c.log.deeds.len(),
        );
        CACHE.with_borrow_mut(|entry| {
            if let Some((key, routes)) = entry.as_ref() {
                if revision == *key {
                    return routes.clone();
                }
            }
            let routes = Rc::new(Routes::build(c));
            *entry = Some((revision, routes.clone()));
            routes
        })
    })
}

pub(in crate::island) fn settle(
    c: Camera,
    day: u32,
    ledger: &mut stock::Ledger,
    talk: &[usize; TRADERS.len()],
) -> bool {
    if world::active().generator < 12 || (c.sky.hour - 6.).min(22. - c.sky.hour) <= 16. / 60. {
        return false;
    }
    let clock = Clock::read(c);
    let mut changed = false;
    let market = routes();
    for h in &market.makers {
        let pose = market.actor(h, clock);
        if pose.work > 0.9 && pose.work_t.rem_euclid(9.) >= 8.42 {
            changed |= ledger.replenish(h.id, day);
        }
    }
    for v in &market.visits {
        if let Some((buyer, seller)) = v.delivery(clock) {
            changed |= ledger.receive(buyer, seller, day, talk[buyer.role]);
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::super::tests::house;
    use super::*;
    use crate::island::{borough::land, terrain};

    fn pair() -> (Home, Home, Visit) {
        let mut a = house(2, 0, false);
        let mut b = house(6, 2, true);
        a.id = 32;
        b.id = 36;
        let shift = Vec3::Z * 17.;
        b.door += shift;
        b.counter += shift;
        b.bed += shift;
        let mut v = Routes::connect(&a, &b, vec![a.door, b.door]);
        v.offset = 0.;
        (a, b, v)
    }

    #[test]
    fn the_two_handovers_share_one_position_and_one_persistent_order() {
        let (a, b, v) = pair();
        let mut ledger = stock::Ledger::default();
        for pass in [0., 96.] {
            let mut clock = Clock {
                hour: 12.,
                t: pass,
                ..Default::default()
            };
            clock.t += 24. + v.arrival(clock) + HANDOFF - 0.12;
            assert!(v.delivery(clock).is_none());
            clock.t += 0.15;
            let buyer = resident(&a, clock, Some(&v));
            let seller = resident(&b, clock, Some(&v));
            assert_eq!(buyer.buying, pass == 0.);
            assert_ne!(buyer.buying, seller.buying);
            assert_eq!(buyer.trade_bread, pass == 0.);
            assert!(buyer.trade == 1. && seller.trade == 1.);
            assert!((buyer.p.distance(seller.p) - REACH).abs() < 0.002);
            assert!(buyer.face.dot(seller.face) < -0.999);
            let (customer, vendor) = v.delivery(clock).unwrap();
            assert!(ledger.receive(customer, vendor, 17, 2));
            let shipments = ledger.shipments();
            let old = ledger.save();
            ledger = stock::Ledger::load(&old);
            ledger.load_shipments(&shipments);
            assert!(!ledger.receive(customer, vendor, 17, 2));
            let receipt = ledger.book(customer, 17, 0);
            assert_eq!(receipt.left(0), 5);
            assert_eq!(receipt.talk, 2);
            assert_eq!(receipt.delivery, Some(vendor.role));
            assert_eq!(ledger.book(customer, 18, 0).left(0), 4);
            assert_eq!(stock::Ledger::load(&old).book(customer, 17, 0).left(0), 4);
        }
    }

    #[test]
    fn a_finished_batch_replaces_one_sale_without_claiming_the_players_order() {
        let (_, _, v) = pair();
        let mut ledger = stock::Ledger::default();
        let baker = v.ends[1];
        let mut b = ledger.book(baker, 7, 0);
        b.order = Some((6, 8));
        b.sold[2] = 2;
        ledger.store(baker.id, b);
        assert!(ledger.replenish(baker.id, 7));
        let mut reload = stock::Ledger::load(&ledger.save());
        reload.load_shipments(&ledger.shipments());
        assert!(!reload.replenish(baker.id, 7));
        let after = reload.book(baker, 7, 0);
        assert_eq!(after.order, Some((6, 8)));
        assert_eq!(after.left(2), 1);
        assert!(!reload.book(baker, 8, 0).restocked);
    }

    #[test]
    fn walking_progress_matches_actual_displacement_in_both_directions() {
        let (a, b, v) = pair();
        for home in [&a, &b] {
            let mut prior = Pose {
                p: home.counter,
                ..Default::default()
            };
            let mut metres = 0.;
            for frame in 0..=192 * 60 {
                let c = Clock {
                    hour: 10.,
                    t: frame as f32 / 60.,
                    ..Default::default()
                };
                let p = resident(home, c, Some(&v));
                let moved = p.p.distance(prior.p);
                assert!(moved < 0.045, "teleport at {}", c.t);
                if p.walk > 0.9 && prior.walk > 0.9 {
                    assert!((p.stride - prior.stride - moved).abs() < 0.003);
                    assert!(p.face.dot((p.p - prior.p).normalize_or(p.face)) > 0.88);
                }
                if moved > 0.008 {
                    assert!(p.walk > 0.01 || prior.walk > 0.01);
                }
                if p.p.z <= 3.10 && home.id == a.id {
                    assert!(p.p.y.abs() < 0.01);
                }
                metres += moved;
                prior = p;
            }
            assert!(metres > 36.);
        }
    }

    #[test]
    fn occupied_street_slots_are_distinct_and_blocked_shops_do_not_trade() {
        for seed in [693417, 405, 408] {
            for kind in 0..3 {
                let district = terrain::District {
                    p: vec3(86., 10., -148.),
                    rx: 33.7,
                    rz: 33.7,
                    turn: (seed % 4) as u8,
                    kind,
                    island: 0,
                };
                let mut c = County {
                    lots: land::layout(seed, &[district]),
                    ..Default::default()
                };
                let routes = Routes::build(&c);
                assert!(
                    !routes.visits.is_empty(),
                    "no market lane for {seed} in {kind}"
                );
                let mut seen = std::collections::BTreeSet::new();
                for v in &routes.visits {
                    assert!(v.offsets.iter().all(|&t| 2. * t + EXCHANGE < 46.));
                    for end in v.ends {
                        assert!(seen.insert(end.id));
                    }
                    for path in &v.paths {
                        for s in path.windows(2) {
                            let n = (s[0].distance(s[1]) / 0.24).ceil().max(1.) as usize;
                            for i in 0..=n {
                                let p = s[0].lerp(s[1], i as f32 / n as f32);
                                assert!(
                                    !c.blocked(p + Y * 1.62, 1.62),
                                    "blocked {seed} {kind} {p:?}"
                                );
                            }
                        }
                    }
                }
                for l in &c.lots {
                    for (j, part) in l.parts.iter().enumerate() {
                        if part.k == 357 {
                            c.log.gone.insert(l.key(j));
                        }
                    }
                }
                assert!(Routes::build(&c).visits.is_empty());
            }
        }
    }
}
