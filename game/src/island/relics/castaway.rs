//! Small inter-island mail floatplane and the broken afterbody of a
//! passenger transport. Build around the same compass frame as Albatross.
//! The remaining wing, detached panel and snapped spars share one profile.
use super::*;
use crate::util::Rng;
use std::f32::consts::{PI, TAU};
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const GLASS: Vec3 = Vec3::new(0.086, 0.235, 0.267);
const FRAME: Vec3 = Vec3::new(0.28, 0.32, 0.36);
const BARE: Vec3 = Vec3::new(0.76, 0.78, 0.69);
const OXIDE: Vec3 = Vec3::new(0.61, 0.329, 0.155);
const BRASS: Vec3 = Vec3::new(0.79, 0.617, 0.31);
const IVORY: Vec3 = Vec3::new(0.918, 0.913, 0.827);
fn palette(paint: usize) -> (Vec3, Vec3) {
    let colors = [
        (vec3(0.976, 0.609, 0.144), vec3(0.137, 0.267, 0.373)),
        (vec3(0.94, 0.351, 0.209), IVORY),
        (vec3(0.225, 0.399, 0.537), vec3(0.998, 0.777, 0.363)),
        (vec3(0.18, 0.651, 0.597), IVORY),
        (vec3(0.678, 0.241, 0.193), vec3(0.963, 0.866, 0.606)),
    ];
    colors[paint % 5]
}

pub(in crate::island) fn castaway(
    m: &mut Mesh,
    s: discoveries::Site,
    paint: usize,
    transport: bool,
) {
    let slope = grade(s.p, s.radius * 0.58);
    let up = vec3(-slope.x, 1., -slope.y).normalize();
    let turn = Quat::from_rotation_arc(Y, up) * Quat::from_rotation_y(s.yaw - 0.762);
    let mut rng = Rng::new(world::mix(
        (s.p.x.to_bits() as u64) << 32 | s.p.z.to_bits() as u64,
    ));
    let (body, stripe) = palette(paint);
    let first = m.vtx.len();
    let mut cast = Painter {
        m,
        origin: s.p,
        turn,
        size: s.scale,
        body,
        stripe,
        phase: rng.range(0., TAU),
    };
    if transport {
        cast.afterbody(&mut rng);
    } else {
        cast.mailboat(&mut rng);
    }
    let feet: Vec<_> = m.vtx[first..]
        .iter()
        .step_by(3)
        .map(|v| Vec3::from(v.p))
        .filter(|&p| {
            let q = p - s.p;
            let y = q.dot(up);
            (-0.46..0.215).contains(&y)
        })
        .collect();
    let bank = Bank::build(m, s.p, slope, s.radius, &feet, Some(first));
    // All the metalwork, patches of sediment, and stones participate in
    // the same triangle-based clearance as the larger recovered planes.
    scree(m, 4, true, s.p, s.radius, &feet, Some(&bank));
}

