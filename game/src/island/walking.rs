//! Locomotion at the water's edge. A fixed datum, with hysteresis, keeps
//! passing waves from switching the player's stance every few seconds.
use super::*;
pub(super) const EYE: f32 = 1.62;
const STAND: f32 = -1.17;
const FLOAT: f32 = -1.36;
fn room(eye: Vec3) -> bool {
    construction::room(eye)
        && terrain::safe(eye)
        && [0., 0.52, 1.1].iter().all(|&drop| {
            let q = eye - Vec3::Y * drop;
            terrain::resolve(q, 0.23).distance_squared(q) < 1e-6 && clearance::swimmable(q, 0.19)
        })
}
pub(super) fn valid(c: Camera) -> bool {
    let p = c.eye;
    !c.float
        && p.is_finite()
        && p.x.abs().max(p.z.abs()) <= world::bound()
        && p.y >= -1.2
        && p.y <= 110.
        && room(p)
}
// The flank of a freshly dug moat may be steeper than a walkable beach.
// On a forward jump, look for a short pull-up onto the nearest usable
// bank. Require clearance above the swimmer and along the whole arc,
// including the space under bridges. Never let a cave floor act as a lip.
fn bank(c: &mut Camera, inc: Vec3) -> bool {
    let Some(dir) = inc.with_y(0.).try_normalize() else {
        return false;
    };
    let Some(soil) = terrain::digging::mask() else {
        return false;
    };
    let mut disturbed = false;
    for step in 0..=12 {
        let p = c.eye + dir * (step as f32 * 0.12);
        let y = terrain::floor(p.x, p.z);
        disturbed |= soil.contains(p.with_y(y));
        if !disturbed || y < STAND || step < 2 {
            continue;
        }
        let eye = p.with_y(y + EYE);
        let rise = eye.y - c.eye.y;
        if rise > 2.12 || y > 0.87 {
            break;
        }
        if rise <= 0. || !room(eye) {
            continue;
        }
        let top = c.eye.with_y(eye.y);
        let hops = (rise / 0.12).ceil() as usize;
        if !(1..=hops).all(|n| {
            let q = c.eye.lerp(top, n as f32 / hops as f32);
            construction::swimmable(q) && terrain::safe(q) && clearance::swimmable(q, 0.23)
        }) {
            break;
        }
        if !(0..step).all(|i| room(top.lerp(eye, i as f32 / step as f32))) {
            continue;
        }
        c.eye = eye;
        c.float = false;
        c.motion.foot = true;
        c.motion.fall = 0.;
        c.motion.jump_held = true;
        c.motion.tracking = false;
        return true;
    }
    false
}
// Check only the surface reachable from this side. In particular the
// opposite side of a cave roof or pier cannot lift a diver onto dry land.
fn stand(c: &mut Camera, inc: Vec3, jump: bool) -> bool {
    let p = c.eye + inc.with_y(0.);
    if let Some(y) = construction::board(p, jump) {
        let eye = p.with_y(y + EYE);
        if room(eye) {
            c.eye = eye;
            c.float = false;
            c.motion.foot = true;
            c.motion.fall = 0.;
            c.motion.jump_held = jump;
            c.motion.tracking = false;
            return true;
        }
    }
    if jump && c.float && bank(c, inc) {
        return true;
    }
    let h = terrain::walking_height(p);
    if !(STAND..=0.02).contains(&h)
        || (h + EYE - c.eye.y).abs() > 0.66
        || (terrain::floor(p.x, p.z) < h - 0.3 && !temples::reserved(p))
    {
        return false;
    }
    let eye = p.with_y(h + EYE);
    if !room(eye) {
        return false;
    }
    c.eye = eye;
    c.float = false;
    c.motion.foot = true;
    c.motion.fall = 0.;
    c.motion.jump_held = jump;
    c.motion.tracking = false;
    true
}
// A slow descent into a trench lets the player float. A fall from its
// bank preserves momentum through the waterline, like diving off a pier.
fn enter_water(floor: f32, y: f32, fall: f32, wave: f32) -> Option<(f32, bool)> {
    if floor >= FLOAT || fall > 0. {
        return None;
    }
    if fall < -3.3 {
        return (y <= wave - 0.02).then_some((y, false));
    }
    (y <= wave.max(0.) + 0.26).then_some((y.max(wave + 0.21), true))
}
fn try_step(c: &mut Camera, dx: Vec3, dt: f32, grounded: bool) -> bool {
    let p = c.eye + dx;
    if p.x.abs().max(p.z.abs()) > world::bound() {
        return false;
    }
    let floor = construction::support(p, terrain::walking_height(p));
    let support = floor + EYE;
    let mut y = c.eye.y + c.motion.fall * dt;
    if support > c.eye.y + if grounded { 0.32 } else { 0.24 } {
        return false;
    }
    let land = (grounded && support > c.eye.y - 0.18 || y <= support) && c.motion.fall <= 0.;
    if land {
        y = support;
    }
    let q = p.with_y(y);
    let wave = wave(p.x, p.z, c.t, c.rain);
    if let Some((y, floating)) = enter_water(floor, y, c.motion.fall, wave) {
        let next = p.with_y(y);
        if !construction::swimmable(next)
            || !terrain::safe(next)
            || !clearance::swimmable(next, 0.2)
        {
            return false;
        }
        c.motion.foot = false;
        c.float = floating;
        c.motion.tracking = c.float;
        c.eye = next;
        return true;
    }
    if !room(q) {
        return false;
    }
    c.eye = q;
    if land {
        c.motion.fall = 0.
    }
    true
}
pub(super) fn advance(
    c: &mut Camera,
    delta: Vec3,
    dt: f32,
    lift: f32,
    blocks: &[(Vec3, f32)],
    velocity: &mut Vec3,
) {
    let jump = lift > 0.55;
    // Prefer stepping onto a bank or ladder. Out in open water a new press
    // gives a short upward impulse, with planar steering throughout.
    if !c.motion.foot && c.float && c.motion.fall == 0. && jump && !c.motion.jump_held {
        if stand(c, delta.with_y(0.), true) {
            velocity.y = 0.;
            return;
        }
        c.motion.fall = 4.35;
        c.motion.jump_held = true;
        c.motion.emerged = c.t;
    }
    if !c.motion.foot && c.float && c.motion.fall != 0. {
        let y = c.eye.y;
        let lift_speed = c.motion.fall;
        c.steer(delta.with_y(0.), blocks, false);
        let sea = c.sea();
        let height = y + lift_speed * dt - 7.9 * dt * dt;
        let next = c.eye.with_y(height);
        let safe = terrain::safe(next)
            && construction::swimmable(next)
            && clearance::swimmable(next, 0.17);
        if safe && height > sea + 0.29 && lift >= 0. {
            c.eye = next;
            c.motion.fall = (lift_speed - dt * 15.8).max(-7.);
            if c.motion.fall == 0. {
                c.motion.fall = -0.0001
            }
        } else {
            c.motion.fall = 0.;
            c.motion.tracking = true;
            c.motion.immersed = c.t;
        }
        c.motion.jump_held = jump;
        surface::crossing(c);
        return;
    }
    if !c.motion.foot && (!jump || !c.float) {
        c.motion.jump_held = false;
        c.motion.fall = 0.
    }

    if !c.motion.foot && !c.float && c.eye.y < -0.82 {
        c.steer(delta, blocks, lift > 0.);
        return;
    }
    let steps = ((delta.length() / 0.065).max(dt * 125.)).ceil().max(1.) as usize;
    let part = delta / steps as f32;
    let dx = part.with_y(0.);
    let tick = dt / steps as f32;
    for i in 0..steps {
        if !c.motion.foot {
            if lift >= 0. && (c.float || c.eye.y > -0.12) && stand(c, dx, jump) {
                velocity.y = 0.;
                continue;
            }
            c.steer(part * (steps - i) as f32, blocks, lift > 0.);
            return;
        }
        let grounded = c.motion.fall == 0.;
        if jump && !c.motion.jump_held && grounded {
            c.motion.fall = 5.35;
        }
        c.motion.jump_held = jump;
        c.motion.fall = (c.motion.fall - 15.6 * tick).max(-22.);
        let (first, second) = if dx.x.abs() > dx.z.abs() {
            (dx.with_z(0.), dx.with_x(0.))
        } else {
            (dx.with_x(0.), dx.with_z(0.))
        };
        if !try_step(c, dx, tick, grounded)
            && (first == Vec3::ZERO || !try_step(c, first, tick, grounded))
            && (second == Vec3::ZERO || !try_step(c, second, tick, grounded))
            && !try_step(c, Vec3::ZERO, tick, grounded)
        {
            c.motion.fall = 0.;
        }
        if !c.motion.foot {
            velocity.y = if c.float {
                0.
            } else {
                (c.motion.fall * 0.57).max(-6.4)
            };
            c.motion.fall = 0.;
            break;
        }
    }
    surface::crossing(c);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wading_floating_and_plunging_use_the_edited_floor() {
        for crest in [-0.6, 0., 0.6] {
            assert_eq!(enter_water(STAND, STAND + EYE, -0.1, crest), None);
            let bottom = FLOAT - 0.04;
            let (y, afloat) = enter_water(bottom, bottom + EYE, -0.1, crest).unwrap();
            assert!(afloat && y >= crest + 0.21);
            assert_eq!(enter_water(-4.9, crest + 0.03, -5.1, crest), None);
            assert_eq!(
                enter_water(-4.9, crest - 0.03, -5.1, crest),
                Some((crest - 0.03, false))
            );
            assert_eq!(enter_water(-4.9, crest, 1.2, crest), None);
        }
    }
}
