//! Local groups in the same three-dimensional water used by the pilot.
//! Fish keep their territories when the camera moves. A few curious fish
//! can investigate a place in front of a stationary diver for a short time.
use super::*;
use crate::dive::{water::Water, Dive, STOPS};
use glam::vec3;
use std::sync::Arc;

mod feeding;

const SITES: usize = STOPS.len();
// Original pool indices remain [low, upper, channel] groups of six.
// Append two Ruins tiers and two patrols for the crossing between reefs.
const COVE: usize = SITES * 3;
const CROSSING: usize = COVE + SITES * 2;
const FOREST: usize = CROSSING + 2;
const PASSAGE: usize = FOREST + SITES * 2;
const SHELF: usize = PASSAGE + 2;
const SOUND: usize = SHELF + 2 * SITES;
const LAGOON: usize = SOUND + 3;
const PASS: usize = LAGOON + 2 * SITES;
const EMBER: usize = PASS + 3;
const STRAIT: usize = EMBER + 2 * SITES;
const ABYSS: usize = STRAIT + 3;
const GATE: usize = ABYSS + 2 * SITES;
const POOLS: usize = GATE + 3;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Lane {
    Lower,
    Upper,
    Patrol,
}

fn territory(i: usize) -> (Vec3, Vec3, Lane) {
    if i >= GATE {
        let p = [
            vec3(-12., -1.1, -345.),
            vec3(-12., 0.64, -357.),
            vec3(-12., -0.85, -367.),
        ][i - GATE];
        return (p, p, Lane::Patrol);
    }
    if i >= ABYSS {
        let k = (i - ABYSS) % SITES;
        let (eye, aim) = crate::dive::abyss_stop(k);
        let upper = i >= ABYSS + SITES;
        let f = (aim - eye).normalize();
        let (distance, offset, y) = if upper {
            [
                (10., 0.88, 0.95),
                (7., 2.16, 0.31),
                (8., 2., -1.39),
                (11., -2.85, 1.72),
                (6.35, -1.53, 0.73),
                (9.7, 2., 1.33),
            ][k]
        } else {
            [
                (5.1, -0.5, -1.69),
                (3.72, 0.87, -1.87),
                (3., 0.76, -3.59),
                (6., 1.95, -2.19),
                (3.44, 0.41, -1.55),
                (5., -1.48, -1.2),
            ][k]
        };
        let mut p = eye + f * distance + f.cross(Vec3::Y).normalize() * offset;
        p.y = y;
        return (eye, p, if upper { Lane::Upper } else { Lane::Lower });
    }
    if i >= STRAIT {
        let p = [
            vec3(0., -0.64, -266.),
            vec3(-1., 1.6, -277.),
            vec3(1., -0.86, -289.),
        ][i - STRAIT];
        return (p, p, Lane::Patrol);
    }
    if i >= EMBER {
        let k = (i - EMBER) % SITES;
        let (eye, aim) = crate::dive::ember_stop(k);
        let upper = i >= EMBER + SITES;
        let f = (aim - eye).normalize();
        let side = f.cross(Vec3::Y).normalize();
        let (distance, offset, y) = if upper {
            [
                (10., -2.6, 1.2),
                (9., 2.55, 0.09),
                (8., 2., -1.44),
                (10.1, -3.1, 1.77),
                (6.35, -1.53, 0.73),
                (9.7, 2., 1.33),
            ][k]
        } else {
            [
                (6., 1.8, -1.63),
                (4., 1.2, -2.25),
                (3., 0.76, -3.59),
                (6., 2.12, -2.38),
                (3.44, 0.41, -1.55),
                (5., -1.48, -1.2),
            ][k]
        };
        let mut p = eye + f * distance + side * offset;
        p.y = y;
        return (eye, p, if upper { Lane::Upper } else { Lane::Lower });
    }
    if i >= PASS {
        let p = [
            vec3(0., -1.2, -194.),
            vec3(2., 1.2, -205.),
            vec3(-2., -0.2, -214.),
        ][i - PASS];
        return (p, p, Lane::Patrol);
    }
    if i >= LAGOON {
        let k = (i - LAGOON) % SITES;
        // Sunburst's viewing position is set back over the sand.
        // Keep its resident fish on the garden rim, inside the shot.
        let (eye, aim) = if k == 4 {
            (vec3(-3.71, -0.98, -224.72), vec3(-6.98, -1.79, -226.46))
        } else {
            crate::dive::lagoon_stop(k)
        };
        let upper = i >= LAGOON + SITES;
        let f = (aim - eye).normalize();
        let side = f.cross(Vec3::Y).normalize();
        let (distance, offset, y) = if upper {
            [
                (11., -3., 0.83),
                (8., 2.2, 0.18),
                (9., 2., -0.52),
                (8.4, -2.26, 1.12),
                (6.8, 2.7, 0.63),
                (9., 0.41, 0.46),
            ][k]
        } else {
            [
                (6., 1.8, -1.6),
                (4., 1.3, -2.11),
                (2.5, 0.8, -2.77),
                (6.8, 1.73, -1.26),
                (2.55, 0.58, -1.56),
                (6., -1.4, -1.74),
            ][k]
        };
        let mut p = eye + f * distance + side * offset;
        p.y = y;
        return (eye, p, if upper { Lane::Upper } else { Lane::Lower });
    }
    if i >= SOUND {
        let p = [
            vec3(-11.5, 0.2, -127.),
            vec3(-11.5, -0.7, -138.),
            vec3(-1., 1.2, -146.),
        ][i - SOUND];
        return (p, p, Lane::Patrol);
    }
    if i >= SHELF {
        let k = (i - SHELF) % SITES;
        let (eye, aim) = crate::dive::pacific_stop(k);
        let upper = i >= SHELF + SITES;
        let f = (aim - eye).normalize();
        let side = f.cross(Vec3::Y).normalize();
        let (distance, offset, y) = if upper {
            [
                (11., -3., 1.),
                (9., 3., 0.06),
                (9., -3.7, -0.25),
                (13., 4.1, 0.82),
                (7., 3., 0.7),
                (4., 1.6, -0.87),
            ][k]
        } else {
            [
                (6., 1.7, -1.8),
                (4., -1.6, -2.5),
                (3.6, 0.85, -2.72),
                (7.3, -2.68, -1.8),
                (3.2, -0.9, -2.2),
                (3., -1.13, -3.),
            ][k]
        };
        let mut p = eye + f * distance + side * offset;
        p.y = y;
        return (eye, p, if upper { Lane::Upper } else { Lane::Lower });
    }
    if i >= PASSAGE {
        let p = [vec3(-11.5, 0.81, -79.), vec3(-4., -0.88, -92.)][i - PASSAGE];
        return (p, p, Lane::Patrol);
    }
    if i >= FOREST {
        let site = (i - FOREST) % SITES;
        let (eye, aim) = crate::dive::kelp_stop(site);
        let f = (aim - eye).normalize();
        let side = f.cross(Vec3::Y).normalize();
        let upper = i >= FOREST + SITES;
        let (distance, across, height) = if upper {
            [
                (12., 3., 1.),
                (7., 2.7, 0.3),
                (8., 3., -0.4),
                (9., 4., 1.4),
                (12., 0.5, 0.4),
                (8., 3., 3.7),
            ][site]
        } else {
            [
                (6., -1.7, -1.4),
                (4., -1.6, -2.5),
                (3.3, 0.9, -2.9),
                (6.8, -2.6, -1.8),
                (5., -1.5, -2.),
                (6., -2., 2.),
            ][site]
        };
        let mut p = eye + f * distance + side * across;
        p.y = height;
        return (eye, p, if upper { Lane::Upper } else { Lane::Lower });
    }
    if i >= CROSSING {
        let point = [vec3(8.1, -0.81, -36.6), vec3(-2.4, 1.24, -41.1)][i - CROSSING];
        return (point, point, Lane::Patrol);
    }
    let site = i % SITES;
    let court = i >= COVE;
    let (eye, aim) = if court {
        crate::dive::court_stop(site)
    } else {
        crate::dive::stop(site)
    };
    if (2 * SITES..COVE).contains(&i) {
        let channel = [
            vec3(-7.4, 0.9, -6.),
            vec3(-6., 1.4, 13.),
            vec3(13.1, 0.8, -6.3),
            vec3(-10., 1.5, -22.),
            vec3(9.2, 0.4, -30.2),
            vec3(7.9, 1.2, 9.7),
        ][site];
        return (eye, channel, Lane::Patrol);
    }
    // Keep the close views' low tier between the camera and the masonry.
    // Upper fish travel farther to reach the harbour behind the statue.
    let f = (aim - eye).normalize();
    let side = f.cross(Vec3::Y).normalize();
    let upper = i / SITES == 1 || i >= COVE + SITES;
    let lane = if upper { Lane::Upper } else { Lane::Lower };
    if !court {
        let forward = [7.2, 8.0, 8.8, 5.9, 8.5, 5.4][site];
        let (lateral, lift) = if upper { (0.42, 1.42) } else { (-0.31, 0.22) };
        let wanted = eye + f * forward + side * (forward * lateral) + Vec3::Y * lift;
        return (eye, wanted, lane);
    }
    // Metres along the sight line, horizontal offset, water level. The
    // disc and Regent's Step are steep downward views. Actual water level
    // keeps the upper tier above these subjects when framing changes.
    let (forward, offset, level) = match upper {
        true => [
            (8.0, 3.6, -0.42),
            (8.8, 3.7, 1.38),
            (9.6, 4.0, -0.22),
            (14.6, 6.1, 0.55),
            (11.8, 0.83, -0.73),
            (8.9, 3.7, 2.08),
        ][site],
        false => [
            (5.1, -1.6, -3.18),
            (3.3, -0.65, -2.15),
            (3.5, -1.08, -2.79),
            (7.0, -2.18, -2.58),
            (6.4, 0.22, -1.72),
            (12.4, -3.85, -0.71),
        ][site],
    };
    let mut wanted = eye + f * forward + side * offset;
    wanted.y = level;
    (eye, wanted, lane)
}

