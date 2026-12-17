//! One defender leaves its normal flight pocket at a time. A committed pass
//! follows a checked line to where the player WAS. The animal then traces
//! that same line back to the perch, even if the player turns or rolls.
use super::*;
use crate::island::{clearance, construction, foragers, stone, Mesh};
use crate::util::smoothstep;
use std::f32::consts::PI;

const REST: f32 = 135.;
const WARD: f32 = 3.65;
const RESPONSE: f32 = 5.4;
pub(super) fn read_quiet(value: &Value) -> f32 {
    value
        .as_u64()
        .and_then(|v| u32::try_from(v).ok())
        .map(f32::from_bits)
        .filter(|v| (0.0..=REST).contains(v))
        .unwrap_or_default()
}

pub(super) fn light_response(a: &mut Resident, lamp: Vec3, steering: &mut Vec3, effort: &mut f32) {
    let away = a.p - lamp;
    let distance = away.length();
    if distance > RESPONSE || (a.kind >= FISH) != (lamp.y < 0.) {
        return;
    }
    let radial = away.normalize_or_zero();
    let orbit = Vec3::Y.cross(radial);
    let intensity = ((RESPONSE - distance) * 0.57).clamp(0., 1.);
    if matches!(a.kind, MOTH | FISH) {
        // Moths circle the flame. Minnows hang a little farther out in
        // the light and turn as a shoal. Neither seeks the hot centre.
        let ring = if a.kind == MOTH { 0.8 } else { 1.5 };
        let goal = orbit * (0.91 + 0.24 * a.angle.cos())
            + Vec3::Y * (a.angle * 1.5).sin() * 0.36
            + radial * ((ring - distance) * 1.7).clamp(-2.5, 2.5);
        *steering = steering.lerp(goal, intensity * 0.84);
        *effort = effort.max(1.19);
        a.activity = Action::Watch;
    } else {
        *steering += (radial * 2.8 + orbit * 1.4) * intensity;
        *effort = effort.max(1. + intensity * 0.78);
        a.activity = Action::Evade;
    }
}

