//! Telegraph, contact and recovery refer to the same move clock as the legs.
//! A hunter sees positions, never player inputs, stamina or queued attacks.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Attack {
    Bite,
    Sweep,
    Bound,
}
impl Attack {
    pub(super) fn windup(self) -> f32 {
        match self {
            Self::Bite => 0.64,
            Self::Sweep => 0.49,
            Self::Bound => 0.83,
        }
    }
    pub(super) fn duration(self) -> f32 {
        match self {
            Self::Bite => 0.34,
            Self::Sweep => 0.31,
            Self::Bound => 0.46,
        }
    }
    fn settle(self) -> f32 {
        match self {
            Self::Bite => 0.35,
            Self::Sweep => 0.32,
            Self::Bound => 0.42,
        }
    }
    pub(super) fn recovery(self, connected: bool) -> f32 {
        let base = match self {
            Self::Bite => 0.55,
            Self::Sweep => 0.39,
            Self::Bound => 0.70,
        };
        base + if connected { 0. } else { 0.45 }
    }
    pub(super) fn damage(self, cave: bool) -> u32 {
        let damage = match self {
            Self::Bite => 23,
            Self::Sweep => 18,
            Self::Bound => 30,
        };
        damage + if cave { 4 } else { 0 }
    }
    pub(super) fn warning(self) -> &'static str {
        match self {
            Self::Bite => "Venomfang bite   /   Sidestep",
            Self::Sweep => "Venomfang sweep   /   Roll back",
            Self::Bound => "Venomfang leap   /   Roll sideways",
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Pursuit {
    pub attack: Attack,
    pub side: f32,
    pub velocity: Vec3,
    pub recoil: Vec3,
    pub resolve: f32,
    pub guard: f32,
    pub flank_delay: f32,
    pub misses: u8,
    pub obstructed: bool,
    pub stride: Vec3,
    observed: Option<Vec3>,
}
impl Pursuit {
    pub fn new(id: u64) -> Self {
        Self {
            attack: Attack::Bite,
            side: if id & 1 == 0 { 1. } else { -1. },
            velocity: Vec3::ZERO,
            recoil: Vec3::ZERO,
            resolve: 0.,
            guard: 0.,
            flank_delay: 0.,
            misses: 0,
            obstructed: false,
            stride: Vec3::Z,
            observed: None,
        }
    }
    pub fn sense(&mut self, feet: Vec3, dt: f32, seen: bool) {
        self.resolve = (self.resolve - dt).max(0.);
        self.guard = (self.guard - dt).max(0.);
        self.flank_delay = (self.flank_delay - dt).max(0.);
        let p = flat(feet);
        if let Some(last) = self.observed.filter(|_| seen) {
            let v = (p - last) / dt;
            if v.length_squared() < 13. * 13. {
                self.velocity = self
                    .velocity
                    .lerp(v.clamp_length_max(5.), 1. - (-10. * dt).exp());
            } else {
                self.velocity = Vec3::ZERO;
            }
        } else {
            self.velocity = Vec3::ZERO;
        }
        self.observed = seen.then_some(p);
    }
    pub fn choose(&self, range: f32, target: Vec3) -> Option<Attack> {
        let away = self.velocity.dot(target);
        let cross = self.velocity.dot(Y.cross(target)).abs();
        if away > 1.20 && range < 4.35 {
            Some(Attack::Bound)
        } else if range < 2.06 && (self.attack != Attack::Sweep || cross > 1.1) {
            Some(Attack::Sweep)
        } else if range < 3.72 {
            Some(Attack::Bite)
        } else if range < 5.55 && self.misses > 0 {
            Some(Attack::Bound)
        } else {
            None
        }
    }
}

impl Hunter {
    pub(super) fn begin(&mut self, attack: Attack, delta: Vec3) {
        self.plan.attack = attack;
        let side = self.plan.velocity.dot(Y.cross(heading(self.yaw)));
        if side.abs() > 0.25 {
            self.plan.side = side.signum()
        }
        self.spent = false;
        self.plan.obstructed = false;
        self.enter(Mode::Rear, attack.windup());
        self.aim(delta, 0.);
    }
    pub(super) fn aim(&mut self, delta: Vec3, dt: f32) {
        let a = self.plan.attack;
        if self.left <= a.settle() {
            return;
        }
        let dir = flat(delta).normalize_or_zero();
        // Predict the gap at contact from the time left. The last 320–420 ms
        // never track the player, even when a dodge changes direction.
        let lead = if a == Attack::Bound {
            let v = self.plan.velocity;
            let away = dir * dir.dot(v).max(0.);
            away * (self.left + a.duration()) + (v - away).clamp_length_max(1.3) * 0.40
        } else if a == Attack::Bite {
            self.plan.velocity.clamp_length_max(1.5) * 0.29
        } else {
            Vec3::ZERO
        };
        let to = flat(delta) + lead;
        self.face(to, 5.1 * dt);
        let reach = match a {
            Attack::Sweep => 0.49,
            Attack::Bite => 3.33,
            Attack::Bound => 6.65,
        };
        self.distance = (to.length() - 0.69).clamp(0.10, reach);
    }
    pub(super) fn advance_attack(&self, before: f32) -> f32 {
        if self.spent || self.plan.obstructed {
            return 0.;
        }
        let duration = self.plan.attack.duration();
        self.distance * (ease(1. - self.left / duration) - ease(1. - before / duration))
    }
    pub(super) fn contact_shape(&self, feet: Vec3) -> bool {
        let attack = self.plan.attack;
        let phase = 1. - self.left / attack.duration();
        let delta = feet - self.p;
        if delta.y.abs() >= 1.24 {
            return false;
        }
        if attack != Attack::Sweep {
            let start = if attack == Attack::Bound { 0.48 } else { 0.22 };
            return phase >= start && self.in_lane(feet);
        }
        // One foreleg sweeps across a fan from the raised side. Test a
        // moving segment, not the whole disk surrounding the hunter.
        if !(0.15..=0.90).contains(&phase) {
            return false;
        }
        let swing = self.sweep_angle();
        let forward = heading(self.yaw + swing);
        let arm = flat(delta);
        let t = arm.dot(forward).clamp(0.27, 1.39);
        arm.distance_squared(forward * t) < 0.46 * 0.46
    }
    pub(super) fn sweep_angle(&self) -> f32 {
        let t = 1. - self.left / Attack::Sweep.duration();
        self.plan.side * (0.98 - 1.95 * ease((t - 0.10) / 0.78))
    }
    pub(super) fn recoil(&mut self, from: Vec3, heavy: bool, punish: bool) -> bool {
        // A light strike can stop a windup but cannot repeatedly reset it.
        // Heavy contact and a well-timed hit during recovery always break it.
        let committed = self.mode == Mode::Pounce
            || self.mode == Mode::Rear && self.left <= self.plan.attack.settle();
        let stagger = heavy || punish || !committed && self.plan.resolve <= 0.;
        if stagger {
            self.plan.recoil = flat(self.p - from).normalize_or(-heading(self.yaw))
                * if heavy || punish { 3.25 } else { 1.96 };
            self.plan.resolve = 1.22;
            self.enter(Mode::Stagger, if heavy || punish { 0.54 } else { 0.24 });
        }
        stagger
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Compare the old gap-only lunge against a measured retreat. No terrain,
    // input prediction or player invulnerability is involved in this trial.
    fn pursuit_trial(hz: i32, backpedal: f32, evade: bool) -> (bool, bool) {
        let dt = 1. / hz as f32;
        let mut h = Hunter::new(ID, Vec3::ZERO, Y, false);
        h.yaw = 0.;
        let start = Vec3::Z * 2.25;
        for k in -hz / 2..=0 {
            h.plan
                .sense(start + Vec3::Z * backpedal * k as f32 * dt, dt, true);
        }
        let a = h.plan.choose(2.25, Vec3::Z).unwrap();
        let target = |t: f32| {
            start
                + Vec3::Z * backpedal * t
                + if evade {
                    Vec3::X * (t - 0.51).max(0.) * 4.8
                } else {
                    Vec3::ZERO
                }
        };
        h.begin(a, start);
        let mut t = 0.;
        let mut fixed = false;
        while h.left > 0. {
            t += dt;
            h.left = (h.left - dt).max(0.);
            let yaw = h.yaw;
            h.plan.sense(target(t), dt, true);
            h.aim(target(t), dt);
            if h.left <= a.settle() {
                assert_eq!(h.yaw, yaw);
                fixed = true;
            }
        }
        assert!(fixed);
        h.enter(Mode::Pounce, a.duration());
        let mut contact = false;
        while h.left > 0. {
            let previous = h.left;
            t += dt;
            h.left = (h.left - dt).max(0.);
            h.p += heading(h.yaw) * h.advance_attack(previous);
            contact |= h.contact_shape(target(t));
        }
        let mut legacy = Hunter::new(ID, Vec3::ZERO, Y, false);
        legacy.yaw = 0.;
        let mut original = false;
        // Shoals 37 updated the gap until 36% of a 790 ms tell.
        let travel = (2.25 + 0.79 * 0.36 * backpedal - 0.59).clamp(0.36, 3.32);
        for k in 1..=(0.38 / dt).ceil() as i32 {
            let now = (dt * k as f32).min(0.38);
            legacy.p = Vec3::Z * travel * ease(now / 0.38);
            original |= legacy.in_lane(target(now + 0.79));
        }
        (original, contact)
    }
    #[test]
    fn venomfang_predicts_a_retreat_but_a_late_side_roll_still_works() {
        for hz in [30, 60, 120] {
            let idle = pursuit_trial(hz, 0., false);
            let retreat = pursuit_trial(hz, 3.7, false);
            let escape = pursuit_trial(hz, 3.7, true);
            eprintln!("VENOMFANG {hz}Hz (legacy,new) stationary {idle:?}, retreat {retreat:?}, evade {escape:?}");
            assert_eq!(idle, (true, true));
            assert_eq!(retreat, (false, true));
            assert_eq!(escape, (false, false));
        }
    }
    #[test]
    fn venomfang_close_sweep_is_directional_and_can_be_outspaced() {
        let mut h = Hunter::new(ID, Vec3::ZERO, Y, false);
        h.yaw = 0.;
        let a = h.plan.choose(1.51, Vec3::Z).unwrap();
        assert_eq!(a, Attack::Sweep);
        h.begin(a, Vec3::Z * 1.51);
        h.enter(Mode::Pounce, a.duration() * 0.51);
        assert!(h.contact_shape(Vec3::Z * 1.36));
        assert!(!h.contact_shape(-Vec3::Z));
        assert!(!h.contact_shape(Vec3::Z * 2.1));
        h.left = a.duration();
        assert!(!h.contact_shape(Vec3::Z));
        assert!(a.recovery(false) > a.recovery(true));
    }
    #[test]
    fn venomfang_stagger_resists_light_spam_but_a_finisher_breaks_commitment() {
        let mut h = Hunter::new(ID, Vec3::ZERO, Y, false);
        h.begin(Attack::Bite, Vec3::Z * 2.25);
        assert!(h.recoil(Vec3::Z, false, false));
        h.begin(Attack::Sweep, Vec3::Z);
        assert!(!h.recoil(Vec3::Z, false, false));
        h.plan.resolve = 0.;
        h.left = 0.12;
        assert!(!h.recoil(Vec3::Z, false, false));
        assert_eq!(h.mode, Mode::Rear);
        assert!(h.recoil(Vec3::Z, true, false));
        assert_eq!(h.mode, Mode::Stagger);
    }
}
