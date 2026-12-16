//! Articulated shoreline residents. Vertex channels encode limb, side,
// phase and weight along the joint. The route is sampled on the finished floor.
use super::{
    landmarks::{origin, Model},
    *,
};
use crate::scene::Reef;
use glam::vec3 as v;
pub const NAMES: [(&str, &str); 7] = [
    ("Poppy", "Spotted swimming crab"),
    ("Clinker", "Volcanic rock crab"),
    ("Lyra", "Lavender squat lobster"),
    ("Tuft", "Yeti crab"),
    ("Skipper", "Spiny lobster"),
    ("Moss", "Decorator crab"),
    ("Regent", "Blue clawed lobster"),
];

pub(super) mod contact;
pub use contact::Trail;
pub(super) fn in_lane(x: f32, z: f32, r: f32) -> bool {
    x > -2.52 - r && x < 4.79 + r && z > -0.97 - r && z < 3.02 + r
}
pub fn obstacle(r: Reef) -> Obstacle {
    let (x, z, _, radius) = origin(r);
    Obstacle {
        pos: v(x, floor_height(x, z) + 0.88, z),
        r: radius,
        coral: false,
    }
}
fn tag(m: &mut Model, start: usize, j: f32, side: f32, phase: f32, weight: impl Fn(Vec3) -> f32) {
    for a in &mut m.mb.verts[start..] {
        let p = Vec3::from(a.pos);
        a.sway = [j, side, phase, weight(p).clamp(0., 1.)]
    }
}
pub(super) fn build(mb: &mut Mb, r: Reef) {
    use Reef::*;
    let mut m = Model { mb, mat: 30. };
    let (base, mark, belly) = [
        (0xe63327, 0xffecd5, 0xffa05a),
        (0x473235, 0xff8434, 0xbb4625),
        (0xba80e9, 0xa6faff, 0x7557cf),
        (0xe7e0c2, 0xfff9db, 0xf0b78a),
        (0xe76521, 0xffdf85, 0x139cae),
        (0x8a8232, 0xe69a45, 0x617131),
        (0x2557a5, 0xffbd56, 0x3b8d99),
    ][r as usize];
    let lobster = matches!(r, Moonveil | Pacific | Ruins);
    let w = if lobster {
        0.274
    } else if r == Kelp {
        0.34
    } else {
        0.431
    };
    let h = if r == Kelp { 0.409 } else { 0.298 };
    let length = if lobster { 0.43 } else { 0.295 };
    let mut rng = Rng::new(9087 + r as u64);
    let c = v(0., h, 0.);
    // Map each direction to a sculpted dorsal shell. A narrow groove
    // separates the gastric shield from the paired branchial chambers.
    let sculpt = |d: Vec3| {
        let x = d.x.abs();
        let z = d.z;
        let lobes = (x - 0.31 - 0.15 * (z * 4.7).cos()).abs();
        let cleft =
            (-530. * lobes * lobes).exp() + 0.72 * (-400. * (z + 0.43 - x * x * 0.5).powi(2)).exp();
        let keels = if lobster {
            0.018 * (-90. * d.x * d.x).exp() + 0.008 * (32. * x).cos()
        } else {
            0.
        };
        let shield = if lobster {
            1. - 0.17 * z
        } else {
            1. + 0.12 * z - 0.09 * z * z
        };
        let flare = if lobster { 0.026 } else { 0.125 };
        let scale = 1. + flare * (-31. * (d.y - 0.08).powi(2)).exp();
        let y =
            0.193 * d.y + d.y.max(0.) * (keels - 0.026 * cleft + 0.015 * (z * 7. + x * 3.).cos());
        c + v(w * d.x * scale * shield, y, length * z * scale)
    };
    let (dirs, faces) = icosphere(5);
    let start = m.mb.verts.len() as u32;
    for d in dirs {
        let p = sculpt(d);
        let tangent = d.any_orthonormal_vector() * 0.004;
        let up = d.cross(tangent);
        let deriv = |a: Vec3| sculpt((d + a).normalize()) - sculpt((d - a).normalize());
        let n = deriv(tangent).cross(deriv(up)).normalize_or_zero();
        let patina = fbm3(p * 18., 4, 307 + r as u32);
        let specks = fbm3(p * 46., 3, 172);
        let mottled = smoothstep(0.51, 0.72, patina * 0.68 + specks * 0.32);
        let coat = Vec3::from(hex(base)).lerp(Vec3::from(hex(mark)), mottled * 0.41);
        let col = coat * (0.52 + 0.35 * d.y + 0.31 * specks + 0.14 * n.y);
        m.mb.v(p, n, col.to_array(), m.mat, [0.; 4]);
    }
    for [a, b, e] in faces {
        m.mb.tri(start + a, start + b, start + e);
    }
    for s in [-1., 1.] {
        for j in 0..8 {
            let a = (j as f32 - 3.5) * 0.251;
            let p = sculpt(v(s * a.cos(), 0.065, a.sin()).normalize());
            let size = if r == Pacific || r == Ember {
                1.2
            } else if lobster {
                0.53
            } else {
                0.92
            };
            let q = p + v(s * 0.061, 0.025, -0.055) * size;
            m.line(
                &[p - v(0.033 * s, 0., 0.), p, p.lerp(q, 0.59), q],
                &[0.021, 0.027, 0.013, 0.001],
                base,
                9,
            );
            m.line(&[p.lerp(q, 0.69), q], &[0.011, 0.001], belly, 8);
        }
        let edge = |t: f32| {
            sculpt(v(s * (t * 2.46 - 1.23).cos(), -0.076, (t * 2.46 - 1.23).sin()).normalize())
        };
        m.curve(48, edge, 0.009, belly);
    }
    m.ball(
        c - v(0., 0.085, 0.),
        v(w * 0.94, 0.132, length * 0.92),
        belly,
    );
    m.mat = if r == Moonveil { 33. } else { 30. };
    for i in 0..71 {
        let a = rng.range(0., TAU);
        let f = rng.range(0.16, 0.93);
        let dir = v(f * a.cos(), (1. - f * f).sqrt(), f * a.sin());
        let at = sculpt(dir);
        let size = rng.range(0.004, if r == Lagoon { 0.024 } else { 0.015 });
        let q = Quat::from_rotation_arc(Vec3::Y, dir);
        if i % 4 == 0 {
            m.oval(at, v(size * 1.57, 0.005, size * 1.48), q, 0x382323, 2);
        }
        m.oval(at + dir * 0.003, v(size, 0.006, size * 1.21), q, mark, 2);
    }
    m.mat = 30.;
    if lobster {
        let b = m.mb.verts.len();
        for k in 0..7 {
            let f = k as f32 / 7.;
            let p = c + v(0., -0.126 * f, -0.29 - 0.68 * f);
            m.ball(
                p,
                v(0.229 - 0.075 * f, 0.166 - 0.06 * f, 0.112),
                if k % 2 == 0 { base } else { belly },
            );
            m.ball(
                p - v(0., 0.0, 0.032),
                v(0.23 - 0.075 * f, 0.169 - 0.06 * f, 0.024),
                mark,
            );
        }
        for j in -2..=2 {
            let a = j as f32 * 0.34;
            m.oval(
                v(-a * 0.28, 0.135, -1.),
                v(0.098, 0.039, 0.23),
                Quat::from_rotation_y(a),
                base,
                2,
            );
        }
        tag(&mut m, b, 5., 0., 0., |p| (-p.z - 0.26) * 1.23);
    }
    for s in [-1., 1.] {
        let a = m.mb.verts.len();
        let root = c + v(s * 0.13, 0.06, length * 0.78);
        let eye = root + v(s * 0.057, 0.117, 0.086);
        m.line(
            &[root, root.lerp(eye, 0.4), root.lerp(eye, 0.76), eye],
            &[0.049, 0.038, 0.031, 0.044],
            base,
            14,
        );
        m.oval(
            root.lerp(eye, 0.78),
            v(0.049, 0.039, 0.041),
            Quat::IDENTITY,
            belly,
            3,
        );
        m.mat = 31.;
        m.oval(eye, v(0.049, 0.045, 0.055), Quat::IDENTITY, 0x080b12, 3);
        m.mat = 32.;
        m.ball(eye + v(0.014, 0.022, 0.044), Vec3::splat(0.006), 0xfffbde);
        tag(&mut m, a, 3., s, 0., |p| (p.y - root.y) * 6.);
        m.mat = 30.;
        for k in 0..4 {
            let f = k as f32 / 3.;
            let spread = if r == Kelp { 1.22 } else { 1. };
            let hip = v(s * w * 0.72, h - 0.067, length * (0.53 - 1.33 * f));
            let knee = v(
                s * (w + 0.194) * spread,
                h + 0.017 + 0.08 * (PI * f).sin(),
                0.32 - 0.7 * f,
            );
            let ankle = v(s * (w + 0.335) * spread, 0.123, 0.43 - 0.93 * f);
            let foot = v(s * (w + 0.397) * spread, -0.012, 0.52 - 1.09 * f);
            let b = m.mb.verts.len();
            let shin = knee.lerp(ankle, 0.48);
            m.line(
                &[
                    hip,
                    hip.lerp(knee, 0.6),
                    knee,
                    shin,
                    ankle,
                    ankle.lerp(foot, 0.65),
                    foot,
                ],
                &[0.039, 0.05, 0.037, 0.032, 0.022, 0.02, 0.006],
                base,
                11,
            );
            m.line(
                &[ankle, ankle.lerp(foot, 0.41), foot],
                &[0.026, 0.021, 0.006],
                0x8b4727,
                8,
            );
            for (joint, a, d, rad) in [(knee, hip, ankle, 0.042), (ankle, knee, foot, 0.026)] {
                m.oval(joint, Vec3::splat(rad), Quat::IDENTITY, 0x472632, 3);
                m.line(
                    &[joint.lerp(a, 0.24), joint.lerp(a, 0.09), joint],
                    &[rad * 1.06, rad * 1.24, rad * 0.76],
                    base,
                    12,
                );
                m.line(
                    &[joint, joint.lerp(d, 0.11), joint.lerp(d, 0.22)],
                    &[rad * 0.8, rad * 1.09, rad * 0.91],
                    belly,
                    12,
                );
            }
            for t in [0.24, 0.6] {
                m.rod(
                    knee.lerp(ankle, t),
                    knee.lerp(ankle, t + 0.072),
                    0.036,
                    if r == Pacific { belly } else { mark },
                );
            }
            if r == Lagoon && k == 3 {
                m.ball(ankle, v(0.082, 0.037, 0.165), base);
            }
            tag(&mut m, b, 1., s, k as f32 * 2.4, |p| {
                (p.x.abs() - hip.x.abs()) / (ankle.x.abs() - hip.x.abs())
            });
        }
        let b = m.mb.verts.len();
        let root = v(s * w * 0.67, h, 0.16);
        let arm = if r == Moonveil { 1.33 } else { 1. };
        let wrist = v(s * (w + 0.177), 0.245, 0.566 * arm);
        let elbow = v(s * (w + 0.23), 0.313, 0.26);
        let middle = elbow.lerp(wrist, 0.51);
        m.line(
            &[root, elbow, middle, wrist],
            &[0.044, 0.064, 0.062, 0.037],
            base,
            12,
        );
        m.ball(elbow, Vec3::splat(0.067), belly);
        m.ball(middle, Vec3::splat(0.063), mark);
        if r == Pacific {
            m.line(
                &[
                    wrist,
                    wrist + v(-s * 0.06, -0.065, 0.09),
                    wrist + v(-s * 0.11, -0.176, 0.2),
                ],
                &[0.037, 0.022, 0.005],
                belly,
                9,
            );
        }
        if r != Pacific {
            let size = match r {
                Ruins if s < 0. => 1.58,
                Ember => 1.29,
                Moonveil => 0.59,
                Kelp => 0.69,
                _ => 1.,
            };
            let claw = wrist + v(-s * 0.063, 0.076, 0.095);
            m.ball(wrist, Vec3::splat(0.072), base);
            m.oval(
                claw,
                v(0.127, 0.104, 0.169) * size,
                Quat::from_rotation_y(-s * 0.45),
                base,
                3,
            );
            for j in 0..11 {
                let u = j as f32 / 10.;
                let a = claw
                    + v(
                        s * 0.084 * (u * PI).sin(),
                        0.073 + 0.018 * (u * PI).sin(),
                        (u - 0.5) * 0.26,
                    ) * size;
                m.oval(a, v(0.012, 0.010, 0.021) * size, Quat::IDENTITY, belly, 2);
            }
            for k in [-1., 1.] {
                let start = m.mb.verts.len();
                let tip = if r == Moonveil { 0.426 } else { 0.279 * size };
                let finger = |u: f32| {
                    claw + v(
                        -s * (0.042 + 0.126 * u + 0.069 * u * u) * size,
                        k * (0.03 + 0.080 * (u * PI).sin() + 0.012 * u) * size,
                        0.071 * size + tip * u,
                    )
                };
                let points: Vec<_> = (0..=10).map(|i| finger(i as f32 * 0.1)).collect();
                let width: Vec<_> = (0..=10)
                    .map(|i| size * (0.062 - 0.0056 * i as f32))
                    .collect();
                m.line(&points, &width, if k > 0. { base } else { mark }, 10);
                for j in 4..9 {
                    let p = finger(j as f32 * 0.1);
                    m.oval(
                        p - v(0., k * 0.026, 0.) * size,
                        Vec3::splat(0.014 * size),
                        Quat::IDENTITY,
                        0xffe6bc,
                        1,
                    );
                }
                tag(&mut m, start, 2., s, k, |p| {
                    (p.z - claw.z - 0.071 * size) / tip
                });
            }
            if r == Abyss {
                for _ in 0..94 {
                    let p = wrist.lerp(claw, rng.f32())
                        + v(rng.sym() * 0.115, rng.sym() * 0.06, rng.sym() * 0.139);
                    m.line(
                        &[
                            p,
                            p + v(0.029 * s, 0.095, 0.),
                            p + v(0.043 * s, rng.range(0.113, 0.211), 0.043),
                        ],
                        &[0.008, 0.006, 0.001],
                        mark,
                        5,
                    );
                }
            }
        }
        // A fragment at the pincer center travels through exactly the
        // same wrist transform until it is handed to the mouthparts.
        if s > 0. {
            let at = if r == Pacific {
                wrist + v(-0.11, -0.176, 0.2)
            } else {
                let size = match r {
                    Ember => 1.29,
                    Moonveil => 0.59,
                    Kelp => 0.69,
                    _ => 1.,
                };
                let t = if r == Moonveil { 0.426 } else { 0.279 * size };
                wrist + v(-0.063 - 0.237 * size, 0.076, 0.095 + 0.071 * size + t)
            };
            let first = m.mb.verts.len();
            m.oval(at, v(0.032, 0.026, 0.038), Quat::IDENTITY, 0xc78743, 2);
            for vert in &mut m.mb.verts[first..] {
                vert.sway = [9., at.x, at.y, at.z];
            }
        }
        for a in &mut m.mb.verts[b..] {
            if a.sway[0] == 0. {
                a.sway = [2., s, 0., ((a.pos[2] - 0.16) / 0.39).clamp(0., 1.)];
            }
        }
        let b = m.mb.verts.len();
        for j in 0..2 {
            let size = if lobster && j == 0 {
                if r == Pacific {
                    1.26
                } else {
                    0.86
                }
            } else {
                0.219
            };
            m.curve(
                20,
                |t| {
                    root + v(
                        s * (0.10 * t + size * 0.71 * t * t),
                        0.035 + size * t * (1.31 - 0.81 * t),
                        0.14 + size * t * 0.62,
                    )
                },
                if size > 0.5 { 0.012 } else { 0.008 },
                mark,
            );
        }
        tag(&mut m, b, 4., s, 0., |p| (p.y - h) * 2.);
        let b = m.mb.verts.len();
        // Paired feeding plates with thin, moving setae.
        let face = c + v(0.043 * s, -0.043, length);
        m.oval(
            face,
            v(0.049, 0.055, 0.051),
            Quat::from_rotation_z(s * 0.32),
            base,
            3,
        );
        let lip = face + v(-0.019 * s, -0.036, 0.055);
        m.line(
            &[
                face + v(0.046 * s, 0., -0.012),
                face + v(0.012 * s, 0., 0.054),
                lip,
                lip + v(-0.015 * s, 0.019, 0.014),
            ],
            &[0.012, 0.018, 0.012, 0.002],
            belly,
            9,
        );
        for j in 0..8 {
            let p = lip + v(s * j as f32 * 0.004, 0.014, 0.);
            m.line(
                &[
                    p,
                    p + v(s * 0.005, -0.032, 0.016),
                    p + v(s * 0.015, -0.045, 0.033),
                ],
                &[0.003, 0.002, 0.0003],
                belly,
                5,
            );
        }
        tag(&mut m, b, 6., s, 0., |p| (p.z - length) * 14.);
    }
    if r == Kelp {
        // A blade lifted from the seabed into the decorator's garden.
        let first = m.mb.verts.len();
        for j in 0..4 {
            let p = v(-0.32, 0.39, 0.73);
            let d = v(-0.134 + 0.074 * j as f32, 0.125, 0.048 * j as f32);
            m.line(
                &[p, p + d * 0.5, p + d],
                &[0.009, 0.034, 0.006],
                0x72b922,
                6,
            );
        }
        tag(&mut m, first, 8., -1., 0., |_| 1.);
        for j in 0..43 {
            let b = m.mb.verts.len();
            let p = c + v(rng.sym() * 0.245, 0.13, rng.sym() * 0.18);
            let q = Quat::from_rotation_z(rng.sym() * 0.95);
            m.oval(
                p + q * Vec3::Y * 0.092,
                v(0.035, rng.range(0.14, 0.248), 0.019),
                q,
                if j % 4 == 0 {
                    0xbeb449
                } else if j % 3 == 0 {
                    0x265942
                } else {
                    0x558532
                },
                2,
            );
            tag(&mut m, b, 7., 1., j as f32, |d| (d.y - p.y) * 4.);
        }
    }
}