#[derive(Clone, Copy)]
struct Pass {
    room: usize,
    slot: u8,
    ray: bool,
    start: Vec3,
    end: Vec3,
    size: f32,
    age: f32,
    // If interrupted, return smoothly from the current point.
    fled: Option<(f32, f32)>,
}
impl Pass {
    fn id(self) -> u64 {
        ((self.room as u64) << 8) | self.slot as u64
    }
    fn windup(self) -> f32 {
        if self.ray {
            1.04
        } else {
            0.82
        }
    }
    fn rush(self) -> f32 {
        if self.ray {
            0.44
        } else {
            0.31
        }
    }
    fn contact(self) -> f32 {
        self.windup() + self.rush()
    }
    fn opening(self) -> f32 {
        if self.ray {
            1.30
        } else {
            1.08
        }
    }
    fn returning(self) -> f32 {
        self.fled
            .map_or(self.contact() + self.opening(), |(t, _)| t)
    }
    fn finish(self) -> f32 {
        self.returning() + if self.ray { 0.73 } else { 0.59 }
    }
    fn ready(self) -> bool {
        self.age < self.returning()
    }
    fn advance(self) -> f32 {
        let smooth = |x: f32| {
            let s = x.clamp(0., 1.);
            s * s * (3. - 2. * s)
        };
        let out = self.fled.map_or_else(
            || smooth((self.age - self.windup()) / self.rush()),
            |(_, s)| s,
        );
        out * (1. - smooth((self.age - self.returning()) / (self.finish() - self.returning())))
    }
    fn p(self) -> Vec3 {
        self.start.lerp(self.end, self.advance())
    }
    fn face(self) -> Vec3 {
        (self.end - self.start).normalize_or_zero()
    }
    fn time_step(&mut self, dt: f32) -> bool {
        let old = self.age;
        self.age += dt;
        self.fled.is_none() && old < self.contact() && self.age >= self.contact()
    }
    fn hits(self, p: Vec3) -> bool {
        p.distance_squared(self.end) <= if self.ray { 1.13 * 1.13 } else { 0.91 * 0.91 }
    }
    fn break_off(&mut self) {
        if self.ready() {
            self.fled = Some((self.age, self.advance()));
        }
    }
    fn pose(self, pose: &mut Pose) {
        let d = self.face();
        let side = Vec3::Y.cross(d).try_normalize().unwrap_or(Vec3::Z);
        let up = d.cross(side);
        let t = self.age - self.windup();
        let launch = smoothstep(-0.24, 0., t);
        let advance = smoothstep(0., self.rush(), t);
        let flare = advance * (1. - smoothstep(self.contact(), self.contact() + 0.29, self.age));
        let gather = launch * (1. - advance);
        let twist = smoothstep(0., 0.23, self.age - self.returning()) * PI;
        let (s, c) = twist.sin_cos();
        let pitch = if self.ray { 0.18 } else { 0.32 };
        let dir = (d * c + side * s + up * pitch * (gather - flare)).normalize_or(d);
        let weight = (self.age * 6.)
            .min(1.)
            .min(((self.finish() - self.age) * 7.).max(0.));
        let prior = vec3(pose[1][0], pose[1][1], pose[1][2]);
        // Interpolate turn around a vertical axis rather than passing
        // through a zero vector when a creature started facing away.
        let arc = if prior.dot(dir) < -0.9 { side * (PI * weight).sin() } else { Vec3::ZERO };
        let n = (prior.lerp(dir, weight) + arc).normalize_or(dir);
        pose[0] = self.p().extend(self.size).into();
        // Complete an extra stroke in the dash. The bat snaps its wings
        // together earlier, while the ray rolls the wave to the tips.
        let stroke = smoothstep(0., self.rush() * if self.ray { 1. } else { 0.72 }, t);
        pose[1] = n.extend(pose[1][3] + TAU * stroke + gather * 0.49).into();
        let call = (self.age / self.windup()).min(1.);
        let alert = if self.ready() {
            0.58 + 0.42 * (call * PI * 2.5).sin().abs()
        } else {
            0.
        };
        pose[2][0] = s * 0.91 + (1. - self.advance()) * (self.age * 7.).sin() * 0.36
            - 0.24 * gather + 0.19 * flare;
        pose[2][1] = 1.12 + gather * 0.83 + 1.14 * flare + s * 0.54;
        pose[2][2] = 1. + alert * weight * (1. - smoothstep(0.04, 0.34, self.age - self.contact()));
    }

    fn fall(self, pose: &mut Pose, hit: f32, distance: f32) {
        let t = ((self.age - hit) / (self.finish() - hit)).clamp(0., 1.);
        let fold = smoothstep(0.06, 0.79, t);
        let kick = (PI * t * 3.).sin() * (1. - t).powi(2);
        let drop = if self.ray { 0.34 } else { 0.66 };
        let start = self.start.lerp(self.end, distance);
        let p = start - Vec3::Y * drop * t * t - self.face() * (0.18 * fold);
        let dir = (self.face() - Vec3::Y * (fold * 0.84 + 0.19 * kick)).normalize_or(self.face());
        let resting_phase = if self.ray { 0.87 } else { -1.04 };
        let delta = resting_phase - pose[1][3];
        let phase = pose[1][3] + delta.sin().atan2(delta.cos()) * fold;
        pose[0] = p.extend(self.size).into();
        pose[1] = dir.extend(phase).into();
        pose[2][0] = (if self.slot & 1 == 0 { 1. } else { -1. }) * (2.32 * fold + 0.31 * kick);
        pose[2][1] = 1.83 - 1.42 * fold;
        pose[2][2] = 1. - fold;
    }
}

