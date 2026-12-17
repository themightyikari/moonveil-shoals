//! Tapered cross-sections form a hunched shoulder, sloping brow and long
//! muzzle. All surface colour and individual tufts move in local space.
use super::*;

// Each slice is [distance along body, centre height, rise, half width].
const BODY: &[[f32; 4]] = &[
    [-0.682, 0.013, 0.101, 0.123],
    [-0.610, 0.004, 0.222, 0.211],
    [-0.485, -0.008, 0.298, 0.264],
    [-0.295, -0.014, 0.321, 0.297],
    [-0.103, -0.013, 0.346, 0.312],
    [0.099, 0.013, 0.372, 0.322],
    [0.240, 0.044, 0.384, 0.327],
    [0.357, 0.067, 0.356, 0.319],
    [0.443, 0.073, 0.314, 0.294],
    [0.523, 0.054, 0.268, 0.253],
    [0.593, 0.028, 0.188, 0.177],
];
const FACE: &[[f32; 4]] = &[
    [-0.147, 0.032, 0.173, 0.197],
    [-0.055, 0.034, 0.234, 0.239],
    [0.053, 0.027, 0.261, 0.263],
    [0.145, 0.019, 0.242, 0.255],
    [0.249, 0.008, 0.210, 0.232],
    [0.330, -0.007, 0.174, 0.204],
    [0.393, -0.031, 0.133, 0.177],
    [0.473, -0.053, 0.111, 0.142],
    [0.564, -0.066, 0.089, 0.119],
];
const EAR: &[[f32; 4]] = &[
    [-0.045, 0., 0.043, 0.067],
    [0.035, 0., 0.062, 0.099],
    [0.102, 0., 0.052, 0.080],
    [0.163, -0.007, 0.026, 0.044],
    [0.207, -0.018, 0.009, 0.012],
];

