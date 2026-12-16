use super::*;

// Retain only the small walkable part of the actual triangulation. This
// avoids resampling the procedural function, whose ridges can be steeper
// than the interpolated mesh between two samples.
const W: usize = 127;
const H: usize = 139;
const LEFT: usize = 124;
const TOP: usize = 256 + EXTRA;
#[derive(Clone)]
pub struct Ground {
    points: Vec<Vec3>,
    diag: Vec<bool>,
}
impl Bed {
    pub(in crate::scene::env) fn patch(self, mb: &Mb) -> Ground {
        let mut points = Vec::with_capacity(W * H);
        let mut diag = Vec::with_capacity(W * H);
        for row in TOP..TOP + H {
            for col in LEFT..LEFT + W {
                let i = self.vertex + row * COLS + col;
                points.push(Vec3::from(mb.verts[i].pos));
                diag.push(
                    mb.idx[self.index + 6 * (row * (COLS - 1) + col) + 2] as usize == i + COLS + 1,
                );
            }
        }
        Ground { points, diag }
    }
}
impl Ground {
    pub(in crate::scene::env) fn y(&self, x: f32, z: f32) -> f32 {
        let row = (self
            .points
            .chunks_exact(W)
            .position(|q| q[0].z >= z)
            .unwrap_or(H - 1))
        .saturating_sub(1);
        let col = self.points[row * W..row * W + W]
            .partition_point(|q| q.x < x)
            .saturating_sub(1);
        for j in row.saturating_sub(1)..=(row + 1).min(H - 2) {
            for i in col.saturating_sub(1)..=(col + 1).min(W - 2) {
                let a = j * W + i;
                let (b, c, d) = (a + 1, a + 1 + W, a + W);
                let indices = if self.diag[a] {
                    [[a, d, c], [a, c, b]]
                } else {
                    [[a, d, b], [b, d, c]]
                };
                for [l, m, n] in indices {
                    let p = self.points[l];
                    let u = self.points[m] - p;
                    let v = self.points[n] - p;
                    let t = Vec3::new(x, 0., z) - p;
                    let det = u.cross(v).y;
                    let w0 = t.cross(v).y / det;
                    let w1 = u.cross(t).y / det;
                    if w0.min(w1) >= -0.00002 && w0 + w1 <= 1.00002 {
                        return p.y + u.y * w0 + v.y * w1;
                    }
                }
            }
        }
        assert!(
            !cfg!(any(test, debug_assertions)),
            "toe outside contact surface {x} {z}"
        );
        floor_height(x, z)
    }
}
