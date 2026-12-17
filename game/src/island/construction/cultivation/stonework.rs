//! Local +Z faces the diver. Y=0 is the foot of the piece, including stairs.
//! The support and collision code uses the same dimensions as the models.
use super::*;
mod masonry;
mod metal;
mod quarry;
mod routes;
#[cfg(test)]
mod tests;
const BASALT: Vec3 = Vec3::new(0.122, 0.162, 0.188);
const CHALK: Vec3 = Vec3::new(0.56, 0.445, 0.324);
const GREEN: Vec3 = Vec3::new(0.032, 0.305, 0.277);
const BRASS: Vec3 = Vec3::new(0.68, 0.365, 0.119);
const ANVIL: Vec3 = Vec3::new(0.071, 0.092, 0.108);
const STEEL: Vec3 = Vec3::new(0.259, 0.297, 0.321);
const BLACK: Vec3 = Vec3::new(0.025, 0.022, 0.024);
const FIRE: Vec3 = Vec3::new(1.25, 0.224, 0.018);
const LIGHT: Vec3 = Vec3::new(0.116, 1.37, 1.27);
const EMBER: f32 = 109.;
const BULB: f32 = 110.;

/// The parent solver locates the real contact points below a span.
pub(in crate::island) fn pile(m: &mut Mesh, upper: Vec3, lower: Vec3) {
    if upper.distance(lower) < 0.025 {
        return;
    }
    let mut a = Yard {
        m,
        p: lower,
        side: Z,
        right: X,
        open: false,
        g: 1.,
        h: 1.,
        water: 1.,
        seed: 0.,
    };
    let h = upper - lower;
    let axis = h.normalize();
    let cap = axis * (h.length() * 0.21).min(0.11);
    a.tube(O, h, 0.121, 0.098, WALNUT, WOOD_GRAIN, 10);
    a.tube(O, cap, 0.171, 0.127, BASALT, BAKED, 8);
    a.tube(h - cap, h, 0.114, 0.139, ANVIL, POLISHED, 10);
    a.tube(h - cap * 1.2, h - cap, 0.116, 0.116, BRASS, POLISHED, 10);
}

