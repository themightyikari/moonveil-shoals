//! Conservative, current-frame visibility through rock openings.
//!
//! Project the actual opaque, LOD-invariant faces nearest the player. An
//! interior edge shared by two included triangles cancels out, leaving a
//! signed outline. The winding number of that outline proves coverage at
//! every cell centre. Discard every cell a boundary so much as touches,
//! including tiny holes, clip boundaries, depth cuts and silhouettes. The
//! proof then holds over the entire remaining cell, not just a sample ray.
//! Cache a mask only while its static patch and exact projection are unchanged.
//! No old camera position, previous depth texture or screen readback is used.
use super::{terrain, world};
#[cfg(test)]
mod checks;
use glam::{Mat4, Vec2, Vec3};
use std::{
    collections::HashMap,
    sync::{Arc, OnceLock},
    thread::JoinHandle,
};
const W: usize = 128;
const H: usize = 72;
const STRIDE: usize = W + 1;
const CLIP: f32 = 0.22;
const DEPTH: f32 = 24.;
const SLICES: usize = 3;
const XY: Vec2 = Vec2::new(W as f32 * 0.5, H as f32 * 0.5);

#[derive(Default)]
struct Patch {
    center: Vec3,
    vertices: Vec<Vec3>,
    faces: Vec<[u32; 3]>,
    edges: Vec<[u32; 4]>,
    projected: Vec<Vec3>,
    selected: Vec<u8>,
    rows: Vec<Cell>,
    last: Option<Arc<Mask>>,
}

impl Patch {
    fn nearby(eye: Vec3, spec: world::Spec) -> Self {
        let mut patch = Self {
            center: eye,
            ..Default::default()
        };
        let mut local = HashMap::new();
        terrain::opaque_near(eye, spec, |ids, p| {
            let mut face = [0; 3];
            for i in 0..3 {
                face[i] = *local.entry(ids[i]).or_insert_with(|| {
                    let j = patch.vertices.len() as u32;
                    patch.vertices.push(p[i]);
                    j
                });
            }
            patch.faces.push(face)
        });
        patch.keep_sheets();
        patch.link();
        patch
    }
    // A curtain of individually modelled stalactites has thousands of
    // silhouettes but can't make a good occluder. Drop those tiny isolated
    // meshes here only. They are still rendered against the intact vault.
    fn keep_sheets(&mut self) {
        let mut ids: Vec<_> = (0..self.vertices.len()).collect();
        let mut count = vec![1; ids.len()];
        fn root(ids: &mut [usize], mut i: usize) -> usize {
            while ids[i] != i {
                ids[i] = ids[ids[i]];
                i = ids[i];
            }
            i
        }
        for &[a, b, c] in &self.faces {
            for end in [b, c] {
                let mut x = root(&mut ids, a as usize);
                let mut y = root(&mut ids, end as usize);
                if x == y {
                    continue;
                }
                if count[x] < count[y] {
                    std::mem::swap(&mut x, &mut y);
                }
                count[x] = count[x] + count[y];
                ids[y] = x;
            }
        }
        let mut kept = 0;
        for k in 0..ids.len() {
            let i = root(&mut ids, k);
            ids[k] = i;
            if count[i] < 128 {
                continue;
            }
            self.vertices[kept] = self.vertices[k];
            kept += 1;
        }
        self.vertices.truncate(kept);
        let mut index = 0;
        for v in &mut ids {
            if count[*v] < 128 {
                *v = usize::MAX;
            } else {
                *v = index;
                index += 1;
            }
        }
        self.faces.retain_mut(|f| {
            if ids[f[0] as usize] == usize::MAX {
                return false;
            }
            *f = f.map(|v| ids[v as usize] as u32);
            true
        });
    }
    fn link(&mut self) {
        self.last = None;
        // Only opposite directions on precisely the same original mesh edge
        // cancel. A seam with duplicated vertices keeps its own boundary.
        let mut unmatched = HashMap::<[u32; 2], usize>::new();
        for (i, &[a, b, c]) in self.faces.iter().enumerate() {
            for (u, v) in [(a, b), (b, c), (c, a)] {
                if let Some(slot) = unmatched.remove(&[v, u]) {
                    self.edges[slot][3] = i as u32;
                } else {
                    let k = self.edges.len();
                    unmatched.insert([u, v], k);
                    self.edges.push([u, v, i as u32, self.faces.len() as u32]);
                }
            }
        }
        self.projected.resize(self.vertices.len(), Vec3::ZERO);
        self.selected.resize(self.faces.len() + 1, 0);
        self.rows.resize(W * H, Cell::default());
    }