impl Pose {
    fn tuft(self, m: &mut Mesh, p: Vec3, n: Vec3, d: Vec3, w: f32, lift: f32, col: Vec3) {
        // The spine follows the surface instead of pointing straight out.
        let across = n.cross(d).normalize() * w;
        let base = m.vtx.len() as u32;
        for (along, side, rise, brightness) in [
            (0., -1., -0.007, 0.69),
            (0., 1., -0.007, 0.76),
            (0.44, -0.47, lift * 0.78, 1.12),
            (0.44, 0.47, lift * 0.78, 0.89),
            (1., 0., lift, 1.31),
        ] {
            let q = p + along * d + across * side + n * rise;
            m.v(self.at(q), self.frame * n, col * brightness, COAT, 1.);
        }
        m.quad(base, base + 2, base + 3, base + 1);
        m.tri(base + 2, base + 4, base + 3);
    }
    fn pelt(self, m: &mut Mesh, id: u64, flank: Vec3, face: bool) {
        let (profile, count, len) = if face {
            (FACE, 590, 0.061)
        } else {
            (BODY, 1720, 0.095)
        };
        for k in 0..count {
            let salt = id.wrapping_add(k * 193);
            let x = if face {
                -0.055 + noise(salt) * 0.45
            } else {
                -0.531 + noise(salt) * 1.073
            };
            let i = profile.partition_point(|ring| ring[0] < x);
            let [x0, y0, h0, w0] = profile[i - 1];
            let [x1, y1, h1, w1] = profile[i];
            let t = (x - x0) / (x1 - x0);
            let theta = (noise(salt ^ 1) - 0.5) * 5.0;
            let (s, c) = theta.sin_cos();
            let h = h0 + (h1 - h0) * t;
            let w = w0 + (w1 - w0) * t;
            let p = vec3(x, y0 + (y1 - y0) * t + h * c, w * s);
            let along = vec3(x1 - x0, y1 - y0 + (h1 - h0) * c, (w1 - w0) * s).normalize();
            let down = vec3(0., -h * s, w * c).normalize();
            let n = down.cross(along).normalize();
            let lay = if face {
                s * 0.84
            } else {
                s * (0.36 + 0.23 * (x * 7.).sin())
            };
            let d = (-along + down * (lay + noise(salt ^ 4) * 0.35 - 0.175))
                * len
                * (0.7 + 0.52 * noise(salt ^ 3));
            let lift = if face { 0.008 } else { 0.006 };
            let tone = if face {
                0.97 - 0.46 * x
            } else {
                0.94 - 0.39 * c - 0.12 * (x * 8. + s * 2.).cos()
            };
            let col = flank * tone * (0.69 + 0.72 * noise(salt ^ 18));
            self.tuft(
                m,
                p,
                n,
                d,
                len * (0.032 + noise(salt ^ 2) * 0.054),
                lift,
                col,
            );
        }
    }
    fn tusk(self, m: &mut Mesh, sign: f32, length: f32, n: u32) {
        // Each ring tips further towards the brow as the tusk curls up.
        let base = m.vtx.len() as u32;
        let ivory = vec3(0.89, 0.735, 0.482);
        let mut point = Vec3::ZERO;
        for i in 0..=6 {
            let t = i as f32 / 6.;
            let a = t * 2.12;
            point = vec3(
                0.102 * a.sin(),
                length * 0.111 * (1. - a.cos()),
                sign * 0.072 * (1. - (1. - t).powi(3)),
            );
            let y = vec3(-a.sin(), a.cos(), 0.);
            let r = 0.043 * (1. - 0.858 * t);
            for j in 0..n {
                let (s, c) = (j as f32 * TAU / n as f32).sin_cos();
                let radial = y * c + Vec3::Z * s;
                let col = ivory * (0.42 + 0.81 * t);
                m.v(
                    self.at(point + radial * r),
                    self.frame * radial,
                    col,
                    COAT,
                    1.,
                );
                if i != 0 {
                    let curr = base + i * n + j;
                    let next = base + i * n + (j + 1) % n;
                    m.quad(curr - n, next - n, next, curr);
                }
            }
        }
        let cap = m.vtx.len() as u32;
        let tip = vec3(-0.54, 0.842, 0.);
        m.v(
            self.at(point + tip * 0.017),
            self.frame * tip,
            ivory,
            COAT,
            1.,
        );
        for j in 0..n {
            m.tri(cap - n + j, cap - n + (j + 1) % n, cap)
        }
    }
    pub(super) fn loft(self, m: &mut Mesh, profile: &[[f32; 4]], col: Vec3, n: u32, tone: f32) {
        let base = m.vtx.len() as u32;
        for (i, d) in [(0, -1.), (profile.len() - 1, 1.)] {
            let [x, y, h, _] = profile[i];
            m.v(
                self.at(vec3(x + d * h * 0.28, y, 0.)),
                self.frame.x_axis * d,
                col * 0.63,
                COAT,
                1.,
            );
        }
        for (i, &[x, y, h, w]) in profile.iter().enumerate() {
            let before = profile[i.saturating_sub(1)];
            let after = profile[(i + 1).min(profile.len() - 1)];
            let d = |k: usize| after[k] - before[k];
            for j in 0..n {
                let (s, c) = (j as f32 * TAU / n as f32).sin_cos();
                let across = vec3(0., -h * s, w * c);
                let along = vec3(d(0), d(1) + d(2) * c, d(3) * s);
                let normal = (self.frame * across.cross(along)).normalize();
                let p = self.at(vec3(x, y + h * c, w * s));
                let guard = 0.70 + 0.38 * s.abs() - c.max(0.) * 0.19;
                let broken = ((j as f32 * 9.2 + i as f32 * 3.7).sin()
                    + 0.68 * (j as f32 * 11.3 + x * 5.).sin())
                    * 0.071;
                let pigment = col * (guard + broken) * (1. + tone * x);
                m.v(p, normal, pigment, COAT, 1.);
            }
            let start = base + 2 + i as u32 * n;
            for j in 0..n {
                let a = start + j;
                let b = start + (j + 1) % n;
                if i == 0 {
                    m.tri(base, b, a)
                }
                if i + 1 == profile.len() {
                    m.tri(a, b, base + 1)
                } else {
                    m.quad(a, b, b + n, a + n)
                }
            }
        }
    }
    pub(super) fn bone(self, m: &mut Mesh, a: Vec3, b: Vec3, r: f32, w: f32, col: Vec3, n: u32) {
        // Segment axes remain in the leg's sagittal plane. Overlap at
        // each joint prevents gaps as the hoof folds under the knee.
        let delta = b - a;
        let part = self.hinge(a.lerp(b, 0.5), delta.y.atan2(delta.x));
        part.oval(
            m,
            Vec3::ZERO,
            vec3(delta.length() * 0.56 + r * 0.38, r, w),
            col,
            n,
        );
    }
    pub(super) fn hide(self, m: &mut Mesh, animal: &Boar, flank: Vec3, detail: bool, breath: f32) {
        let mane = flank * 0.42;
        self.loft(m, BODY, flank, if detail { 24 } else { 10 }, -0.18);
        let alert = match animal.state {
            Mood::Watch => 0.45,
            Mood::Dash | Mood::Paw => 1.,
            Mood::Stumble => animal.flinch,
            _ => 0.,
        };
        if detail {
            self.pelt(m, animal.id, flank, false)
        }
        let count = if detail { 256 } else { 11 };
        for k in 0..count {
            let salt = animal.id.wrapping_add(k * 71);
            let u = k as f32 / count as f32;
            let x = -0.55 + 1.05 * u;
            let i = BODY.partition_point(|ring| ring[0] < x);
            let [x0, y0, h0, w0] = BODY[i - 1];
            let [x1, y1, h1, w1] = BODY[i];
            let f = (x - x0) / (x1 - x0);
            let offset = (noise(salt) - 0.5) * 0.33;
            let z = (w0 + (w1 - w0) * f) * offset * 2.3;
            let y = (y0 + (y1 - y0) * f) + (h0 + (h1 - h0) * f) * (1. - offset * offset * 2.8);
            let rise = (0.051 + noise(salt ^ 1) * 0.069 + alert * 0.059) * (0.58 + u * 0.52);
            let rake = 0.59 + noise(salt ^ 3) * 0.31 - alert * 0.41 + 0.03 * breath;
            let center = vec3(x, y - 0.024, z);
            if detail {
                let dir = vec3(-0.113 - rake * 0.059, 0., offset * 0.44);
                let start = vec3(x, y - 0.006, z);
                let col = mane * (0.72 + noise(salt ^ 11) * 1.08);
                self.tuft(
                    m,
                    start,
                    Y,
                    dir,
                    0.011 + noise(salt ^ 2) * 0.012,
                    rise * 0.88,
                    col,
                );
                self.tuft(m, start, Y, dir * 0.9, 0.009, rise * 0.66, col * 0.86);
            } else {
                self.hinge(center, rake).oval(
                    m,
                    vec3(0., rise * 0.37, 0.),
                    vec3(0.056, rise * 0.81, 0.082),
                    mane * (0.74 + noise(salt ^ 43) * 1.28),
                    4,
                );
            }
        }
    }
    pub(super) fn snout(self, m: &mut Mesh, animal: &Boar, flank: Vec3, detail: bool) {
        let open = match animal.state {
            Mood::Paw => 0.18 + 0.11 * (animal.elapsed * 17.).sin(),
            Mood::Dash => 0.21,
            Mood::Stumble => 0.23 * animal.flinch,
            Mood::Catch => 0.12,
            _ if animal.eating => 0.11 + 0.095 * (animal.elapsed * 11.).cos(),
            _ => 0.,
        };
        self.loft(m, FACE, flank, if detail { 22 } else { 10 }, -0.7);
        if detail {
            self.pelt(m, animal.id ^ 74, flank, true)
        }
        let jaw = self.hinge(vec3(0.18, -0.113, 0.), -0.055 - open);
        let n = if detail { 10 } else { 6 };
        jaw.oval(
            m,
            vec3(0.169, -0.04, 0.),
            vec3(0.202, 0.067, 0.143),
            flank * 0.76,
            n,
        );
        jaw.oval(
            m,
            vec3(0.213, -0.006, 0.),
            vec3(0.159, 0.036, 0.139),
            vec3(0.09, 0.034, 0.023),
            n,
        );
        self.oval(
            m,
            vec3(0.571, -0.073, 0.),
            vec3(0.052, 0.099, 0.143),
            vec3(0.192, 0.092, 0.064),
            n,
        );
        let length = 0.8 + 0.48 * noise(animal.id ^ 0xf9c0);
        for sign in [-1., 1.] {
            let base = jaw.hinge(vec3(0.215, -0.044, sign * 0.122), 0.085 + open * 0.38);
            base.tusk(m, sign, length, n);
            if detail {
                self.oval(
                    m,
                    vec3(0.613, -0.068, sign * 0.059),
                    vec3(0.016, 0.041, 0.032),
                    vec3(0.031, 0.014, 0.012),
                    8,
                );
                self.oval(
                    m,
                    vec3(0.599, -0.008, sign * 0.049),
                    vec3(0.008, 0.008, 0.022),
                    vec3(0.49, 0.26, 0.20),
                    6,
                );
            }
        }
    }
    pub(super) fn ear(self, m: &mut Mesh, animal: &Boar, flank: Vec3, side: f32, detail: bool) {
        let twitch = (8.8 * animal.age + side).sin().max(0.).powi(8);
        let tilt = match animal.state {
            Mood::Watch => 1.53,
            Mood::Paw | Mood::Dash => 2.36,
            _ => 1.91 + 0.11 * (animal.age * 2.6).sin(),
        };
        let mut ear = self.hinge(vec3(0.093, 0.181, side * 0.153), tilt + twitch * 0.21);
        ear.frame *= Mat3::from_rotation_y(-side * 0.53);
        ear.loft(m, EAR, flank * 0.62, if detail { 10 } else { 6 }, -0.45);
        if detail {
            ear.oval(
                m,
                vec3(0.071, -0.043, 0.),
                vec3(0.079, 0.022, 0.072),
                flank * 1.54 + vec3(0.033, 0.004, 0.),
                8,
            );
        }
    }
    pub(super) fn hooves(
        self,
        m: &mut Mesh,
        animal: &Boar,
        flank: Vec3,
        detail: bool,
        bounce: f32,
    ) {
        let gallop = ((animal.pace - 2.) * 0.54).clamp(0., 1.);
        let walk = (animal.pace / 0.53).min(1.);
        let (n, s) = if detail { (12, 8) } else { (6, 6) };
        let tip = vec3(0.065, 0.041, 0.034);
        for side in [-1., 1.] {
            for end in [-1., 1.] {
                // At a walk each hind leg leads its foreleg. The gallop
                // gathers the forelegs together, with one hoof leading.
                let stagger = (1. - animal.pace * 0.52).max(0.);
                let trot = (if end == side { 0. } else { PI })
                    + if end < 0. { stagger * 1.4 } else { 0. };
                let sprint = (if end > 0. { 0. } else { PI }) + side * 0.51;
                let phase = animal.gait + trot + (sprint - trot) * gallop;
                let (stride, clearance) = crate::island::garrison::stride::footfall(
                    phase, 0.58 - 0.21 * gallop);
                let paw = if animal.state == Mood::Paw && end > 0. && side > 0. {
                    (animal.elapsed * 15.).sin()
                } else {
                    0.
                };
                let brace = if animal.state == Mood::Catch {
                    (1. - animal.elapsed * 2.5).max(0.)
                } else {
                    0.
                };
                let hip = vec3(end * 0.36, 0.522 + bounce, side * 0.164);
                let fold = if animal.state == Mood::Fallen {
                    (animal.elapsed * 3.7 - 0.13 * side * animal.side).clamp(0., 1.)
                } else { 0. };
                let lift = clearance * (0.103 + 0.078 * gallop) * walk
                    + paw.max(0.) * 0.15 + fold * 0.184;
                let toe = vec3(
                    end * (0.396 + brace * 0.092)
                        + stride * animal.stride() * walk - end * 0.148 * fold
                        + paw * 0.149,
                    0.058 + lift,
                    hip.z,
                );
                let knee = hip.lerp(toe, 0.51) - Vec3::X * end * (0.062 + lift * 0.31);
                self.bone(m, hip, knee, 0.131, 0.112, flank * 0.83, n);
                self.bone(m, knee, toe, 0.064, 0.058, flank * 0.44, s);
                if detail {
                    for toe_side in [-1., 1.] {
                        self.oval(
                            m,
                            toe + vec3(0.018, 0., toe_side * 0.038),
                            vec3(0.093, 0.059, 0.04),
                            tip,
                            s,
                        );
                    }
                } else {
                    self.oval(m, toe, vec3(0.094, 0.062, 0.081), tip, s);
                }
            }
        }
        if detail && matches!(animal.state, Mood::Paw | Mood::Dash | Mood::Catch) {
            let paw = animal.state == Mood::Paw;
            let stop = animal.state == Mood::Catch;
            if !stop || animal.elapsed < 0.25 {
                for i in 0..if paw { 5 } else { 10 } {
                    let salt = animal.id ^ (127 * i);
                    let cycle = (animal.elapsed * 3.5 + noise(salt)).fract();
                    let origin = if paw || stop { 0.43 } else { -0.39 };
                    let side = if paw || i % 2 == 0 { 1. } else { -1. };
                    let p = vec3(
                        origin - cycle * if paw { 0.31 } else { 0.6 },
                        0.036 + cycle * (1. - cycle) * (0.24 + 0.47 * noise(salt ^ 3)),
                        side * (0.16 + 0.25 * cycle * noise(salt ^ 7)),
                    );
                    let size = 0.009 + (1. - cycle) * 0.017;
                    self.oval(
                        m,
                        p,
                        vec3(size * 1.3, size, size * 0.92),
                        vec3(0.51, 0.35, 0.19),
                        4,
                    );
                }
            }
        }
    }
}
