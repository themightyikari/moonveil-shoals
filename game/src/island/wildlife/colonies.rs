//! Seeded pockets keep each colony inside actual clear air or water.
//! Neighbours sample the previous tick. An alarm can travel through a
//! school once, but cannot feed back as a new sighting of the intruder.
use crate::island::{atoll, caverns, library, terrain, world, Camera};
use crate::util::Rng;
use glam::{vec3, Vec3};
use serde_json::{json, Value};
use std::cell::RefCell;
use std::f32::consts::TAU;
pub(in crate::island) mod roost;

const DT: f32 = 1. / 24.;
const MOTH: usize = 0;
const BAT: usize = 1;
const FISH: usize = 2;
const RAY: usize = 3;
const NAMES: [&str; 4] = ["Lantern moth", "Cave bat", "Glass minnow", "Veil ray"];
// Each site has a distinct primary population. The smaller crossover
// populations let bats feed at the fern banks, and shoals use ray wakes.
const NUMBERS: [[usize; 4]; 12] = [
    [9, 0, 0, 0],
    [16, 1, 0, 0],
    [9, 2, 0, 0],
    [6, 4, 0, 0],
    [8, 3, 0, 0],
    [0, 5, 0, 0],
    [0, 0, 11, 0],
    [0, 0, 15, 1],
    [0, 0, 23, 1],
    [0, 0, 6, 3],
    [0, 0, 8, 2],
    [0, 0, 0, 4],
];
const SLOTS: usize = 24;
pub(in crate::island) const MAX: usize = atoll::MAX_ISLANDS * 12 * SLOTS;
pub(in crate::island) type Pose = [[f32; 4]; 3];
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Wander,
    Hide,
    Alarm,
    Evade,
    Hunt,
    School,
    Follow,
    Wake,
    Feeding,
    Watch,
    Glide,
}
const ACTIONS: [Action; 11] = [
    Action::Wander,
    Action::Hide,
    Action::Alarm,
    Action::Evade,
    Action::Hunt,
    Action::School,
    Action::Follow,
    Action::Wake,
    Action::Feeding,
    Action::Watch,
    Action::Glide,
];
#[derive(Clone, Copy, Debug)]
struct Resident {
    // Group identity lives on the room. Slot includes species and is
    // assigned before placement retries, independent of mesh order.
    slot: u8,
    kind: usize,
    home: Vec3,
    clearance: f32,
    size: f32,
    p: Vec3,
    velocity: Vec3,
    heading: Vec3,
    phase: f32,
    drive: f32,
    angle: f32,
    activity: Action,
    // Familiarity rises during a quiet encounter. A close pass lowers it
    // and leaves a danger memory at a precise position in the cave.
    trust: f32,
    alarm: f32,
    threat: Vec3,
    fear: f32,
    friend: u8,
    bond: f32,
    food: Vec3,
    reward: f32,
    last_prey: u8,
    cooldown: f32,
}
const NONE: u8 = 255;
impl Resident {
    fn radius(self) -> f32 {
        // Even a tiny moth must keep the 27 cm navigation clearance.
        // This also avoids brushing cave foliage when an alarm spreads.
        (self.size * [1.23, 1.23, 1.43, 1.91][self.kind] + 0.02).max(0.31)
    }
    fn connect(&mut self, slot: u8) {
        if self.friend != slot {
            self.bond = (self.bond - DT * 0.24).max(0.);
            if self.bond > 0. {
                return;
            }
            self.friend = slot;
        }
        self.bond += DT * 0.61 * (1. - self.bond);
    }
    fn forage(&mut self, p: Vec3) {
        if self.reward < 0.14 {
            self.food = p
        }
        self.food = self.food.lerp(p, DT * 0.56);
        self.reward += DT * (1. - self.reward) * 1.14;
    }
    fn approach(&mut self, eye: Vec3) {
        let d = self.p.distance(eye);
        let limit = [1.26, 1.95, 1.52, 2.44][self.kind] * (1. - 0.35 * self.trust);
        if d < limit {
            self.trust -= DT * 1.12 * (1. + self.trust);
            self.threat = eye;
            self.fear = 1.;
            self.alarm = 1.;
        } else if d < 5.3 && self.alarm < 0.3 {
            self.trust += DT * 0.106 * (1. - self.trust);
        }
    }
    fn advance(&mut self, group: &[Resident], eye: Vec3, lamp: Option<Vec3>) {
        let k = self.kind;
        self.trust *= 1. - DT / 420.;
        self.fear *= 1. - DT / 24.;
        self.bond *= 1. - DT / 260.;
        self.reward *= 1. - DT / 126.;
        self.cooldown = (self.cooldown - DT).max(0.);
        self.alarm = (self.alarm - DT * 0.73).max(0.);
        let wet = k >= FISH;
        if wet == (eye.y < 0.) && self.p.distance_squared(eye) < 32. {
            self.approach(eye)
        }
        let mut allies = 0;
        let mut drift = Vec3::ZERO;
        let mut center = Vec3::ZERO;
        let mut separate = Vec3::ZERO;
        let mut friend = None;
        let mut quarry = None;
        let mut larger = None;
        let mut nearest = 3.9;
        let mut prey_score = 3.8;
        let mut largest = 3.15;
        let mut social = 0.;
        let mut source = Vec3::ZERO;
        for b in group {
            if b.slot == self.slot {
                continue;
            }
            let to = b.p - self.p;
            let dist = to.length();
            let radius = self.radius() + b.radius();
            let buffer = radius * 0.78 + 0.16;
            if dist < buffer {
                separate -= to.normalize_or_zero() * (buffer - dist) / (buffer * 0.52);
            }
            if b.kind == k {
                if dist < 2.15 {
                    center += b.p;
                    drift += b.heading;
                    allies += 1;
                    if b.alarm > social {
                        social = b.alarm;
                        source = b.threat;
                    }
                }
                let score = dist
                    * if self.friend == b.slot {
                        1. - 0.44 * self.bond
                    } else {
                        1.
                    };
                if score < nearest {
                    friend = Some(b);
                    nearest = score;
                }
            } else if k == BAT && b.kind == MOTH {
                let score = dist * if self.last_prey == b.slot { 0.66 } else { 1. };
                if score < prey_score {
                    prey_score = score;
                    quarry = Some(b);
                }
            } else if matches!((k, b.kind), (MOTH, BAT) | (FISH, RAY)) && dist < largest {
                largest = dist;
                larger = Some(b);
            }
        }
        if let Some(b) = friend {
            if nearest < 1.47 {
                self.connect(b.slot);
            }
        }
        if social > 0.57 && social * 0.69 > self.alarm {
            self.alarm = social * 0.69;
            self.threat = source;
            self.fear = self.fear.max(0.30);
        }
        self.angle = (self.angle + DT * [1.71, 0.91, 1.14, 0.49][k]).rem_euclid(TAU * 5.);
        let a = self.angle;
        let roam = vec3(a.cos(), (2.2 * a).sin() * 0.34, a.sin());
        let eye_at = self.p;
        let away = |p: Vec3| (eye_at - p).normalize_or_zero();
        let mut dir = self.heading * 0.52 + roam * 0.68;
        let mut effort = 1.;
        self.activity = Action::Wander;
        if k == FISH && allies > 0 {
            self.activity = Action::School;
            let to = center / allies as f32 - self.p;
            dir = dir * 0.53 + drift.normalize_or_zero() * 0.85 + to * 0.73;
        }
        if let Some(b) = friend {
            if b.slot == self.friend && self.bond > 0.25 && nearest > 0.69 {
                dir += self.bond * (b.p - self.p).normalize_or_zero();
                if k != FISH {
                    self.activity = Action::Follow;
                }
            }
        }
        if k == RAY {
            self.activity = Action::Glide;
            // A benthic sweep exposes food for nearby minnows.
            if a.cos() < -0.38 {
                self.activity = Action::Feeding;
                self.forage(self.p);
                effort = 0.56;
                dir.y -= 0.25;
            }
        } else if k == MOTH && (a * 1.2).sin() > 0.41 {
            let bloom = self.home - Vec3::Y * 0.32;
            self.activity = Action::Feeding;
            self.forage(bloom);
            dir = (bloom - self.p) * 1.13 + roam * 0.4;
            effort = 0.47;
        }
        if self.reward > 0.28 && self.food.distance_squared(self.p) > 1.12 {
            dir += (self.food - self.p).normalize_or_zero() * self.reward;
        }
        if let Some(b) = larger {
            let ray = k == FISH;
            let wake = b.p - b.heading * b.size * 2.14 + Vec3::Y * 0.26;
            if largest < if ray { b.size * 1.53 + 0.47 } else { 1.72 } {
                self.activity = Action::Evade;
                let lateral = Vec3::Y.cross(b.heading);
                let sign = if (self.p - b.p).dot(lateral) < 0. {
                    -1.
                } else {
                    1.
                };
                dir = away(b.p) + lateral * sign * 0.67 + roam * 0.41;
                effort = 2.18;
                self.fear = self.fear.max(0.37);
                self.threat = b.p;
            } else if ray && (b.activity == Action::Feeding || self.reward > 0.26) {
                self.activity = Action::Wake;
                self.forage(wake);
                dir = wake - self.p + b.heading * 0.32;
                effort = 1.27;
            }
        }
        if let Some(b) = quarry {
            if self.cooldown <= 0. && self.alarm < 0.25 {
                self.activity = Action::Hunt;
                self.last_prey = b.slot;
                dir = b.p + b.velocity * 0.29 - self.p;
                self.forage(b.p);
                effort = 1.86;
                // A pass breaks the chase. No kill / permanent despawn.
                if self.p.distance_squared(b.p) < 0.65 * 0.65 || (a * 2.).cos() > 0.96 {
                    self.cooldown = 2.5 + (a * 3.).sin();
                }
            }
        } else if k == BAT && self.reward > 0.27 && self.cooldown <= 0. {
            dir += self.food - self.p;
        }
        if self.alarm > 0.14 {
            self.activity = if self.alarm > 0.72 {
                Action::Hide
            } else {
                Action::Alarm
            };
            dir = away(self.threat) * 1.47 + roam * 0.53;
            effort = 1. + self.alarm * 1.39;
        } else if self.trust > 0.45
            && self.p.distance_squared(eye) < 15.
            && self.activity == Action::Wander
        {
            self.activity = Action::Watch;
            dir += 0.51 * (eye - self.p).normalize_or_zero();
        }
        if self.fear > 0.06 {
            dir += away(self.threat)
                * self.fear
                * (2.5 - 0.56 * self.p.distance(self.threat)).clamp(0., 1.);
        }
        if let Some(light) = lamp {
            roost::light_response(self, light, &mut dir, &mut effort);
        }
        let to_home = self.home - self.p;
        dir += separate * 1.21 + to_home * (0.13 + 0.32 * (to_home.length() - 1.44).max(0.));
        let target = dir.normalize_or_zero() * [0.52, 1.42, 0.89, 0.76][k] * effort;
        let mut velocity = self
            .velocity
            .lerp(target, DT * (if effort > 1.2 { 8.3 } else { 4.12 }));
        let ahead = velocity * 0.29;
        // Prefer a continuous turn before the wing tips approach rock.
        // Both ends must fit inside a common, pre-certified sphere, so
        // every point along the interpolated movement is clear as well.
        let radius = self.radius();
        let mut clear = false;
        let mut inward = to_home;
        let mut best = f32::NEG_INFINITY;
        for pocket in group {
            let d = pocket.home - self.p;
            let free = pocket.clearance - radius;
            if free <= 0. || d.length_squared() > free * free {
                continue;
            }
            let room = free - (d - ahead).length();
            if room > best {
                best = room;
                inward = d;
            }
            if room > 0. {
                clear = true;
                break;
            }
        }
        if !clear {
            let normal = inward.normalize_or_zero();
            let tangent = velocity - normal * velocity.dot(normal);
            velocity = velocity.lerp(tangent + normal * 0.84, (0.29 - best * 2.21).min(1.));
            if !group.iter().any(|pocket| {
                pocket.covers(self.p, radius) && pocket.covers(self.p + velocity * DT, radius)
            }) {
                velocity = normal * 0.33;
                if !group.iter().any(|pocket| {
                    pocket.covers(self.p, radius) && pocket.covers(self.p + velocity * DT, radius)
                }) {
                    velocity = Vec3::ZERO;
                }
            }
        }
        self.p += velocity * DT;
        self.velocity = velocity;
        let face = vec3(velocity.x, velocity.y.clamp(-0.63, 0.63), velocity.z).normalize_or_zero();
        if face != Vec3::ZERO {
            self.heading = self.heading.lerp(face, 0.59).normalize_or_zero();
        }
        self.drive += (effort - self.drive) * DT * 5.;
        self.phase = (self.phase + DT * [35., 18., 14., 3.65][k] * (0.52 + self.drive * 0.48))
            .rem_euclid(TAU);
    }
    fn covers(&self, point: Vec3, r: f32) -> bool {
        self.clearance > r && self.home.distance_squared(point) <= (self.clearance - r).powi(2)
    }

