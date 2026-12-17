//! Render-only human rig. The simulation, reticle and saves keep their eye
//! at the walking head even when the player chooses a shoulder view.
use super::{clearance, construction, terrain, walking, Camera, Mesh};
use glam::{vec3, Mat3, Vec3};
use std::{
    cell::Cell,
    f32::consts::{PI, TAU},
};

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const TORCH: usize = 41;
const MACHETE: usize = 36;
use super::homestead::HAMMER;
const ROLL_TIME: f32 = 0.60;
const HURT_TIME: f32 = 0.44;
const TOOL_TIME: f32 = 0.42;
// The gameplay controller uses these same seconds for the active frame and
// total duration. The rest of the clip can change without shifting contact.
pub(super) const CUTS: [(f32, f32); 3] = [(0.21, 0.56), (0.26, 0.65), (0.40, 0.88)];
pub(super) fn attack_timing(weapon: usize, heavy: bool) -> f32 {
    let times = if heavy {
        [1.14, 1.04, 1.23, 1.39, 1.22, 1.19]
    } else {
        [1., 0.87, 1.18, 1.33, 1.16, 1.11]
    };
    times.get(weapon).copied().unwrap_or(1.)
}
const REACH: f32 = 3.15;
const COTTON: f32 = 20.25;
const BRASS: f32 = 106.;
const CHARCOAL: f32 = 109.;

fn unit(t: f32) -> f32 {
    t.clamp(0., 1.)
}
fn ease(t: f32) -> f32 {
    let u = unit(t);
    u * u * (3. - 2. * u)
}
fn heading(c: Camera) -> Vec3 {
    vec3(c.yaw.sin(), 0., -c.yaw.cos())
}
fn look(f: Vec3) -> Mat3 {
    let right = f.cross(Y).try_normalize().unwrap_or(X);
    Mat3::from_cols(right, right.cross(f), -f)
}
fn from_up(v: Vec3) -> Mat3 {
    let normal = v.try_normalize().unwrap_or(Y);
    let tangent = if normal.x.abs() < 0.91 {
        normal.cross(X)
    } else {
        normal.cross(Z)
    }
    .normalize();
    Mat3::from_cols(tangent, normal, tangent.cross(normal))
}
pub(super) struct Actor {
    pub(super) gear:[u8;4],
    last: Option<Vec3>,
    speed: f32,
    gait: f32,
    travel: Vec3,
    vertical: f32,
    lean: f32,
    fall: f32,
    landing: f32,
    heading: Vec3,
    swing: f32,
    deflect:f32,
    combo: Option<usize>,
    recoil: f32,
    spin: f32,
    roll_heading: Vec3,
    swim: f32,
    dive: f32,
    ready: f32,
    guarding: bool,
    block: f32,
    heavy: bool,
    hide: bool,
    targeted: bool,
    pub climbing:bool,
    riposte: bool,
    // Smooth recovery after a short boom. Shrinking is immediate on contact.
    boom: Cell<f32>,
}
impl Default for Actor {
    fn default() -> Self {
        Self {
            gear:[0,1,0,0],
            last: None,
            speed: 0.,
            gait: 0.,
            travel: Vec3::ZERO,
            vertical: 0.,
            lean: 0.,
            fall: 0.,
            landing: 0.,
            heading: Vec3::ZERO,
            swing: 0.,
            deflect:0.,
            combo: None,
            recoil: 0.,
            spin: 0.,
            roll_heading: -Z,
            swim: 0.,
            dive: 0.,
            ready: 0.,
            guarding: false,
            block: 0.,
            heavy: false,
            hide: false,
            targeted: false,
            climbing:false,
            riposte: false,
            boom: Cell::new(REACH),
        }
    }
}
impl Actor {
    pub fn set_hide(&mut self, hide: bool) {
        self.hide = hide
    }
    pub fn set_targeted(&mut self, locked: bool) {
        self.targeted = locked
    }
    pub fn set_combat(&mut self, guarding: bool, heavy: bool, remaining: f32) {
        self.guarding = guarding;
        self.heavy = heavy;
        // Animation also runs during hit stop and in the review cameras.
        // Resample from the controller before drawing a live combat strike.
        if self.combo.is_some() {
            self.swing = remaining / attack_timing(self.gear[0] as usize, heavy);
            if remaining <= 0. {
                self.combo = None;
            }
        }
    }
    pub fn swing(&mut self) {
        self.combo = None;
        self.swing = TOOL_TIME;
    }
    pub fn counter(&mut self) {
        self.riposte = true
    }
    pub fn strike(&mut self, combo: usize) {
        self.riposte = false;
        self.heavy = false;
        self.guarding = false;
        let index = combo.min(CUTS.len() - 1);
        self.combo = Some(index);
        self.swing = CUTS[index].1;
    }
    pub fn flinch(&mut self) {
        self.recoil = HURT_TIME;
    }
    pub fn parry(&mut self){self.swing=0.;self.combo=None;self.deflect=0.59;}
    pub fn roll(&mut self, dir: Vec3) {
        self.spin = ROLL_TIME;
        self.roll_heading = dir
            .with_y(0.)
            .try_normalize()
            .or_else(|| self.heading.try_normalize())
            .unwrap_or(-Z);
        self.swing = 0.;
        self.combo = None;
    }
    pub fn tick(&mut self, dt: f32, c: Camera) {
        let dt = dt.clamp(0., 0.10);
        let swimming = if c.motion.foot { 0. } else { 1. };
        let diving = if !c.motion.foot && !c.float { 1. } else { 0. };
        let prev = self.last.replace(c.eye);
        if prev.is_none_or(|v| v.distance_squared(c.eye) > 9.) {
            self.heading = heading(c);
            self.boom.set(REACH);
            self.speed = 0.;
            self.travel = Vec3::ZERO;
            self.vertical = 0.;
            self.gait = 0.;
            self.lean = 0.;
            self.fall = c.motion.fall;
            self.landing = 0.;
            self.swim = swimming;
            self.dive = diving;
            self.ready = 0.;
            self.block = 0.;
            self.guarding = false;
            self.spin = 0.;
            self.swing = 0.;
            self.combo = None;
            self.recoil = 0.;
            return;
        }
        if dt < 0.00001 {
            return;
        }
        let delta = c.eye - prev.unwrap();
        let horizontal = delta.with_y(0.);
        self.landing = (self.landing - dt * 4.7).max(0.);
        if c.motion.foot && self.fall < -1.25 && c.motion.fall == 0. {
            self.landing = unit((-self.fall - 1.25) / 4.1);
        }
        self.fall = c.motion.fall;
        self.recoil = (self.recoil - dt).max(0.);
        let speed = (if c.motion.foot {
            horizontal.length()
        } else {
            delta.length()
        } / dt)
            .min(11.);
        let tracking = 1. - (-dt * 15.).exp();
        let actual = (horizontal / dt).clamp_length_max(11.);
        // A roll has its own displacement. Counting that as a sprint causes
        // a spurious extra step at the end, especially after a back roll.
        let rolling = self.spin > 0.;
        self.travel = self
            .travel
            .lerp(if rolling { Vec3::ZERO } else { actual }, tracking);
        self.vertical += ((if c.motion.foot || c.float {
            0.
        } else {
            (delta.y / dt).clamp(-10., 10.)
        }) - self.vertical)
            * (1. - (-dt * 6.).exp());
        self.speed += ((if rolling { 0. } else { speed }) - self.speed) * tracking;
        self.gait = (self.gait
            + dt * (if swimming > 0. {
                1.24 + 2.59 * ease(self.speed / 3.15)
                    + 1.65 * ease(self.speed / 9.5)
                    + 0.85 * (1. - self.dive)
            } else if self.fall.abs() > 0.05 || rolling {
                0.
            } else {
                // One complete stride per revolution. Stance time decreases
                // at speed so the feet can pass each other between contacts.
                Stride::at(self.speed).advance(speed)
            }))
            % TAU;
        self.swim += (swimming - self.swim) * (1. - (-dt * 12.).exp());
        self.dive += (diving - self.dive) * (1. - (-dt * 8.).exp());
        let braced = self.guarding && !rolling && !self.climbing && self.swing <= 0.;
        self.block = (self.block + dt * if braced { 8.5 } else { -6. }).clamp(0., 1.);
        let guard = if self.targeted || self.combo.is_some() || braced {
            1.
        } else {
            0.
        };
        self.ready +=
            (guard - self.ready) * (1. - (-dt * if guard > 0. { 16. } else { 3.6 }).exp());
        self.spin = (self.spin - dt).max(0.);
        self.deflect=(self.deflect-dt).max(0.);
        let speed = if self.combo.is_some() {
            attack_timing(self.gear[0] as usize, self.heavy)
        } else {
            1.
        };
        self.swing = (self.swing - dt/speed).max(0.);
        if self.swing == 0. {
            self.combo = None;
        }
        let face = if rolling {
            None
        } else if self.swing > 0.0 || swimming > 0.0 || self.targeted || braced {
            Some(heading(c))
        } else if horizontal.length() > dt * 0.24 {
            horizontal.try_normalize()
        } else {
            None
        };
        let mut bank = 0.;
        if let Some(f) = face {
            let d = self.heading.cross(f).y.atan2(self.heading.dot(f));
            let gain = if self.swing > 0. { 26. } else { 14. };
            self.heading = Mat3::from_rotation_y(d * (1. - (-dt * gain).exp())) * self.heading;
            self.heading = self.heading.try_normalize().unwrap_or(f);
            bank = (d * 0.48).clamp(-0.26, 0.26) * unit(self.speed / 4.);
        }
        self.lean += (bank - self.lean) * (1. - (-dt * 9.).exp());
        self.boom
            .set(REACH - (REACH - self.boom.get()) * (-dt * 6.).exp());
    }
    pub fn view(&self, mut c: Camera, third: bool, sitting: bool, target: Option<Vec3>) -> Camera {
        if sitting {
            c.eye.y -= 0.68;
        }
        if !third {
            return c;
        }
        let dir = c.dir();
        let side = heading(c).cross(Y);
        let aim = c.eye + dir * 3.85;
        let offset = side * 0.94
            + Y * (if sitting {
                0.53
            } else if c.float {
                0.58
            } else {
                0.24
            })
            - dir * REACH;
        let mut limit = 0.;
        let mut eye = c.eye;
        for i in 1..=22 {
            let k = i as f32 / 22.;
            let probe = c.eye + offset * k;
            if !construction::swimmable(probe)
                || !clearance::swimmable(probe, 0.19)
                || super::garrison::sites::interior_wall(probe)
                || terrain::resolve(probe, 0.22).distance_squared(probe) > 0.000001
            {
                break;
            }
            // Keep the lens on the player's side of the surface to avoid a
            // sudden change in the waterline effect when tilting the stick.
            if c.float && probe.y < c.sea() + 0.18 {
                break;
            }
            if c.eye.y < -0.43 && probe.y > -0.15 {
                break;
            }
            limit = k;
        }
        // With the target beside a rock the head can see it while the
        // shoulder cannot. Retract promptly, then ease back out in tick.
        let mut reach = self.boom.get().min(limit * REACH);
        if let Some(p) = target {
            while reach > 0.90 && !super::foragers::visible(eye + offset * (reach / REACH), p) {
                reach = (reach - 0.22).max(0.);
            }
        }
        self.boom.set(reach);
        if reach > 0.90 {
            eye += offset * (reach / REACH);
            let axis = (aim - eye).normalize();
            c.eye = eye;
            c.yaw = axis.x.atan2(-axis.z);
            c.pitch = axis.y.asin();
        }
        c
    }
    pub fn draw(
        &self,
        m: &mut Mesh,
        c: Camera,
        seen: Camera,
        tool: Option<usize>,
        sitting: bool,
    ) -> Option<Vec3> {
        let view_drop = if sitting { 0.68 } else { 0. };
        if seen.eye.distance(c.eye - Y * view_drop) < 0.80 {
            let start = m.vtx.len();
            let light = self.hands(m, seen, tool);
            for v in &mut m.vtx[start..] {
                v.motion[3] = -45.;
            }
            return light;
        }
        self.figure(m, c, tool, sitting, true)
    }
}