#[derive(Clone, Default)]
pub(super) struct Guard {
    pass: Option<Pass>,
    // Staggered scans keep the number of terrain queries bounded.
    until_scan: f32,
    peace: f32,
}
impl Guard {
    pub(super) fn pose(&self, id: u64, lamp: Option<Vec3>, pose: &mut Pose) -> bool {
        if let Some(p) = self.pass.filter(|a| a.id() == id) {
            if let Some((hit, distance)) = p.fled {
                if !crate::island::quarry::land_alive(u64::MAX - id) {
                    p.fall(pose, hit, distance);
                    return true;
                }
            }
            p.pose(pose);
        } else if let Some(l) = lamp {
            let [x, y, z, _] = pose[0];
            let weight = (1. - vec3(x, y, z).distance(l) / RESPONSE).max(0.);
            if weight > 0. {
                pose[2][2] = -weight;
            }
        }
        false
    }
}
fn chest(c: Camera) -> Vec3 {
    c.eye - Vec3::Y * if c.motion.foot { 0.29 } else { 0.11 }
}
// The last metre can contain the glowpot's own collision hull. Test rock
// all the way to the bulb, but stop checking building hulls at its edge.
fn lamp_visible(eye: Vec3, bulb: Vec3) -> bool {
    let len = eye.distance(bulb);
    let steps = (len * 4.).ceil().max(1.) as usize;
    (1..steps).all(|i| {
        let p = eye.lerp(bulb, i as f32 / steps as f32);
        terrain::safe(p) && (p.distance_squared(bulb) < 1.0 || construction::swimmable(p))
    })
}
fn corridor(a: Vec3, b: Vec3, r: f32) -> bool {
    let n = (a.distance(b) / 0.23).ceil().max(1.) as u32;
    (0..=n).all(|k| {
        let p = a.lerp(b, k as f32 / n as f32);
        terrain::chamber_clear(p, r) && construction::swimmable(p) && clearance::swimmable(p, r)
    })
}
fn seek(state: &Colonies, c: Camera) -> Option<Pass> {
    let chest = chest(c);
    let ray = c.eye.y < 0.;
    let mut best: f32 = if ray { 4.8 } else { 4.25 };
    let mut found = None;
    for (i, r) in state.rooms.iter().enumerate() {
        if r.quiet > 0. || r.center.distance_squared(c.eye) > 13. * 13. || (r.site >= 6) != ray {
            continue;
        }
        if r.lamp
            .is_some_and(|p| p.distance_squared(chest) < WARD * WARD)
        {
            continue;
        }
        for a in &r.animals {
            if a.kind != if ray { RAY } else { BAT } {
                continue;
            }
            if !crate::island::quarry::land_alive(
                u64::MAX - (((i as u64) << 8) | u64::from(a.slot)),
            ) {
                continue;
            }
            let d = a.p.distance(chest);
            if d < 1.1 || d >= best || r.lamp.is_some_and(|l| l.distance(a.p) < WARD) {
                continue;
            }
            // Keep the defender clear of the near plane even when a diver
            // looks straight up and the bat dives along the view axis.
            let stand_off = if ray { 0.92 } else { 0.82 };
            let end = chest + (a.p - chest) * (stand_off / d);
            if !corridor(a.p, end, a.radius()) || !foragers::visible(c.eye, a.p) {
                continue;
            }
            best = d;
            found = Some(Pass {
                room: i,
                slot: a.slot,
                ray,
                start: a.p,
                end,
                size: a.size,
                age: 0.,
                fled: None,
            });
        }
    }
    found
}
fn release(s: &mut Colonies, p: Pass) {
    let r = &mut s.rooms[p.room];
    r.sentry = None;
    r.quiet = r.quiet.max(12.);
    for a in &mut r.animals {
        if a.slot == p.slot {
            a.threat = p.end;
            a.alarm = 1.;
            a.fear = 1.;
            a.trust = -0.8;
            a.velocity = -p.face() * 0.83;
            a.heading = -p.face();
        }
    }
    s.guard.pass = None;
    s.guard.peace = 8.;
}
pub(in crate::island) fn rest(dt: f32) {
    CURRENT.with_borrow_mut(|s| {
        if let Some(p) = s.guard.pass {
            release(s, p);
        }
        for r in &mut s.rooms {
            r.quiet = (r.quiet - dt).max(0.);
        }
        s.guard.peace = 5.;
    });
}
#[derive(Default)]
pub(in crate::island) struct Contact {
    pub damage: u32,
    pub call: u32,
    pub near: bool,
}
pub(in crate::island) fn tick(dt: f32, c: Camera, torch: bool, playing: bool) -> Contact {
    CURRENT.with_borrow_mut(|s| {
        let mut hit = Contact::default();
        if s.rooms.is_empty() || dt <= 0. {
            return hit;
        }
        for r in &mut s.rooms {
            if r.quiet > 0. {
                r.quiet = (r.quiet - dt).max(0.);
            }
        }
        s.guard.peace = (s.guard.peace - dt).max(0.);
        s.guard.until_scan -= dt;
        if s.guard.until_scan <= 0. || s.guard.pass.is_some() {
            let scan = s.guard.until_scan <= 0.;
            if scan {
                s.guard.until_scan = 0.19;
            }
            let mut inside = false;
            let carried = (torch && c.eye.y > 0.).then_some(c.eye + c.dir() * 0.37);
            for r in &mut s.rooms {
                if r.center.distance_squared(c.eye) > 14. * 14. {
                    r.lamp = None;
                    continue;
                }
                if !scan && r.sentry.is_none() {
                    continue;
                }
                if !terrain::soffit(c.eye).is_some_and(|roof| c.eye.y < roof) {
                    r.lamp = None;
                    continue;
                }
                inside = true;
                r.lamp = carried.or_else(|| {
                    stone::light(c.eye).filter(|l| {
                        l.distance_squared(r.center) < 9. * 9. && lamp_visible(c.eye, *l)
                    })
                });
            }
            if let Some(mut pass) = s.guard.pass {
                let ward = s.rooms[pass.room]
                    .lamp
                    .is_some_and(|l| l.distance(chest(c)).min(l.distance(pass.p())) < WARD);
                if !playing
                    || !inside
                    || (c.eye.y < 0.) != pass.ray
                    || (ward && pass.age < pass.windup())
                {
                    pass.break_off();
                }
                if pass.time_step(dt) {
                    let d = chest(c);
                    if foragers::visible(c.eye, pass.end) {
                        if pass.hits(d) {
                            hit.damage = if pass.ray { 16 } else { 11 };
                        }
                        hit.near = pass.end.distance(d) < 2.5;
                    }
                }
                if pass.age >= pass.finish() {
                    release(s, pass);
                } else {
                    s.guard.pass = Some(pass);
                }
            } else if inside && playing && s.guard.peace <= 0. && carried.is_none() {
                if let Some(p) = seek(s, c) {
                    s.rooms[p.room].sentry = Some(p.slot);
                    s.guard.pass = Some(p);
                    hit.call = if p.ray { 13 } else { 12 };
                }
            }
        }
        hit
    })
}
pub(in crate::island) fn warning() -> Option<&'static str> {
    CURRENT.with_borrow(|s| {
        s.guard.pass.filter(|p| p.ready()).map(|p| {
            if p.age >= p.contact() {
                "Strike now to drive it away"
            } else if p.ray {
                "Veil ray    /    Dodge the rush"
            } else {
                "Cave bat    /    Roll or raise a torch"
            }
        })
    })
}
pub(in crate::island) fn title() -> &'static str {
    CURRENT.with_borrow(|s| {
        if s.guard.pass.is_some_and(|p| p.ray) {
            "Veil ray"
        } else {
            "Cave bat"
        }
    })
}
pub(in crate::island) fn acquire(c: Camera) -> Option<u64> {
    CURRENT.with_borrow(|s| {
        s.guard
            .pass
            .filter(|p| p.ready() && foragers::visible(c.eye, p.p()))
            .map(Pass::id)
    })
}
pub(in crate::island) fn tracked(id: u64, c: Camera) -> Option<(Vec3, f32, bool)> {
    CURRENT.with_borrow(|s| {
        let p = s.guard.pass.filter(|p| p.id() == id && p.ready())?;
        let at = p.p();
        (at.distance_squared(c.eye) < 7. * 7. && foragers::visible(c.eye, at)).then_some((
            at,
            1.,
            p.age < p.contact(),
        ))
    })
}
pub(in crate::island) fn strike(c: Camera, locked: Option<u64>, combo: usize) -> Option<bool> {
    CURRENT.with_borrow_mut(|s| {
        let mut p = s
            .guard
            .pass
            .filter(|p| p.ready() && locked.is_none_or(|id| p.id() == id))?;
        let delta = p.p() - c.eye;
        let reach = if combo == 2 { 3.08 } else { 2.48 };
        let aim = if locked.is_some() { -0.22 } else { 0.38 };
        if delta.length() > reach
            || (delta.length() > 0.85 && delta.normalize_or_zero().dot(c.dir()) < aim)
            || !foragers::visible(c.eye, p.p())
        {
            return None;
        }
        crate::island::quarry::fell_sentry(u64::MAX - p.id(), p.p(), p.ray);
        p.break_off();
        s.guard.pass = Some(p);
        s.rooms[p.room].quiet = REST;
        Some(p.ray)
    })
}

