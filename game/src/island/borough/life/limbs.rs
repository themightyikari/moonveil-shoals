//! Shoulder anchors are measured on the six baked body meshes. The original
//! assets have fixed, widely splayed hands and several lack forearms. Refit
//! those areas in bind space and draw two jointed arms against real sockets.
use super::*;
use crate::island::campart::Art;
// Match the portrait lighting without applying the weathered prop texture.
const MAT: f32 = 113.;
const X: Vec3 = Vec3::X;
const Z: Vec3 = Vec3::Z;

#[derive(Clone, Copy)]
pub(super) struct Grip {
    pub at: Vec3,
    pub fingers: Vec3,
    pub palm: Vec3,
    pub curl: f32,
}

#[derive(Default)]
pub(super) struct Action {
    pub hips: Vec3,
    pub trade: f32,
    pub grips: Option<[Grip; 2]>,
}

pub(super) struct Rig {
    pub action: Action,
    pub id: usize,
    pub role: usize,
    pub origin: Vec3,
    pub frame: Mat3,
    pub height: f32,
    pub lean: Mat3,
    pub idle: f32,
    pub greeting: f32,
    pub stride: f32,
    pub sleep: f32,
    pub work: f32,
    pub stroke: f32,
    pub breath: f32,
    pub cloth: Vec3,
    pub near: bool,
}

