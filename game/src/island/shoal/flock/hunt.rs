//! Hunters commit to a marked individual. Every animal reads the previous
//! tick, including the fish a dolphin is trying to head off. A pass can
//! miss, and fatigue and recovery put the animal back on patrol.
use super::*;
use fauna::Kind::*;

#[derive(Default, Clone, Copy)]
pub(super) struct Drive {
    pub(super) goal: Option<u64>,
    elapsed: f32,
    sense: f32,
    rest: f32,
    mark: Vec3,
    velocity: Vec3,
    breakaway: Vec3,
}

#[derive(Clone, Copy)]
pub(super) struct Wake {
    pub key: u64,
    guardian: Option<u64>,
    pub p: Vec3,
    velocity: Vec3,
    pub length: f32,
    lure: bool,
    ambush: bool,
    hunter: bool,
    goal: Option<u64>,
}

impl Wake {
    pub(super) fn moray(p: Vec3, dir: Vec3, size: f32) -> Self {
        Self {
            key: world::mix(p.x.to_bits() as u64 ^ (p.z.to_bits() as u64) << 32),
            guardian: None,
            p,
            velocity: dir.normalize_or(Vec3::X) * 0.24,
            length: size * 1.63,
            hunter: true,
            lure: false,
            ambush: true,
            goal: None,
        }
    }
    pub fn from(a: &Animal) -> Self {
        Self {
            key: a.key,
            guardian: a.guarding().then_some(a.family),
            p: a.p,
            velocity: a.dir * a.speed,
            length: a.fish.length,
            lure: a.fish.visitor == Some(Angler) && a.drive.goal.is_none() && a.drive.rest <= 0.,
            ambush: false,
            hunter: a.hunter(),
            goal: a.drive.goal,
        }
    }
}

#[derive(Clone, Copy, Default)]
pub(in crate::island::shoal) struct Stroke {
    pub time: f32,
    pub effort: f32,
    pub jaw: f32,
}

impl Animal {
    #[cfg(test)]
    pub(super) fn tracking(&self) -> bool {
        self.drive.goal.is_some()
    }
    pub(super) fn hunter(&self) -> bool {
        match self.fish.visitor {
            Some(kind) => matches!(kind, Seal | Sword | Angler),
            None => matches!(
                self.fish.id,
                SpeciesId::Shark | SpeciesId::Orca | SpeciesId::Megalodon
            ),
        }
    }

    fn quarry(&self, other: &Animal) -> bool {
        if other.fish.visitor.is_some() || other.fish.lagoon_ray || other.fish.dolphin {
            return false;
        }
        matches!(
            other.fish.id,
            SpeciesId::Sardine
                | SpeciesId::Bream
                | SpeciesId::Bonito
                | SpeciesId::BlueTang
                | SpeciesId::Idol
                | SpeciesId::Clown
                | SpeciesId::YellowTang
                | SpeciesId::Grouper
        ) && other.fish.length < (self.fish.length * 0.51).clamp(0.39, 1.47)
    }

    fn reach(&self) -> f32 {
        if self.fish.dolphin {
            22.
        } else {
            match self.fish.visitor {
                Some(Angler) => 1.62,
                Some(Seal) => 12.,
                Some(Sword) => 20.,
                _ => (11. + self.fish.length * 2.6).min(25.),
            }
        }
    }

    fn release(&mut self) {
        let side = self.dir.cross(Vec3::Y).normalize_or_zero();
        self.drive.breakaway = (side * (unit(self.key, 109) - 0.5) * 2.
            + self.dir * 0.46
            + Vec3::Y * if self.p.y > -3.4 { -0.32 } else { 0.32 })
        .normalize_or(self.dir);
        self.drive.rest = 4.3 + unit(self.key, self.drive.goal.unwrap_or(0) ^ 82) * 6.4;
        self.drive.goal = None;
        self.drive.elapsed = 0.;
        self.drive.sense = 0.;
    }

