//! Residents follow their own room's aisle. Interactions use the same pose
//! as the visible character, including the walk to a side workshop or bed.
use super::{homes, Home};
use crate::island::{garrison, world, Camera, Mesh};
use glam::{vec3, Mat3, Vec3};
use std::cell::Cell;

mod chores;
mod limbs;
mod market;
mod people;
mod wardrobe;
pub(in crate::island) use market::settle;
pub(super) use people::fixtures;
pub(in crate::island) use people::legacy_merchant;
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

#[derive(Clone, Copy, Default)]
struct Clock {
    hour: f32,
    t: f32,
    seconds_per_hour: f32,
}

thread_local! {
    static CLOCK: Cell<Clock> = const { Cell::new(Clock {hour:12., t:0., seconds_per_hour:0.}) };
}

pub(in crate::island) fn asleep(hour: f32) -> bool {
    !(6.0..22.0).contains(&hour.rem_euclid(24.))
}
pub(in crate::island) fn night() -> bool {
    world::active().generator >= 12 && CLOCK.with(|s| asleep(s.get().hour))
}
pub(in crate::island) fn set_clock(c: Camera) {
    CLOCK.with(|s| s.set(Clock::read(c)));
}

const Y: Vec3 = Vec3::Y;
#[derive(Default)]
struct Pose {
    p: Vec3,
    face: Vec3,
    walk: f32,
    work: f32,
    sleep: f32,
    phase: f32,
    stride: f32,
    work_t: f32,
    trade: f32,
    buying: bool,
    trade_bread: bool,
    trade_t: f32,
}
fn smooth(x: f32) -> f32 {
    let u = x.clamp(0., 1.);
    u * u * (3. - 2. * u)
}
fn bed_face(h: &Home) -> Vec3 {
    [Vec3::Z, Vec3::X, Vec3::NEG_Z, Vec3::NEG_X][h.bed_turn as usize % 4]
}
fn porch(h: &Home) -> [Vec3; 4] {
    // Remain on the raised floor until crossing the threshold at local z=3.2.
    let drop = Y * (h.door.y - h.counter.y);
    [
        h.counter,
        h.counter + h.face * 1.96,
        h.counter + h.face * 2.27 + drop,
        h.door,
    ]
}
// Route time, animation time and gait distance have different units.
// Advance both soles from metres along the active path, even on the return trip.
fn travelling(actor: &mut Pose, path: &[Vec3], distance: f32, back: bool) {
    let length = market::length(path);
    let d = distance.clamp(0., length);
    let mut left = d;
    let mut heading = actor.face;
    for (i, pair) in path.windows(2).enumerate() {
        let delta = pair[1] - pair[0];
        let span = delta.length();
        if span < 0.0001 {
            continue;
        }
        if left <= span || i + 2 == path.len() {
            actor.p = pair[0] + delta * (left / span).min(1.);
            heading = delta.with_y(0.).normalize_or(heading);
            if let Some(&next) = path.get(i + 2) {
                let tangent = (next - pair[1]).with_y(0.).normalize_or(heading);
                heading = heading
                    .lerp(tangent, 0.5 * smooth(1. - (span - left) / 0.30))
                    .normalize_or(heading);
            }
            if i > 0 {
                let before = (pair[0] - path[i - 1]).with_y(0.).normalize_or(heading);
                heading = heading
                    .lerp(before, 0.5 * smooth(1. - left / 0.30))
                    .normalize_or(heading);
            }
            break;
        }
        left -= span;
    }
    actor.face = if back { -heading } else { heading };
    actor.stride = if back { length - d } else { d };
    actor.walk = smooth(d.min(length - d) / 0.20);
}

fn pivot(a: Vec3, b: Vec3, amount: f32) -> Vec3 {
    let yaw = a.cross(b).y.atan2(a.dot(b));
    Mat3::from_rotation_y(yaw * smooth(amount)) * a
}

impl Clock {
    fn read(c: Camera) -> Self {
        Self {
            hour: c.sky.hour,
            t: c.t,
            seconds_per_hour: if c.sky.active() && c.sky.clock == 1 {
                super::super::weather::DAYS[c.sky.day_length as usize] as f32 * 2.5
            } else {
                0.
            },
        }
    }
    // Do not start a trip that crosses opening time or curfew. A trip that
    // fits has identical start/end times at every frame of the day.
    fn fits(self, elapsed: f32, duration: f32) -> bool {
        self.seconds_per_hour <= 0.
            || ((self.hour - 6. - 16. / 60.) * self.seconds_per_hour >= elapsed - 0.005
                && (22. - 16. / 60. - self.hour) * self.seconds_per_hour
                    >= duration - elapsed - 0.005)
    }
}

