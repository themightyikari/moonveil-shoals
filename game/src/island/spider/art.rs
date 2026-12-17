//! Bind pose and texture samples are from the user's local
//! Creatures_And_Bosses_Part1/creature_venomfang_spider.glb. Its eight
//! legs were separated at the coxae by connected components before LOD.
//! Each LOD keeps a common skin, eye placement, and alternating gait.
use super::*;
mod silk;
use std::sync::OnceLock;
const BLACK: f32 = 20.25;
const EYES: f32 = 110.;
const X: Vec3 = Vec3::X;
const Z: Vec3 = Vec3::Z;

struct Node {
    p: Vec3,
    n: Vec3,
    color: Vec3,
    leg: usize,
    drive: f32,
    joint: f32,
    glow: f32,
    palp: f32,
}
struct Form {
    points: Vec<Node>,
    ix: Vec<u16>,
}
static SHELL: OnceLock<[Form; 3]> = OnceLock::new();
fn forms() -> &'static [Form; 3] {
    SHELL.get_or_init(|| {
        let mut data = &crate::artwork::bytes(38)[..];
        std::array::from_fn(|_| {
            let n = u32::from_le_bytes(data[..4].try_into().unwrap()) as usize;
            let count = u32::from_le_bytes(data[4..8].try_into().unwrap()) as usize;
            let points = data[8..8 + 14 * n]
                .chunks_exact(14)
                .map(|b| {
                    let coord = |i: usize| i16::from_le_bytes([b[i], b[i + 1]]) as f32 / 20000.;
                    let p = vec3(coord(0), coord(2), coord(4));
                    let n = vec3(b[6] as i8 as f32, b[7] as i8 as f32, b[8] as i8 as f32)
                        .normalize_or(Y);
                    let rgb = vec3(b[9] as f32, b[10] as f32, b[11] as f32) / 255.;
                    let color = rgb * rgb * 0.88 + rgb * 0.15;
                    let leg = b[12] as usize;
                    let joint = if leg == 0 {
                        0.
                    } else {
                        // The front left tarsus curves back under the head.
                        // Keep the whole foot on its leg's gait, even inboard.
                        ease((p.x.abs() - 0.35) / 0.24).max(ease((0.76 - p.y) / 0.36))
                    };
                    let drive = joint * (0.24 + 0.76 * ease((1.05 - p.y) / 0.93));
                    let palp = if leg == 0 {
                        ease((p.z - 0.36) * 5.) * ease((0.86 - p.y) * 6.)
                    } else {
                        0.
                    };
                    Node {
                        p,
                        n,
                        color,
                        leg,
                        joint,
                        drive,
                        glow: b[13] as f32 / 255.,
                        palp,
                    }
                })
                .collect();
            data = &data[8 + 14 * n..];
            let ix = data[..2 * count]
                .chunks_exact(2)
                .map(|b| u16::from_le_bytes([b[0], b[1]]))
                .collect();
            data = &data[2 * count..];
            Form { points, ix }
        })
    })
}

fn bead(m: &mut Mesh, p: Vec3, axes: Mat3, size: Vec3, tint: Vec3, kind: f32) {
    let base = m.vtx.len() as u32;
    for sign in [-1., 1.] {
        let n = axes.y_axis * sign;
        m.v(p + n * size.y, n, tint, kind, 1.);
    }
    for i in 1..5 {
        let (y, r) = (i as f32 * (PI / 5.) - PI * 0.5).sin_cos();
        for j in 0..10 {
            let (s, c) = (TAU * j as f32 / 10.).sin_cos();
            let d = vec3(s * r, y, c * r);
            m.v(
                p + axes * (d * size),
                axes * (d / size).normalize(),
                tint,
                kind,
                1.,
            );
        }
        for j in 0..10 {
            let a = base + 2 + (i - 1) * 10 + j;
            let b = base + 2 + (i - 1) * 10 + (j + 1) % 10;
            if i == 1 {
                m.tri(base, b, a);
            }
            if i == 4 {
                m.tri(a, b, base + 1)
            } else {
                m.quad(a, b, b + 10, a + 10);
            }
        }
    }
}