pub(crate) struct Walker {
    routes: [Trail; 7],
    active: Option<Reef>,
    distance: f32,
    stride: f32,
    old_stride: f32,
    pub current: [f32; 4],
    last: [f32; 4],
    target: usize,
    meal: f32,
    alarm: f32,
    prior: [f32; 4],
    feet: [[f32; 4]; 8],
    prior_feet: [[f32; 4]; 8],
    velocity: f32,
    pitch: f32,
    imprints: [[f32; 4]; 8],
}
impl Walker {
    pub fn new(routes: [Trail; 7]) -> Self {
        Self {
            routes,
            active: None,
            distance: 0.55,
            stride: 0.,
            old_stride: 0.,
            current: [0.; 4],
            last: [0.; 4],
            target: 0,
            meal: 0.,
            alarm: 0.,
            prior: [0.; 4],
            feet: [[0.; 4]; 8],
            prior_feet: [[0.; 4]; 8],
            velocity: 0.,
            pitch: 0.,
            imprints: [[0.; 4]; 8],
        }
    }
    pub fn step(&mut self, world: &mut crate::sim::World, r: Reef, dt: f32) {
        let i = r as usize;
        let switched = self.active != Some(r);
        self.prior = [self.meal, self.alarm, self.pitch, self.velocity];
        if switched {
            world.anemone = super::anemone_home(r);
            if self.active.is_none() {
                self.target = world.obstacles.len();
                world.obstacles.push(obstacle(r));
            } else {
                world.obstacles[self.target] = obstacle(r);
            }
            world.obstacles.truncate(self.target + 1);
            for (x, z, radius, axes) in super::ridge_profile(r) {
                world.obstacles.push(Obstacle {
                    pos: v(x, floor_height(x, z) + radius * axes.y * 0.4125, z),
                    r: radius * axes.max_element() * 1.05,
                    coral: false,
                });
            }
            self.distance = 0.26;
            self.velocity = 0.;
            self.active = Some(r);
            self.alarm = 0.;
            self.meal = 0.;
        }
        let t = world.time;
        let path = &self.routes[i];
        let mut goal = (0.49
            + 0.57 * (t * [0.51, 0.29, 0.43, 0.26, 0.37, 0.24, 0.33][i] + i as f32 * 1.6).sin())
        .clamp(0.03, 0.98);
        let giant = world.fish.iter().any(|f| {
            f.species.whale_class()
                && f.visible(world.density)
                && (f.pos.x - self.current[0]).abs() < 1.9
                && f.pos.y < 1.7
        });
        if giant {
            self.alarm = (self.alarm + dt * 6.).min(1.);
        } else {
            self.alarm = (self.alarm - dt * 0.62).max(0.);
        }
        self.meal = 0.;
        if let Some((stamp, x)) = world.shore_food {
            let age = t - stamp;
            if (0.0..7.0).contains(&age) {
                goal = ((x - path.nodes[0][0]) / contact::SPAN).clamp(0.09, 1.);
                self.meal = smoothstep(0.17, 0.01, (goal - self.distance).abs());
            }
        }
        if self.alarm > 0.2 {
            goal = 0.;
            self.meal = 0.;
        }
        let speed = if self.alarm > 0.2 {
            if r == Reef::Pacific {
                1.27
            } else {
                0.64
            }
        } else {
            [0.244, 0.117, 0.148, 0.104, 0.211, 0.086, 0.145][i]
        };
        self.advance(r, goal, speed, dt, switched);
    }
    pub fn advance(&mut self, r: Reef, goal: f32, speed: f32, dt: f32, switched: bool) {
        let dt = dt.clamp(0., 0.10);
        let remain = goal.clamp(0., 1.) - self.distance;
        let wanted = (remain * 5.5).clamp(-speed, speed);
        self.velocity = lerp(self.velocity, wanted, 1. - (-dt * 13.0).exp());
        let old = self.distance;
        self.distance = (old + self.velocity * dt).clamp(0., 1.);
        if (self.distance - old).abs() < 0.000001 {
            self.velocity = 0.;
        }
        self.old_stride = self.stride;
        self.stride = self.distance * contact::SPAN * (TAU / 0.37);
        self.last = self.current;
        self.prior_feet = self.feet;
        (self.current, self.pitch, self.feet) =
            self.routes[r as usize].pose(r, self.distance, (self.velocity.abs() * 18.).min(1.));
        for (i, foot) in self.imprints.iter_mut().enumerate() {
            foot[3] = (foot[3] - dt * 0.66).max(0.);
            if self.prior_feet[i][3] < 0.006 && self.feet[i][3] >= 0.006 {
                let at = self.prior_feet[i];
                *foot = [at[0], at[2], self.velocity.signum(), 1.];
            }
        }
        if switched {
            self.imprints = [[0.; 4]; 8];
            self.last = self.current;
            self.prior_feet = self.feet;
            self.prior = [self.meal, self.alarm, self.pitch, self.velocity];
            self.old_stride = self.stride;
        }
    }
    pub(crate) fn review(&mut self, r: Reef, t: f32) {
        self.distance = t;
        self.meal = t;
        self.alarm = 1. - t;
        self.velocity = 0.;
        self.advance(r, t, 0., 0., true);
    }
    pub fn uniforms(&self, g: &mut crate::gfx::Globals) {
        g.shore = self.current;
        g.prior_shore = self.last;
        g.prior_gait = self.prior;
        g.feet = self.feet;
        g.imprints = self.imprints;
        g.prior_feet = self.prior_feet;
        g.stance = [
            self.pitch,
            self.velocity,
            self.routes[self.active.unwrap_or_default() as usize].clearance,
            0.,
        ];
        g.gait = [self.stride, self.old_stride, self.meal, self.alarm];
    }
}

