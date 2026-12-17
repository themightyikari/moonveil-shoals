//! The north rim of a fresh cay. All coordinates are relative to the
//! lagoon survey, never to the player or to a particular seed.
use super::*;
use serde_json::{json, Value};
use std::cell::Cell;
mod art;
pub(super) use art::{draw, scenery};
const O: Vec3 = terrain::lagoon::CENTRE;
pub(super) const fn at(x: f32, y: f32, z: f32) -> Vec3 {
    vec3(O.x + x, y, O.z + z)
}
pub(super) const DECK: f32 = 0.88;
pub(super) const BAY: Vec3 = at(3.65, DECK, 1.35);
pub(super) const LOCKER: Vec3 = at(13.35, DECK, -5.2);
pub(super) const MENDER: Vec3 = at(9.55, DECK, 1.76);
pub(super) const START: Vec3 = at(0., -3.43, -14.36);
pub(super) const RING: Vec3 = at(3.65, -5.68, 1.35);
pub(super) const STOCK: [Vec3; 3] = [
    at(11.6, 0.72, 5.15),
    at(15.6, 0.72, 5.45),
    at(16.36, 0.72, -5.72),
];
pub(super) const KIT: [(usize, f32, f32, f32, u8); 6] = [
    (494, 0., -0.16, 0., 0),
    (424, 0., 0., 1.52, 0),
    (438, 1.52, 0., 0., 1),
    (438, 0., 0., -1.52, 2),
    (448, -1.52, 0., 0., 3),
    (509, 0., 2.5, 0., 0),
];
pub(super) fn active() -> bool {
    world::active().generator == world::AWAKENING.generator
}
pub(super) fn arrival(mut c: Camera) -> Camera {
    c.motion = Default::default();
    c.float = false;
    c.look(START, at(0., -3.24, -11.));
    c.fov = 72.;
    c
}
fn blend(a: f32, b: f32, t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    a + (b - a) * t * t * (3. - 2. * t)
}
pub(super) fn shelf(x: f32, z: f32, old: f32) -> f32 {
    let (u, v) = (x - O.x, z - O.z);
    if u.abs() > 24. || v.abs() > 22. {
        return old;
    }
    // Leave the existing western channel open. The east bank holds the
    // household. A flat second landing on the south spit is for the copy.
    let bank = (u - 14.45).abs() - 4.3;
    let mut h = blend(old, 0.72, 1. - bank.max(v.abs() - 6.5) / 3.05);
    let pad = (v - 13.6).abs() - 2.9;
    h = blend(h, 0.84, 1. - pad.max(u.abs() - 4.35) / 2.6);
    let passage = (u.abs() - 1.75).max((v + 10.28).abs() - 5.05);
    h = blend(h, -5.43 + 0.08 * (1.2 * v + u).sin(), 1. - passage / 2.);
    // Dry limestone bench under the air dome. Keep the vertical route
    // at x=0 clear when the diver heads for the next submerged sill.
    let dry = ((u - 2.18) * 0.85).hypot(v + 10.25);
    h = blend(h, 0.24, (1.67 - dry) / 0.76);
    let d = (u - 3.65).hypot(v - 1.35);
    blend(h, -6.15 + 0.04 * (1.5 * v - u).cos(), (4.98 - d) / 2.05)
}

