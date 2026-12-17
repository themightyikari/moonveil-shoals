//! Residents follow their own room's aisle. Interactions use the same pose
//! as the visible character, including the walk to a side workshop or bed.
use super::{homes, Home};
use crate::island::{garrison, world, Camera, Mesh};
use glam::{vec3, Mat3, Vec3};
use std::cell::Cell;

mod limbs;
mod people;
mod wardrobe;
mod chores;
pub(in crate::island) mod stock;
#[cfg(test)]
mod tests;

pub(in crate::island) const TRADERS: [&str; 17] = [
    "Mara  /  Shore trader",
    "Ilex  /  Apothecary",
    "Tor  /  Blacksmith",
    "Lin  /  Innkeeper",
    "Tavi  /  Farmer",
    "Oren  /  Fighter guild",
    "Nell  /  Baker",
    "Ysra  /  Mage guild",
    "Caro  /  Fortune teller",
    "Bram  /  Stable master",
    "Iden  /  Farmers guild",
    "Pell  /  Priest",
    "Mira  /  Cathedral priest",
    "Ren  /  Lord of the keep",
    "Joss  /  Gaoler",
    "Kest  /  Watch captain",
    "Suri  /  Gemologist",
];

// Both the tool and the stock display must survive for a trade to operate.
pub(super) fn equipment(role: usize) -> &'static [usize] {
    match role {
        0 => &[417, 48],
        1 => &[350, 393],
        2 => &[40, 45],
        3 => &[415, 416],
        4 => &[26, 44],
        5 => &[26, 46],
        6 => &[347, 394],
        7 => &[419, 410],
        8 => &[362, 409],
        9 => &[26, 47],
        10 => &[414, 44],
        11 => &[344, 411],
        12 => &[344, 412],
        13 => &[362, 404],
        14 => &[362, 49],
        15 => &[26, 408],
        16 => &[crate::island::furnish::LAPIDARY, 418],
        _ => &[],
    }
}

#[derive(Clone, Copy)]
pub(in crate::island) struct Trader {
    pub id: u64,
    pub role: usize,
    pub housed: bool,
    pub stock: bool,
}
impl Trader {
    pub(in crate::island) fn ready(self) -> bool {
        self.stock && self.housed
    }
}

#[derive(Clone, Copy)]
struct Clock {
    hour: f32,
    t: f32,
}

thread_local! {
    static CLOCK: Cell<Clock> = const { Cell::new(Clock {hour:12., t:0.}) };
}

pub(in crate::island) fn asleep(hour: f32) -> bool {
    !(6.0..22.0).contains(&hour.rem_euclid(24.))
}
pub(in crate::island) fn night() -> bool {
    world::active().generator >= 12 && CLOCK.with(|s| asleep(s.get().hour))
}
pub(in crate::island) fn set_clock(c: Camera) {
    CLOCK.with(|s| {
        s.set(Clock {
            hour: c.sky.hour,
            t: c.t,
        })
    });
}

const Y: Vec3 = Vec3::Y;
struct Pose {
    p: Vec3,
    face: Vec3,
    walk: f32,
    work: f32,
    sleep: f32,
    phase: f32,
}
fn smooth(x: f32) -> f32 {
    let u = x.clamp(0., 1.);
    u * u * (3. - 2. * u)
}
fn bed_face(h: &Home) -> Vec3 {
    [Vec3::Z, Vec3::X, Vec3::NEG_Z, Vec3::NEG_X][h.bed_turn as usize % 4]
}
fn pose(h: &Home, clock: Clock) -> Pose {
    let f = h.face;
    let right = Y.cross(f);
    let phase = ((h.id ^ (h.id >> 32)) % 997) as f32 / 997.;
    let hour = clock.hour.rem_euclid(24.);
    let mut actor = Pose {
        p: h.counter,
        face: f,
        walk: 0.,
        work: 0.,
        sleep: 0.,
        phase: clock.t + phase * 40.,
    };
    let minutes = ((hour - 6.).min(22. - hour)) * 60.;
    if !h.housed {
        return actor;
    }
    if minutes <= 16. {
        // Some beds are behind a partition. Follow the central passage to
        // its turn before crossing into the room, in reverse order at dawn.
        let foot = h.bed + bed_face(h) * 1.43;
        let bend = h.counter + f * (foot - h.counter).dot(f);
        let a = h.counter.distance(bend);
        let b = bend.distance(foot);
        let travel = smooth((16. - minutes) / 13.);
        let d = (a + b) * travel;
        let heading = if d < a || b < 0.01 {
            actor.p = h.counter.lerp(bend, d / a.max(0.01));
            (bend - h.counter).normalize_or(-f)
        } else {
            actor.p = bend.lerp(foot, (d - a) / b);
            (foot - bend).normalize_or(-right)
        };
        actor.sleep = smooth(1. - minutes / 3.);
        if actor.sleep > 0. {
            actor.p = foot.lerp(h.bed + bed_face(h) * 0.745 + Y * 0.786, actor.sleep);
            actor.face = bed_face(h);
        } else if travel > 0. {
            actor.face = if hour < 12. { -heading } else { heading };
            actor.walk = smooth((1. - (2. * travel - 1.).abs()) * 4.);
            actor.phase = d * if hour < 12. { -1. } else { 1. };
        }
        return actor;
    }
    if !h.stock {
        return actor;
    }
    // Stagger visits to the workbench. The journey, working interval and
    // return share one continuous phase so pausing cannot move a resident.
    let shift = smooth((minutes - 16.) / 4.) * smooth(((hour - 13.).abs() - 0.25) / 0.17);
    let t = actor.phase.rem_euclid(42.);
    // A shopkeeper serves the street between batches. Leave the doorway
    // clear at night and keep the walk on the tested centre aisle.
    if h.street_open && t > 23.0 && (h.role < 12 || h.role == 16) {
        let walk_out = smooth((t - 23.) / 4.);
        let return_in = smooth((42. - t) / 4.);
        let journey = walk_out * return_in * shift;
        actor.p = h.counter.lerp(h.door, journey);
        let turn =
            smooth((t - 36.7) / 1.25) * smooth((42. - t) / 0.6) * shift * std::f32::consts::PI;
        actor.face = f * turn.cos() + right * turn.sin();
        actor.walk = smooth((1. - (2. * journey - 1.).abs()) * 3.);
        actor.phase += journey * 2.;
        return actor;
    }
    let away = smooth(t / 2.8) * smooth((23. - t) / 2.8) * shift;
    actor.p += right * (2.17 * away);
    actor.work = smooth((t - 2.8) / 0.65) * smooth((20.2 - t) / 0.65) * shift;
    actor.walk = smooth((1. - (2. * away - 1.).abs()) * 4.);
    actor.phase = if actor.walk > 0. {
        2.17 * away
    } else {
        actor.phase
    };
    let yaw = if t < 20.2 {
        smooth(away * 6.)
    } else {
        smooth((22.2 - t) / 1.2) * 2. - 1.
    };
    let angle = yaw * std::f32::consts::FRAC_PI_2 * smooth(away * 6.);
    actor.face = f * angle.cos() + right * angle.sin();
    actor
}

