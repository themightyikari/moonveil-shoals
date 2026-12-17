use super::*;
pub(super) const X: Vec3 = Vec3::X;
pub(super) const Y: Vec3 = Vec3::Y;
pub(super) const Z: Vec3 = Vec3::Z;
pub(super) const O: Vec3 = Vec3::ZERO;
pub(super) use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy)]
pub(super) struct Finish(Vec3, f32);
impl Finish {
    pub(super) fn lit(self, f: f32) -> Self {
        Self(self.0 * f, self.1)
    }
}
macro_rules! swatches{
    ($style:literal, $($name:ident $r:literal $g:literal $b:literal),*)=>{$(
        pub(super) const $name:Finish=Finish(Vec3::new($r,$g,$b),$style);
    )*};
}
swatches!(34., PINE 0.64 0.392 0.191, OAK 0.378 0.181 0.075, TEAK 0.48 0.217 0.087,
     ASH 0.217 0.131 0.093, JADE 0.08 0.364 0.293, BLUE 0.155 0.283 0.46, RED 0.565 0.13 0.068);
swatches!(35., CLOTH 0.93 0.832 0.615, RUSSET 0.681 0.221 0.12);
swatches!(35.25, REED 0.73 0.51 0.236);
swatches!(36., MARBLE 0.83 0.758 0.62, BASALT 0.245 0.264 0.30,
    STONE 0.573 0.526 0.448, MORTAR 0.32 0.298 0.249, SLATE 0.275 0.347 0.413);
swatches!(36.25, BRICK 0.685 0.283 0.151);
swatches!(37., IRON 0.20 0.203 0.218, STEEL 0.364 0.38 0.412);
swatches!(38., BRASS 0.85 0.531 0.185, COPPER 0.304 0.541 0.446);
swatches!(39., PLASTER 0.888 0.734 0.537);

