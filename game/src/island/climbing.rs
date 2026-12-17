//! Shore transitions, climbing and the choir path.
//! The camera is still the authoritative capsule. A grip only substitutes
//! controlled motion for gravity while a solid within reach supports it.
use super::{clearance, construction, surface, temples, terrain, walking, world, Camera, Mesh};
use glam::{vec3, Vec3};
use walking::EYE;

const UP: Vec3 = Vec3::Y;
const ASCEND: f32 = 2.42;
const COST: f32 = 21.;
const FREEDOM: f32 = 0.32;
const SPACING: f32 = 6.35;
const LUNGE_TIME: f32 = 0.29;
const LUNGE_COST: f32 = 28.;

#[derive(Default, Clone, Copy, Debug)]
pub(super) struct WallInput {
    pub hold: bool,
    pub jump_edge: bool,
}

pub(super) fn shelves(s: temples::Site) -> [(f32, f32); 3] {
    let t = s.plan().phase.sin();
    [(1.62 + 0.23 * t, 1.69), (3.28 - 0.21 * t, 1.03), (5., 0.37)]
}
pub(super) fn treasure(s: temples::Site) -> Vec3 {
    let p = s.plan();
    s.at(p.hand * 4.33, p.throne + shelves(s)[2].0, p.choir - 0.68)
}
pub(super) fn approach(s: temples::Site) -> Vec3 {
    let p = s.plan();
    s.at(p.hand * 4.33, p.throne, p.choir + 2.39)
}

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Grip {
    attached: bool,
    tired: bool,
    resting: bool,
    water: bool,
    auto: bool,
    last: Vec3,
    heading: Vec3,
    base: f32,
    away: f32,
    stalled: f32,
    landed: f32,
    burst: f32,
    short: f32,
    exit: Option<Vec3>,
    scan: f32,
}

impl Grip {
    pub(super) fn active(&self) -> bool {
        self.attached
    }
    pub(super) fn hint(&self, cam: Camera) -> Option<&'static str> {
        if self.last.distance_squared(cam.eye) > 0.64 {
            return None;
        }
        if self.tired {
            return Some("Out of stamina    /    Release LB or Ctrl");
        }
        if self.landed > 0. {
            return Some("Resting ledge    /    Hold LB or Ctrl to climb");
        }
        if !self.attached {
            return None;
        }
        if self.short > 0. {
            return Some("Need 28 stamina to lunge");
        }
        if self.burst > 0. {
            return Some("Lunge    /    -28 stamina");
        }
        if self.auto {
            return Some("Stepping ashore");
        }
        if self.resting {
            return Some("Resting    /    Push forward to climb");
        }
        if seam(cam.eye).abs() < 0.64 {
            return Some("Keep your grip    /    Stop moving to rest");
        }
        Some(if self.water {
            "Pulling ashore    /    Tap Jump to lunge"
        } else {
            "Jump to lunge    /    Release LB or Ctrl to drop"
        })
    }
    fn detach(&mut self, c: &mut Camera) {
        self.attached = false;
        self.exit = None;
        self.resting = false;
        self.auto = false;
        self.burst = 0.;
        self.short = 0.;
        if c.eye.y <= c.sea() + 0.48 {
            c.motion.foot = false;
            c.float = c.eye.y > c.sea() - 0.08;
            c.motion.fall = 0.;
            c.motion.tracking = c.float;
        } else {
            c.motion.foot = true;
            c.motion.fall = -0.01;
            c.float = false;
        }
    }
    fn request_lunge(&mut self, stamina: &mut f32, fatigue: &mut f32) {
        if !self.attached || self.auto || self.burst > 0. {
            return;
        }
        // During the short horizontal move over a lip there is no wall
        // left to climb. Avoid charging for a stroke that cannot lift us.
        if self.exit.is_some_and(|end| self.last.y >= end.y + 0.08) {
            return;
        }
        if *stamina < LUNGE_COST {
            self.short = 0.62;
            return;
        }
        *stamina -= LUNGE_COST;
        *fatigue = 0.89;
        self.short = 0.;
        self.burst = LUNGE_TIME;
        self.resting = false;
    }
    // Peak velocity is reached half-way up the stroke. Integrate a smooth
    // pulse in the collision solver so the hands never skip a thin lip.
    fn speed(&mut self, dt: f32) -> f32 {
        if self.burst <= 0. {
            return ASCEND;
        }
        let phase = ((self.burst - dt * 0.5) / LUNGE_TIME).clamp(0., 1.);
        self.burst = (self.burst - dt).max(0.);
        ASCEND + 6.4 * (phase * std::f32::consts::PI).sin()
    }
}