#[derive(Default, Copy, Clone, Debug, PartialEq)]
pub(super) struct Memory {
    pub open: bool,
    pub met: bool,
    pub shelter: bool,
    pub loads: u8,
    pub bearing: [u8; 2],
    pub claimed: bool,
    pub preview: bool,
}
impl Memory {
    fn read(v: &Value, seed: u64) -> Self {
        if v["seed"].as_u64() != Some(seed) {
            return Self::default();
        }
        let flag = |k: &str| v[k].as_bool() == Some(true);
        let bearing =
            [0, 1].map(|i: usize| v["arcs"][i].as_u64().filter(|n| *n < 4).unwrap_or(0) as u8);
        Self {
            open: flag("open"),
            met: flag("met"),
            shelter: flag("shelter"),
            loads: (v["loads"].as_u64().unwrap_or(0) & 7) as u8,
            bearing,
            claimed: flag("claimed"),
            preview: false,
        }
    }
    fn record(self, seed: u64) -> Value {
        json!({"seed":seed,"open":self.open,"met":self.met,"shelter":self.shelter,"loads":self.loads,"arcs":self.bearing,"claimed":self.claimed})
    }
    pub fn turn(&mut self, i: usize) -> bool {
        if self.claimed {
            return false;
        }
        self.bearing[i] = (self.bearing[i] + 1) % 4;
        self.claimed = self.bearing == STOPS;
        self.claimed
    }
}
pub(super) const STOPS: [u8; 2] = [1, 3];
thread_local! {static MEMORY:Cell<Memory>=Cell::new(Memory::default());}
pub(super) fn memory() -> Memory {
    MEMORY.get()
}
pub(super) fn store(s: Memory) {
    MEMORY.set(s)
}
pub(super) fn load(v: &Value) {
    store(if active() {
        Memory::read(v, world::active().seed)
    } else {
        Memory::default()
    })
}
pub(super) fn save() -> Value {
    memory().record(world::active().seed)
}
pub(super) fn in_pod(c: Camera) -> bool {
    active() && !memory().open && c.eye.distance_squared(START) < 0.9
}
pub(super) fn pier_below(eye: Vec3) -> bool {
    let d = eye - BAY;
    if !(-4.86..8.).contains(&d.x) || !(-4.86..1.66).contains(&d.z) || !active() {
        return false;
    }
    let probe = eye.with_y(DECK + walking::EYE);
    let timber = borough::support(probe, -99.);
    (furnish::support(probe, timber) - DECK).abs() < 0.025
}
pub(super) fn panel() -> furnish::Item {
    furnish::Item {
        s: harbor::Site {
            k: 494,
            p: BAY - Vec3::Y * 0.16,
            rot: 0,
        },
        text: String::new(),
        open: false,
    }
}
pub(super) fn tile() -> Option<harbor::Site> {
    let pos = panel().s.p;
    furnish::all()
        .iter()
        .find(|i| i.s.k == 494 && i.s.p.distance_squared(pos) < 0.0025)
        .map(|i| i.s)
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Action {
    Wake,
    Talk,
    Stay,
    Note,
    Take(usize),
    Inspect,
    Fit,
    Lift,
    Turn(usize),
    Remember,
}
impl Action {
    pub fn hint(self) -> &'static str {
        match self {
            Self::Wake => "Release the brass catch",
            Self::Talk => "Speak with the net mender",
            Self::Stay => "Accept shelter from the Followers",
            Self::Note => "Trace the net locker into Plans",
            Self::Take(2) => "Unravel the discarded nets for fibre",
            Self::Take(_) => "Collect the storm timber",
            Self::Inspect => "Check the gap in the pier",
            Self::Fit => "Fit pine floor   /   Hammer and 3 logs",
            Self::Lift => "Lift the floor   /   Recover 3 logs",
            Self::Turn(0) => "Turn the outer bearing",
            Self::Turn(_) => "Turn the inner bearing",
            Self::Remember => "Listen to the channel",
        }
    }
}
pub(super) fn action(c: Camera) -> Option<Action> {
    if !active() || c.eye.distance_squared(O) > 26. * 26. {
        return None;
    }
    let s = memory();
    let near = |p: Vec3, r: f32, cos: f32| {
        let d = p - c.eye;
        d.length_squared() < r * r && d.normalize_or_zero().dot(c.dir()) > cos
    };
    if in_pod(c) {
        return Some(Action::Wake);
    }
    if c.eye.y < -2.75 && c.eye.distance(RING) < 3.45 {
        if s.claimed {
            return Some(Action::Remember);
        }
        // Left and right valves have separate handles. Both can be used
        // without hovering the eye directly over the sea floor.
        let focus = c.eye + c.dir() * 1.1;
        return Some(Action::Turn(usize::from(focus.x > RING.x)));
    }
    if near(MENDER + Vec3::Y, 3.45, 0.37) && !s.shelter {
        return Some(if s.met { Action::Stay } else { Action::Talk });
    }
    for (i, p) in STOCK.iter().enumerate() {
        if s.loads & (1 << i) == 0 && near(*p + Vec3::Y * 0.29, 2.82, 0.45) {
            return Some(Action::Take(i));
        }
    }
    if near(LOCKER + vec3(-1.64, 1.18, 1.06), 3.16, 0.78) {
        return Some(Action::Note);
    }
    if c.eye.y > DECK + 0.2 && near(BAY, 4.25, 0.69) {
        return Some(if tile().is_some() {
            Action::Lift
        } else if s.preview {
            Action::Fit
        } else {
            Action::Inspect
        });
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bearing_rewards_once_even_after_a_reload() {
        let mut a = Memory {
            open: true,
            met: true,
            loads: 3,
            ..Memory::default()
        };
        assert!(!a.turn(1));
        let mut b = Memory::read(&a.record(41), 41);
        assert_eq!(a, b);
        assert_eq!(Memory::read(&a.record(41), 42), Memory::default());
        assert!(!b.turn(1));
        assert!(!b.turn(0));
        assert!(b.turn(1));
        let mut c = Memory::read(&b.record(41), 41);
        for i in 0..24 {
            assert!(!c.turn(i % 2));
        }
        assert_eq!(c, b);
    }
    #[test]
    fn level_banks_and_north_cut_do_not_depend_on_the_seed() {
        for i in 0..128 {
            let h = |p: Vec3| shelf(p.x, p.z, terrain::lagoon::shelf(i, p.x, p.z, -12.));
            assert!(h(START) < -5.);
            assert!(h(RING) < -6.);
            for p in STOCK {
                assert!((h(p) - 0.72).abs() < 0.001);
            }
            assert!((h(at(0., 0., 13.6)) - 0.84).abs() < 0.001);
            let west = at(-12., 0., 0.);
            assert_eq!(h(west), terrain::lagoon::shelf(i, west.x, west.z, -12.));
        }
    }
}