impl Yard<'_> {
    fn billet(&mut self, p: Vec3, dims: Vec3, c: Vec3, bevel: f32, mat: f32) {
        self.chamfer(p, [X, Y, Z], dims, c, bevel, mat);
    }
    // All twelve arrises and eight corners have their own normals. Even
    // the carved ends and inset panels have a highlight when lit side-on.
    fn chamfer(&mut self, p: Vec3, axes: [Vec3; 3], dims: Vec3, c: Vec3, bevel: f32, mat: f32) {
        let d = dims * 0.5;
        let b = bevel.min(d.min_element() * 0.63);
        let inner = d - Vec3::splat(b);
        for i in 0..3 {
            let j = (i + 1) % 3;
            let k = (i + 2) % 3;
            let w = axes[j] * inner[j];
            let h = axes[k] * inner[k];
            for s in [-1., 1.] {
                let q = p + axes[i] * (s * d[i]);
                let w = w * s;
                self.sheet(
                    q - w - h,
                    q + w - h,
                    q + w + h,
                    q - w + h,
                    c * (0.92 + 0.08 * axes[i].y * s),
                    mat,
                );
                for t in [-1., 1.] {
                    let a = q + axes[j] * (t * inner[j]);
                    let e = a + (axes[j] * t - axes[i] * s) * b;
                    let z = h * (s * t);
                    self.sheet(a - z, e - z, e + z, a + z, c * 1.13, mat);
                }
            }
        }
        for x in [-1., 1.] {
            for y in [-1., 1.] {
                for z in [-1., 1.] {
                    let n = axes[0] * x + axes[1] * y + axes[2] * z;
                    let q = p
                        + axes[0] * (x * inner.x)
                        + axes[1] * (y * inner.y)
                        + axes[2] * (z * inner.z);
                    let i = self.vertex(q + axes[0] * (x * b), n.normalize(), c * 1.13, mat, O);
                    self.vertex(q + axes[1] * (y * b), n.normalize(), c * 1.13, mat, O);
                    self.vertex(q + axes[2] * (z * b), n.normalize(), c * 1.13, mat, O);
                    if x * y * z > 0. {
                        self.m.tri(i, i + 1, i + 2)
                    } else {
                        self.m.tri(i, i + 2, i + 1)
                    }
                }
            }
        }
    }
    fn hewn(&mut self, p: Vec3, d: Vec3, c: Vec3) {
        let phase = (p.dot(vec3(37., 57.3, 64.)) + self.seed).sin();
        self.billet(p, d, c * (1. + 0.13 * phase), 0.024 + 0.006 * phase, BAKED);
    }
    fn steel(&mut self, p: Vec3, d: Vec3, c: Vec3) {
        self.billet(p, d, c, 0.009, POLISHED);
    }
    fn rivet(&mut self, p: Vec3, n: Vec3, r: f32) {
        self.tube(
            p - n * r * 0.13,
            p + n * r * 0.42,
            r,
            r * 0.81,
            BRASS,
            POLISHED,
            6,
        );
    }
    fn strip(&mut self, a: Vec3, b: Vec3, w: f32, h: f32, c: Vec3) {
        let z = (b - a).normalize();
        let (x, y) = Self::frame(z);
        self.chamfer(
            (a + b) * 0.5,
            [x, y, z],
            vec3(w, h, a.distance(b)),
            c,
            0.007,
            POLISHED,
        );
    }
    // Elliptic iron links, open lantern cages and embossed toroids on a
    // single continuous sweep. Fewer faces are needed on chain segments.
    fn loop_iron(&mut self, p: Vec3, u: Vec3, v: Vec3, r: f32, c: Vec3, n: usize) {
        let normal = u.cross(v).normalize();
        let first = self.m.vtx.len() as u32;
        for i in 0..n {
            let (s, t) = (TAU * i as f32 / n as f32).sin_cos();
            let center = p + u * t + v * s;
            let away = (v * t - u * s).cross(normal).normalize();
            for j in 0..5 {
                let (a, b) = (TAU * j as f32 / 5.).sin_cos();
                let d = away * b + normal * a;
                self.vertex(center + d * r, d, c, POLISHED, O);
                let k = first + 5 * i as u32;
                let l = first + 5 * ((i + 1) % n) as u32;
                let q = (j + 1) % 5;
                self.m.quad(k + j, l + j, l + q, k + q);
            }
        }
    }
    fn chain(&mut self, a: Vec3, b: Vec3, drop: f32, span: f32) {
        let d = (b - a).normalize();
        let (x, y) = Self::frame(d);
        let n = (a.distance(b) / span).round().max(1.) as usize;
        let step = 1. / n as f32;
        for i in 0..n {
            let f = (i as f32 + 0.5) * step;
            let v = (b - a - Y * (4. * drop * (1. - 2. * f))) * step;
            let u = if i % 2 == 0 { x } else { y };
            let c = if i % 2 == 0 { STEEL } else { STEEL * 0.66 };
            self.loop_iron(
                a.lerp(b, f) - Y * (4. * drop * f * (1. - f)),
                v * 0.64,
                u * span * 0.327,
                span * 0.092,
                c,
                8,
            )
        }
    }
    fn seal(&mut self, p: Vec3, n: Vec3, s: f32) {
        for (r, t, c) in [
            (1., 0.06, BLACK),
            (0.92, 0.1, BRASS),
            (0.77, 0.135, GREEN),
            (0.32, 0.17, BRASS),
        ] {
            self.tube(p, p + n * (t * s), r * s, r * s, c, POLISHED, 12);
        }
        let (x, y) = Self::frame(n);
        for i in 0..6 {
            let (a, b) = (TAU * i as f32 / 6.).sin_cos();
            self.rivet(p + n * 0.13 * s + (x * a + y * b) * 0.57 * s, n, 0.105 * s)
        }
    }
}