// Palette in linear light. Dark seams, bleached edges and grain on the
// actual mesh follow it through the rain, sun and local-light passes.
const HEM: Vec3 = vec3(0.85, 0.746, 0.49);
const BLUE: Vec3 = vec3(0.043, 0.114, 0.144);
const DYE: Vec3 = vec3(0.104, 0.234, 0.266);
const RED: Vec3 = vec3(0.59, 0.05, 0.021);
const OXIDE: Vec3 = vec3(0.27, 0.019, 0.008);
const BROWN: Vec3 = vec3(0.185, 0.063, 0.024);
const TAN: Vec3 = vec3(0.406, 0.175, 0.059);
const BRAID: Vec3 = vec3(0.66, 0.401, 0.133);
const HAIR: Vec3 = vec3(0.039, 0.015, 0.009);
const GOLD: Vec3 = vec3(0.875, 0.46, 0.104);
const STEEL: Vec3 = vec3(0.30, 0.389, 0.42);

#[derive(Clone, Copy)]
struct Frame {
    center: Vec3,
    axes: Mat3,
}
impl Frame {
    fn pt(self, v: Vec3) -> Vec3 {
        self.center + self.axes * v
    }
    fn child(self, p: Vec3, m: Mat3) -> Frame {
        Self {
            center: self.pt(p),
            axes: self.axes * m,
        }
    }
    fn shifted(self, p: Vec3) -> Frame {
        self.child(p, Mat3::IDENTITY)
    }
    // Closed lathe fitted to an asymmetric body profile. Rings are
    // (height, width, thickness, depth shift) in metres.
    fn shape(self, m: &mut Mesh, rings: &[(f32, f32, f32, f32)], n: u32, color: Vec3, tag: f32) {
        let first = m.vtx.len() as u32;
        let (_, _, _, z) = rings[0];
        let bottom = self.pt(vec3(0., rings[0].0, z));
        let (h, _, _, z) = *rings.last().unwrap();
        let up = self.axes.y_axis;
        m.v(bottom, -up, color * 0.70, tag, 1.);
        m.v(self.pt(vec3(0., h, z)), up, color * 1.08, tag, 1.);
        for (i, &(y, w, d, z)) in rings.iter().enumerate() {
            let base = first + 2 + i as u32 * n;
            let (ya, wa, da, za) = rings[i.saturating_sub(1)];
            let (yb, wb, db, zb) = rings[(i + 1).min(rings.len() - 1)];
            for j in 0..n {
                let (s, c) = (TAU * j as f32 / n as f32).sin_cos();
                let dv = vec3((wb - wa) * c, yb - ya, (db - da) * s + zb - za);
                let du = vec3(-w * s, 0., d * c);
                let mut local = dv.cross(du).normalize_or_zero();
                if i == 0 {
                    local = (local - Y * 0.44).normalize();
                }
                if i + 1 == rings.len() {
                    local = (local + Y * 0.44).normalize();
                }
                let dark = if i == 0 { 0.85 } else { 1. };
                let fade = 0.986 + 0.072 * ((i * 41 + j as usize * 7) as f32).sin() + 0.034 * c;
                m.v(
                    self.pt(vec3(c * w, y, z + d * s)),
                    self.axes * local,
                    color * (dark * fade),
                    tag,
                    1.,
                );
                let a = base + j;
                let b = base + (j + 1) % n;
                if i == 0 {
                    m.tri(first, a, b)
                }
                if i + 1 == rings.len() {
                    m.tri(first + 1, b, a)
                } else {
                    m.quad(a, a + n, b + n, b)
                }
            }
        }
    }
    fn oval(self, m: &mut Mesh, at: Vec3, r: Vec3, color: Vec3, detail: u32) {
        self.gem(m, at, r, color, detail, COTTON)
    }
    fn gem(self, m: &mut Mesh, at: Vec3, r: Vec3, color: Vec3, n: u32, tag: f32) {
        let f = self.shifted(at);
        let first = m.vtx.len() as u32;
        let pole = f.axes.y_axis * r.y;
        m.v(f.center - pole, -f.axes.y_axis, color * 0.85, tag, 1.);
        m.v(f.center + pole, f.axes.y_axis, color * 1.04, tag, 1.);
        let layers = n / 2 + 1;
        for i in 1..layers {
            let (h, rho) = (PI * (i as f32 / layers as f32 - 0.5)).sin_cos();
            let base = first + 2 + n * (i - 1);
            for j in 0..n {
                let (s, c) = (TAU * j as f32 / n as f32).sin_cos();
                let norm = vec3(c * rho, h, s * rho);
                let noise = 0.97 + 0.10 * h + 0.042 * ((i * 47 + 27 * j) as f32).sin();
                m.v(
                    f.pt(norm * r),
                    f.axes * (norm / r).normalize(),
                    color * noise,
                    tag,
                    1.,
                );
                let a = base + j;
                let b = base + (j + 1) % n;
                if i == 1 {
                    m.tri(first, a, b)
                }
                if i + 1 == layers {
                    m.tri(first + 1, b, a)
                } else {
                    m.quad(a, a + n, b + n, b)
                }
            }
        }
    }
    fn tube(self, m: &mut Mesh, a: Vec3, b: Vec3, r: f32, end: f32, color: Vec3) {
        self.shaft(m, a, b, r, end, color, COTTON)
    }
    fn shaft(self, m: &mut Mesh, a: Vec3, b: Vec3, r: f32, end: f32, color: Vec3, tag: f32) {
        let d = b - a;
        if d.length_squared() < 1e-7 {
            return;
        }
        let arm = self.child(a, from_up(d));
        let n = if r < 0.01 {
            5
        } else if r < 0.025 {
            7
        } else {
            10
        };
        arm.shape(
            m,
            &[(0., r, r, 0.), (d.length(), end, end, 0.)],
            n,
            color,
            tag,
        )
    }
    fn cord(self, m: &mut Mesh, a: Vec3, b: Vec3, r: f32, color: Vec3) {
        self.tube(m, a, b, r, r, color)
    }
    fn slab(self, m: &mut Mesh, c: Vec3, r: Vec3, color: Vec3) {
        let frame = self.shifted(c);
        for (n, a, b) in [(X, Y, Z), (Y, Z, X), (Z, X, Y)] {
            for sign in [-1., 1.] {
                let first = m.vtx.len() as u32;
                for p in [-a - b, a - b, a + b, -a + b] {
                    m.v(
                        frame.pt((n * sign + p) * r),
                        frame.axes * n * sign,
                        color,
                        COTTON,
                        1.,
                    );
                }
                if sign > 0. {
                    m.quad(first, first + 1, first + 2, first + 3)
                } else {
                    m.quad(first, first + 3, first + 2, first + 1)
                }
            }
        }
    }
}

mod shorehand {
    include!("castaway/shorehand.rs");
}

// Interpolate a closed path in shoulder space. Both arms use the same path
// shifted half a cycle. Only lateral offsets are mirrored, so neither arm
// reverses the order of catch, pull, release and recovery.
fn swim_reach(phase: f32, side: f32, stroke: f32) -> Vec3 {
    const KEYS: [Vec3; 8] = [
        vec3(0.029, 0.623, -0.039),
        vec3(0.141, 0.423, -0.318),
        vec3(0.153, 0.03, -0.46),
        vec3(0.117, -0.35, -0.321),
        vec3(0.087, -0.566, -0.024),
        vec3(0.215, -0.376, 0.196),
        vec3(0.341, 0.02, 0.204),
        vec3(0.22, 0.393, 0.145),
    ];
    let f = phase.rem_euclid(TAU) * 8. / TAU;
    let t = f.fract();
    let k = |i: usize| KEYS[(f as usize + i) % 8];
    let (a, b, c, d) = (k(7), k(0), k(1), k(2));
    let pull = b + 0.5
        * t
        * ((c - a) + t * ((2. * a - 5. * b + 4. * c - d) + t * (-a + 3. * b - 3. * c + d)));
    let scull = vec3(
        0.297 + 0.111 * phase.cos(),
        -0.217 + 0.08 * phase.sin(),
        -0.255 + 0.128 * phase.cos(),
    );
    scull.lerp(pull, stroke) * vec3(side, 1., 1.)
}
fn elbow_hint(side: f32, water: f32, attack: f32) -> Vec3 {
    vec3(side * (0.36 + 0.25 * attack), -0.63, 1.).lerp(vec3(side, 0.04, 1.55), water)
}

