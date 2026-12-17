//! Farm models. World +Y is up. In model space +Z is the front of each
//! station and the outlet of each straight channel. All dimensions in metres.
use super::{vec3, Mesh, Vec3};
use std::f32::consts::{PI, TAU};

mod crops;
mod stations;
pub(in crate::island) mod stonework;
mod water;
mod wattle;
// Boatyard carpentry shares the farm's grained timber and cordage primitives.
pub(in crate::island) mod harbor_art {
    include!("../harbor/art.rs");
}

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const O: Vec3 = Vec3::ZERO;
const CLAY: Vec3 = Vec3::new(0.62, 0.155, 0.051);
const BLUE: Vec3 = Vec3::new(0.032, 0.27, 0.31);
const SHELL: Vec3 = Vec3::new(0.89, 0.75, 0.49);
const IRON: Vec3 = Vec3::new(0.072, 0.064, 0.055);
const COPPER: Vec3 = Vec3::new(0.61, 0.311, 0.096);
const WALNUT: Vec3 = Vec3::new(0.26, 0.099, 0.032);
const WOOD: Vec3 = Vec3::new(0.49, 0.233, 0.072);
const CANE: Vec3 = Vec3::new(0.705, 0.448, 0.133);
const TWINE: Vec3 = Vec3::new(0.62, 0.384, 0.145);
const CHAR: Vec3 = Vec3::new(0.065, 0.032, 0.013);
const ROCK: Vec3 = Vec3::new(0.30, 0.265, 0.245);
const AQUA: Vec3 = Vec3::new(0.059, 0.44, 0.446);
const LEAF: Vec3 = Vec3::new(0.106, 0.357, 0.034);
const LIME: Vec3 = Vec3::new(0.45, 0.628, 0.044);
const YOLK: Vec3 = Vec3::new(1., 0.499, 0.016);
const RED: Vec3 = Vec3::new(0.86, 0.045, 0.012);

/// Local half-width, full height, half-depth, measured without foliage overhang.
pub(in crate::island) fn size(kind: usize) -> Vec3 {
    match kind {
        151..=162 => vec3(
            0.64,
            [
                0.63, 1.32, 1.66, 2.54, 2.65, 2.82, 1.06, 1.03, 1.21, 1.02, 1.1, 1.21,
            ][kind - 151],
            0.64,
        ),
        163..=166 => vec3(0.48, [1.15, 1.78, 1.13, 0.51][kind - 163], 0.48),
        167..=171 => vec3(0.85, if kind == 170 { 1.02 } else { 0.55 }, 0.85),
        172..=174 => vec3(0.64, [0.82, 0.86, 1.03][kind - 172], 0.54),
        175..=177 => vec3(0.85, if kind == 175 { 0.84 } else { 1.48 }, 0.12),
        178 | 179 => vec3(0.80, if kind == 178 { 1.31 } else { 2.08 }, 0.80),
        180..=182 => vec3(0.85, [1.3, 0.47, 1.7][kind - 180], 0.12),
        183 => vec3(0.49, 1.46, 0.46),
        184 => vec3(0.79, 0.58, 0.36),
        185..=194 => vec3(
            0.78,
            [1.57, 0.90, 1.04, 1.12, 1.36, 1.42, 1.41, 0.85, 1.29, 0.98][kind - 185],
            0.43,
        ),
        195..=204 => vec3(
            0.78,
            [1.17, 1.42, 1.56, 0.57, 1.56, 1.38, 0.94, 1.13, 1.7, 1.64][kind - 195],
            0.43,
        ),
        _ => Vec3::ZERO,
    }
}

/// These parameters are normalized growth, condition and stored water.
/// `open` describes the mechanical position of the gate or sluice.
#[allow(clippy::too_many_arguments)]
pub(in crate::island) fn draw(
    m: &mut Mesh,
    kind: usize,
    p: Vec3,
    side: Vec3,
    growth: f32,
    health: f32,
    water: f32,
    open: bool,
) {
    let mut yard = Yard {
        m,
        p,
        right: Y.cross(side),
        side,
        g: growth.clamp(0., 1.),
        h: health.clamp(0., 1.),
        water: water.clamp(0., 1.),
        open,
        seed: ((p.x * 5.761 + p.z * 4.387 + kind as f32) * 12.76).sin() * PI,
    };
    match kind {
        151..=162 => yard.crop(kind),
        163..=174 => yard.irrigation(kind),
        175..=184 => yard.enclosure(kind),
        185..=194 => yard.craft(kind),
        195..=204 => yard.kitchen(kind),
        _ => {}
    }
}

