//! Local feeding and shelter visits are selected from the same accepted
//! geometry that appears in the sea. Never manufacture a diet target in
//! an unloaded tile, or keep a destination once the site has retired.
use super::*;
use crate::island::tidepool::FIRST;
use fauna::Kind::*;

#[derive(Clone, Copy)]
struct Site {
    resident: &'static str,
    p: Vec3,
    outward: Vec3,
    size: f32,
}

#[derive(Default)]
pub(super) struct Grounds {
    stamp: Option<(u64, f32, Vec3)>,
    shellfish: Vec<Site>,
    squid: Vec<Site>,
    browsable: Vec<Site>,
    shelter: Vec<Site>,
    morays: Vec<Wake>,
    pub(super) residents: Vec<(Swimmer, nursery::Home)>,
}

impl Grounds {
    pub(super) fn refresh(&mut self, cam: Camera, seed: u64) -> bool {
        if let Some((prev, t, eye)) = self.stamp {
            if prev == seed
                && cam.t >= t
                && cam.t - t < 2.6
                && eye.distance_squared(cam.eye) < 19. * 19.
            {
                return false;
            }
        }
        self.stamp = Some((seed, cam.t, cam.eye));
        self.shellfish.clear();
        self.squid.clear();
        self.browsable.clear();
        self.shelter.clear();
        self.morays.clear();
        let features = clearance::features();
        nursery::populate(&mut self.residents, seed, cam.eye, &features);
        for (p, n, size, k) in features {
            if p.distance_squared(cam.eye) > 128. * 128. {
                continue;
            }
            let site = Site {
                resident: k
                    .checked_sub(FIRST)
                    .and_then(|n| crate::island::tidepool::NAMES.get(n).copied())
                    .unwrap_or("Reef"),
                p,
                outward: n.normalize_or(Vec3::Y),
                size,
            };
            if let Some(id) = k.checked_sub(FIRST) {
                match id {
                    0 | 5 | 6 => self.shellfish.push(site),
                    1 => self.squid.push(site),
                    2 => self.morays.push(Wake::moray(p, n, size)),
                    _ => {}
                }
            } else if matches!(k,1..=6|8|32..=37) {
                self.browsable.push(site);
                if matches!(k, 1 | 5 | 35 | 37) {
                    self.shelter.push(site)
                }
            }
        }
        for (p, _, size, id) in clearance::animals() {
            if p.distance_squared(cam.eye) < 125. * 125. {
                self.shellfish.push(Site {
                    resident: if matches!(id, 0 | 4 | 6) {
                        "Lobster"
                    } else {
                        "Crab"
                    },
                    p,
                    outward: Vec3::Y,
                    size,
                });
            }
        }
        true
    }
    pub(super) fn bottom(&self) -> impl Iterator<Item = (Vec3, f32, &'static str)> + '_ {
        self.shellfish.iter().map(|s| (s.p, s.size, s.resident))
    }

    pub(super) fn wakes(&self) -> &[Wake] {
        &self.morays
    }

    pub(super) fn target(&self, a: &Animal, test: impl Fn(Vec3, f32) -> bool) -> Option<Vec3> {
        let s = a.fish;
        let (pool, limit) = match s.visitor {
            Some(Otter) => (&self.shellfish, 11.),
            Some(Sperm) => (&self.squid, 47.),
            Some(Hawksbill | Green) => (&self.browsable, 9.5),
            None if s.id == SpeciesId::Clown => (&self.shelter, 5.4),
            _ => return None,
        };
        let radius = Animal::radius(&s);
        let mut best = None;
        let mut score = f32::INFINITY;
        let axis = horizontal(6.28 * unit(a.key, 611));
        for b in pool {
            let raw = b.p.distance_squared(s.center);
            if raw > limit * limit {
                continue;
            }
            // Memory records the accessible feeding position, which can be
            // several metres from the site for a whale. Rank the approach
            // instead of the centre so the last visited stand always matches.
            let best_possible = raw * (1. - 0.66 * a.recall.reward);
            if best_possible > score {
                continue;
            }
            let vertical = if s.visitor == Some(Sperm) { 0.05 } else { 0.87 };
            let normal = if s.visitor == Some(Sperm) {
                (s.center - b.p).normalize_or(Vec3::Y)
            } else {
                (b.outward + Vec3::Y * vertical + axis * 0.28).normalize_or(Vec3::Y)
            };
            let padding = match s.visitor {
                Some(Sperm) => b.size * 3.8,
                Some(Otter) => b.size * 0.68,
                _ => b.size * 1.24,
            };
            let stand = b.p + normal * (radius + padding + 0.26);
            let reach = if s.visitor == Some(Sperm) { 17. } else { 4.4 };
            let familiar = (1. - stand.distance(a.recall.patch) / reach).max(0.);
            let learned = 1. - 0.66 * a.recall.reward * familiar;
            let distance = raw * learned + 0.68 * limit * limit * familiar * a.visit.harvest;
            if distance > score || !test(stand, radius + 0.08) {
                continue;
            }
            if distance == score && best.is_some_and(|v: Vec3| v.x <= stand.x) {
                continue;
            }
            best = Some(stand);
            score = distance;
        }
        best
    }
}

impl Animal {
    pub(super) fn forage(&mut self, t: f32, goal: &mut Vec3, dt: f32) -> f32 {
        if self.hunter() {
            return 1.;
        }
        self.stroke.jaw *= (-dt * 4.7).exp();
        let Some(site) = self.site else { return 1. };
        let cycle =
            |period: f32| 0.5 + 0.5 * (t * (std::f32::consts::TAU / period) + self.phase).sin();
        let drive = match self.fish.visitor {
            Some(Sperm) => ((0.69 - cycle(94.)) * 2.1).clamp(0., 1.),
            Some(Otter) => ((cycle(21.) - 0.24) * 1.88).clamp(0., 1.),
            Some(Hawksbill | Green) => {
                ((cycle(13.1) - 0.15) * 1.65).clamp(0., 1.) * (1. - cycle(48.).powi(4))
            }
            None if self.fish.id == SpeciesId::Clown => {
                (0.31 + 0.49 * cycle(11.7) + self.startle.length()).min(1.)
            }
            _ => return 1.,
        };
        let distance = site.distance(self.p);
        let length = self.fish.length;
        let feeding = drive * (1. - (distance / (length * 0.95)).clamp(0., 1.));
        self.stroke.jaw = self.stroke.jaw.max(feeding * (0.18 + 0.15 * cycle(1.57)));
        *goal = goal.lerp(site, drive);
        let far = (distance / (length * 2.3)).clamp(0., 1.);
        (1. + drive * far * 0.36 - feeding * 0.74).clamp(0.25, 1.36)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn otter_rotates_beds_after_eating_and_can_always_reach_the_old_bed() {
        let mut otter = super::super::tests::body(11);
        otter.fish.visitor = Some(Otter);
        otter.fish.length = 1.2;
        let mut grounds = Grounds::default();
        for distance in [1., 6.] {
            grounds.shellfish.push(Site {
                resident: "Giant clam",
                p: otter.fish.center + Vec3::X * distance,
                outward: Vec3::Y,
                size: 0.42,
            });
        }
        let near = grounds.target(&otter, |_, _| true).unwrap();
        assert!(near.x < 2.);
        otter.recall.patch = near;
        otter.recall.reward = 1.;
        otter.visit.harvest = 1.;
        let far = grounds.target(&otter, |_, _| true).unwrap();
        assert!(far.x > 5.);
        assert_eq!(grounds.target(&otter, |p, _| p.x < 3.), Some(near));
        otter.visit.harvest = 0.;
        assert_eq!(grounds.target(&otter, |_, _| true), Some(near));
    }
}
