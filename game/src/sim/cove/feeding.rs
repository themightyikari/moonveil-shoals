//! A feeding spot belongs to the water column, never the camera. The IDs
//! refer to the existing process fish, even when a new snapshot reorders them.
use super::*;

const MEAL_TIME: f32 = 12.;
const GROUP_SIZE: usize = 10;
const LOCAL_REACH: f32 = 11.8;
// A thin population in a long swim lane may not have three neighbours
// within 18 m. Recruit farther down that same clear lane only if local
// fish cannot fill the small gathering.
const OUTER_REACH: f32 = 29.;

pub(super) struct Gathering {
    at: Vec3,
    age: f32,
    visitors: Vec<u32>,
    waypoints: Vec<Option<Vec3>>,
}

impl Routes {
    // Sparse shoals on the outer banks can be just behind a rock. Test
    // short, clear approaches past a shoulder or over the top of it.
    fn meal_turn(&self, from: Vec3, to: Vec3) -> Option<Vec3> {
        let side = (to - from).cross(Vec3::Y).normalize_or_zero();
        let mid = from.lerp(to, 0.52);
        let mut best = None;
        for p in [
            mid + Vec3::Y * 2.,
            mid + side * 2.,
            mid - side * 2.,
            mid + Vec3::Y * 3.8,
            mid + side * 3.6 + Vec3::Y,
            mid - side * 3.6 + Vec3::Y,
            self.eye.lerp(to, 0.45),
            Vec3::new(from.x, mid.y, to.z),
            Vec3::new(to.x, mid.y, from.z),
            Vec3::new(from.x, 2.85, to.z),
            Vec3::new(to.x, 2.85, from.z),
            mid + side * 5.3 + Vec3::Y * 1.7,
            mid - side * 5.3 + Vec3::Y * 1.7,
        ] {
            let cost = from.distance(p) + p.distance(to);
            if cost <= OUTER_REACH + 1.
                && best.is_none_or(|(d, _)| cost < d)
                && self.permit(from, p)
                && self.permit(p, to)
            {
                best = Some((cost, p));
            }
        }
        best.map(|(_, p)| p)
    }

    pub(in crate::sim) fn gather(
        &mut self,
        at: Vec3,
        target: Option<u32>,
        fish: &mut [Fish],
        density: u32,
        scale: f32,
    ) {
        // Keep the group local and give different types of process a chance
        // to be inspected before adding a second or third member of one school.
        let mut choices = Vec::new();
        let mut reserve = Vec::new();
        for (index, f) in fish.iter().enumerate() {
            if !f.visible(density)
                || f.state == State::Leaving
                || f.species.whale_class()
                || f.shown_len(scale) > 3.2
            {
                continue;
            }
            let d = at.distance(f.pos);
            let picked = Some(f.id) == target;
            if d > OUTER_REACH {
                continue;
            }
            let cost = d + 0.35 * f.len - if picked { 20. } else { 0. };
            if self.permit(f.pos, at) {
                if d <= LOCAL_REACH || picked {
                    choices.push((index, cost));
                } else {
                    reserve.push((index, cost + 1.));
                }
            } else if self.meal_turn(f.pos, at).is_some() {
                reserve.push((index, cost + 2.));
            }
        }
        if choices.len() < 6 {
            reserve.sort_by(|a, b| a.1.total_cmp(&b.1));
            // Give the last outpost at a dead end a chance to recruit
            // from the approach, but never pull a distant fish past a
            // complete group or through the arch itself.
            for pick in reserve {
                if choices.len() >= 8 {
                    break;
                }
                if choices.len() >= 5 && fish[pick.0].pos.distance(at) > 24. {
                    continue;
                }
                choices.push(pick);
            }
        }
        let mut counts = [0; ALL_SPECIES.len()];
        let mut visitors = Vec::with_capacity(GROUP_SIZE);
        let mut waypoints = Vec::with_capacity(GROUP_SIZE);
        while !choices.is_empty() && visitors.len() < GROUP_SIZE {
            let rank = |(i, d): &(usize, f32)| d + 1.7 * counts[fish[*i].species.index()] as f32;
            let i = (0..choices.len())
                .min_by(|&a, &b| rank(&choices[a]).total_cmp(&rank(&choices[b])))
                .unwrap();
            let f = &mut fish[choices.swap_remove(i).0];
            counts[f.species.index()] += 1;
            f.burst = 0.;
            visitors.push(f.id);
            waypoints.push(if self.permit(f.pos, at) {
                None
            } else {
                self.meal_turn(f.pos, at)
            });
        }
        self.meal = Some(Gathering {
            at,
            age: 0.,
            visitors,
            waypoints,
        });
    }