pub(super) struct Yard<'a> {
    mesh: &'a mut Mesh,
    site: Site,
    seed: u64,
}
impl<'a> Yard<'a> {
    pub(super) fn new(mesh: &'a mut Mesh, site: Site) -> Self {
        // The same item keeps its grain during preview, rotation and placement.
        Self {
            mesh,
            site,
            seed: site.k as u64,
        }
    }
    fn dir(&self, p: Vec3) -> Vec3 {
        self.site.right() * p.x + Y * p.y + self.site.side() * p.z
    }
    pub(super) fn rand(&mut self) -> f32 {
        self.seed = super::super::world::mix(self.seed.wrapping_add(12641));
        (self.seed >> 40) as f32 / 16777216.
    }
    // Keep the existing shader's long grain aligned along the local axis of
    // every plank. Metal and mineral surfaces use world-space projection.
    pub(super) fn face<const N: usize>(
        &mut self,
        pts: [Vec3; N],
        f: Finish,
        axis: Vec3,
        phase: f32,
    ) {
        let n = (pts[1] - pts[0]).cross(pts[2] - pts[0]).normalize_or_zero();
        if n == O {
            return;
        }
        let cross = n.cross(axis).normalize_or_zero();
        let normal = self.dir(n);
        let i = self.mesh.vtx.len() as u32;
        for p in pts {
            let wp = self.site.p + self.dir(p);
            self.mesh.v(wp, normal, f.0, 4.25, 0.95);
            if (34.0..36.0).contains(&f.1) {
                self.mesh.motion([
                    f.1,
                    64. + phase + p.dot(axis),
                    phase * 0.41 + p.dot(cross),
                    phase,
                ]);
            } else {
                self.mesh.motion([f.1, 0., 0., 0.]);
            }
        }
        for j in 2..N as u32 {
            self.mesh.tri(i, i + j - 1, i + j)
        }
    }
    pub(super) fn panel(&mut self, pts: [Vec3; 4], f: Finish) {
        let phase = self.rand() * 13.;
        let first = self.mesh.vtx.len();
        self.face(pts, f, (pts[1] - pts[0]).normalize_or_zero(), phase);
        // A cedar shake already has its own silhouette and overlap. Use one
        // sample from the twelve-by-thirteen shingle sheet per top face,
        // with its grain running downhill and the original bevels visible.
        let shake = matches!(self.site.k, 505 | 512 | 515 | 522);
        if shake && f.1 == 34. && pts[1].x != pts[0].x && pts[1].y < pts[0].y {
            let tile = (phase * 10.) as u32;
            let row = 1 + tile % 12;
            let col = (tile / 12) as f32 + 0.5 * (row % 2) as f32;
            let uv = [(0.12,0.11), (0.12,0.95), (0.88,0.95), (0.88,0.11)];
            for (v, (u, w)) in self.mesh.vtx[first..].iter_mut().zip(uv) {
                v.motion = [34.25, 64. + (col + u) / 12., (row as f32 + w) / 13., phase];
            }
        }
    }
    // A polygonal cross section in counter-clockwise order looking toward
    // the stock's start. End grain gets its own planar coordinates.
    fn extrude<const N: usize>(&mut self, start: [Vec3; N], end: [Vec3; N], f: Finish) {
        let phase = self.rand() * 13.;
        let axis = (end[0] - start[0]).normalize_or_zero();
        for j in 0..N {
            let k = (j + 1) % N;
            self.face([start[j], start[k], end[k], end[j]], f, axis, phase);
        }
        let u = (start[1] - start[0]).normalize_or_zero();
        self.face(end, f, u, phase);
        let mut flip = start;
        flip.reverse();
        self.face(flip, f, u, phase);
    }
    pub(super) fn prism(&mut self, p: [Vec3; 4], delta: Vec3, f: Finish) {
        let mut q = p;
        if (q[1] - q[0]).cross(q[2] - q[0]).dot(delta) < 0. {
            q.reverse();
        }
        self.extrude(q, q.map(|v| v + delta), f);
    }
    // a and b are endpoints. u and v give both cross-section half extents.
    pub(super) fn stock(&mut self, a: Vec3, b: Vec3, u: Vec3, v: Vec3, cut: f32, f: Finish) {
        let v = if u.cross(v).dot(b - a) < 0. { -v } else { v };
        let f = f.lit(0.945 + self.rand() * 0.11);
        if cut > 0. {
            let du = u.normalize() * cut.min(u.length() * 0.8);
            let dv = v.normalize() * cut.min(v.length() * 0.8);
            let p = [
                u + v - dv,
                u + v - du,
                -u + v + du,
                -u + v - dv,
                -u - v + dv,
                -u - v + du,
                u - v - du,
                u - v + dv,
            ];
            self.extrude(p.map(|q| q + a), p.map(|q| q + b), f);
        } else {
            let p = [u + v, -u + v, -u - v, u - v];
            self.extrude(p.map(|q| q + a), p.map(|q| q + b), f);
        }
    }
    pub(super) fn block(&mut self, p: Vec3, size: Vec3, f: Finish) {
        let h = size * 0.5;
        let a = X * h.x;
        let b = Y * h.y;
        let c = Z * h.z;
        if h.x >= h.y.max(h.z) {
            self.stock(p - a, p + a, b, c, 0., f)
        } else if h.z > h.y {
            self.stock(p - c, p + c, a, b, 0., f)
        } else {
            self.stock(p - b, p + b, a, c, 0., f)
        }
    }
    pub(super) fn slab(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, f: Finish) {
        self.block(vec3(x, y, z), vec3(w, h, d), f)
    }
    pub(super) fn rail(&mut self, l: f32, r: f32, y: f32, z: f32, h: f32, d: f32, f: Finish) {
        self.stock(
            vec3(l, y, z),
            vec3(r, y, z),
            Y * (h * 0.5),
            Z * (d * 0.5),
            0.012,
            f,
        )
    }
    pub(super) fn post(&mut self, x: f32, z: f32, b: f32, t: f32, w: f32, d: f32, f: Finish) {
        self.stock(
            vec3(x, b, z),
            vec3(x, t, z),
            X * (w * 0.5),
            Z * (d * 0.5),
            0.014,
            f,
        )
    }
    pub(super) fn rod(&mut self, a: Vec3, b: Vec3, w: f32, f: Finish) {
        let axis = (b - a).normalize_or_zero();
        if axis == O {
            return;
        }
        let u = axis
            .cross(if axis.z.abs() > 0.94 { Y } else { Z })
            .normalize()
            * (w * 0.5);
        self.stock(a, b, u, axis.cross(u), if w > 0.07 { 0.009 } else { 0. }, f)
    }
    pub(super) fn rivet(&mut self, p: Vec3, r: f32, f: Finish) {
        self.boss(p, Z * p.z.signum(), r, f)
    }
    // The hidden shank sits inside the timber or plate. Only the domed
    // head needs vertices. Share the octagon's rim for rounded highlights.
    pub(super) fn boss(&mut self, p: Vec3, n: Vec3, r: f32, f: Finish) {
        let base = self.mesh.vtx.len() as u32;
        let axis = Y.cross(n);
        for i in 0..=8 {
            let (q, normal) = if i == 0 {
                (p + n * (r * 0.54), n)
            } else {
                let (s, c) = (i as f32 * TAU / 8.).sin_cos();
                let radial = c * axis + s * Y;
                (p + r * (radial - n * 0.32), (radial + n * 0.62).normalize())
            };
            self.mesh
                .v(self.site.p + self.dir(q), self.dir(normal), f.0, 4.25, 0.95);
            self.mesh.motion([f.1, 0., 0., 0.]);
            if i > 0 {
                self.mesh.tri(base, base + i, base + i % 8 + 1)
            }
        }
    }
    pub(super) fn circlet(&mut self, p: Vec3, r: f32, w: f32, n: usize, f: Finish) {
        let pt = |i: usize| {
            let (s, c) = (i as f32 * TAU / n as f32).sin_cos();
            p + vec3(c, s, 0.) * r
        };
        for i in 0..n {
            self.rod(pt(i), pt(i + 1), w, f)
        }
    }
    pub(super) fn lattice(&mut self, l: f32, r: f32, b: f32, t: f32, z: f32, step: f32, f: Finish) {
        // Clip both diagonals against the inner reveal of the sash.
        let mut off = step;
        while off < r - l + t - b - 0.025 {
            let dx0 = (off - (t - b)).max(0.);
            let dx1 = off.min(r - l);
            if dx1 - dx0 > 0.05 {
                for s in [1., -1.] {
                    let p = |u| {
                        vec3(
                            if s > 0. { l + u } else { r - u },
                            b + off - u,
                            z + s * 0.009,
                        )
                    };
                    self.rod(p(dx0), p(dx1), 0.024, f)
                }
            }
            off += step;
        }
    }
}