// Short echoes spread off each wing during the call, then fold down
// into a pair of streaming tips during the dive. Keep them in world space.
pub(in crate::island) fn draw(m: &mut Mesh, c: Camera) {
    if let Some(p) = CURRENT.with_borrow(|s| s.guard.pass) {
        if crate::island::quarry::land_alive(u64::MAX - p.id()) {
            echoes(m, c.eye, p);
        }
    }
}
fn echoes(m: &mut Mesh, eye: Vec3, p: Pass) {
    let head = p.p();
    let to_eye = eye - head;
    let distance = to_eye.length();
    if distance < 0.15 || !p.ready() {
        return;
    }
    let n = to_eye / distance;
    let side = Vec3::Y.cross(n).try_normalize().unwrap_or(Vec3::X);
    let up = n.cross(side);
    let ink = if p.ray {
        vec3(0.15, 0.94, 1.)
    } else {
        vec3(1., 0.52, 0.09)
    };
    let ring = p.age / p.windup();
    let size = p.size.min(distance * 0.24);
    for sign in [-1., 1.] {
        for k in 0..2 {
            let wave = ring * 2.0 - k as f32;
            let (alpha, bend) = if ring < 1. {
                let t = wave.clamp(0., 1.);
                ((PI * t).sin().max(0.), t)
            } else if k == 0 && p.age < p.contact() {
                ((PI * (p.age - p.windup()) / p.rush()).sin().max(0.), 1.)
            } else {
                continue;
            };
            if alpha < 0.01 {
                continue;
            }
            for j in 0..=22 {
                let t = j as f32 / 22.;
                let crescent = (PI * t).sin().max(0.);
                let (anchor, d) = if ring < 1. {
                    let a = 0.14 + 1.62 * t;
                    let d = side * (sign * a.sin()) + up * a.cos();
                    (head + d * (size * (1.01 + 0.54 * bend)), d)
                } else {
                    let d = side * sign;
                    (
                        head + d * size * 0.86 - p.face() * size * t * 2.
                            + up * (0.15 * size * (5. * t).sin()),
                        d,
                    )
                };
                let half = d * (0.067 * size * alpha * crescent);
                let bright = ink.lerp(Vec3::ONE, 0.52 * crescent);
                let v = m.v(anchor - half, n, ink * 0.51, 8., 1.);
                m.v(anchor, n, bright * 1.4, 8., 1.);
                m.v(anchor + half, n, ink * 0.64, 8., 1.);
                if j > 0 {
                    for i in [v, v + 1] {
                        m.quad(i - 3, i - 2, i + 1, i);
                        m.quad(i, i + 1, i - 2, i - 3);
                    }
                }
            }
        }
    }
}