    // Searching is staggered across animals. Dead reckoning keeps a lock
    // between searches and avoids a nearest-neighbour scan for every fish.
    pub(super) fn scan(&mut self, actors: &[Animal], dt: f32, test: impl Fn(Vec3, f32) -> bool) {
        if self.drive.rest > 0. {
            self.drive.rest = (self.drive.rest - dt).max(0.);
            self.drive.elapsed += dt;
            return;
        }
        if self.drive.goal.is_some() {
            self.drive.elapsed += dt;
            self.drive.mark += self.drive.velocity * dt;
            let delta = self.drive.mark - self.p;
            let d = delta.length();
            let passed = d < (self.fish.length * 0.63 + 0.4)
                || (self.drive.elapsed > 0.65
                    && d < self.fish.length * 1.32
                    && self.dir.dot(delta) < 0.);
            if self.drive.elapsed > 8.8
                || passed
                || self.p.distance_squared(self.fish.center) > (self.reach() * 1.4).powi(2)
            {
                self.release();
                return;
            }
        }
        self.drive.sense -= dt;
        if self.drive.sense > 0. {
            return;
        }
        let locked = self.drive.goal;
        self.drive.sense = if locked.is_some() {
            0.094 + 0.041 * unit(self.key, 18)
        } else {
            0.38 + 0.29 * unit(self.key, 13)
        };
        let range = self.reach() * if locked.is_some() { 1.43 } else { 1. };
        let mut score = f32::INFINITY;
        let mut target = None;
        for other in actors {
            if locked.is_some_and(|id| id != other.key) || !self.quarry(other) {
                continue;
            }
            let offset = other.p - self.p;
            let d2 = offset.length_squared();
            if d2 > range * range || d2 < 0.0001 {
                continue;
            }
            let d = d2.sqrt();
            let cosine = self.dir.dot(offset) / d;
            if locked.is_none()
                && (cosine < -0.54 || d < self.fish.length * 0.73 || offset.y.abs() > 8.)
            {
                continue;
            }
            let bait = if other.fish.id == SpeciesId::Sardine {
                0.78
            } else {
                1.
            };
            // A shared family tie-break favours one bait ball for the pod.
            let prior = if self.recall.recent_prey == other.key {
                0.66
            } else {
                1.
            };
            let priority = prior
                * d
                * (1.26 - 0.49 * cosine)
                * bait
                * (0.83 + 0.22 * unit(self.family, other.family));
            if priority < score {
                score = priority;
                target = Some(other)
            }
            if locked.is_some() {
                break;
            }
        }
        if let Some(fish) = target {
            // Break line of sight across a wall. The integrator also checks
            // the full body envelope on every actual movement.
            let d = self.p.distance(fish.p);
            let slices = (d / 1.67).ceil().min(14.) as i32;
            let visible =
                (1..slices).all(|k| test(self.p.lerp(fish.p, k as f32 / slices as f32), 0.16));
            if visible {
                self.drive.mark = fish.p;
                self.drive.velocity = fish.dir * fish.speed;
                self.drive.goal = Some(fish.key);
                if locked.is_none() {
                    self.drive.elapsed = 0.;
                    self.drive.sense = 0.085;
                }
                return;
            }
        }
        if locked.is_some() {
            self.release()
        }
    }