pub(in crate::island) fn size(kind: usize) -> Vec3 {
    let dimensions = [
        vec3(0.800, 0.400, 0.800), // 205 Rubble footing
        vec3(0.800, 0.400, 0.800), // 206 Square plinth
        vec3(1.600, 0.400, 0.800), // 207 Long plinth
        vec3(0.800, 0.800, 0.290), // 208 Half course
        vec3(1.600, 0.800, 0.290), // 209 Full course
        vec3(0.800, 0.800, 0.800), // 210 Corner block
        vec3(0.800, 0.800, 0.800), // 211 Curved block
        vec3(1.600, 1.600, 0.480), // 212 Battered wall
        vec3(0.800, 0.200, 0.360), // 213 Capstone
        vec3(0.360, 2.400, 0.360), // 214 Round column
        vec3(0.500, 0.400, 0.500), // 215 Column base
        vec3(0.500, 0.400, 0.500), // 216 Column capital
        vec3(0.480, 0.800, 0.400), // 217 Arch springer
        vec3(0.340, 0.550, 0.400), // 218 Arch keystone
        vec3(1.600, 3.200, 0.380), // 219 Arched lintel
        vec3(0.950, 1.100, 0.600), // 220 Quarry cradle
        vec3(1.150, 1.500, 0.650), // 221 Stone saw
        vec3(0.920, 2.250, 0.920), // 222 Lime kiln
        vec3(0.920, 1.610, 0.500), // 223 Firing rack
        vec3(1.350, 2.500, 0.830), // 224 Traveling hoist
        vec3(0.860, 1.080, 0.520), // 225 Ore bin
        vec3(0.960, 1.270, 0.610), // 226 Hopper cart
        vec3(0.820, 1.060, 0.460), // 227 Sorting tray
        vec3(0.890, 0.720, 0.410), // 228 Slag trough
        vec3(0.680, 1.090, 0.680), // 229 Quench vat
        vec3(0.930, 1.360, 0.530), // 230 Forge bellows
        vec3(0.570, 0.900, 0.500), // 231 Swage block
        vec3(0.760, 1.840, 0.600), // 232 Rivet press
        vec3(0.940, 0.940, 0.510), // 233 Casting bed
        vec3(0.890, 1.600, 0.390), // 234 Mold shelf
        vec3(0.150, 1.100, 0.043), // 235 Iron strap
        vec3(0.290, 0.490, 0.290), // 236 Post shoe
        vec3(0.250, 0.400, 0.250), // 237 Corner plate
        vec3(1.600, 0.360, 0.210), // 238 Iron lintel
        vec3(1.600, 1.080, 0.100), // 239 Chain railing
        vec3(1.600, 3.200, 0.370), // 240 Counterweight door
        vec3(0.460, 2.400, 0.460), // 241 Smoke flue
        vec3(1.600, 3.200, 0.350), // 242 Tunnel rib
        vec3(0.760, 2.600, 0.220), // 243 Sagging roof prop
        vec3(0.570, 1.320, 0.570), // 244 Drip collector
        vec3(0.270, 1.760, 0.360), // 245 Glowpot hook
        vec3(0.380, 1.260, 0.160), // 246 Wall marker
        vec3(0.320, 0.540, 0.320), // 247 Rope anchor
        vec3(1.600, 0.200, 1.600), // 248 Cave landing
        vec3(0.550, 3.200, 0.800), // 249 Chain ladder
        vec3(1.600, 0.200, 1.600), // 250 Chasm grating
        vec3(0.800, 0.200, 0.800), // 251 Drain cover
        vec3(1.080, 1.600, 1.600), // 252 Stone stair
        vec3(1.400, 2.600, 0.740), // 253 Dry niche
    ];
    dimensions
        .get(kind.wrapping_sub(205))
        .copied()
        .unwrap_or_default()
}

pub(in crate::island) fn draw(m: &mut Mesh, kind: usize, p: Vec3, side: Vec3, open: bool) {
    let mut yard = Yard {
        m,
        p,
        side,
        right: Y.cross(side),
        open,
        g: 1.,
        h: 1.,
        water: 1.,
        seed: ((p.x * 5.761 + p.z * 4.387 + kind as f32) * 12.76).sin() * PI,
    };
    match kind {
        205..=219 => yard.masonry(kind),
        220..=229 => yard.quarry(kind),
        230..=241 => yard.fittings(kind),
        242..=253 => yard.route_model(kind),
        _ => {}
    }
}
