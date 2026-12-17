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
const ROLL_TIME: f32 = 0.60;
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
    last: Option<Vec3>,
    speed: f32,
    gait: f32,
    heading: Vec3,
    swing: f32,
    spin: f32,
    roll_heading: Vec3,
    swim: f32,
    hide: bool,
    targeted: bool,
    // Smooth recovery after a short boom. Shrinking is immediate on contact.
    boom: Cell<f32>,
}
impl Default for Actor {
    fn default() -> Self {
        Self {
            last: None,
            speed: 0.,
            gait: 0.,
            heading: Vec3::ZERO,
            swing: 0.,
            spin: 0.,
            roll_heading: -Z,
            swim: 0.,
            hide: false,
            targeted: false,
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
    pub fn swing(&mut self) {
        self.swing = 0.42;
    }
    pub fn roll(&mut self, dir: Vec3) {
        self.spin = ROLL_TIME;
        self.roll_heading = dir
            .with_y(0.)
            .try_normalize()
            .or_else(|| self.heading.try_normalize())
            .unwrap_or(-Z);
        self.swing = 0.;
    }
    pub fn tick(&mut self, dt: f32, c: Camera) {
        let dt = dt.clamp(0., 0.10);
        let swimming = if c.motion.foot { 0. } else { 1. };
        let prev = self.last.replace(c.eye);
        if prev.is_none_or(|v| v.distance_squared(c.eye) > 9.) {
            self.heading = heading(c);
            self.boom.set(REACH);
            self.speed = 0.;
            self.swim = swimming;
            self.spin = 0.;
            self.swing = 0.;
            return;
        }
        if dt < 0.00001 {
            return;
        }
        let delta = c.eye - prev.unwrap();
        let horizontal = delta.with_y(0.);
        let speed = (if c.motion.foot {
            horizontal.length()
        } else {
            delta.length()
        } / dt)
            .min(11.);
        self.speed += (speed - self.speed) * (1. - (-dt * 11.).exp());
        self.gait = (self.gait
            + dt * (if swimming > 0. {
                1.65 + self.speed * 0.72
            } else {
                self.speed * 3.62 / (1. + 0.1 * self.speed)
            }))
            % TAU;
        self.swim += (swimming - self.swim) * (1. - (-dt * 12.).exp());
        self.spin = (self.spin - dt).max(0.);
        self.swing = (self.swing - dt).max(0.);
        let face = if self.swing > 0.0 || swimming > 0.0 || self.targeted {
            Some(heading(c))
        } else if horizontal.length() > dt * 0.24 {
            horizontal.try_normalize()
        } else {
            None
        };
        if let Some(f) = face {
            let d = self.heading.cross(f).y.atan2(self.heading.dot(f));
            self.heading = Mat3::from_rotation_y(d * (1. - (-dt * 15.).exp())) * self.heading;
            self.heading = self.heading.try_normalize().unwrap_or(f);
        }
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
            return self.hands(m, seen, tool);
        }
        self.figure(m, c, tool, sitting, true)
    }
}

// Palette in linear light. Dark seams, bleached edges and grain on the
// actual mesh follow it through the rain, sun and local-light passes.
const SKIN: Vec3 = vec3(0.62, 0.278, 0.138);
const WRIST: Vec3 = vec3(0.49, 0.188, 0.083);
const SLEEVE: Vec3 = vec3(0.59, 0.485, 0.295);
const HEM: Vec3 = vec3(0.85, 0.746, 0.49);
const BLUE: Vec3 = vec3(0.043, 0.114, 0.144);
const DYE: Vec3 = vec3(0.104, 0.234, 0.266);
const SEAM: Vec3 = vec3(0.015, 0.027, 0.03);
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

impl Frame {
    // Occiput, jaw and face are one loft. The visual centre of the
    // eyes is 1.62 m from the ground in the upright pose.
    fn face(self, m: &mut Mesh, t: f32, run: f32) {
        let brow = self;
        brow.shape(
            m,
            &[
                (-0.146, 0.028, 0.044, -0.044),
                (-0.132, 0.056, 0.069, -0.036),
                (-0.106, 0.078, 0.092, -0.015),
                (-0.064, 0.089, 0.106, -0.004),
                (-0.028, 0.094, 0.11, 0.002),
                (0.005, 0.092, 0.103, 0.004),
                (0.05, 0.094, 0.111, 0.008),
                (0.093, 0.081, 0.091, 0.012),
                (0.119, 0.049, 0.056, 0.016),
                (0.125, 0.019, 0.032, 0.018),
            ],
            16,
            SKIN,
            COTTON,
        );
        let blink = if (t * 0.31).fract() < 0.032 {
            0.0018
        } else {
            0.0066
        };
        for f in [-1., 1.] {
            brow.oval(
                m,
                vec3(0.095 * f, -0.028, 0.006),
                vec3(0.017, 0.031, 0.018),
                SKIN,
                7,
            );
            brow.oval(
                m,
                vec3(0.106 * f, -0.027, 0.003),
                vec3(0.008, 0.019, 0.011),
                WRIST * 0.79,
                6,
            );
            if f < 0. {
                brow.gem(
                    m,
                    vec3(0.105 * f, -0.064, 0.006),
                    vec3(0.006, 0.014, 0.007),
                    GOLD,
                    7,
                    BRASS,
                );
            }
            let eye = brow.child(
                vec3(f * 0.04, 0.0, -0.091),
                Mat3::from_rotation_y(-f * 0.35),
            );
            eye.oval(
                m,
                Vec3::ZERO,
                vec3(0.024, blink + 0.004, 0.007),
                WRIST * 0.55,
                8,
            );
            if blink > 0.002 {
                eye.oval(
                    m,
                    -Z * 0.004,
                    vec3(0.0165, blink, 0.005),
                    vec3(0.62, 0.51, 0.34),
                    8,
                );
                eye.oval(
                    m,
                    -Z * 0.008 - X * f * 0.002,
                    vec3(0.0064, 0.0062, 0.003),
                    HAIR,
                    7,
                );
                eye.oval(
                    m,
                    -Z * 0.011 + Y * 0.002,
                    vec3(0.0018, 0.0018, 0.001),
                    HEM * 1.5,
                    5,
                );
            }
            eye.tube(
                m,
                vec3(-f * 0.018, 0.013, -0.005),
                vec3(f * 0.021, 0.018, -0.003),
                0.007,
                0.004,
                HAIR,
            );
            eye.tube(
                m,
                vec3(f * 0.021, 0.018, -0.003),
                vec3(f * 0.031, 0.011, 0.0),
                0.004,
                0.001,
                HAIR,
            );
            // Sideburn and whiskers meet the jaw without covering the ear.
            brow.tube(
                m,
                vec3(f * 0.085, 0.016, -0.025),
                vec3(f * 0.082, -0.066, -0.04),
                0.015,
                0.009,
                HAIR,
            );
            for j in 0..9 {
                let w = j as f32 / 8.;
                let theta = 0.315 + w * 0.877;
                let (s, c) = theta.sin_cos();
                let a = vec3(0.094 * f * c, -0.046 - 0.043 * w, -0.108 * s - 0.003);
                let end = a + vec3(
                    -0.017 * f,
                    -0.071 + 0.016 * (j as f32 * 4.).cos(),
                    0.009 - 0.017 * w,
                );
                let mid = a.lerp(end, 0.42) + vec3(f * 0.004, -0.002, -0.006);
                brow.tube(
                    m,
                    a,
                    mid,
                    0.007,
                    0.018,
                    HAIR * (1.29 + 0.28 * (j as f32).cos()),
                );
                brow.tube(
                    m,
                    mid,
                    end,
                    0.019,
                    0.002,
                    HAIR * (1.22 + 0.22 * (j as f32).cos()),
                );
            }
        }
        brow.shape(
            m,
            &[
                (-0.062, 0.008, 0.007, -0.101),
                (-0.052, 0.017, 0.02, -0.114),
                (-0.045, 0.016, 0.022, -0.115),
                (0.006, 0.011, 0.009, -0.098),
            ],
            10,
            SKIN * 1.05,
            COTTON,
        );
        brow.oval(
            m,
            vec3(0., -0.124, -0.051),
            vec3(0.066, 0.055, 0.068),
            HAIR * 1.18,
            12,
        );
        brow.oval(
            m,
            vec3(0., -0.095, -0.112),
            vec3(0.03, 0.006, 0.008),
            WRIST * 0.755,
            8,
        );
        brow.oval(
            m,
            vec3(0., -0.096, -0.118),
            vec3(0.022, 0.0013, 0.003),
            HAIR,
            8,
        );
        for j in 0..9 {
            let w = j as f32 / 8.;
            let a = vec3((w - 0.5) * 0.109, -0.108, -0.116 + 0.025 * (w - 0.5).abs());
            let b = vec3(
                a.x * 0.69,
                -0.176 + 0.022 * (w - 0.5).abs() + 0.005 * (12. * w).cos(),
                -0.074,
            );
            brow.tube(m, a, b, 0.011, 0.001, HAIR * (1. + 0.26 * (w * 16.).cos()));
        }
        for f in [-1., 1.] {
            brow.tube(
                m,
                vec3(0.006 * f, -0.074, -0.114),
                vec3(0.039 * f, -0.084, -0.103),
                0.012,
                0.013,
                HAIR,
            );
            brow.tube(
                m,
                vec3(0.039 * f, -0.084, -0.103),
                vec3(0.06 * f, -0.112, -0.092),
                0.013,
                0.002,
                HAIR,
            );
            brow.oval(
                m,
                vec3(0.014 * f, -0.054, -0.112),
                vec3(0.011, 0.009, 0.01),
                SKIN,
                7,
            );
            brow.oval(
                m,
                vec3(0.012 * f, -0.061, -0.118),
                vec3(0.005, 0.003, 0.003),
                WRIST * 0.45,
                6,
            );
            brow.tube(
                m,
                vec3(0.052 * f, -0.102, -0.09),
                vec3(0.03 * f, -0.175, -0.054),
                0.023,
                0.005,
                HAIR,
            );
        }
        brow.tube(
            m,
            vec3(0.064, -0.019, -0.077),
            vec3(0.078, -0.047, -0.055),
            0.0014,
            0.002,
            SKIN * 1.66,
        );
        // A breeze pulls the small tied ponytail above the neck scarf.
        brow.oval(
            m,
            vec3(0., 0.078, 0.013),
            vec3(0.106, 0.094, 0.126),
            HAIR,
            16,
        );
        // Swept, overlapping locks from the band to the topknot.
        for j in 0..16 {
            let a = (j as f32 + 0.41) * TAU / 16.;
            let (s, c) = a.sin_cos();
            let hue = HAIR * (1.22 + 0.58 * (a * 6.4).sin() + 0.22 * c);
            let p = vec3(0.092 * c, 0.072, 0.111 * s + 0.012);
            let q = vec3(
                0.088 * c,
                0.118 + 0.009 * (a * 4.1).sin(),
                0.093 * s + 0.036,
            );
            let r = vec3(0.056 * c - 0.008, 0.147 - 0.049 * s, 0.048 * s + 0.081);
            let end = vec3(c * 0.017 - 0.011, 0.109, 0.121);
            brow.tube(m, p, q, 0.013, 0.027, hue);
            brow.oval(m, q, Vec3::splat(0.027), hue, 7);
            brow.tube(m, q, r, 0.026, 0.021, hue);
            brow.oval(m, r, Vec3::splat(0.021), hue, 7);
            brow.tube(m, r, end, 0.022, 0.005, hue);
            if s < -0.45 {
                let k = q.lerp(r, 0.49) - Z * 0.021;
                brow.tube(
                    m,
                    k,
                    k + vec3(0.003, 0.031, 0.032),
                    0.008,
                    0.001,
                    hue * 1.28,
                )
            }
        }
        for j in 0..11 {
            let theta = j as f32 * 0.297;
            let (s, c) = theta.sin_cos();
            let root = vec3(
                0.084 * c,
                0.041 + 0.016 * (j as f32).cos(),
                0.094 * s + 0.013,
            );
            let tip = root + vec3(-0.02 * c, -0.125 - 0.027 * (j as f32 * 2.2).sin(), 0.017);
            brow.tube(
                m,
                root,
                tip,
                0.028,
                0.014,
                HAIR * (0.85 + 0.15 * (j as f32).cos()),
            );
            brow.tube(
                m,
                tip,
                tip + vec3(-0.007 * c, -0.048, -0.006),
                0.014,
                0.001,
                HAIR * 0.86,
            );
        }
        let loose = 0.012 * (t * 2.6).sin() + run * 0.021 * (t * 9.).cos();
        let tie = vec3(-0.011, 0.058, 0.14);
        brow.oval(m, tie, vec3(0.049, 0.05, 0.042), BRAID, 7);
        let bun = brow.child(tie, Mat3::from_rotation_x(-0.36 + loose * 3.));
        bun.oval(m, Z * 0.041, vec3(0.066, 0.06, 0.057), HAIR * 1.24, 11);
        for j in 0..6 {
            let (s, c) = (j as f32 * TAU / 6.).sin_cos();
            let p = vec3(c * 0.039, s * 0.041, 0.055);
            bun.oval(m, p, vec3(0.03, 0.025, 0.043), HAIR * (1.23 + 0.43 * c), 6)
        }
        // Sun-faded coral head cloth, seam, knot and tails.
        let scarf = brow.child(vec3(0., 0.039, -0.001), Mat3::from_rotation_z(-0.073));
        scarf.shape(
            m,
            &[
                (-0.018, 0.105, 0.124, 0.005),
                (-0.014, 0.113, 0.132, 0.006),
                (0.004, 0.113, 0.134, 0.009),
                (0.023, 0.118, 0.14, 0.011),
                (0.028, 0.113, 0.139, 0.01),
            ],
            17,
            RED,
            COTTON,
        );
        scarf.shape(
            m,
            &[(-0.014, 0.114, 0.134, 0.006), (-0.009, 0.115, 0.135, 0.006)],
            17,
            BRAID,
            COTTON,
        );
        for j in 0..12 {
            let (s, c) = (j as f32 * TAU / 12. + 0.19).sin_cos();
            let fold = scarf.child(
                vec3(c * 0.114, 0.007, s * 0.135 + 0.009),
                Mat3::from_rotation_y(-TAU * j as f32 / 12. - 0.19),
            );
            fold.oval(m, Vec3::ZERO, vec3(0.002, 0.004, 0.006), RED * 1.55, 5);
        }
        let knot = vec3(-0.094, -0.009, 0.096);
        scarf.oval(m, knot, vec3(0.025, 0.026, 0.025), OXIDE * 1.3, 7);
        for j in 0..2 {
            let rag = scarf.child(
                knot,
                Mat3::from_rotation_x(-0.64 + loose * 3. + j as f32 * 0.31)
                    * Mat3::from_rotation_z(-0.24 + 0.37 * j as f32),
            );
            let len = 0.181 - 0.047 * j as f32;
            rag.shape(
                m,
                &[
                    (-len, 0.014, 0.004, 0.006),
                    (-len * 0.75, 0.019, 0.004, 0.006),
                    (-len * 0.45, 0.015, 0.005, 0.012),
                    (-0.018, 0.011, 0.005, 0.01),
                    (0., 0.012, 0.007, 0.),
                ],
                7,
                RED * (1. - 0.25 * j as f32),
                COTTON,
            );
        }
    }
    fn shirt(self, m: &mut Mesh, hide: bool, t: f32, run: f32) {
        self.shape(
            m,
            &[
                (-0.015, 0.134, 0.092, 0.012),
                (0.101, 0.147, 0.109, 0.01),
                (0.137, 0.161, 0.114, 0.008),
                (0.18, 0.151, 0.109, 0.007),
                (0.237, 0.155, 0.105, 0.009),
                (0.298, 0.174, 0.123, 0.004),
                (0.37, 0.194, 0.127, -0.002),
                (0.436, 0.21, 0.132, -0.003),
                (0.496, 0.209, 0.112, 0.0),
                (0.523, 0.176, 0.093, 0.004),
                (0.547, 0.1, 0.077, 0.006),
            ],
            18,
            SLEEVE,
            COTTON,
        );
        for f in [-1., 1.] {
            let collar = self.child(
                vec3(0.075 * f, 0.49, -0.102),
                Mat3::from_rotation_z(-0.5 * f) * Mat3::from_rotation_x(0.38),
            );
            collar.slab(m, Vec3::ZERO, vec3(0.029, 0.074, 0.012), HEM);
            self.cord(
                m,
                vec3(0.127 * f, 0.276, -0.073),
                vec3(0.088 * f, 0.173, -0.086),
                0.0042,
                TAN,
            );
            self.cord(
                m,
                vec3(0.122 * f, 0.22, -0.06),
                vec3(0.122 * f, 0.188, -0.067),
                0.0045,
                HEM,
            );
            self.cord(
                m,
                vec3(0.119 * f, 0.277, 0.091),
                vec3(0.074 * f, 0.186, 0.109),
                0.004,
                HEM * 0.87,
            );
        }
        self.oval(
            m,
            vec3(0., 0.488, -0.091),
            vec3(0.052, 0.075, 0.046),
            SKIN,
            11,
        );
        self.tube(
            m,
            vec3(0., 0.42, -0.134),
            vec3(0., 0.224, -0.102),
            0.008,
            0.006,
            HEM,
        );
        for i in 0..4 {
            let p = i as f32 * 0.25;
            self.gem(
                m,
                vec3(0., 0.412 - 0.20 * p, -0.145 + 0.033 * p),
                vec3(0.007, 0.008, 0.005),
                BRAID,
                5,
                BRASS,
            )
        }
        let kerchief = self.child(vec3(0., 0.525, -0.001), Mat3::from_rotation_z(-0.108));
        kerchief.shape(
            m,
            &[
                (-0.029, 0.111, 0.13, 0.),
                (-0.014, 0.12, 0.122, 0.003),
                (0.003, 0.145, 0.117, 0.003),
                (0.028, 0.139, 0.098, 0.002),
                (0.042, 0.124, 0.09, 0.),
            ],
            16,
            DYE,
            COTTON,
        );
        kerchief.oval(
            m,
            vec3(0.036, -0.023, -0.133),
            vec3(0.03, 0.032, 0.022),
            BLUE,
            7,
        );
        for i in [0., 1.] {
            let a = vec3(0.031, -0.024, -0.136);
            kerchief.tube(
                m,
                a,
                a + vec3(0.009 - 0.05 * i, -0.089 + 0.027 * i, -0.016),
                0.022,
                0.009,
                DYE * (0.96 - i * 0.21),
            );
        }
        for side in [-1., 1.] {
            let cravat = self.child(
                vec3(side * 0.077, 0.505, -0.104),
                Mat3::from_rotation_z(-side * 0.28),
            );
            cravat.oval(m, Vec3::ZERO, vec3(0.056, 0.029, 0.022), DYE, 9);
        }
        // Plaited sash underneath the harness.
        let sash = self.child(Y * 0.138, Mat3::from_rotation_z(-0.072));
        sash.shape(
            m,
            &[
                (-0.052, 0.153, 0.116, 0.014),
                (-0.046, 0.172, 0.123, 0.006),
                (-0.017, 0.166, 0.121, 0.006),
                (0.007, 0.172, 0.119, 0.005),
                (0.037, 0.166, 0.116, 0.006),
                (0.053, 0.164, 0.114, 0.006),
            ],
            18,
            RED * 0.91,
            COTTON,
        );
        for j in [-0.034, 0.013, 0.038] {
            sash.shape(
                m,
                &[(j, 0.174, 0.125, 0.006), (j + 0.006, 0.173, 0.125, 0.006)],
                18,
                if j > 0.034 { BRAID } else { OXIDE },
                COTTON,
            )
        }
        let tail = sash.child(
            -X * 0.157 + Z * 0.031,
            Mat3::from_rotation_x(-0.22 - 0.2 * run + 0.133 * (t * 3.6).sin())
                * Mat3::from_rotation_z(-0.24),
        );
        tail.shape(
            m,
            &[
                (-0.188, 0.016, 0.044, 0.012),
                (-0.129, 0.009, 0.049, 0.019),
                (-0.066, 0.016, 0.032, -0.007),
                (0.0, 0.012, 0.036, 0.0),
            ],
            8,
            RED,
            COTTON,
        );
        if hide {
            // A separate mantle with a scalloped fur hem and contrasting tufts.
            self.shape(
                m,
                &[
                    (0.307, 0.176, 0.046, 0.115),
                    (0.365, 0.204, 0.068, 0.111),
                    (0.453, 0.26, 0.116, 0.08),
                    (0.519, 0.265, 0.145, 0.037),
                    (0.57, 0.16, 0.101, 0.031),
                ],
                19,
                TAN * 0.64,
                COTTON,
            );
            for i in 0..17 {
                let a = i as f32 * PI / 16.;
                let (s, c) = a.sin_cos();
                let p = vec3(0.244 * c, 0.418 + 0.073 * c.abs(), 0.134 * s + 0.053);
                let end = p + vec3(
                    0.024 * c,
                    -0.09 - 0.092 * s - 0.038 * (a * 13.).cos(),
                    0.024 * s,
                );
                self.tube(
                    m,
                    p,
                    end,
                    0.043,
                    0.002,
                    TAN * (1.14 + 0.48 * (i as f32 * 4.3).sin()),
                );
            }
        }
        for side in [-1., 1.] {
            // Salt-bleached wrinkles fan away from the belt.
            for j in 0..4 {
                let i = j as f32;
                let a = vec3(side * 0.149, 0.177 + 0.014 * i, -0.021);
                let b = vec3(
                    side * (0.071 + 0.013 * i),
                    0.197 + 0.025 * i,
                    -0.101 + 0.01 * i,
                );
                self.tube(
                    m,
                    a,
                    b,
                    0.01,
                    0.002,
                    if j % 2 == 0 {
                        SLEEVE * 0.79
                    } else {
                        HEM * 0.86
                    },
                );
            }
        }
        self.harness(m, hide);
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
                    vec3(0.135, 0.537, 0.042),
                ]
            } else {
                [
                    vec3(-0.149, 0.178, -0.076),
                    vec3(-0.084, 0.265, -0.105),
                    vec3(0.018, 0.388, -0.146),
                    vec3(0.108, 0.497, -0.127),
                    vec3(0.134, 0.537, 0.01),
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
            self.slab(m, vec3(0.115, 0.507, z), vec3(0.028, 0.018, 0.023), BROWN);
        }
        let clasp = self.child(vec3(0.074, 0.449, -0.149), Mat3::from_rotation_z(-0.67));
        clasp.slab(m, Vec3::ZERO, vec3(0.036, 0.029, 0.008), GOLD);
        clasp.slab(m, -Z * 0.01, vec3(0.024, 0.021, 0.006), BROWN);
        let bag = self.child(
            vec3(-0.052, 0.253, 0.164 + if hide { 0.044 } else { 0.0 }),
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
        let coil = self.child(vec3(0.157, 0.067, 0.107), Mat3::from_rotation_y(0.62));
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
    fn leg(self, m: &mut Mesh, hip: Vec3, knee: Vec3, ankle: Vec3, side: f32, toe: f32) {
        let thigh = self.child(hip, from_up(knee - hip));
        let h = hip.distance(knee);
        thigh.shape(
            m,
            &[
                (-0.029, 0.104, 0.098, 0.),
                (0.047, 0.111, 0.105, 0.),
                (0.116, 0.097, 0.096, 0.004),
                (h * 0.60, 0.080, 0.087, 0.0),
                (h * 0.79, 0.083, 0.078, 0.),
                (h * 0.88, 0.072, 0.071, 0.),
                (h + 0.017, 0.074, 0.071, 0.),
            ],
            12,
            BLUE,
            COTTON,
        );
        let seam = vec3(side * 0.093, 0., 0.);
        self.cord(m, hip + seam + Y * (-0.025), knee + seam * 0.72, 0.004, DYE);
        self.oval(m, knee, vec3(0.079, 0.084, 0.08), BLUE * 1.08, 10);
        if side < 0. {
            let patch = self.child(
                hip.lerp(knee, 0.62) + seam * 0.76,
                Mat3::from_rotation_x(0.17),
            );
            patch.oval(m, Vec3::ZERO, vec3(0.023, 0.076, 0.049), DYE * 0.7, 8);
            for i in 0..4 {
                let a = vec3(-0.012, -0.055 + i as f32 * 0.029, 0.026);
                patch.tube(m, a, a - Z * 0.012, 0.0022, 0.0022, HEM * 0.83)
            }
        }
        for j in 0..3 {
            let crease = thigh.child(
                Y * h * (0.77 + 0.091 * j as f32),
                Mat3::from_rotation_z(0.14 * (j as f32 - 1.)),
            );
            crease.shape(
                m,
                &[
                    (-0.009, 0.078, 0.078, 0.),
                    (0.0, 0.084, 0.083, 0.),
                    (0.014, 0.077, 0.08, 0.),
                ],
                11,
                BLUE * (0.93 + 0.18 * j as f32),
                COTTON,
            )
        }
        let calf = self.child(ankle, from_up(knee - ankle));
        let h = knee.distance(ankle);
        calf.shape(
            m,
            &[
                (-0.016, 0.034, 0.033, 0.005),
                (0.069, 0.037, 0.04, 0.004),
                (h * 0.52, 0.061, 0.065, 0.002),
                (h * 0.74, 0.064, 0.069, 0.004),
                (h * 0.91, 0.056, 0.055, 0.),
                (h, 0.056, 0.059, 0.),
            ],
            11,
            SKIN * 0.93,
            COTTON,
        );
        calf.shape(
            m,
            &[
                (h * 0.46, 0.069, 0.071, 0.),
                (h * 0.55, 0.076, 0.075, 0.),
                (h * 0.62, 0.072, 0.079, 0.0),
                (h * 0.68, 0.081, 0.082, 0.0),
                (h * 0.76, 0.07, 0.081, 0.0),
                (h + 0.01, 0.075, 0.074, 0.),
            ],
            11,
            BLUE * 1.32,
            COTTON,
        );
        calf.shape(
            m,
            &[
                (h * 0.46, 0.074, 0.079, 0.),
                (h * 0.48, 0.081, 0.081, 0.0),
                (h * 0.56, 0.081, 0.085, 0.0),
                (h * 0.58, 0.075, 0.079, 0.0),
            ],
            11,
            DYE,
            COTTON,
        );
        for i in 0..3 {
            let a = 0.023 + 0.025 * i as f32;
            let wrap = calf.child(Y * a, Mat3::from_rotation_z(-0.08 + 0.11 * (i % 2) as f32));
            wrap.shape(
                m,
                &[(-0.015, 0.042, 0.046, 0.005), (0.016, 0.044, 0.047, 0.005)],
                9,
                if i == 1 { TAN } else { BROWN },
                COTTON,
            )
        }
        let foot = self.child(
            ankle,
            Mat3::from_rotation_y(-side * 0.085) * Mat3::from_rotation_x(toe),
        );
        foot.shape(
            m,
            &[
                (-0.069, 0.056, 0.124, -0.052),
                (-0.048, 0.055, 0.125, -0.052),
                (-0.025, 0.051, 0.119, -0.045),
                (-0.008, 0.043, 0.087, -0.018),
                (0.012, 0.04, 0.051, 0.004),
            ],
            12,
            SKIN * 0.86,
            COTTON,
        );
        foot.shape(
            m,
            &[
                (-0.085, 0.059, 0.132, -0.056),
                (-0.074, 0.062, 0.135, -0.056),
                (-0.065, 0.059, 0.131, -0.055),
            ],
            12,
            BROWN * 0.61,
            COTTON,
        );
        foot.cord(
            m,
            vec3(side * 0.041, -0.053, -0.117),
            vec3(-side * 0.045, -0.015, -0.083),
            0.015,
            BROWN,
        );
        foot.cord(
            m,
            vec3(-side * 0.039, -0.053, -0.074),
            vec3(side * 0.04, 0.004, -0.011),
            0.011,
            TAN,
        );
        for i in 0..4 {
            foot.oval(
                m,
                vec3(
                    side * (-0.032 + 0.021 * i as f32),
                    -0.047,
                    -0.162 + 0.004 * i as f32,
                ),
                vec3(0.011, 0.014, 0.021),
                SKIN,
                5,
            )
        }
    }
    fn forearm(self, m: &mut Mesh, elbow: Vec3, wrist: Vec3, side: f32) {
        let f = self.child(wrist, from_up(elbow - wrist));
        let h = wrist.distance(elbow);
        f.shape(
            m,
            &[
                (-0.026, 0.029, 0.032, 0.0),
                (h * 0.11, 0.032, 0.032, 0.0),
                (h * 0.34, 0.038, 0.043, 0.0),
                (h * 0.63, 0.051, 0.049, 0.0),
                (h * 0.81, 0.049, 0.05, 0.003),
                (h, 0.04, 0.042, 0.0),
            ],
            11,
            SKIN,
            COTTON,
        );
        self.oval(m, elbow, vec3(0.048, 0.046, 0.05), WRIST * 1.1, 9);
        if side < 0. {
            // Sailcloth hand wraps.
            for j in 0..4 {
                let y = 0.022 + j as f32 * 0.020;
                let wrap = f.child(Y * y, Mat3::from_rotation_x(j as f32 * 0.12 - 0.21));
                wrap.shape(
                    m,
                    &[
                        (-0.012, 0.038 + 0.001 * j as f32, 0.041, 0.0),
                        (0.012, 0.041 + 0.001 * j as f32, 0.043, 0.0),
                    ],
                    10,
                    if j == 3 {
                        RED
                    } else {
                        HEM * (0.97 - 0.056 * j as f32)
                    },
                    COTTON,
                )
            }
        } else {
            // Leather wrist bracer with fasteners.
            f.shape(
                m,
                &[
                    (0.016, 0.037, 0.04, 0.),
                    (0.055, 0.042, 0.043, 0.),
                    (0.115, 0.046, 0.048, 0.),
                ],
                12,
                BROWN,
                COTTON,
            );
            for j in [0., 1.] {
                let rad = 0.043 + j * 0.007;
                let y = 0.026 + j * 0.077;
                f.shape(
                    m,
                    &[(y - 0.006, rad, rad, 0.0), (y + 0.006, rad, rad, 0.)],
                    12,
                    TAN,
                    COTTON,
                );
                for dx in [X, -X] {
                    f.gem(m, Y * y + dx * rad, Vec3::splat(0.006), GOLD, 6, BRASS)
                }
            }
        }
    }
    fn arm(self, m: &mut Mesh, shoulder: Vec3, elbow: Vec3, wrist: Vec3, side: f32) {
        let h = elbow.distance(shoulder);
        let sleeve = self.child(shoulder, from_up(elbow - shoulder));
        self.oval(m, shoulder, vec3(0.081, 0.079, 0.081), SLEEVE, 10);
        sleeve.shape(
            m,
            &[
                (0.0, 0.08, 0.08, 0.0),
                (0.034, 0.087, 0.085, 0.0),
                (h * 0.32, 0.078, 0.077, 0.0),
                (h * 0.53, 0.074, 0.074, 0.0),
                (h * 0.61, 0.077, 0.077, 0.0),
                (h * 0.69, 0.07, 0.072, 0.0),
            ],
            11,
            SLEEVE,
            COTTON,
        );
        sleeve.shape(
            m,
            &[
                (h * 0.57, 0.079, 0.079, 0.0),
                (h * 0.60, 0.082, 0.081, 0.0),
                (h * 0.68, 0.081, 0.08, 0.0),
                (h * 0.71, 0.077, 0.078, 0.),
            ],
            12,
            HEM,
            COTTON,
        );
        sleeve.shape(
            m,
            &[
                (h * 0.59, 0.061, 0.058, 0.0),
                (h * 0.75, 0.056, 0.059, 0.0),
                (h, 0.043, 0.044, 0.0),
            ],
            10,
            SKIN,
            COTTON,
        );
        if side > 0. {
            sleeve.shape(
                m,
                &[(h * 0.39, 0.084, 0.085, 0.0), (h * 0.49, 0.083, 0.084, 0.0)],
                12,
                RED * 0.89,
                COTTON,
            )
        }
        self.forearm(m, elbow, wrist, side)
    }
    // Palm origin is the centre of the grip. Up is along the tool shaft.
    fn hand(self, m: &mut Mesh, side: f32, holding: bool) {
        self.oval(
            m,
            X * (0.018 * side) + Z * 0.01,
            vec3(0.029, 0.056, 0.04),
            SKIN,
            10,
        );
        for j in 0..4 {
            let p = vec3(side * 0.017, 0.03 - 0.019 * j as f32, -0.02);
            let knuckle = p + vec3(side * (-0.033), -0.006, -0.008);
            self.tube(m, p, knuckle, 0.013, 0.011, SKIN);
            let end = if holding {
                Z * 0.031
            } else {
                -Y * 0.029 - X * side * 0.01
            };
            self.tube(m, knuckle, knuckle + end, 0.011, 0.009, SKIN * 0.91);
            self.oval(m, knuckle, Vec3::splat(0.0113), SKIN, 6)
        }
        let thumb = vec3(-0.027 * side, 0.013, -0.005);
        self.tube(m, Z * 0.018 + Y * 0.033, thumb, 0.017, 0.013, SKIN);
        self.oval(m, thumb, Vec3::splat(0.013), SKIN, 6);
    }
    fn tool(self, m: &mut Mesh, k: usize, t: f32) -> Option<Vec3> {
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
            36 => {
                tip.slab(m, Vec3::ZERO, vec3(0.019, 0.009, 0.054), GOLD);
                tip.shape(
                    m,
                    &[
                        (0.003, 0.008, 0.028, 0.001),
                        (0.231, 0.007, 0.034, -0.006),
                        (0.335, 0.006, 0.032, -0.028),
                        (0.384, 0.003, 0.004, -0.053),
                    ],
                    9,
                    STEEL * 1.34,
                    BRASS,
                )
            }
            _ => {}
        }
        None
    }
}

fn equipped(t: Option<usize>) -> Option<usize> {
    t.filter(|k| matches!(*k,0..=3|34..=38|TORCH))
}
impl Actor {
    fn action(&self) -> (f32, f32) {
        let t = 1. - self.swing / 0.42;
        // Lift, contact, follow through and release use separate durations.
        let wind = ease(t / 0.34) * (1. - ease((t - 0.34) / 0.31));
        let cut = ease((t - 0.28) / 0.39) * (1. - ease((t - 0.69) / 0.31));
        (wind, cut)
    }
    fn hands(&self, m: &mut Mesh, c: Camera, tool: Option<usize>) -> Option<Vec3> {
        let k = equipped(tool)?;
        if self.spin > 0.04 || !c.motion.foot && k != TORCH {
            return None;
        }
        let (wind, cut) = self.action();
        let ratio = unit(self.speed * 0.23);
        let sway = ratio * self.gait.sin();
        let pulse = 0.009 * (c.t * 2.68).sin() + 0.013 * ratio * (2. * self.gait).cos();
        let f = Frame {
            center: c.eye,
            axes: look(c.dir()),
        };
        let reach = if k == TORCH { 0.56 } else { 0.49 };
        let offset = vec3(
            0.246 + 0.019 * sway - 0.167 * cut,
            -0.201 + pulse + 0.19 * wind - 0.08 * cut,
            -reach + 0.162 * wind - 0.141 * cut,
        );
        let angle = if k == TORCH { -0.32 } else { -0.686 } + 0.93 * wind - 0.97 * cut;
        let hand = f.child(
            offset,
            Mat3::from_rotation_x(angle) * Mat3::from_rotation_z(-0.096 + 0.24 * cut),
        );
        f.forearm(m, vec3(0.269, -0.37, -0.11), offset + Z * 0.029, 1.);
        hand.hand(m, 1., true);
        hand.tool(m, k, c.t)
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
        let roll = if active {
            1. - self.spin / ROLL_TIME
        } else {
            0.
        };
        let tuck = ease(roll / 0.27) * (1. - ease((roll - 0.73) / 0.27));
        let wade = if sitting || active {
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
        let face = if active {
            self.roll_heading
        } else if sitting || self.targeted {
            heading(c)
        } else {
            self.heading.try_normalize().unwrap_or(heading(c))
        };
        let stagger = if c.motion.fall.abs() > 0.02 && c.motion.foot && !sitting {
            unit(c.motion.fall.abs() * 0.54)
        } else {
            0.
        };
        let gait = self.gait;
        let run = if active || sitting {
            0.
        } else {
            ease(self.speed * 0.48) * (1. - stagger)
        };
        let sprint = ease((self.speed - 3.) * 0.18) * run;
        let breath = (c.t * 2.41).sin();
        let bob = run * (0.023 + 0.014 * sprint) * (2. * gait).cos() + breath * 0.003;
        let (wind, cut) = if active || sitting || wade > 0.15 {
            (0., 0.)
        } else {
            self.action()
        };
        let swimming = if c.float {
            0.47 + 0.36 * run
        } else {
            1.25 + c.pitch * 0.64
        };
        let align = Mat3::from_rotation_x(-wade * swimming);
        let body = look(face) * align * Mat3::from_rotation_x(-TAU * ease(roll));
        let anchor = if sitting { 0.775 } else { 0. };
        let hip =
            c.eye - Y * (anchor + 0.345 * tuck - bob * (1. - wade)) - look(face) * align * Y * 0.71;
        let f = Frame {
            center: hip,
            axes: body,
        };
        let lean = -0.032 - 0.095 * run - 0.108 * sprint - 0.46 * cut + 0.14 * wind - 1.04 * tuck;
        let swivel = gait.sin() * 0.145 * run * (1. - wade) - 0.34 * wind + 0.32 * cut;
        let chest = f.child(
            Y * (breath * 0.004),
            Mat3::from_rotation_y(swivel) * Mat3::from_rotation_x(lean),
        );
        chest.shirt(m, self.hide, c.t, run);
        let pelvis = f.child(-Y * 0.01, Mat3::from_rotation_y(-swivel * 0.47));
        pelvis.shape(
            m,
            &[
                (-0.113, 0.129, 0.087, 0.003),
                (-0.067, 0.174, 0.119, 0.007),
                (0.021, 0.168, 0.115, 0.009),
                (0.094, 0.143, 0.106, 0.007),
            ],
            14,
            BLUE,
            COTTON,
        );
        pelvis.shape(
            m,
            &[(0.034, 0.166, 0.123, 0.007), (0.079, 0.164, 0.121, 0.007)],
            15,
            BROWN,
            COTTON,
        );
        pelvis.gem(
            m,
            vec3(0., 0.054, -0.118),
            vec3(0.035, 0.027, 0.01),
            GOLD,
            8,
            BRASS,
        );
        chest.tube(
            m,
            vec3(0., 0.491, 0.003),
            vec3(0., 0.635, -0.019),
            0.073,
            0.058,
            WRIST,
        );
        let head = chest.child(
            vec3(0., 0.702, -0.034),
            Mat3::from_rotation_y(-swivel * 0.61 + 0.065 * (c.t * 0.91).sin())
                * Mat3::from_rotation_x(0.064 + 0.31 * c.pitch - 0.76 * tuck + 0.56 * wade),
        );
        head.face(m, c.t, run);

        let item = if active || sitting {
            None
        } else {
            equipped(tool)
        };
        let mut light = None;
        for side in [-1., 1.] {
            let phase = gait + if side < 0. { PI } else { 0. };
            let stride = phase.sin() * run;
            let lifting = phase.cos().max(0.) * run;
            let seat = if sitting { 1. } else { 0. };
            let mut ankle = vec3(
                side * (0.103 + 0.013 * stride + 0.089 * seat),
                -0.823 - bob + lifting * (0.168 + 0.062 * sprint) + 0.15 * stagger,
                -stride * (0.316 + 0.133 * sprint) - stagger * (0.21 * side - 0.076),
            );
            if sitting {
                ankle = vec3(side * 0.153, -0.05, -0.515 - side * 0.092)
            }
            if terrain_feet && c.motion.foot && !active && c.motion.fall.abs() < 0.03 && wade < 0.05
            {
                let pos = f.pt(ankle);
                let surface =
                    construction::support(pos + Y * 1.51, terrain::walking_height(pos + Y * 1.51));
                let d = surface - c.eye.y + walking::EYE;
                ankle.y += d.clamp(-0.078, 0.216);
            }
            let swimming_toe = vec3(
                side * (0.13 + 0.038 * phase.cos()),
                -0.824 + 0.12 * phase.cos(),
                -0.273 * phase.sin(),
            );
            ankle = ankle.lerp(swimming_toe, wade);
            ankle = ankle.lerp(vec3(side * 0.141, -0.353, -0.106), tuck);
            let leg = pelvis.pt(X * (0.079 * side)) - hip;
            let leg = body.transpose() * leg;
            let knee = joint(
                leg,
                ankle,
                vec3(0.126 * side + 0.42 * side * seat, 0.1, -1.),
                0.423,
                0.427,
            );
            let flex = -0.46 * lifting + 0.21 * stride + 0.36 * seat - 0.94 * wade - 0.5 * tuck;
            f.leg(m, leg, knee, ankle, side, flex);
            let holding = side > 0. && item.is_some();
            let is_light = holding && item == Some(TORCH);
            let shoulder = vec3(side * 0.195, 0.467, 0.012);
            let mut palm = vec3(
                side * (0.267 + 0.017 * stride),
                -0.119 + 0.071 * stride.abs(),
                -0.104 + stride * (0.29 + 0.106 * sprint),
            );
            if holding {
                palm = if is_light {
                    vec3(0.32, 0.163 + 0.034 * stride, -0.421)
                } else {
                    vec3(
                        0.294,
                        0.095 + 0.109 * wind + 0.076 * stride,
                        -0.319 + 0.096 * stride,
                    )
                };
                palm = palm.lerp(vec3(0.361, 0.663, -0.24), wind);
                palm = palm.lerp(vec3(0.121, 0.186, -0.464), cut);
            } else if sitting {
                palm = vec3(0.247 * side, 0.228, -0.319)
            } else {
                palm = palm.lerp(vec3(side * 0.257, 0.361, -0.336), stagger);
                palm = palm.lerp(vec3(side * 0.195, 0.49, -0.207), tuck);
            }
            if !is_light {
                let pull = if c.float {
                    vec3(
                        side * (0.45 + 0.11 * phase.cos()),
                        0.198 + 0.14 * phase.sin(),
                        -0.263 + 0.167 * phase.cos(),
                    )
                } else {
                    vec3(
                        side * (0.304 + 0.131 * phase.sin()),
                        0.471 + 0.56 * phase.cos(),
                        -0.423 * phase.sin(),
                    )
                };
                palm = palm.lerp(pull, wade);
            }
            let elbow = joint(
                shoulder,
                palm,
                vec3(side * (0.36 + 0.37 * wade), -0.63, 1.),
                0.315,
                0.331,
            );
            chest.arm(m, shoulder, elbow, palm, side);
            let angle = if is_light {
                -0.23 + swimming * wade
            } else if holding {
                -0.61 + wind * 1.65 - 1.24 * cut
            } else {
                -1.34
            };
            let grip = chest.child(
                palm,
                Mat3::from_rotation_x(angle) * Mat3::from_rotation_z(-0.14 * side),
            );
            grip.hand(m, side, holding);
            if let Some(id) = item.filter(|_| holding) {
                light = grip.tool(m, id, c.t)
            }
        }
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
        for id in [0, 1, 34, 35, 36, 37, TORCH] {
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
