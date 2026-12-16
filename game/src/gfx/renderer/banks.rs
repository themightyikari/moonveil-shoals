//! Conservative clipping of the connected seafloor. Groups keep the source
//! index order. Static ray tracing sees the complete ocean at all times.
use super::{Globals, Scenery};
use glam::{Mat4, Vec3, Vec4};
use std::ops::Range;

struct Batch {
    indices: Range<u32>,
    mid: Vec3,
    extent: Vec3,
    dynamic: bool,
}
pub(super) struct Banks(Vec<Batch>);
impl Banks {
    pub(super) fn new(s: &Scenery) -> Self {
        // Keep each draw in its own coordinate system. The three swimmers
        // with local coordinates, the old wreck and schools use GPU transforms.
        let mut batches = Vec::new();
        for (k, ids) in s.idx.chunks(8192 * 3).enumerate() {
            let first = (k * 8192 * 3) as u32;
            let mut lo = Vec3::splat(f32::INFINITY);
            let mut hi = -lo;
            let mut dynamic = false;
            let mut sway = 0f32;
            for &index in ids {
                let v = &s.verts[index as usize];
                if v.col[3] >= 30. || v.col[3] == 8. || v.col[3] == 11. {
                    dynamic = true;
                    break;
                }
                let p = Vec3::from(v.pos);
                lo = lo.min(p);
                hi = hi.max(p);
                if v.col[3] != 0. {
                    sway = sway.max(v.sway[0].abs());
                }
            }
            if dynamic {
                lo = Vec3::ZERO;
                hi = Vec3::ZERO;
            }
            // Enough room for the complete sway cycle plus TAA jitter.
            batches.push(Batch {
                indices: first..first + ids.len() as u32,
                mid: (lo + hi) * 0.5,
                extent: (hi - lo) * 0.5 + Vec3::splat(0.75 + 2.5 * sway),
                dynamic,
            });
        }
        Self(batches)
    }
    pub(super) fn visible(&self, g: &Globals, light: bool) -> Visible {
        let vp = Mat4::from_cols_array_2d(if light { &g.light_vp } else { &g.view_proj });
        let w = vp.row(3);
        let planes = [
            w + vp.row(0),
            w - vp.row(0),
            w + vp.row(1),
            w - vp.row(1),
            vp.row(2),
            w - vp.row(2),
        ];
        self.collect(&planes, if light { None } else { Some(g.cam_pos[2]) })
    }
    fn collect(&self, planes: &[Vec4], eye_z: Option<f32>) -> Visible {
        let mut spans: Vec<Range<u32>> = Vec::with_capacity(64);
        for b in &self.0 {
            if !b.dynamic {
                // Only cull behind the final water-colour transition.
                if eye_z.is_some_and(|z| (z - b.mid.z).abs() > b.extent.z + 63.) {
                    continue;
                }
                if planes
                    .iter()
                    .any(|p| p.dot(b.mid.extend(1.)) + p.truncate().abs().dot(b.extent) < 0.)
                {
                    continue;
                }
            }
            if let Some(tail) = spans.last_mut() {
                if tail.end == b.indices.start {
                    tail.end = b.indices.end;
                    continue;
                }
            }
            spans.push(b.indices.clone());
        }
        Visible(spans)
    }
}

pub(super) struct Visible(Vec<Range<u32>>);
impl Visible {
    pub(super) fn draw(&self, pass: &mut wgpu::RenderPass<'_>, indices: Range<u32>) {
        let start = self.0.partition_point(|r| r.end <= indices.start);
        for r in &self.0[start..] {
            if r.start >= indices.end {
                break;
            }
            let cut = r.start.max(indices.start)..r.end.min(indices.end);
            if !cut.is_empty() {
                pass.draw_indexed(cut, 0, 0..1);
            }
        }
    }
}
#[test]
fn frustum_bounds_keep_both_sides_of_the_crossing() {
    use glam::vec3;
    let make = |i, p, animated| Batch {
        indices: i..i + 3,
        mid: p,
        extent: Vec3::splat(2.),
        dynamic: animated,
    };
    let chunks = Banks(vec![
        make(0, vec3(0., 1., -120.), false),
        make(3, vec3(0., 1., -142.), false),
        make(6, vec3(0., -1., -151.), false),
        make(9, vec3(0., 1., -209.), false),
        make(12, Vec3::ZERO, true),
    ]);
    let seen = chunks.collect(&[Vec4::new(0., 0., -1., -141.)], Some(-141.));
    assert_eq!(seen.0, vec![3..9, 12..15]);
    let shadows = chunks.collect(&[Vec4::new(0., 0., -1., -141.)], None);
    assert_eq!(shadows.0, vec![3..15]);
    let back = chunks.collect(&[Vec4::new(0., 0., 1., 141.)], Some(-141.));
    assert_eq!(back.0, vec![0..6, 12..15]);
}
