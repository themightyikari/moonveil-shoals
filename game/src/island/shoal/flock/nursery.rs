//! Small site-faithful fish recruit to accepted, streamed coral colonies.
//! Every address is on the same world-space reef the player sees. A pair
//! defends one head, visits others to feed, and ducks back under pressure.
use super::*;
use crate::island::habitat;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Task {
    Watch,
    Flit,
    Feed,
    Retreat,
    Display,
    Follow,
}

#[derive(Clone, Copy)]
pub(super) struct Home {
    crown: Vec3,
    pub(super) berth: Vec3,
    pub(super) outing: Vec3,
    post: Vec3,
    guest: Option<Vec3>,
    pub(super) alarm: f32,
    rank: usize,
    task: Task,
}

impl Home {
    pub(super) fn feeding(self) -> bool {
        self.task == Task::Feed
    }
}

#[derive(Clone, Copy)]
struct Coral {
    crown: Vec3,
    up: Vec3,
    size: f32,
    kind: usize,
    key: u64,
}

impl Coral {
    fn from(seed: u64, (root, n, size, kind): clearance::Feature) -> Option<Self> {
        if !matches!(kind, 0 | 4 | 5 | 8 | 32..=37) || root.y >= -2. || size < 0.38 {
            return None;
        }
        let up = n.normalize_or(Vec3::Y);
        let crown = if kind >= 32 {
            root + up * (0.5 * size)
        } else {
            root
        };
        let key = world::key(
            seed,
            world::WILDLIFE,
            root.x.to_bits() as i32,
            root.z.to_bits() as i32,
            0x915a00000000 ^ root.y.to_bits() as u64 ^ ((kind as u64) << 32),
        );
        Some(Self {
            crown,
            up,
            size,
            kind,
            key,
        })
    }

    fn residents(self) -> SpeciesId {
        use SpeciesId::*;
        let u = unit(self.key, 7);
        let depth = -self.crown.y;
        // Anemone and bubble heads in warm water host protective pairs.
        // Lanterns live farther down the same wall than the browsers.
        if depth > 43. || depth > 22. && u < 0.44 {
            return if u < 0.72 { Sardine } else { Bream };
        }
        match habitat::column(self.crown.x, self.crown.z).dominant() {
            3 | 5 if depth > 16. => {
                if u < 0.6 {
                    Sardine
                } else {
                    Bream
                }
            }
            2 => {
                if u < 0.6 {
                    Bream
                } else {
                    YellowTang
                }
            }
            _ if matches!(self.kind, 0 | 35 | 37) && u < 0.78 => Clown,
            1 | 4 if u < 0.37 => Clown,
            _ if u < 0.3 => Idol,
            _ if u < 0.67 => BlueTang,
            _ => YellowTang,
        }
    }

    // Stay outside the animated crown, approaching from its exposed side.
    fn perch(self, side: Vec3, r: f32) -> Option<Vec3> {
        let edge = if self.kind >= 32 { 0.94 } else { 1.08 };
        let point = self.crown + side * (self.size * edge + r + 0.12);
        [point, point + side * 0.34]
            .into_iter()
            .find(|&p| free(p, r + 0.065))
    }

    fn spaces(self, all: &[Self], r: f32) -> Option<(Vec3, Vec3, Vec3)> {
        let tangent = self
            .up
            .cross(if self.up.x.abs() < 0.9 {
                Vec3::X
            } else {
                Vec3::Z
            })
            .normalize();
        let cross = tangent.cross(self.up);
        let start = 6.283 * unit(self.key, 27);
        for k in 0..6 {
            let a = start + k as f32 * 2.4;
            let side = tangent * a.cos() + cross * a.sin();
            let axis = (side + self.up * 0.39 + Vec3::Y * 0.21).normalize_or(Vec3::Y);
            let Some(hide) = self.perch(axis, r) else {
                continue;
            };
            let post = hide
                + (axis + self.up + 0.5 * Vec3::Y).normalize_or(axis)
                    * (0.63 + 0.39 * unit(self.key, 15));
            if !clear_path(hide, post, r) {
                continue;
            }

            // A second living colony gives a real grazing destination. If
            // the head stands alone, make a short foray past its other lip.
            let mut best = 4.6 * 4.6;
            let mut next = None;
            for other in all {
                let d2 = post.distance_squared(other.crown);
                if d2 > best || d2 < 1. || other.key == self.key {
                    continue;
                }
                let dir = (post - other.crown).normalize_or(other.up);
                let Some(p) = other.perch(dir, r) else {
                    continue;
                };
                if p.distance_squared(hide) > 1.44 && clear_path(post, p, r) {
                    next = Some(p);
                    best = d2;
                }
            }
            let exit = next
                .or_else(|| {
                    let across = self.up.cross(axis);
                    [1., -1.].into_iter().find_map(|sign| {
                        let p = post + across * sign * (0.61 + unit(self.key, 11)) + self.up * 0.16;
                        clear_path(post, p, r).then_some(p)
                    })
                })
                .unwrap_or(post);
            return Some((hide, post, exit));
        }
        None
    }
}

