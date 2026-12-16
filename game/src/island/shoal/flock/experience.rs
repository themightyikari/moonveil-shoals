//! The observer runs four times a second. It reads one immutable set of
//! neighbours. Steering, animation and the swept clearance tests still run
//! on every simulation frame. Memories influence intent, never position.
use super::*;
use fauna::Kind::*;
use memory::{Book, Recall};

#[derive(Clone, Copy, Default)]
pub(super) struct Visit {
    point: Vec3,
    // A small browser follows scraps behind a ray, a turtle or an otter.
    // A client slows for a cleaner. Both abort if a threat arrives.
    drive: f32,
    client: bool,
    host: u64,
    clean: bool,
    // A fed visitor should leave the last patch to recover for a while.
    pub(super) harvest: f32,
}

#[derive(Clone, Copy)]
struct Body {
    key: u64,
    family: u64,
    p: Vec3,
    dir: Vec3,
    length: f32,
    hunter: bool,
    target: Option<u64>,
    cleaner: bool,
    client: bool,
    stirring: bool,
    alarm: f32,
    feeding: bool,
}
impl Body {
    fn new(a: &Animal) -> Self {
        let s = a.fish;
        let ray = s.lagoon_ray || (s.visitor.is_none() && s.id == SpeciesId::Manta);
        Self {
            key: a.key,
            family: a.family,
            p: a.p,
            dir: a.dir,
            length: s.length,
            hunter: a.hunter(),
            target: a.drive.goal,
            cleaner: !a.hunter()
                && s.visitor.is_none()
                && s.length < 0.61
                && matches!(
                    s.id,
                    SpeciesId::BlueTang
                        | SpeciesId::YellowTang
                        | SpeciesId::Idol
                        | SpeciesId::Bream
                ),
            client: ray
                || matches!(s.visitor, Some(Green | Hawksbill | Leatherback))
                || (s.visitor.is_none() && s.id == SpeciesId::Grouper),
            stirring: ray || matches!(s.visitor, Some(Otter | Hawksbill | Green)),
            alarm: a.startle.length(),
            // A territorial display also opens the mouth. Only a real
            // feeding trip teaches the resident or attracts its neighbours.
            feeding: a.stroke.jaw > 0.055 && a.home.is_none_or(|h| h.feeding()),
        }
    }
}
fn near(others: &[Body], p: Vec3, r: f32) -> &[Body] {
    let first = others.partition_point(|q| q.p.x < p.x - r);
    let end = others.partition_point(|q| q.p.x <= p.x + r);
    &others[first..end]
}
fn watch(r: &mut Recall, d: f32, range: f32, alarm: bool) {
    if d < range * 0.67 {
        r.diver = (r.diver + 0.25).min(1.);
    } else if d < range * 3.8 && !alarm {
        // A quiet observer becomes familiar after about twenty seconds.
        r.diver = (r.diver - 0.013).max(-1.);
    }
}
fn bounty(r: &mut Recall, p: Vec3, amount: f32) {
    r.patch = if r.reward < 0.09 || p.distance_squared(r.patch) > 6.25 {
        p
    } else {
        r.patch.lerp(p, 0.19)
    };
    r.reward = (r.reward + amount).min(1.);
}
fn danger(r: &mut Recall, key: u64, p: Vec3, amount: f32) {
    if r.foe != key {
        r.threat *= 0.57;
    }
    r.foe = key;
    r.danger = p;
    r.threat = (r.threat + amount).min(1.);
}
fn relationship(r: &mut Recall, other: u64, amount: f32) {
    if r.friend != other {
        if r.bond > 0.23 {
            return;
        }
        r.friend = other;
        r.bond = 0.;
    }
    r.bond = (r.bond + amount).min(1.);
}
impl Animal {
    fn observe(
        &mut self,
        book: &mut Book,
        eye: Vec3,
        others: &[Body],
        tick: bool,
        valid: impl Fn(Vec3, f32) -> bool,
    ) {
        let mut r = book.get(self.key, false);
        self.visit = Visit::default();
        let me = Body::new(self);
        if me.hunter && book.now().saturating_sub(r.attempted) > 4 * 60 * 18 {
            r.recent_prey = 0;
            r.lead = 0.;
        }
        let diver = self.p.distance(eye);
        let mut closest = 5.8;
        let mut danger_score = 0.;
        let mut partner = None;
        let mut host = None;
        let mut important = false;
        let mut warned = false;
        for b in near(others, self.p, 9.) {
            if self.key == b.key {
                continue;
            }
            let d2 = self.p.distance_squared(b.p);
            if d2 > 81. {
                continue;
            }
            let d = d2.sqrt();
            if me.hunter && me.target == Some(b.key) {
                if tick {
                    if r.recent_prey != b.key || book.now().saturating_sub(r.attempted) > 30 {
                        // The next pass anticipates this individual's escape.
                        let lateral = b.dir.dot(self.dir.cross(Vec3::Y));
                        r.lead = (r.lead * 0.47 + lateral * 0.53).clamp(-1., 1.);
                        r.attempted = book.now();
                        r.recent_prey = b.key;
                    }
                    if d < me.length * 1.6 + 0.87 {
                        bounty(&mut r, b.p, 0.27);
                    }
                }
                important = true;
            } else if !me.hunter && b.hunter && me.length < b.length * 0.8 {
                let score = if b.target == Some(me.key) {
                    1.
                } else {
                    (1. - d / (1.61 + b.length * 0.83)).max(0.)
                };
                if score > danger_score {
                    danger_score = score;
                    if tick {
                        danger(&mut r, b.key, b.p, score * 0.43);
                    }
                    important = true;
                }
            }
            if me.hunter || b.hunter {
                continue;
            }
            // Learn the alarm of a particular companion, also across shoals.
            if b.key == r.friend && r.bond > 0.17 && b.alarm > 0.24 && d < 4.1 {
                warned = true;
                if tick {
                    if danger_score <= 0. {
                        // A second-hand alarm should not erase a predator
                        // the fish actually knows how to recognise.
                        r.threat = (r.threat + 0.075 * r.bond).min(1.);
                        if r.foe == 0 {
                            r.danger = b.p;
                        }
                    }
                }
            }
            if d < 2.6
                && b.family == me.family
                && partner
                    .is_none_or(|(best, _)| (d - if b.key == r.friend { 1. } else { 0. }) < best)
            {
                partner = Some((d - if b.key == r.friend { 1. } else { 0. }, b.key));
            }
            if b.family == me.family || me.alarm > 0.1 || b.alarm > 0.11 {
                continue;
            }
            // A cleaner will leave the reef briefly. Loose schools can also
            // investigate food stirred up by a ray's fins or a diving otter.
            let clean = (me.cleaner && b.client && me.length < b.length * 0.68)
                || (me.client && b.cleaner && b.length < me.length * 0.68);
            let glean = me.length < 0.68 && b.stirring && (b.feeding || b.p.y < self.p.y + 0.35);
            let forage = me.length < 0.57 && b.length < 0.75 && b.feeding && d < 2.75;
            if !clean && !glean && !forage {
                continue;
            }
            let score = d - if b.key == r.friend { 0.9 * r.bond } else { 0. };
            if score > closest || (self.home.is_some() && d > 2.6) {
                continue;
            }
            let phase = (book.now() as f32 * 0.25 * 0.49 + unit(me.key ^ b.key, 59) * 6.28).sin();
            if phase < -0.23 && !(glean && b.feeding) {
                continue;
            }
            closest = score;
            host = Some((*b, clean, glean, d));
        }
        let alarm = danger_score > 0.05 || warned;
        if tick {
            watch(&mut r, diver, 1.55_f32.max(1.2 + 0.7 * me.length), alarm);
        }
        if !alarm {
            if let Some((b, clean, glean, d)) = host {
                let client = me.client && clean;
                let side = b.dir.cross(Vec3::Y).normalize_or(Vec3::X);
                let hand = if (self.key ^ b.key) & 1 == 1 { 1. } else { -1. };
                let span = 0.71 * (me.length + b.length) + 0.21;
                let perch = if client {
                    self.p + self.dir * 0.51
                } else if clean {
                    b.p + side * hand * span + Vec3::Y * (0.13 * span) + b.dir * 0.18
                } else {
                    b.p - b.dir * span
                        + side * hand * 0.41
                        + Vec3::Y * if glean { 0.13 } else { 0.21 }
                };
                // Keep a blocked visit from attracting animals through walls.
                if (perch - self.fish.center).length() < self.fish.radius + 4.1
                    && (1..=3)
                        .all(|i| valid(self.p.lerp(perch, i as f32 / 3.), Self::radius(&self.fish)))
                {
                    self.visit = Visit {
                        point: perch,
                        harvest: 0.,
                        host: b.key,
                        clean,
                        client,
                        drive: if client { 0.46 } else { 0.68 + 0.2 * r.bond },
                    };
                    if tick && d < span + 1.4 {
                        relationship(&mut r, b.key, 0.093);
                        if !client && !clean {
                            bounty(&mut r, perch, 0.078);
                        }
                        important = true;
                    }
                }
            } else if let Some((_, key)) = partner {
                if tick {
                    relationship(&mut r, key, 0.021);
                }
            }
            if tick && me.feeding && !me.hunter {
                if let Some(p) = self.site.or_else(|| self.home.map(|h| h.outing)) {
                    bounty(&mut r, p, 0.086);
                    if self.fish.visitor.is_some() && self.p.distance(p) < me.length {
                        r.attempted = book.now();
                    }
                    important = true;
                }
            }
        }
        if let Some(kind @ (Otter | Hawksbill | Green | Sperm)) = self.fish.visitor {
            if r.attempted != 0 {
                // Otters rotate between shellfish beds, turtles crop adjacent
                // coral, and whales move on between squid hunts. A return
                // becomes more likely again as the last meal recedes.
                let rest = match kind {
                    Otter => 76.,
                    Sperm => 216.,
                    _ => 47.,
                };
                let age = book.now().saturating_sub(r.attempted) as f32;
                self.visit.harvest = (1. - age / rest).max(0.) * (r.reward * 3.).min(1.);
            }
        }
        if tick
            && (important
                || diver < 11.
                || r.bond > 0.01
                || r.threat > 0.01
                || r.reward > 0.01
                || r.diver.abs() > 0.01)
        {
            book.set(self.key, false, r, important || diver < 4.);
        }
        self.recall = r;
    }

