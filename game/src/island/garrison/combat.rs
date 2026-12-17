use super::*;

#[derive(Copy, Clone, PartialEq, Debug)]
pub(super) enum Kind {
    Cut,
    Thrust,
    GuardBreak,
    Pounce,
    Sweep,
    Spit,
    Stone,
    Bolt,
    Curse,
    Flame,
    Wave,
    Feint,
}
use Kind::*;
#[derive(Clone, Copy)]
pub(super) struct Attack {
    pub name: &'static str,
    pub hint: &'static str,
    pub kind: Kind,
    pub wind: f32,
    pub strike: f32,
    pub recovery: f32,
    pub reach: f32,
    pub damage: u32,
    pub travel: f32,
    pub angle: f32,
}
impl Attack {
    pub fn ranged(self) -> bool {
        matches!(self.kind, Spit | Stone | Bolt | Flame | Curse)
    }
    pub(super) fn step(self) -> f32 {
        match self.kind {
            Pounce => 0.24,
            Thrust | Feint => 0.32,
            Spit | Bolt | Stone | Flame => 0.58,
            Curse | Wave => 0.56,
            _ => 0.42,
        }
    }
    fn commit(self) -> f32 {
        match self.kind {
            Feint => 0.72,
            Sweep | Wave => 0.43,
            Curse => 0.38,
            Thrust | Pounce => 0.51,
            _ => 0.54,
        }
    }
    pub fn hits(self, at: Vec3, direction: Vec3) -> bool {
        if at.y.abs() > 1.18 || flat(at).length_squared() > self.reach * self.reach {
            return false;
        }
        flat(at).normalize_or_zero().dot(direction) >= self.angle
    }
}
macro_rules! action {
    ($label:literal, $hint:literal,$kind:ident,$wind:literal,$dur:literal,$rec:literal,$reach:literal,$damage:literal,$dist:literal,$arc:expr) => {
        Attack {
            name: $label,
            hint: $hint,
            kind: $kind,
            wind: $wind,
            strike: $dur,
            recovery: $rec,
            reach: $reach,
            damage: $damage,
            travel: $dist,
            angle: $arc,
        }
    };
}
// Angular acceptance is cos(half arc). A reach includes player radius.
const KITS: [[Attack; 3]; 8] = [
    [
        action!(
            "Slash",
            "Cutlass   /   Step out",
            Cut,
            0.55,
            0.42,
            0.59,
            1.98,
            16,
            0.44,
            0.29
        ),
        action!(
            "Thrust",
            "Raider thrust   /   Sidestep",
            Thrust,
            0.76,
            0.45,
            0.86,
            1.86,
            24,
            2.84,
            0.81
        ),
        action!(
            "Riposte",
            "Raider riposte   /   Roll back",
            GuardBreak,
            0.46,
            0.44,
            0.8,
            2.02,
            23,
            0.62,
            0.34
        ),
    ],
    [
        action!(
            "Claws",
            "Snap   /   Back away",
            Cut,
            0.61,
            0.41,
            0.72,
            2.12,
            17,
            0.36,
            0.44
        ),
        action!(
            "Sting",
            "Tail stab   /   Move sideways",
            Thrust,
            0.8,
            0.54,
            1.,
            1.95,
            27,
            2.28,
            0.75
        ),
        action!(
            "Spit",
            "Venom   /   Leave the line",
            Spit,
            0.82,
            0.46,
            1.13,
            10.8,
            14,
            0.,
            0.
        ),
    ],
    [
        action!(
            "Rake",
            "Claws   /   Dodge away",
            Sweep,
            0.53,
            0.49,
            0.65,
            2.,
            19,
            0.42,
            0.19
        ),
        action!(
            "Pounce",
            "Cat leap   /   Dodge across",
            Pounce,
            0.82,
            0.62,
            1.21,
            1.68,
            29,
            4.47,
            0.62
        ),
        action!(
            "Fangs",
            "Fangs   /   Sidestep",
            Thrust,
            0.42,
            0.38,
            0.82,
            1.69,
            21,
            1.04,
            0.64
        ),
    ],
    [
        action!(
            "Crush",
            "Stone fists   /   Sidestep",
            Cut,
            1.03,
            0.64,
            1.13,
            2.77,
            34,
            0.72,
            0.64
        ),
        action!(
            "Sweep",
            "Boulder sweep   /   Back off",
            Sweep,
            0.82,
            0.76,
            1.02,
            2.94,
            26,
            0.35,
            -0.12
        ),
        action!(
            "Hurl",
            "Incoming rock   /   Move",
            Stone,
            1.21,
            0.69,
            1.5,
            12.,
            25,
            0.,
            0.
        ),
    ],
    [
        action!(
            "Cleave",
            "Reaver cleave   /   Roll back",
            Sweep,
            0.73,
            0.54,
            0.91,
            2.21,
            23,
            0.56,
            0.16
        ),
        action!(
            "Lunge",
            "Bone lunge   /   Sidestep",
            Thrust,
            0.87,
            0.54,
            1.11,
            2.,
            28,
            3.56,
            0.76
        ),
        action!(
            "Parry",
            "Reaver counter   /   Dodge",
            GuardBreak,
            0.5,
            0.43,
            0.93,
            2.14,
            27,
            0.65,
            0.45
        ),
    ],
    [
        action!(
            "Staff",
            "Staff swipe   /   Step back",
            Sweep,
            0.68,
            0.56,
            0.74,
            2.03,
            14,
            0.3,
            0.11
        ),
        action!(
            "Bolt",
            "Grave bolt   /   Sidestep",
            Bolt,
            0.83,
            0.56,
            1.18,
            14.2,
            19,
            0.,
            0.
        ),
        action!(
            "Curse",
            "Curse   /   Leave the seal",
            Curse,
            1.19,
            0.57,
            1.55,
            11.2,
            26,
            0.,
            0.
        ),
    ],
    [
        action!(
            "Smash",
            "Ember slam   /   Sidestep",
            Cut,
            0.92,
            0.65,
            1.12,
            2.55,
            33,
            0.82,
            0.58
        ),
        action!(
            "Flame",
            "Firebolt   /   Find cover",
            Flame,
            0.99,
            0.64,
            1.27,
            13.2,
            25,
            0.,
            0.
        ),
        action!(
            "Stomp",
            "Tremor   /   Leave the ring",
            Wave,
            1.16,
            0.6,
            1.46,
            3.52,
            31,
            0.,
            -1.
        ),
    ],
    [
        action!(
            "Bite",
            "Wolf bite   /   Pull back",
            Cut,
            0.54,
            0.42,
            0.64,
            1.72,
            15,
            0.49,
            0.52
        ),
        action!(
            "Leap",
            "Wolf leap   /   Sidestep",
            Pounce,
            0.74,
            0.58,
            0.94,
            1.6,
            20,
            3.6,
            0.66
        ),
        action!(
            "Feint",
            "Wolf feint   /   Wait to roll",
            Feint,
            0.96,
            0.41,
            0.87,
            1.82,
            19,
            1.54,
            0.6
        ),
    ],
];
pub(super) fn kit(k: usize) -> &'static [Attack; 3] {
    &KITS[k]
}