    fn project(&mut self, vp: Mat4) -> Arc<Mask> {
        // A paused camera can still have animated fish, grass and waves.
        // Only the immutable rock sheets contribute to this outline. Check
        // the actual jittered VP (including lens and aspect), never a bin.
        if let Some(mask) = &self.last {
            if mask.vp == vp {
                return Arc::clone(mask);
            }
        }
        let mut mask = self.last.take().unwrap_or_else(|| {
            Arc::new(Mask {
                vp,
                counts: [[0; STRIDE * (H + 1)]; SLICES],
            })
        });
        for (p, screen) in self.vertices.iter().zip(&mut self.projected) {
            let q = vp * p.extend(1.);
            let v = XY + XY * q.truncate().truncate() / q.w.max(CLIP);
            *screen = v.extend(q.w);
        }
        for (tri, value) in self.faces.iter().zip(&mut self.selected) {
            let [a, b, c] = tri.map(|v| self.projected[v as usize]);
            let lo = a.min(b).min(c);
            let hi = a.max(b).max(c);
            // Omitting clipped faces only leaves a larger visible opening.
            // Farther layers fill otherwise uncertain cells on a depth cut.
            *value = if lo.z < CLIP
                || hi.z > DEPTH
                || lo.x > W as f32 + 1.
                || lo.y > H as f32 + 1.
                || hi.x < -1.
                || hi.y < -1.
                || (b - a).truncate().perp_dot((c - a).truncate()) < 1e-5
            {
                0
            } else if hi.z <= 7. {
                7
            } else if hi.z <= 14. {
                6
            } else {
                4
            };
        }
        self.rows.fill(Cell::default());
        for &[u, v, i, j] in &self.edges {
            let a = self.selected[i as usize];
            let b = self.selected[j as usize];
            if a == b {
                continue;
            }
            let p = self.projected[u as usize].truncate();
            let q = self.projected[v as usize].truncate();
            // Slices are nested, so the nonempty directional difference
            // always has one sign even where it spans multiple layers.
            if a > b {
                outline(&mut self.rows, p, q, a ^ b);
            } else {
                outline(&mut self.rows, q, p, a ^ b);
            }
        }
        let dest = Arc::make_mut(&mut mask);
        dest.vp = vp;
        // finish writes every non-border entry. The unused first row
        // and column in each summed-area table always remain zero.
        dest.finish(&self.rows);
        self.last = Some(Arc::clone(&mask));
        mask
    }
}

#[derive(Clone, Copy, Default)]
struct Cell {
    wind: [i32; SLICES],
    boundary: u8,
}

fn outline(cells: &mut [Cell], a: Vec2, b: Vec2, layers: u8) {
    const PAD: f32 = 0.025;
    let (a, b, dir) = if a.y <= b.y { (a, b, 1) } else { (b, a, -1) };
    if a.y > H as f32 + PAD || b.y < -PAD || a.x.min(b.x) > W as f32 + PAD {
        return;
    }
    let y0 = (a.y - PAD).floor().max(0.) as usize;
    let y1 = ((b.y + PAD).floor() as usize).min(H - 1);
    let dy = b.y - a.y;
    let at = |y: f32| a.x + (b.x - a.x) * ((y - a.y) / dy).clamp(0., 1.);
    for y in y0..=y1 {
        let row = &mut cells[y * W..(y + 1) * W];
        let center = y as f32 + 0.5;
        if a.y <= center && b.y > center {
            let x = (at(center) - 0.5).ceil().max(0.) as usize;
            if x < W {
                for s in 0..SLICES {
                    if layers & (1 << s) != 0 {
                        row[x].wind[s] += dir;
                    }
                }
            }
        }
        let (x0, x1) = if dy <= 0.0001 {
            (a.x, b.x)
        } else {
            (at(y as f32 - PAD), at(y as f32 + 1. + PAD))
        };
        let start = ((x0.min(x1) - PAD).floor().max(0.) as usize).min(W);
        let end = (((x0.max(x1) + PAD).floor() + 1.).max(0.) as usize).min(W);
        for cell in &mut row[start..end] {
            cell.boundary |= layers;
        }
    }
}

