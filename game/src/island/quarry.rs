//! Moving targets are sampled after movement, before visibility culling. Use
//! stable birth keys for persistent state, never a draw index or a position.
use super::{salvage, world, Camera, Mesh};
use glam::Vec3;
use serde_json::{json, Value};
use std::{cell::RefCell, collections::BTreeMap};
const SWIM: u64 = 1 << 57;
const LAND: u64 = 2 << 57;
const REEF: u64 = 3 << 57;
const MASK: u64 = SWIM - 1;
const RANGE: f32 = 34.;
fn tag(key: u64, kind: u64) -> u64 {
    kind | (world::mix(key) & MASK)
}
pub(super) fn reef_id(key: u64) -> u64 {
    tag(key, REEF)
}
fn reef(id: u64) -> bool {
    id & !MASK == REEF
}

#[derive(Clone, Copy)]
struct Body {
    id: u64,
    name: &'static str,
    p: Vec3,
    axis: Vec3,
    r: f32,
    hp: u8,
    yield_count: u32,
    shark: bool,
}
impl Body {
    fn nearest(self, eye: Vec3) -> Vec3 {
        let len = self.axis.length_squared();
        if len < 0.001 {
            return self.p;
        }
        self.p + self.axis * ((eye - self.p).dot(self.axis) / len).clamp(-1., 1.)
    }
    fn mouth(self) -> Vec3 {
        self.p + self.axis
    }
    fn score(self, c: Camera, reach: f32) -> Option<f32> {
        let p = self.nearest(c.eye);
        let d = p - c.eye;
        let dist = d.length();
        if dist > reach + self.r {
            return None;
        }
        let dot = d.normalize_or_zero().dot(c.dir());
        let pad = (self.r / dist.max(0.08)).min(1.);
        if dot + pad < if reach > 4. { 0.64 } else { 0.4 } && dist > self.r + 0.32 {
            return None;
        }
        Some((dist - self.r).max(0.) + (1. - dot) * 6.)
    }
}
#[derive(Default, Clone, Copy)]
struct Event {
    damage: u8,     // wounds expire after a quiet interval
    remaining: f32, // recovery for wounds, repopulation for kills
    dead: bool,
    p: Vec3,
    meat: u32,
    flash: f32,
    fall: f32,
}
const SHARK_FALL: f32 = 0.93;

