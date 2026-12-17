// The supplied Tomas workman was a rigid bent-arm mesh. This bind mesh
// straightens the elbows, remaps it to the movement rig and weights each
// point including the rolled cuffs. First person uses the same sleeves.
use super::*;
use glam::Quat;
use std::sync::OnceLock;

struct Vertex {
    p: Vec3,
    n: Vec3,
    color: Vec3,
    joints: [u8; 4],
    weights: [u8; 4],
    hand: bool,
}
struct Skin {
    vertices: Vec<Vertex>,
    faces: Vec<[u32; 3]>,
    arms: usize,
    arm_faces: usize,
}

fn skin() -> &'static Skin {
    static SKIN: OnceLock<Skin> = OnceLock::new();
    SKIN.get_or_init(|| {
        let bytes = crate::artwork::bytes(7);
        let count = u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
        let n = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
        let (verts, ids) = bytes[8..].split_at(count * 30);
        assert_eq!(ids.len(), n * 6);
        let mut vertices = Vec::with_capacity(count);
        let mut faces = Vec::with_capacity(n);
        let mut arms = 0;
        for v in verts.chunks_exact(30) {
            let p = |i: usize| f32::from_le_bytes(v[i..i + 4].try_into().unwrap());
            let normal =
                |i: usize| i16::from_le_bytes(v[i..i + 2].try_into().unwrap()) as f32 / 32766.;
            let color = vec3(v[18] as f32, v[19] as f32, v[20] as f32) / 255.;
            if matches!(v[29], 1 | 5) && arms == vertices.len() {
                arms += 1
            }
            vertices.push(Vertex {
                p: vec3(p(0), p(4), p(8)),
                n: vec3(normal(12), normal(14), normal(16)),
                color: color * color,
                joints: v[21..25].try_into().unwrap(),
                weights: v[25..29].try_into().unwrap(),
                hand: v[29] == 5,
            });
        }
        for tri in ids.chunks_exact(6) {
            let idx = |i| u16::from_le_bytes([tri[i], tri[i + 1]]) as u32;
            faces.push([idx(0), idx(2), idx(4)]);
        }
        let arm_faces = faces
            .iter()
            .take_while(|t| t.iter().all(|&i| i < arms as u32))
            .count();
        Skin {
            vertices,
            faces,
            arms,
            arm_faces,
        }
    })
}