#[derive(Clone)]
pub(super) struct Mask {
    vp: Mat4,
    counts: [[u16; STRIDE * (H + 1)]; SLICES],
}
impl Mask {
    fn finish(&mut self, cells: &[Cell]) {
        // Integral image lets even an island-wide AABB test take four reads.
        for y in 0..H {
            let mut sum = [0u16; SLICES];
            let mut winding = [0i32; SLICES];
            for x in 0..W {
                let c = cells[y * W + x];
                let mut solid = false;
                for s in 0..SLICES {
                    winding[s] += c.wind[s];
                    solid |= winding[s] != 0 && c.boundary & (1 << s) == 0;
                    sum[s] += u16::from(solid);
                    self.counts[s][(y + 1) * STRIDE + x + 1] =
                        self.counts[s][y * STRIDE + x + 1] + sum[s];
                }
            }
        }
    }
    pub(super) fn covered(&self) -> u16 {
        self.counts[SLICES - 1][STRIDE * (H + 1) - 1]
    }
    pub(super) fn hidden(&self, lo: Vec3, hi: Vec3) -> bool {
        let center = (lo + hi) * 0.5;
        let extent = (hi - lo) * 0.5;
        let c = self.vp * center.extend(1.);
        let bound = self.vp.x_axis.abs() * extent.x
            + self.vp.y_axis.abs() * extent.y
            + self.vp.z_axis.abs() * extent.z;
        // Protect every occluder itself, the near plane, thin moving foliage
        // and any geometry crossing from a distant batch into the vault.
        let z = c.w - bound.w;
        if z <= 8. || !z.is_finite() {
            return false;
        }
        // Perspective extrema of a box in front of the eye are attained at
        // its corners. Independent x/z extrema would span real openings
        // which none of the geometry in an oblique sector could reach.
        let offset = self.vp.x_axis * extent.x;
        let up = self.vp.y_axis * extent.y;
        let side = self.vp.z_axis * extent.z;
        let mut lower = Vec2::splat(f32::INFINITY);
        let mut upper = -lower;
        for ab in [c - offset, c + offset] {
            for p in [
                ab - up - side,
                ab - up + side,
                ab + up - side,
                ab + up + side,
            ] {
                let v = p.truncate().truncate() * (1. / p.w);
                lower = lower.min(v);
                upper = upper.max(v);
            }
        }
        let min = XY + XY * lower - Vec2::splat(0.19);
        let max = XY + XY * upper + Vec2::splat(0.19);
        let x0 = (min.x.floor() as usize).min(W);
        let x1 = (max.x.ceil() as usize).min(W);
        let y0 = (min.y.floor() as usize).min(H);
        let y1 = (max.y.ceil() as usize).min(H);
        if x1 <= x0 || y1 <= y0 {
            return false;
        }
        let s = if z > DEPTH + 1. {
            2
        } else if z > 15. {
            1
        } else {
            0
        };
        let ix = |x, y| usize::from(self.counts[s][y * STRIDE + x]);
        ix(x1, y1) + ix(x0, y0) == ix(x0, y1) + ix(x1, y0) + (x1 - x0) * (y1 - y0)
    }
}

#[derive(Default)]
pub(super) struct Cache {
    spec: Option<world::Spec>,
    patch: Option<Patch>,
    work: Option<JoinHandle<Patch>>,
    pub(super) bypass: bool,
}
impl Cache {
    pub(super) fn enabled(&self) -> bool {
        static OFF: OnceLock<bool> = OnceLock::new();
        !self.bypass
            && !*OFF.get_or_init(|| std::env::args().any(|a| a == "--no-occlusion"))
            && world::active().generator >= 11
    }
    pub(super) fn prepare(&mut self, eye: Vec3, vp: [[f32; 4]; 4]) -> Option<Arc<Mask>> {
        let spec = world::active();
        if self.spec != Some(spec) {
            self.work = None;
            self.patch = None;
            self.spec = Some(spec);
        }
        if (!self.bypass && !self.enabled())
            || spec.generator < 11
            || eye.x.abs().max(eye.z.abs()) > 277.
        {
            return None;
        }
        if self.work.as_ref().is_some_and(|w| w.is_finished()) {
            self.patch = self.work.take().and_then(|w| w.join().ok());
        }
        let dist = self
            .patch
            .as_ref()
            .map_or(f32::INFINITY, |p| p.center.distance_squared(eye));
        if dist > 8. * 8. && self.work.is_none() {
            self.work = std::thread::Builder::new()
                .name("cave visibility".into())
                .spawn(move || Patch::nearby(eye, spec))
                .ok();
        }
        // Fall back to ordinary visibility while streaming, after a teleport
        // or if no usable patch exists. Keep warming even for A/B captures.
        if self.bypass || dist > 16. * 16. {
            return None;
        }
        let patch = self.patch.as_mut()?;
        if patch.faces.is_empty() {
            return None;
        }
        let mask = patch.project(Mat4::from_cols_array_2d(&vp));
        (mask.covered() != 0).then_some(mask)
    }
}