#[derive(Default, Clone, Copy)]
pub(super) struct SharkPose {
    pub attack: Option<(f32, bool)>,
    pub hurt: f32,
    pub fall: Option<f32>,
}
pub(super) fn shark_pose(key: u64) -> SharkPose {
    POOL.with_borrow(|b| {
        let id = tag(key, SWIM);
        let event = b.marks.get(&id).copied().unwrap_or_default();
        SharkPose {
            attack: b.rush.filter(|r| r.id == id).map(|r| (r.age, r.spent)),
            hurt: event.flash / 0.34,
            fall: (event.fall > 0.).then_some(1. - event.fall / SHARK_FALL),
        }
    })
}
#[derive(Clone, Copy)]
struct Rush {
    id: u64,
    aim: Vec3,
    age: f32,
    spent: bool,
}
#[derive(Default)]
struct Pool {
    fish: Vec<Body>,
    land: Vec<Body>,
    anchors: Vec<Body>,
    marks: BTreeMap<u64, Event>,
    eye: Option<Vec3>,
    rush: Option<Rush>,
    rest: f32,
}
thread_local! {static POOL:RefCell<Pool>=RefCell::new(Pool::default());}
impl Pool {
    fn dead(&self, id: u64) -> bool {
        self.marks.get(&id).is_some_and(|e| e.dead)
    }
    fn bodies(&self) -> impl Iterator<Item = Body> + '_ {
        self.fish
            .iter()
            .chain(&self.land)
            .chain(&self.anchors)
            .copied()
            .filter(|a| !self.dead(a.id))
    }
    fn find(&self, id: u64) -> Option<Body> {
        self.bodies().find(|s| s.id == id)
    }
    fn closest(&self, c: Camera, reach: f32) -> Option<Body> {
        let mut best = None;
        let mut score = f32::INFINITY;
        for a in self.bodies() {
            if let Some(n) = a.score(c, reach) {
                if n < score && salvage::sight(c.eye, a.nearest(c.eye)) {
                    best = Some(a);
                    score = n
                }
            }
        }
        best
    }
    fn parcel(&self, c: Camera, auto: bool) -> Option<u64> {
        let reach: f32 = if auto { 1.52 } else { 2.56 };
        self.marks
            .iter()
            .filter(|(_, e)| {
                e.meat > 0
                    && e.p.distance_squared(c.eye) < reach * reach
                    && salvage::sight(c.eye, e.p)
            })
            .min_by(|a, b| {
                a.1.p
                    .distance_squared(c.eye)
                    .total_cmp(&b.1.p.distance_squared(c.eye))
            })
            .map(|(&id, _)| id)
    }
    fn hurt(&mut self, a: Body, combo: usize, eye: Vec3) -> String {
        self.wound(a, if combo >= 2 { 2 } else { 1 }, eye).0
    }
    fn wound(&mut self, a: Body, damage: u8, eye: Vec3) -> (String, u32) {
        if self.dead(a.id) {
            return (String::new(), 0);
        }
        let e = self.marks.entry(a.id).or_default();
        e.damage = e.damage.saturating_add(damage);
        let p = a.nearest(eye);
        e.p = p;
        e.flash = 0.34;
        if e.damage >= a.hp {
            e.dead = true;
            if a.shark {
                e.fall = SHARK_FALL;
            }
            if a.name == "Tern" {
                e.p.y = -0.08
            }
            e.meat = a.yield_count;
            e.remaining = 210. + (a.id % 131) as f32 + f32::from(a.hp) * 32.;
            if self.rush.is_some_and(|r| r.id == a.id) {
                self.rush = None;
                self.rest = 1.2;
            }
            if reef(a.id) {
                salvage::sync_reef()
            }
            // Only bony fish drop material. A live-to-dead transition pays once,
            // independently of whether the meat parcel has been collected.
            let bones = if a.id & !MASK == SWIM
                && matches!(
                    a.name,
                    "Lanternfish"
                        | "Sardine"
                        | "Bream"
                        | "Clownfish"
                        | "Blue tang"
                        | "Yellow tang"
                        | "Moorish idol"
                        | "Bonito"
                        | "Grouper"
                        | "Swordfish"
                        | "Anglerfish"
                        | "Moray eel"
                ) {
                if a.hp >= 4 {
                    2
                } else {
                    1
                }
            } else {
                0
            };
            let mut msg = format!("{} down · {} meat to collect", a.name, e.meat);
            if bones > 0 {
                msg.push_str(&format!("  /  +{bones} fish bones"))
            }
            (msg, bones)
        } else {
            e.remaining = 95.;
            if self.rush.is_some_and(|r| r.id == a.id && r.age < 0.7) {
                self.rush = None;
                self.rest = 0.7;
            }
            (format!("{} · {} / {}", a.name, a.hp - e.damage, a.hp), 0)
        }
    }
    fn elapse(&mut self, dt: f32) {
        let mut sync = false;
        self.rest = (self.rest - dt).max(0.);
        self.marks.retain(|&id, e| {
            e.flash = (e.flash - dt).max(0.);
            e.fall = (e.fall - dt).max(0.);
            e.remaining -= dt;
            if e.remaining <= 0. && e.dead && reef(id) {
                sync = true
            }
            e.remaining > 0.
        });
        if sync {
            salvage::sync_reef()
        }
    }
}
pub(super) fn retired(id: u64) -> bool {
    POOL.with_borrow(|b| b.dead(id))
}
pub(super) fn fish_alive(key: u64) -> bool {
    !retired(tag(key, SWIM))
}
pub(super) fn land_alive(key: u64) -> bool {
    !retired(tag(key, LAND))
}
pub(super) fn begin_land() {
    POOL.with_borrow_mut(|b| b.land.clear())
}
pub(super) fn land(key: u64, p: Vec3, r: f32, name: &'static str) -> bool {
    let id = tag(key, LAND);
    POOL.with_borrow_mut(|b| {
        if b.dead(id) {
            return false;
        }
        let hp = if r > 0.65 {
            4
        } else if r > 0.30 {
            2
        } else {
            1
        };
        b.land.push(Body {
            id,
            p,
            name,
            r: r.clamp(0.1, 1.4),
            axis: Vec3::ZERO,
            shark: false,
            hp,
            yield_count: u32::from(hp),
        });
        true
    })
}
pub(super) fn begin_school() {
    POOL.with_borrow_mut(|b| b.fish.clear())
}
pub(super) fn swimmer(key: u64, p: Vec3, dir: Vec3, l: f32, name: &'static str, shark: bool) {
    let id = tag(key, SWIM);
    let hp = if l > 5. {
        12
    } else if shark {
        8
    } else if l > 1.9 {
        6
    } else if l > 0.72 {
        3
    } else {
        1
    };
    let r = (l * 0.135).clamp(0.12, 1.55);
    POOL.with_borrow_mut(|b| {
        b.fish.push(Body {
            id,
            p,
            name,
            r,
            axis: dir * l * 0.315,
            hp,
            shark,
            yield_count: u32::from(hp.min(6)),
        })
    })
}
pub(super) fn observer(fallback: Vec3) -> Vec3 {
    POOL.with_borrow(|b| b.eye.unwrap_or(fallback))
}
pub(super) fn name(id: u64) -> &'static str {
    POOL.with_borrow(|b| b.find(id).map_or("Wildlife", |a| a.name))
}
pub(super) fn sea_target(id: u64) -> bool {
    matches!(id & !MASK, SWIM | REEF) && name(id) != "Tern"
}
pub(super) fn lock_candidates(eye: Vec3, mut emit: impl FnMut(u64,Vec3)) {
    POOL.with_borrow(|b| {
        for a in b.bodies() { emit(a.id,a.nearest(eye)); }
    });
}
pub(super) fn acquire(c: Camera) -> Option<u64> {
    POOL.with_borrow(|b| b.closest(c, 17.).map(|a| a.id))
}
pub(super) fn tracked(id: u64, c: Camera) -> Option<(Vec3, f32, bool)> {
    POOL.with_borrow(|b| {
        let a = b.find(id)?;
        let p = a.nearest(c.eye);
        if p.distance_squared(c.eye) > 24. * 24. || !salvage::sight(c.eye, p) {
            return None;
        }
        let damage = b.marks.get(&id).map_or(0, |e| e.damage);
        Some((
            p,
            f32::from(a.hp.saturating_sub(damage)) / f32::from(a.hp),
            b.rush
                .is_some_and(|v| v.id == id && v.age < 1.1 && !v.spent),
        ))
    })
}
pub(super) fn near_snap(id: u64, c: Camera) -> bool {
    POOL.with_borrow(|b| {
        b.rush
            .is_some_and(|v| v.id == id && !v.spent && (0.65..1.31).contains(&v.age))
            && b.find(id)
                .is_some_and(|a| a.mouth().distance(c.eye) < 1.25 + a.r)
    })
}
pub(super) fn strike(
    c: Camera,
    lock: Option<u64>,
    combo: usize,
    bonus: u32,
) -> Option<(String, u32)> {
    POOL.with_borrow_mut(|b| {
        let a = match lock {
            Some(id) => {
                let a = b.find(id)?;
                if a.nearest(c.eye).distance(c.eye) > 3.1 + a.r
                    || !salvage::sight(c.eye, a.nearest(c.eye))
                {
                    return None;
                }
                a
            }
            None => b.closest(c, 3.1)?,
        };
        Some(b.wound(
            a,
            (if combo >= 2 { 2 } else { 1 }) + (bonus.min(6) as u8),
            c.eye,
        ))
    })
}
/// Sweep the cast tip across the same body spine used for lock-on.
pub(super) fn spear(eye: Vec3, from: Vec3, to: Vec3, power: u8) -> Option<(String, u32)> {
    POOL.with_borrow_mut(|pool| {
        let path = to - from;
        let body = pool
            .bodies()
            .filter(|a| a.id & !MASK == SWIM)
            .filter_map(|a| {
                let proj = |p: Vec3| {
                    ((p - from).dot(path) / path.length_squared().max(1e-7)).clamp(0., 1.)
                };
                let center = a.nearest(from + path * proj(a.p));
                let t = proj(center);
                let hit = from + path * t;
                (a.nearest(hit).distance_squared(hit) < (a.r + 0.16).powi(2)
                    && salvage::sight(eye, hit))
                .then_some((t, a))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))?
            .1;
        Some(pool.wound(body, power, eye))
    })
}
pub(super) fn take(c: Camera, auto: bool) -> Option<u32> {
    POOL.with_borrow_mut(|b| {
        let id = b.parcel(c, auto)?;
        Some(std::mem::take(&mut b.marks.get_mut(&id)?.meat))
    })
}
pub(super) fn prompt(c: Camera) -> Option<String> {
    POOL.with_borrow(|b| {
        let id = b.parcel(c, false)?;
        Some(format!("Collect {} meat", b.marks[&id].meat))
    })
}

