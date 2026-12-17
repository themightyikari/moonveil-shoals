//! Two axe cuts through the full stem, two through each section, then
//! independent pickups. No inventory credit is created by hits or physics.
use super::*;

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Harvest {
    stem: u8,
    cuts: [u8; 2],
    taken: u8,
    edge: bool,
    old: bool,
    // Transient chip origin. The age of a cut is cosmetic.
    pub(super) wound: Option<Vec3>,
}

impl Harvest {
    pub(super) fn encode(self) -> Value {
        json!([self.stem, self.cuts, self.taken, self.edge, self.old])
    }
    pub(super) fn decode(v: &Value) -> Self {
        if v.is_null() {
            // In Shoals 32 the initial yield had already been awarded on
            // felling. Only the small recovery bonus remained by the stump.
            return Self {
                stem: 2,
                cuts: [2, 2],
                taken: 2,
                old: true,
                ..Default::default()
            };
        }
        let hits = |n: &Value| n.as_u64().unwrap_or(0).min(2) as u8;
        Self {
            stem: hits(&v[0]),
            cuts: [hits(&v[1][0]), hits(&v[1][1])],
            taken: v[2].as_u64().unwrap_or(0).min(3) as u8,
            edge: v[3].as_bool().unwrap_or(false),
            old: v[4].as_bool().unwrap_or(false),
            wound: None,
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Part {
    Standing,
    Stem,
    Log(usize),
    Stump,
}
#[derive(Clone, Copy)]
pub(super) struct Segment {
    pub a: Vec3,
    pub b: Vec3,
    pub r: f32,
}
impl Segment {
    pub fn mid(self) -> Vec3 {
        self.a.lerp(self.b, 0.5)
    }
}
impl Cut {
    pub(in crate::island) fn whole(self) -> bool {
        self.harvest.stem < 2 && !self.collected()
    }
    pub(in crate::island) fn collected(self) -> bool {
        self.harvest.taken == 3
    }
    pub(in crate::island) fn close(&mut self) {
        self.harvest.taken = 3;
    }
    pub(in crate::island) fn sharpened(&mut self, edge: bool) {
        self.harvest.edge = edge;
    }
    pub(super) fn ready(self, i: usize) -> bool {
        self.harvest.taken & (1 << i) == 0
    }
    pub(super) fn hits_on(self, part: Part) -> u8 {
        match part {
            Part::Stem => self.harvest.stem,
            Part::Log(i) => self.harvest.cuts[i],
            _ => self.hits,
        }
    }
    pub(super) fn portion(self, t: &Tree, i: usize) -> u32 {
        let bonus = if t.name == "Orchard" {
            0
        } else {
            t.wood().div_ceil(5)
        };
        if self.harvest.old {
            return if i == 0 { bonus } else { 0 };
        }
        let total = t.wood() + bonus + 3 * u32::from(self.harvest.edge);
        (total + 1 - i as u32) / 2
    }
    pub(in crate::island) fn take(&mut self, t: &Tree, i: usize) -> u32 {
        if self.moving() || self.whole() || !self.ready(i) || self.harvest.cuts[i] < 2 {
            return 0;
        }
        self.harvest.taken |= 1 << i;
        self.portion(t, i)
    }
    pub(super) fn chop(&mut self, part: Part, at: Vec3) -> String {
        if self.moving() {
            return "Wait for the tree to settle".into();
        }
        match part {
            Part::Stem if self.whole() => {
                self.harvest.stem += 1;
                self.age = 0.;
                self.harvest.wound = Some(at);
                if self.whole() {
                    "Fallen tree   1/2 cuts".into()
                } else {
                    "Trunk split   Chop each log twice".into()
                }
            }
            Part::Log(i) if !self.whole() && self.ready(i) && self.harvest.cuts[i] < 2 => {
                self.harvest.cuts[i] += 1;
                self.age = 0.;
                self.harvest.wound = Some(at);
                if self.harvest.cuts[i] == 2 {
                    "Log split   Collect the wood".into()
                } else {
                    "Log   1/2 cuts".into()
                }
            }
            Part::Stump if self.collected() => {
                self.uprooted = true;
                "Stump cleared".into()
            }
            _ => "Aim at the fallen trunk".into(),
        }
    }
    pub(super) fn stem(self, t: &Tree) -> Segment {
        let axis = Y * self.angle.cos() + self.dir() * self.angle.sin();
        Segment {
            a: t.hinge(),
            b: t.hinge() + axis * t.shaft() * 0.87,
            r: t.r.max(0.15),
        }
    }
    pub(super) fn section(self, t: &Tree, i: usize) -> Segment {
        // Allow the two halves to settle independently after the crown comes
        // off. Shorten an overhanging section and turn it along the hillside
        // instead of stretching a taper down a sheer cliff.
        let dir = self.dir();
        let side = dir.cross(Y);
        let sign = if i == 0 { -1. } else { 1. };
        let span = (t.shaft() * 0.39).clamp(0.72, 4.4);
        let r = t.r.clamp(0.135, 0.46) * if i == 0 { 1. } else { 0.81 };
        let pivot = t.hinge();
        let shift = 0.17 + r * 0.8;
        let base =
            pivot + dir * (t.r + 0.18 + span * i as f32 + 0.23 * i as f32) + side * sign * shift;
        let foot = |q: Vec3| q.with_y(terrain::rock_top(q.x, q.z).max(-0.07) + r * 0.82);
        let mut a = foot(base);
        if (a.y - pivot.y).abs() > 1.7 + span * i as f32 * 0.8 {
            a = foot(pivot + dir * 0.49 + side * sign * (shift + 0.34));
        }
        let sway = (0.07 + 0.1 * ((t.id >> 13) as u8) as f32 / 255.) * sign;
        let mut best = None;
        for (bend, scale) in [
            (sway, 1.),
            (sway + sign * 0.52, 0.89),
            (sway - sign * 0.61, 0.87),
            (sign * 1.42, 0.71),
            (-sign * 1.2, 0.48),
            (sign * 2.55, 0.35),
        ] {
            let b = foot(a + (dir * bend.cos() + side * bend.sin()) * span * scale);
            let mut buried = 0f32;
            for fraction in [0.25, 0.5, 0.75] {
                let q = a.lerp(b, fraction);
                buried = buried.max(foot(q).y - q.y);
            }
            let tilt = (a.y - b.y).abs();
            let penalty = buried * 2.8 + (tilt - span * scale * 0.62).max(0.) + (1. - scale) * 0.53;
            if best.is_none_or(|(cost, _, _): (f32, Vec3, f32)| cost > penalty) {
                best = Some((penalty, b, buried));
            }
            if penalty < 0.08 {
                break;
            }
        }
        let (_, b, lift) = best.unwrap();
        let lift = Y * lift.min(r * 1.26);
        Segment {
            a: a + lift,
            b: b + lift,
            r,
        }
    }
    pub(super) fn bundle(self, t: &Tree, i: usize) -> Vec3 {
        let p = if self.harvest.old {
            t.root + self.dir() * 0.67
        } else {
            self.section(t, i).mid()
        };
        p.with_y(terrain::rock_top(p.x, p.z).max(-0.07) + 0.126)
    }
}

// Pickups work with any tool. The reference is just above the player's
// boots, otherwise a standing player cannot reach an item at their feet.
struct Bundle {
    tree: Tree,
    planted: bool,
    i: usize,
    dist: f32,
    wood: u32,
}
fn nearest(f: &Forest, c: Camera, auto: bool) -> Option<Bundle> {
    let mut best = None;
    let reach = if auto { 1.8f32 } else { 3.3 };
    let feet = c.eye - Y * if c.motion.foot { 1.25 } else { 0.23 };
    let mut inspect = |t: &Tree, cut: Cut, planted: bool| {
        if cut.whole()
            || cut.moving()
            || cut.collected()
            || (auto && cut.age < 0.36)
            || (t.root - feet).with_y(0.).length_squared() > 14. * 14.
        {
            return;
        }
        for i in 0..2 {
            if !cut.ready(i) || cut.hits_on(Part::Log(i)) < 2 {
                continue;
            }
            let q = cut.bundle(t, i);
            let dist = feet.distance_squared(q);
            if dist > reach * reach || best.as_ref().is_some_and(|b: &Bundle| b.dist <= dist) {
                continue;
            }
            if !unobstructed(c.eye, q + Y * 0.24, 0.35) {
                continue;
            }
            best = Some(Bundle {
                tree: t.clone(),
                planted,
                i,
                dist,
                wood: cut.portion(t, i),
            });
        }
    };
    if !f.cuts.is_empty() {
        for t in &f.trees {
            if (t.root - feet).with_y(0.).length_squared() > 14. * 14. {
                continue;
            }
            if let Some(&cut) = f.cuts.get(&t.id) {
                inspect(t, cut, false);
            }
        }
    }
    for (t, cut) in super::super::husbandry::fallen() {
        inspect(&t, cut, true);
    }
    best
}
pub(in crate::island) fn pickup_hint(c: Camera) -> Option<String> {
    nearest(&FOREST.read().unwrap(), c, false).map(|p| format!("Collect {} wood", p.wood))
}
pub(in crate::island) fn pickup(c: Camera, auto: bool) -> u32 {
    let mut f = FOREST.write().unwrap();
    let Some(p) = nearest(&f, c, auto) else {
        return 0;
    };
    if p.planted {
        super::super::husbandry::take_wood(&p.tree, p.i)
    } else {
        f.cuts
            .get_mut(&p.tree.id)
            .map_or(0, |cut| cut.take(&p.tree, p.i))
    }
}