    pub(super) fn intent(&mut self, t: f32, goal: &mut Vec3, fear: f32) -> f32 {
        let r = self.recall;
        let mut pace = 1.;
        if self.visit.drive > 0.
            && fear < 0.09
            && !self.guarding()
            && !self.home.is_some_and(|h| h.alarm > 0.)
        {
            *goal = goal.lerp(self.visit.point, self.visit.drive);
            if self.visit.client {
                pace = 0.54;
            } else if self.p.distance_squared(self.visit.point) < 0.38 {
                pace = 0.56;
                self.stroke.jaw = self
                    .stroke
                    .jaw
                    .max((t * 10. + self.phase).sin().max(0.) * 0.37);
            }
        } else if !self.hunter() && r.threat > 0.06 {
            let delta = self.p - r.danger;
            let aversion = r.threat * (1. - delta.length() / 6.7).clamp(0., 1.);
            if let Some(h) = self.home {
                *goal = goal.lerp(h.berth, aversion * 0.8);
            } else {
                *goal += delta.normalize_or_zero() * aversion * 3.82;
            }
        } else if r.reward > 0.1
            && fear < 0.06
            && self.home.is_none()
            && (r.patch - self.fish.center).length() < self.fish.radius + 5.
        {
            // Return periodically to productive feeding grounds between visits.
            let interest =
                (t * 0.23 + self.phase).sin().max(0.) * r.reward * (1. - self.visit.harvest);
            *goal = goal.lerp(r.patch, interest * 0.81);
        }
        pace
    }
}