fn pose(h: &Home, clock: Clock) -> Pose {
    resident(h, clock, None)
}

fn resident(h: &Home, clock: Clock, visit: Option<&market::Visit>) -> Pose {
    let f = h.face;
    let right = Y.cross(f);
    let phase = ((h.id ^ (h.id >> 32)) % 997) as f32 / 997.;
    let hour = clock.hour.rem_euclid(24.);
    let mut actor = Pose {
        p: h.counter,
        face: f,
        phase: clock.t + phase * 40.,
        ..Default::default()
    };
    let minutes = (hour - 6.).min(22. - hour) * 60.;
    if !h.housed {
        return actor;
    }
    if minutes <= 16. {
        let foot = h.bed + bed_face(h) * 1.43;
        let bend = h.counter + f * (foot - h.counter).dot(f);
        let path = [h.counter, bend, foot];
        let d = market::length(&path) * smooth((16. - minutes) / 13.);
        if d > 0. {
            travelling(&mut actor, &path, d, hour < 12.);
            actor.face = pivot(f, actor.face, d / 0.25);
            actor.face = pivot(
                actor.face,
                bed_face(h),
                1. - (market::length(&path) - d) / 0.29,
            );
        }
        actor.sleep = smooth(1. - minutes / 3.);
        if actor.sleep > 0. {
            actor.p = foot.lerp(h.bed + bed_face(h) * 0.745 + Y * 0.786, actor.sleep);
            actor.face = bed_face(h);
        }
        return actor;
    }
    if !h.stock {
        return actor;
    }
    let t = if let Some(v) = visit {
        let cycle = v.time(clock);
        if (24.0..70.0).contains(&cycle) {
            v.animate(&mut actor, h, clock, cycle - 24.);
            return actor;
        }
        if cycle >= 70. {
            cycle - 70.
        } else {
            cycle
        }
    } else {
        actor.phase.rem_euclid(42.)
    };
    if t < 24. {
        // Two full nine-second batches, with a short approach and turn.
        if !clock.fits(t, 24.) {
            return actor;
        }
        let back = t >= 21.;
        let u = if back { 24. - t } else { t };
        let d = 2.17 * smooth((u - 0.30) / 2.4);
        travelling(&mut actor, &[h.counter, h.counter + right * 2.17], d, back);
        actor.face = if back {
            let inward = pivot(right, -right, (t - 21.) / 0.30);
            pivot(inward, f, 1. - u / 0.30)
        } else {
            pivot(f, right, t / 0.30)
        };
        actor.work = smooth((t - 2.70) / 0.30) * smooth((21. - t) / 0.20);
        actor.work_t = (t - 3.).clamp(0., 18.);
    } else if visit.is_none()
        && h.street_open
        && (h.role < 12 || h.role == 16)
        && clock.fits(t - 24., 18.)
    {
        let path = porch(h);
        let back = t > 37.;
        let u = if back { 42. - t } else { t - 24. };
        travelling(
            &mut actor,
            &path,
            market::length(&path) * smooth(u / 4.),
            back,
        );
        actor.face = pivot(f, -f, (t - 37.) / 0.70);
        actor.face = pivot(actor.face, f, (t - 41.4) / 0.6);
    }
    actor
}

fn closest(eye: Vec3, houses: &[Home], clock: Clock) -> Option<Trader> {
    if asleep(clock.hour) {
        return None;
    }
    let market = market::routes();
    let mut best = None;
    let mut dist = 3.6 * 3.6;
    for h in houses {
        if h.role >= TRADERS.len() || eye.distance_squared(h.counter) > 30. * 30. {
            continue;
        }
        let actor = market.actor(h, clock);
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
            (eye - h.door - Y).length_squared() * 0.06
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

// Native review cameras use the live schedule and never move a character.
pub(in crate::island) fn shift_start(home: &Home) -> f32 {
    market::routes().start(home)
}
pub(in crate::island) fn handover() -> Option<(Vec3, Vec3, f32)> {
    market::routes().handover()
}

pub(in crate::island) fn draw(m: &mut Mesh, c: Camera, homes: &[Home]) {
    set_clock(c);
    let clock = CLOCK.with(Cell::get);
    let market = market::routes();
    for h in homes {
        if h.role >= TRADERS.len() || h.counter.distance_squared(c.eye) > 72. * 72. {
            continue;
        }
        let actor = market.actor(h, clock);
        let delta = actor.p - c.eye;
        if delta.dot(c.dir()) < -2. || delta.length_squared() > 46. * 46. {
            continue;
        }
        people::draw(m, c, h, actor);
    }
}
