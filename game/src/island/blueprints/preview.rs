//! Large structures share the GPU preview buffer with whatever the player
//! has equipped. Limit uploads per plan, preserving every placed part.
//! The permanent structure always renders at its full authored resolution.
use super::*;

pub(super) struct Batch<'a> {
    out: &'a mut Mesh,
    piece: Mesh,
    indices: Vec<u32>,
    cells: Vec<u32>,
    budget: usize,
}
impl<'a> Batch<'a> {
    pub fn new(out: &'a mut Mesh, count: usize) -> Self {
        Self {
            out,
            piece: Mesh::default(),
            indices: Vec::new(),
            cells: Vec::new(),
            budget: 900_000 / count.max(1),
        }
    }
    pub fn piece(&mut self, draw: impl FnOnce(&mut Mesh)) {
        self.piece.vtx.clear();
        self.piece.idx.clear();
        draw(&mut self.piece);
        let src = &self.piece;
        if src.vtx.is_empty() || src.idx.is_empty() {
            return;
        }
        let base = self.out.vtx.len() as u32;
        if src.vtx.len() <= self.budget && src.idx.len() <= self.budget * 12 {
            self.out.vtx.extend_from_slice(&src.vtx);
            self.out.idx.extend(src.idx.iter().map(|&i| i + base));
            return;
        }
        // Cluster in object-local proportions so even thin panels retain both
        // faces. Preserve an actual vertex from each cell, never a box proxy.
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = Vec3::splat(f32::NEG_INFINITY);
        for v in &src.vtx {
            let p = Vec3::from_array(v.p);
            lo = lo.min(p);
            hi = hi.max(p);
        }
        let n = (self.budget as f32).cbrt().floor().max(2.) as usize;
        let scale = Vec3::splat((n - 1) as f32) / (hi - lo).max(Vec3::splat(0.0001));
        self.cells.clear();
        self.cells.resize(n * n * n, u32::MAX);
        self.indices.clear();
        for &v in &src.vtx {
            let [x, y, z] = ((Vec3::from_array(v.p) - lo) * scale)
                .round()
                .to_array()
                .map(|a| (a as usize).min(n - 1));
            let cell = &mut self.cells[x + n * (y + n * z)];
            if *cell == u32::MAX {
                *cell = self.out.vtx.len() as u32;
                self.out.vtx.push(v);
            }
            self.indices.push(*cell)
        }
        let first = self.out.idx.len();
        for f in src.idx.chunks_exact(3) {
            let a = self.indices[f[0] as usize];
            let b = self.indices[f[1] as usize];
            let c = self.indices[f[2] as usize];
            if a != b && b != c && a != c {
                self.out.tri(a, b, c)
            }
            if self.out.idx.len() - first >= self.budget * 12 {
                break;
            }
        }
    }
}