impl Hunter {
    pub(super) fn stride_length(&self) -> f32 {
        0.78 + 0.143 * self.speed.min(4.5)
    }

    fn pose(&self, m: &mut Mesh, tier: usize) {
        let form = &forms()[tier];
        let side = self.up.cross(heading(self.yaw)).normalize_or(X);
        let axes = Mat3::from_cols(side, self.up, side.cross(self.up));
        let scale = self.scale;
        let t = self.age;
        let attack = self.plan.attack;
        let sweep = attack == Attack::Sweep;
        let bound = attack == Attack::Bound;
        let (charge, action, settle) = match self.mode {
            Mode::Rear => (ease((1. - self.left / attack.windup()) * 1.9), 0., 0.),
            Mode::Pounce => (1., 1. - self.left / attack.duration(), 0.),
            Mode::Breathe => (0., 1., 1. - self.left / attack.recovery(self.spent)),
            _ => (0., 0., 1.),
        };
        let crouch = if self.mode == Mode::Breathe {
            ease(settle * 8.) * (1. - ease(settle * 1.22))
        } else {
            0.
        };
        let raise = charge * (1. - ease(action * 2.33));
        let lean = if sweep {
            self.plan.side * charge * (1. - 2. * ease(action)) * ease((1. - action) * 4.)
        } else {
            0.
        };
        let dying = if self.mode == Mode::Fold {
            1.5 - self.left
        } else {
            0.
        };
        let fold = if self.mode == Mode::Fold {
            ease((dying - 0.11) * 1.86)
        } else {
            0.
        };
        let melt = if self.mode == Mode::Fold {
            ease((0.42 - self.left) * 2.4)
        } else {
            0.
        };
        let speed = ease(self.speed / 0.46) * (1. - ease(dying * 7.))
            * (1. - charge);
        let punch = if self.mode == Mode::Pounce {
            (PI * action).sin().max(0.)
        } else {
            0.
        };
        let breath = (3.1 * t).sin() * 0.012 * (1. - fold);
        let held = if self.mode == Mode::Stagger {
            ease(self.left * 4.3)
        } else {
            0.
        };
        let recoil = ease((0.28 - self.hurt) / 0.064)
            * (ease(self.hurt / 0.21)
                * if self.mode == Mode::Stagger {
                    0.81
                } else {
                    0.65
                }
                + held * 0.32);
        let side_hit = (self.p - self.last).dot(side).clamp(-1., 1.);
        let lift = if sweep {
            0.053
        } else if bound {
            -0.167
        } else {
            0.148
        };
        let bounce = breath + 0.025 * speed * (2. * self.gait).sin() + lift * raise
            - 0.19 * crouch
            - 0.11 * recoil;
        let arch = if sweep {
            0.13
        } else if bound {
            0.23
        } else {
            0.40
        };
        let pitch = Mat3::from_rotation_y(lean * 0.32 + 0.19 * side_hit * recoil)
            * Mat3::from_rotation_x(0.16 * crouch + 0.17 * punch - arch * raise + 0.19 * recoil)
            * Mat3::from_rotation_z(
                0.21 * recoil
                    + 0.041 * speed * self.gait.sin()
                    + lean * 0.29
                    + fold * self.plan.side * 0.66,
            );
        let pivot = Y * 0.89;
        let peak = if sweep {
            0.02
        } else if bound {
            0.57
        } else {
            0.34
        };
        let root = self.p + Y * (scale * punch * peak);
        let offset = pivot + Y * bounce + X * (0.14 * side_hit * recoil)
            - Z * (0.16 * recoil + if bound { 0.18 * raise } else { 0.064 * raise });
        let body = |p: Vec3| offset + pitch * (p - pivot);
        let flash = ease(self.hurt / 0.28);
        let venom = if self.mode == Mode::Rear {
            (1. - self.left / attack.windup()).sqrt()
        } else if self.mode == Mode::Pounce {
            1. - ease((action - 0.55) * 2.22)
        } else {
            0.
        };
        let signal = match attack {
            Attack::Bite => vec3(1.45, 0.44, 0.021),
            Attack::Sweep => vec3(1.58, 0.045, 0.055),
            Attack::Bound => vec3(0.67, 0.18, 1.64),
        };
        let glow = vec3(0.13, 0.94, 0.28).lerp(signal, venom) * (1. - fold);
        let contact = if bound { 0.48 } else { 0.22 };
        let bite = if self.mode == Mode::Pounce && !sweep {
            ease(action / contact) * (1. - ease((action - contact) / 0.38))
        } else { 0. };
        let pinch = (0.128 * raise - 0.061 * bite + 0.025 * (t * 4.6).sin()) * (1. - fold);
        // Opposite legs are half a stride out of phase. The support group
        // straightens on the rear and flexes under the abdomen in recovery.
        let strides: [(Vec3, Vec3); 9] = std::array::from_fn(|i| {
            if i == 0 {
                return (Vec3::ZERO, Vec3::ZERO);
            }
            let sign = if i <= 4 { -1. } else { 1. };
            let leg = (i - 1) % 4;
            let phase = self.gait + leg as f32 * (PI + 0.24) + if i > 4 { PI } else { 0. };
            let (along, clearance) = crate::island::garrison::stride::footfall(phase, 0.58);
            let swing = if leg == 0 {
                1.
            } else if leg == 1 {
                0.48
            } else {
                0.
            };
            // Walking backwards or sideways must redirect the foot's push
            // and return, instead of running uphill while sliding sideways.
            let stride = (vec3(sign * 0.052, 0.29, 0.) * clearance
                + self.plan.stride * self.stride_length() * along)
                * speed;
            let warning = if sweep {
                let lead = sign == self.plan.side;
                if lead && leg == 0 && charge > 0. {
                    // Send the tip from its bind position along the very arc
                    // used by the swept contact test in tactics.rs.
                    let rest = if sign < 0. {
                        vec3(-0.39, 0., 0.804)
                    } else {
                        vec3(0.53, 0., 0.899)
                    };
                    let angle = if self.mode == Mode::Rear {
                        sign * 0.98
                    } else {
                        self.sweep_angle()
                    };
                    let goal = heading(angle) * ((1.26 + 0.29 * punch) / scale)
                        + Y * (1.0 - 0.52 * ease(action * 2.2));
                    (goal - rest) * charge * (1. - ease((action - 0.75) * 4.))
                } else {
                    vec3(sign * 0.11, 0.09, 0.08) * raise * swing
                }
            } else if bound {
                vec3(sign * 0.16, 0.24 * swing, -0.18 - 0.12 * swing) * raise
            } else {
                vec3(sign * 0.145, 0.89, 0.215) * raise * swing
            };
            let leap = if sweep {
                Vec3::ZERO
            } else {
                vec3(-0.082 * sign, 0.32, 0.63 * swing - 0.24) * punch
            };
            // The legs nearest the wound lose their footing first. A short
            // reflex kick gives way to an inward curl under the abdomen.
            let delay = 0.054 * leg as f32 + if sign == self.plan.side { 0. } else { 0.085 };
            let curl = ease((dying - 0.064 - delay) / 0.41);
            let twitch = (PI * ease((dying - delay) / 0.27)).sin();
            let tuck = vec3(-sign * 0.44, 0.46, if leg < 2 { -0.32 } else { 0.30 }) * curl
                + vec3(0.135 * sign, 0.31, 0.091) * twitch;
            let knee = vec3(
                sign * (0.062 * clearance * speed + 0.13 * crouch - 0.087 * fold),
                (0.19 * speed * clearance + 0.28 * raise * swing) - 0.22 * curl + 0.18 * twitch,
                -0.19 * along * speed,
            );
            (stride + warning + leap + tuck, knee)
        });
        let start = m.vtx.len() as u32;
        m.vtx.reserve(form.points.len());
        let shift = if self.cave {
            vec3(0.87, 1.03, 1.20)
        } else {
            vec3(1.1, 1., 0.89)
        };
        for v in &form.points {
            let (step, knee) = strides[v.leg];
            let mut p =
                body(v.p).lerp(v.p, v.drive) + knee * v.joint * (1. - v.drive) + step * v.drive;
            p += vec3(v.p.x.signum() * pinch, -0.48 * pinch - 0.073 * bite,
                0.83 * pinch + 0.192 * bite) * v.palp;
            p.y = p.y.max(0.001) * (1. - 0.7 * fold);
            let n = axes * (pitch * v.n).lerp(v.n, v.drive).normalize_or(Y);
            let color =
                shift * v.color + glow * v.glow * (0.48 + 0.12 * (t * 4.4).sin() + venom * 1.73);
            let color = color.lerp(vec3(1., 0.19, 0.04), flash * 0.56) * (1. - 0.68 * fold);
            m.v(root + axes * p * scale, n, color, BLACK, 0.96);
        }
        m.idx.extend(form.ix.iter().map(|&j| start + j as u32));
        if fold < 0.22 && tier <= 1 {
            for side in [-1., 1.] {
                let eye = body(vec3(side * 0.15, 0.966, 0.446));
                let origin = root + axes * eye.with_y(eye.y * (1. - 0.7 * fold)) * scale;
                let tilt = axes * pitch * Mat3::from_rotation_y(side * 0.35);
                let pupil = scale * (0.95 + raise * 0.35);
                bead(
                    m,
                    origin,
                    tilt,
                    vec3(0.049, 0.056, 0.036) * pupil,
                    glow * (1.25 + venom * 0.61),
                    EYES,
                );
                bead(
                    m,
                    origin + tilt.z_axis * 0.033 * pupil,
                    tilt,
                    vec3(0.009, 0.033, 0.006) * pupil,
                    vec3(0.009, 0.018, 0.011),
                    BLACK,
                );
                bead(
                    m,
                    origin + tilt * vec3(-0.012, 0.014, 0.035) * pupil,
                    tilt,
                    Vec3::splat(pupil * 0.008),
                    Vec3::splat(1.9),
                    EYES,
                );
            }
        }
        if self.mode == Mode::Fold {
            let body = &mut m.vtx[start as usize..];
            let low = body.iter().map(|v| (Vec3::from(v.p) - self.p).dot(self.up))
                .fold(f32::INFINITY, f32::min);
            let shift = self.up * (low + scale * 0.52 * melt);
            for v in body {
                v.p = (Vec3::from(v.p) - shift).to_array();
            }
        }
    }
}