// Sharks telegraph before committing to a point in space. A late dodge can
// avoid contact and a hit during the windup interrupts it. No damage timer
// follows a diver who has already left the animal's jaws.
pub(super) fn tick(dt: f32, c: Camera) -> u32 {
    POOL.with_borrow_mut(|b| {
        b.eye = Some(c.eye);
        b.elapse(dt);
        b.anchors.clear();
        salvage::reef_targets(c, |id, p, r, name| {
            let hp = if name == "Giant squid" {
                6
            } else if r > 0.52 {
                2
            } else {
                1
            };
            b.anchors.push(Body {
                id,
                name,
                r: r.clamp(0.13, 1.3),
                axis: Vec3::ZERO,
                hp,
                p,
                shark: false,
                yield_count: u32::from(hp.min(4)),
            });
        });
        if c.motion.foot || c.eye.y > 0.25 {
            b.rush = None;
            return 0;
        }
        if b.rush.is_none() && b.rest <= 0. {
            let threat = b
                .bodies()
                .filter(|a| {
                    a.shark
                        && a.mouth().distance_squared(c.eye)
                            < (if b.marks.contains_key(&a.id) {
                                13_f32
                            } else {
                                7.8
                            })
                            .powi(2)
                        && a.axis.dot(c.eye - a.p) > 0.
                        && salvage::sight(a.mouth(), c.eye)
                })
                .min_by(|a, q| {
                    a.mouth()
                        .distance_squared(c.eye)
                        .total_cmp(&q.mouth().distance_squared(c.eye))
                });
            if let Some(a) = threat {
                b.rush = Some(Rush {
                    id: a.id,
                    aim: c.eye,
                    age: 0.,
                    spent: false,
                })
            }
        }
        let Some(mut v) = b.rush else { return 0 };
        let Some(a) = b.find(v.id) else {
            b.rush = None;
            return 0;
        };
        let mut bite = 0;
        v.age += dt;
        if v.age < 0.58 {
            v.aim = c.eye
        }
        if (0.69..1.31).contains(&v.age)
            && !v.spent
            && a.mouth().distance_squared(c.eye) < (a.r + 0.67).powi(2)
            && a.axis.dot(c.eye - a.p) > 0.
            && salvage::sight(c.eye, a.mouth())
        {
            v.spent = true;
            bite = if a.hp >= 9 { 32 } else { 21 };
        }
        if v.age > 2.25 {
            b.rush = None;
            b.rest = 1.7
        } else {
            b.rush = Some(v)
        }
        bite
    })
}
pub(super) fn helm(key: u64, p: Vec3, d: Vec3, steer: &mut Vec3, speed: &mut f32) -> f32 {
    POOL.with_borrow(|b| {
        let id = tag(key, SWIM);
        if let Some(e) = b.marks.get(&id).filter(|e| e.flash > 0.) {
            *steer += (p - b.eye.unwrap_or(e.p)).normalize_or_zero() * (e.flash * 51.);
            *speed = (*speed).max(1.72);
        }
        let Some(v) = b.rush.filter(|v| v.id == id) else {
            return 0.;
        };
        let to = (v.aim - p).normalize_or(d);
        if v.age < 0.69 {
            *steer = to * 4.;
            // Close on distant prey during the tell. The last 110 ms
            // still commit to a point the player can dodge away from.
            *speed = (v.aim.distance(p) * 0.74).clamp(0.58, 4.7);
            (0.18 + 1.1 * v.age).min(0.95)
        } else if v.age < 1.31 && !v.spent {
            *steer = if to.dot(d) > 0. { to } else { d };
            *speed = 8.5;
            1.
        } else {
            *steer = (d + if id & 1 == 1 { 1. } else { -1. } * d.cross(Vec3::Y)) * 1.8;
            *speed = 2.04;
            0.
        }
    })
}
pub(super) fn bump(c: &mut Camera) {
    POOL.with_borrow(|b| {
        let offset = if c.motion.foot {
            Vec3::Y * 0.86
        } else {
            Vec3::ZERO
        };
        let mut pushed = Vec3::ZERO;
        for a in b
            .bodies()
            .filter(|a| a.r >= 0.20 && (!reef(a.id) || a.name == "Giant squid"))
        {
            let d = c.eye - offset - a.nearest(c.eye - offset);
            let r = 0.32 + a.r;
            if d.length_squared() >= r * r {
                continue;
            }
            let flat = if c.motion.foot || c.float {
                d.with_y(0.)
            } else {
                d
            };
            pushed += flat.normalize_or(Vec3::X) * (r - d.length());
        }
        if pushed.length_squared() > 0.000001 {
            let mut candidate = *c;
            candidate.eye += pushed.clamp_length_max(0.24);
            if world::can_swim(candidate, &[]) && super::construction::swimmable(candidate.eye) {
                c.eye = candidate.eye
            }
        }
    })
}
pub(super) fn draw(m: &mut Mesh, c: Camera) {
    POOL.with_borrow(|b| {
        for (&id, e) in &b.marks {
            if e.p.distance_squared(c.eye) < RANGE * RANGE && (e.meat > 0 || e.flash > 0.) {
                salvage::fish_drop(m, c, e.p, e.meat, e.flash, id)
            }
        }
        if let Some(v) = b.rush.filter(|v| v.age < 1.1 && !v.spent) {
            if let Some(a) = b.find(v.id) {
                salvage::maw(m, c, a.mouth(), a.axis, a.r, v.age / 0.69);
            }
        }
    })
}
pub(super) fn advance(seconds: f32) {
    POOL.with_borrow_mut(|b| b.elapse(seconds.max(0.)))
}
impl Pool {
    fn encode(&self) -> Value {
        let rows: Vec<_> = self
            .marks
            .iter()
            .map(|(&id, e)| json!([id, e.damage, e.remaining, e.dead, e.p.to_array(), e.meat]))
            .collect();
        json!({"version":1,"marks":rows})
    }
    fn decode(&mut self, data: &Value) {
        *self = Self::default();
        if data["version"].as_u64() != Some(1) {
            return;
        }
        for row in data["marks"].as_array().into_iter().flatten() {
            let Ok((id, damage, remaining, dead, pos, meat)) =
                serde_json::from_value::<(u64, u8, f32, bool, [f32; 3], u32)>(row.clone())
            else {
                continue;
            };
            let p = Vec3::from_array(pos);
            if matches!(id & !MASK, SWIM | LAND | REEF)
                && p.is_finite()
                && p.abs().max_element() < 1100.
                && (0.01..=700.).contains(&remaining)
                && damage > 0
                && damage <= 10
            {
                self.marks.insert(
                    id,
                    Event {
                        damage,
                        remaining,
                        dead,
                        p,
                        meat: if dead { meat.min(6) } else { 0 },
                        flash: 0.,
                        fall: 0.,
                    },
                );
            }
        }
    }
}
pub(super) fn save() -> Value {
    POOL.with_borrow(Pool::encode)
}
pub(super) fn load(v: &Value) {
    POOL.with_borrow_mut(|b| b.decode(v));
    salvage::sync_reef()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separate_populations_and_expiry() {
        let mut b = Pool::default();
        let id = tag(123, SWIM);
        assert_ne!(id, tag(123, LAND));
        let fish = Body {
            id,
            p: Vec3::Y,
            axis: Vec3::Z,
            r: 0.5,
            name: "Shark",
            hp: 5,
            yield_count: 5,
            shark: true,
        };
        b.fish.push(fish);
        b.rush = Some(Rush {
            id,
            age: 0.,
            aim: Vec3::ZERO,
            spent: false,
        });
        b.hurt(fish, 2, Vec3::ZERO);
        assert!(b.rush.is_none());
        b.decode(&b.encode());
        assert_eq!(b.marks[&id].damage, 2);
        b.hurt(fish, 2, Vec3::ZERO);
        assert!(!b.dead(id));
        b.hurt(fish, 0, Vec3::ZERO);
        b.decode(&b.encode());
        assert!(b.dead(id));
        assert_eq!(b.marks[&id].meat, 5);
        b.marks.get_mut(&id).unwrap().meat = 0;
        b.decode(&b.encode());
        assert_eq!(b.marks[&id].meat, 0);
        b.elapse(700.);
        assert!(!b.dead(id));
    }
    #[test]
    fn bony_fish_reward_once_even_with_saved_parcels() {
        let mut b = Pool::default();
        let a = Body {
            id: tag(70, SWIM),
            name: "Bream",
            p: Vec3::ZERO,
            r: 0.2,
            hp: 2,
            yield_count: 1,
            axis: Vec3::Z,
            shark: false,
        };
        assert_eq!(b.wound(a, 1, Vec3::ZERO).1, 0);
        assert_eq!(b.wound(a, 1, Vec3::ZERO).1, 1);
        b.decode(&b.encode());
        assert_eq!(b.wound(a, 1, Vec3::ZERO).1, 0);
        assert_eq!(
            b.wound(
                Body {
                    id: tag(71, SWIM),
                    name: "Dolphin",
                    ..a
                },
                5,
                Vec3::ZERO
            )
            .1,
            0
        );
    }
    #[test]
    fn hit_test_uses_spine_endpoints() {
        let fish = Body {
            id: 1,
            p: Vec3::Y,
            axis: Vec3::Z * 2.,
            r: 0.5,
            name: "Shark",
            hp: 5,
            yield_count: 5,
            shark: true,
        };
        assert_eq!(fish.nearest(Vec3::Z * 9.), Vec3::Y + 2. * Vec3::Z);
        assert_eq!(fish.nearest(-Vec3::Z), Vec3::Y - Vec3::Z);
    }
}