    fn description(self) -> String {
        let action = match self.activity {
            Action::Wander => ["Fluttering", "Patrolling", "Exploring", "Cruising"][self.kind],
            Action::Hide => "Fleeing you",
            Action::Alarm => "Startled",
            Action::Evade => {
                if self.kind == FISH {
                    "Dodging a ray"
                } else {
                    "Dodging a bat"
                }
            }
            Action::Hunt => "Chasing a moth",
            Action::School => "Schooling",
            Action::Follow => "Following a partner",
            Action::Wake => "Feeding in a ray wake",
            Action::Feeding => {
                if self.kind == RAY {
                    "Sweeping the bed"
                } else {
                    "Foraging"
                }
            }
            Action::Watch => "Watching you",
            Action::Glide => "Gliding",
        };
        let memory = if self.trust < -0.34 {
            "Wary"
        } else if self.trust > 0.42 {
            "Familiar"
        } else if self.fear > 0.59 {
            "On guard"
        } else if self.bond > 0.44 {
            "Bonded"
        } else {
            "Curious"
        };
        format!(
            "{} {}   ·   {action}   ·   {memory}",
            NAMES[self.kind],
            self.slot % 32 + 1
        )
    }
    fn pose(self, before: Self, t: f32) -> Pose {
        let p = before.p.lerp(self.p, t);
        let d = before.heading.lerp(self.heading, t).normalize_or_zero();
        let turn = (before.heading.z * self.heading.x - before.heading.x * self.heading.z)
            .clamp(-0.69, 0.69);
        let phase = before.phase + t * (self.phase - before.phase).rem_euclid(TAU);
        [
            p.extend(self.size).into(),
            d.extend(phase).into(),
            [turn, self.drive, self.alarm, self.angle],
        ]
    }
    fn record(self) -> Value {
        let bits = |p: Vec3| p.to_array().map(f32::to_bits);
        json!([
            self.slot,
            self.activity as u8,
            self.friend,
            self.last_prey,
            bits(self.p),
            bits(self.velocity),
            bits(self.heading),
            bits(self.threat),
            bits(self.food),
            ([
                self.phase,
                self.drive,
                self.angle,
                self.trust,
                self.alarm,
                self.fear,
                self.bond,
                self.reward,
                self.cooldown
            ]
            .map(f32::to_bits))
        ])
    }
    fn recall(mut self, row: &Value, group: &[Resident]) -> Option<Self> {
        let item = row.as_array()?;
        if item.len() != 10 || item[0] != self.slot {
            return None;
        }
        let byte = |i: usize| u8::try_from(item[i].as_u64()?).ok();
        let number = |v: &Value, min: f32, max: f32| -> Option<f32> {
            let t = f32::from_bits(u32::try_from(v.as_u64()?).ok()?);
            (min..=max).contains(&t).then_some(t)
        };
        let vec_at = |i: usize, b: f32| -> Option<Vec3> {
            let [x, y, z] = item[i].as_array()?.as_slice() else {
                return None;
            };
            Some(vec3(
                number(x, -b, b)?,
                number(y, -b, b)?,
                number(z, -b, b)?,
            ))
        };
        self.activity = *ACTIONS.get(byte(1)? as usize)?;
        self.friend = byte(2)?;
        self.last_prey = byte(3)?;
        if (self.friend != NONE
            && !group
                .iter()
                .any(|b| b.kind == self.kind && b.slot == self.friend && b.slot != self.slot))
            || (self.last_prey != NONE
                && (self.kind != BAT
                    || !group
                        .iter()
                        .any(|b| b.kind == MOTH && b.slot == self.last_prey)))
        {
            return None;
        }
        self.p = vec_at(4, 1024.)?;
        self.velocity = vec_at(5, 8.)?;
        self.heading = vec_at(6, 1.0001)?;
        if !group.iter().any(|b| b.covers(self.p, self.radius()))
            || (self.heading.length_squared() - 1.).abs() > 0.001
        {
            return None;
        }
        self.threat = vec_at(7, 1024.)?;
        self.food = vec_at(8, 1024.)?;
        if self.threat.distance_squared(self.home) > 26. * 26.
            || self.food.distance_squared(self.home) > 26. * 26.
        {
            return None;
        }
        let [phase, drive, angle, trust, alarm, fear, bond, reward, cooldown] =
            item[9].as_array()?.as_slice()
        else {
            return None;
        };
        self.phase = number(phase, 0., TAU)?;
        self.drive = number(drive, 0., 4.)?;
        self.angle = number(angle, 0., TAU * 5.)?;
        self.trust = number(trust, -1., 1.)?;
        self.alarm = number(alarm, 0., 1.)?;
        self.fear = number(fear, 0., 1.)?;
        self.bond = number(bond, 0., 1.)?;
        self.reward = number(reward, 0., 1.)?;
        self.cooldown = number(cooldown, 0., 4.)?;
        Some(self)
    }
}