// The offscreen workshop test moves a player, never the wildlife.
pub(in crate::island) fn review_approach(cam: Camera, wet: bool) -> Option<Camera> {
    CURRENT.with_borrow(|s| {
        let mut best = None;
        let mut score = f32::MAX;
        for m in atoll::islands(world::active().seed) {
            let sites = if wet {
                [9, 10, 11, 7, 8]
            } else {
                [3, 4, 5, 1, 2]
            };
            for k in sites {
                let mut c = caverns::view(cam, m, k);
                let p = c.eye;
                for j in [0, 1, 2, 3, -1, -2, 4, -3] {
                    let mut eye = if j == 0 {
                        p
                    } else {
                        caverns::spine(m, k, j as f32, 0.)
                    };
                    eye.y = if wet {
                        p.y
                    } else {
                        terrain::floor(eye.x, eye.z) + crate::island::walking::EYE
                    };
                    if !terrain::soffit(eye).is_some_and(|y| y > eye.y + 0.39)
                        || !terrain::chamber_clear(eye, 0.28)
                        || !clearance::swimmable(eye, 0.29)
                    {
                        continue;
                    }
                    c.eye = eye;
                    let Some(pass) = seek(s, c) else {
                        continue;
                    };
                    let d = pass.start - eye;
                    let cost =
                        (d.length() - if wet { 2.25 } else { 1.87 }).abs() + d.y.abs() * 0.34;
                    if cost < score {
                        score = cost;
                        c.look(eye, pass.start);
                        c.eye = eye;
                        c.float = false;
                        c.motion.foot = !wet;
                        c.fov = 59.;
                        best = Some(c);
                    }
                }
                if score < 0.8 {
                    return best;
                }
            }
        }
        best
    })
}
pub(in crate::island) fn review_clock() -> Option<(f32, f32)> {
    CURRENT.with_borrow(|s| s.guard.pass.map(|p| (p.age, p.contact())))
}
pub(in crate::island) fn review_resting() -> bool {
    CURRENT.with_borrow(|s| s.rooms.iter().any(|r| r.quiet > REST - 4.))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pass(ray: bool) -> Pass {
        Pass {
            room: 0,
            slot: 3,
            ray,
            start: Vec3::Z * 3.,
            end: Vec3::Z * 0.61,
            size: 0.31,
            age: 0.,
            fled: None,
        }
    }
    #[test]
    fn defender_flares_at_contact_and_drops_from_the_point_of_impact() {
        for mut p in [pass(true), pass(false)] {
            let mut pose = [[0.; 4]; 3];
            pose[1][2] = 1.;
            p.age = p.contact();
            p.pose(&mut pose);
            assert!(Vec3::from_slice(&pose[0]).abs_diff_eq(p.end, 0.0001));
            assert!(pose[2][1] > 2.);
            p.break_off();
            let (hit, distance) = p.fled.unwrap();
            p.fall(&mut pose, hit, distance);
            assert!(Vec3::from_slice(&pose[0]).abs_diff_eq(p.end, 0.0001));
            p.age = p.finish() - 0.04;
            p.fall(&mut pose, hit, distance);
            assert!(pose[0][1] < p.end.y - 0.20);
            assert!(pose[2][0].abs() > 2.);
            assert!(Vec3::from_slice(&pose[1]).is_normalized());
        }
    }
    #[test]
    fn attacks_commit_once_and_cannot_follow_a_roll() {
        for ray in [false, true] {
            for dt in [0.008, 0.0166, 0.031, 0.08, 0.145] {
                let mut p = pass(ray);
                let mut contacts = 0;
                while p.age <= p.finish() {
                    if p.time_step(dt) {
                        contacts += 1;
                        assert!(p.age >= p.windup() + p.rush());
                        assert!(p.hits(Vec3::ZERO));
                        assert!(!p.hits(Vec3::X * 1.47));
                    }
                    let q = p.p();
                    assert!(q.z >= p.end.z - 0.00001 && q.z <= p.start.z + 0.00001);
                }
                assert_eq!(contacts, 1);
                assert!(p.p().abs_diff_eq(p.start, 0.00001));
            }
        }
    }
    #[test]
    fn interruption_never_hits_and_follows_the_same_line_back() {
        for mut p in [pass(true), pass(false)] {
            p.age = p.windup() + p.rush() * 0.66;
            let hit_at = p.p();
            p.break_off();
            assert_eq!(hit_at, p.p());
            while p.age < p.finish() {
                assert!(!p.time_step(0.044));
                assert!(!p.ready());
            }
            assert!(p.p().abs_diff_eq(p.start, 0.00001));
        }
    }
    #[test]
    fn cave_call_mesh_stays_finite_from_above_and_below() {
        for mut p in [pass(true), pass(false)] {
            p.age = p.windup() * 0.3;
            for d in [Vec3::Y, -Vec3::Y, Vec3::Z, Vec3::X] {
                let mut m = Mesh::default();
                echoes(&mut m, p.start + d, p);
                assert_eq!(m.vtx.len(), 138);
                assert!(m
                    .vtx
                    .iter()
                    .all(|v| Vec3::from(v.p).is_finite() && Vec3::from(v.n).is_normalized()));
                assert!(m.idx.iter().all(|&k| (k as usize) < m.vtx.len()));
            }
        }
    }
    #[test]
    fn old_or_corrupted_cooldowns_are_safe() {
        for n in [f32::NAN, f32::INFINITY, -1., REST + 1.] {
            assert_eq!(read_quiet(&json!(n.to_bits())), 0.);
        }
        assert_eq!(read_quiet(&Value::Null), 0.);
        assert_eq!(read_quiet(&json!(REST.to_bits())), REST);
    }
    #[test]
    fn glowpot_wards_the_player_and_the_perch() {
        let spec = world::active();
        if spec.generator < 11 {
            return;
        }
        let mut colony = Colonies::load("ward", spec, &Value::Null);
        let cam = CURRENT.with_borrow_mut(|before| std::mem::replace(before, colony));
        let eye = review_approach(Camera::new(), false).expect("dry bat chamber");
        colony = CURRENT.with_borrow_mut(|s| std::mem::replace(s, cam));
        let defender = seek(&colony, eye).expect("an unlit tunnel is contested");
        for room in &mut colony.rooms {
            room.lamp = Some(eye.eye - Vec3::Y * 0.23);
        }
        assert!(seek(&colony, eye).is_none());
        let room = &mut colony.rooms[defender.room];
        // Even when the hiker steps out of the light, a guardian on a lit
        // perch must be free to stay back instead of launching a charge.
        room.lamp = Some(defender.start);
        assert!(seek(&colony, eye).is_none_or(|p| p.id() != defender.id()));
        colony.rooms[defender.room].lamp = None;
        assert_eq!(seek(&colony, eye).unwrap().id(), defender.id());
    }
    #[test]
    fn moths_seek_light_bats_break_away() {
        let mut room = Room::generate(atoll::islands(world::active().seed)[0], 1);
        let mut a = room.animals.pop().unwrap();
        for k in [BAT, RAY, MOTH, FISH] {
            a.kind = k;
            a.p = Vec3::Z * 2.9 + Vec3::Y * (if k >= FISH { -3. } else { 2. });
            let mut dir = Vec3::ZERO;
            let mut effort = 0.99;
            let light = a.p - Vec3::Z * 2.9;
            light_response(&mut a, light, &mut dir, &mut effort);
            assert_eq!(dir.z > 0., matches!(k, BAT | RAY));
            assert!(effort > 1.);
        }
    }
}
