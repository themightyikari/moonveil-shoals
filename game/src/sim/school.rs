//! One compact visible-neighbor list per simulation step. The school
//! changes shape around its moving centroid, keeping each member's place
//! stable when a process appears, disappears or changes rank.
use super::*;

pub(super) struct Neighbor {
    pub id: u32,
    pub species: SpeciesId,
    pub pos: Vec3,
    pub fwd: Vec3,
    pub len: f32,
    pub shown_len: f32,
    pub school: bool,
    pub predator: bool,
    pub heavy: bool,
}

#[derive(Default)]
pub(super) struct Shoal {
    pub center: Vec3,
    pub count: usize,
    heading: f32,
    forward: Vec3,
    scale: f32,
    shape: Vec3,
    clock: f32,
    split: f32,
    alarm: f32,
    away: Vec3,
    regroup: f32,
}

impl World {
    pub(super) fn sample_neighbors(&mut self, dt: f32) {
        self.neighbors.clear();
        let s = &mut self.shoal;
        s.count = 0;
        s.center = Vec3::ZERO;
        for f in &self.fish {
            if f.state == State::Leaving || !f.visible(self.density) {
                continue;
            }
            if f.school && f.state == State::Roaming {
                s.count += 1;
                s.center += f.pos;
            }
            self.neighbors.push(Neighbor {
                id: f.id,
                species: f.species,
                pos: f.pos,
                fwd: f.fwd,
                len: f.len,
                shown_len: f.shown_len(self.fish_scale),
                school: f.school,
                predator: self.species[f.species.index()].beh.predator,
                heavy: f.species.whale_class() && f.info.mem_mb >= WHALE_MB,
            });
        }
        if s.count > 0 {
            s.center /= s.count as f32;
        }
        if let Some(r)=&mut self.routes {
            r.step(dt,self.day,&self.fish,self.density,&self.neighbors,&mut self.rng);
            return;
        }
        if self.school_timer <= 0. || (s.count > 0 && self.school_goal.distance_squared(s.center) < 3.2) {
            self.school_goal = self.pick_goal(SpeciesId::Sardine.index(), 2.5, None, None);
            self.school_timer = self.rng.range(9., 18.);
        }
        self.shoal.update(dt, self.school_goal, self.day, &self.neighbors);
    }
}

impl Shoal {
    pub(super) fn update(&mut self, dt: f32, goal: Vec3, day: f32, neighbors: &[Neighbor]) {
        if self.count == 0 {
            self.alarm = 0.;
            self.split = 0.;
            self.regroup = 0.;
            self.away = Vec3::ZERO;
            return;
        }
        self.clock = (self.clock + dt) % 54.;
        // Blend between a broad shoal, a narrow stream and a crescent.
        let blend = smoothstep(10., 18., self.clock % 18.);
        self.shape = match (self.clock / 18.) as u32 {
            0 => Vec3::X.lerp(Vec3::Y, blend),
            1 => Vec3::Y.lerp(Vec3::Z, blend),
            _ => Vec3::Z.lerp(Vec3::X, blend),
        };
        self.scale = lerp(
            self.scale,
            (self.count as f32 * 0.022 + 0.30).cbrt() * (0.83 + 0.17 * day),
            damp(1.1, dt),
        );
        let dir = goal - self.center;
        let change = wrap_angle(dir.z.atan2(dir.x) - self.heading);
        self.heading = wrap_angle(self.heading + change.clamp(-1.3 * dt, 1.3 * dt));
        let (z, x) = self.heading.sin_cos();
        self.forward = Vec3::new(x, 0., z);

        // A predator approaching head-on is noticed before it reaches the
        // shoal. A high-RAM whale parts the water with a gentler response.
        let mut alarm = 0.;
        let mut away = Vec3::ZERO;
        for o in neighbors {
            if !o.predator && !o.heavy {
                continue;
            }
            let lead = o.pos + o.fwd * (0.32 * o.len + 0.45);
            let d = self.center - lead;
            let range = 3.9 + 0.70 * o.len;
            let r2 = d.length_squared();
            if r2 >= range * range {
                continue;
            }
            let r = r2.sqrt();
            let toward = o.fwd.dot(d) / r.max(0.001);
            let threat =
                smoothstep(range, 1.0, r) * (0.62 + 0.38 * smoothstep(-0.6, 0.3, toward)) * if o.predator { 1. } else { 0.54 };
            if threat > alarm {
                alarm = threat;
                away = d / r.max(0.001);
            }
        }
        self.away = self.away.lerp(away, damp(2.8, dt));
        self.alarm = lerp(self.alarm, alarm, damp(if alarm > self.alarm { 3.6 } else { 0.74 }, dt));
        // Stay parted while the attacker clears the school. Close the gap
        // gradually and briefly increase cohesion to catch stragglers.
        self.split = lerp(
            self.split,
            smoothstep(0.1, 0.62, self.alarm),
            damp(if alarm > 0.12 { 2.4 } else { 0.78 }, dt),
        );
        self.regroup = lerp(self.regroup, self.split, damp(0.37, dt));
    }

    pub fn steer(&self, f: &Fish, goal: Vec3) -> (Vec3, f32) {
        let dir = goal - self.center;
        if self.count < 2 {
            return ((goal - f.pos).normalize_or_zero(), 1.);
        }
        let p = f.traits.slot;
        let lateral = self.forward.cross(Vec3::Y);
        let broad = Vec3::new(1.86 * p.x, 1.15 * p.y, 1.49 * p.z);
        let stream = Vec3::new(3.35 * p.x, 0.70 * p.y, 0.74 * p.z);
        let arc = Vec3::new(0.76 * p.x + 0.5 - 1.65 * p.z * p.z, 1.23 * p.y, 2.17 * p.z);
        let shape = (broad * self.shape.x + stream * self.shape.y + arc * self.shape.z) * self.scale;
        let offset = self.forward * shape.x + Vec3::Y * shape.y + lateral * shape.z;
        // Stable port/starboard membership prevents lane switching as the
        // attacker moves. Give the two streams some vertical clearance too.
        let gap = (lateral * 2.55 + Vec3::Y * 1.13) * self.split * p.z.signum();
        let error = self.center + offset + gap - f.pos;
        let reunite = (self.regroup - self.split).max(0.);
        let forward = dir.normalize_or_zero();
        let course =
            forward * 0.93 + error.clamp_length_max(4.) * (0.69 + 0.65 * reunite) + self.away * (1.4 * self.alarm) + gap * 0.38;
        let catch_up = (0.38 * error.dot(forward) + 0.27 * (error.length() - 0.7)).clamp(-0.19, 1.8);
        let speed = 1.28 + catch_up + 1.5 * self.alarm + reunite;
        (course, speed)
    }
    pub fn cohesion(&self) -> f32 {
        0.36 + 0.47 * (self.regroup - self.split).max(0.) - 0.28 * self.split
    }
}