pub(super) struct Pose([Frame; 17]);
fn bind(center: Vec3, axes: Mat3, rest: Vec3) -> Frame {
    Frame {
        center: center - axes * rest,
        axes,
    }
}
fn arc(a: Vec3, b: Vec3) -> Mat3 {
    Mat3::from_quat(Quat::from_rotation_arc(a, b))
}
impl Pose {
    pub(super) fn new(pelvis: Frame, chest: Frame, head: Frame) -> Self {
        let mut f = [chest; 17];
        f[0] = bind(pelvis.center, pelvis.axes, -Y * 0.01);
        f[1] = bind(
            pelvis.center.lerp(chest.center, 0.55),
            rotate_blend(pelvis.axes, chest.axes, 0.55),
            -Y * 0.005,
        );
        f[3] = bind(
            chest.pt(Y * 0.55),
            rotate_blend(chest.axes, head.axes, 0.26),
            Y * 0.55,
        );
        f[4] = bind(head.center, head.axes, vec3(0., 0.70, -0.026));
        Self(f)
    }
    pub(super) fn leg(
        &mut self,
        f: Frame,
        hip: Vec3,
        knee: Vec3,
        ankle: Vec3,
        side: f32,
        toe: f32,
        yaw: f32,
    ) {
        let i = if side < 0. { 5 } else { 11 };
        let x = side * 0.091;
        self.0[i] = bind(
            f.pt(hip),
            f.axes * arc(-Y, (knee - hip).normalize()),
            vec3(x, -0.01, -0.007),
        );
        self.0[i + 1] = bind(
            f.pt(knee),
            f.axes * arc(-Y, (ankle - knee).normalize()),
            vec3(x, -0.43, -0.007),
        );
        self.0[i + 2] = bind(
            f.pt(ankle),
            f.axes * Mat3::from_rotation_y(yaw) * Mat3::from_rotation_x(toe),
            vec3(x, -0.85, 0.045),
        );
    }
    pub(super) fn arm(&mut self, f: Frame, shoulder: Vec3, elbow: Vec3, palm: Vec3, side: f32) {
        let i = if side < 0. { 8 } else { 14 };
        let upper = (elbow - shoulder).normalize();
        let lower = (palm - elbow).normalize();
        // Transport the elbow frame into the wrist, even when the forearm
        // points back across the body. Independent arcs can flip 180 degrees.
        let a = arc(X * side, upper);
        let b = arc(upper, lower) * a;
        self.0[i] = bind(f.pt(shoulder), f.axes * a, vec3(side * 0.195, 0.467, 0.012));
        self.0[i + 1] = bind(f.pt(elbow), f.axes * b, vec3(side * 0.499, 0.467, 0.019));
        self.0[i + 2] = bind(f.pt(palm), f.axes * b, vec3(side * 0.84, 0.467, 0.01));
    }
    // Swing the knuckle axis into line with the handle so an extended
    // forearm can pronate without forcing the fingers through the blade.
    pub(super) fn grip(&mut self, socket: Frame, right: Vec3, amount: f32) {
        let palm = self.0[16];
        let z = -socket.axes.y_axis;
        let natural = palm.axes.x_axis;
        let normal = right.cross(z);
        let x = (normal + 0.77 * (natural - z * natural.dot(z)))
            .try_normalize()
            .unwrap_or(socket.axes.x_axis);
        let axis = Mat3::from_cols(x, z.cross(x), z);
        let hand = vec3(0.821, 0.436, 0.01);
        // Spread pronation through the forearm. Keep the elbow pinned and
        // the thumb on the guard end of the handle even on a backhand cut.
        let forearm = self.0[15];
        let twist = natural
            .dot(forearm.axes.z_axis.cross(z))
            .clamp(-1., 1.)
            .asin();
        let elbow = vec3(0.499, 0.467, 0.019);
        self.0[15] = bind(
            forearm.pt(elbow),
            forearm.axes * Mat3::from_rotation_x(twist * amount * 0.67),
            elbow,
        );
        self.0[16] = bind(
            palm.pt(hand).lerp(socket.center, amount),
            rotate_blend(palm.axes, axis, amount),
            hand,
        );
    }
    pub(super) fn draw(&self, m: &mut Mesh, holding: bool, first: bool, relax: f32) {
        let skin = skin();
        let start = m.vtx.len() as u32;
        let (verts, faces) = if first {
            (&skin.vertices[..skin.arms], &skin.faces[..skin.arm_faces])
        } else {
            (&skin.vertices[..], &skin.faces[..])
        };
        m.vtx.reserve(verts.len());
        m.idx.reserve(faces.len() * 3);
        let marked=crate::island::awakening::active();
        for v in verts {
            let (mut p, mut n) = (v.p, v.n);
            if v.hand && p.x.abs() > 0.81 {
                let grip = holding && p.x > 0.;
                let side = p.x.signum();
                let u = (p.x.abs() - if grip { 0.821 } else { 0.842 }).max(0.);
                let bend = if grip { 32.2 } else { relax * 11. };
                if bend > 0.01 {
                    let a = (u * bend).min(3.08);
                    let (s, c) = a.sin_cos();
                    let d = if grip {
                        // A flat inward bend pushes the fingertips through
                        // the tang. Keep a cylindrical bore for the grip.
                        let raw = p.y - 0.467;
                        let depth = raw.clamp(-0.009, 0.017);
                        p.y += (depth - raw) * ease(u / 0.02);
                        depth
                    } else {
                        0.
                    };
                    p.x += side * (s * (1. / bend + d) - u);
                    p.y -= (1. - c) * (1. / bend + d);
                    n = vec3(c * n.x + side * s * n.y, c * n.y - side * s * n.x, n.z);
                }
            }
            let mut point = Vec3::ZERO;
            let mut norm = Vec3::ZERO;
            for (&j, &w) in v.joints.iter().zip(&v.weights) {
                if w == 0 {
                    break;
                }
                let joint = self.0[j as usize];
                point += joint.pt(p) * (w as f32 / 255.);
                norm += (joint.axes * n) * (w as f32 / 255.);
            }
            if holding && v.p.x > 0.758 {
                let weight = ease((v.p.x - 0.758) / 0.055);
                point = point.lerp(self.0[16].pt(p), weight);
                norm = norm.lerp(self.0[16].axes * n, weight);
            }
            m.v(
                point,
                norm.try_normalize().unwrap_or(Y),
                if marked && (0.631..0.795).contains(&v.p.x.abs()) {
                    // Sample in bind space so the fork stays on the skin as
                    // the player rolls the forearm or closes a hand.
                    let trace=(v.p.z-0.013).abs()-0.45*(v.p.x.abs()-0.714).max(0.);
                    let ink=1.-ease((trace.abs()-0.006)/0.012);
                    v.color.lerp(vec3(0.1,0.75,0.62),ink)
                } else { v.color },
                COTTON,
                1.,
            );
        }
        for &[a, b, c] in faces {
            let [a, b, c] = [start + a, start + b, start + c];
            let p = |i: u32| Vec3::from_array(m.vtx[i as usize].p);
            let n = |i: u32| Vec3::from_array(m.vtx[i as usize].n);
            let face = (p(b) - p(a)).cross(p(c) - p(a));
            if face.length_squared() < 1e-17 {
                continue;
            }
            if face.dot(n(a) + n(b) + n(c)) < 0. {
                m.tri(a, c, b)
            } else {
                m.tri(a, b, c)
            }
        }
    }
}
#[cfg(test)]
pub(super) fn vertex_count() -> usize {
    skin().vertices.len()
}
#[cfg(test)]
mod stroke_tests {
    use super::*;
    #[test]
    fn bind_mesh_has_complete_palettes_and_nonempty_forearms() {
        let s = skin();
        assert!(s.arms > 0 && s.arm_faces > 0);
        assert!(s
            .vertices
            .iter()
            .all(|v| v.weights.iter().map(|&w| w as u16).sum::<u16>() == 255
                && v.joints.iter().all(|&j| j < 17)));
        assert!(s
            .faces
            .iter()
            .flatten()
            .all(|&i| (i as usize) < s.vertices.len()));
        assert!(s.vertices[..s.arms].iter().all(|v| v
            .joints
            .iter()
            .zip(v.weights)
            .all(|(&j, w)| w == 0 || matches!(j,2|8..=10|14..=16))));
    }