pub type Posture = ([f32; 4], f32, [[f32; 4]; 8]);
pub fn rest(g: &mut crate::gfx::Globals, (p, slope, feet): Posture) {
    g.shore = p;
    g.prior_shore = p;
    g.feet = feet;
    g.prior_feet = feet;
    g.stance[0] = slope;
    g.prior_gait[2] = slope;
}
pub fn camera(p: [f32; 4], aspect: f32, portrait: bool, r: Reef) -> crate::scene::Camera {
    let q = v(p[0], p[1] + 0.41, p[2]);
    let (x, _, _, _) = origin(r);
    let span = (q.x - x).max(0.);
    let dist =
        ((if r == Reef::Ruins { 6.27 } else { 5.37 }) + span * 0.53) * (1.72 / aspect).max(1.);
    let target = if portrait {
        q
    } else {
        q + v(
            -0.5 * span + 0.078 * dist,
            if r == Reef::Ruins { 0.86 } else { 0.67 },
            -0.33,
        )
    };
    let offset = if portrait {
        v(-0.28, 1.23, 2.42)
    } else {
        v(
            if matches!(r, Reef::Ruins | Reef::Pacific | Reef::Moonveil) {
                -1.35
            } else {
                -0.32
            },
            2.02,
            dist,
        )
    };
    crate::scene::Camera::framed(aspect, target + offset, target, 34f32.to_radians())
}
