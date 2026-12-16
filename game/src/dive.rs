//! Native Moonveil pilot. All manual, landmark, orbit and return views use
//! the same camera projection and the same connected underwater volume.
use crate::scene::{env::Scenery, Camera, Reef};
use glam::{vec3, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

pub(crate) mod water;
use water::Water;

pub const STOPS: [&str; 6] = [
    "Pearl Court",
    "Violet Garden",
    "Moon Arch",
    "The Wreck",
    "Far Side",
    "Nacre Garden",
];

pub const COURT_STOPS: [&str; 6] = [
    "Threshold",
    "Marble Court",
    "Regent’s Step",
    "The Oar Bed",
    "Jade Passage",
    "High Steps",
];
const COURT_HOME: Vec3 = Vec3::new(1., -0.86, -45.);
const COURT_AIM: Vec3 = Vec3::new(0., -2.2, -55.);
pub const KELP_STOPS: [&str; 6] = [
    "Lantern Run",
    "Diving Bell",
    "Moss’s Pool",
    "Steam Tug",
    "Needle Arch",
    "Sun Canopy",
];
pub const PACIFIC_STOPS: [&str; 6] = [
    "Kelp Channel",
    "Weather Buoy",
    "Skipper’s Shelf",
    "Flying Boat",
    "Clam Garden",
    "Blue Drop",
];
pub const LAGOON_STOPS: [&str; 6] = [
    "Pacific Pass",
    "Beach Chair",
    "Poppy’s Pool",
    "Outrigger",
    "Sunburst Garden",
    "Tide Arch",
];
pub(crate) fn lagoon_stop(i: usize) -> (Vec3, Vec3) {
    match i {
        0 => (vec3(0., -0.36, -222.), vec3(0., -0.36, -205.)),
        1 => (vec3(-1.45, -1.4, -228.), vec3(-4.3, -2.73, -232.8)),
        2 => (vec3(3.1, -2.86, -228.6), vec3(4.1, -3.48, -232.)),
        3 => (vec3(0.42, 0.54, -234.6), vec3(0., -0.91, -250.)),
        4 => (vec3(-1.42, 0.13, -223.52), vec3(-6.98, -1.62, -226.46)),
        _ => (vec3(10., -0.6, -235.7), vec3(10., -0.6, -244.5)),
    }
}
pub const EMBER_STOPS: [&str; 6] = [
    "Lagoon Pass",
    "Stone Lantern",
    "Cinder’s Shelf",
    "Research Sub",
    "Firelace Garden",
    "Black Smokers",
];
pub(crate) fn ember_stop(i: usize) -> (Vec3, Vec3) {
    match i {
        0 => (vec3(0., -0.42, -296.), vec3(0., -0.42, -282.)),
        1 => (vec3(-1.15, -1.95, -302.7), vec3(-4.65, -2.93, -308.7)),
        2 => (vec3(3.04, -3.38, -303.96), vec3(4.2, -4.52, -307.6)),
        3 => (vec3(-2.2, -1.3, -318.2), vec3(0.3, -3.42, -328.7)),
        4 => (vec3(-0.4, -1.43, -299.96), vec3(-5.54, -2.0, -304.6)),
        _ => (vec3(5.4, -1.7, -312.7), vec3(9.6, -0.44, -317.)),
    }
}
pub const ABYSS_STOPS: [&str; 6] = [
    "Ember Gate",
    "Tide Clock",
    "Tuft’s Bank",
    "Whale Fall",
    "Midnight Choir",
    "Crystal Spires",
];
pub(crate) fn abyss_stop(i: usize) -> (Vec3, Vec3) {
    match i {
        0 => (vec3(-12., -0.48, -374.), vec3(-12., -0.48, -351.)),
        1 => (vec3(-2.27, -1.43, -383.), vec3(-4.65, -2.38, -388.7)),
        2 => (vec3(3.04, -3.43, -383.96), vec3(4.2, -4.62, -387.6)),
        3 => (vec3(-1.3, -1.5, -398.), vec3(0., -3.86, -409.7)),
        4 => (vec3(-0.4, -1.43, -379.96), vec3(-5.54, -2.0, -384.6)),
        _ => (vec3(5., -1.15, -391.), vec3(9.4, -1.4, -396.)),
    }
}
fn area(z: f32) -> Reef {
    if z < -356. {
        Reef::Abyss
    } else if z < -281. {
        Reef::Ember
    } else if z < -207. {
        Reef::Lagoon
    } else if z < -141. {
        Reef::Pacific
    } else if z < -87. {
        Reef::Kelp
    } else if z < -38. {
        Reef::Ruins
    } else {
        Reef::Moonveil
    }
}
fn opening(reef: Reef) -> (Vec3, Vec3, f32) {
    match reef {
        Reef::Abyss => (vec3(0., 0., -378.), vec3(0., -1.95, -394.), 52.),
        Reef::Ember => (vec3(0., 0., -298.), vec3(0., -1.95, -314.), 51.),
        Reef::Lagoon => (vec3(0., 0., -223.), vec3(0., -1.35, -237.), 52.),
        Reef::Pacific => (vec3(0., 0., -151.), vec3(0., -1.8, -166.), 50.),
        Reef::Kelp => (vec3(0., 0., -95.), vec3(0., -1.91, -111.), 52.),
        Reef::Ruins => (COURT_HOME, COURT_AIM, 49.),
        _ => (HOME, AIM, DRIFT_FOV),
    }
}
pub(crate) fn pacific_stop(i: usize) -> (Vec3, Vec3) {
    match i {
        0 => (vec3(-11.5, -0.48, -151.), vec3(-11.5, -0.48, -135.)),
        1 => (vec3(-0.7, -2., -155.9), vec3(-4.5, -3., -161.8)),
        2 => (vec3(5.4, -3., -157.2), vec3(3.9, -4.24, -161.68)),
        3 => (vec3(0., -0.5, -166.), vec3(1.2, -3.5, -179.5)),
        4 => (vec3(-1.66, -2.0, -154.41), vec3(-4.4, -3.25, -156.9)),
        _ => (vec3(1., -2., -189.), vec3(-0.4, -6.4, -198.)),
    }
}
pub(crate) fn kelp_stop(i: usize) -> (Vec3, Vec3) {
    match i {
        0 => (vec3(-11.5, -0.5, -95.), vec3(-11.5, -0.5, -81.)),
        1 => (vec3(0., -1.9, -102.8), vec3(-4., -3., -108.)),
        2 => (vec3(4.9, -3.52, -102.), vec3(3., -4.31, -106.)),
        3 => (vec3(1.3, -0.55, -114.8), vec3(0.6, -3.2, -126.)),
        4 => (vec3(0., -1., -107.), vec3(0., -1., -116.)),
        _ => (vec3(0., 3.8, -105.), vec3(7., 5.4, -101.)),
    }
}
pub(crate) fn court_stop(i: usize) -> (Vec3, Vec3) {
    match i {
        0 => (vec3(7.5, -1.5, -39.6), vec3(6., -4.4, -44.)),
        1 => (vec3(1.7, -1.45, -50.9), vec3(-3., -1.87, -55.)),
        2 => (vec3(5.8, -3.38, -49.3), vec3(4., -4.23, -53.)),
        3 => (vec3(5.35, 1.2, -61.8), vec3(4.3, -3.75, -72.)),
        4 => (vec3(-11.6, -0.4, -53.), vec3(-11.6, -0.4, -60.5)),
        _ => (vec3(14., 3., -48.), vec3(-1., -2., -58.)),
    }
}
const HOME: Vec3 = Vec3::new(0., 0.72, 16.);
const AIM: Vec3 = Vec3::new(0., -1.03, 0.);
const ANGLE: f32 = 1.55;
const DIVE_FOV: f32 = 58.;
const DRIFT_FOV: f32 = 40.;
pub(crate) fn stop(i: usize) -> (Vec3, Vec3) {
    match i {
        0 => (vec3(0.33, -2.86, 6.46), vec3(-1.16, -4.08, -0.28)),
        1 => (vec3(-4.12, -0.19, 6.96), vec3(-14.2, -1.88, 7.58)),
        // Holding forward from here swims below the arch and out the other side.
        2 => (vec3(10.6, -1., -7.58), vec3(10.6, -1., -20.08)),
        3 => (vec3(-3.65, -0.82, -10.86), vec3(-1.91, -1.92, -20.45)),
        4 => (vec3(7.06, 1.14, -33.27), vec3(6., -1.91, -18.2)),
        _ => (vec3(0., -0.32, 10.63), vec3(-0.18, -2.29, 20.7)),
    }
}
fn wrap(angle: f32) -> f32 {
    (angle + PI).rem_euclid(TAU) - PI
}
fn angles(v: Vec3) -> Vec2 {
    Vec2::new(
        v.x.atan2(-v.z),
        v.y.atan2(v.x.hypot(v.z)).clamp(-ANGLE, ANGLE),
    )
}
fn axis(a: Vec2) -> Vec3 {
    vec3(a.x.sin() * a.y.cos(), a.y.sin(), -a.x.cos() * a.y.cos())
}
fn follow(a: &mut Vec2, b: Vec2, k: f32) {
    a.x = wrap(a.x + wrap(b.x - a.x) * k);
    a.y += (b.y - a.y) * k;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Drift,
    Swim,
    Held,
    Returning,
}
pub struct Dive {
    pub(crate) lens: crate::tune::camera::CameraSettings,
    pub(crate) water: std::sync::Arc<Water>,
    mode: Mode,
    pos: Vec3,
    gaze: Vec2,
    velocity: Vec3,
    fov: f32,
    phase: f32,
    blocked_time: f32,
    path: Vec<Vec3>,
    back_speed: f32,
}
impl Dive {
    pub fn new(scene: &Scenery) -> Self {
        let water = Water::bake(scene);
        Self {
            lens: Default::default(),
            water: std::sync::Arc::new(water),
            mode: Mode::Drift,
            pos: HOME,
            gaze: angles(AIM - HOME),
            velocity: Vec3::ZERO,
            fov: DRIFT_FOV,
            phase: 0.,
            blocked_time: 0.,
            path: Vec::new(),
            back_speed: 0.,
        }
    }
    pub fn status(&self) -> &'static str {
        match self.mode {
            Mode::Drift => "Drift",
            Mode::Swim => "Swim",
            Mode::Held => "Held",
            Mode::Returning => "Returning",
        }
    }
    pub(crate) fn fish_clear(&self, p: Vec3) -> bool {
        self.water.clear(p)
    }
    pub fn blocked(&self) -> bool {
        self.blocked_time > 0.
    }
    fn bearing(&self) -> Vec2 {
        let (_, _, pan, tilt, _) = self.lens.cove();
        Vec2::new(self.gaze.x + pan, (self.gaze.y + tilt).clamp(-ANGLE, ANGLE))
    }
    pub fn camera(&self, aspect: f32) -> Camera {
        let (_, zoom, _, _, _) = self.lens.cove();
        let fov = self.fov * (1.778 / aspect.max(0.2)).powf(0.27).clamp(0.84, 1.27) / zoom;
        Camera::framed(
            aspect.max(0.2),
            self.pos,
            self.pos + axis(self.bearing()),
            fov.to_radians(),
        )
    }
    pub fn swim(&mut self) {
        if self.mode != Mode::Swim {
            // A manual interruption can occur exactly on a grid face while
            // following a blended segment. Re-acquire a connected water cell.
            if !self.water.clear(self.pos) {
                self.pos = self.water.reachable(self.pos);
            }
            self.mode = Mode::Swim;
            self.path.clear();
            self.velocity = Vec3::ZERO;
        }
    }
    /// Leave the current composition on the desktop. Inertia and any
    /// pending return route end here. Animation time is owned by the scene.
    pub fn hold(&mut self) {
        self.mode = Mode::Held;
        self.path.clear();
        self.velocity = Vec3::ZERO;
        self.blocked_time = 0.;
        self.back_speed = 0.;
    }
    /// Store the camera's native lens, before applying aspect correction.
    pub fn held_pose(&self) -> Option<[f32; 6]> {
        (self.mode == Mode::Held).then_some([
            self.pos.x,
            self.pos.y,
            self.pos.z,
            self.gaze.x,
            self.gaze.y,
            self.fov,
        ])
    }
    /// Reject stale or malformed poses without moving the current camera.
    /// Geometry may have changed since the user set this wallpaper.
    pub fn restore_pose(&mut self, pose: [f32; 6]) -> bool {
        let [x, y, z, yaw, pitch, fov] = pose;
        let pos = vec3(x, y, z);
        if !pose.into_iter().all(f32::is_finite)
            || yaw.abs() > PI
            || pitch.abs() > ANGLE
            || !(DRIFT_FOV..=DIVE_FOV).contains(&fov)
            || !self.water.clear(pos)
        {
            return false;
        }
        self.pos = pos;
        self.gaze = Vec2::new(yaw, pitch);
        self.fov = fov;
        self.hold();
        true
    }
    pub fn reef(&self) -> Reef {
        area(self.pos.z)
    }
    pub fn ruins(&self) -> bool {
        self.reef() == Reef::Ruins
    }
    pub fn neighbour(&self, step: usize) -> Reef {
        use Reef::*;
        const SITES: [Reef; 7] = [Moonveil, Ruins, Kelp, Pacific, Lagoon, Ember, Abyss];
        let i = SITES.iter().position(|&r| r == self.reef()).unwrap_or(0);
        SITES[(i + step) % SITES.len()]
    }
    pub fn adjacent(&self, next: bool) -> Reef {
        self.neighbour(if next { 1 } else { 6 })
    }
    pub fn home(&mut self) {
        self.select_site(self.reef());
    }
    pub fn select_reef(&mut self, ruins: bool) {
        self.select_site(if ruins { Reef::Ruins } else { Reef::Moonveil });
    }
    pub fn select_site(&mut self, reef: Reef) {
        let (eye, aim, fov) = opening(reef);
        self.path.clear();
        self.phase = 0.;
        self.mode = Mode::Drift;
        self.pos = eye;
        self.gaze = angles(aim - eye);
        self.fov = fov;
        self.velocity = Vec3::ZERO;
        self.blocked_time = 0.;
        self.back_speed = 0.;
    }
    pub fn drift(&mut self) {
        if !matches!(self.mode, Mode::Swim | Mode::Held) {
            return;
        }
        self.mode = Mode::Returning;
        self.path = self.water.route(self.pos, opening(self.reef()).0);
        self.velocity = Vec3::ZERO;
        self.blocked_time = 0.;
        self.back_speed = 0.;
    }
    pub fn inspect(&mut self, eye: Vec3, yaw_radians: f32, pitch_radians: f32) {
        self.swim();
        self.pos = self.water.reachable(eye);
        self.gaze = Vec2::new(wrap(yaw_radians), pitch_radians.clamp(-ANGLE, ANGLE));
        self.velocity = Vec3::ZERO;
        self.fov = DIVE_FOV;
        self.blocked_time = 0.;
    }
    pub fn jump(&mut self, index: usize) {
        let (eye, aim) = match (self.reef(), index) {
            // The west swim lane has two directions in the middle reefs.
            (Reef::Kelp, 6) => (vec3(-11.5, -0.48, -119.), vec3(-11.5, -0.48, -131.)),
            (Reef::Ruins, 6) => (vec3(10.6, -1., -41.), vec3(10.6, -1., -28.)),
            (Reef::Pacific, 6) => (vec3(0., -0.36, -192.), vec3(0., -0.36, -214.)),
            (Reef::Lagoon, 6) => (vec3(0., -0.42, -266.), vec3(0., -0.42, -283.)),
            (Reef::Ember, 6) => (vec3(-12., -0.48, -339.), vec3(-12., -0.48, -362.)),
            (_, 6..) => return,
            (Reef::Abyss, _) => abyss_stop(index),
            (Reef::Ember, _) => ember_stop(index),
            (Reef::Lagoon, _) => lagoon_stop(index),
            (Reef::Pacific, _) => pacific_stop(index),
            (Reef::Kelp, _) => kelp_stop(index),
            (Reef::Ruins, _) => court_stop(index),
            _ => stop(index),
        };
        self.inspect(eye, 0., 0.);
        self.gaze = angles(aim - self.pos);
    }
    pub fn feed_spot(&self, ray: Vec3, aim: f32) -> Option<Vec3> {
        let mut spot = None;
        let mut d = 0.16f32;
        while d <= aim.min(28.) + 0.08 {
            let point = self.pos + ray * d;
            if !self.water.clear(point) {
                break;
            }
            if d >= 0.67 {
                spot = Some(point);
            }
            d += 0.13;
        }
        spot
    }
    pub fn tick(&mut self, dt: f32, local: Vec3, look: Vec2, fast: bool) {
        if !dt.is_finite() || !local.is_finite() || !look.is_finite() {
            return;
        }
        if local.length_squared() > 0.000001 || look.length_squared() > 1e-12 {
            self.swim();
        }
        let dt = dt.clamp(0., 0.12);
        self.blocked_time = (self.blocked_time - dt).max(0.);
        if self.mode == Mode::Swim {
            self.gaze.x = wrap(self.gaze.x + look.x);
            self.gaze.y = (self.gaze.y + look.y).clamp(-ANGLE, ANGLE);
        }
        let sub = (dt * 90.).ceil().max(1.) as usize;
        for _ in 0..sub {
            let dt = dt / sub as f32;
            match self.mode {
                Mode::Held => return,
                Mode::Drift => {
                    // Rails are local to the home lagoon. A free swim or
                    // saved framing always wins over a moving camera mode.
                    let (mode, _, _, _, pace) = self.lens.cove();
                    if mode == 3 {
                        return;
                    }
                    let rate = if mode == 0 { 1. } else { pace };
                    self.phase = (self.phase + dt * 0.065 * rate).rem_euclid(TAU);
                    let k = self.phase;
                    let x = match mode {
                        1 => -0.36 * k.sin(),
                        2 => -5.2 * k.sin(),
                        _ => -4.0 * k.sin(),
                    };
                    let depth = (1. - k.cos()) * 0.5;
                    let court = self.reef() != Reef::Moonveil;
                    let (home, aim, fov) = opening(self.reef());
                    let p = if court {
                        home + vec3(
                            x * 0.49,
                            -depth * 0.35 + 0.08 * (k * 2.).sin(),
                            -depth * 1.32,
                        )
                    } else {
                        vec3(
                            x,
                            0.72 - depth * 1.21 + 0.07 * (2. * k).sin(),
                            16. - depth
                                * match mode {
                                    1 => 4.8,
                                    2 => 2.1,
                                    _ => 3.87,
                                },
                        )
                    };
                    if self.water.clear(p) {
                        self.pos = p;
                    }
                    let offset = if mode == 2 { 0. } else { x * 0.50 };
                    let goal = angles(
                        aim + if court {
                            vec3(offset * 0.24, -depth * 0.14, 0.)
                        } else {
                            vec3(offset, -depth * 0.56, 0.)
                        } - self.pos,
                    );
                    follow(&mut self.gaze, goal, 1. - (-dt * 8.).exp());
                    self.fov = fov + depth * 2.85;
                }
                Mode::Swim => {
                    let bearing = self.bearing();
                    let forward = axis(bearing);
                    let right = vec3(bearing.x.cos(), 0., bearing.x.sin());
                    let direction = (forward * local.z + right * local.x + Vec3::Y * local.y)
                        .clamp_length_max(1.);
                    let speed = if fast { 7.2 } else { 3.15 };
                    let damping = if local == Vec3::ZERO { 8.7 } else { 5.8 };
                    self.velocity = self
                        .velocity
                        .lerp(direction * speed, 1. - (-dt * damping).exp());
                    if self.water.move_eye(&mut self.pos, &mut self.velocity, dt) {
                        self.blocked_time = 0.31;
                    }
                    self.fov += (DIVE_FOV - self.fov) * (1. - (-dt * 3.9).exp());
                }
                Mode::Returning => {
                    let (home, aim, fov) =
                        opening(area(self.path.first().copied().unwrap_or(self.pos).z));
                    let homeward = angles(aim - home);
                    let dist = self.pos.distance(home);
                    let target = if dist < 3.5 {
                        homeward
                    } else {
                        let mut aim = angles(*self.path.last().unwrap_or(&home) - self.pos);
                        aim.y = aim.y.clamp(-0.59, 0.59);
                        let blend = ((7. - dist) / 3.5).clamp(0., 1.);
                        follow(&mut aim, homeward, blend * blend * (3. - 2. * blend));
                        aim
                    };
                    // Avoid a whip pan when the return heading points away from
                    // the wallpaper, particularly just after crossing the arch.
                    let turn = Vec2::new(wrap(target.x - self.gaze.x), target.y - self.gaze.y);
                    self.gaze += (turn * (1. - (-dt * 3.45).exp())).clamp_length_max(1.72 * dt);
                    self.gaze.x = wrap(self.gaze.x);
                    self.fov += (fov + (DIVE_FOV - fov) * (dist / 14.).min(1.) - self.fov)
                        * (1. - (-dt * 3.7).exp());
                    // Brake before corners. A sharp change in travel direction
                    // should never involve a full-speed sideways jump.
                    let mut speed_limit = 6.58f32.min(0.25 + dist * 1.47);
                    if self.path.len() > 1 {
                        let elbow = self.path[self.path.len() - 1];
                        let exit = self.path[self.path.len() - 2];
                        let a = (elbow - self.pos).normalize_or_zero();
                        let b = (exit - elbow).normalize_or_zero();
                        let bend_speed = 0.66 + 5.92 * a.dot(b).max(0.).powi(8);
                        let braking =
                            (bend_speed * bend_speed + 12. * elbow.distance(self.pos)).sqrt();
                        speed_limit = speed_limit.min(braking);
                    }
                    self.back_speed = (self.back_speed + dt * 5.3).min(speed_limit);
                    let mut budget = dt * self.back_speed;
                    while let Some(&next) = self.path.last() {
                        let leg = next - self.pos;
                        let l = leg.length();
                        if l <= budget {
                            budget -= l;
                            self.pos = next;
                            self.path.pop();
                        } else {
                            self.pos += leg * (budget / l);
                            break;
                        }
                    }
                    if self.path.is_empty()
                        && (self.gaze - homeward).length() < 0.003
                        && (self.fov - fov).abs() < 0.04
                    {
                        self.home()
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cove_studio_camera_keeps_rails_clear_and_manual_view_still() {
        let mut d = Dive::new(&crate::scene::env::build(7));
        let mut samples = Vec::new();
        for mode in [0, 1, 2, 3] {
            d.home();
            d.lens =
                crate::tune::camera::CameraSettings::parse(&format!("{mode},135,10,-20,175,0,0"));
            let start = d.camera(16. / 9.).view_proj;
            for i in 0..(60 * 98) {
                d.tick(1. / 60., Vec3::ZERO, Vec2::ZERO, false);
                assert!(d.water.clear(d.pos));
                if i == 600 {
                    samples.push(d.pos);
                }
            }
            assert_eq!(start == d.camera(16. / 9.).view_proj, mode == 3);
            d.jump(3);
            d.tick(0.03, Vec3::Z, Vec2::new(0.02, 0.), false);
            d.hold();
            let held = d.held_pose().unwrap();
            let lens = d.camera(16. / 9.).view_proj;
            d.tick(0.08, Vec3::ZERO, Vec2::ZERO, false);
            assert_eq!(d.camera(16. / 9.).view_proj, lens);
            d.home();
            assert!(d.restore_pose(held));
            assert_eq!(d.camera(16. / 9.).view_proj, lens);
        }
        assert!(samples[0].distance(samples[1]) > 0.1);
        assert!(samples[0].distance(samples[2]) > 0.1);
    }
    #[test]
    fn cove_held_camera_keeps_the_last_frame_until_swim_or_home() {
        let mut d = Dive::new(&crate::scene::env::build(7));
        let aspect = 16. / 9.;
        let opening = d.camera(aspect).view_proj;
        assert!(d.held_pose().is_none());

        // Esc during the opening part of a tour can arrive before any swim input.
        d.hold();
        let start = d.held_pose().unwrap();
        for _ in 0..300 {
            d.tick(1. / 60., Vec3::ZERO, Vec2::ZERO, false);
        }
        assert_eq!(d.camera(aspect).view_proj, opening);

        // Interrupt a turn at speed while the lens is still widening.
        d.tick(0.08, Vec3::Z, Vec2::new(0.13, -0.032), true);
        assert_eq!(d.status(), "Swim");
        assert!(d.velocity.length() > 0.);
        assert!(d.fov > DRIFT_FOV && d.fov < DIVE_FOV);
        let frame = d.camera(aspect).view_proj;
        d.hold();
        assert_eq!(d.velocity, Vec3::ZERO);
        let saved = d.held_pose().unwrap();
        assert_ne!(saved, start);
        for _ in 0..7200 {
            d.tick(1. / 60., Vec3::ZERO, Vec2::ZERO, false);
        }
        assert_eq!(d.status(), "Held");
        assert_eq!(d.camera(aspect).view_proj, frame);
        assert_eq!(d.held_pose(), Some(saved));
        d.home();
        assert_eq!(d.camera(aspect).view_proj, opening);
        assert_eq!(d.status(), "Drift");
        assert!(d.held_pose().is_none());
        d.tick(1. / 60., Vec3::ZERO, Vec2::ZERO, false);
        assert_ne!(d.camera(aspect).view_proj, opening);
        assert!(d.restore_pose(saved));
        assert_eq!(d.camera(aspect).view_proj, frame);

        for (i, value) in [
            (0, f32::INFINITY),
            (1, f32::NAN),
            (2, f32::MAX),
            (3, PI + 0.01),
            (4, ANGLE + 0.01),
            (5, DIVE_FOV + 1.),
            (5, 0.),
        ] {
            let mut bad = saved;
            bad[i] = value;
            assert!(!d.restore_pose(bad));
            assert_eq!(d.held_pose(), Some(saved));
        }
        // Choose a cell in the rock near Moon Arch, inside the world bounds.
        let mut buried = saved;
        let rock = (0..180)
            .map(|i| vec3(-17. + 0.2 * i as f32, -2., -20.))
            .find(|&p| !d.water.clear(p))
            .expect("Missing rock in the arch channel");
        buried[..3].copy_from_slice(&rock.to_array());
        assert!(!d.restore_pose(buried));
        assert_eq!(d.held_pose(), Some(saved));

        for i in 0..STOPS.len() {
            d.jump(i);
            d.hold();
            let pose = d.held_pose().unwrap();
            d.home();
            assert!(d.restore_pose(pose), "Failed to restore {}", STOPS[i]);
            assert_eq!(d.held_pose(), Some(pose));
        }
    }

    #[test]
    fn court_drift_stops_and_arch_connect_in_both_directions() {
        let mut d = Dive::new(&crate::scene::env::build(7));
        for i in 0..6 {
            d.select_reef(true);
            d.jump(i);
            assert!(d.ruins() && d.water.clear(d.pos));
            assert!(
                d.pos.distance(court_stop(i).0) < 0.16,
                "Stop {i} displaced to {:?}",
                d.pos
            );
            return_from(&mut d);
        }
        for i in 0..6000 {
            d.tick(1. / 60., Vec3::ZERO, Vec2::ZERO, false);
            assert!(d.ruins() && d.water.clear(d.pos), "Rail {i}");
        }
        for rate in [30., 60., 144.] {
            d.select_reef(false);
            d.jump(2);
            for _ in 0..(12. * rate) as usize {
                d.tick(1. / rate, Vec3::Z, Vec2::ZERO, false);
            }
            assert!(d.ruins(), "Swim from Moon Arch stopped at {:?}", d.pos);
            for _ in 0..(12. * rate) as usize {
                d.tick(1. / rate, -Vec3::Z, Vec2::ZERO, false);
            }
            assert!(d.pos.z > -15., "Reverse crossing blocked at {:?}", d.pos);
        }
    }
    #[test]
    fn kelp_drift_landmarks_and_open_passage() {
        let mut d = Dive::new(&crate::scene::env::build(7));
        for i in 0..6 {
            d.select_site(Reef::Kelp);
            d.jump(i);
            assert_eq!(d.reef(), Reef::Kelp);
            assert!(
                d.water.clear(d.pos) && d.pos.distance(kelp_stop(i).0) < 0.16,
                "Kelp stop {i} displaced to {:?}",
                d.pos
            );
            return_from(&mut d);
        }
        for i in 0..6000 {
            d.tick(1. / 60., Vec3::ZERO, Vec2::ZERO, false);
            assert!(
                d.reef() == Reef::Kelp && d.water.clear(d.pos),
                "Kelp rail {i}"
            );
        }
        for rate in [30., 60., 144.] {
            d.select_site(Reef::Ruins);
            d.jump(4);
            for _ in 0..(15. * rate) as usize {
                d.tick(1. / rate, Vec3::Z, Vec2::ZERO, false);
            }
            assert!(d.pos.z < -90., "Passage to kelp blocked at {:?}", d.pos);
            for _ in 0..(15. * rate) as usize {
                d.tick(1. / rate, -Vec3::Z, Vec2::ZERO, false);
            }
            assert!(d.pos.z > -62., "Passage to Ruins blocked at {:?}", d.pos);
            d.select_site(Reef::Kelp);
            d.jump(0);
            for _ in 0..(11. * rate) as usize {
                d.tick(1. / rate, Vec3::Z, Vec2::ZERO, false);
            }
            assert!(d.pos.z > -70., "Lantern Run blocked at {:?}", d.pos);
        }
    }
    #[test]
    fn ember_six_landmarks_drift_and_two_way_pass() {
        let mut d = Dive::new(&crate::scene::env::build(7));
        let mut displaced = Vec::new();
        for i in 0..EMBER_STOPS.len() {
            d.select_site(Reef::Ember);
            d.jump(i);
            if d.pos.distance(ember_stop(i).0) > 0.15 {
                displaced.push((i, d.pos));
            }
            assert!(d.water.clear(d.pos) && d.reef() == Reef::Ember);
            return_from(&mut d);
        }
        assert!(displaced.is_empty(), "Displaced Ember stops {displaced:?}");
        for _ in 0..6000 {
            d.tick(1. / 60., Vec3::ZERO, Vec2::ZERO, false);
            assert!(d.reef() == Reef::Ember && d.water.clear(d.pos));
        }
        for rate in [30., 60., 144.] {
            for (from, index, to) in [
                (Reef::Lagoon, 6, Reef::Ember),
                (Reef::Ember, 0, Reef::Lagoon),
            ] {
                d.select_site(from);
                d.jump(index);
                for (goal, dir) in [(to, Vec3::Z), (from, -Vec3::Z)] {
                    for _ in 0..(rate * 10.) as usize {
                        d.tick(1. / rate, dir, Vec2::ZERO, false);
                        assert!(d.water.clear(d.pos));
                    }
                    assert_eq!(d.reef(), goal, "Pass blocked from {from:?} at {:?}", d.pos);
                }
            }
        }
    }
    #[test]
    fn abyss_six_landmarks_drift_and_two_way_pass() {
        let mut d = Dive::new(&crate::scene::env::build(7));
        let mut displaced = Vec::new();
        for i in 0..ABYSS_STOPS.len() {
            d.select_site(Reef::Abyss);
            d.jump(i);
            if d.pos.distance(abyss_stop(i).0) > 0.15 {
                displaced.push((i, d.pos));
            }
            assert!(d.water.clear(d.pos) && d.reef() == Reef::Abyss);
            return_from(&mut d);
        }
        assert!(displaced.is_empty(), "Displaced Abyss stops {displaced:?}");
        for _ in 0..6000 {
            d.tick(1. / 60., Vec3::ZERO, Vec2::ZERO, false);
            assert!(d.reef() == Reef::Abyss && d.water.clear(d.pos));
        }
        for rate in [30., 60., 144.] {
            for (from, index, to) in [(Reef::Ember, 6, Reef::Abyss), (Reef::Abyss, 0, Reef::Ember)]
            {
                d.select_site(from);
                d.jump(index);
                for (goal, dir) in [(to, Vec3::Z), (from, -Vec3::Z)] {
                    for _ in 0..(rate * 12.) as usize {
                        d.tick(1. / rate, dir, Vec2::ZERO, false);
                        assert!(d.water.clear(d.pos));
                    }
                    assert_eq!(d.reef(), goal, "Pass blocked from {from:?} at {:?}", d.pos);
                }
            }
        }
    }
    #[test]
    fn lagoon_round_trip_and_swim_through_arch() {
        let mut d = Dive::new(&crate::scene::env::build(7));
        let mut displaced = Vec::new();
        for i in 0..6 {
            d.select_site(Reef::Lagoon);
            d.jump(i);
            if d.pos.distance(lagoon_stop(i).0) > 0.15 {
                displaced.push((i, d.pos));
            }
            assert_eq!(d.reef(), Reef::Lagoon);
            assert!(d.water.clear(d.pos));
            return_from(&mut d);
        }
        assert!(
            displaced.is_empty(),
            "Displaced Lagoon landmarks {displaced:?}"
        );
        for _ in 0..6000 {
            d.tick(1. / 60., Vec3::ZERO, Vec2::ZERO, false);
            assert!(d.reef() == Reef::Lagoon && d.water.clear(d.pos));
        }
        for rate in [30., 60., 144.] {
            for (reef, stop, target) in [
                (Reef::Pacific, 6, Reef::Lagoon),
                (Reef::Lagoon, 0, Reef::Pacific),
                (Reef::Lagoon, 5, Reef::Lagoon),
            ] {
                d.select_site(reef);
                d.jump(stop);
                let start = d.pos;
                for _ in 0..((if stop == 5 { 4.5 } else { 10. }) * rate) as usize {
                    d.tick(1. / rate, Vec3::Z, Vec2::ZERO, false);
                    assert!(d.water.clear(d.pos));
                }
                assert_eq!(d.reef(), target, "{reef:?} passage blocked at {:?}", d.pos);
                if stop == 5 {
                    assert!(d.pos.z < -246., "Arch blocked at {:?}", d.pos);
                }
                for _ in 0..((if stop == 5 { 5. } else { 10.5 }) * rate) as usize {
                    d.tick(1. / rate, -Vec3::Z, Vec2::ZERO, false);
                }
                assert_eq!(
                    d.reef(),
                    reef,
                    "Return from {target:?} blocked at {:?}",
                    d.pos
                );
                if stop == 5 {
                    assert!(d.pos.z > start.z - 2., "Arch return blocked at {:?}", d.pos);
                }
            }
        }
    }
    #[test]
    fn pacific_landmarks_swim_drift_and_return() {
        let mut d = Dive::new(&crate::scene::env::build(7));
        let mut displaced = Vec::new();
        for i in 0..6 {
            d.select_site(Reef::Pacific);
            d.jump(i);
            if d.pos.distance(pacific_stop(i).0) > 0.15 {
                displaced.push((i, d.pos));
            }
            assert_eq!(d.reef(), Reef::Pacific);
            assert!(d.water.clear(d.pos));
            return_from(&mut d);
        }
        assert!(
            displaced.is_empty(),
            "Displaced Pacific landmarks: {displaced:?}"
        );
        for i in 0..6000 {
            d.tick(1. / 60., Vec3::ZERO, Vec2::ZERO, false);
            assert!(
                d.reef() == Reef::Pacific && d.water.clear(d.pos),
                "Pacific rail {i}"
            );
        }
        for rate in [30., 60., 144.] {
            for (reef, stop, target) in [
                (Reef::Ruins, 6, Reef::Moonveil),
                (Reef::Kelp, 6, Reef::Pacific),
                (Reef::Pacific, 0, Reef::Kelp),
            ] {
                d.select_site(reef);
                d.jump(stop);
                for _ in 0..(10. * rate) as usize {
                    d.tick(1. / rate, Vec3::Z, Vec2::ZERO, false);
                }
                assert_eq!(
                    d.reef(),
                    target,
                    "Swim from {reef:?} blocked at {:?}",
                    d.pos
                );
                for _ in 0..(10. * rate) as usize {
                    d.tick(1. / rate, -Vec3::Z, Vec2::ZERO, false);
                }
                assert_eq!(
                    d.reef(),
                    reef,
                    "Swim back to {reef:?} blocked at {:?}",
                    d.pos
                );
            }
        }
    }
    fn return_from(d: &mut Dive) {
        let home = opening(d.reef()).0;
        d.drift();
        assert_eq!(d.status(), "Returning");
        for _ in 0..2400 {
            let old = d.pos;
            d.tick(1. / 60., Vec3::ZERO, Vec2::ZERO, false);
            assert!(
                old.distance(d.pos) < 0.112,
                "Jump during return: {old:?} -> {:?}",
                d.pos
            );
            assert!(
                d.water.free(d.pos),
                "Return intersected scenery at {:?}",
                d.pos
            );
            if d.mode == Mode::Drift {
                assert!(home.distance(d.pos) < 0.01);
                return;
            }
        }
        panic!("Unable to rejoin the wallpaper at {:?}", d.pos);
    }
    #[test]
    fn explore_the_actual_cove() {
        let scene = crate::scene::env::build(7);
        let start = std::time::Instant::now();
        let mut d = Dive::new(&scene);
        eprintln!("Navigation bake {:?}", start.elapsed());
        drop(scene);
        assert!(d.water.clear(HOME), "Home is obstructed");
        // The whole drift loop must be continuous in both directions.
        for _ in 0..6200 {
            let old = d.pos;
            d.tick(1. / 60., Vec3::ZERO, Vec2::ZERO, false);
            assert!(
                old.distance(d.pos) < 0.006,
                "Drift jumped from {:?} to {:?}",
                old,
                d.pos
            );
            assert!(d.water.clear(d.pos));
        }
        d.home();
        for (i, name) in STOPS.iter().enumerate() {
            d.jump(i);
            let (goal, _) = stop(i);
            eprintln!("{name} eye {:?} shift {:.2}", d.pos, d.pos.distance(goal));
            assert!(d.water.clear(d.pos));
            assert!(d.camera(16. / 9.).view_proj.is_finite());
            return_from(&mut d);
        }
        // Traverse a real horizontal passage under the arch in both directions.
        let mut arch = None;
        'find: for y in [-1., -1.5, -0.5, -2., 0., -2.5, 0.5, -3.] {
            for x in [10.6, 11., 10., 11.5, 9.5, 12., 9., 12.5] {
                if (0..221).all(|i| d.water.clear(vec3(x, y, -14.5 - i as f32 * 0.05))) {
                    arch = Some((x, y));
                    break 'find;
                }
            }
        }
        let (x, y) = arch.expect("Moon Arch is obstructed");
        eprintln!("Arch channel at x={x}, y={y}");
        d.inspect(vec3(x, y, -14.5), 0., 0.);
        for side in [1., -1.] {
            for _ in 0..201 {
                d.tick(1. / 60., Vec3::Z * side, Vec2::ZERO, false);
                assert!(d.water.clear(d.pos));
            }
            if side > 0. {
                assert!(d.pos.z < -24.2);
            } else {
                assert!(d.pos.z > -15.2);
            }
        }
        return_from(&mut d);
        d.jump(2);
        for _ in 0..343 {
            d.tick(1. / 60., Vec3::Z, Vec2::ZERO, false);
            assert!(d.water.clear(d.pos));
        }
        eprintln!("Moon Arch straight swim ends at {:?}", d.pos);
        assert!(d.pos.z < -24.6, "Bookmark cannot enter the arch directly");
        return_from(&mut d);
        let mut state = 97841u32;
        let mut random = || {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            (state >> 8) as f32 / 8388608. - 1.
        };
        let mut stops = 0;
        for i in 0..24 {
            d.jump(i % STOPS.len());
            for _ in 0..20 {
                let dir = vec3(random(), random() - 0.22, random());
                let look = Vec2::new(random(), random() * 0.6);
                for _ in 0..60 {
                    d.tick(1. / 60., dir, look / 60., true);
                    assert!(d.water.clear(d.pos), "Swim entered rock at {:?}", d.pos);
                    stops += d.blocked() as usize;
                }
            }
            return_from(&mut d);
        }
        eprintln!("28,800 sprint samples with {stops} contact feedback frames");
        assert!(stops > 0);
    }
}