#[derive(Clone)]
struct Room {
    island: usize,
    site: usize,
    center: Vec3,
    animals: Vec<Resident>,
    previous: Vec<Resident>,
    quiet: f32,
    lamp: Option<Vec3>,
    sentry: Option<u8>,
}
impl Room {
    fn generate(m: atoll::Island, site: usize) -> Self {
        let mut animals: Vec<Resident> = Vec::with_capacity(SLOTS);
        for (kind, &count) in NUMBERS[site].iter().enumerate() {
            for i in 0..count {
                let slot = (kind * 32 + i) as u8;
                let mut rng = Rng::new(world::key(
                    m.seed,
                    0x726f6f7374733234,
                    m.id as i32,
                    site as i32,
                    slot as u64,
                ));
                let size = match kind {
                    MOTH => rng.range(0.073, 0.124),
                    BAT => rng.range(0.217, 0.331),
                    FISH => rng.range(0.101, 0.154),
                    _ => rng.range(0.385, 0.498),
                };
                for attempt in 0..24 {
                    let span = if kind == FISH { 2.3 } else { 3.48 };
                    let q = caverns::spine(
                        m,
                        site,
                        rng.sym() * span,
                        rng.sym() * if kind == MOTH { 1.97 } else { 1.52 },
                    );
                    let low = terrain::floor(q.x, q.z);
                    let Some(high) = terrain::soffit(q) else {
                        continue;
                    };
                    if (kind < 2 && low < 0.34) || (kind >= 2 && high > 0.) {
                        continue;
                    }
                    let vertical = match kind {
                        MOTH => low + rng.range(0.89, 2.35),
                        BAT => low + rng.range(2.28, 3.74),
                        FISH => rng.range(-5.57, -3.88),
                        _ => rng.range(-5.94, -3.56),
                    };
                    let clear = if attempt < 8 {
                        [1.16, 1.85, 1.58, 2.25][kind]
                    } else if attempt < 16 {
                        [0.81, 1.24, 1.12, 1.76][kind]
                    } else {
                        [0.63, 1.02, 0.72, 1.38][kind]
                    };
                    if high - low < 2. * clear + 0.04 {
                        continue;
                    }
                    let p = q.with_y(vertical.clamp(low + clear + 0.01, high - clear - 0.01));
                    if animals
                        .iter()
                        .any(|b| b.p.distance(p) < (b.size + size) * 0.94)
                        || !terrain::chamber_clear(p, clear)
                    {
                        continue;
                    }
                    let angle = rng.f32() * TAU;
                    let heading = if kind == FISH {
                        (caverns::spine(m, site, 1., 0.) - caverns::spine(m, site, -1., 0.))
                            .normalize_or_zero()
                    } else {
                        vec3(angle.cos(), 0., angle.sin())
                    };
                    animals.push(Resident {
                        slot,
                        kind,
                        home: p,
                        clearance: clear,
                        p,
                        velocity: heading * 0.41,
                        heading,
                        size,
                        phase: rng.f32() * TAU,
                        drive: 1.,
                        angle,
                        activity: Action::Wander,
                        trust: 0.,
                        alarm: 0.,
                        threat: p,
                        fear: 0.,
                        friend: NONE,
                        bond: 0.,
                        food: p,
                        reward: 0.,
                        last_prey: NONE,
                        cooldown: 0.,
                    });
                    break;
                }
            }
        }
        let center = animals
            .first()
            .map(|a| a.p)
            .unwrap_or_else(|| caverns::spine(m, site, 0., 0.));
        Self {
            island: m.id,
            site,
            center,
            previous: animals.clone(),
            animals,
            quiet: 0.,
            lamp: None,
            sentry: None,
        }
    }
    fn tick(&mut self, eye: Vec3) {
        self.previous.clone_from(&self.animals);
        for a in &mut self.animals {
            if self.sentry == Some(a.slot) {
                // Freeze only the defended perch. The combat path is applied
                // at draw time and never written to the colony save.
                a.phase = (a.phase + DT * if a.kind == BAT { 25. } else { 6.8 }).rem_euclid(TAU);
            } else {
                a.advance(&self.previous, eye, self.lamp);
            }
        }
    }
    fn recall(&mut self, data: &Value) {
        let Some(rows) = data.as_array() else { return };
        if rows.len() > SLOTS {
            return;
        }
        for a in &mut self.animals {
            if let Some(b) = rows
                .iter()
                .find(|row| row.get(0) == Some(&Value::from(a.slot)))
                .and_then(|row| a.recall(row, &self.previous))
            {
                *a = b;
            }
        }
        self.previous.clone_from(&self.animals);
    }
}
#[derive(Clone, Default)]
struct Colonies {
    id: String,
    spec: Option<world::Spec>,
    rooms: Vec<Room>,
    clock: Option<f32>,
    fraction: f32,
    watched: Option<(usize, usize, u8)>,
    guard: roost::Guard,
}
impl Colonies {
    fn load(id: &str, spec: world::Spec, raw: &Value) -> Self {
        let mut c = Self {
            id: id.into(),
            spec: Some(spec),
            ..Default::default()
        };
        if spec.generator < 11 {
            return c;
        }
        let valid = raw["v"] == 1
            && raw["id"] == id
            && raw["seed"] == spec.seed
            && raw["generator"] == spec.generator
            && raw["revision"] == spec.revision
            && raw["relief"] == spec.relief
            && raw["rooms"]
                .as_array()
                .is_some_and(|v| v.len() <= atoll::MAX_ISLANDS * 12);
        for m in atoll::islands_for(spec.seed, spec.generator) {
            let mut census = [0; 4];
            for site in 0..12 {
                let mut room = Room::generate(m, site);
                if valid {
                    room.recall(&raw["rooms"][m.id * 12 + site]);
                    room.quiet = roost::read_quiet(&raw["quiet"][m.id * 12 + site]);
                }
                for a in &room.animals {
                    census[a.kind] += 1;
                }
                c.rooms.push(room);
            }
            eprintln!(
                "Cave residents island {} moths {} bats {} minnows {} rays {}",
                m.id, census[MOTH], census[BAT], census[FISH], census[RAY]
            );
        }
        c
    }
    fn data(&self, id: &str) -> Option<Value> {
        let spec = self.spec?;
        if id != self.id || spec.generator < 11 {
            return None;
        }
        let rooms: Vec<Vec<Value>> = self
            .rooms
            .iter()
            .map(|r| r.animals.iter().map(|a| a.record()).collect())
            .collect();
        let quiet: Vec<_> = self.rooms.iter().map(|r| r.quiet.to_bits()).collect();
        Some(
            json!({"v":1,"id":id,"seed":spec.seed,"generator":spec.generator,
            "revision":spec.revision,"relief":spec.relief,"rooms":rooms,"quiet":quiet}),
        )
    }
    fn advance(&mut self, cam: Camera) {
        let delta = (cam.t - self.clock.replace(cam.t).unwrap_or(cam.t)).clamp(0., 0.2);
        self.fraction += delta;
        if self.fraction < DT {
            return;
        }
        let count = (self.fraction / DT) as usize;
        self.fraction -= count as f32 * DT;
        for room in &mut self.rooms {
            if room.center.distance_squared(cam.eye) > 42. * 42. {
                continue;
            }
            // A hiker directly above the cave should not frighten its residents.
            let observer = if room.center.distance_squared(cam.eye) < 13. * 13.
                && terrain::soffit(cam.eye).is_some_and(|cap| cam.eye.y < cap)
            {
                cam.eye
            } else {
                Vec3::splat(3000.)
            };
            for _ in 0..count {
                room.tick(observer);
            }
        }
    }
}
thread_local! {static CURRENT:RefCell<Colonies>=RefCell::new(Colonies::default());}
pub(in crate::island) fn restore(id: &str, spec: world::Spec, data: &Value) {
    CURRENT.with_borrow_mut(|state| *state = Colonies::load(id, spec, data))
}
pub(in crate::island) fn snapshot(id: &str) -> Option<Value> {
    CURRENT.with_borrow(|state| state.data(id))
}
pub(in crate::island) fn verify(save: &library::Save) -> Result<(), String> {
    let mut c = Colonies::load(&save.id, save.spec, &Value::Null);
    let mut activity = [0; ACTIONS.len()];
    let mut counts = [0; 4];
    let mut bonds = 0;
    let mut wary = 0;
    let mut familiar = 0;
    let mut feeding = 0;
    let far = Vec3::splat(3000.);
    for room in &mut c.rooms {
        if room.animals.is_empty() {
            return Err(format!(
                "No cave colony on island {} site {}",
                room.island, room.site
            ));
        }
        for tick in 0..249 {
            let observer = match tick {
                0..=119 => far,
                120..=172 => room.center,
                _ => room.center + Vec3::X * 3.7,
            };
            room.tick(observer);
            for a in &room.animals {
                activity[a.activity as usize] += 1;
                if tick % 31 == 0 && !terrain::chamber_clear(a.p, a.radius()) {
                    return Err(format!(
                        "Cave collision at island {} site {} slot {} tick {tick}",
                        room.island, room.site, a.slot
                    ));
                }
            }
        }
        for a in &room.animals {
            counts[a.kind] += 1;
            bonds += usize::from(a.bond > 0.28);
            wary += usize::from(a.trust < -0.09);
            familiar += usize::from(a.trust > 0.09);
            feeding += usize::from(a.reward > 0.04);
        }
    }
    if counts.contains(&0)
        || bonds == 0
        || wary == 0
        || familiar == 0
        || feeding == 0
        || [
            Action::Hunt,
            Action::Evade,
            Action::Wake,
            Action::Alarm,
            Action::School,
        ]
        .into_iter()
        .any(|a| activity[a as usize] == 0)
    {
        return Err(format!("Missing colony behavior {counts:?} {activity:?}, bonds {bonds} wary {wary} familiar {familiar} feeding {feeding}"));
    }
    let mut draft = save.clone();
    draft.colonies = c.data(&draft.id).ok_or("No cave residents")?;
    let reopened = library::roundtrip(&draft)?;
    let mut restored = Colonies::load(&reopened.id, reopened.spec, &reopened.colonies);
    if c.data(&draft.id) != restored.data(&draft.id) {
        return Err("Cave memory differed after reload".into());
    }
    let other = Colonies::load("another-world", reopened.spec, &reopened.colonies);
    if other.data(&draft.id).is_some()
        || other
            .rooms
            .iter()
            .flat_map(|r| &r.animals)
            .any(|a| a.trust != 0. || a.reward != 0. || a.bond != 0.)
    {
        return Err("Cave memory leaked to a second world with the same seed".into());
    }
    for (a, b) in c.rooms.iter_mut().zip(&mut restored.rooms) {
        for _ in 0..32 {
            a.tick(far);
            b.tick(far);
        }
    }
    if c.data(&draft.id) != restored.data(&draft.id) {
        return Err("Cave flight diverged after reload".into());
    }
    eprintln!("Cave memory passed for {} residents. Bonded {bonds}, wary {wary}, familiar {familiar}, foraging {feeding}. Bat pursuit {} ticks, ray-wake feeding {} ticks. Same-seed isolation and 32 further ticks passed.",counts.iter().sum::<usize>(),activity[Action::Hunt as usize],activity[Action::Wake as usize]);
    Ok(())
}
pub(in crate::island) fn frame(
    cam: Camera,
    visible: impl Fn(Vec3) -> bool,
    mut emit: impl FnMut(usize, u64, f32, Pose),
) {
    let spec = world::active();
    if spec.generator < 11 {
        return;
    }
    CURRENT.with_borrow_mut(|state| {
        // Standalone review renders have no save file. Live play sets its
        // world identity on restore, including copies with the same seed.
        if state.spec != Some(spec) {
            *state = Colonies::load("", spec, &Value::Null);
        }
        state.advance(cam);
        for (room_id, room) in state.rooms.iter().enumerate() {
            if room.center.distance_squared(cam.eye) > 42. * 42. {
                continue;
            }
            for (&a, &b) in room.animals.iter().zip(&room.previous) {
                let id = ((room_id as u64) << 8) | u64::from(a.slot);
                let mut pose = a.pose(b, state.fraction / DT);
                let falling = state.guard.pose(id, room.lamp, &mut pose);
                let at = vec3(pose[0][0], pose[0][1], pose[0][2]);
                let key = u64::MAX - id;
                let alive =
                    if room.sentry == Some(a.slot) || at.distance_squared(cam.eye) > 36. * 36. {
                        crate::island::quarry::land_alive(key)
                    } else {
                        crate::island::quarry::land(
                            key,
                            at,
                            a.radius().clamp(0.12, 0.30),
                            NAMES[a.kind],
                        )
                    };
                if (alive || falling) && visible(at) {
                    let span = [2.08, 2.08, 2.20, 2.25][a.kind];
                    emit(a.kind, id, span, pose);
                }
            }
        }
    })
}
pub(in crate::island) fn observe(cam: Camera, island: usize, site: usize) -> Option<String> {
    CURRENT.with_borrow_mut(|state| {
        let last = state.watched.take();
        let r = state.rooms.get(island * 12 + site)?;
        let dir = cam.dir();
        let mut best = 0.949;
        let mut target = None;
        for &a in &r.animals {
            if !crate::island::quarry::land_alive(
                u64::MAX - (((island * 12 + site) as u64) << 8 | u64::from(a.slot)),
            ) {
                continue;
            }
            let delta = a.p - cam.eye;
            // A moving flock can cross the centre line several times per
            // second. Hold focus on one individual through a brief overlap.
            let bias = if last == Some((island, site, a.slot)) {
                0.027
            } else {
                0.
            };
            let score =
                delta.normalize_or_zero().dot(dir) - delta.length_squared() * 0.00084 + bias;
            if score > best {
                best = score;
                target = Some(a);
            }
        }
        let animal = target?;
        if (1..6).any(|i| !terrain::safe(cam.eye.lerp(animal.p, i as f32 / 6.))) {
            return None;
        }
        state.watched = Some((island, site, animal.slot));
        Some(animal.description())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn test_world(seed: u64) {
        let spec = world::Spec {
            seed,
            ..world::DEFAULT
        };
        let old = world::active();
        world::activate(spec);
        let save = library::new(spec, "Nocturne".into(), Camera::new());
        let result = verify(&save);
        world::activate(old);
        result.unwrap();
    }
    #[test]
    fn reload_preserves_flight_and_familiarity() {
        let spec = world::active();
        if spec.generator >= 11 {
            let save = library::new(spec, "Nocturne".into(), Camera::new());
            verify(&save).unwrap();
        }
    }
    #[test]
    fn timed_stills_use_live_poses_and_a_paused_clock_keeps_them_still() {
        let spec = world::active();
        if spec.generator < 11 {
            return;
        }
        let m = atoll::islands(spec.seed)[0];
        restore("photo", spec, &Value::Null);
        let collect = |cam| {
            let mut poses = Vec::new();
            frame(cam, |_| true, |_, _, _, pose| poses.push(pose));
            poses
        };
        for site in [1, 7] {
            let mut cam = caverns::view(Camera::new(), m, site);
            cam.t = 5.5;
            survey(cam, 0, site).unwrap();
            let poses = collect(cam);
            assert!(!poses.is_empty() && poses.len() <= MAX);
            assert!(poses.iter().flatten().flatten().all(|v| v.is_finite()));
            assert_eq!(poses, collect(cam));
            cam.t += 1.;
            survey(cam, 0, site).unwrap();
            assert_ne!(poses, collect(cam));
        }
        let saved = snapshot("photo").unwrap();
        assert!(snapshot("other").is_none());
        restore("photo", spec, &saved);
        assert_eq!(snapshot("photo").unwrap(), saved);
    }
    #[test]
    #[ignore = "sequential survey changes the active global geology"]
    fn multiple_cave_worlds() {
        for seed in [405, 693417, 2036] {
            test_world(seed);
        }
    }
    #[test]
    fn visitor_and_predator_encounters_change_motion() {
        let mut room = Room::generate(atoll::islands(world::active().seed)[0], 1);
        let mut moth = room
            .animals
            .iter()
            .copied()
            .find(|a| a.kind == MOTH)
            .unwrap();
        let mut bat = room
            .animals
            .iter()
            .copied()
            .find(|a| a.kind == BAT)
            .unwrap();
        let far = Vec3::splat(3000.);
        let near = moth.p + Vec3::X * 0.4;
        let quiet = moth.p + Vec3::X * 3.6;
        let mut scared = moth;
        let mut calm = moth;
        for _ in 0..90 {
            scared.approach(near);
            calm.approach(quiet);
        }
        assert!(scared.trust < -0.5 && calm.trust > 0.25);
        scared.alarm = 0.;
        scared.approach(moth.p + Vec3::X * 1.29);
        calm.approach(moth.p + Vec3::X * 1.29);
        assert!(scared.alarm > calm.alarm);
        bat.p = moth.p + Vec3::X;
        bat.home = bat.p;
        room.animals = vec![moth, bat];
        room.tick(far);
        assert_eq!(room.animals[1].activity, Action::Hunt);
        assert_eq!(room.animals[0].activity, Action::Evade);
        moth.kind = FISH;
        bat.kind = RAY;
        bat.size = 0.4;
        bat.p = moth.p + Vec3::X * 1.84;
        bat.home = bat.p;
        bat.activity = Action::Feeding;
        room.animals = vec![moth, bat];
        room.tick(far);
        assert_eq!(room.animals[0].activity, Action::Wake);
    }
}

// Run a second of the same fixed-step logic as play before a still.
// The camera's time is held across shots so a review must explicitly
// advance the colony instead of measuring wall time spent encoding PNGs.
pub(in crate::island) fn survey(cam: Camera, island: usize, site: usize) -> Result<Vec3, String> {
    let spec = world::active();
    CURRENT.with_borrow_mut(|state| {
        if state.spec != Some(spec) {
            *state = Colonies::load("", spec, &Value::Null);
        }
        let idx = island * 12 + site;
        let Some(room) = state.rooms.get(idx) else {
            return Err(format!("Missing colony {island}/{site}"));
        };
        let before = room.animals.clone();
        state.clock = Some(cam.t - 1.);
        for i in 1..=8 {
            let mut c = cam;
            c.t = cam.t - 1. + i as f32 * 0.125;
            state.advance(c);
        }
        let room = &state.rooms[idx];
        let mut moved = 0;
        let mut focus = None;
        let mut score = f32::NEG_INFINITY;
        for (a, b) in room.animals.iter().zip(before) {
            if a.p.distance_squared(b.p) > 0.0025 {
                moved += 1;
            }
            let line = a.p - cam.eye;
            let rating = cam.dir().dot(line.normalize_or_zero())
                + if matches!(a.kind, BAT | RAY) {
                    0.76
                } else {
                    0.
                };
            if rating > score && line.length() > 1.2 {
                score = rating;
                focus = Some(a.p);
            }
        }
        if moved == 0 && room.animals.len() > 1 {
            return Err(format!("Static cave colony on island {island} site {site}"));
        }
        eprintln!(
            "Cave motion {island}/{site} moved {moved} of {}",
            room.animals.len()
        );
        Ok(focus.unwrap_or(cam.eye + cam.dir() * 2.))
    })
}