    #[test]
    fn shoulders_mirror_without_reversing_the_pull() {
        let mut worst = 0f32;
        let mut worst_tip = 0f32;
        let mut worst_side = 0f32;
        let mut worst_at = (0., 0.);
        let f = Frame {
            center: Vec3::ZERO,
            axes: Mat3::IDENTITY,
        };
        for speed in 0..=20 {
            let stroke = speed as f32 / 20.;
            let mut prev = None;
            for i in 0..=360 {
                let phase = i as f32 * TAU / 360.;
                let palm = swim_reach(phase, 1., stroke);
                let elbow = joint(Vec3::ZERO, palm, elbow_hint(1., 1., 0.), 0.315, 0.331);
                let mirror = vec3(-1., 1., 1.);
                let left = swim_reach(phase, -1., stroke);
                let left_elbow = joint(Vec3::ZERO, left, elbow_hint(-1., 1., 0.), 0.315, 0.331);
                assert!(palm.distance(left * mirror) < 1e-5);
                assert!(elbow.distance(left_elbow * mirror) < 1e-5);
                let mut pose = Pose::new(f, f, f);
                pose.arm(f, Vec3::ZERO, elbow, palm, 1.);
                let tip = pose.0[16].pt(vec3(0.985, 0.453, 0.01));
                worst_side = worst_side.min(tip.x);
                if let Some((e, t)) = prev {
                    worst = worst.max(elbow.distance(e));
                    if tip.distance(t) > worst_tip {
                        worst_tip = tip.distance(t);
                        worst_at = (stroke, phase);
                    }
                }
                prev = Some((elbow, tip));
            }
        }
        eprintln!("Max 1 degree elbow {worst}, fingertip {worst_tip} at {worst_at:?}. Most inward tip {worst_side}");
        assert!(worst < 0.015 && worst_tip < 0.025 && worst_side > -0.04);
        // Catch in front, pull down along -Z, push back, recover along +Z.
        for side in [-1., 1.] {
            assert!(swim_reach(0., side, 1.).y > 0.6);
            assert!(swim_reach(PI * 0.5, side, 1.).z < -0.4);
            assert!(swim_reach(PI, side, 1.).y < -0.5);
            assert!(swim_reach(PI * 1.5, side, 1.).z > 0.18);
        }
    }
}
