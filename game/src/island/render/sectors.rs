//! Bin static triangles once, on load. A batch bound encloses the full
//! sweep of fins, blades, bubbles and circular fish courses.
use super::*;
pub(super) struct Batch {
    range: std::ops::Range<u32>,
    lo: Vec3,
    hi: Vec3,
}
pub(super) struct View {
    cam: Camera,
    planes: [Vec3; 5],
}
impl View {
    pub(super) fn new(cam: Camera, w: u32, h: u32) -> Self {
        let d = cam.dir();
        let side = d.cross(Vec3::Y).normalize_or_zero();
        let up = side.cross(d);
        let v = d * (cam.fov.to_radians() * 0.5).tan();
        let u = v * (w as f32 / h as f32);
        Self {
            cam,
            planes: [d, u + side, u - side, v + up, v - up],
        }
    }
    pub(super) fn sees(&self, lo: Vec3, hi: Vec3) -> bool {
        let c = (lo + hi) * 0.5 - self.cam.eye;
        let r = (hi - lo) * 0.5;
        // The fog integral only saturates if the entire path is submerged.
        // Keep above-water islets at full horizon distance.
        if self.cam.eye.y < -0.7
            && hi.y < -0.65
            && (c.abs() - r).max(Vec3::ZERO).length_squared() > 202. * 202.
        {
            return false;
        }
        self.planes
            .iter()
            .all(|n| c.dot(*n) + r.dot(n.abs()) > -0.01)
    }
}
impl Draw {
    pub(super) fn resident(d: &wgpu::Device, m: &mut Mesh) -> Self {
        if world::active().generator < 4 {
            return Self::new(d, &m.vtx, &m.idx);
        }
        const STRIDE: usize = 24;
        let mut bins: Vec<Vec<u32>> = (0..STRIDE * STRIDE * 7).map(|_| vec![]).collect();
        let loc = |x: f32| ((x + 288.) / 24.).clamp(0., 23.) as usize;
        let keys: Vec<_> = m
            .vtx
            .iter()
            .map(|v| {
                let [x, y, z] = v.p;
                (loc(x) + STRIDE * (loc(z) + STRIDE * ((y + 128.) / 28.).clamp(0., 6.) as usize))
                    as u16
            })
            .collect();
        for tri in m.idx.chunks_exact(3) {
            bins[keys[tri[0] as usize] as usize].extend_from_slice(tri);
        }
        let mut batches = Vec::new();
        m.idx.clear();
        for indices in bins {
            if indices.is_empty() {
                continue;
            }
            let mut lo = Vec3::splat(f32::MAX);
            let mut hi = -lo;
            let from = m.idx.len() as u32;
            for &idx in &indices {
                let v = &m.vtx[idx as usize];
                let p = Vec3::from(v.p);
                lo = lo.min(p);
                hi = hi.max(p);
                if v.mat == 10. {
                    let [x, z, _, len] = v.motion;
                    let q = vec3(x, p.y, z);
                    let r = (q - p).length() + len.abs() * 0.2 + 0.3;
                    let span = vec3(r, 0.3, r);
                    lo = lo.min(q - span);
                    hi = hi.max(q + span);
                } else if v.mat == 11. {
                    let end = p + vec3(v.motion[3], v.motion[2], 0.);
                    lo = lo.min(end);
                    hi = hi.max(end);
                }
            }
            m.idx.extend_from_slice(&indices);
            batches.push(Batch {
                range: from..m.idx.len() as u32,
                lo: lo - Vec3::splat(0.75),
                hi: hi + Vec3::splat(0.75),
            });
        }
        let mut g = Self::new(d, &m.vtx, &m.idx);
        g.batches = batches;
        g
    }
    pub(super) fn visible(&self, p: &mut wgpu::RenderPass<'_>, view: &View) {
        if self.batches.is_empty() {
            self.set(p);
            return;
        }
        p.set_vertex_buffer(0, self.vb.slice(..));
        p.set_index_buffer(self.ib.slice(..), wgpu::IndexFormat::Uint32);
        let mut run = 0..0;
        for batch in &self.batches {
            if view.sees(batch.lo, batch.hi) {
                if run.end != batch.range.start {
                    if !run.is_empty() {
                        p.draw_indexed(run, 0, 0..1);
                    }
                    run = batch.range.clone();
                } else {
                    run.end = batch.range.end;
                }
            }
        }
        if !run.is_empty() {
            p.draw_indexed(run, 0, 0..1);
        }
    }
}