    // Cut across moving prey instead of following its tail. Pod members to
    // either side fan out to turn the shoal, then converge on the last leg.
    pub(super) fn chase(&mut self, kin: &[Animal], steer: &mut Vec3, target: &mut f32, dt: f32) {
        self.stroke.jaw *= (-dt * 5.2).exp();
        if self.drive.goal.is_none() {
            if self.drive.rest > 0. {
                let brake = (1. - self.drive.elapsed / 1.85).max(0.);
                *steer += self.drive.breakaway * (brake * 4.3);
                *target *= 0.76 + 0.48 * brake;
            }
            return;
        }
        let s = self.fish;
        let angler = s.visitor == Some(Angler);
        let peak = if s.dolphin {
            5.55
        } else if angler {
            1.47
        } else if s.visitor == Some(Sword) {
            6.32
        } else if s.visitor == Some(Seal) {
            3.65
        } else {
            (self.rate * 2.34).clamp(3.95, 5.85)
        };
        let delta = self.drive.mark - self.p;
        let d = delta.length();
        let closing = (self.dir.dot(delta) / d.max(0.001)).max(0.);
        let attack = (1. - ((d - s.length * 0.92) / (self.reach() * 0.63)).clamp(0., 1.)).sqrt();
        let lead = (d / peak).min(1.54) * (0.68 + 0.21 * attack);
        let mut aim = delta + self.drive.velocity * lead;
        if self.drive.goal == Some(self.recall.recent_prey) {
            let cut = self.dir.cross(Vec3::Y).normalize_or_zero();
            aim += cut * self.recall.lead * d.min(6.) * 0.27;
        }
        let mut lateral = Vec3::ZERO;
        if s.dolphin {
            if let Some(index) = kin.iter().position(|v| v.key == self.key) {
                let side = match index % 3 {
                    1 => 1.,
                    2 => -1.,
                    _ => 0.,
                };
                let width = ((d - 2.4) * 0.57).clamp(0., 3.92);
                let across = (self.drive.velocity + delta * 0.38)
                    .cross(Vec3::Y)
                    .normalize_or_zero();
                aim += across * width * side;
                aim.y -= width * 0.25 * (1. - side.abs());
                for a in kin {
                    let offset = self.p - a.p;
                    if a.key != self.key {
                        lateral += offset.normalize_or_zero()
                            * (1. - offset.length() / (1.54 * s.length)).max(0.)
                    }
                }
            }
        }
        let intent = aim.normalize_or_zero();
        *steer = (*steer * 0.47) + intent * 4.7 + lateral * 5.8;
        let power = (0.43 + 0.57 * attack) * (0.34 + 0.66 * closing);
        *target = if angler && d > 1.3 {
            0.22
        } else {
            peak * power
        };
        let bite =
            (1. - ((d - 0.57 * s.length) / (0.54 * s.length + 0.46)).clamp(0., 1.)) * closing;
        self.stroke.jaw = self.stroke.jaw.max(bite * if angler { 0.84 } else { 0.67 });
    }

    // A passing whale gently displaces a school. An approaching predator
    // triggers a lateral split, then a decaying escape after it has passed.
    pub(super) fn evade(&mut self, wakes: &[Wake], dt: f32) -> (Vec3, Vec3) {
        let mut alarm = Vec3::ZERO;
        let mut space = Vec3::ZERO;
        for w in wakes {
            let delta = self.p - w.p;
            let distance2 = delta.length_squared();
            if distance2 > (8.4 + w.length + self.fish.length).powi(2) || self.key == w.key {
                continue;
            }
            let d = distance2.max(0.0001).sqrt();
            let u = delta / d;
            if w.lure && d > 1.18 && d < 4.1 && self.fish.length < 0.47 && !self.hunter() {
                // Small curious fish veer towards a dangling lure. The attraction
                // ends when the angler thrusts forward, or the shoal flees.
                let lure = if self.recall.foe == w.key {
                    1. - 2.6 * self.recall.threat
                } else {
                    1.
                };
                space -= u * (0.083 * lure * (1. - self.startle.length()).max(0.));
            }
            if w.guardian == Some(self.family) {
                continue;
            }
            let challenged = w.guardian.is_some() && self.fish.length < 0.8;
            let clearance =
                0.66 * (w.length + self.fish.length) + if challenged { 0.67 } else { 0.22 };
            let relative = w.velocity - self.dir * self.speed;
            let closest = delta
                - relative
                    * (relative.dot(delta) / relative.length_squared().max(0.08)).clamp(0., 0.42);
            if closest.length_squared() < clearance * clearance {
                let away = (closest + u * 0.21).normalize_or(u);
                space += away * (1. - closest.length() / clearance).powi(2);
            }
            if !w.hunter || self.fish.length > w.length * 0.83 || self.hunter() {
                continue;
            }
            let closing = w.velocity.normalize_or_zero().dot(u).max(0.);
            let hunted = w.goal == Some(self.key);
            let range = if w.ambush {
                0.79 + closing * 1.52
            } else if w.length < 1. {
                1.12
            } else {
                3.25 + w.length * 0.71 + 2.4 * closing + if hunted { 1.24 } else { 0. }
            };
            let recognition = if self.recall.foe == w.key { 0.53 } else { 0.11 };
            let range = range * (1. + recognition * self.recall.threat);
            if d >= range {
                continue;
            }
            let cross = w.velocity.cross(Vec3::Y).normalize_or_zero();
            let split = (cross.dot(delta) + 0.27 * (unit(self.key, 21) - 0.5)).signum();
            let dodge = cross * split + Vec3::Y * (unit(self.key, 22) * 1.7 - 0.85);
            let panic = (1. - d / range) * (0.67 + 0.5 * closing);
            alarm += (u + dodge * (0.33 + closing * 0.76)) * panic;
        }
        self.startle *= (-dt * 1.79).exp();
        if alarm.length_squared() > self.startle.length_squared() {
            self.startle = alarm.clamp_length_max(1.);
        }
        (self.startle, space)
    }
}