pub(super) fn fell_sentry(key: u64, p: Vec3, ray: bool) {
    let id = tag(key, LAND);
    POOL.with_borrow_mut(|b| {
        if !b.dead(id) {
            b.hurt(
                Body {
                    id,
                    p,
                    axis: Vec3::ZERO,
                    r: 0.26,
                    hp: 1,
                    shark: false,
                    yield_count: 1,
                    name: if ray { "Veil ray" } else { "Cave bat" },
                },
                2,
                p,
            );
        }
    })
}
// Probe through the same registry as the crosshair. An empty registry is an
// integration failure even if the world generator contains shark spawn points.
pub(super) fn review_view(mut c: Camera, predator: bool) -> Option<(u64, Camera)> {
    POOL.with_borrow(|b| {
        c.float = false;
        c.motion = Default::default();
        c.motion.foot = false;
        for a in b
            .fish
            .iter()
            .copied()
            .filter(|a| a.shark == predator && !b.dead(a.id))
        {
            let u = a.axis.cross(Vec3::Y).normalize_or(Vec3::X);
            for dir in [u, -u, Vec3::Z, -Vec3::Z, Vec3::X, -Vec3::X] {
                let eye = a.p + dir * 2.24;
                c.look(eye, a.p);
                if world::can_swim(c, &[]) && b.closest(c, 17.).is_some_and(|v| v.id == a.id) {
                    return Some((a.id, c));
                }
            }
        }
        None
    })
}
pub(super) fn in_frame(id: u64) -> bool {
    POOL.with_borrow(|b| b.fish.iter().any(|a| a.id == id))
}