fn clear_path(start: Vec3, end: Vec3, radius: f32) -> bool {
    let n = (end.distance(start) * 2.85).ceil().max(1.) as i32;
    (1..=n).all(|j| free(start.lerp(end, j as f32 / n as f32), radius + 0.06))
}

pub(super) fn populate(
    out: &mut Vec<(Swimmer, Home)>,
    seed: u64,
    eye: Vec3,
    features: &[clearance::Feature],
) {
    out.clear();
    if world::active().generator < 5 {
        return;
    }
    let all: Vec<_> = features
        .iter()
        .copied()
        .filter(|f| f.0.distance_squared(eye) < 91. * 91.)
        .filter_map(|f| Coral::from(seed, f))
        .collect();
    // Independent recruitment lottery plus local competition. Grouping
    // occurs along a bank, with a short exclusion distance around each home.
    let mut candidates: Vec<_> = all
        .iter()
        .copied()
        .filter(|c| {
            let p = c.crown;
            let habitat = crate::util::vnoise2(
                (p.x + p.z * 0.37) / 24.,
                (p.z + 0.63 * p.y) / 18.,
                world::mix(seed ^ 0x618bd684) as u32,
            );
            let vacancy = if matches!(c.kind, 0 | 35 | 37) {
                0.31
            } else {
                0.13
            };
            unit(c.key, 4) < vacancy + 0.49 * habitat.powi(2)
        })
        .collect();
    candidates.sort_unstable_by_key(|c| c.key);
    let mut occupied = Vec::<Vec3>::new();
    for c in candidates {
        let radius = 6.1 + unit(c.key, 9) * 6.6;
        if occupied
            .iter()
            .any(|q| q.distance_squared(c.crown) < radius * radius)
        {
            continue;
        }
        occupied.push(c.crown);
        if c.crown.distance_squared(eye) > 75. * 75. {
            continue;
        }

        let id = c.residents();
        let mut rng = Rng::new(c.key ^ 0xfa734e3);
        let count = match id {
            SpeciesId::Sardine => 3 + rng.below(3),
            SpeciesId::Clown => 2,
            _ => 1 + rng.below(3),
        };
        let length = rng.range(0.21, 0.38);
        let body = length * 0.59 + 0.045;
        let Some((hide, post, outing)) = c.spaces(&all, body) else {
            continue;
        };
        let speed = rng.range(0.30, 0.49);
        let flank = (post - hide).cross(Vec3::Y).normalize_or(Vec3::X);
        for rank in 0..count {
            let offset = match rank {
                0 => Vec3::ZERO,
                1 => flank * 0.44,
                2 => -flank * 0.53,
                3 => 0.53 * Vec3::Y,
                _ => 0.6 * Vec3::Y + flank * 0.53,
            };
            let berth = hide + offset;
            if rank > 0 && !free(berth, body + 0.05) {
                continue;
            }
            let fish = Swimmer {
                visitor: None,
                id,
                dolphin: false,
                lagoon_ray: false,
                lantern: id == SpeciesId::Sardine,
                pigment: world::mix(c.key ^ (rank + 199) as u64) as u32,
                center: hide,
                angle: rng.sym() * 3.14,
                radius: 1.46,
                speed,
                length: if rank == 0 {
                    length
                } else {
                    length * rng.range(0.68, 0.89)
                },
            };
            out.push((
                fish,
                Home {
                    crown: c.crown,
                    berth,
                    outing,
                    post,
                    rank,
                    alarm: 0.,
                    guest: None,
                    task: Task::Watch,
                },
            ));
        }
    }
}

impl Animal {
    pub(super) fn settle(&mut self, home: Option<Home>) {
        let Some(mut new) = home else {
            return;
        };
        if let Some(old) = self.home {
            new.alarm = old.alarm;
            new.guest = old.guest;
            new.task = old.task;
        } else {
            self.p = new.berth;
            self.old = new.berth;
            self.clear_step = 0.;
            // Begin in the plane of the reef, even if the first lookout
            // sits almost directly above the refuge.
            let to_post = (new.post - new.berth).normalize_or(self.dir);
            let tangent = to_post.with_y(0.).normalize_or(horizontal(self.phase));
            let pitch = to_post.y.clamp(-0.24, 0.27);
            self.dir = tangent * (1. - pitch * pitch).sqrt() + Vec3::Y * pitch;
            self.facing = self.dir;
        }
        self.home = Some(new);
    }