struct Yard<'a> {
    m: &'a mut Mesh,
    p: Vec3,
    right: Vec3,
    side: Vec3,
    g: f32,
    h: f32,
    water: f32,
    open: bool,
    seed: f32,
}
fn wheel(angle: f32) -> Vec3 {
    let (s, c) = angle.sin_cos();
    vec3(s, 0., c)
}
fn span(radius: f32, i: usize, n: usize) -> Vec3 {
    wheel(TAU * i as f32 / n as f32) * radius
}

const WOOD_GRAIN: f32 = 34.;
const ROPE: f32 = 35.;
const BAKED: f32 = 105.;
const POLISHED: f32 = 106.;

impl Yard<'_> {
    fn axis(&self, point: Vec3) -> Vec3 {
        self.right * point.x + Y * point.y + self.side * point.z
    }
    fn vertex(&mut self, point: Vec3, normal: Vec3, c: Vec3, finish: f32, uv: Vec3) -> u32 {
        let pos = self.p + self.axis(point);
        let n = self.axis(normal);
        if matches!(finish, WOOD_GRAIN | ROPE) {
            let i = self.m.v(pos, n, c, 4.25, 0.97);
            self.m.motion([finish, 64. + uv.x, uv.y, uv.z]);
            i
        } else {
            self.m.v(pos, n, c, finish, 0.965)
        }
    }
    // Cross section frames are right handed and stable through vertical poles.
    fn frame(axis: Vec3) -> (Vec3, Vec3) {
        let face = if axis.y.abs() > 0.995 { Z } else { Y };
        let x = face.cross(axis).normalize();
        (x, axis.cross(x))
    }
    fn sheet(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, col: Vec3, finish: f32) {
        let n = (b - a).cross(d - a).normalize_or_zero();
        if n == O {
            return;
        }
        let u = (b - a).normalize();
        let v = n.cross(u);
        let i = self.m.vtx.len() as u32;
        for p in [a, b, c, d] {
            self.vertex(p, n, col, finish, vec3(u.dot(p - a), v.dot(p - a), 0.));
        }
        self.m.quad(i, i + 1, i + 2, i + 3);
    }
    // Local grain follows the length of each split board. Darker end faces.
    fn board(&mut self, a: Vec3, b: Vec3, w: f32, h: f32, c: Vec3) {
        let z = (b - a).normalize_or_zero();
        if z == O {
            return;
        }
        let (x, y) = Self::frame(z);
        let (x, y) = (x * w * 0.5, y * h * 0.5);
        let corners = [-x - y, x - y, x + y, -x + y];
        for j in 0..4 {
            let q = corners[j];
            let r = corners[(j + 1) % 4];
            self.sheet(a + r, b + r, b + q, a + q, c, WOOD_GRAIN)
        }
        for (end, d) in [(a, -y), (b, y)] {
            self.sheet(
                end - x - d,
                end + x - d,
                end + x + d,
                end - x + d,
                c * 0.78,
                WOOD_GRAIN,
            );
        }
    }
    fn post(&mut self, x: f32, z: f32, lo: f32, hi: f32, w: f32, c: Vec3) {
        self.board(vec3(x, lo, z), vec3(x, hi, z), w, w, c)
    }
    fn tube(&mut self, a: Vec3, b: Vec3, r: f32, s: f32, c: Vec3, finish: f32, n: usize) {
        let len = a.distance(b);
        if len < 0.0001 {
            return;
        }
        let z = (b - a) / len;
        let (x, y) = Self::frame(z);
        let first = self.m.vtx.len() as u32;
        for j in 0..n {
            let f = j as f32 / n as f32;
            let (sn, cs) = (f * TAU).sin_cos();
            let radial = x * cs + y * sn;
            let norm = (radial + z * ((r - s) / len)).normalize();
            for (p, t, width) in [(a, 0., r), (b, len, s)] {
                self.vertex(
                    p + radial * width,
                    norm,
                    c,
                    finish,
                    vec3(t, f * TAU * width, a.y),
                );
            }
        }
        for j in 0..n as u32 {
            let u = first + 2 * j;
            let v = first + 2 * ((j + 1) % n as u32);
            self.m.quad(u, v, v + 1, u + 1);
        }
        // Duplicate only large caps. A rim normal interpolated across a
        // pool's flat surface would produce a fan of specular streaks.
        if r.max(s) > 0.072 {
            for (p, size, k) in [(a, r, -1.), (b, s, 1.)] {
                let i = self.m.vtx.len() as u32;
                for j in 0..n {
                    let (sn, cs) = (j as f32 * TAU * k / n as f32).sin_cos();
                    let d = x * cs + y * sn;
                    self.vertex(p + d * size, z * k, c, finish, d * size);
                }
                for j in 2..n as u32 {
                    self.m.tri(i, i + j - 1, i + j)
                }
            }
        } else {
            for j in 2..n as u32 {
                self.m.tri(first, first + 2 * j, first + 2 * j - 2);
                self.m.tri(first + 1, first + 2 * j - 1, first + 2 * j + 1);
            }
        }
    }
    fn rod(&mut self, a: Vec3, b: Vec3, r: f32, c: Vec3) {
        self.tube(a, b, r, r, c, WOOD_GRAIN, 7)
    }
    fn tie(&mut self, a: Vec3, b: Vec3, r: f32, c: Vec3) {
        self.tube(a, b, r, r, c, ROPE, 5)
    }
    fn metal(&mut self, a: Vec3, b: Vec3, r: f32, c: Vec3) {
        self.tube(a, b, r, r, c, POLISHED, 12)
    }
    fn band(&mut self, p: Vec3, r: f32, h: f32, c: Vec3) {
        self.tube(p - Y * h * 0.5, p + Y * h * 0.5, r, r, c, POLISHED, 20)
    }
    fn lash(&mut self, p: Vec3, r: f32) {
        for j in -1..=1 {
            let a = p + Y * j as f32 * 0.014;
            self.tube(
                a - Y * 0.007,
                a + Y * 0.007,
                r,
                r,
                TWINE * (1. + 0.09 * j as f32),
                ROPE,
                8,
            )
        }
    }
    fn orb(&mut self, p: Vec3, scale: Vec3, c: Vec3, finish: f32) {
        let start = self.m.vtx.len() as u32;
        let n = 8;
        let top = self.vertex(p + Y * scale.y, Y, c, finish, O);
        for j in 1..=4 {
            let (s, y) = (PI * j as f32 / 5.).sin_cos();
            for i in 0..n {
                let u = span(s, i, n) + Y * y;
                self.vertex(
                    p + scale * u,
                    (u / scale).normalize(),
                    c * (0.87 + 0.13 * y),
                    finish,
                    u,
                );
            }
        }
        let base = self.vertex(p - Y * scale.y, -Y, c * 0.62, finish, O);
        for i in 0..n as u32 {
            let a = start + 1 + i;
            let b = start + 1 + (i + 1) % (n as u32);
            self.m.tri(top, a, b);
            for step in [0, 8, 16] {
                self.m.quad(a + step, a + step + 8, b + step + 8, b + step);
            }
            self.m.tri(base, b + 24, a + 24)
        }
    }
    // Open hoops. The water level must remain visible through the lip.
    fn rim(&mut self, p: Vec3, r: f32, h: f32, c: Vec3) {
        let half = Y * h * 0.5;
        for i in 0..20 {
            let a = span(r, i, 20);
            let b = span(r, i + 1, 20);
            self.sheet(
                p + a - half,
                p + b - half,
                p + b + half,
                p + a + half,
                c,
                POLISHED,
            );
        }
    }

    // Turn a profile in (height, radius) order. Returning along the inside
    // of the profile leaves an open mouth with a real lip and dark interior.
    fn pottery(&mut self, p: Vec3, profile: &[(f32, f32)], c: Vec3) {
        let n = if profile.iter().all(|pair| pair.1 < 0.14) {
            12
        } else {
            20
        };
        for (k, pair) in profile.windows(2).enumerate() {
            let [(h, r), (t, s)] = [pair[0], pair[1]];
            let first = self.m.vtx.len() as u32;
            let dark = if t < h { 0.54 } else { 1. };
            for i in 0..n {
                let v = span(1., i, n);
                let normal = (v * (t - h) + Y * (r - s)).normalize_or_zero();
                let glaze = 0.96 + 0.045 * (i as f32 * 4.77 + k as f32 * 0.5).cos();
                self.vertex(p + v * r + Y * h, normal, c * glaze * dark, BAKED, O);
                self.vertex(p + v * s + Y * t, normal, c * glaze * dark, BAKED, O);
            }
            for i in 0..n as u32 {
                let a = first + 2 * i;
                let b = first + 2 * ((i + 1) % n as u32);
                self.m.quad(a, b, b + 1, a + 1)
            }
        }
    }
}