struct Painter<'a> {
    m: &'a mut Mesh,
    origin: Vec3,
    turn: Quat,
    size: f32,
    body: Vec3,
    stripe: Vec3,
    phase: f32,
}
impl Painter<'_> {
    fn surf(
        &mut self,
        nu: u32,
        nv: u32,
        material: f32,
        shape: impl Fn(f32, f32) -> Vec3,
        ink: impl Fn(f32, f32) -> Vec3,
    ) {
        for j in 0..=nv {
            let v = j as f32 / nv as f32;
            for i in 0..=nu {
                let u = i as f32 / nu as f32;
                let a = shape(u, v);
                let b = shape(u + 0.001, v) - shape(u - 0.001, v);
                let c = shape(u, v + 0.001) - shape(u, v - 0.001);
                let n = self.turn * b.cross(c).normalize_or(Y);
                let p = self.origin + self.turn * a * self.size;
                let mut color = ink(u, v);
                // Long oxide streaks on paint, olive bands along the old
                // waterline and a thin pale growth on the upper panels.
                let run = (a.x * 15.7 + a.z * 9.63 + self.phase + (a.y * 2.61).sin()).sin();
                let pits = (a.z * 28.41 - a.x * 19.73 + a.y * 8.33).cos();
                let age = (a.z * 3.71 + a.x * 1.733 - a.y * 0.825 + self.phase).cos();
                if material == 18. {
                    let rust = (0.43 * run + 0.26 * pits + 0.39 * age + 0.145 - a.y * 0.055 - 0.31)
                        .clamp(0., 0.81);
                    color = color.lerp(OXIDE, rust);
                    color = color.lerp(
                        vec3(0.207, 0.40, 0.314),
                        (0.66 - 0.72 * a.y + 0.17 * pits).clamp(0., 0.72),
                    );
                    color *= 0.946 + 0.053 * age + 0.051 * pits;
                }
                let k = self.m.v(
                    p,
                    n,
                    color,
                    4.25,
                    (0.714 + 0.125 * a.y + 0.115 * n.y).clamp(0.46, 1.),
                );
                self.m.motion([material, 0., 0., 0.]);
                if i > 0 && j > 0 {
                    self.m.quad(k - nu - 2, k - nu - 1, k, k - 1);
                }
            }
        }
    }
    fn pipe(&mut self, a: Vec3, b: Vec3, r: f32, color: Vec3) {
        let (e, f) = (b - a).normalize_or(Y).any_orthonormal_pair();
        self.surf(
            if r > 0.06 { 12 } else { 7 },
            1,
            28.,
            |u, v| {
                let (s, c) = (u * TAU).sin_cos();
                a.lerp(b, v) + r * (e * c + f * s)
            },
            |_, _| color,
        )
    }
    fn arc(&mut self, p: Vec3, a: Vec3, b: Vec3, r: f32, color: Vec3) {
        let axial = a.cross(b).normalize_or(Y);
        self.surf(
            28,
            6,
            28.,
            |u, v| {
                let (s, c) = (u * TAU).sin_cos();
                let (f, h) = (v * TAU).sin_cos();
                let d = a * c + b * s;
                p + d + r * (d.normalize_or(X) * h + axial * f)
            },
            |_, _| color,
        )
    }
    fn egg(&mut self, center: Vec3, axis: Vec3, a: Vec3, b: Vec3, color: Vec3, material: f32) {
        self.surf(
            15,
            11,
            material,
            |u, v| {
                let (s, c) = (u * TAU).sin_cos();
                let (d, f) = ((v - 0.5) * 3.139).sin_cos();
                center + d * axis + f * (a * c + b * s)
            },
            |_, _| color,
        )
    }
    fn foil(&mut self, p: Vec3, span: Vec3, chord: f32, taper: f32, sweep: f32) {
        let (body, stripe) = (self.body, self.stripe);
        let up = span.cross(X).normalize_or(Y);
        self.surf(
            23,
            28,
            18.,
            |u, v| {
                let (sn, cs) = (u * TAU).sin_cos();
                let w = (1. - taper * v - (0.996 - taper) * v.powi(21)) * 0.5 * chord;
                p + span * v - X * (sweep * v) + w * (cs * X + sn * (0.148 + cs * 0.051) * up)
            },
            |u, v| {
                if v > 0.83 || (v - 0.71).abs() < 0.026 {
                    stripe
                } else if (0.4..0.6).contains(&u) {
                    BARE
                } else {
                    body
                }
            },
        );
    }
    // A small patch of colonial sponges. The lips are rolled inwards,
    // retaining dark centres rather than glowing markers on the hull.
    fn sponge(&mut self, p: Vec3, n: Vec3, r: f32, rng: &mut Rng) {
        let (a, b) = n.any_orthonormal_pair();
        let coral = if rng.chance(0.5) {
            vec3(0.84, 0.474, 0.32)
        } else {
            vec3(0.73, 0.391, 0.506)
        };
        for i in 0..7 {
            let (sn, cs) = (i as f32 * 2.4).sin_cos();
            let f = a * cs + b * sn;
            let q = p + f * (i as f32 * r * 0.348) - n * r * 0.39;
            let width = r * rng.range(0.35, 0.73);
            let length = r * rng.range(0.72, 2.47);
            self.surf(
                10,
                6,
                22.,
                |u, v| {
                    let (sn, cs) = (u * TAU).sin_cos();
                    let z = (v * 1.29).min(1.) - (v - 0.8).max(0.) * 1.72;
                    let w = width * (1. - 0.43 * z + 0.273 * z.powi(12) - 1.82 * (v - 0.8).max(0.));
                    q + (a * cs + b * sn) * w + n * (length * z) + f * (0.37 * r * z * z)
                },
                |_, v| {
                    if v > 0.9 {
                        coral * 0.16
                    } else {
                        coral * (0.58 + 0.58 * v)
                    }
                },
            );
        }
    }
    fn mailboat(&mut self, rng: &mut Rng) {
        let (body, stripe) = (self.body, self.stripe);
        let pivot = self.origin;
        let water = self.turn;
        let roll = rng.range(0.092, 0.18);
        self.turn *= Quat::from_rotation_z(-0.062) * Quat::from_rotation_x(roll);
        let cabin = |u: f32, v: f32| {
            let x = v * 6.87 - 4.61;
            let (sn, cs) = (TAU * u).sin_cos();
            let tail = ((x + 4.61) / 4.86).clamp(0., 1.);
            let taper = 0.079 + 0.921 * tail.powf(0.844);
            let c = 1.198 + 0.64 * (1. - tail).powi(2);
            vec3(x, c + 0.724 * taper * cs, 0.776 * taper * sn)
        };
        self.surf(40, 73, 18., cabin, |u, v| {
            let t = (u * TAU).cos();
            if t > 0.26 || v < 0.27 {
                body
            } else if t > -0.061 || v > 0.973 {
                stripe
            } else if t < -0.56 {
                FRAME
            } else {
                IVORY
            }
        });
        // Two rounded, stepped floats. The lower pontoon sits deeply
        // into the sediment and the braces carry the weight of the nose.
        for s in [-1., 1.] {
            let q = vec3(0.41, 0.082, s * 1.12);
            self.surf(
                24,
                39,
                18.,
                |u, v| {
                    let (sn, cs) = (u * TAU).sin_cos();
                    let w = (1. - (2. * v - 1.).powi(4)).max(0.).sqrt();
                    q + vec3(
                        5.31 * v - 2.655,
                        0.251 * cs * w + 0.228 * v.powi(8),
                        0.31 * sn * w,
                    )
                },
                |u, v| {
                    if v > 0.88 {
                        body
                    } else if (u * TAU).cos() < -0.04 {
                        FRAME
                    } else {
                        BARE
                    }
                },
            );
            for x in [-0.74, 1.72] {
                let foot = q + X * x + Y * 0.17;
                self.pipe(foot, vec3(x, 1.21, 0.411 * s), 0.078, BARE);
                self.pipe(foot, vec3(x - 0.92, 1.11, 0.354 * s), 0.039, FRAME);
                self.pipe(foot, foot - Z * (1.12 * s), 0.045, FRAME);
            }
            self.foil(
                vec3(-3.52, 1.77, 0.),
                Z * (s * 2.29) + Y * 0.11,
                1.67,
                0.57,
                0.29,
            );
            self.pipe(
                vec3(-3.67, 1.77, 1.84 * s),
                vec3(-3.79, 2.56, 0.),
                0.016,
                FRAME,
            );
            // Raked windscreens, pane seals and the dark coaming.
            for (lo, hi) in [(-1.06, -0.39), (-0.32, 0.51), (0.58, 1.35), (1.40, 2.08)] {
                let at = |u: f32, v: f32| {
                    let x = lo + (hi - lo) * u;
                    let z = (0.816 - 0.46 * (x - 1.27).max(0.) - 0.11 * (-x).max(0.))
                        * (1. - 0.185 * v);
                    vec3(x - 0.334 * v * (x - 1.28).max(0.), 1.399 + 0.932 * v, s * z)
                };
                self.surf(13, 13, 19., at, |u, v| {
                    let cloud = (u * 23. + 11. * v + hi).sin() * (u * 41. + v * 28.).cos();
                    GLASS * (0.63 + 0.42 * v + 0.22 * u + cloud * 0.071)
                        + vec3(0.15, 0.21, 0.23) * (v - 0.4).max(0.).powi(2)
                });
                if lo > 0. && lo < 1. {
                    // Radial fractures catch just a sliver of light.
                    for (u, v) in [
                        (0.10, 0.),
                        (0., 0.61),
                        (0.16, 1.),
                        (0.51, 0.71),
                        (0.98, 0.15),
                    ] {
                        let edge = |x, y| at(x, y) + Z * 0.009 * s;
                        let hit = edge(0.31, 0.46);
                        let fork = edge((u + 0.31) * 0.5 + 0.039, (v + 0.46) * 0.5 - 0.019);
                        self.pipe(hit, fork, 0.006, BARE);
                        self.pipe(fork, edge(u, v), 0.003, BARE);
                    }
                }
                for f in [0., 1.] {
                    self.pipe(at(f, 0.), at(f, 1.), 0.036, BARE);
                    self.pipe(at(0., f), at(1., f), 0.039, FRAME);
                    for k in 1..6 {
                        let p = at(f, k as f32 / 6.);
                        self.pipe(p + Z * s * 0.028, p + Z * s * 0.047, 0.016, OXIDE);
                    }
                }
            }
            self.pipe(
                vec3(0.76, 0.84, 0.593 * s),
                vec3(1.35, 2.48, 3.276 * s),
                0.058,
                IVORY,
            );
            self.pipe(
                vec3(0.76, 0.84, 0.593 * s),
                vec3(-0.34, 2.48, 3.276 * s),
                0.046,
                FRAME,
            );
        }
        self.surf(
            16,
            11,
            19.,
            |u, v| {
                vec3(
                    2.08 - 0.267 * v,
                    1.40 + 0.932 * v,
                    (2. * u - 1.) * (0.443 - 0.082 * v),
                )
            },
            |_, v| GLASS * (0.66 + v * 0.54),
        );
        self.pipe(vec3(2.08, 1.4, 0.), vec3(1.813, 2.332, 0.), 0.049, BARE);
        self.foil(vec3(-3.80, 1.76, 0.), Y * 1.94, 1.86, 0.58, 0.521);
        self.motor();
        self.wings();
        self.sponge(vec3(2.66, 1.786, -0.608), vec3(0., 0.6, -0.8), 0.068, rng);
        self.sponge(vec3(1.34, 0.312, -1.15), Y, 0.092, rng);
        for p in [
            vec3(0.62, 2.648, -2.21),
            vec3(0.43, 2.754, 3.62),
            vec3(-3.8, 1.849, 1.32),
        ] {
            self.sponge(p, Y, 0.088, rng);
        }
        // The separated outer panel lies flat against the surveyed bed.
        self.turn = water;
        self.origin = pivot;
        self.lost_panel();
        // The steps tore out of the door rail. One end lies in the sand,
        // still held near the pontoon by a bowed cable.
        let ladder = |t: f32, w: f32| {
            vec3(
                0.781 - 1.37 * t,
                0.156 - 0.187 * t + 0.082 * w,
                -1.88 - 1.22 * t,
            ) + vec3(0.287, 0., -0.316) * w
        };
        for w in [-1., 1.] {
            self.pipe(ladder(0., w), ladder(1., w), 0.043, BARE);
        }
        for i in 0..6 {
            let t = i as f32 * 0.179 + 0.054;
            self.pipe(ladder(t, -1.), ladder(t, 1.), 0.063, FRAME);
        }
        let root =
            Quat::from_rotation_z(-0.062) * Quat::from_rotation_x(roll) * vec3(0.76, 0.84, -0.59);
        let cable = |v: f32| root.lerp(ladder(0., 1.), v) - Y * 1.29 * v * (1. - v);
        for i in 0..12 {
            self.pipe(
                cable(i as f32 / 12.),
                cable((i + 1) as f32 / 12.),
                0.021,
                OXIDE,
            );
        }
        self.sponge(ladder(0.16, 1.), Y, 0.092, rng);
    }
    fn motor(&mut self) {
        let (body, stripe) = (self.body, self.stripe);
        let p = vec3(2.54, 1.296, 0.);
        // Circular cowling, exposed radial cylinders, fractured two-blade prop.
        self.surf(
            56,
            24,
            18.,
            |u, v| {
                let (sn, cs) = (u * TAU).sin_cos();
                let r = 0.809 - 0.128 * (2. * v - 1.).powi(8);
                p + vec3(v * 0.83 - 0.44, cs * r, sn * r)
            },
            |_, v| if v > 0.864 { stripe } else { body },
        );
        self.egg(p, 0.155 * X, 0.755 * Y, 0.755 * Z, FRAME * 0.31, 28.);
        self.arc(p + X * 0.386, Y * 0.687, Z * 0.687, 0.042, BARE);
        for i in 0..9 {
            let (sn, cs) = (i as f32 * TAU / 9.).sin_cos();
            let dir = Y * cs + Z * sn;
            let q = p + X * 0.237;
            self.pipe(q + dir * 0.126, q + dir * 0.672, 0.111, FRAME);
            for k in 0..5 {
                let a = q + dir * (0.367 + k as f32 * 0.061);
                self.pipe(a, a + dir * 0.024, 0.137, BARE);
            }
            self.pipe(q + X * 0.17, q + dir * 0.614 + X * 0.12, 0.021, OXIDE);
        }
        let hub = p + X * 0.598;
        self.pipe(p, hub, 0.186, FRAME);
        self.egg(hub, X * 0.238, Y * 0.185, Z * 0.185, BRASS, 20.);
        for s in [-1., 1.] {
            let along = (Y * 0.857 + Z * 0.515) * s;
            let length = if s < 0. { 0.64 } else { 1.36 };
            self.surf(
                16,
                24,
                28.,
                |u, v| {
                    let (sn, cs) = (u * TAU).sin_cos();
                    let width = 0.064 + 0.097 * (v * 2.57).sin() - 0.114 * v.powi(13);
                    let perp = along.cross(X) + X * (0.681 - 0.66 * v);
                    hub + along * (length * v)
                        + perp * (width * cs)
                        + X * (sn * 0.034 + 0.237 * v.powi(4))
                },
                |_, v| if v > 0.89 { stripe } else { FRAME },
            );
        }
    }
    fn wings(&mut self) {
        let (body, stripe) = (self.body, self.stripe);
        let root = vec3(0.446, 2.411, 0.);
        let wing = |u: f32, z: f32| {
            let (sn, cs) = (TAU * u).sin_cos();
            let v = z.abs() / 6.63;
            let taper = 1. - 0.255 * v.powi(3) - 0.743 * v.powi(26);
            root + vec3(
                taper * 1.238 * cs - 0.151 * v,
                0.239 * v + sn * taper * (0.191 + 0.104 * cs),
                z,
            )
        };
        self.surf(
            38,
            73,
            18.,
            |u, v| {
                let tear = 0.15 * (u * TAU * 7.).sin() + 0.129 * (u * TAU * 16.).cos();
                wing(u, -6.63 + v * 10.394 + v.powi(22) * tear)
            },
            |u, v| {
                if v < 0.093 || (v - 0.162).abs() < 0.023 {
                    stripe
                } else if (u - 0.5).abs() < 0.084 {
                    BARE
                } else if v > 0.971 {
                    OXIDE
                } else {
                    body
                }
            },
        );
        for z in [
            -6.1, -5.542, -4.753, -4.01, -3.25, -2.49, -1.68, -0.76, 0.76, 1.68, 2.49, 3.25, 3.93,
            4.43,
        ] {
            for i in 0..24 {
                let u = i as f32 / 24.;
                self.pipe(
                    wing(u, z),
                    wing(u + 1. / 24., z),
                    if z > 3.6 { 0.033 } else { 0.009 },
                    if z > 3.6 { OXIDE } else { BARE * 0.66 },
                );
            }
        }
        // Hinge knuckles follow the taper on the surviving aileron.
        for z in [-5.56, -4.77, -4.03, -3.27] {
            for j in 0..3 {
                let start = z - 0.107 + j as f32 * 0.074;
                let at = |v| wing(0.392, v) + Y * 0.009;
                self.pipe(
                    at(start),
                    at(start + 0.065),
                    0.021,
                    if j == 1 { BRASS } else { BARE },
                );
            }
        }
        for u in [0.14, 0.383, 0.619, 0.873] {
            self.pipe(
                wing(u, 3.384),
                wing(u, 4.48 + 0.38 * (37. * u).cos()),
                0.035,
                FRAME,
            );
        }
        self.pipe(wing(0.74, 3.83), wing(0.74, 4.13) - Y * 0.583, 0.017, BRASS);
        // Back of the greenhouse tapers into the tail cone.
        self.surf(
            21,
            12,
            18.,
            |u, v| {
                let (sn, cs) = ((u - 0.5) * PI).sin_cos();
                vec3(
                    -2.241 + v * 1.216,
                    1.31 + cs * (0.534 + 0.679 * v),
                    sn * (0.479 + 0.24 * v),
                )
            },
            |_, _| body,
        );
        self.pipe(
            vec3(-1.034, 2.322, 0.),
            vec3(-4.212, 3.438, 0.),
            0.015,
            FRAME,
        );
    }
    fn lost_panel(&mut self) {
        let (body, stripe) = (self.body, self.stripe);
        let plate = |u: f32, v: f32| {
            let (sn, cs) = (TAU * u).sin_cos();
            let w = 1. - 0.29 * v - 0.708 * v.powi(14);
            vec3(
                -1.04 - 1.26 * v + w * cs,
                0.025 + w * sn * (0.149 + 0.067 * cs) + 0.15 * v,
                3.98 + 2.016 * v + 0.136 * (u * TAU * 11.).sin() * (1. - v).powi(20),
            )
        };
        self.surf(31, 24, 18., plate, |u, v| {
            if v > 0.67 || (v - 0.436).abs() < 0.048 {
                stripe
            } else if v < 0.112 {
                OXIDE
            } else if u < 0.081 {
                BARE
            } else {
                body
            }
        });
        for u in [0.034, 0.184, 0.429] {
            self.pipe(plate(u, 0.214), plate(u, 0.) - Z * 0.44, 0.035, OXIDE);
        }
    }
    fn afterbody(&mut self, rng: &mut Rng) {
        let water = self.turn;
        self.turn *=
            Quat::from_rotation_z(-0.084) * Quat::from_rotation_x(rng.range(-0.495, -0.245));
        let (body, stripe) = (self.body, self.stripe);
        // A torn pressure shell. The swimmer can peer through the open
        // bulkheads, exposed frames and sprung stringers into the dark tail.
        let shell = |u: f32, v: f32| {
            let (sn, cs) = (u * TAU).sin_cos();
            let r = 0.193 + 1.55 * (1. - (1. - v).powi(2));
            let axis = 0.926 + 0.59 * (1. - v).powi(2);
            vec3(-5.37 + v * 7.69, axis + cs * r, sn * r * 0.944)
        };
        let rip = |u: f32| {
            0.846
                + 0.055 * (u * TAU * 3.).cos()
                + 0.041 * (u * TAU * 7.).sin()
                + 0.032 * (u * TAU * 31.).cos()
        };
        for side in [1., -1.] {
            self.surf(
                84,
                44,
                18.,
                |u, v| {
                    let t = if side > 0. { u } else { 1. - u };
                    let q = shell(t, v * rip(t));
                    vec3(
                        q.x,
                        q.y - 0.041 * (t * TAU).cos() * (1. - side) * 0.5,
                        q.z * (0.985 + 0.015 * side),
                    )
                },
                |u, v| {
                    if side < 0. {
                        return FRAME * 0.59;
                    }
                    let h = (u * TAU).cos();
                    if v > 0.978 {
                        OXIDE
                    } else if v < 0.22 || (v - 0.269).abs() < 0.025 {
                        body
                    } else if (h - 0.12).abs() < 0.172 {
                        body
                    } else if (h + 0.146).abs() < 0.044 {
                        stripe
                    } else {
                        IVORY
                    }
                },
            );
        }
        for n in 0..=7 {
            let v = 0.168 + n as f32 * 0.116;
            for k in 0..44 {
                let u = k as f32 / 44.;
                if n == 7 && u > 0.21 && u < 0.58 {
                    continue;
                }
                self.pipe(
                    shell(u, v),
                    shell(u + 1. / 44., v),
                    if n < 6 { 0.021 } else { 0.066 },
                    if n < 6 { BARE * 0.79 } else { OXIDE },
                );
            }
        }
        for i in 0..22 {
            let u = i as f32 / 22.;
            let p = shell(u, 0.683);
            let q = shell(u, 0.932);
            self.pipe(p, q, 0.046, FRAME);
            let tear = q + vec3(rng.range(0.29, 1.12), rng.sym() * 0.39, rng.sym() * 0.39);
            self.pipe(q, tear, 0.036, if i % 3 == 0 { BRASS } else { OXIDE });
        }
        self.egg(
            shell(0., 0.26) - Y * 0.911,
            X * 0.218,
            Y * 0.923,
            Z * 0.873,
            FRAME * 0.38,
            28.,
        );
        for side in [1., -1.] {
            for i in 0..4 {
                let v = 0.35 + i as f32 * 0.113;
                let q = shell(0.207 * side, v);
                let outward = vec3(-(1. - v) * 0.414, 0.276, side).normalize();
                let across = Y.cross(outward).normalize();
                let up = outward.cross(across);
                self.egg(q, outward * 0.075, across * 0.262, up * 0.314, GLASS, 19.);
                self.arc(q + outward * 0.019, across * 0.265, up * 0.32, 0.052, BARE);
                self.arc(
                    q + outward * 0.058,
                    across * 0.219,
                    up * 0.264,
                    0.026,
                    FRAME,
                );
                if i % 2 == 0 {
                    self.sponge(q + up * 0.274, outward, 0.124, rng);
                }
            }
        }
        let fin = vec3(-3.35, 1.94, 0.);
        self.foil(fin, Y * 3.86, 3.43, 0.564, 1.348);
        self.foil(
            vec3(-4.23, 2.036, 0.),
            Z * 3.81 + Y * 0.304,
            2.23,
            0.423,
            0.384,
        );
        self.foil(vec3(-4.23, 2.036, 0.), -Z * 1.647, 2.23, 0.415, 0.212);
        self.pipe(vec3(-4.25, 2.971, 0.), vec3(-4.38, 2.19, 2.91), 0.041, BARE);
        // A panel forced open by the impact, still attached at one end.
        self.surf(
            13,
            10,
            18.,
            |u, v| {
                let q = shell(u * 0.122 - 0.135, 0.78 + v * 0.283);
                q + Y * (v * v * 0.844 - 0.162 * v) + Z * (0.197 * v * v)
            },
            |u, v| if u > 0.91 || v > 0.94 { OXIDE } else { IVORY },
        );
        self.turn = water;
        // The missing stabilizer lies on the opposite side, spars facing
        // the torn shell. Fragments indicate the turning direction.
        let pivot = vec3(-0.78, 0.089, -2.98);
        self.foil(pivot, vec3(0.86, -0.08, -2.91), 1.99, 0.552, 0.35);
        for i in 0..3 {
            let p = pivot + X * (0.313 * (i - 1) as f32);
            self.pipe(p - Z * 0.273, p + Z * rng.range(0.56, 1.18), 0.054, OXIDE);
        }
        // A span of roof is caught on the forward frames. Rip away the
        // plating on the exposed end to make the lacing visible.
        let scrap = |u: f32, v: f32| {
            let (sn, cs) = ((u - 0.5) * 3.66 + 0.815 * v).sin_cos();
            let along = vec3(0.845, 0., 0.535);
            vec3(2.714, -0.136, 1.16)
                + along * (2.84 * v)
                + vec3(-0.535, 0., 0.845) * (1.22 * sn)
                + Y * (0.918 * cs + 0.122 * v)
        };
        self.surf(
            23,
            16,
            18.,
            |u, v| scrap(u, v * (0.76 + 0.078 * (69.6 * u).cos())),
            |u, v| {
                if v > 0.89 {
                    OXIDE
                } else if u < 0.28 {
                    body
                } else {
                    BARE
                }
            },
        );
        for i in 0..5 {
            let t = i as f32 * 0.238;
            for k in 0..20 {
                let q = k as f32 * 0.05;
                self.pipe(
                    scrap(q, t),
                    scrap(q + 0.05, t),
                    0.054,
                    if i == 4 { OXIDE } else { FRAME },
                );
            }
        }
        for i in 0..9 {
            let u = i as f32 / 8.;
            for k in 0..3 {
                let v = k as f32 / 3.;
                self.pipe(
                    scrap(u, v),
                    scrap(u, v + 0.334),
                    0.038,
                    if i % 3 == 1 { OXIDE } else { FRAME },
                );
            }
        }
        self.sponge(scrap(0.44, 0.24), Y, 0.143, rng);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn companion_wrecks_fit_the_navigation_envelopes() {
        for paint in 0..5 {
            for transport in [false, true] {
                let mut m = Mesh::default();
                let mut rng = Rng::new(97701 + paint as u64);
                let (body, stripe) = palette(paint);
                let mut craft = Painter {
                    m: &mut m,
                    origin: Vec3::ZERO,
                    turn: Quat::IDENTITY,
                    size: 1.,
                    body,
                    stripe,
                    phase: 0.975,
                };
                if transport {
                    craft.afterbody(&mut rng);
                } else {
                    craft.mailboat(&mut rng);
                }
                let limit = if transport { 7.35 } else { 7.55 };
                assert!(m.idx.len() > 9000 && m.idx.len() % 3 == 0);
                assert!(m.idx.iter().all(|&v| (v as usize) < m.vtx.len()));
                for v in &m.vtx {
                    let p = Vec3::from(v.p);
                    assert!(p.is_finite() && Vec3::from(v.n).is_normalized());
                    assert!(p.with_y(0.).length() < limit, "{p:?} outside {limit}");
                    assert_eq!(v.mat, 4.25);
                }
                assert!(m.vtx.iter().any(|v| v.p[1] < 0.));
            }
        }
    }
}