fn bundle(m: &mut Mesh, p: Vec3, t: f32) {
    let o = p + Y * (0.23 + 0.032 * t.sin());
    let tilt = Mat3::from_rotation_y(0.39 * t) * Mat3::from_rotation_z(-0.3);
    let silk = vec3(0.83, 0.77, 0.58);
    bead(m, o, tilt, vec3(0.205, 0.127, 0.12), silk, BLACK);
    for i in -3..=3 {
        let x = i as f32 * 0.047;
        let r = 0.13 * (1. - x * x * 22.).sqrt();
        bead(
            m,
            o + tilt.x_axis * x,
            tilt,
            vec3(0.021, r, r),
            silk * 1.14,
            BLACK,
        );
    }
    let blue = vec3(0.046, 0.095, 0.123);
    for side in [-1., 1.] {
        let shell = tilt * Mat3::from_rotation_z(0.94 * side);
        bead(
            m,
            o + shell.x_axis * 0.055 * side + shell.z_axis * 0.092,
            shell,
            vec3(0.111, 0.079, 0.054),
            blue,
            106.,
        );
        bead(
            m,
            o + shell.x_axis * 0.057 * side + shell.z_axis * 0.137,
            shell,
            vec3(0.015, 0.038, 0.016),
            vec3(0.46, 1.12, 0.21),
            EYES,
        );
    }
}