impl Animal {
    // Daily movements are asynchronous between animals. Breathing mammals
    // ascend to the wave guard before sounding. Slow feeders stay near the
    // seabed to graze, then travel to a second patch.
    pub(super) fn habitat(&self, t: f32, goal: &mut Vec3) -> f32 {
        let s = self.fish;
        let Some(kind) = s.visitor else {
            if s.dolphin {
                let pulse = (t * 0.48 + self.phase * 0.14 + unit(self.family, 37) * 6.28).sin();
                goal.y = (goal.y + 2.12 * pulse).min(-0.84 - Self::radius(&s));
                return (0.89 + 0.19 * pulse).max(0.6);
            }
            if s.lagoon_ray {
                goal.y = s.center.y + (t * 0.49 + self.phase).sin() * 0.48;
                return 0.84 + 0.18 * (t * 0.7 + self.phase).cos();
            }
            return 1.;
        };
        let surface = -0.91 - Self::radius(&s);
        let pulse =
            |period: f32| 0.5 + 0.5 * (t * (std::f32::consts::TAU / period) + self.phase).sin();
        let home = s.center;
        match kind {
            Angler => {
                *goal = home.lerp(*goal, 0.26);
                goal.y = home.y + 0.41 * (t * 0.5 + self.phase).sin();
                0.25 + 0.76 * pulse(9.7).powi(4)
            }
            Otter => {
                let dive = pulse(21.).powi(2);
                goal.y = surface - 4.5 * dive;
                *goal = goal.lerp(home.with_y(goal.y), 0.38);
                0.31 + 0.88 * dive + 0.18 * pulse(3.2)
            }
            Seal => {
                let breathe = pulse(32.).powi(3);
                goal.y = home.y - 1.7 + (surface - home.y + 1.7) * breathe;
                0.63 + 0.79 * pulse(7.9)
            }
            Sperm => {
                let climb = pulse(94.);
                goal.y = home.y + (surface - home.y) * climb;
                0.75 + 0.36 * pulse(16.3)
            }
            Sword => {
                goal.y = home.y + 4.1 * (t * 0.24 + self.phase).sin();
                0.83 + 0.24 * pulse(11.)
            }
            Leatherback => {
                goal.y = home.y + (surface - home.y) * pulse(47.) - 2.6 * pulse(16.);
                0.53 + 0.67 * pulse(6.4)
            }
            Green | Hawksbill => {
                let browse = pulse(13.1);
                let breathe = pulse(48.).powi(4);
                let level = home.y - 2.57 * browse;
                goal.y = level + (surface - level) * breathe;
                0.37 + 0.61 * (1. - browse) + 0.41 * breathe
            }
        }
    }

    pub(super) fn actuate(&mut self, dt: f32) {
        let work = (self.speed / self.rate.max(0.12)).clamp(0.15, 2.7);
        let desired = (0.63 * (work - 0.26)).clamp(0.03, 1.);
        self.stroke.effort += (desired - self.stroke.effort) * (1. - (-dt * 4.7).exp());
        self.stroke.time += dt * (0.44 + work * 0.56);
    }
}