    pub(super) fn guarding(&self) -> bool {
        self.home.is_some_and(|h| h.task == Task::Display)
    }

    pub(super) fn inspect(&mut self, others: &[Self]) {
        let Some(home) = &mut self.home else {
            return;
        };
        home.guest = None;
        if home.rank != 0
            || !matches!(
                self.fish.id,
                SpeciesId::Clown | SpeciesId::BlueTang | SpeciesId::YellowTang
            )
        {
            return;
        }
        let mut best = 1.92 * 1.92;
        for other in others {
            let d2 = other.p.distance_squared(home.berth);
            if d2 >= best
                || self.family == other.family
                || other.fish.length > 0.78
                || other.hunter()
            {
                continue;
            }
            best = d2;
            home.guest = Some(other.p + other.dir * other.speed * 0.24);
        }
    }

    pub(super) fn tend(
        &mut self,
        kin: &[Self],
        t: f32,
        dt: f32,
        fear: f32,
        goal: &mut Vec3,
    ) -> f32 {
        let Some(h) = &mut self.home else {
            return 1.;
        };
        let period = 10.2 + unit(self.family, 771) * 8.8;
        let family_time = t / period + unit(self.family, 207);
        // The large fish takes the first feeding trip. Smaller fish linger
        // by the coral or follow a successful forager after a short delay.
        let clock = (family_time + h.rank as f32 * 0.47).rem_euclid(1.);
        let dart = 0.05 * (t * 1.54 + self.phase).sin();
        let leader = kin.iter().find(|a| a.home.is_some_and(|v| v.rank == 0));
        let follow = h.rank > 0
            && self.fish.id != SpeciesId::Clown
            && leader.is_some_and(|a| {
                a.home
                    .is_some_and(|v| v.task == Task::Feed || v.task == Task::Flit)
                    && a.p.distance_squared(self.p) > 0.93
                    && a.p.distance_squared(h.berth) < 5. * 5.
            });
        if fear > 0.13 - 0.05 * self.recall.threat {
            h.alarm = 1.65 + unit(self.key, 778) * 2.5 + 2.1 * self.recall.threat;
        } else {
            h.alarm = (h.alarm - dt).max(0.);
        }
        let near = self.p.distance(h.berth);
        let guest = h.guest.filter(|p| p.distance(h.berth) < 2.15 && near < 2.8);
        let (task, destination, pace) = if h.alarm > 0. {
            (Task::Retreat, h.berth, 1.77)
        } else if let Some(p) = guest {
            let away = (h.berth - p).normalize_or(Vec3::Y);
            (Task::Display, p + away * 0.41, 1.83)
        } else if follow {
            let a = leader.unwrap();
            (
                Task::Follow,
                a.p - a.dir * 0.34 + (h.berth - self.fish.center) * 0.72,
                1.45,
            )
        } else if clock < 0.12 {
            (Task::Watch, h.post, 1.31)
        } else if clock < 0.56 + 0.091 * self.recall.reward {
            if self.p.distance(h.outing) < 0.44 {
                (Task::Feed, h.outing, 0.44)
            } else {
                (Task::Flit, h.outing, 1.69)
            }
        } else if clock < 0.73 {
            (Task::Flit, h.post, 1.53)
        } else {
            (Task::Watch, h.berth, 0.89)
        };
        h.task = task;
        *goal = destination + Vec3::Y * dart;
        let gap = self.p.distance(*goal);
        let coast = (gap / (0.18 + self.fish.length * 1.05)).clamp(0., 1.);
        let bite = if task == Task::Feed {
            (t * 7.9 + self.phase).sin().max(0.).powi(3) * 0.52
        } else if task == Task::Display {
            0.26
        } else {
            0.
        };
        self.stroke.jaw += (bite - self.stroke.jaw) * (1. - (-dt * 9.).exp());
        pace * (0.15 + 0.85 * coast)
    }
}