pub(super) struct Shot {
    pub id: u64,
    pub p: Vec3,
    pub origin: Vec3,
    pub vel: Vec3,
    pub ttl: f32,
    pub kind: Kind,
    pub damage: u32,
    pub radius: f32,
}
impl Shot {
    fn launch(a: Attack, e: &Enemy) -> Self {
        let origin = e.center() + Y * 0.18;
        let aim = e.aim + Y * 0.89;
        let speed = match a.kind {
            Spit => 8.7,
            Stone => 8.2,
            Flame => 9.1,
            _ => 10.5,
        };
        let radius = match a.kind {
            Stone => 0.27,
            Flame => 0.21,
            _ => 0.143,
        };
        let mut vel = (aim - origin).normalize_or_zero() * speed;
        if a.kind == Stone {
            vel.y += origin.distance(aim) / speed * 2.4
        }
        Self {
            id: e.id(),
            p: origin,
            origin,
            vel,
            ttl: (a.reach + 4.) / speed,
            kind: a.kind,
            damage: a.damage,
            radius,
        }
    }
    // Integrate in short segments so neither a retreating player nor a thin
    // shelter wall can be skipped at low frame rates.
    pub fn step(&mut self, dt: f32, c: Camera) -> bool {
        if self.kind == Stone {
            self.vel.y -= 4.8 * dt
        }
        self.ttl -= dt;
        let start = self.p;
        self.p += self.vel * dt;
        if !self.p.is_finite()
            || !construction::swimmable(self.p)
            || sites::blocked(self.p, self.radius)
            || !terrain::safe(self.p)
            || !clearance::swimmable(self.p, self.radius * 0.6)
        {
            self.ttl = 0.;
            return false;
        }
        let u = self.p - start;
        let target = c.eye - Y * 0.67;
        let at =
            start + u * ((target - start).dot(u) / u.length_squared().max(0.000001)).clamp(0., 1.);
        let delta = at - target;
        let hit = flat(delta).length_squared() < (0.32 + self.radius).powi(2)
            && delta.y.abs() < 0.72 + self.radius;
        if hit {
            self.ttl = 0.
        }
        hit
    }
}

