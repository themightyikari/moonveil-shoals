//! A fish keeps its temperament across snapshots. Visits and turns use the
//! simulation clock, so pausing a wallpaper also pauses the behavior.
use super::*;
use SpeciesId::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Disposition {
    pub bold: f32,
    pub curiosity: f32,
    pub pace: f32,
    pub territory: f32,
    pub slot: Vec3,
}
impl Disposition {
    pub fn new(seed: u32) -> Self {
        let draw = |k| hash2(seed as i32, k, 409);
        Self {
            bold: draw(0),
            curiosity: draw(1),
            pace: 0.90 + 0.19 * draw(2),
            territory: 0.61 + 0.52 * draw(3),
            slot: Vec3::new(draw(4), draw(5), draw(6)) * 2. - Vec3::ONE,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum Visit {
    #[default]
    Cruise,
    Shelter,
    Anemone,
    Clean,
    Graze,
    Sift,
    Investigate,
    Play(u32),
    Pass,
}
use Visit::*;

impl Visit {
    pub fn pecks(self) -> bool {
        matches!(self, Graze | Sift)
    }
    pub fn reef(self) -> bool {
        self.pecks() || matches!(self, Shelter | Anemone | Clean)
    }
}

impl Fish {
    /// Species prefer different strata within their allowed depth range.
    /// A regular excursion still takes a fish across its territorial boundary.
    pub(super) fn territory(&self, day: f32) -> ([f32; 3], f32) {
        let mut home = self.home;
        let (level, range) = match self.species {
            Grouper => (0.26 + 0.24 * (1. - day), 0.72),
            Bream => (0.23 + 0.20 * day, 0.93),
            Clown => (0.12 + 0.29 * day, 0.61),
            BlueTang | YellowTang | Idol => (0.18 + 0.38 * day, 0.87),
            Bonito => (0.64, 1.28),
            Shark | Megalodon => (0.39, 1.2),
            Orca | Whale | Manta => (0.59, 1.25),
            Sardine => (0.43 + 0.21 * day, 1.),
        };
        home[1] = lerp(home[1], level, 0.69);
        let radius = lerp(range * self.traits.territory, 1., smoothstep(2., 4., self.len));
        (home, radius)
    }

    pub(super) fn pace(&self, day: f32) -> f32 {
        let night = match self.species {
            Grouper | Shark | Megalodon => 1.12,
            BlueTang | YellowTang | Idol | Clown => 0.64,
            Sardine | Bream => 0.79,
            _ => 0.93,
        };
        let routine = match self.visit {
            Play(_) => 1.28,
            Pass => 1.2,
            Shelter | Anemone => 1. - 0.69 * self.contact,
            Clean => 1. - 0.92 * self.contact,
            Sift | Graze => 1. - 0.83 * self.contact,
            Investigate => 1. - 0.43 * self.contact,
            Cruise => 1.,
        };
        self.traits.pace * lerp(night, 1., day) * routine
    }

    pub(super) fn bank(&self, turn: f32) -> f32 {
        let lift = match self.species {
            Manta => 1.52,
            Whale | Orca => 1.20,
            Shark | Bonito | Megalodon => 1.12,
            Grouper | Bream => 0.82,
            _ => 1.,
        };
        // Roll toward the center of the turn, then level out while hovering.
        let acceleration = (turn * self.speed * 0.23).atan();
        (lift * (0.085 * turn + acceleration) * (1. - 0.53 * self.contact)).clamp(-0.56, 0.56)
    }

    pub(super) fn peck(&self) -> f32 {
        if !self.visit.pecks() || self.contact < 0.1 || self.bite.is_some() || self.burst > 0. {
            return 0.;
        }
        let phase = (self.goal_age * 1.36 * self.traits.pace).fract();
        self.contact * smoothstep(0., 0.21, phase) * smoothstep(0.56, 0.30, phase)
    }

    pub(super) fn approach(&self, mut dir: Vec3) -> Vec3 {
        let side = self.fwd.cross(Vec3::Y);
        let phase = self.goal_age * self.traits.pace;
        match self.visit {
            Play(_) => dir + side * (phase * 2.1).sin() * 0.72 + Vec3::Y * (phase * 2.6).cos() * 0.45,
            Pass => dir,
            _ if self.contact > 0. => {
                // Carry through a feeding station instead of continually
                // reversing to face a point just behind the mouth.
                dir = dir.lerp(self.fwd, self.contact * 0.86);
                if self.visit.pecks() {
                    dir.y = lerp(dir.y, -0.15 - 0.53 * self.peck(), self.contact);
                } else if self.visit == Anemone {
                    dir += self.contact * (side * 0.74 * (phase * 1.8).cos() + Vec3::Y * 0.36 * (phase * 2.4).sin());
                }
                dir
            }
            _ => dir,
        }
    }

    pub(super) fn at_station(&mut self, dt: f32, dist: f32, scale: f32) {
        let dining = self.visit.pecks();
        let paused = self.burst > 0. || self.bite.is_some() || self.state != State::Roaming;
        let contact = if !paused && (self.visit.reef() || self.visit == Investigate) {
            let radius = if dining || self.visit == Clean {
                0.16 + 0.32 * self.shown_len(scale)
            } else {
                1.01 + 0.22 * self.len
            };
            let mut proximity = smoothstep(radius + 0.63, radius, dist);
            if self.visit == Sift {
                proximity *= smoothstep(0.57, 0.11, self.pos.y - self.goal.y);
            }
            proximity
        } else {
            0.
        };
        self.contact = lerp(self.contact, contact, damp(5., dt));
        if self.contact > 0.43 {
            let linger = match self.visit {
                Shelter | Clean => 6.2,
                Anemone => 4.1,
                Investigate => 1.7,
                _ => 2.6,
            };
            self.goal_timer = self.goal_timer.min(linger);
        }
    }
}

impl World {
    pub fn set_hour(&mut self, hour: f32) {
        let hour = hour.rem_euclid(24.);
        self.day_target = smoothstep(5., 8.5, hour) * smoothstep(20.5, 17.5, hour);
        if self.time == 0. {
            self.day = self.day_target;
        }
    }

    /// Select at most one station when a cruising leg finishes. No new fish
    /// are created for an encounter, and hidden fish cannot start one.
    pub(super) fn visit(&self, i: usize) -> Option<(Visit, Vec3, f32)> {
        let f = &self.fish[i];
        if f.visit != Cruise || f.state != State::Roaming || !f.visible(self.density) || f.bite.is_some() || f.burst > 0. {
            return None;
        }
        let roll = |stream| hash2(f.seed as i32, f.leg as i32, stream);
        let beh = &self.species[f.species.index()].beh;
        let (z0,z1)=if self.routes.is_some(){(-425.,18.)}else{beh.z_range};
        let size = f.shown_len(self.fish_scale);
        let p = f.pos;
        let day = self.day;
        let aim = |v: Vec3| {
            if self.routes.is_some() {
                return Vec3::new(v.x.clamp(-17.,19.),v.y.clamp(-6.8,4.5),v.z.clamp(z0,z1));
            }
            let z = v.z.clamp(z0, z1);
            let (cy, hw, hh) = self.frustum(z);
            let limit = (hw * 0.89 - 0.5 * size).max(1.);
            let x = v.x.clamp(-limit, limit);
            let floor = (floor_height(x, z) + 0.18 + 0.26 * size).max(cy - hh * 0.95);
            Vec3::new(x, v.y.max(floor).min((cy + hh * 0.89).min(SURFACE_Y - 0.5 - size * 0.26)), z)
        };
        // A real memory-heavy application can take a long pass by the
        // visible shoal. Keep the target fixed, allowing time to bank away.
        if f.species.whale_class() {
            let shoal = self.routes.as_ref().map_or(&self.shoal, |r| r.shoal(f).0);
            if f.info.mem_mb < WHALE_MB || shoal.count < 3 || roll(1) > 0.78 {
                return None;
            }
            let c = shoal.center;
            let side = if c.x < p.x { -1. } else { 1. };
            let g = aim(c + Vec3::new(side * (4. + 0.5 * f.len), 1.2, -1.6));
            if g.distance(p) > 5. && g.y > -2. && (g - p).normalize_or_zero().dot(f.fwd) > -0.46 {
                return Some((Pass, g, 18.));
            }
            return None;
        }
        if f.len > 3. || f.activity > 0.78 || matches!(f.species, Shark | Manta) {
            return None;
        }
        if f.species == Clown && roll(2) < 0.95 && (self.routes.is_none() || self.anemone.distance_squared(p)<27.) {
            let a = f.traits.slot.x * PI + roll(3) * 1.2;
            return Some((
                Anemone,
                aim(self.anemone + Vec3::new(a.cos(), 0.22 + roll(4) * 0.49, a.sin()) * (0.7 + 0.6 * day)),
                19.,
            ));
        }
        // Approach a rising flag or air bubble from the side, or weave
        // alongside a nearby fish of the same species.
        if roll(5) < 0.52 * f.traits.curiosity * day {
            if let Some(b) = self.bubbles.iter().find(|b| {
                matches!(b.kind, BubbleKind::Flag | BubbleKind::Plain)
                    && b.pop == 0.
                    && b.pos.y < SURFACE_Y - 2.
                    && b.pos.distance_squared(p) < 12.
            }) {
                return Some((Investigate, aim(b.pos + b.vel * 1.7), 4.));
            }
        }
        if roll(6) < (0.16 + 0.37 * f.traits.bold) * day {
            if let Some(o) = self
                .neighbors
                .iter()
                .find(|o| o.id != f.id && o.species == f.species && (1.5..29.).contains(&o.pos.distance_squared(p)))
            {
                return Some((Play(o.id), aim(o.pos + o.fwd * 2.6 + Vec3::Y * (f.traits.slot.z * 0.9)), 5.2));
            }
        }
        let action = match f.species {
            Grouper => Shelter,
            Bream if roll(7) < 0.88 => Sift,
            BlueTang | YellowTang | Idol if roll(7) > day => Shelter,
            BlueTang | YellowTang => Graze,
            Idol => Clean,
            _ => return None,
        };
        if action == Sift {
            if let Some(r) = &self.routes {
                return r.sifting_spot(aim(p + 2.3 * f.fwd), size).map(|g| (Sift, g, 16.));
            }
            let mut g = aim(p + 2.3 * f.fwd - Vec3::Y * 16.);
            g.y = g.y.max(floor_height(g.x, g.z) + size * 0.30);
            if self
                .obstacles
                .iter()
                .all(|o| g.distance_squared(o.pos) > (o.r + 0.6 * size).powi(2))
            {
                return Some((Sift, g, 16.));
            }
            return None;
        }
        // The scenery provides actual rock and coral crowns. Approach
        // from the open side, rejecting inaccessible and offscreen spots.
        let mut best = 100.;
        let mut result = None;
        for o in &self.obstacles {
            if o.pos.z < z0 - o.r || o.pos.z > z1 + o.r || o.r < 0.56 || (action == Clean && !o.coral) {
                continue;
            }
            let mut side = p - o.pos;
            side.y = side.y.clamp(0.38, if action == Shelter { 0.8 } else { 2. });
            let goal = o.pos + side.normalize_or_zero() * (o.r + 0.30 * size + 0.04);
            let g = aim(goal);
            let score = g.distance_squared(p);
            if score < best
                && g.distance_squared(goal) < 0.12
                && self
                    .obstacles
                    .iter()
                    .all(|other| g.distance_squared(other.pos) > (other.r + 0.18 * size).powi(2))
            {
                result = Some((action, g, 18.));
                best = score;
            }
        }
        result
    }
}