    pub(super) fn tick_meal(&mut self, dt: f32) {
        self.quiet = (self.quiet - dt).max(0.);
        if let Some(meal) = &mut self.meal {
            meal.age += dt;
            if meal.age >= MEAL_TIME {
                self.meal = None;
            }
        }
    }

    pub(in crate::sim) fn at_meal(&self, id: u32) -> bool {
        self.meal.as_ref().is_some_and(|m| m.visitors.contains(&id))
    }

    // Return steering and desired swimming speed in metres per second.
    // Make slow, staggered passes by the food between actual feeding strikes.
    pub(in crate::sim) fn approach_meal(
        &self,
        f: &Fish,
        sp: &Species,
        scale: f32,
        flakes: &[Vec3],
    ) -> Option<(Vec3, f32)> {
        let meal = self.meal.as_ref()?;
        let slot = meal.visitors.iter().position(|&id| id == f.id)?;
        let len = f.shown_len(scale);
        if f.burst > 0. || f.species.whale_class() || len > 3.2 {
            return None;
        }
        let to = meal.at - f.pos;
        let distance = to.length();
        if distance > OUTER_REACH + 2. {
            return None;
        }
        if !self.permit(f.pos, meal.at) {
            // Keep the first clear turning point fixed in world space.
            // Re-aim only if another fish has pushed us out of its approach.
            let turn = meal.waypoints[slot]
                .filter(|&via| via.distance_squared(f.pos) > 0.15 && self.permit(f.pos, via))
                .or_else(|| self.meal_turn(f.pos, meal.at))?;
            let heading = (turn - f.pos).normalize_or_zero();
            let gain = smoothstep(-0.24, 0.86, heading.dot(f.fwd));
            let cruise = 3.16 + 1.4 * smoothstep(7., 16., distance);
            return Some((heading, lerp(0.48, cruise, gain)));
        }
        // More distant fish need time to turn and arrive before the food
        // sinks. Close in, brake and let only a few fish dive for a flake.
        let pace = (0.58 + 0.56 * (distance - 1.1).max(0.)).min(
            2.8 + 0.48 * smoothstep(9., 15., distance)
                + 1.40 * smoothstep(12., 21., distance)
                + 0.63 * smoothstep(23., 29., distance),
        );
        if distance > 2.7 + 0.3 * len {
            let heading = to.normalize_or_zero();
            let gain = smoothstep(-0.54, 0.52, heading.dot(f.fwd));
            // Carry some speed into the final approach if the flakes
            // are already sinking by the time we round the reef.
            let closing = smoothstep(3., 6., meal.age) * smoothstep(2.8, 7.5, distance);
            return Some((heading, lerp(0.54, pace + 0.92 * closing, gain)));
        }
        let phase = slot as f32 * 2.39996;
        // Two early arrivals get a full pursuit instead of turning away
        // mid-strike when the orbit phase changes. Leave a second for
        // the next visitor to break formation on the opposite side.
        let committed = slot < 2 && meal.age > slot as f32 * 0.85;
        let dive = committed || (meal.age * 0.93 + phase).sin() > 0.23;
        if dive && f.bite.is_none() {
            let mouth = f.mouth_pos(sp, scale);
            let mut best = None;
            for &flake in flakes {
                let delta = flake - mouth;
                let cost = delta.length() - 0.5 * f.fwd.dot(delta.normalize_or_zero());
                if best.is_none_or(|(d, _)| cost < d) && self.permit(f.pos, flake) {
                    best = Some((cost, delta));
                }
            }
            if let Some((_, delta)) = best {
                let heading = delta.normalize_or_zero();
                let alignment = f.fwd.dot(heading);
                // Brake to turn, accelerate only when the flake is ahead.
                let drive = smoothstep(0.18, 0.95, alignment);
                let strike = lerp(0.67, pace.max(1.08), smoothstep(0.28, 1.16, delta.length()));
                let speed = lerp(0.33, strike, drive);
                return Some((heading, speed));
            }
        }
        // Orbit in the horizontal plane so the broad sides of the bodies
        // come into view. Vertical offsets avoid a flat circle of noses.
        let radial = Vec3::new(to.x, 0., to.z);
        let inward = radial.try_normalize().unwrap_or(Vec3::X);
        let tangent = inward.cross(Vec3::Y);
        let radius = 0.94 + 0.31 * phase.cos() + 0.35 * len;
        let height = 0.68 * phase.sin() + 0.14 * (meal.age + phase).sin();
        let dir = inward * ((radial.length() - radius) * 1.45)
            + tangent * 0.90
            + Vec3::Y * ((height + to.y) * 1.7);
        Some((dir.normalize_or_zero(), pace.min(0.79)))
    }