impl Rig {
    pub(super) fn draw(&self, m: &mut Mesh, side: f32) -> Vec3 {
        let h = self.height;
        let s = h / 1.74;
        // World-height fractions from the original shoulder sockets. Keep
        // sleeve and face colours in the same sRGB range as each source.
        let (x, y, z, full, shirt, natural) = match self.id {
            18 => (
                0.131,
                0.753,
                -0.020,
                1.07,
                vec3(0.65, 0.51, 0.39),
                vec3(0.680, 0.460, 0.341),
            ),
            19 => (
                0.110,
                0.744,
                -0.041,
                0.90,
                vec3(0.72, 0.62, 0.49),
                vec3(0.810, 0.602, 0.51),
            ),
            20 => (
                0.147,
                0.743,
                -0.038,
                1.22,
                vec3(0.76, 0.69, 0.63),
                vec3(0.648, 0.419, 0.337),
            ),
            47 => (
                0.102,
                0.736,
                -0.049,
                0.84,
                vec3(0.767, 0.714, 0.694),
                vec3(0.836, 0.580, 0.491),
            ),
            48 => (
                0.151,
                0.642,
                -0.005,
                1.18,
                vec3(0.81, 0.71, 0.55),
                vec3(0.794, 0.513, 0.430),
            ),
            _ => (
                0.125,
                0.739,
                -0.031,
                1.,
                vec3(0.48, 0.46, 0.26),
                vec3(0.739, 0.591, 0.486),
            ),
        };
        let (x, z) = (x * h, z * h);
        let start = m.vtx.len();
        let r = full * s;
        let leather = vec3(0.31, 0.185, 0.119);
        let brass = vec3(0.73, 0.501, 0.248);
        let fabric = shirt.lerp(self.cloth, if self.id == 49 { 0.39 } else { 0.21 });
        let glove = matches!(self.role, 2 | 5 | 9 | 13 | 14 | 15);
        let skin = if glove { leather * 1.36 } else { natural };
        let hip = Y * (h * 0.47);
        let shoulder = self.action.hips
            + hip
            + self.lean * (vec3(side * x, h * y + self.breath * (1. - self.sleep), z) - hip);
        let stride = self.stride * side;
        let idle = self.idle * side;
        let work = self.work;
        // The supporting hand rests at the belt while the other palm opens
        // toward the customer. A walking hand swings opposite its leg.
        let mut goal = shoulder
            + vec3(
                side * if self.id == 48 { 0.15 } else { 0.11 },
                -0.513 + idle * 0.013,
                0.105 + idle * 0.019 - stride * 0.256,
            ) * s;
        let welcome = self.greeting;
        let gesture = if side > 0. {
            vec3(x + 0.046, shoulder.y - 0.276 * s + idle * 0.038, 0.362 * s)
        } else {
            vec3(-0.115 * s, shoulder.y - 0.363 * s, 0.206 * s)
        };
        goal = goal.lerp(gesture, welcome);
        let w = self.stroke;
        let request = match self.role {
            1 if side > 0. => vec3(
                0.059 + 0.059 * idle,
                shoulder.y - 0.123 + w * 0.061,
                0.282 + 0.079 * w,
            ),
            1 => vec3(-0.143, shoulder.y - 0.301, 0.345),
            3 if side > 0. => vec3(0.249 - 0.11 * w, shoulder.y - 0.161 + w * 0.123, 0.307),
            3 => vec3(-0.188, shoulder.y - 0.329, 0.328),
            4 if side > 0. => vec3(
                0.113 + 0.103 * w,
                shoulder.y - 0.242 - w * 0.073,
                0.31 + idle * 0.063,
            ),
            4 => vec3(-0.139, shoulder.y - 0.214 + w * 0.05, 0.271),
            5 if side > 0. => vec3(0.045 + 0.244 * w, shoulder.y - 0.183 + w * 0.161, 0.298),
            5 => vec3(-0.229, shoulder.y - 0.268 + 0.079 * w, 0.301),
            9 => vec3(
                side * (0.119 + 0.127 * w),
                shoulder.y - 0.244 + side * idle * 0.055,
                0.342,
            ),
            14 if side > 0. => vec3(0.142 - w * 0.081, shoulder.y - 0.322 + w * 0.097, 0.329),
            14 => vec3(-0.136, shoulder.y - 0.096 + 0.057 * idle, 0.345),
            15 if side > 0. => vec3(0.097 + w * 0.184, shoulder.y - 0.128, 0.307),
            15 => vec3(-0.184, shoulder.y - 0.189, 0.31),
            8 => vec3(
                side * (0.173 + 0.051 * w),
                shoulder.y - 0.179 + idle * 0.067,
                0.312 + 0.074 * w,
            ),
            11 | 12 if side > 0. => vec3(0.219, shoulder.y - 0.258 + 0.129 * w, 0.303),
            0 | 10 | 13 if side > 0. => vec3(
                0.008 + 0.122 * w,
                shoulder.y - 0.198 + 0.019 * idle,
                0.301 + 0.06 * idle,
            ),
            0 | 10..=13 => vec3(-0.129, shoulder.y - 0.279, 0.305),
            16 if side > 0. => vec3(0.184, shoulder.y - 0.12 - w * 0.12, 0.31 + w * 0.055),
            16 => vec3(-0.133, shoulder.y - 0.22, 0.333),
            6 => vec3(side * 0.226, 0.997 + 0.044 * w, 0.396 + w * 0.117),
            7 if side > 0. => vec3(0.289, 1.036 + 0.161 * w, 0.292),
            _ => vec3(
                side * 0.18,
                shoulder.y - 0.294 + 0.066 * idle,
                0.335 + 0.094 * w,
            ),
        };
        // Tools and the exchanged parcel specify a point on the palm.
        // Solve back to the wrist before bending the elbow so both hands
        // can touch the same prop even on bodies of different heights.
        let target = self.action.grips.map(|g| g[usize::from(side > 0.)]);
        let engage = work.max(self.action.trade);
        let request = target.map_or(request, |g| g.at - (g.fingers * 0.052 + g.palm * 0.034) * r);
        goal = goal.lerp(request, engage);
        goal = goal.lerp(
            vec3(side * 0.113, shoulder.y - 0.339 * s, 0.215 * s),
            self.sleep,
        );
        let upper = 0.295 * s;
        let lower = 0.268 * s;
        let reach = (goal - shoulder)
            .length()
            .clamp(0.16, upper + lower - 0.004);
        let forward = (goal - shoulder).normalize_or(-Y);
        let wrist = shoulder + forward * reach;
        let a = (upper * upper + reach * reach - lower * lower) / (2. * reach);
        let pole = vec3(side * 0.69, -0.7, -0.81);
        let out = (pole - forward * pole.dot(forward)).normalize_or(X * side);
        let elbow = shoulder + forward * a + out * (upper * upper - a * a).max(0.).sqrt();
        let u = (elbow - shoulder).normalize_or(-Y);
        let v = (wrist - elbow).normalize_or(Z);
        let steps = if self.near { 17 } else { 7 };
        let mut art = Art { m, fine: self.near };
        // Fill the fixed sleeve opening even as the arm swings away from
        // the chest. Keep the leaves on the warden's pauldrons exposed.
        let (lift, width, rise, depth) = match self.id {
            18 => (0.006, 0.058, 0.081, 0.083),
            19 => (0.001, 0.048, 0.056, 0.057),
            20 => (0.003, 0.067, 0.083, 0.083),
            47 => (0.001, 0.052, 0.061, 0.060),
            48 => (0.020, 0.061, 0.095, 0.095),
            _ => (-0.011, 0.052, 0.050, 0.061),
        };
        let cap_start = art.m.vtx.len();
        let centre = shoulder + self.lean * Y * (lift * h);
        art.bead(centre, Y, rise * h, width * h, fabric, MAT);
        let shape = vec3(1., 1., depth / width);
        for v in &mut art.m.vtx[cap_start..] {
            v.p = (centre + self.lean * ((Vec3::from(v.p) - centre) * shape)).into();
            v.n = (self.lean * (Vec3::from(v.n) / shape).normalize_or(Y)).into();
        }
        // A gathered shirt sleeve with a rolled cuff, a taper from elbow
        // to wrist and a fitted leather guard or a narrow woven wristband.
        art.lathe(
            shoulder,
            u,
            &[
                (-0.083 * r, 0.028 * r),
                (-0.067 * r, 0.061 * r),
                (-0.041 * r, 0.083 * r),
                (0.012 * s, 0.104 * r),
                (0.046 * s, 0.102 * r),
                (upper * 0.30, 0.091 * r),
                (upper * 0.36, 0.089 * r),
                (upper * 0.43, 0.078 * r),
                (upper * 0.68, 0.069 * r),
                (upper * 0.77, 0.075 * r),
                (upper * 0.87, 0.065 * r),
                (upper, 0.063 * r),
                (upper + 0.042 * r, 0.039 * r),
            ],
            steps,
            fabric,
            MAT,
            true,
        );
        art.lathe(
            elbow,
            v,
            &[
                (-0.031 * r, 0.047 * r),
                (0.025 * s, 0.057 * r),
                (lower * 0.29, 0.056 * r),
                (lower * 0.43, 0.051 * r),
                (lower * 0.66, 0.040 * r),
                (lower * 0.86, 0.033 * r),
                (lower + 0.016, 0.031 * r),
            ],
            steps,
            natural,
            MAT,
            true,
        );
        art.lathe(
            elbow,
            v,
            &[
                (-0.028 * r, 0.064 * r),
                (-0.011 * r, 0.073 * r),
                (0.021 * r, 0.075 * r),
                (0.026 * r, 0.07 * r),
                (0.047 * r, 0.074 * r),
                (0.057 * r, 0.067 * r),
            ],
            steps,
            fabric * 0.82,
            MAT,
            true,
        );
        let length = if glove { 0.139 * s } else { 0.039 * s };
        let cuff = if glove {
            leather
        } else {
            leather.lerp(self.cloth, 0.35)
        };
        art.lathe(
            wrist,
            v,
            &[
                (-length, if glove { 0.060 * r } else { 0.041 * r }),
                (
                    -length + 0.005 * r,
                    if glove { 0.063 * r } else { 0.044 * r },
                ),
                (-0.018 * r, 0.041 * r),
                (-0.007 * r, 0.039 * r),
                (0.014 * r, 0.041 * r),
                (0.020 * r, 0.043 * r),
                (0.025 * r, 0.039 * r),
            ],
            steps,
            cuff,
            MAT,
            true,
        );
        if self.near {
            // Narrow woven braid on the rolled sleeve.
            art.hoop(
                elbow + v * 0.027 * r,
                v,
                0.071 * r,
                0.0036 * r,
                self.cloth * 0.42 + leather * 0.35,
                MAT,
            );
            art.hoop(elbow + v * 0.044 * r, v, 0.073 * r, 0.0024 * r, brass, MAT);
            art.hoop(wrist - v * 0.005 * r, v, 0.041 * r, 0.003 * r, brass, MAT);
            art.hoop(
                wrist + v * 0.017 * r,
                v,
                0.042 * r,
                0.002 * r,
                cuff * 1.37,
                MAT,
            );
        }
        let open =
            (welcome * if side > 0. { 1. } else { 0.22 }) * (1. - engage) * (1. - self.sleep);
        let mut axis = v
            .lerp(Z, open * 0.56)
            .lerp(-Y, 0.38 * (1. - open) * (1. - engage))
            .normalize_or(v);
        let inward = -X * side;
        let mut want = inward.lerp(Y, open).lerp(-Z, self.sleep);
        if let Some(g) = target {
            axis = axis.lerp(g.fingers, engage).normalize_or(g.fingers);
            want = want.lerp(g.palm, engage);
        }
        let across = want.cross(axis).normalize_or(Z * side);
        let palm_up = axis.cross(across).normalize_or(inward);
        let palm = wrist + axis * (0.052 * r);
        // Taper the palm from a round wrist to a shallow row of knuckles.
        let hand_start = art.m.vtx.len();
        art.lathe(
            wrist,
            axis,
            &[
                (-0.012 * r, 0.030 * r),
                (0.018 * r, 0.036 * r),
                (0.043 * r, 0.044 * r),
                (0.067 * r, 0.045 * r),
                (0.087 * r, 0.042 * r),
                (0.098 * r, 0.031 * r),
                ((if self.near { 0.102 } else { 0.137 }) * r, 0.015 * r),
            ],
            steps,
            skin,
            MAT,
            true,
        );
        for vertex in &mut art.m.vtx[hand_start..] {
            let p = Vec3::from(vertex.p) - wrist;
            let normal = Vec3::from(vertex.n);
            let squash = 0.48 * (p.dot(axis) / (0.067 * r)).clamp(0., 1.);
            vertex.p = (wrist + p - palm_up * (squash * p.dot(palm_up))).into();
            vertex.n = (normal + palm_up * normal.dot(palm_up) * squash / (1. - squash))
                .normalize_or(palm_up)
                .into();
        }
        if self.near {
            let hold = target.map_or(if self.role != 8 { work } else { 0. }, |g| g.curl * engage);
            for i in 0..4 {
                let t = 1.5 - i as f32;
                let spread = 0.024 + 0.089 * open;
                let along = (axis + across * (side * t * spread)).normalize();
                let base =
                    palm + axis * r * (0.031 - 0.003 * t * t) + across * (side * t * 0.020 * r);
                finger(
                    art.m,
                    base,
                    along,
                    palm_up,
                    r * [0.079, 0.087, 0.080, 0.067][i],
                    r * [0.011, 0.0111, 0.0105, 0.0094][i],
                    (0.77 + i as f32 * 0.151) * (1. - 0.83 * open) + hold * 1.26,
                    skin,
                );
            }
            let base = palm - axis * 0.022 * r + across * side * 0.024 * r + palm_up * 0.011 * r;
            let out =
                (axis * 0.61 + across * side * (0.58 + open * 0.19) + palm_up * 0.45).normalize();
            let curl = (axis * 0.8 - across * side * 0.63 + palm_up * 0.5).normalize();
            finger(
                art.m,
                base,
                out,
                curl,
                0.082 * r,
                0.016 * r,
                1.11 + hold * 0.74 - 0.36 * open,
                skin,
            );
        }
        // Use the same mattress compression and breathing as the chest.
        let scale = vec3(
            1. - self.sleep * 0.19,
            1. + self.sleep * (1.54 / h - 1.),
            1. - self.sleep * 0.6,
        );
        let to_world =
            |p: Vec3| self.origin + self.frame * (p * scale + Z * self.breath * self.sleep);
        for vertex in &mut art.m.vtx[start..] {
            vertex.p = to_world(Vec3::from(vertex.p)).into();
            let mut n = Vec3::from(vertex.n);
            if self.sleep > 0. {
                n = (n / scale).normalize_or(Y);
            }
            vertex.n = (self.frame * n).into();
        }
        to_world(palm + palm_up * 0.034 * r)
    }
}