fn label(a: &Animal) -> &'static str {
    let f = a.fish;
    if let Some(k) = f.visitor {
        VISITORS[k as usize]
    } else if f.dolphin {
        "Dolphin"
    } else if f.lantern {
        "Lanternfish"
    } else if f.lagoon_ray {
        "Lagoon ray"
    } else {
        [
            "Sardine",
            "Bream",
            "Clownfish",
            "Blue tang",
            "Yellow tang",
            "Moorish idol",
            "Bonito",
            "Grouper",
            "Shark",
            "Whale",
            "Manta ray",
            "Orca",
            "Megalodon",
        ][f.id.index()]
    }
}

fn field_notes(actors: &[Animal], book: &mut Book, eye: Vec3) {
    for a in actors {
        if a.p.distance_squared(eye) > 25. * 25. {
            continue;
        }
        let r = a.recall;
        let mut familiar = false;
        let (rank, action, partner) = if a.visit.drive > 0.
            && !a.visit.client
            && !a.guarding()
            && a.startle.length() < 0.09
            && !a.home.is_some_and(|h| h.alarm > 0.)
        {
            let Some(host) = actors.iter().find(|c| c.key == a.visit.host) else {
                continue;
            };
            familiar = r.friend == host.key && r.bond > 0.21;
            let action = if a.visit.clean {
                if a.p.distance_squared(a.visit.point) < 0.38 {
                    "Cleaning visit with "
                } else {
                    "Approaching for a cleaning visit with "
                }
            } else {
                "Following a feeding "
            };
            (10., action, label(host))
        } else if a.hunter() && a.drive.goal.is_some() {
            let Some(prey) = actors.iter().find(|x| Some(x.key) == a.drive.goal) else {
                continue;
            };
            familiar = r.recent_prey == prey.key && r.attempted > 0;
            (7., "Pursuing ", label(prey))
        } else if r.threat > 0.11 && !a.hunter() {
            (3., "Watching for danger", "")
        } else if a.visit.harvest > 0.03 {
            (5., "Leaving a feeding patch to recover", "")
        } else if r.reward > 0.09 {
            (2., "Knows a feeding patch", "")
        } else if r.diver.abs() > 0.055 {
            (1., "Swimming near you", "")
        } else {
            continue;
        };
        let history = if familiar && a.hunter() {
            "Has tracked this individual before"
        } else if familiar {
            "Recognizes this partner"
        } else if r.diver > 0.1 {
            "Wary after a close approach"
        } else if r.diver < -0.11 {
            "Becoming comfortable with you"
        } else if r.threat > 0.1 {
            "Remembers danger nearby"
        } else if r.reward > 0.08 {
            "Remembers where it found food"
        } else if r.bond > 0.12 {
            "Has a familiar companion"
        } else {
            "Watching this encounter"
        };
        book.notes.push(memory::Note {
            key: a.key,
            p: a.p,
            subject: label(a),
            action,
            partner,
            history,
            rank,
        });
    }
}