impl Frame {
    fn scarf(self, m: &mut Mesh, t: f32, run: f32, swim: f32) {
        self.shape(
            m,
            &[
                (0.496, 0.150, 0.132, -0.024),
                (0.53, 0.152, 0.142, -0.023),
                (0.558, 0.135, 0.123, -0.021),
                (0.589, 0.096, 0.094, -0.016),
            ],
            16,
            OXIDE,
            COTTON,
        );
        self.shape(
            m,
            &[
                (0.521, 0.152, 0.143, -0.024),
                (0.546, 0.149, 0.138, -0.022),
                (0.566, 0.137, 0.127, -0.016),
            ],
            16,
            RED,
            COTTON,
        );
        let knot = vec3(-0.093, 0.566, 0.088);
        self.oval(m, knot, vec3(0.044, 0.033, 0.035), RED, 9);
        for side in [-1., 1.] {
            let mut last = knot;
            for i in 1..8 {
                let f = i as f32 / 7.;
                let bend = (5.2 * t + side - 5. * f).sin() * (0.009 + 0.022 * run + 0.021 * swim);
                let p = knot
                    + vec3(
                        -0.077 + side * 0.036 + bend,
                        -0.198 + side * 0.034 + 0.012 * swim,
                        0.124 + 0.026 * run + bend + 0.012 * swim,
                    ) * f;
                let ribbon = self.child((last + p) * 0.5, from_up(p - last));
                ribbon.slab(
                    m,
                    Vec3::ZERO,
                    vec3(0.006, (last - p).length() * 0.64, 0.025 - f * 0.011),
                    if i == 6 { HEM } else { RED },
                );
                last = p;
            }
        }
    }
    fn harness(self, m: &mut Mesh, hide: bool) {
        // Looped harness travels around the shoulders to a leather map bag.
        for side in [-1., 1.] {
            let path = if side > 0. {
                [
                    vec3(-0.147, 0.172, 0.076),
                    vec3(-0.09, 0.243, 0.123),
                    vec3(0.024, 0.379, 0.139),
                    vec3(0.105, 0.497, 0.108),
                    vec3(0.135, 0.558, 0.042),
                ]
            } else {
                [
                    vec3(-0.149, 0.178, -0.122),
                    vec3(-0.084, 0.265, -0.163),
                    vec3(0.018, 0.388, -0.161),
                    vec3(0.108, 0.497, -0.142),
                    vec3(0.134, 0.569, 0.01),
                ]
            };
            for pair in path.windows(2) {
                let rise = if hide && side > 0. && pair[0].y > 0.23 {
                    side * 0.037
                } else {
                    0.
                };
                let a = pair[0] + Z * rise;
                let b = pair[1] + Z * rise;
                let dir = b - a;
                let y = dir.normalize();
                let x = y.cross(Z).normalize_or_zero();
                let strap = self.child((a + b) * 0.5, Mat3::from_cols(x, y, x.cross(y)));
                strap.slab(
                    m,
                    Vec3::ZERO,
                    vec3(0.029, dir.length() * 0.591, 0.011),
                    BROWN,
                );
                for q in [-1., 1.] {
                    strap.cord(
                        m,
                        vec3(0.021 * q, dir.length() * 0.5, 0.009 * side),
                        vec3(0.021 * q, -dir.length() * 0.5, 0.009 * side),
                        0.002,
                        TAN,
                    );
                }
            }
        }
        for z in [-0.096, 0.051] {
            self.slab(m, vec3(0.115, 0.529, z), vec3(0.028, 0.018, 0.023), BROWN);
        }
        let clasp = self.child(vec3(0.074, 0.449, -0.171), Mat3::from_rotation_z(-0.67));
        clasp.slab(m, Vec3::ZERO, vec3(0.036, 0.029, 0.008), GOLD);
        clasp.slab(m, -Z * 0.01, vec3(0.024, 0.021, 0.006), BROWN);
        let bag = self.child(
            vec3(-0.052, 0.253, 0.143 + if hide { 0.025 } else { 0.0 }),
            Mat3::from_rotation_z(-0.115),
        );
        bag.shape(
            m,
            &[
                (-0.115, 0.099, 0.038, -0.004),
                (-0.091, 0.142, 0.073, 0.0),
                (-0.04, 0.148, 0.078, 0.0),
                (0.078, 0.139, 0.063, 0.0),
                (0.116, 0.118, 0.047, -0.003),
            ],
            14,
            BROWN,
            COTTON,
        );
        bag.shape(
            m,
            &[
                (-0.009, 0.118, 0.056, 0.025),
                (0.016, 0.146, 0.067, 0.026),
                (0.084, 0.138, 0.061, 0.021),
                (0.113, 0.12, 0.049, 0.01),
            ],
            14,
            TAN,
            COTTON,
        );
        for q in [-1., 1.] {
            let tab = bag.shifted(vec3(q * 0.083, 0.006, 0.068));
            tab.slab(m, Vec3::ZERO, vec3(0.013, 0.085, 0.009), BROWN);
            tab.gem(m, Z * 0.012, vec3(0.014, 0.013, 0.008), GOLD, 7, BRASS);
        }
        for j in 0..9 {
            let x = j as f32 * 0.025 - 0.1;
            bag.oval(
                m,
                vec3(x, 0.025, 0.097 - 1.72 * x * x),
                vec3(0.006, 0.002, 0.003),
                BRAID,
                4,
            );
        }
        // Bedroll, two ties and lashing around its exposed end.
        let roll = bag.shifted(Y * 0.141);
        roll.tube(m, -X * 0.158, X * 0.158, 0.043, 0.046, DYE);
        for q in [-1., 1.] {
            roll.tube(m, X * (q * 0.073), X * (q * 0.098), 0.049, 0.049, BROWN);
            roll.tube(m, X * (q * 0.155), X * (q * 0.16), 0.042, 0.039, HEM);
            roll.tube(m, X * (q * 0.16), X * (q * 0.163), 0.027, 0.026, BLUE);
        }
        // The loop on the free hip is real twisted rope, visible from behind.
        let coil = self.child(vec3(0.139, 0.067, 0.101), Mat3::from_rotation_y(0.62));
        for j in 0..3 {
            let radius = 0.044 + 0.011 * j as f32;
            let point = |i: i32| {
                let a = TAU * i as f32 / 13.;
                vec3(
                    a.sin() * radius,
                    a.cos() * radius * 1.36,
                    0.004 * (a * 4.).cos(),
                )
            };
            for i in 0..13 {
                coil.cord(
                    m,
                    point(i),
                    point(i + 1),
                    0.0061,
                    BRAID * (0.94 + 0.087 * (i as f32 * 3.).sin()),
                )
            }
        }
        coil.cord(m, Y * 0.108, Y * 0.051, 0.013, BROWN);
        coil.cord(m, Y * 0.102, Y * 0.075, 0.016, TAN);
    }
}