impl Flock {
    pub(in crate::island) fn neighborhood(&self, cam: Camera) -> Option<Camera> {
        let mut sites = self
            .active
            .iter()
            .filter_map(|a| {
                let h = a.home?;
                let range = a.p.distance(cam.eye);
                let partners = self.active.iter().filter(|b| b.family == a.family).count();
                let rank = range * 0.32
                    + if partners < 2 { 9. } else { 0. }
                    + if matches!(h.task, Task::Feed | Task::Display | Task::Follow) {
                        0.
                    } else {
                        3.
                    }
                    + if range < 4. { 19. } else { 0. };
                Some((rank, a, h))
            })
            .collect::<Vec<_>>();
        sites.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.key.cmp(&b.1.key)));
        let mut v = cam;
        for (_, a, h) in sites {
            let focus = a.p.lerp(h.crown, 0.28);
            let out = (h.berth - h.crown).with_y(0.).normalize_or(Vec3::Z);
            let across = out.cross(Vec3::Y);
            let distance = (2.33 + a.p.distance(h.crown) * 0.53).min(5.4);
            for (side, rise) in [
                (1.69, 0.24),
                (-1.69, 0.25),
                (0.85, 0.34),
                (-0.85, 0.34),
                (0., 0.23),
                (1.4, 1.24),
                (-1.4, 1.24),
                (0., 1.28),
                (0., -0.46),
            ] {
                let eye =
                    focus + (out + across * side + Vec3::Y * rise).normalize_or(out) * distance;
                if eye.distance(a.p) < 1.79 || !free(eye, 0.55) || !clear_path(eye, a.p, 0.04) {
                    continue;
                }
                v.look(eye, focus);
                v.fov = 56.;
                if !world::can_swim(v, &[]) {
                    continue;
                }
                if std::env::var_os("MOONVEIL_HUNT_LOG").is_some()
                    || std::env::var_os("MOONVEIL_BENTHOS_LOG").is_some()
                {
                    eprintln!(
                        "Resident camera {:?} {:?} {} {}",
                        v.eye,
                        v.eye + v.dir() * 10.,
                        v.fov,
                        v.t
                    );
                }
                return Some(v);
            }
        }
        None
    }

    pub(super) fn trace_nursery(&self, cam: Camera) {
        let mut tasks = [0usize; 6];
        let mut small = 0;
        let mut near = 0;
        for a in &self.active {
            if let Some(h) = a.home {
                tasks[h.task as usize] += 1;
                near += usize::from(a.p.distance_squared(cam.eye) < 18. * 18.);
            } else if a.fish.length < 1. {
                small += 1;
            }
        }
        eprintln!("Coral fish t {:.2} watch {} flit {} graze {} hide {} defend {} follow {} nearby {} other small {} all {}", cam.t, tasks[0], tasks[1], tasks[2], tasks[3], tasks[4], tasks[5], near, small, self.active.len());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn resident(rank: usize) -> Animal {
        let center = vec3(12., -7., 27.);
        let fish = Swimmer {
            visitor: None,
            id: SpeciesId::BlueTang,
            lantern: false,
            dolphin: false,
            lagoon_ray: false,
            center,
            radius: 1.46,
            length: 0.28,
            speed: 0.39,
            angle: 0.,
            pigment: rank as u32,
        };
        let family = Animal::family(&fish);
        let mut a = Animal::birth(&fish, 401 + rank as u64, family, 1., |_, _| true).unwrap();
        a.settle(Some(Home {
            crown: center - Vec3::X,
            berth: center + Vec3::Z * rank as f32 * 0.42,
            post: center + Vec3::X * 0.83,
            outing: center + Vec3::X * 1.68,
            guest: None,
            alarm: 0.,
            rank,
            task: Task::Watch,
        }));
        a
    }

    #[test]
    fn guards_deter_a_stranger_and_dive_for_cover_on_alarm() {
        let mut guard = resident(0);
        let mate = resident(1);
        let mut guest = resident(2);
        guest.family += 1;
        guard.inspect(&[mate]);
        assert!(guard.home.unwrap().guest.is_none());
        guard.inspect(&[mate, guest]);
        let mut goal = Vec3::ZERO;
        guard.tend(&[mate], 1., 0.06, 0., &mut goal);
        assert!(guard.guarding());
        let w = Wake::from(&guard);
        let (_, traffic) = guest.evade(&[w], 0.05);
        assert!(traffic.dot(guest.p - guard.p) > 0.);
        guard.tend(&[mate], 1.1, 0.06, 0.71, &mut goal);
        assert_eq!(guard.home.unwrap().task, Task::Retreat);
        assert!(goal.distance(guard.fish.center) < 0.051);
        guard.tend(&[mate], 1.2, 0.06, 0., &mut goal);
        assert_eq!(guard.home.unwrap().task, Task::Retreat);
    }

    #[test]
    fn pair_leaves_cover_feeds_and_returns() {
        let mut a = resident(0);
        let mut b = resident(1);
        let mut cam = super::super::tests::camera();
        cam.eye = a.p + Vec3::Z * 9.;
        let mut seen = [0usize; 6];
        let mut peck = 0f32;
        for i in 0..900 {
            cam.t = i as f32 / 30.;
            let kin = [a, b];
            for fish in [&mut a, &mut b] {
                assert!(fish.advance(&kin, &[], cam, 1. / 30., |_, _| true));
                seen[fish.home.unwrap().task as usize] += 1;
                peck = peck.max(fish.stroke.jaw);
            }
        }
        for action in [Task::Flit, Task::Feed, Task::Watch, Task::Follow] {
            assert!(seen[action as usize] > 12, "{action:?} {seen:?}");
        }
        assert!(peck > 0.09);
    }
}