// Continuous curved fingers with broader proximal knuckles, two creases
// and rounded pads. The palm frame follows the wrist during every gesture.
fn finger(
    m: &mut Mesh,
    base: Vec3,
    axis: Vec3,
    curl: Vec3,
    len: f32,
    r: f32,
    bend: f32,
    skin: Vec3,
) {
    let across = curl.cross(axis).normalize_or(X);
    let up = axis.cross(across).normalize_or(Y);
    let mut p = base;
    let mut last = 0.;
    let mut dir = axis;
    for (k, (distance, width, turn)) in [
        (0., 1.04, 0.09),
        (0.19, 1., 0.14),
        (0.38, 0.931, 0.23),
        (0.435, 0.986, 0.41),
        (0.51, 0.913, 0.59),
        (0.66, 0.843, 0.66),
        (0.715, 0.887, 0.8),
        (0.81, 0.823, 0.93),
        (0.89, 0.777, 1.),
        (0.953, 0.596, 1.),
        (0.991, 0.294, 1.),
        (1., 0., 1.),
    ]
    .into_iter()
    .enumerate()
    {
        let (sin, cos) = (bend * turn).sin_cos();
        let next = axis * cos + up * sin;
        p += (next + dir).normalize_or(next) * ((distance - last) * len);
        last = distance;
        dir = next;
        let forward = match k {
            9 => 0.51,
            10 => 0.84,
            11 => 1.,
            _ => 0.,
        };
        for i in 0..=8 {
            let (s, c) = (std::f32::consts::TAU * i as f32 / 8.).sin_cos();
            let radial = across * c + (up * cos - axis * sin) * s;
            let n = (radial * (1. - forward) + dir * forward).normalize_or(dir);
            let dye = if s > 0. && matches!(k, 3 | 6) {
                0.91
            } else {
                1.
            };
            let v = m.v(p + radial * (r * width), n, skin * dye, MAT, 1.);
            if k > 0 && i > 0 {
                m.quad(v - 10, v - 9, v, v - 1);
            }
        }
    }
}