// The addresses published to the procedural mesh are its original sites.
// Keep uncluttered nearby patches stable regardless of stream iteration order.
pub(super) fn observe(
    actors: &mut [Animal],
    grounds: &grounds::Grounds,
    cam: Camera,
    book: &mut Book,
    tick: bool,
) {
    let mut bodies = actors
        .iter()
        .filter(|a| a.p.distance_squared(cam.eye) < 39. * 39.)
        .map(Body::new)
        .collect::<Vec<_>>();
    // A moray keeps the same address even after its tile is evicted.
    bodies.extend(
        grounds
            .wakes()
            .iter()
            .filter(|w| w.p.distance_squared(cam.eye) < 39. * 39.)
            .map(|w| Body {
                key: w.key,
                family: w.key,
                p: w.p,
                dir: Vec3::ZERO,
                length: w.length,
                hunter: true,
                target: None,
                cleaner: false,
                client: false,
                stirring: false,
                alarm: 0.,
                feeding: false,
            }),
    );
    bodies.sort_unstable_by(|a, b| a.p.x.total_cmp(&b.p.x).then(a.key.cmp(&b.key)));
    for a in actors.iter_mut() {
        if a.p.distance_squared(cam.eye) < 30. * 30. {
            a.observe(book, cam.eye, &bodies, tick, free);
        } else {
            a.visit = Visit::default();
            a.recall = Recall::default();
        }
    }
    field_notes(actors, book, cam.eye);
    if std::env::var_os("MOONVEIL_MEMORY_LOG").is_some() && (!tick || book.now() % 8 == 1) {
        let mut cleaners = 0;
        let mut followers = 0;
        let mut alerts = 0;
        let mut lines = 0;
        for a in actors
            .iter()
            .filter(|a| a.p.distance_squared(cam.eye) < 28. * 28.)
        {
            if a.recall.threat > 0.1 {
                alerts += 1;
            }
            if a.visit.drive <= 0. || a.visit.client {
                continue;
            }
            if a.visit.clean {
                cleaners += 1;
            } else {
                followers += 1;
            }
            if lines >= 4 {
                continue;
            }
            let Some(b) = actors.iter().find(|b| b.key == a.visit.host) else {
                continue;
            };
            let focus = a.p.lerp(b.p, 0.49);
            let side = (a.p - b.p).cross(Vec3::Y).normalize_or(Vec3::X);
            let range = (a.p.distance(b.p) + b.fish.length * 0.88).clamp(2.75, 7.8);
            for k in [1., -1.] {
                let eye = focus + (side * k + Vec3::Y * 0.23) * range;
                if eye.y > -0.6
                    || !free(eye, 0.45)
                    || !(1..7).all(|n| free(eye.lerp(focus, n as f32 / 7.), 0.09))
                {
                    continue;
                }
                let kind = if a.visit.clean {
                    "cleaning"
                } else {
                    "gleaning"
                };
                eprintln!(
                    "Pair camera {:?} {:?} 52 {} {kind} {:?} {:?} {:?} bond {:.3}",
                    eye, focus, cam.t, a.fish.id, b.fish.id, b.fish.visitor, a.recall.bond
                );
                lines += 1;
                break;
            }
        }
        eprintln!(
            "Social t {:.2} cleaners {cleaners} gleaners {followers} alerted {alerts}",
            cam.t
        );
    }
    let mut beds = grounds
        .bottom()
        .filter(|(p, _, _)| p.distance_squared(cam.eye) < 22. * 22.)
        .collect::<Vec<_>>();
    beds.sort_by(|a, b| {
        a.0.distance_squared(cam.eye)
            .total_cmp(&b.0.distance_squared(cam.eye))
            .then_with(|| a.0.x.total_cmp(&b.0.x))
    });
    let mut spots = [[0.; 4]; 20];
    for (slot, (p, size, subject)) in spots.iter_mut().zip(beds) {
        let key = world::mix(
            (p.x.to_bits() as u64) << 32
                ^ p.z.to_bits() as u64
                ^ (p.y.to_bits() as u64).rotate_left(18),
        );
        let mut r = book.get(key, true);
        let distance = cam.eye.distance(p);
        let predator = near(&bodies, p, 6.).iter().find(|b| {
            (b.hunter || b.stirring || b.length > 1.14)
                && p.distance_squared(b.p) < (1.21 + 0.94 * b.length + size).powi(2)
        });
        if tick {
            if let Some(b) = predator {
                danger(&mut r, b.key, b.p, 0.16);
            }
            watch(
                &mut r,
                distance,
                (size * 1.87).clamp(0.73, 1.7),
                predator.is_some(),
            );
            book.set(key, true, r, distance < 3.1 || predator.is_some());
        }
        if distance < 6.5 && (r.diver.abs() > 0.045 || r.threat > 0.06 || predator.is_some()) {
            let history = if r.diver > 0.09 {
                "Wary after a close approach"
            } else if r.threat > 0.06 {
                "Remembers a disturbance at this site"
            } else if r.diver < -0.10 {
                "Becoming comfortable with you"
            } else {
                "Watching for movement"
            };
            let action = if predator.is_some() {
                "A large animal is close to this shelter"
            } else if r.diver + 1.18 * r.threat > 0.12 {
                "On alert near its shelter"
            } else {
                "Settling at its home site"
            };
            book.notes.push(memory::Note {
                key,
                p,
                subject,
                action,
                history,
                partner: "",
                rank: if distance < 3.3 { 9. } else { 2. },
            });
        }
        *slot = p
            .extend((r.diver + 1.18 * r.threat).clamp(-1., 1.))
            .to_array();
    }
    book.show(spots);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn animal(k: u64, id: SpeciesId, p: Vec3, length: f32) -> Animal {
        let s = Swimmer {
            visitor: None,
            id,
            dolphin: false,
            lantern: false,
            lagoon_ray: false,
            pigment: k as u32,
            center: p,
            radius: 3.,
            length,
            speed: 0.36,
            angle: 0.,
        };
        let mut a = Animal::birth(&s, k, k, 4., |_, _| true).unwrap();
        a.p = p;
        a.dir = Vec3::X;
        a
    }
    #[test]
    fn remembered_predator_triggers_a_split_farther_out() {
        let mut b = Book::default();
        let mut fish = animal(1, SpeciesId::Sardine, vec3(0., -8., 0.), 0.33);
        let mut shark = animal(2, SpeciesId::Shark, vec3(-2., -8., 0.), 2.);
        let initial = fish;
        shark.drive.goal = Some(fish.key);
        fish.observe(&mut b, Vec3::Y, &[Body::new(&shark)], true, |_, _| true);
        fish.observe(&mut b, Vec3::Y, &[Body::new(&shark)], true, |_, _| true);
        let mut returned = initial;
        let mut naive = initial;
        returned.observe(&mut b, Vec3::Y, &[], false, |_, _| true);
        assert_eq!(returned.recall.foe, shark.key);
        shark.drive.goal = None;
        shark.p.x = -8.2;
        let wake = [Wake::from(&shark)];
        assert_eq!(naive.evade(&wake, 0.04).0, Vec3::ZERO);
        assert!(returned.evade(&wake, 0.04).0.length() > 0.05);
    }
    #[test]
    fn cleaner_and_turtle_coordinate_and_stop_at_a_blocked_approach() {
        let mut b = Book::default();
        let mut cleaner = animal(4, SpeciesId::BlueTang, vec3(0., -6., 0.), 0.33);
        let mut turtle = animal(4, SpeciesId::Grouper, vec3(1.4, -6., 0.), 1.3);
        turtle.key = 9;
        turtle.family = 9;
        turtle.fish.visitor = Some(Green);
        let mut met = false;
        for t in 0..64 {
            memory::update(0, 0.25, true, |book, _| {
                cleaner.observe(book, Vec3::Y, &[Body::new(&turtle)], true, |_, _| true);
                turtle.observe(book, Vec3::Y, &[Body::new(&cleaner)], true, |_, _| true);
            });
            if cleaner.visit.drive > 0. {
                assert!(turtle.visit.client);
                assert_eq!(cleaner.recall.friend, turtle.key);
                met = t > 0;
                if met {
                    break;
                }
            }
        }
        assert!(met);
        cleaner.observe(&mut b, Vec3::Y, &[Body::new(&turtle)], true, |_, _| false);
        assert_eq!(cleaner.visit.drive, 0.);
    }
    #[test]
    fn otter_reveals_a_feeding_patch_and_a_quiet_diver_is_recognized() {
        let mut b = Book::default();
        let mut fish = animal(8, SpeciesId::Sardine, vec3(0., -6., 0.), 0.24);
        let mut otter = animal(6, SpeciesId::Grouper, vec3(1.4, -6., 0.), 0.9);
        otter.fish.visitor = Some(Otter);
        otter.stroke.jaw = 0.22;
        for _ in 0..36 {
            fish.observe(
                &mut b,
                fish.p + Vec3::Y * 3.,
                &[Body::new(&otter)],
                true,
                |_, _| true,
            );
        }
        assert!(fish.recall.diver < -0.4 && fish.recall.reward > 0.7);
        assert!(fish.recall.patch.distance(otter.p) < 2.);
        let mut point = Vec3::ZERO;
        fish.observe(&mut b, Vec3::Y, &[], false, |_, _| true);
        fish.intent((1.57 - fish.phase) / 0.23, &mut point, 0.);
        assert!(point.y < -3.);
    }
}