impl Enemy {
    pub fn choose_attack(&self, r: f32) -> usize {
        let roll = unit(self.id() ^ self.turn.wrapping_mul(0x54a9));
        match self.kind() {
            0 | 4 => {
                if r > 2.44 {
                    1
                } else if self.guard_lock > 0. && self.turn > 0 {
                    2
                } else {
                    0
                }
            }
            1 => {
                if r > 4.1 {
                    2
                } else if r > 2.12 || roll < 0.28 {
                    1
                } else {
                    0
                }
            }
            2 => {
                if r > 2.70 {
                    1
                } else if roll < 0.52 || self.move_id == 0 {
                    2
                } else {
                    0
                }
            }
            3 => {
                if r > 3.38 {
                    2
                } else if roll < 0.58 || self.move_id == 0 {
                    1
                } else {
                    0
                }
            }
            5 => {
                if r < 2.29 {
                    0
                } else if r < 10.24 && (roll < 0.39 || self.move_id == 1) {
                    2
                } else {
                    1
                }
            }
            6 => {
                if r > 3.36 {
                    1
                } else if self.move_id == 0 || roll < 0.46 {
                    2
                } else {
                    0
                }
            }
            _ => {
                if r > 3.25 {
                    1
                } else if r > 2.07 || roll < 0.34 {
                    2
                } else {
                    0
                }
            }
        }
    }
    pub fn opening(&self) -> Option<usize> {
        if self.hp == 0 || !self.sees || !matches!(self.state, Chase | Guard) || self.left > 0. {
            return None;
        }
        let at = self.last - self.p;
        let r = flat(at).length();
        let i = self.choose_attack(r);
        let a = kit(self.kind())[i];
        if self.forward().dot(flat(at).normalize_or_zero()) < 0.65
            || at.y.abs() > if a.ranged() { 6. } else { 1.08 }
            || r > a.reach + a.travel * 0.79 - 0.13
        {
            return None;
        }
        Some(i)
    }
    pub fn begin(&mut self, index: usize) {
        self.move_id = index;
        self.wait = 0.;
        self.turn += 1;
        self.spent = false;
        self.aim = self.last;
        let a = self.action();
        self.set(Wind, a.wind);
    }
    pub fn walk_combat(
        &mut self,
        dt: f32,
        c: Camera,
        others: &[(u64, Vec3, f32)],
        rounds: &mut Vec<Shot>,
    ) -> u32 {
        let a = self.action();
        if self.state == Wind {
            if self.phase() < a.commit() {
                let lead = if a.kind == Curse || a.kind == Wave {
                    0.
                } else if a.ranged() {
                    0.29
                } else {
                    0.19
                };
                self.aim = self.last + self.velocity * lead;
                self.face(self.aim - self.p, 4.2 * dt);
            }
            if self.left <= 0. {
                self.set(Swing, a.strike);
            }
            return 0;
        }
        let t = self.phase();
        let f = self.forward();
        let lunge = (1. - (2. * t - 0.76).abs()).max(0.) * 2.05;
        self.drive(f * (lunge * a.travel / a.strike), dt, feet(c), others);
        let mut damage = 0;
        if !self.spent && t >= a.step() {
            let d = feet(c) - self.p;
            if a.ranged() && a.kind != Curse {
                self.spent = true;
                rounds.push(Shot::launch(a, self))
            } else {
                let touches = if a.kind == Curse {
                    (feet(c) - self.aim).length() < 1.73
                } else {
                    a.hits(d, f)
                };
                if touches && foragers::visible(self.center(), c.eye) {
                    self.spent = true;
                    self.passed = 0.;
                    damage = a.damage;
                }
                let end = match a.kind {
                    Thrust | Pounce | Feint => 0.84,
                    Sweep => 0.71,
                    _ => a.step() + 0.10,
                };
                if t >= end {
                    self.spent = true
                }
            }
        }
        if self.left <= 0. {
            self.set(
                Recover,
                a.recovery
                    + if self.spent && damage == 0 && self.passed > 0. {
                        0.21
                    } else {
                        0.
                    },
            );
            self.side = -self.side;
        }
        damage
    }
    pub fn struck(&mut self, c: Camera, combo: usize, bonus: u32) -> String {
        let punish = self.state == Recover;
        let heavy = combo >= 2;
        let from = flat(c.eye - self.p).normalize_or_zero();
        let front = self.forward().dot(from) > 0.35;
        let guarded = self.state == Guard && front && !heavy;
        let power = if guarded {
            1
        } else if heavy {
            4 + bonus
        } else if punish {
            3 + bonus
        } else {
            2 + bonus
        };
        self.hp = self.hp.saturating_sub(power);
        let forward = self.forward();
        let slash = match combo { 0 => 0.45, 1 => -0.49, _ => 0. };
        self.impulse = vec3(slash - from.dot(Y.cross(forward)), 0., -from.dot(forward))
            .normalize_or(-Vec3::Z) * if guarded { 0.31 } else if heavy { 1. } else { 0.78 };
        self.hurt = 0.28;
        self.last = feet(c);
        self.sight = 0.;
        self.alert = 5.;
        self.wait = 0.;
        let name = self.post.label();
        if self.hp == 0 {
            self.set(Dead, 1.36);
            return format!("{name} fell    /    Collect spoils");
        }
        let committed =
            self.state == Swing || self.state == Wind && self.phase() > self.action().commit();
        self.strain+=if guarded{0.35}else if heavy {2.35}else if combo==1{1.55}else{1.22};
        let dragon=(8..=10).contains(&self.post.style);
        let broken=self.strain>=if dragon{12.5}else{match self.kind(){3|6=>4.15,4=>2.9,_=>2.25}};
        let breakable = broken || !dragon && (heavy
            || punish
            || !front
            || (!committed && self.poise <= 0. && !matches!(self.kind(), 3 | 6)));
        let action = if guarded && !broken {
            self.guard_lock = 3.5;
            self.begin(2);
            "Parry"
        } else if breakable {
            self.set(Flinch, if broken {0.91}else if heavy || punish { 0.61 } else { 0.28 });
            if broken {self.strain=0.}
            self.poise = if heavy { 1.25 } else { 1.68 };
            self.move_to(-from * if heavy { 0.26 } else { 0.10 });
            if broken{"Guard broken"}else{"Stagger"}
        } else {
            "Brace"
        };
        format!(
            "{name}    /    {action}    /    {} of {} health",
            self.hp,
            self.post.max_hp()
        )
    }
}