struct Pool {
    lane: Lane,
    spread: Vec3,
    center: Vec3,
    goal: Vec3,
    timer: f32,
    shoal: school::Shoal,
}
pub(super) struct Routes {
    water: Arc<Water>,
    pools: [Pool; POOLS],
    eye: Vec3,
    look: Vec3,
    last_eye: Vec3,
    last_look: Vec3,
    curiosity: f32,
    settled: f32,
    sample_in: f32,
    interest: Option<Vec3>,
    meal: Option<feeding::Gathering>,
    quiet: f32,
}
impl World {
    pub fn enter_cove(&mut self, dive: &Dive) {
        let camera = dive.camera(1.778);
        self.observer = Some(camera.pos);
        self.routes = Some(Routes::new(dive, &camera));
    }
    pub fn observe_cove(&mut self, cam: &Camera) {
        self.observer = Some(cam.pos);
        if let Some(r) = &mut self.routes {
            r.eye = cam.pos;
            r.look = (cam.target - cam.pos).normalize_or_zero();
        }
    }
}
// Choose a point inside the open part of a view, then let the pool travel
// through that neighbourhood. A third group patrols the connecting water.
impl Routes {
    fn new(d: &Dive, camera: &Camera) -> Self {
        let water = d.water.clone();
        let mut rng = Rng::new(317943);
        let pools = std::array::from_fn(|i| {
            let (eye, wanted, lane) = territory(i);
            let mut best = None;
            for j in 0..100 {
                let p = wanted + rng.in_sphere() * vec3(1., 0.56, 1.) * (j as f32 * 0.065);
                if !water.clear(p) {
                    continue;
                }
                let sight = if lane != Lane::Patrol && !open(&water, eye, p) {
                    6.
                } else {
                    0.
                };
                let cost = p.distance(wanted) + sight - 1.9 * water.room(p);
                if best.is_none_or(|(v, _)| cost < v) {
                    best = Some((cost, p));
                }
            }
            let center = best.map_or_else(|| water.reachable(wanted), |(_, q)| q);
            // Jade Passage is a narrow north-south arch. Fish on either
            // approach should cross under it, not circle behind its piers.
            // Keep the full length of each run while narrowing its width.
            let spread = if i == COVE + 4 || i == COVE + SITES + 4 {
                vec3(0.34, 0.73, 1.)
            } else {
                Vec3::ONE
            };
            Pool {
                lane,
                spread,
                center,
                goal: center,
                timer: 0.,
                shoal: Default::default(),
            }
        });
        let eye = camera.pos;
        let look = (camera.target - eye).normalize();
        Self {
            water,
            pools,
            eye,
            last_eye: eye,
            look,
            last_look: look,
            curiosity: 0.,
            settled: 0.,
            sample_in: 0.,
            interest: None,
            meal: None,
            quiet: 0.,
        }
    }
    // Least populated territory, evaluated only on entry. Hidden processes
    // get their own fair allocation so a density change cannot create a pile.
    pub(super) fn allocate(
        &self,
        fish: &[Fish],
        seed: u32,
        schooling: bool,
        density: u32,
        large: bool,
    ) -> usize {
        let mut load = [0u32; POOLS];
        let shown = hash_u32(seed) % 100 < density;
        for f in fish.iter().filter(|f| f.state != State::Leaving) {
            load[f.pool] += 1
                + u32::from(f.school == schooling) * 5
                + u32::from(shown == f.passes_density(density) && f.school == schooling) * 13
                + u32::from(large && f.species.whale_class()) * 45;
        }
        let start = hash_u32(seed ^ 7137) as usize % POOLS;
        (0..POOLS)
            .map(|j| (start + j) % POOLS)
            .min_by_key(|i| load[*i])
            .unwrap()
    }
    pub(super) fn start(
        &self,
        slot: usize,
        body: f32,
        schooling: bool,
        entering: bool,
        rng: &mut Rng,
    ) -> (Vec3, Vec3, Vec3) {
        let home = self.pools[slot].center;
        let mut best = None;
        for j in 0..38 {
            let q = rng.in_sphere();
            let r = if schooling { 1.35 } else { 3.3 + body.min(5.) };
            let mut pos = home + q * vec3(r, 1.85, r) * (1. + j as f32 * 0.015);
            if body > 2.2 {
                pos.y = rng.range(0.2, 3.15);
            }
            let heading = rng.range(-PI, PI);
            let f = vec3(heading.cos(), 0., heading.sin());
            if !self.water.clear(pos) {
                continue;
            }
            let toward = (pos - self.eye).normalize_or_zero().dot(self.look);
            let cost = if entering && toward > 0.67 && open(&self.water, self.eye, pos) {
                8.
            } else {
                0.
            } + (2.8 + body * 0.8 - pos.distance(self.eye)).max(0.) * 2.
                + if self.fits(pos, f, body) { 0. } else { 10. }
                - self.water.room(pos) * 0.63
                + rng.f32() * 0.55;
            if best.is_none_or(|(v, _, _)| cost < v) {
                best = Some((cost, pos, f));
            }
        }
        let (_, pos, f) = best.unwrap_or((0., home, Vec3::X));
        let goal = pos + f * rng.range(1.8, 4.2);
        (
            pos,
            f,
            if open(&self.water, pos, goal) {
                goal
            } else {
                home
            },
        )
    }
    fn fits(&self, p: Vec3, f: Vec3, len: f32) -> bool {
        if !self.water.clear(p) {
            return false;
        }
        if len < 0.88 {
            return true;
        }
        let axis = f * len * 0.49;
        let n = (len * 0.49 / 0.65).ceil() as usize;
        (1..=n).all(|i| {
            let a = axis * (i as f32 / n as f32);
            self.water.clear(p + a) && self.water.clear(p - a)
        })
    }
    pub(super) fn step(
        &mut self,
        dt: f32,
        day: f32,
        fish: &[Fish],
        density: u32,
        neighbors: &[school::Neighbor],
        rng: &mut Rng,
    ) {
        self.tick_meal(dt);
        let shift = self.last_eye.distance(self.eye) > 2.65 || self.last_look.dot(self.look) < 0.71;
        if shift {
            self.settled = 0.;
            self.last_eye = self.eye;
            self.last_look = self.look;
            self.interest = None;
            self.curiosity = 0.;
        }
        self.settled += dt;
        self.sample_in -= dt;
        if self.settled > 0.7 && self.settled < 23. && self.sample_in <= 0. {
            self.sample_in = 0.45;
            let mut free = None;
            for k in 1..=21 {
                let p = self.eye + self.look * (k as f32 * 0.34);
                if !self.water.clear(p) {
                    break;
                }
                if k > 9 {
                    free = Some(p);
                }
            }
            self.interest = free;
        }
        self.curiosity = lerp(
            self.curiosity,
            if self.interest.is_some() && self.settled < 17. {
                1.
            } else {
                0.
            },
            damp(0.42, dt),
        );
        for a in &mut self.pools {
            a.shoal.center = Vec3::ZERO;
            a.shoal.count = 0;
        }
        for f in fish {
            // A few fish may leave a school to feed. Don't pull the rest of
            // their school across the cove by moving its centroid with them.
            if f.school && f.state != State::Leaving && f.visible(density) && !self.at_meal(f.id) {
                let s = &mut self.pools[f.pool].shoal;
                s.center += f.pos;
                s.count += 1;
            }
        }
        for a in &mut self.pools {
            let s = &mut a.shoal;
            if s.count > 0 {
                s.center /= s.count as f32;
            } else {
                s.center = a.center;
            }
            a.timer -= dt;
            if a.timer <= 0. || s.center.distance_squared(a.goal) < 1.5 {
                let radius = if a.lane == Lane::Patrol { 6.4 } else { 3.5 };
                let mut best = None;
                for _ in 0..11 {
                    let p = a.center + rng.in_sphere() * vec3(radius, 1.83, radius) * a.spread;
                    if !self.water.clear(p) {
                        continue;
                    }
                    let score = self.water.room(p)
                        + 0.35 * p.distance(s.center).min(5.)
                        + if open(&self.water, s.center, p) {
                            2.
                        } else {
                            0.
                        };
                    if best.is_none_or(|(x, _)| score > x) {
                        best = Some((score, p));
                    }
                }
                a.goal = best.map_or(a.center, |(_, p)| p);
                a.timer = rng.range(6., 16.);
            }
            s.update(dt, a.goal, day, neighbors);
        }
    }
    pub(super) fn shoal(&self, f: &Fish) -> (&school::Shoal, Vec3) {
        let a = &self.pools[f.pool];
        (&a.shoal, a.goal)
    }
    pub(super) fn curious(&self, f: &Fish) -> Vec3 {
        let Some(q) = self.interest else {
            return Vec3::ZERO;
        };
        if self.quiet > 0.
            || self.curiosity < 0.01
            || f.species.whale_class()
            || f.burst > 0.
            || f.bite.is_some()
            || f.visit != Visit::Cruise
            || (if f.school {
                self.pools[f.pool].lane != Lane::Upper
            } else {
                f.seed % 3 == 0
            })
        {
            return Vec3::ZERO;
        }
        let delta = q - f.pos;
        let dist = delta.length();
        if !(2.2..11.8).contains(&dist) || (f.pos - self.eye).dot(self.look) < -1. {
            return Vec3::ZERO;
        }
        let bias = smoothstep(2.2, 5.3, dist) * smoothstep(11.8, 7.4, dist);
        delta / dist * (bias * self.curiosity * (0.50 + 0.45 * f.traits.curiosity))
    }
    pub(super) fn goal(&self, f: &Fish, len: f32, rng: &mut Rng) -> Vec3 {
        let center = self.pools[f.pool].center;
        let large = f.species.whale_class() || len > 2.7;
        let radius = if large {
            16.
        } else if f.species == SpeciesId::Clown {
            3.1
        } else if matches!(
            f.species,
            SpeciesId::Bonito | SpeciesId::Shark | SpeciesId::Manta
        ) {
            9.
        } else {
            5.
        };
        let mut best = None;
        let spread = if large {
            Vec3::ONE
        } else {
            self.pools[f.pool].spread
        };
        for _ in 0..15 {
            let mut p = center + rng.in_sphere() * vec3(radius, 2.65, radius) * spread;
            if large {
                p.y = rng.range(0.45, 3.24);
            }
            if !self.water.clear(p) {
                continue;
            }
            let to = p - f.pos;
            let front = to.normalize_or_zero();
            let score = self.water.room(p)
                + 1.2 * f.fwd.dot(front)
                + 0.17 * to.length().min(radius)
                + if open(&self.water, f.pos, p) { 3. } else { 0. }
                + if self.fits(p, front, len) { 1. } else { 0. };
            if best.is_none_or(|(x, _)| score > x) {
                best = Some((score, p));
            }
        }
        best.map_or(center, |(_, p)| p)
    }
    pub(super) fn permit(&self, p: Vec3, q: Vec3) -> bool {
        open(&self.water, p, q)
    }
    // Find the first shelf directly below the candidate, including the
    // submerged harbour. The flat tank height field has no court or tunnel.
    pub(super) fn sifting_spot(&self, at: Vec3, len: f32) -> Option<Vec3> {
        if !self.water.clear(at) {
            return None;
        }
        let mut p = at;
        while self.water.clear(p - Vec3::Y * 0.18) {
            p.y -= 0.18;
        }
        p.y += (len * 0.3 - 0.38).max(0.);
        (p.y < -1. && self.water.clear(p)).then_some(p)
    }
    pub(super) fn avoid(&self, f: &Fish, len: f32, dir: &mut Vec3) -> f32 {
        let ahead = (0.5 * len + 0.7 * f.speed + 0.37).min(5.4);
        let mut edge = 0f32;
        for scale in [0.35, 0.72, 1.] {
            let q = f.pos + f.fwd * (ahead * scale);
            let space = self.water.room(q);
            if space >= 0.55 && self.water.clear(q) {
                continue;
            }
            let side = f.fwd.cross(Vec3::Y).normalize_or_zero();
            let avoid = |v: Vec3| self.water.room(q + v * 0.53) - self.water.room(q - v * 0.53);
            let turn = avoid(side);
            let away = if turn.abs() < 0.055 {
                if f.seed % 2 == 0 {
                    0.44
                } else {
                    -0.44
                }
            } else {
                turn
            };
            let urgency = (1. - space / 0.56).clamp(0.15, 1.);
            *dir += (side * (away * 4.) + Vec3::Y * (avoid(Vec3::Y) * 3.2) - f.fwd) * urgency;
            edge = edge.max(urgency);
            break;
        }
        edge
    }
    pub(super) fn advance(&self, f: &mut Fish, len: f32, dt: f32) {
        let old = f.pos;
        let mut velocity = f.fwd * f.speed;
        let end = old + velocity * dt;
        if self.fits(end, f.fwd, len) && old.distance_squared(end) < 0.0144 {
            f.pos = end;
            return;
        }
        let blocked = self.water.move_eye(&mut f.pos, &mut velocity, dt);
        if blocked || !self.fits(f.pos, f.fwd, len) {
            if !self.fits(f.pos, f.fwd, len) && self.fits(old, f.fwd, len) {
                f.pos = old;
            }
            f.goal_timer = f.goal_timer.min(0.55);
            f.speed *= (-dt * 2.7).exp();
        }
    }
}
fn open(w: &Water, from: Vec3, to: Vec3) -> bool {
    let n = (from.distance(to) / 0.32).ceil().max(1.) as i32;
    (1..=n)
        .rev()
        .all(|k| w.clear(from.lerp(to, k as f32 / n as f32)))
}