fn closest(eye: Vec3, houses: &[Home], clock: Clock) -> Option<Trader> {
    if asleep(clock.hour) {
        return None;
    }
    let mut best = None;
    let mut dist = 3.6 * 3.6;
    for h in houses {
        if h.role >= TRADERS.len() || eye.distance_squared(h.counter) > 9. * 9. {
            continue;
        }
        let actor = pose(h, clock);
        if actor.sleep > 0. {
            continue;
        }
        let d = eye - actor.p;
        if !(0.25..2.65).contains(&d.y) {
            continue;
        }
        // Serve people in the front entrance even while at the far bench.
        let threshold = eye - h.door;
        let at_door = threshold.with_y(0.).length_squared() < 1.25 * 1.25;
        let score = if at_door {
            (eye - h.door - Y).length_squared()
        } else {
            (d - Y).length_squared()
        };
        if score < dist {
            dist = score;
            best = Some(Trader {
                id: h.id,
                role: h.role,
                housed: h.housed,
                stock: h.stock,
            });
        }
    }
    best
}

fn legacy_trader(role: usize, p: Vec3) -> Trader {
    Trader {
        id: world::key(
            world::active().seed,
            0x6d61726b6574,
            (p.x * 16.).round() as i32,
            (p.z * 16.).round() as i32,
            role as u64,
        ),
        role,
        stock: true,
        housed: true,
    }
}
pub(in crate::island) fn addresses() -> Vec<(u64, Vec3)> {
    if world::active().generator < 12 {
        return garrison::sites::merchants()
            .into_iter()
            .map(|(role, p, door)| (legacy_trader(role, p).id, door))
            .collect();
    }
    homes().into_iter().map(|h| (h.id, h.door)).collect()
}
pub(in crate::island) fn nearby(eye: Vec3) -> Option<Trader> {
    if world::active().generator < 12 {
        // Older worlds have static, always-open counters and no lot journal.
        let residents = garrison::sites::merchants();
        let role = garrison::sites::vendor(eye)?;
        return residents
            .into_iter()
            .filter(|(k, _, _)| *k == role)
            .min_by(|a, b| {
                a.1.distance_squared(eye)
                    .total_cmp(&b.1.distance_squared(eye))
            })
            .map(|(k, p, _)| legacy_trader(k, p));
    }
    closest(eye, &homes(), CLOCK.with(Cell::get))
}
pub(in crate::island) fn vendor(eye: Vec3) -> Option<usize> {
    nearby(eye).map(|t| t.role)
}

pub(in crate::island) fn draw(m: &mut Mesh, c: Camera, homes: &[Home]) {
    set_clock(c);
    let clock = CLOCK.with(Cell::get);
    for h in homes {
        if h.role >= TRADERS.len() || h.counter.distance_squared(c.eye) > 52. * 52. {
            continue;
        }
        let actor = pose(h, clock);
        let delta = actor.p - c.eye;
        if delta.dot(c.dir()) < -2. || delta.length_squared() > 46. * 46. {
            continue;
        }
        people::draw(m, c, h, actor);
    }
}