pub(super) fn draw(web: &Web, m: &mut Mesh, c: Camera) {
    silk::draw(web, m, c);
    let dir = c.dir();
    for hunter in &web.hunters {
        let q = hunter.center() - c.eye;
        let range = q.length_squared();
        if range > 40. * 40. || q.dot(dir) < -1.9 {
            continue;
        }
        let level = if range < 6.8 * 6.8 {
            0
        } else if range < 15. * 15. {
            1
        } else {
            2
        };
        hunter.pose(m, level);
    }
    for p in web.drops.values() {
        let d = *p - c.eye;
        if d.dot(dir) > -0.6 && d.length_squared() < 22. * 22. {
            bundle(m, *p, c.t * 2.4)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_venomfang_forms_settle_on_the_bank_before_fading() {
        let up = vec3(0.12, 1., -0.29).normalize();
        for cave in [false, true] {
            let mut h = Hunter::new(ID, Vec3::ZERO, up, cave);
            h.enter(Mode::Fold, 0.68);
            for level in 0..3 {
                let mut shell = Mesh::default();
                h.pose(&mut shell, level);
                let low = shell.vtx.iter().map(|v| Vec3::from(v.p).dot(up))
                    .fold(f32::INFINITY, f32::min);
                assert!(low.abs() < 0.001);
            }
        }
    }
    #[test]
    fn venomfang_all_lods_articulate_and_render_valid_triangles() {
        let mut h = Hunter::new(ID, Vec3::ZERO, Y, false);
        h.yaw = 0.;
        h.speed = 2.;
        let mut prev = usize::MAX;
        for (tier, form) in forms().iter().enumerate() {
            assert!(form.ix.len() < prev);
            prev = form.ix.len();
            assert_eq!(form.ix.len() % 3, 0);
            assert!(form
                .ix
                .iter()
                .all(|&idx| (idx as usize) < form.points.len()));
            let mut gait = Mesh::default();
            let mut step = Mesh::default();
            h.enter(Mode::Stalk, 0.);
            h.gait = 0.;
            h.pose(&mut gait, tier);
            h.gait = PI;
            h.pose(&mut step, tier);
            for leg in 1..=8 {
                let foot = form
                    .points
                    .iter()
                    .filter(|v| v.leg == leg)
                    .min_by(|a, b| a.p.y.total_cmp(&b.p.y))
                    .unwrap();
                assert!(
                    foot.drive > 0.98,
                    "leg {leg} toe bound to torso on LOD {tier}"
                );
                let movement = form
                    .points
                    .iter()
                    .enumerate()
                    .filter(|(_, v)| v.leg == leg && v.p.y < 0.19)
                    .map(|(i, _)| Vec3::from(gait.vtx[i].p).distance(Vec3::from(step.vtx[i].p)))
                    .fold(0f32, f32::max);
                assert!(movement > 0.15, "leg {leg} frozen on LOD {tier}");
            }
            for mode in [
                Mode::Rear,
                Mode::Pounce,
                Mode::Breathe,
                Mode::Stagger,
                Mode::Fold,
            ] {
                let mut mesh = Mesh::default();
                h.enter(mode, 0.21);
                h.pose(&mut mesh, tier);
                assert!(mesh.vtx.iter().all(|v| Vec3::from(v.p).is_finite()
                    && Vec3::from(v.n).length() > 0.89
                    && Vec3::from(v.col).is_finite()));
                assert!(mesh.idx.iter().all(|&idx| (idx as usize) < mesh.vtx.len()));
            }
        }
    }
}