// Mineral strata vary smoothly across an island. A ledge of the same
// seam is still available if the player sidesteps or climbs back later.
fn seam(eye: Vec3) -> f32 {
    let wave = (eye.x * 0.137 + eye.z * 0.074).sin() * 0.68 + (eye.z * 0.17).sin() * 0.28;
    (eye.y - 4.64 - wave + SPACING * 0.5).rem_euclid(SPACING) - SPACING * 0.5
}
fn foothold(p: Vec3) -> bool {
    p.y > 1.8 && seam(p).abs() <= 0.64
}

// Probe along the actual approach. A vertical wall can have no upward
// triangle below the eye, which is why a floor-height test alone fails.
fn contact(eye: Vec3, dir: Vec3, water: bool) -> bool {
    let ahead = eye + dir * 0.46;
    let foot = eye.y - EYE;
    let y = terrain::footing(ahead);
    if y > foot + 0.21 && (!water || y > -1.09) {
        return true;
    }
    for drop in [0.66, 0., 1.22] {
        let sample = eye - UP * drop + dir * 0.18;
        let delta = terrain::resolve(sample, 0.40) - sample;
        if delta.dot(dir) < -0.016 && delta.y > -0.14 {
            return true;
        }
    }
    false
}
fn free(p: Vec3) -> bool {
    p.x.abs().max(p.z.abs()) <= world::bound()
        && walking::room(p)
        && [0.22, 0.81, 1.39].into_iter().all(|drop| {
            let q = p - UP * drop;
            terrain::resolve(q, 0.18).distance_squared(q) < 1e-6 && clearance::swimmable(q, 0.16)
        })
}
// Ease out across the normal as the player moves up a convex face. Never
// push through a ceiling, accept a long correction or move through a wall.
fn project(prev: Vec3, mut q: Vec3) -> Option<Vec3> {
    for _ in 0..3 {
        let mut touched = false;
        for (drop, r) in [(0., 0.295), (0.52, 0.264), (1.10, 0.26), (1.39, 0.192)] {
            let p = q - UP * drop;
            let d = terrain::resolve(p, r) - p;
            if d.length_squared() < 1e-8 {
                continue;
            }
            if d.y < -0.065 || d.length_squared() > 0.19 * 0.19 {
                return None;
            }
            let shift = d.with_y(0.);
            if shift.length_squared() > 1e-9 {
                q += shift;
                touched = true;
            }
        }
        if !touched {
            break;
        }
    }
    (q.distance_squared(prev) < 0.125 * 0.125 && free(q)).then_some(q)
}
fn water_start(eye: Vec3, dir: Vec3) -> Option<Vec3> {
    // A floating swimmer's collider stops at -0.24 m. Recover enough leg
    // room before standing, keeping the head on the open side throughout.
    for i in 0..=9 {
        let p = eye - dir * (i as f32 * 0.055);
        if !terrain::safe(p) || !construction::swimmable(p) || !clearance::swimmable(p, 0.19) {
            break;
        }
        if free(p) && terrain::footing(p) <= p.y - EYE + 0.05 {
            return Some(p);
        }
    }
    // On a shoal the swimmer can be safe with tucked knees, yet lack
    // enough depth to straighten the legs anywhere behind them. Try a
    // short vertical pull first. Sweep the head and shoulders throughout
    // and require a full standing column at the end of the transition.
    for lean in [0., -0.52] {
        for j in 1..=8 {
            let p = eye + (UP + dir * lean) * (0.052 * j as f32);
            if !terrain::safe(p)
                || !construction::swimmable(p)
                || !clearance::swimmable(p, 0.19)
                || ![0.24, 0.5].into_iter().all(|drop| {
                    let q = p - UP * drop;
                    terrain::resolve(q, 0.18).distance_squared(q) < 1e-6
                        && construction::swimmable(q)
                        && clearance::swimmable(q, 0.17)
                })
            {
                break;
            }
            if terrain::footing(p) <= p.y - EYE + 0.03 && free(p) {
                return Some(p);
            }
        }
    }
    None
}
fn land(c: &mut Camera, grip: &mut Grip, eye: Vec3, vel: &mut Vec3) {
    c.eye = eye;
    c.float = false;
    c.motion.foot = true;
    c.motion.jump_held = true;
    c.motion.fall = 0.;
    c.motion.tracking = false;
    grip.attached = false;
    grip.resting = false;
    grip.auto = false;
    grip.burst = 0.;
    grip.short = 0.;
    grip.last = eye;
    if temples::reserved(eye) && contact(eye, grip.heading, false) {
        grip.landed = 0.62;
    }
    *vel = Vec3::ZERO;
}
// Each votive panel has a known vertical lane. Keep the front of the
// capsule clear of the projecting trim until both boots can move over
// the lip. Do not snap a hand to the top of an intermediate bronze stud.
fn votive(g: &Grip, eye: Vec3, dt: f32, ascent: f32) -> Option<(Vec3, Option<Vec3>)> {
    let site = temples::nearby(eye)?;
    let p = site.plan();
    let a = site.local(eye) - vec3(4.33 * p.hand, p.throne + EYE, p.choir);
    if a.x.abs() > 0.93
        || !(-0.12..2.45).contains(&a.z)
        || !(-0.09..5.24).contains(&a.y)
        || g.heading.dot(site.front) > -0.40
    {
        return None;
    }
    let (top, lip) = shelves(site)
        .into_iter()
        .find(|(h, _)| site.o.y + p.throne + *h > g.base + 0.09)?;
    if a.z < lip - 0.22 || a.z > lip + 0.78 {
        return None;
    }
    let over = a.y >= top + 0.06;
    let dz = if over { lip - 0.14 } else { lip + 0.39 } - a.z;
    let side = site.right() * (-a.x).clamp(-dt * 1.5, dt * 1.5);
    let rise = if over {
        0.
    } else {
        (top + 0.07 - a.y).min(dt * ascent)
    };
    let q = eye + site.front * dz.clamp(-dt * 2.6, dt * 2.6) + side + UP * rise;
    if !free(q) {
        return None;
    }
    let land = if over && a.z < lip - 0.10 {
        let y = terrain::footing(q);
        let at = q.with_y(y + EYE);
        ((y - (site.o.y + p.throne + top)).abs() < 0.045 && free(at)).then_some(at)
    } else {
        None
    };
    Some((q, land))
}
// Reserve the nearest dry ledge before a swell or a small change in the
// camera direction can turn a water exit into a succession of short falls.
fn shore_path(start: Vec3, heading: Vec3, manual: bool) -> Option<Vec3> {
    if temples::reserved(start) || start.y > 2.45 || start.y < -0.25 {
        return None;
    }
    let side = UP.cross(heading);
    let mut fallback = None;
    for turn in [0., 0.26, -0.26, 0.54, -0.54, 0.82, -0.82] {
        let ray = (heading + side * turn).normalize_or_zero();
        for step in 2..=11 {
            let q = start + ray * (0.225 * step as f32);
            let h = terrain::rock_top(q.x, q.z);
            let end = q.with_y(h + EYE);
            if !(0.17..=3.95).contains(&h)
                || (!manual && h > 0.74)
                || h + EYE <= start.y
                || temples::reserved(end)
                || !free(end)
                || (terrain::footing(end) - h).abs() > 0.055
                || terrain::step_surface(end).1 < 0.56
            {
                continue;
            }
            // Rise on the open side of the lip. The last few centimetres
            // of the descent are only allowed above a load bearing top.
            let corner = start.with_y(end.y + 0.14);
            let clear = |a: Vec3, b: Vec3| {
                let n = (a.distance(b) / 0.105).ceil().max(1.) as i32;
                (1..=n).all(|i| {
                    let p = a.lerp(b, i as f32 / n as f32);
                    free(p) && terrain::footing(p) <= p.y - EYE + 0.042
                })
            };
            let ahead = end + ray * 0.56;
            let roomy =
                free(ahead + UP * 0.19) && (terrain::rock_top(ahead.x, ahead.z) - h).abs() < 0.47;
            if !roomy && fallback.is_some() {
                continue;
            }
            if clear(start, corner) && clear(corner, end.with_y(corner.y)) {
                if roomy {
                    return Some(end);
                }
                fallback = Some(end);
            }
        }
    }
    fallback
}
fn advance_grip(
    c: &mut Camera,
    g: &mut Grip,
    dt: f32,
    vel: &mut Vec3,
    stamina: &mut f32,
    fatigue: &mut f32,
) {
    let dir = g.heading;
    let start = c.eye;
    let feet = start.y - EYE;
    let lunging = g.burst > 0.;
    let ascent = g.speed(dt);
    if let Some(end) = g.exit {
        let planar = (end - start).with_y(0.);
        let high = end.y + 0.14;
        let aim = if planar.length() < 0.016 {
            end
        } else if start.y + 0.001 < high {
            start.with_y(high)
        } else {
            end.with_y(high)
        };
        let d = aim - start;
        let speed = if d.y > 0. && !g.auto {
            ascent.max(3.1)
        } else {
            3.95
        };
        let q = start + d.clamp_length_max(dt * speed);
        if free(q) && terrain::footing(q) <= q.y - EYE + 0.05 {
            c.eye = q;
            c.motion.foot = true;
            c.motion.tracking = false;
            c.motion.fall = -0.001;
            c.float = false;
            g.last = q;
            *vel = Vec3::ZERO;
            if !g.auto && q.y > 1.93 {
                if !lunging {
                    *stamina = (*stamina - dt * COST).max(0.);
                    *fatigue = (*fatigue).max(0.36);
                }
                if *stamina <= 0. && g.burst <= 0. {
                    g.tired = true;
                    g.detach(c);
                    *vel = -dir * 1.64;
                    return;
                }
            }
            if q.distance(end) < 0.006 {
                land(c, g, end, vel);
                g.exit = None;
                g.landed = 0.30;
            }
            return;
        }
        g.exit = None;
        // A blocked automatic step must never engage a manual climb or
        // spend stamina. Let the swimmer steer around the obstacle.
        if g.auto {
            g.detach(c);
            g.scan = 0.22;
            *vel = Vec3::ZERO;
            return;
        }
    }
    let close = contact(start, dir, false);
    g.away = if close { 0. } else { g.away + dt };
    if let Some((q, stop)) = votive(g, start, dt, ascent) {
        g.away = 0.;
        c.eye = q;
        if let Some(at) = stop {
            land(c, g, at, vel);
            return;
        }
    } else {
        let next = start + dir * 0.38;
        let top = terrain::footing(next);
        // Flatten the trajectory at the lip, until the supporting triangle
        // is underneath the boots. This also handles a narrow mid-wall shelf.
        let ledge = top > g.base + 0.12
            && (feet - top).abs() < 0.39
            && feet >= top + 0.015
            && free(next.with_y(top + EYE));
        let rise = if ledge { 0. } else { dt * ascent };
        let guide = start + UP * rise;
        let inc = dir * (dt * if ledge { 2.95 } else { 2.13 });
        let trial = project(start, guide + inc)
            .or_else(|| project(start, guide))
            .or_else(|| project(start, guide - dir * (dt * 1.82)))
            .or_else(|| {
                // Yield at the shoulder before climbing around an outward
                // bulge. Keep a small time limit for genuine overhangs.
                if start.y > 3.4 || g.stalled > 0.17 {
                    return None;
                }
                // Use a shoulder-width arc of alternatives before the
                // short retreat. Every accepted movement is a substep.
                let side = UP.cross(dir);
                for tangent in [side, -side] {
                    let q = start + (tangent * 1.78 + UP * 0.92 - dir * 0.64) * dt;
                    if free(q) {
                        return Some(q);
                    }
                }
                let q = start - dir * (dt * 2.65);
                free(q).then_some(q)
            });
        if let Some(p) = trial {
            c.eye = p;
            let (h, n) = terrain::step_surface(p);
            let gap = p.y - EYE - h;
            if n > 0.49
                && h > g.base + 0.12
                && (-0.05..0.45).contains(&gap)
                && h > -1.22
                && free(p.with_y(h + EYE))
            {
                land(c, g, p.with_y(h + EYE), vel);
                return;
            }
        }
    }
    let progress = c.eye - start;
    g.stalled = if progress.y.max(progress.dot(dir)) < dt * 0.12 {
        g.stalled + dt
    } else {
        0.
    };
    let assist = g.water && c.eye.y < 1.93;
    if !assist && !lunging {
        *stamina = (*stamina - dt * COST).max(0.);
        *fatigue = (*fatigue).max(0.36);
    }
    let spent = *stamina <= 0. && !assist && g.burst <= 0.;
    if spent || g.stalled > 0.21 || g.away > FREEDOM || (g.auto && c.eye.y > 1.99) {
        g.tired = spent;
        g.detach(c);
        *vel = if spent { -dir * 1.64 } else { Vec3::ZERO };
        return;
    }
    g.last = c.eye;
    c.motion.fall = -0.001;
    c.motion.jump_held = true;
    c.motion.foot = true;
    c.motion.tracking = false;
    c.float = false;
}
#[allow(clippy::too_many_arguments)]
pub(super) fn advance(
    c: &mut Camera,
    delta: Vec3,
    dt: f32,
    lift: f32,
    wall: WallInput,
    blocks: &[(Vec3, f32)],
    vel: &mut Vec3,
    g: &mut Grip,
    stamina: &mut f32,
    fatigue: &mut f32,
) {
    if world::active().generator < 10 || dt <= 0. {
        walking::advance(c, delta, dt, lift, blocks, vel);
        return;
    }
    if g.last.distance_squared(c.eye) > 0.64 {
        *g = Default::default()
    }
    let before = *c;
    let was_gripping = g.attached;
    let grip = wall.hold && lift >= 0.;
    let steer = delta.with_y(0.);
    let moving = steer.length_squared() > (dt * 0.15).powi(2);
    let dir = steer.try_normalize().unwrap_or(g.heading);
    g.landed = (g.landed - dt).max(0.);
    g.short = (g.short - dt).max(0.);
    g.scan = (g.scan - dt).max(0.);
    if !grip && *stamina > 12. {
        g.tired = false;
    }
    let shallow = c.motion.foot && c.motion.fall == 0. && c.eye.y < EYE + 0.12;
    let surface = !c.motion.foot && c.float && c.motion.fall == 0.;
    // Walking handles beaches and submerged slopes. Only reach over a
    // sudden lip, and require a manual grip for anything above the knee.
    if !g.attached && moving && (surface || shallow) && lift == 0. && !g.tired && g.scan <= 0. {
        g.scan = 0.18;
        let mut previous = terrain::footing(c.eye).max(-1.45);
        let mut steep = false;
        let near = (1..=6).any(|j| {
            let q = c.eye + dir * (j as f32 * 0.39);
            let y = terrain::rock_top(q.x, q.z);
            steep |= y > previous + 0.30;
            previous = y;
            y > 0.16 && (grip || steep)
        });
        if near {
            if let Some(p) = water_start(c.eye, dir) {
                if let Some(end) = shore_path(p, dir, grip && *stamina > 4.) {
                    c.eye = p;
                    *g = Grip {
                        exit: Some(end),
                        attached: true,
                        water: true,
                        auto: !grip || end.y <= EYE + 0.74,
                        last: p,
                        heading: dir,
                        base: p.y - EYE,
                        ..Default::default()
                    };
                }
            }
        }
    }
    // Catch the marked panel only while the player is asking for a grip.
    if !g.attached
        && !g.tired
        && moving
        && grip
        && c.motion.foot
        && *stamina > 4.
        && temples::reserved(c.eye)
    {
        let lane = Grip {
            attached: true,
            heading: dir,
            last: c.eye,
            base: c.eye.y - EYE,
            ..Default::default()
        };
        if votive(&lane, c.eye, dt.min(0.014), ASCEND).is_some() {
            if g.landed > 0.34 {
                *vel = Vec3::ZERO;
                return;
            }
            *g = lane;
        }
    }
    if !g.attached && grip && !g.tired && moving && *stamina > 4. && g.landed < 0.34 {
        let water = !c.motion.foot && (c.float || c.eye.y > -0.12);
        let allowed = water || (c.motion.foot && c.motion.fall <= 0. && c.motion.fall > -8.);
        if allowed && contact(c.eye, dir, water) {
            let sill = terrain::footing(c.eye + dir * 0.46);
            let step = water || sill > c.eye.y - EYE + 0.30 || c.motion.fall < -0.01 || {
                let q = c.eye + dir * 0.24;
                !walking::room(q)
            };
            if step && (!water || c.eye.y < 1.76) {
                // The wading capsule ends at the shin. On a steep bank the
                // ankle of the taller climbing capsule may still touch stone.
                // Tuck and clear it before starting the first rising substep.
                let tuck = water || (c.eye.y < 2.2 && !free(c.eye));
                if let Some(p) = if tuck {
                    water_start(c.eye, dir)
                } else {
                    Some(c.eye)
                } {
                    *g = Grip {
                        attached: true,
                        water,
                        last: p,
                        heading: dir,
                        base: p.y - EYE,
                        ..Default::default()
                    };
                    c.eye = p;
                }
            }
        }
    }
    if was_gripping && grip && wall.jump_edge {
        g.request_lunge(stamina, fatigue);
    }
    if g.attached {
        if lift < 0. || (!grip && !g.auto) {
            g.detach(c);
        } else {
            if moving && g.exit.is_some() && dir.dot(g.heading) < -0.55 {
                g.exit = None;
                g.detach(c);
            }
            if moving && g.exit.is_none() && g.attached && g.burst <= 0. {
                if dir.dot(g.heading) < -0.40 && !grip {
                    g.detach(c)
                } else if grip && !g.auto && dir.dot(g.heading) < 0.56 && !temples::reserved(c.eye)
                {
                    // The grip normal, not the camera, defines the traverse plane.
                    let side = UP.cross(g.heading);
                    let dy = dir.dot(g.heading).min(0.);
                    let v = side * dir.dot(side) * 1.68 + UP * (dy * 1.95);
                    if let Some(q) = project(c.eye, c.eye + v * dt.min(0.048)) {
                        if contact(q, g.heading, false) {
                            c.eye = q;
                            g.last = q;
                            c.motion.fall = -0.001;
                            *vel = Vec3::ZERO;
                            *stamina = (*stamina - 12. * dt).max(0.);
                            *fatigue = 0.36;
                            if *stamina <= 0. {
                                g.tired = true;
                                g.detach(c);
                            }
                            return;
                        }
                    }
                } else {
                    g.heading = g
                        .heading
                        .lerp(dir, 1. - (-dt * 9.).exp())
                        .normalize_or_zero();
                }
            }
            if g.attached
                && !g.auto
                && !moving
                && grip
                && g.burst <= 0.
                && foothold(c.eye)
                && contact(c.eye, g.heading, false)
            {
                g.resting = true;
                *fatigue = 0.26;
                *stamina = (*stamina + dt * 32.).min(100.);
                *vel = Vec3::ZERO;
                return;
            }
        }
    }
    if g.attached && !moving && grip && !g.auto && g.burst <= 0. {
        *vel = Vec3::ZERO;
        *fatigue = 0.38;
        *stamina = (*stamina - 3.8 * dt).max(0.);
        if *stamina <= 0. {
            g.tired = true;
            g.detach(c)
        }
        return;
    }
    if g.attached {
        g.resting = false;
        let count = (dt / if g.burst > 0. { 0.010 } else { 0.014 })
            .ceil()
            .max(1.) as usize;
        for _ in 0..count {
            advance_grip(c, g, dt / count as f32, vel, stamina, fatigue);
            if !g.attached {
                break;
            }
        }
        surface::crossing(c);
    } else {
        walking::advance(c, delta, dt, lift, blocks, vel);
        // At a concave waterline the usual x/z slides can both run into
        // rock. Try a short step along the bank with the same collision and
        // gravity tests. Never add movement to a stationary input or jump.
        if moving
            && lift == 0.
            && before.eye.y > -0.14
            && before.eye.y < 2.18
            && (before.float || before.motion.foot)
            && (c.eye - before.eye).with_y(0.).length_squared() < steer.length_squared() * 0.05
        {
            let side = UP.cross(steer);
            for (forward, lateral) in [(0.8, 0.6), (0.8, -0.6), (0.38, 0.89), (0.38, -0.89)] {
                let mut trial = before;
                let mut speed = *vel;
                walking::advance(
                    &mut trial,
                    (steer * forward + side * lateral).with_y(delta.y),
                    dt,
                    lift,
                    blocks,
                    &mut speed,
                );
                let step = trial.eye - before.eye;
                if step.dot(steer) > steer.length_squared() * 0.23
                    && step.with_y(0.).length_squared() <= steer.length_squared() * 1.5
                    && terrain::safe(trial.eye)
                    && (!trial.motion.foot || walking::room(trial.eye))
                {
                    *c = trial;
                    *vel = speed;
                    break;
                }
            }
        }
    }
    // A failed pull may return to a swimmer's stance, but must never
    // strand the eye in solid rock or settle the feet below the lip.
    if (g.attached || was_gripping || grip || lift > 0. || before.motion.foot != c.motion.foot)
        && before.eye.y > -1.5
        && before.eye.y < 3.9
    {
        let stable = |cam: Camera| {
            terrain::safe(cam.eye)
                && (!cam.motion.foot
                    || (walking::room(cam.eye)
                        && (cam.motion.fall != 0.
                            || terrain::footing(cam.eye) <= cam.eye.y - EYE + 0.05)))
        };
        if !stable(*c) && (stable(before) || (!terrain::safe(c.eye) && terrain::safe(before.eye))) {
            *c = before;
            *g = Grip::default();
            *vel = Vec3::ZERO;
        }
        #[cfg(test)]
        assert!(
            !terrain::safe(before.eye) || terrain::safe(c.eye),
            "unsafe shore contact {:?} to {:?}",
            before.eye,
            c.eye
        );
    }
    g.last = c.eye;
}
mod inspect;
pub(super) use inspect::{review, temple_review};