    pub(in crate::sim) fn drift_flake(&self, b: &mut Bubble, dt: f32, flutter: f32, current: f32) {
        // The old flat reef's height field seals off open water near the
        // arch. Keep flakes suspended long enough to see a feeding pass.
        let drift = Vec3::new(
            0.038 * current + 0.19 * flutter.sin(),
            -0.06 - 0.26 * b.r + 0.06 * (2. * flutter).sin(),
            0.13 * flutter.cos(),
        );
        b.vel = b.vel.lerp(drift, damp(2.4, dt));
        self.water.move_eye(&mut b.pos, &mut b.vel, dt);
    }
}

impl World {
    /// Scatter near the cursor and around the last meal, including fish that
    /// were still approaching. Let captured flakes finish their bite animation.
    pub fn disperse(&mut self, at: Vec3) {
        let Some(r) = &mut self.routes else {
            self.startle(at, 4.);
            return;
        };
        let meal = r.meal.take();
        r.quiet = 6.;
        self.shore_food = None;
        for b in &mut self.bubbles {
            if b.kind == BubbleKind::Food {
                b.pop = b.pop.max(0.001);
            }
        }
        for f in &mut self.fish {
            if f.state == State::Leaving || !f.visible(self.density) || f.species.whale_class() {
                continue;
            }
            let feeding = meal.as_ref().filter(|m| m.visitors.contains(&f.id));
            let center = feeding.map_or(at, |m| m.at);
            if feeding.is_none() && (f.pos.distance_squared(at) > 6.5 * 6.5 || !r.permit(f.pos, at))
            {
                continue;
            }
            let phase = hash2(f.seed as i32, 17, 73) * TAU;
            f.flee_from = center + Vec3::new(phase.cos(), 0.16 * phase.sin(), phase.sin()) * 0.36;
            f.burst = 2.25 + 0.40 * phase.cos();
            f.goal_timer = 0.;
        }
        for _ in 0..12 {
            let offset = self.rng.in_sphere() * 0.40;
            let radius = self.rng.range(0.028, 0.073);
            self.plain_bubble(at + offset, radius);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{sys::demo::Demo, tune::creatures::Creatures};

    const ASPECT: f32 = 16. / 9.;
    const HZ: usize = 30;

    // Count distinct process fish whose bodies are close to the food and
    // can actually be inspected at their projected centers from this view.
    fn inspectable(w: &World, dive: &Dive, at: Vec3) -> usize {
        let cam = dive.camera(ASPECT);
        w.fish
            .iter()
            .filter(|f| {
                if !f.visible(w.density) || f.state == State::Leaving || f.pos.distance(at) > 2.75 {
                    return false;
                }
                let Some((p, _)) = cam.project(f.pos, 2560., 1440.) else {
                    return false;
                };
                let delta = f.pos - cam.pos;
                let aim = (delta.length() - 0.17 * f.shown_len(w.fish_scale)).max(0.85);
                (0.0..2560.).contains(&p.x)
                    && (0.0..1440.).contains(&p.y)
                    && w.pick(&cam, p.x, p.y, 2560., 1440.) == Some(f.id)
                    && dive
                        .feed_spot(delta.normalize(), aim)
                        .is_some_and(|q| q.distance(cam.pos) + 0.65 >= aim)
            })
            .count()
    }

    #[test]
    fn cove_feed_and_disperse() {
        let scene = crate::scene::env::build(7);
        let mut dive = Dive::new(&scene);
        let mut w = World::new(20261208, ASPECT, scene.obstacles.clone(), scene.anemone);
        drop(scene);
        w.fish_scale = 0.51;
        w.density = 50;
        w.enter_cove(&dive);
        let mut demo = Demo::new(20261208);
        let mut book = Creatures::default();
        let mut tick = 0;
        let mut frame = |w: &mut World, dive: &mut Dive| {
            dive.tick(1. / HZ as f32, Vec3::ZERO, Vec2::ZERO, false);
            w.observe_cove(&dive.camera(ASPECT));
            w.set_hour(23.);
            w.apply_creatures(&mut book);
            if tick % 45 == 0 {
                w.apply_snapshot(demo.step(1.5));
            }
            for _ in 0..2 {
                w.update(0.75 / HZ as f32 / 2., &mut |_| 0);
            }
            tick += 1;
        };
        use crate::scene::Reef;
        for (site, reef, swim) in [
            ("Home drift", Reef::Moonveil, false),
            ("Wreck swim", Reef::Moonveil, true),
            ("Court drift", Reef::Ruins, false),
            ("Galley swim", Reef::Ruins, true),
            ("Kelp drift", Reef::Kelp, false),
            ("Tug swim", Reef::Kelp, true),
            ("Pacific drift", Reef::Pacific, false),
            ("Plane swim", Reef::Pacific, true),
            ("Lagoon drift", Reef::Lagoon, false),
            ("Outrigger swim", Reef::Lagoon, true),
            ("Ember drift", Reef::Ember, false),
            ("Research sub swim", Reef::Ember, true),
            ("Abyss drift", Reef::Abyss, false),
            ("Whale fall swim", Reef::Abyss, true),
        ] {
            dive.select_site(reef);
            if swim {
                dive.jump(3);
            }
            assert_eq!(dive.reef(), reef);
            for _ in 0..5 * HZ {
                frame(&mut w, &mut dive);
            }
            let cam = dive.camera(ASPECT);
            let at = dive
                .feed_spot((cam.target - cam.pos).normalize(), 4.6)
                .unwrap();
            let before = inspectable(&w, &dive, at);
            let positions: Vec<_> = w.fish.iter().map(|f| (f.id, f.pos)).collect();
            w.feed_at(at, None);
            assert!(positions
                .into_iter()
                .eq(w.fish.iter().map(|f| (f.id, f.pos))));
            let meal = w.routes.as_ref().unwrap().meal.as_ref().unwrap();
            let invited = meal.visitors.len();
            eprintln!("GATHER {site} invited={invited} at {at:?}");
            assert!(invited <= GROUP_SIZE);
            for &id in &meal.visitors {
                let guest = w.fish_by_id(id).unwrap();
                assert!(guest.visible(w.density));
                assert!(guest.pos.distance(at) <= OUTER_REACH);
                let r = w.routes.as_ref().unwrap();
                if !r.permit(guest.pos, at) {
                    let turn = r.meal_turn(guest.pos, at).expect("No swim route to food");
                    assert!(r.permit(guest.pos, turn) && r.permit(turn, at));
                }
            }
            let mut peak = 0;
            let mut ate = std::collections::HashSet::new();
            for _ in 0..11 * HZ {
                frame(&mut w, &mut dive);
                peak = peak.max(inspectable(&w, &dive, at));
                for b in &w.bubbles {
                    if b.kind == BubbleKind::Food {
                        assert!(dive.fish_clear(b.pos));
                    }
                    if let BubbleKind::Captured(id) = b.kind {
                        ate.insert(id);
                    }
                }
            }
            let held = inspectable(&w, &dive, at);
            if peak < 3 || ate.is_empty() {
                if let Some(meal) = &w.routes.as_ref().unwrap().meal {
                    for &id in &meal.visitors {
                        if let Some(f) = w.fish_by_id(id) {
                            eprintln!(
                                "Visitor {id} distance={:.2} speed={:.2} len={:.2} position={:?}",
                                f.pos.distance(at),
                                f.speed,
                                f.len,
                                f.pos
                            );
                        }
                    }
                }
            }
            w.disperse(at);
            assert!(w.routes.as_ref().unwrap().meal.is_none());
            assert!(w.fish.iter().any(|f| f.burst > 0.));
            assert!(!w
                .bubbles
                .iter()
                .any(|b| b.kind == BubbleKind::Food && b.pop <= 0.));
            for _ in 0..4 * HZ {
                frame(&mut w, &mut dive);
            }
            let after = inspectable(&w, &dive, at);
            eprintln!("FEED {site} density=50 invited={invited} inspectable (2.75 m) before={before} peak={peak} at_11s={held} after_scatter={after} ate={}", ate.len());
            assert!(peak > before && peak >= 3 && after < peak);
            assert!(!ate.is_empty());
            assert!(w.routes.as_ref().unwrap().quiet > 0.);
        }
    }
}
