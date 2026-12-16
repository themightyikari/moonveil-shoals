use super::*;
pub(super) fn rgb(c: u32) -> Vec3 {
    vec3((c >> 16) as f32, ((c >> 8) & 255) as f32, (c & 255) as f32) / 255.
}
pub(super) fn ray(a: f32) -> Vec3 {
    vec3(a.cos(), 0., a.sin())
}
pub(super) const HINGE: Vec3 = Vec3::new(0., 0.242, -0.304);
pub(super) struct Rig<'a> {
    pub mesh: &'a mut Mesh,
    p: Vec3,
    f: Mat3,
    s: f32,
    pub g: Rng,
    pub phase: f32,
    pub mat: f32,
    pub part: f32,
    pub wt: f32,
}
impl<'a> Rig<'a> {
    pub fn new(mesh: &'a mut Mesh, p: Vec3, f: Mat3, s: f32, key: u64) -> Self {
        let mut g = Rng::new(key);
        let phase = g.range(0., TAU);
        Self {
            mesh,
            p,
            f,
            s,
            g,
            phase,
            mat: 70.,
            part: 0.,
            wt: 0.,
        }
    }
    pub fn bind(&mut self, mat: f32, part: f32, wt: f32) {
        self.mat = mat;
        self.part = part;
        self.wt = wt;
    }
    pub fn point(&mut self, p: Vec3, n: Vec3, c: Vec3, w: f32) -> u32 {
        let q = self.p + self.f * p * self.s;
        let axis = self.f.x_axis;
        let a = if self.mat == 73. { axis.y } else { w };
        let k = self.mesh.v(
            q,
            self.f * n.try_normalize().unwrap_or(Y),
            skin_payload(c, p),
            self.mat,
            a,
        );
        if self.mat == 73. {
            let v = self.f * (p - HINGE) * self.s;
            self.mesh.motion([v.x, v.y, v.z, axis.z.atan2(axis.x)]);
        } else {
            self.mesh
                .motion([axis.z.atan2(axis.x), self.s, self.phase, self.part]);
        }
        k
    }
    pub fn join(&mut self, k: u32, width: u32) {
        self.mesh.quad(k - width - 1, k - width, k, k - 1);
    }
    pub fn ell(&mut self, p: Vec3, r: Vec3, c: Vec3, u: u32, v: u32) {
        self.ball(p, r, c, u, v, Mat3::IDENTITY)
    }
    pub fn ball(&mut self, p: Vec3, r: Vec3, c: Vec3, u: u32, v: u32, rot: Mat3) {
        for i in 0..=v {
            let b = (i as f32 / v as f32 - 0.5) * TAU * 0.5;
            for j in 0..=u {
                let a = j as f32 / u as f32 * TAU;
                let n = b.cos() * ray(a) + Y * b.sin();
                let k = self.point(
                    p + rot * (r * n),
                    rot * (n / r),
                    c * (0.95 + 0.075 * n.y),
                    self.wt,
                );
                if i > 0 && j > 0 {
                    self.join(k, u + 1)
                }
            }
        }
    }
    // A transported local frame leaves a continuous stripe around each turn.
    // Components of 'shape' are centre, two radii, colour and the rig weight.
    pub fn tube(
        &mut self,
        length: u32,
        sides: u32,
        shape: impl Fn(f32) -> (Vec3, f32, f32, Vec3, f32),
    ) {
        let step = 1. / length as f32;
        let mut last = X;
        for j in 0..=length {
            let t = j as f32 * step;
            let (p, rx, ry, c, w) = shape(t);
            let (lo, lx, ly, _, _) = shape((t - 0.5 * step).max(0.));
            let (hi, hx, hy, _, _) = shape((t + 0.5 * step).min(1.));
            let d = (hi - lo).try_normalize().unwrap_or(Z);
            let x = (last - d * last.dot(d))
                .try_normalize()
                .unwrap_or_else(|| d.any_orthonormal_vector());
            let y = d.cross(x);
            last = x;
            for i in 0..=sides {
                let a = TAU * i as f32 / sides as f32;
                let (b, h) = a.sin_cos();
                let tilt = ((hx - lx) * h * h + (hy - ly) * b * b) / hi.distance(lo).max(0.00001);
                let n = (x * (h * ry) + y * (b * rx)).normalize_or_zero() - d * tilt;
                let tint = c * (0.94 + 0.07 * n.y + 0.025 * (3. * a + t * 8.).cos());
                let k = self.point(p + x * (rx * h) + y * (ry * b), n, tint, w);
                if j > 0 && i > 0 {
                    self.join(k, sides + 1)
                }
            }
        }
    }
    pub fn whisker(&mut self, o: Vec3, b: Vec3, e: Vec3, r: f32, c: Vec3, n: u32) {
        let w = self.wt;
        self.tube(n, 5, |t| {
            let h = r * (1. - 0.91 * t);
            (
                o.lerp(b, t).lerp(b.lerp(e, t), t),
                h,
                h,
                c * (0.76 + 0.32 * t),
                w,
            )
        })
    }
    pub fn eyes(&mut self, p: Vec3, r: f32, iris: Vec3, ring: Vec3) {
        let fine = if self.mat == 75. { 20 } else { 12 };
        for side in [-1f32, 1.] {
            let at = p.with_x(p.x * side);
            self.ell(at, vec3(0.76, 1., 1.) * r, ring, fine, fine / 2);
            self.ell(
                at + X * side * r * 0.34,
                vec3(0.58, 0.78, 0.76) * r,
                iris,
                fine,
                fine / 2,
            );
            self.ell(
                at + X * side * r * 0.64,
                vec3(0.38, 0.49, 0.52) * r,
                rgb(0x071026),
                fine,
                fine / 2,
            );
            self.ell(
                at + vec3(0.982 * side, 0.22, 0.15) * r,
                vec3(0.065, 0.134, 0.134) * r,
                rgb(0xebffff),
                6,
                4,
            );
        }
    }
}