// Two-link IK in an arbitrary local plane. Keep the planted foot where
// it met the floor and put the knee or elbow on a consistent side.
fn joint(a: Vec3, b: Vec3, hint: Vec3, upper: f32, lower: f32) -> Vec3 {
    let dir = (b - a).try_normalize().unwrap_or(-Y);
    let length = a
        .distance(b)
        .clamp((upper - lower).abs() + 0.002, upper + lower - 0.001);
    let h = (upper * upper - lower * lower + length * length) / (2. * length);
    let out = (hint - dir * hint.dot(dir))
        .try_normalize()
        .unwrap_or_else(|| from_up(dir).x_axis);
    a + dir * h + out * (upper * upper - h * h).max(0.).sqrt()
}
impl Frame {
    fn forged_blade(self, m: &mut Mesh, t: f32) {
        // A narrow bevel, a shallow fuller and a thick spine. Give each
        // face its own normal so the ground edge flashes as the wrist turns.
        // Each row is height, half thickness, half breadth, sweep.
        const ROWS: [[f32; 4]; 9] = [
            [0.003, 0.007, 0.022, 0.],
            [0.030, 0.007, 0.024, 0.],
            [0.055, 0.0068, 0.027, -0.003],
            [0.125, 0.0064, 0.029, -0.005],
            [0.217, 0.0062, 0.034, -0.010],
            [0.295, 0.0055, 0.037, -0.018],
            [0.335, 0.0049, 0.033, -0.027],
            [0.364, 0.0035, 0.021, -0.041],
            [0.384, 0.0015, 0.003, -0.053],
        ];
        const EDGE: [(f32, f32, f32); 15] = [
            (0., -1., 2.55),
            (0.34, -0.94, 1.95),
            (0.89, -0.59, 1.29),
            (1., 0.13, 1.53),
            (0.67, 0.22, 0.61),
            (0.67, 0.32, 0.88),
            (0.98, 0.53, 1.33),
            (0.88, 0.88, 1.75),
            (0., 1., 1.28),
            (-0.88, 0.88, 1.66),
            (-0.98, 0.53, 0.83),
            (-0.73, 0.26, 1.42),
            (-1., 0.13, 1.36),
            (-0.89, -0.59, 1.97),
            (-0.34, -0.94, 2.43),
        ];
        let section = |i: usize| {
            let [y, w, d, z] = ROWS[i];
            [y * 1.194, w * 1.25, d * 1.19, z * 1.12]
        };
        let local = |row: usize, col: usize| {
            let [y, w, d, z] = section(row);
            let (x, b, _) = EDGE[col % EDGE.len()];
            vec3(x * w, y, z + d * b)
        };
        for i in 0..ROWS.len() - 1 {
            let polish = 0.9 + 0.11 * (i as f32 * 1.6 + t * 2.1).sin();
            for (j, &(_, _, shine)) in EDGE.iter().enumerate() {
                let a = local(i, j);
                let b = local(i + 1, j);
                let c = local(i + 1, j + 1);
                let d = local(i, j + 1);
                let normal = self.axes * ((b - a).cross(d - a) + (c - b).cross(d - b)).normalize();
                let ground = if super::garrison::sites::relic_active(){vec3(0.19,0.96,1.31)}else{STEEL} * shine * polish;
                let start = m.v(self.pt(a), normal, ground * 0.95, BRASS, 1.);
                m.v(self.pt(b), normal, ground, BRASS, 1.);
                m.v(self.pt(c), normal, ground * 1.04, BRASS, 1.);
                m.v(self.pt(d), normal, ground, BRASS, 1.);
                m.quad(start, start + 1, start + 2, start + 3);
            }
        }
        for row in [0, ROWS.len() - 1] {
            let n = if row == 0 {
                -self.axes.y_axis
            } else {
                self.axes.y_axis
            };
            let [y, _, _, z] = section(row);
            let v = m.v(self.pt(vec3(0., y, z)), n, STEEL, BRASS, 1.);
            for j in 0..EDGE.len() {
                m.v(self.pt(local(row, j)), n, STEEL, BRASS, 1.);
            }
            for j in 0..EDGE.len() as u32 {
                let a = v + 1 + j;
                let b = v + 1 + (j + 1) % EDGE.len() as u32;
                if row == 0 {
                    m.tri(v, a, b)
                } else {
                    m.tri(v, b, a)
                }
            }
        }
        // Rolled quillons, a riveted shell inset and a braided grip.
        for s in [-1., 1.] {
            let a = Z * s * 0.028;
            let b = Z * s * 0.055 - Y * 0.009;
            let end = Z * s * 0.066 - Y * 0.029;
            self.shaft(m, Vec3::ZERO, a, 0.019, 0.015, GOLD, BRASS);
            self.shaft(m, a, b, 0.015, 0.01, GOLD * 0.91, BRASS);
            self.shaft(m, b, end, 0.01, 0.006, GOLD * 1.17, BRASS);
            self.gem(m, end, Vec3::splat(0.008), GOLD, 7, BRASS);
            let rim = X * s * 0.009 + Y * 0.025;
            self.gem(m, rim, vec3(0.003, 0.013, 0.010), GOLD, 9, BRASS);
            self.gem(
                m,
                rim + X * s * 0.002,
                vec3(0.002, 0.009, 0.006),
                vec3(0.2, 0.78, 0.67),
                8,
                BRASS,
            );
        }
        for j in 0..9 {
            let z = j as f32;
            self.child(Y * (-0.143 + z * 0.016), Mat3::from_rotation_x(0.25))
                .shape(
                    m,
                    &[(-0.004, 0.023, 0.024, 0.), (0.004, 0.023, 0.024, 0.)],
                    9,
                    TAN * (0.87 + 0.08 * z.sin()),
                    COTTON,
                );
        }
        self.gem(m, -Y * 0.157, vec3(0.025, 0.019, 0.029), GOLD, 10, BRASS);
    }
    fn metal(i:u8)->Vec3{
            [Vec3::ONE,vec3(0.85,0.88,0.91),vec3(1.64,0.88,0.42),vec3(1.06,1.08,1.12),vec3(1.18,1.37,1.52),vec3(0.74,1.74,1.57),vec3(1.26,0.93,2.05)][i.min(6)as usize]
        }
    fn buckler(self,m:&mut Mesh,level:u8){
        let f=self.child(vec3(-0.055,0.,-0.075),Mat3::from_rotation_x(-1.48));
        let metal=Self::metal(level)*0.45;
        f.shape(m,&[(-0.019,0.25,0.25,0.),(0.,0.27,0.27,0.),(0.022,0.266,0.266,0.),(0.027,0.248,0.248,0.)],32,metal,BRASS);
        f.shape(m,&[(0.023,0.244,0.244,0.),(0.027,0.245,0.245,0.),(0.037,0.225,0.225,0.),(0.065,0.081,0.081,0.)],32,BROWN*1.34,BRASS);
        for i in 0..12{
            let v=Mat3::from_rotation_y(i as f32*0.523599)*Vec3::X;
            let stud=v*0.217+Y*0.04;
            if i%3==0 {f.shaft(m,Y*0.072,stud,0.019,0.007,metal,BRASS);}
            f.gem(m,stud,Vec3::splat(0.012),GOLD,7,BRASS)
        }
        f.gem(m,Y*0.069,vec3(0.086,0.054,0.086),metal*1.2,16,BRASS);
    }
    fn tool(self, m: &mut Mesh, k: usize, t: f32,gear:[u8;4]) -> Option<Vec3> {
        let tint=Self::metal(gear[1]);
        if k==0||k==MACHETE&&(1..=5).contains(&gear[0]){
            let (j,len,angle)=match if k==0{8}else{gear[0]}{
                1=>(0,1.75,1.57),2=>(3,0.98,1.57),3=>(4,0.87,1.57),4=>(2,1.12,1.57),5=>(1,1.46,0.),_=>(3,0.76,1.57)
            };
            super::garrison::weapon(m,j,self.center,self.axes*Mat3::from_rotation_y(angle),len,tint);
            if j==1{
                let color=[vec3(2.6,0.42,0.08),vec3(0.45,1.6,2.8),vec3(1.75,0.65,2.3)][gear[3].min(2)as usize];
                self.gem(m,Y*len*0.632,Vec3::splat(0.048+0.005*(t*4.).sin()),color,9,BRASS);
            }
            return None
        }
        let base=m.vtx.len();
        // The fitted end, ferrules and binding are scaled to the same hand
        // socket in both views. A hand tool has no collision of its own.
        let torch = k == TORCH;
        let reach = match k {
            TORCH => 0.432,
            34 => 0.545,
            1..=3 => 0.58,
            35 | 37 | 38 => 0.51,
            36 => 0.064,
            _ => 0.399,
        };
        let butt = match k {
            34 => 0.23,
            1..=3 | 35 | 37 | 38 => 0.32,
            36 => 0.093,
            _ => 0.134,
        };
        self.tube(m, Y * (-butt), Y * reach, 0.022, 0.018, TAN);
        self.tube(m, Y * (-butt), Y * (0.064), 0.022, 0.022, BROWN);
        for y in [-butt + 0.006, 0.07, reach - 0.028] {
            self.shaft(
                m,
                Y * (y - 0.006),
                Y * (y + 0.007),
                0.022,
                0.022,
                if torch { BRAID } else { GOLD },
                BRASS,
            );
        }
        let tip = self.shifted(Y * reach);
        match k {
            HAMMER => {
                // Oak-handled shipwright's hammer with a brass eye, a
                // polished striking face and a tapered cross peen.
                tip.slab(m, Vec3::ZERO, vec3(0.046, 0.047, 0.071), STEEL);
                tip.slab(m, Vec3::ZERO, vec3(0.048, 0.049, 0.015), GOLD);
                tip.shaft(m, -Z * 0.067, -Z * 0.106, 0.034, 0.047, STEEL, BRASS);
                tip.shaft(m, -Z * 0.106, -Z * 0.121, 0.047, 0.045, STEEL * 1.8, BRASS);
                tip.child(Z * 0.057, Mat3::from_rotation_x(PI * 0.5))
                    .shape(m, &[(0., 0.042, 0.043, 0.), (0.078, 0.048, 0.009, 0.)], 8, STEEL, BRASS);
                tip.shaft(m, Y * 0.045, Y * 0.058, 0.021, 0.019, TAN, BRASS);
            }
            TORCH => {
                self.tube(m, Y * (reach - 0.147), Y * reach, 0.027, 0.052, BROWN);
                for j in 0..6 {
                    let r = 0.033 + j as f32 * 0.0037;
                    let p = Y * (reach - 0.152 + j as f32 * 0.019);
                    self.child(p, Mat3::from_rotation_z(0.068)).shape(
                        m,
                        &[(0., r, r, 0.), (0.016, r + 0.004, r + 0.004, 0.)],
                        11,
                        BRAID * (0.83 + 0.084 * (j % 2) as f32),
                        COTTON,
                    )
                }
                let lit = tip.center.y > 0.02;
                let coal = if lit {
                    vec3(1.36, 0.191, 0.012) * (1. + 0.19 * (t * 11.).cos())
                } else {
                    HAIR
                };
                tip.gem(
                    m,
                    Vec3::ZERO,
                    vec3(0.059, 0.076, 0.059),
                    coal,
                    11,
                    if lit { CHARCOAL } else { COTTON },
                );
                for i in 0..7 {
                    let (s, c) = (i as f32 * 2.4).sin_cos();
                    let p = vec3(s, 0., c) * 0.044;
                    tip.tube(
                        m,
                        p - Y * 0.047,
                        p * 1.23 + Y * (0.03 + 0.018 * c),
                        0.014,
                        0.009,
                        BROWN * 0.48,
                    )
                }
                return lit.then_some(tip.center);
            }
            0 => {
                tip.shaft(m, Z * 0.056, -Z * 0.071, 0.032, 0.042, STEEL, BRASS);
                let blade = tip.child(-Z * 0.057, Mat3::from_rotation_x(-PI * 0.5));
                blade.shape(
                    m,
                    &[
                        (0.0, 0.024, 0.042, 0.0),
                        (0.043, 0.015, 0.055, 0.008),
                        (0.078, 0.004, 0.086, 0.026),
                    ],
                    10,
                    STEEL,
                    BRASS,
                );
                blade.shape(
                    m,
                    &[(0.067, 0.011, 0.078, 0.02), (0.084, 0.002, 0.088, 0.027)],
                    10,
                    STEEL * 2.3,
                    BRASS,
                )
            }
            1..=3 => {
                tip.shape(
                    m,
                    &[
                        (0.0, 0.025, 0.017, 0.0),
                        (0.032, 0.098, 0.025, 0.0),
                        (0.14, 0.105, 0.02, -0.037),
                        (0.214, 0.048, 0.009, -0.066),
                        (0.241, 0.009, 0.002, -0.073),
                    ],
                    12,
                    STEEL,
                    BRASS,
                );
                tip.shaft(
                    m,
                    Y * 0.006,
                    Y * 0.176 - Z * 0.048,
                    0.017,
                    0.006,
                    STEEL * 1.4,
                    BRASS,
                )
            }
            34 => {
                for sign in [-1., 1.] {
                    let end = Z * (sign * 0.132) - Y * 0.023;
                    tip.shaft(m, Vec3::ZERO, end, 0.037, 0.024, STEEL, BRASS);
                    tip.shaft(
                        m,
                        end,
                        end * 1.74 - Y * 0.04,
                        0.024,
                        0.004,
                        STEEL * 1.28,
                        BRASS,
                    )
                }
            }
            35 | 37 | 38 => {
                tip.shaft(m, Z * 0.024, -Z * 0.11, 0.025, 0.031, STEEL, BRASS);
                tip.slab(m, -Z * 0.132, vec3(0.11, 0.009, 0.054), STEEL)
            }
            MACHETE => tip.forged_blade(m, t),
            _ => {}
        }
        if !torch {for v in &mut m.vtx[base..]{v.col=(Vec3::from_array(v.col)*tint).to_array();}}
        None
    }
}

fn equipped(t: Option<usize>) -> Option<usize> {
    t.filter(|k| matches!(*k,0..=3|34..=38|TORCH|HAMMER))
}
include!("castaway/motion.rs");