fn point_camera(mut cam: Camera, a: &Animal, prey: Option<&Animal>) -> Option<Camera> {
    let prey = prey.map(|b| b.p).unwrap_or(a.p + a.dir * a.fish.length);
    let focus = a.p.lerp(prey, 0.38) + a.dir * 0.42;
    let reach = ((a.fish.length + a.p.distance(prey)) * 0.85 + 2.1).clamp(5.2, 19.);
    let across = (prey - a.p)
        .cross(Vec3::Y)
        .normalize_or(a.dir.cross(Vec3::Y).normalize_or(Vec3::X));
    for (side, rise, lag) in [
        (1., 0.15, -0.25),
        (-1., 0.19, -0.22),
        (1., -0.32, 0.13),
        (-1., 0.62, -0.1),
        (1., 1.4, -0.46),
        (-1., -0.37, 0.82),
    ] {
        let offset = (across * side + Vec3::Y * rise + a.dir * lag).normalize_or(across);
        let eye = focus + reach * offset;
        if !free(eye, 0.64)
            || ![a.p, prey, focus]
                .iter()
                .all(|p| (1..10).all(|k| free(eye.lerp(*p, k as f32 / 10.), 0.12)))
        {
            continue;
        }
        cam.look(eye, focus);
        cam.fov = 65.;
        if world::can_swim(cam, &[]) {
            return Some(cam);
        }
    }
    None
}

impl Flock {
    pub(in crate::island) fn pursuit(&self, cam: Camera, dolphin: bool) -> Option<Camera> {
        let mut choices = vec![];
        for a in &self.active {
            if a.fish.dolphin != dolphin
                || (!dolphin && !matches!(a.fish.id, SpeciesId::Shark | SpeciesId::Megalodon))
            {
                continue;
            }
            let locked = a
                .drive
                .goal
                .and_then(|k| self.active.iter().find(|b| b.key == k));
            let nearby = locked.or_else(|| {
                self.active
                    .iter()
                    .filter(|b| a.quarry(b) && b.p.distance_squared(a.p) < a.reach() * a.reach())
                    .min_by_key(|b| (a.p.distance_squared(b.p) * 100.) as i32)
            });
            let priority = if locked.is_some() {
                0
            } else if nearby.is_some() {
                1
            } else {
                2
            };
            // Prefer approaching across the diver's field of view over a
            // near miss that will be over before the scenery streams in.
            let framing = nearby.map_or(0., |b| {
                let delta = b.p - a.p;
                let ahead = delta.normalize_or_zero().dot(a.dir);
                let comfort = (delta.length() - 7.8).abs();
                let out_of_plane = delta.y.abs();
                2.8 * comfort + 4.1 * out_of_plane + 14. * (1. - ahead) + a.drive.elapsed * 1.6
            });
            let score = cam.eye.distance(a.p) * 0.36 + framing;
            choices.push((priority, score, a, nearby));
        }
        choices.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.total_cmp(&b.1)));
        for (_, _, a, nearby) in choices {
            if let Some(view) = point_camera(cam, a, nearby).or_else(|| point_camera(cam, a, None))
            {
                if std::env::var_os("MOONVEIL_HUNT_LOG").is_some() {
                    eprintln!(
                        "Hunt camera {} {:?} {:?} {} {} chase {}",
                        if dolphin { "dolphin" } else { "shark" },
                        view.eye,
                        view.eye + view.dir() * 10.,
                        view.fov,
                        view.t,
                        a.drive.goal.is_some()
                    );
                }
                return Some(view);
            }
        }
        None
    }
    pub(super) fn trace_hunts(&self, cam: Camera, elapsed: f32) {
        static LOG: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if !*LOG.get_or_init(|| std::env::var_os("MOONVEIL_HUNT_LOG").is_some()) {
            return;
        }
        if elapsed > 0. && elapsed < 0.1 && (cam.t * 2.).floor() == ((cam.t - elapsed) * 2.).floor()
        {
            return;
        }
        self.trace_nursery(cam);
        let scattering = self
            .active
            .iter()
            .filter(|a| a.startle.length_squared() > 0.08)
            .count();
        for a in self
            .active
            .iter()
            .filter(|a| a.drive.goal.is_some() && a.p.distance_squared(cam.eye) < 45. * 45.)
        {
            let kind = if a.fish.dolphin {
                "dolphin".to_string()
            } else if let Some(v) = a.fish.visitor {
                format!("{:?}", v)
            } else {
                format!("{:?}", a.fish.id)
            };
            eprintln!("Hunt {kind} t {:.2} id {} prey {} pos {:?} aim {:?} gap {:.2} speed {:.2} jaw {:.2} fleeing {scattering}",cam.t,a.key,a.drive.goal.unwrap_or(0),a.p,a.drive.mark,a.p.distance(a.drive.mark),a.speed,a.stroke.jaw);
        }
    }
}