// Intersect the actual faces with the mineral band at shoulder height.
// A pair of faceted ledges with a pale upper edge gives a visual cue
// without screen-space icons or a pattern of floating rings.
pub(super) fn draw(m: &mut Mesh, c: Camera) {
    if world::active().generator < 10 {
        return;
    }
    terrain::handholds(c.eye, |points, n| {
        let middle = (points[0] + points[1] + points[2]) / 3.;
        let d = middle.distance(c.eye);
        let fade = ((7. - d) * 0.61).clamp(0., 1.);
        for offset in [0.41, 0.54] {
            let mut ends = [Vec3::ZERO; 2];
            let mut count = 0;
            for i in 0..3 {
                let a = points[i];
                let b = points[(i + 1) % 3];
                let low = seam(a + UP * offset);
                let high = seam(b + UP * offset);
                if (low < 0.) != (high < 0.) && (high - low).abs() < SPACING * 0.7 && count < 2 {
                    ends[count] = a.lerp(b, low / (low - high));
                    count += 1;
                }
            }
            if count != 2 || ends[0].distance_squared(ends[1]) < 0.0009 {
                continue;
            }
            let up = (UP - n * n.y).normalize_or_zero();
            let h = fade * if offset < 0.45 { 0.044 } else { 0.018 };
            let forward = (ends[1] - ends[0]).normalize_or_zero();
            if forward.cross(up).dot(n) < 0. {
                ends.swap(0, 1)
            }
            let a = ends[0].lerp(ends[1], 0.025) + n * 0.009;
            let b = ends[1].lerp(ends[0], 0.025) + n * 0.009;
            let ridge = (a + b) * 0.5 + n * 1.47 * h;
            let amber = vec3(0.83, 0.46, 0.18);
            let cream = vec3(0.97, 0.84, 0.54);
            let v = m.v(ridge, n, amber, 52., 0.86);
            m.v(a - up * h, n, amber * 0.44, 52., 0.73);
            m.v(b - up * h, n, amber * 0.56, 52., 0.75);
            m.v(b + up * h, up, cream, 52., 1.);
            m.v(a + up * h, up, cream, 52., 1.);
            for i in 0..4 {
                m.tri(v, v + 1 + i, v + 1 + (i + 1) % 4);
            }
        }
    });
}