#[derive(Clone, Copy, Default)]
struct Action {
    wind: f32,
    hit: f32,
    follow: f32,
    reverse: bool,
    finish: bool,
}
impl Action {
    fn strength(self) -> f32 {
        self.wind + self.hit + self.follow
    }
    fn drive(self) -> f32 {
        self.hit + self.follow * 0.69
    }
    fn side(self) -> f32 {
        if self.reverse {
            -1.
        } else {
            1.
        }
    }
    // Motion is authored in aim space so a downward cut at a crab, a horizontal
    // cut on land and a dive all meet the same point on the reticle. Each key
    // gives an offset from the shoulder and a rotation about the hand.
    fn weapon(self, weapon: u8, heavy: bool) -> (Vec3, Mat3) {
        let w = self.strength().max(0.00001);
        let keys = |a: Vec3, b: Vec3, c: Vec3| {
            (a * self.wind + b * self.hit + c * self.follow) / w
        };
        let power = if heavy { 1. } else { 0. };
        let side = self.side();
        let arc = |angle: Vec3, edge: f32| {
            Mat3::from_rotation_y(angle.y)
                * Mat3::from_rotation_x(angle.x)
                * Mat3::from_rotation_z(angle.z)
                * Mat3::from_rotation_y(edge)
        };
        let strike = vec3(-PI * 0.5, 0., 0.);
        match weapon {
            // Lead with the point and recover it along the shaft.
            1 => return (
                keys(
                    vec3(0.19, -0.19, 0.041 + power * 0.16),
                    vec3(-0.13, -0.034, -0.63),
                    vec3(-0.062, -0.15, -0.52),
                ),
                arc(keys(
                    vec3(-1.27, 0.24 * side, 0.),
                    strike,
                    vec3(-1.81 - 0.13 * power, -0.12 * side, 0.),
                ), 0.),
            ),
            // Wide axe cuts, with the blade leading on both passes.
            2 if !self.finish => return (
                keys(
                    vec3(side * 0.47 - 0.06, 0.24, -0.17),
                    vec3(-0.12, -0.066, -0.62),
                    vec3(-side * 0.382 - 0.07, -0.317, -0.26),
                ),
                arc(keys(
                    vec3(-0.42, -side * 1.78, -0.25 * side),
                    strike,
                    vec3(-2.04, side * 1.67, 0.),
                ), side * 1.19),
            ),
            // A weighted vertical chop sinks lower and settles later.
            2 | 3 => return (
                keys(
                    vec3(0.061 * side, 0.38 + 0.121 * power, -0.124),
                    vec3(-0.113, -0.12, -0.62),
                    vec3(-0.161, -0.438, -0.394),
                ),
                arc(keys(
                    vec3(0.14 + 0.57 * power, 0., -0.47 * side),
                    strike,
                    vec3(-2.32 - 0.21 * power, side * 0.4, 0.),
                ), 0.),
            ),
            4 => return (
                keys(
                    vec3(-0.125, 0.069, -0.604),
                    vec3(-0.131, 0.073, -0.622),
                    vec3(-0.018, -0.053, -0.562),
                ),
                Mat3::from_rotation_z(-0.16 * self.follow),
            ),
            5 => return (
                keys(
                    vec3(0.23, 0.185 + 0.18 * power, -0.126),
                    vec3(-0.096, -0.083, -0.57),
                    vec3(-0.231, -0.212, -0.424),
                ),
                arc(keys(
                    vec3(0.33, -0.43, -0.39),
                    strike,
                    vec3(-1.78, 0.32, 0.21),
                ), 0.),
            ),
            _ => {}
        }
        let (start, load, end, release) = if self.finish {
            (
                vec3(0.14, 0.34 + 0.18 * power, -0.22),
                vec3(0.17 + 0.61 * power, 0.43, -0.43),
                vec3(-0.18 - 0.138 * power, -0.40, -0.39),
                vec3(-2.35 - 0.21 * power, 0.36, 0.18),
            )
        } else if self.reverse {
            (
                vec3(-0.49, -0.18, -0.23),
                vec3(-1.27, 1.45, -0.18),
                vec3(0.46, 0.14, -0.29),
                vec3(-1.32, -1.54, 0.09),
            )
        } else {
            (
                vec3(0.38, 0.19, -0.18),
                vec3(-0.72, -1.38, -0.25),
                vec3(-0.51, -0.23, -0.25),
                vec3(-1.88, 1.42, 0.12),
            )
        };
        let contact=if self.finish{vec3(-0.056,-0.214,-0.655)}
            else if self.reverse{vec3(0.083,0.095,-0.605)}else{vec3(-0.168,-0.042,-0.602)};
        let edge = if self.finish {
            0.
        } else if self.reverse {
            -1.4
        } else {
            1.04
        };
        (keys(start, contact, end), arc(keys(load, strike, release), edge))
    }
}
fn rotate_blend(a: Mat3, b: Mat3, t: f32) -> Mat3 {
    if t <= 0. {
        return a;
    }
    if t >= 1. {
        return b;
    }
    let to_q = |m: Mat3| glam::Quat::from_mat3(&m).normalize();
    Mat3::from_quat(to_q(a).slerp(to_q(b), t).normalize())
}
impl Actor {
    fn bow(&self, m: &mut Mesh, hand: Frame, action: Action) -> Vec3 {
        // The bow is modelled unstrung. Match both nocks and draw the
        // arrow along the camera axis until the projectile takes over.
        let pull = (action.wind + action.hit) * if self.heavy { 0.316 } else { 0.232 };
        let string = vec3(-0.038, 0.062, 0.25 + pull);
        for side in [-1., 1.] {
            hand.cord(m, vec3(0., 0.545 * side, 0.25), string, 0.0022, HEM);
        }
        if pull > 0.03 && action.follow == 0. {
            let tip = string - Z * 0.79;
            hand.cord(m, string, tip, 0.006, TAN);
            hand.shaft(m, tip + Z * 0.03, tip - Z * 0.039, 0.018, 0.001, STEEL, BRASS);
            for wing in [-1., 1.] {
                hand.tube(m, string - Z * 0.032 + Y * wing * 0.011, string - Z * 0.143, 0.009, 0.004, RED);
            }
        }
        hand.pt(string)
    }
    fn action(&self) -> Action {
        self.sample(0.)
    }
    fn sample(&self, ago: f32) -> Action {
        if self.deflect>0. && self.swing<=0.{
            let t=0.59-self.deflect-ago;
            return Action{wind:ease(t/0.085)*(1.-ease((t-0.18)/0.09)),hit:0.,follow:ease((t-0.18)/0.11)*(1.-ease((t-0.32)/0.27)),reverse:true,finish:false}
        }
        if self.swing <= 0. {
            return Action::default();
        }
        let (contact, total) = self.combo.map(|i| CUTS[i]).unwrap_or((0.196, TOOL_TIME));
        let t = total - self.swing - ago;
        // The finish holds its loaded pose before dropping into a short,
        // heavy arc. The lead foot settles just ahead of the cutting edge.
        let finisher = self.combo == Some(2);
        let crest = contact * if finisher && self.heavy { 0.79 } else if finisher { 0.705 } else { 0.625 };
        let end = contact + (total - contact) * if finisher { 0.21 } else { 0.295 };
        // Ease into anticipation and out of the recovery. Keep a nonzero
        // tangent through the frame that resolves the gameplay hit.
        let lift = ease(t / (crest * if finisher { 0.78 } else { 0.9 }));
        let a = unit((t - crest) / (contact - crest));
        let b = unit((t - contact) / (end - contact));
        let sweep = a * a;
        let release = b * (2. - b);
        let release_start = end + if finisher { 0.047 } else { 0. };
        let settle = ease((t - release_start) / (total - release_start));
        Action {
            wind: lift * (1. - sweep),
            hit: sweep * (1. - release),
            follow: release * (1. - settle),
            reverse: self.combo == Some(1),
            finish: self.combo == Some(2),
        }
    }
    fn hurt(&self) -> f32 {
        let u = 1. - self.recoil / HURT_TIME;
        ease(u / 0.132) * (1. - ease((u - 0.19) / 0.81))
    }
    // Trace the previous 66 ms of the same blade curve. No retained world
    // positions, so switching camera, rolling or teleporting leaves no streak.
    fn trail(&self, m: &mut Mesh, grip: Frame, gaze: Mat3, first: bool) {
        let Some(i) = self.combo else {
            return;
        };
        let t = CUTS[i].1 - self.swing - CUTS[i].0;
        if !(-0.059..0.118).contains(&t) {
            return;
        }
        let strength = ease((t + 0.059) / 0.055) * (1. - ease((t - 0.049) / 0.069));
        if strength < 0.07 {
            return;
        }
        let (current, orientation) = self.action().weapon(self.gear[0], self.heavy);
        let tip = match self.gear[0] {
            1 => Y * 1.16,
            2 => vec3(0., 0.63, -0.22),
            3 => vec3(0., 0.54, -0.2),
            _ => vec3(0., 0.522, -0.059),
        };
        let mut tail = grip.pt(tip);
        let scale = if first {
            vec3(0.73, 0.49, 0.73)
        } else {
            Vec3::ONE
        };
        let line = if self.riposte || self.heavy { 0.014 } else { 0.0084 };
        let mut radius = line * strength;
        for n in 1..=10 {
            let k = n as f32 / 10.;
            let pose = self.sample(0.066 * k);
            if pose.strength() < 0.99 {
                break;
            }
            let (reach, rotation) = pose.weapon(self.gear[0], self.heavy);
            let next = grip.pt(tip)
                + gaze * ((reach - current) * scale + rotation * tip - orientation * tip);
            let r = line * strength * (1. - 0.96 * k);
            grip.shaft(
                m,
                grip.axes.transpose() * (tail - grip.center),
                grip.axes.transpose() * (next - grip.center),
                radius,
                r,
                (if self.riposte {
                    vec3(3.1, 1.65, 0.31)
                } else {
                    vec3(1.02, 1.59, 1.77)
                }) * (1. - k * 0.65),
                BRASS,
            );
            tail = next;
            radius = r;
        }
    }
    // Return non-light tools to the pack on a free swim. Both views
    // consult the same guard and swing state. A loaded attack reaches full
    // draw before contact, even when it starts mid-stroke.
    fn stowed(&self, tool: Option<usize>) -> f32 {
        if tool.is_none() || tool == Some(TORCH) {
            return 0.;
        }
        let draw = (self.ready * 1.6).max(self.action().strength() * 2.1);
        ease((self.swim - 0.15) * 1.28) * (1. - ease(draw))
    }
    fn hands(&self, m: &mut Mesh, c: Camera, tool: Option<usize>) -> Option<Vec3> {
        let stowed = self.stowed(equipped(tool));
        let Some(k) = equipped(tool).filter(|_| stowed < 0.56) else {
            if !c.motion.foot && self.swim > 0.02 {
                // Match the visible reach to the third-person stroke. At
                // recovery the elbow and wrist travel outside the frustum.
                let eye = Frame {
                    center: c.eye,
                    axes: look(c.dir()),
                };
                let base = eye.shifted(vec3(0., -0.76, 0.37));
                let mut pose = shorehand::Pose::new(base, base, base);
                let run = ease(self.speed * 0.71);
                let pitch = -1.31 + 0.32 * (1. - self.dive);
                let sink = (1. - self.swim) * 0.36 + 0.24 * unit(self.spin / ROLL_TIME);
                for side in [-1., 1.] {
                    let f = eye.child(
                        vec3(side * 0.202, -0.21 - sink, 0.086),
                        Mat3::from_rotation_x(pitch),
                    );
                    let palm = water_reach(self.gait, side, run, self.dive);
                    let elbow = joint(Vec3::ZERO, palm, elbow_hint(side, 1., 0.), 0.315, 0.331);
                    pose.arm(f, Vec3::ZERO, elbow, palm, side);
                }
                pose.draw(m, false, true, 0.);
            }
            return None;
        };
        if !c.motion.foot && !matches!(k, TORCH | MACHETE | HAMMER | 0 | 34) {
            return None;
        }
        let action = self.action();
        let wind = action.wind;
        let cut = action.drive();
        let ratio = unit(self.speed * 0.23);
        let sway = ratio * self.gait.sin();
        let roll = 1. - self.spin / ROLL_TIME;
        let drop = ease(roll / 0.18) * (1. - ease((roll - 0.78) / 0.22));
        if drop > 0.99 {
            return None;
        }
        let pulse = 0.009 * (c.t * 2.68).sin() + 0.013 * ratio * (2. * self.gait).cos();
        let f = Frame {
            center: c.eye,
            axes: look(c.dir()),
        };
        let reach = if k == TORCH { 0.56 } else { 0.49 };
        let mut offset = vec3(
            0.246 + 0.023 * sway + self.lean * 0.105,
            -0.201 + pulse - 0.068 * self.landing - self.swim * 0.029,
            -reach + 0.018 * sway + self.swim * 0.037,
        );
        let mut axes = Mat3::from_rotation_x(if k == TORCH { -0.32 } else { -0.686 })
            * Mat3::from_rotation_z(-0.096 - sway * 0.063);
        let block = ease(self.block) * (1. - action.strength()) * (1. - drop);
        if k == MACHETE {
            let (tilt, cant) = match self.gear[0] {
                1 => (-1.31, 0.123),
                2 | 3 => (-0.69, 0.151),
                4 => (-0.089, -0.26),
                5 => (-0.35, -0.064),
                _ => (-0.89, 0.24),
            };
            axes = Mat3::from_rotation_x(tilt) * Mat3::from_rotation_z(cant - sway * 0.062);
            if self.gear[0] == 0 {
                axes *= Mat3::from_rotation_y(0.72 + self.lean * 0.09);
            }
            offset = offset.lerp(vec3(0.217, -0.124, -0.58), block);
            axes = rotate_blend(axes, Mat3::from_rotation_z(1.086)
                * Mat3::from_rotation_x(-0.34), block);
        }
        if k == MACHETE && action.strength() > 0. {
            let (path, blade) = action.weapon(self.gear[0], self.heavy);
            let toward = vec3(0.149, -0.122, -0.261)
                + path * vec3(0.73, 0.49, 0.73)
                + vec3(0.022, 0.077, -0.112) * action.hit
                + vec3(0.068, -0.032, 0.022) * action.follow;
            offset = offset.lerp(toward, action.strength());
            axes = rotate_blend(axes, blade, action.strength());
        } else if k != TORCH {
            offset += vec3(0.073, 0.202, 0.135) * wind + vec3(-0.147, -0.068, -0.143) * cut;
            axes *= Mat3::from_rotation_x(0.93 * wind - 1.12 * cut);
        }
        offset += vec3(0.093, -0.173, 0.112) * self.hurt() - Y * drop * 0.67;
        offset -= Y * stowed;
        axes *=
            Mat3::from_rotation_z(-0.51 * self.hurt()) * Mat3::from_rotation_x(0.26 * self.hurt());
        let hand = f.child(offset, axes);
        // Bind the same forearms to the first-person camera. Shoulder
        // anchors remain below the near plane during wide arcs.
        let base = f.shifted(vec3(0., -0.87, 0.26));
        let mut pose = shorehand::Pose::new(base, base, base);
        let mut brace = vec3(-0.294 - 0.021 * sway, -0.363 + 0.015 * sway, -0.309)
            + vec3(-0.059, 0.201, -0.148) * wind
            + vec3(-0.256, -0.025, 0.031) * cut
            + vec3(-0.04, 0.231, -0.078) * self.hurt();
        brace = brace.lerp(vec3(-0.126, -0.223, -0.543), block);
        if k == MACHETE && self.gear[0] == 4 {
            let string = self.bow(m, hand, action);
            brace = brace.lerp(f.axes.transpose() * (string - f.center), action.wind + action.hit);
        }
        for (side, palm) in [(-1., brace), (1., offset)] {
            let elbow = palm
                + (vec3(side * 0.35, -0.445, -0.105) - palm)
                    .try_normalize()
                    .unwrap_or(Z)
                    * 0.331;
            let shoulder = elbow + vec3(-side * 0.1, 0.054, 0.289);
            pose.arm(f, shoulder, elbow, palm, side);
        }
        if k==MACHETE&&self.gear[2]>0 {
            f.child(brace, Mat3::from_rotation_y(0.87 * (1. - block))).buckler(m,self.gear[2]);
        }
        pose.grip(hand, f.axes.x_axis, 1.);
        pose.draw(m, true, true, 0.76);
        if k == MACHETE && self.gear[0]<4 {
            self.trail(m, hand, f.axes, true);
        }
        hand.tool(m,k,c.t,self.gear)
    }
    fn figure(
        &self,
        m: &mut Mesh,
        c: Camera,
        tool: Option<usize>,
        sitting: bool,
        terrain_feet: bool,
    ) -> Option<Vec3> {
        let first = m.vtx.len();
        let active = self.spin > 0.0 && c.motion.foot && !sitting;
        // A submerged dodge is a push, bank and scissor recovery. Keep
        // both the eye and the camera stable throughout the manoeuvre.
        let slide = if self.spin > 0. && !c.motion.foot && !sitting {
            let f = 1. - self.spin / ROLL_TIME;
            ease(f / 0.31) * (1. - ease((f - 0.48) / 0.52))
        } else {
            0.
        };
        let roll = if active {
            1. - self.spin / ROLL_TIME
        } else {
            0.
        };
        let tuck = ease(roll / 0.26) * (1. - ease((roll - 0.70) / 0.30));
        let wade = if sitting || active || self.climbing {
            0.
        } else if self.last.is_none() {
            if c.motion.foot {
                0.
            } else {
                1.
            }
        } else {
            self.swim
        };
        let face = if self.climbing || sitting || self.targeted && !active {
            heading(c)
        } else {
            self.heading.try_normalize().unwrap_or(heading(c))
        };
        let local = look(face);
        let travel = local.transpose() * self.travel;
        let direction = travel / travel.length().max(0.56);
        let stagger = if c.motion.foot && !sitting {
            ease(c.motion.fall.abs() * 0.42)
        } else {
            0.
        };
        let gait = self.gait;
        let run = if active || sitting {
            0.
        } else {
            ease(self.speed * 0.71) * (1. - stagger)
        };
        let walk = run * (1. - wade);
        let pace = Stride::at(self.speed);
        let sprint = pace.sprint * walk;
        let breathing = (c.t * 2.41).sin();
        let action = if active || sitting {
            Action::default()
        } else {
            self.action()
        };
        let attack = action.strength();
        let block = if active || sitting || self.climbing { 0. } else {
            ease(self.block) * (1. - attack)
        };
        let wind = action.wind;
        let cut = action.drive();
        let side_bias = action.side();
        let heavy = if self.heavy && action.finish { 1. } else if action.finish { 0.56 } else { 0. };
        // Rotate the hips before the chest and the hand. The weight shift
        // starts under the wind-up even before the strike is committed.
        let lower = if active || sitting {
            action
        } else {
            self.sample(-0.052)
        };
        let plant = lower.drive();
        let shift = lower.wind;
        let ready = if active || sitting { 0. } else { self.ready };
        let hurt = if sitting || active { 0. } else { self.hurt() };
        let bob = pace.hip(gait) * walk + breathing * 0.003;
        let compression = if sitting || active {
            0.
        } else {
            // Straighten the resting knee. The supporting leg still needs
            // a small bend so it can take the player's weight on contact.
            -0.021 * (1. - walk) * (1. - ready) * (1. - hurt)
                + ready * 0.042
                + block * 0.082
                + cut * (0.049 + 0.073 * heavy)
                + wind * 0.025
                + hurt * 0.118
                + 0.119 * ease(self.landing)
                + 0.012 * walk
        };
        let anchor = if sitting { 0.775 } else { 0. };
        // Keep the body trailing the eyes. Looking up on a dive raises the
        // shoulders instead of folding the swimmer upside down.
        let dive = if self.last.is_none() {
            if c.float {
                0.
            } else {
                wade
            }
        } else {
            self.dive
        };
        let tread = 0.15 + 1.095 * run;
        let lift = self
            .vertical
            .atan2(self.travel.length().max(0.7))
            .clamp(-1.16, 1.08);
        let descent = 1.13 + 0.28 * run - 0.78 * lift - 0.11 * c.pitch;
        let undulate = 0.106 * (gait - 1.54).sin() * run * dive * (1. - attack);
        let pitch = -(tread + (descent - tread) * dive - undulate) * wade;
        let corkscrew = wade
            * (0.064 + 0.392 * run)
            * (gait + 0.31).sin()
            * (1. - 0.92 * dive)
            * (1. - 0.81 * attack);
        let align = local * Mat3::from_rotation_x(pitch);
        let roll_dir = local.transpose() * self.roll_heading;
        let spin = if active {
            // Roll around a local axis perpendicular to the actual movement.
            // This preserves target facing through side and backward dodges.
            Mat3::from_axis_angle(
                Y.cross(roll_dir).normalize_or_zero(),
                TAU * ease((roll - 0.07) / 0.84),
            )
        } else if slide > 0. {
            Mat3::from_rotation_y(-roll_dir.x * slide * 1.06)
                * Mat3::from_rotation_x(-roll_dir.z * slide * 0.39)
        } else {
            Mat3::IDENTITY
        };
        let body = align * spin;
        let lateral = (0.038 - 0.016 * pace.sprint) * walk * (gait - pace.stance * PI).cos()
            - side_bias * (0.062 * shift - 0.079 * plant);
        let drive = plant * (0.142 + 0.06 * heavy) - shift * (0.077 + 0.027 * heavy) - 0.142 * hurt;
        let hip = c.eye
            - Y * (anchor + 0.345 * tuck + (compression - bob) * (1. - wade))
            - align * Y * 0.71
            + align * vec3(lateral, 0., -drive) * (1. - wade);
        let f = Frame {
            center: hip,
            axes: body,
        };
        let drive_leg = (gait - 0.22 + (0.48 - pace.stance) * PI).cos();
        let stride_twist =
            -drive_leg * (0.127 + 0.071 * sprint) * walk * (-direction.z) * (1. - 0.76 * attack);
        let aim_down = c.pitch.clamp(-0.85, 0.49);
        let lean = -0.032 - 0.089 * walk - 0.162 * sprint - 0.076 * ready - 1.13 * tuck - 0.102 * block
            + 0.12 * wind
            - cut * (0.225 + 0.20 * heavy - 0.25 * aim_down)
            + 0.385 * hurt
            - 0.184 * self.landing * (1. - wade)
            - 0.06 * stagger;
        let swivel = stride_twist + corkscrew - 0.146 * ready - 0.35 * block
            + 0.39 * hurt
            + side_bias
                * (-0.73 * wind + 0.56 * action.hit + 0.95 * action.follow)
                * (1. - 0.46 * heavy);
        let bank = self.lean - direction.x * 0.11 * walk
            + 0.16 * tuck
            + 0.193 * hurt
            + side_bias * (0.049 * wind - 0.106 * cut);
        let chest = f.child(
            Y * (breathing * 0.004),
            Mat3::from_rotation_z(bank)
                * Mat3::from_rotation_y(swivel)
                * Mat3::from_rotation_x(lean),
        );
        chest.harness(m, self.hide);
        chest.scarf(m, c.t, run, wade);
        let pelvis_yaw =
            -0.74 * stride_twist + 0.36 * corkscrew + side_bias * (-0.33 * shift + 0.38 * plant)
                - 0.085 * ready;
        let pelvis = f.child(
            -Y * 0.01,
            Mat3::from_rotation_y(pelvis_yaw) * Mat3::from_rotation_z(-0.044 * walk * gait.cos()),
        );
        let head = chest.child(
            vec3(0., 0.688, -0.034),
            Mat3::from_rotation_y(-swivel * 0.74 + 0.053 * (c.t * 0.91).sin() * (1. - ready))
                * Mat3::from_rotation_z(-0.69 * bank + 0.12 * hurt)
                * Mat3::from_rotation_x(
                    0.064 + 0.31 * c.pitch - 0.71 * tuck + wade * (0.41 + 0.22 * run + 0.27 * dive)
                        - lean * 0.45 * (1. - tuck)
                        + 0.11 * hurt,
                ),
        );
        let mut pose = shorehand::Pose::new(pelvis, chest, head);
        let item = if sitting { None } else { equipped(tool) };
        let stowed = self.stowed(item);
        if let Some(k) = item.filter(|_| stowed >= 0.56) {
            // Place the shaft diagonally across the satchel. The shorter
            // blade rides higher, with its hilt above the belt.
            let socket = chest.child(
                vec3(
                    -0.048,
                    if k == MACHETE { 0.22 } else { 0.165 },
                    0.247 + if self.hide { 0.025 } else { 0. },
                ),
                Mat3::from_rotation_z(-0.747) * Mat3::from_rotation_y(1.52),
            );
            socket.tool(m,k,c.t,self.gear);
            socket.tube(m, -Y * 0.029, Y * 0.012, 0.028, 0.028, BROWN);
        }
        let gaze = look(c.dir());
        let aim = chest.axes.transpose() * gaze;
        let mut light = None;
        let mut bow_string = None;
        for side in [1., -1.] {
            let phase = gait + if side < 0. { PI } else { 0. };
            let (reach, lift, toe) = pace.ankle(phase);
            let stride = reach * walk;
            let seat = if sitting { 1. } else { 0. };
            let step_out = if side * side_bias > 0. { 1. } else { -1. };
            let lunge = 0.062 * ready
                + if step_out > 0. {
                    0.043 * shift + plant * (0.216 + 0.072 * heavy)
                } else {
                    0.012 * shift
                };
            let at_rest = 1. - walk * 0.77;
            let mut grade = 0.;
            let mut ankle = vec3(
                side * (0.108 - 0.029 * walk + 0.077 * ready + 0.03 * attack)
                    - lateral * (1. - lift * walk),
                -0.823 - bob + compression + lift * walk + 0.165 * stagger,
                drive - step_out * lunge * at_rest - stagger * (0.21 * side - 0.076)
                    + side * 0.246 * block * at_rest,
            );
            ankle.z += direction.z * stride;
            // A guarded side-step opens and closes the stance. Let the
            // trailing boot follow instead of crossing the leading leg.
            let strafe = direction.x.abs() * walk * ready;
            ankle.x += direction.x * stride * (0.74 - 0.28 * strafe);
            ankle.x += side * 0.032 * strafe;
            ankle.z += side * 0.069 * strafe * direction.x;
            if side * ankle.x < 0.057 {
                ankle.x = side * 0.057;
            }
            // Step through the cut and pull the leading foot back on release.
            if step_out > 0. {
                ankle.y += at_rest
                    * (0.086 * (4. * lower.hit * shift)
                        + 0.068 * 4. * action.follow * (1. - attack));
            }
            if sitting {
                ankle = vec3(side * 0.153, -0.05, -0.515 - side * 0.092)
            }
            if terrain_feet && c.motion.foot && !active && c.motion.fall.abs() < 0.03 && wade < 0.05
            {
                let p = f.pt(ankle);
                let level = c.eye.y - walking::EYE;
                let floor = |q: Vec3| {
                    let rock = terrain::footing(q.with_y(level + 0.374));
                    let h = construction::support(q.with_y(c.eye.y), rock);
                    if h > level + 0.385 || h < level - 0.38 {
                        0.
                    } else {
                        h - level
                    }
                };
                let middle = floor(p);
                // Feet roll onto the front edge of a boulder before the
                // controller's centre crosses the lip. Keep the toe and heel
                // supported on reachable rock, never on an overhanging wall.
                let front = floor(p + face * 0.166);
                let back = floor(p - face * 0.066);
                let slope = ((front - back) / 0.232).atan().clamp(-0.46, 0.46);
                let load = 1. - ease(lift * walk / 0.12);
                grade = slope * load;
                let tilt = grade.sin();
                let shelf = middle.max(back + 0.066 * tilt).max(front - 0.166 * tilt);
                ankle.y += shelf.clamp(-0.042, 0.316);
            }
            // Scissor kick, with the ankle trailing the knee. A stationary
            // surface swimmer sweeps a wider arc to tread water.
            let kick = phase * 3. + 0.34;
            let tread_toe = vec3(
                side * (0.16 + 0.079 * phase.cos()),
                -0.687 + 0.079 * phase.sin(),
                -0.18 * (phase + 0.54).sin(),
            );
            let swimming_toe = vec3(
                side * (0.114 + 0.036 * phase.cos()),
                -0.78 + 0.055 * kick.sin(),
                -(0.134 + 0.15 * run) * kick.cos(),
            );
            ankle = ankle.lerp(
                tread_toe.lerp(swimming_toe.lerp(dive_foot(gait, side), dive), run),
                wade,
            );
            if slide > 0. {
                let kick = (1. - self.spin / ROLL_TIME) * TAU;
                let leg = vec3(
                    side * 0.18 - 0.2 * roll_dir.x,
                    -0.69 + 0.113 * side * kick.cos(),
                    side * kick.sin() * 0.32,
                );
                ankle = ankle.lerp(leg, slide);
            }
            ankle = ankle.lerp(
                vec3(side * 0.139, -0.312 + 0.054 * side, -0.107 + 0.068 * side),
                tuck,
            );
            if self.climbing {
                let phase=(c.eye.y*5.3).sin()*side;
                ankle=vec3(side*(0.18+0.04*phase),-0.55+0.18*phase,-0.285-0.042*phase);
            }
            let leg = body.transpose() * (pelvis.pt(X * (0.079 * side)) - hip);
            // Keep the foot planted by shortening horizontal reach first.
            let dy = (ankle.y - leg.y).clamp(-0.846, 0.846);
            ankle = leg
                + (ankle - leg)
                    .with_y(0.)
                    .clamp_length_max((0.849f32.powi(2) - dy * dy).sqrt())
                + Y * dy;
            let knee = joint(
                leg,
                ankle,
                vec3(
                    side * (0.086 + 0.42 * seat + wade * dive * run * 1.14)
                        + 0.21 * direction.x * walk,
                    0.1,
                    -1.,
                ),
                0.423,
                0.427,
            );
            let flex = grade + toe * walk + 0.36 * seat
                - wade * (0.91 + 0.19 * dive + 0.128 * kick.cos())
                - 0.5 * tuck;
            let yaw = -side * (0.07 + 0.19 * ready) * (1. - wade) - 0.22 * direction.x * walk;
            pose.leg(f, leg, knee, ankle, side, flex, yaw);
            let holding = side > 0. && item.is_some();
            let is_light = holding && item == Some(TORCH);
            let blade = holding && item == Some(MACHETE);
            let shoulder = vec3(side * 0.195, 0.467, 0.012);
            let swing = side * drive_leg * walk;
            let forward_arm = (-swing).max(0.);
            let mut palm = vec3(
                side * (0.267 + 0.019 * swing + 0.036 * ready) - direction.x * 0.144 * swing,
                -0.107
                    + 0.087 * swing.abs()
                    + sprint * (0.146 + 0.241 * forward_arm)
                    + 0.11 * ready,
                -0.083 - direction.z * swing * (0.247 + 0.097 * sprint) - sprint * 0.092,
            );
            let mut grip_axes = Mat3::from_rotation_x(-1.34) * Mat3::from_rotation_z(-0.14 * side);
            if is_light {
                palm = vec3(0.32, 0.163 + 0.034 * swing, -0.421);
                grip_axes = Mat3::from_rotation_x(-0.23 - pitch) * Mat3::from_rotation_z(-0.14);
            } else if holding {
                palm = vec3(0.294, 0.095 + 0.076 * swing, -0.319 + 0.096 * swing);
                if blade {
                    palm += vec3(0.096, 0.069, 0.069) * (1. - ready)
                        + vec3(0.012, 0.134, -0.059) * ready;
                    let (carry, raised, cant) = match self.gear[0] {
                        1 => (-1.24, -1.394, 0.11),
                        2 => (-1.96, -0.66, -0.38),
                        3 => (-0.43, -0.91, -0.16),
                        4 => (-0.19, -0.083, -0.46),
                        5 => (-0.076, -0.37, -0.19),
                        _ => (-1.73, -0.8, -0.21),
                    };
                    grip_axes = Mat3::from_rotation_x(carry + (raised - carry) * ready + 0.081 * swing)
                        * Mat3::from_rotation_z(cant + 0.14 * ready);
                } else {
                    palm = palm.lerp(vec3(0.361, 0.71, -0.24), wind);
                    palm = palm.lerp(vec3(0.121, 0.186, -0.464), cut);
                    grip_axes = Mat3::from_rotation_x(-0.61 + wind * 1.65 - 1.24 * cut)
                        * Mat3::from_rotation_z(-0.14);
                }
            } else if sitting {
                palm = vec3(0.247 * side, 0.228, -0.319)
            } else {
                palm = palm.lerp(
                    vec3(side * 0.289, 0.238 + 0.032 * swing, -0.368),
                    ready * 0.84,
                );
                palm = palm.lerp(vec3(side * 0.257, 0.361, -0.336), stagger);
            }
            if !is_light && wade > 0. {
                // Carry readied equipment close to the ribs.
                let free = shoulder + water_reach(gait, side, run, dive);
                let pull = if holding {
                    grip_axes = rotate_blend(
                        grip_axes,
                        Mat3::from_rotation_x(-0.47) * Mat3::from_rotation_z(-0.78),
                        wade,
                    );
                    let carry = vec3(0.356, 0.221 + 0.065 * phase.cos(), -0.256);
                    carry.lerp(free, stowed)
                } else {
                    free
                };
                palm = palm.lerp(pull, wade);
                if slide > 0. {
                    let leading = (side * roll_dir.x).max(0.);
                    let reach = vec3(side * (0.33 + 0.22 * leading), 0.21 + 0.55 * leading, -0.21);
                    palm = palm.lerp(reach, slide);
                }
            }
            if block > 0. {
                let guard = if side > 0. {
                    vec3(0.104, -0.104, -0.433)
                } else {
                    vec3(0.126, -0.027, -0.53)
                };
                palm = palm.lerp(shoulder + aim * guard, block);
                grip_axes = rotate_blend(grip_axes, aim * Mat3::from_rotation_z(1.08)
                    * Mat3::from_rotation_x(-0.33), block);
            }
            if blade && attack > 0. {
                let (reach, axes) = action.weapon(self.gear[0], self.heavy);
                palm = palm.lerp(shoulder + aim * reach, attack);
                grip_axes = rotate_blend(grip_axes, aim * axes, attack);
            } else if side < 0. && attack > 0. {
                let brace = vec3(-0.34, 0.31, -0.381);
                let counter = vec3(-0.507, 0.172, 0.239 * side_bias);
                palm = palm.lerp(brace, wind).lerp(counter, cut);
                if let Some(string) = bow_string {
                    palm = palm.lerp(string, wind + action.hit);
                }
            }
            palm = palm.lerp(vec3(side * 0.21, 0.40, -0.23), hurt * 0.59 * (1. - attack));
            palm = palm.lerp(vec3(side * 0.22, 0.517, -0.249), tuck);
            if self.climbing {
                let phase=(c.eye.y*5.3).sin()*side;
                palm=shoulder+vec3(side*0.155,0.178-0.264*phase,-0.413);
                grip_axes=Mat3::from_rotation_x(-0.70);
            }
            palm = shoulder + (palm - shoulder).clamp_length_max(0.644);
            let elbow = joint(
                shoulder,
                palm,
                elbow_hint(
                    side,
                    if holding {
                        stowed
                    } else {
                        wade * (1. - attack)
                    },
                    attack,
                ),
                0.315,
                0.331,
            );
            pose.arm(chest, shoulder, elbow, palm, side);
            if side<0.&&item==Some(MACHETE)&&self.gear[2]>0&&stowed<0.56 {
                let face = rotate_blend(Mat3::from_rotation_y(1.023), aim, block);
                chest.child(palm, face).buckler(m,self.gear[2]);
            }
            let grip = chest.child(palm, grip_axes);

            if let Some(id) = item.filter(|_| holding && stowed < 0.56) {
                pose.grip(grip, local.x_axis, 1. - stowed);
                light = grip.tool(m,id,c.t,self.gear);
                if blade && self.gear[0] == 4 {
                    let string = self.bow(m, grip, action);
                    bow_string = Some(chest.axes.transpose() * (string - chest.center));
                }
                if blade && self.gear[0]<4 {
                    self.trail(m, grip, gaze, false);
                }
            }
        }
        pose.draw(
            m,
            item.is_some() && stowed < 0.56,
            false,
            (0.54 + 0.46 * ready) * (1. - wade),
        );
        if active {
            // Ground the tucked silhouette without bobbing the physical eye.
            let min = m.vtx[first..]
                .iter()
                .map(|v| v.p[1])
                .fold(f32::INFINITY, f32::min);
            let adjust = (c.eye.y - walking::EYE - min) * ease(tuck * 2.);
            for v in &mut m.vtx[first..] {
                v.p[1] += adjust
            }
        }
        light
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn camera() -> Camera {
        let mut c = Camera {
            eye: vec3(1., walking::EYE, 1.),
            yaw: 0.64,
            pitch: -0.12,
            fov: 72.,
            t: 11.,
            rain: 0.,
            day: 1.,
            band: -100.,
            float: false,
            motion: Default::default(),
            sky: Default::default(),
        };
        c.motion.foot = true;
        c
    }
    fn verify(mesh: &Mesh) {
        assert!(!mesh.idx.is_empty());
        for vertex in &mesh.vtx {
            let v = Vec3::from_array(vertex.p);
            let n = Vec3::from_array(vertex.n);
            assert!(v.is_finite() && n.is_normalized());
        }
        for tri in mesh.idx.chunks_exact(3) {
            let point = |i: usize| Vec3::from_array(mesh.vtx[tri[i] as usize].p);
            let normal = |i: usize| Vec3::from_array(mesh.vtx[tri[i] as usize].n);
            let ab = point(1) - point(0);
            let ac = point(2) - point(0);
            let face = ab.cross(ac);
            assert!(face.length_squared() > 1e-19, "Collapsed triangle {tri:?}");
            let facing = face.dot(normal(0) + normal(1) + normal(2));
            assert!(facing > -0.000001, "Inverted face {tri:?}");
        }
    }
    #[test]
    fn held_light_tracks_the_hand_in_both_views() {
        let mut a = Actor::default();
        let c = camera();
        let mut m = Mesh::default();
        let tip = a.draw(&mut m, c, c, Some(TORCH), false).unwrap();
        let offset = tip - c.eye;
        assert!(offset.dot(c.dir()) > 0.36 && offset.dot(heading(c).cross(Y)) > 0.16);
        verify(&m);
        a.set_hide(true);
        let mut m = Mesh::default();
        let tip = a.figure(&mut m, c, Some(TORCH), false, false).unwrap();
        assert!(tip.y > 1.3 && tip.y < 2.);
        assert!(m.vtx.len() > 2900 && m.vtx.len() < 36000);
        verify(&m);
        let mut c = c;
        c.eye.y = -2.;
        assert!(a.hands(&mut Mesh::default(), c, Some(TORCH)).is_none());
    }
    #[test]
    fn locked_strafe_faces_the_target_and_teleport_resets_stride() {
        let mut a = Actor::default();
        let mut c = camera();
        a.tick(0.01, c);
        a.set_targeted(true);
        for _ in 0..8 {
            c.eye += X * 0.15;
            a.tick(0.05, c);
        }
        assert!(a.heading.dot(heading(c)) > 0.999);
        assert!(a.speed > 1.);
        a.roll(-Z);
        c.eye += Z * 100.;
        a.tick(0.04, c);
        assert_eq!(a.speed, 0.);
        assert_eq!(a.spin, 0.);
    }
    #[test]
    fn contact_follows_the_aim_on_land_and_in_water() {
        for (i, (contact, duration)) in CUTS.iter().copied().enumerate() {
            for wet in [false, true] {
                let mut a = Actor::default();
                let mut c = camera();
                c.motion.foot = !wet;
                c.pitch = if wet { -1.12 } else { -0.28 };
                c.eye.y = if wet { -3.0 } else { walking::EYE };
                a.tick(0., c);
                a.strike(i);
                for _ in 0..10 {
                    a.tick(contact / 10., c);
                }
                let q = a.action();
                assert!(q.hit > 0.9999);
                assert_eq!(q.reverse, i == 1);
                assert_eq!(q.finish, i == 2);
                assert!((q.weapon(0, false).1 * Y).dot(-Z) > 0.99);
                for elapsed in [0., 0.027, 0.068] {
                    a.tick(elapsed, c);
                    let mut first = Mesh::default();
                    let mut third = Mesh::default();
                    a.hands(&mut first, c, Some(MACHETE));
                    a.figure(&mut third, c, Some(MACHETE), false, false);
                    verify(&first);
                    verify(&third);
                }
                for _ in 0..10 {
                    a.tick((duration - contact) / 10., c);
                }
                assert_eq!(a.action().strength(), 0.);
            }
        }
    }
    #[test]
    fn weapon_contact_matches_controller_and_guard_lifts_the_shield() {
        let mut a = Actor::default();
        let c = camera();
        a.tick(0., c);
        for k in 0..6 {
            a.gear = [k, 4, if k < 4 { 4 } else { 0 }, 1];
            for heavy in [false, true] {
                let combo = if heavy { 2 } else { 0 };
                let (impact, duration) = CUTS[combo];
                let timing = attack_timing(k as usize, heavy);
                a.strike(combo);
                for elapsed in [impact * 0.72, impact, impact + 0.095] {
                    a.set_combat(false, heavy, (duration - elapsed) * timing);
                    let pose = a.action();
                    if elapsed == impact {
                        assert!(pose.hit > 0.999);
                        let axis = pose.weapon(k, heavy).1;
                        let direction = if k == 4 { -axis.z_axis } else { axis.y_axis };
                        assert!(direction.dot(-Z) > 0.999);
                    }
                    for first in [false, true] {
                        let mut mesh = Mesh::default();
                        let mut view = c;
                        if !first { view.eye += Z * 3.; }
                        a.draw(&mut mesh, c, view, Some(MACHETE), false);
                        verify(&mesh);
                        assert!(mesh.vtx.iter().all(|v| (v.motion[3] == -45.) == first));
                    }
                }
                a.set_combat(false, false, 0.);
            }
        }
        a.gear = [0, 1, 3, 0];
        let mut heights = Vec::new();
        a.set_combat(true, false, 0.);
        for dt in [0., 0.06, 0.07] {
            a.tick(dt, c);
            let mut mesh = Mesh::default();
            a.hands(&mut mesh, c, Some(MACHETE));
            verify(&mesh);
            heights.push(mesh.vtx[0].p[1]);
        }
        assert!(heights[0] < heights[1] && heights[1] < heights[2]);
    }
    #[test]
    fn underwater_dodges_and_counters_keep_the_eye_and_blade_intact() {
        let mut c = camera();
        c.motion.foot = false;
        c.eye.y = -5.;
        let mut actor = Actor::default();
        actor.tick(0., c);
        for dir in [X, -X, Z, -Z] {
            actor.roll(dir);
            for _ in 0..8 {
                actor.tick(0.078, c);
                let mut mesh = Mesh::default();
                actor.figure(&mut mesh, c, Some(MACHETE), false, false);
                verify(&mesh);
                assert_eq!(actor.view(c, false, false, None).eye, c.eye);
            }
            actor.strike(2);
            actor.counter();
            for _ in 0..4 {
                actor.tick(0.08, c);
            }
            let mut mesh = Mesh::default();
            actor.hands(&mut mesh, c, Some(MACHETE));
            verify(&mesh);
        }
    }
    #[test]
    fn directional_footwork_and_hits_preserve_the_camera() {
        let mut a = Actor::default();
        let mut c = camera();
        a.tick(0., c);
        a.set_targeted(true);
        for axis in [X, -Z, -X, Z] {
            for _ in 0..12 {
                c.eye += axis * 0.1;
                a.tick(0.032, c);
            }
            assert!(a.travel.normalize().dot(axis) > 0.99);
            assert!(a.heading.dot(heading(c)) > 0.99);
            let eye = c.eye;
            a.flinch();
            a.tick(0.061, c);
            assert!(a.hurt() > 0.99);
            let mut m = Mesh::default();
            a.figure(&mut m, c, Some(MACHETE), false, false);
            verify(&m);
            a.roll(axis);
            for _ in 0..7 {
                a.tick(0.093, c);
                let mut m = Mesh::default();
                a.figure(&mut m, c, Some(MACHETE), false, false);
                verify(&m);
            }
            assert_eq!(eye, c.eye);
            assert_eq!(a.hurt(), 0.);
        }
    }
    #[test]
    fn free_swim_pack_preserves_both_arms_and_draws_for_combat() {
        let mut actor = Actor::default();
        let mut c = camera();
        c.motion.foot = false;
        c.eye.y = -2.;
        actor.tick(0., c);
        for i in 0..48 {
            actor.gait = i as f32 * TAU / 48.;
            actor.speed = 3.4;
            c.float = i >= 24;
            actor.dive = if c.float { 0. } else { 1. };
            let mut free = Mesh::default();
            let mut packed = Mesh::default();
            let mut hands = Mesh::default();
            actor.figure(&mut free, c, None, false, false);
            actor.figure(&mut packed, c, Some(MACHETE), false, false);
            actor.hands(&mut hands, c, Some(MACHETE));
            verify(&packed);
            verify(&hands);
            assert!(packed.vtx.len() > free.vtx.len());
            // The body is appended after equipment. Check the actual
            // deformed vertex positions across the full stroke.
            let count = shorehand::vertex_count();
            let body_free = &free.vtx[free.vtx.len() - count..];
            let body_packed = &packed.vtx[packed.vtx.len() - count..];
            assert!(body_free
                .iter()
                .zip(body_packed)
                .all(|(a, b)| Vec3::from_array(a.p).distance(Vec3::from_array(b.p)) < 1e-5));
        }
        assert_eq!(actor.stowed(Some(TORCH)), 0.);
        actor.strike(1);
        actor.tick(0.095, c);
        assert_eq!(actor.stowed(Some(MACHETE)), 0.);
        actor.set_targeted(true);
        for _ in 0..8 {
            actor.tick(0.1, c);
        }
        assert_eq!(actor.stowed(Some(MACHETE)), 0.);
        actor.set_targeted(false);
        for _ in 0..15 {
            actor.tick(0.1, c);
        }
        assert!(actor.stowed(Some(MACHETE)) > 0.99);
    }
    #[test]
    fn armory_is_sound_in_both_views(){
        let mut a=Actor::default();
        let c=camera();a.tick(0.015,c);
        for k in 0..6{
            a.gear=[k,6,if k<4{6}else{0},2];a.strike(0);a.tick(0.098,c);
            for first in [true,false]{
                let mut m=Mesh::default();
                let mut seen=c;if !first{seen.eye+=Z*3.0;}a.draw(&mut m,c,seen,Some(36),false);
                verify(&m);
            }
        }
    }
    #[test]
    fn poses_remain_finite_and_roll_does_not_move_eye() {
        let mut a = Actor::default();
        let mut c = camera();
        let eye = c.eye;
        a.tick(0.01, c);
        a.roll(X);
        for i in 0..8 {
            a.tick(0.076, c);
            let mut m = Mesh::default();
            a.figure(&mut m, c, Some(34), false, false);
            verify(&m);
            assert_eq!(eye, c.eye);
            if i == 7 {
                assert_eq!(a.spin, 0.)
            }
        }
        for id in [0, 1, 34, 35, 36, 37, TORCH, HAMMER] {
            a.swing();
            a.tick(0.09, c);
            let mut m = Mesh::default();
            a.figure(&mut m, c, Some(id), false, false);
            verify(&m);
        }
        let mut m = Mesh::default();
        a.figure(&mut m, c, None, true, false);
        verify(&m);
        c.motion.foot = false;
        c.eye.y = -2.;
        for _ in 0..10 {
            a.tick(0.087, c)
        }
        assert!(a.swim > 0.98);
        let mut m = Mesh::default();
        a.figure(&mut m, c, None, false, false);
        verify(&m);
    }
}
