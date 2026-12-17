//! Island camp furniture and fittings. Geometry is drawn at the actual site
//! or into a placement preview. All dimensions are metres, +Z is the front.
use super::{vec3, Mesh, Vec3, Vertex};
use std::{
    f32::consts::{PI, TAU},
    sync::OnceLock,
};
mod kitchen;
mod light;
mod pantry;
mod shelter;
#[cfg(test)]
mod tests;

pub(super) const NAMES: [&str; 38] = [
    "Log cradle",
    "Stone crib",
    "Seed satchel hook",
    "Charcoal tub",
    "Tool pegs",
    "Rope basket",
    "Trade crate",
    "Split-lid chest",
    "Meat locker",
    "Wall cubbies",
    "Raised fire grate",
    "Split-log spit",
    "Seafood tripod",
    "Rain hood",
    "Stone grill",
    "Smoking basket",
    "Clay cookpot",
    "Salt tray",
    "Fish rack",
    "Windbreak screen",
    "Palm mat",
    "Travel hammock",
    "Net bunk",
    "Double cot",
    "Mosquito canopy",
    "Camp stool",
    "Leaf shelter",
    "Lean-to awning",
    "Hide windbreak",
    "Cloth partition",
    "Pitch lamp",
    "Wall cup",
    "Trail lantern",
    "Jar light",
    "Ember pot",
    "Fire shield",
    "Porch lantern",
    "Storm lantern",
];
// Bounds include feet and guy lines. Fire fittings are concentric with the
// 0.86 m ring. A hood also has room for the rack, spit or tripod underneath.
const SIZE: [f32; 38] = [
    1.03, 0.78, 0.52, 0.58, 0.87, 0.52, 0.72, 0.86, 0.79, 1., 1.10, 1.27, 1.18, 1.75, 1., 0.77,
    0.66, 0.86, 1.18, 1.29, 1.19, 1.84, 1.39, 1.44, 1.53, 0.46, 1.96, 1.91, 1.27, 1.15, 0.44, 0.49,
    0.49, 0.36, 0.52, 0.68, 0.59, 0.39,
];
const LAMPS: [f32; 8] = [1.5, 1.2, 0.98, 0.36, 0.39, 0.57, 1.58, 0.52];
pub(super) fn lamp(k: usize) -> f32 {
    LAMPS.get(k.wrapping_sub(30)).copied().unwrap_or(0.)
}
pub(super) fn radius(k: usize) -> f32 {
    SIZE.get(k).copied().unwrap_or(1.)
}

struct Shape {
    v: Vec<Vertex>,
    i: Vec<u32>,
}
static CACHE: [OnceLock<Shape>; 76] = [const { OnceLock::new() }; 76];
pub(super) fn draw(m: &mut Mesh, k: usize, p: Vec3, turn: u8, t: f32, detail: bool, state: u32) {
    if k >= 38 {
        return;
    }
    let base = m.vtx.len() as u32;
    let shape = CACHE[2 * k + detail as usize].get_or_init(|| {
        let mut mesh = Mesh::default();
        let mut a = Art {
            m: &mut mesh,
            fine: detail,
        };
        match k {
            0..=9 => pantry::make(&mut a, k),
            10..=19 => kitchen::make(&mut a, k),
            20..=29 => shelter::make(&mut a, k),
            _ => light::make(&mut a, k),
        };
        Shape {
            v: mesh.vtx,
            i: mesh.idx,
        }
    });
    m.vtx.extend_from_slice(&shape.v);
    m.idx.extend(shape.i.iter().map(|i| i + base));
    let mut a = Art { m, fine: detail };
    if state > 0 {
        if k <= 9 {
            pantry::cargo(&mut a, k, state)
        } else if k <= 19 {
            kitchen::meal(&mut a, k, t, state)
        }
    }
    if k >= 30 {
        light::glow(&mut a, k, t + p.x * 0.81 + p.z * 0.4)
    }
    let rotate = |[x, y, z]: [f32; 3]| match turn % 4 {
        1 => v(z, y, -x),
        2 => v(-x, y, -z),
        3 => v(-z, y, x),
        _ => v(x, y, z),
    };
    for x in &mut a.m.vtx[base as usize..] {
        x.p = (p + rotate(x.p)).to_array();
        x.n = rotate(x.n).to_array();
    }
}

use vec3 as v;
const O: Vec3 = Vec3::ZERO;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const OAK: f32 = 34.;
const CORD: f32 = 35.;
const ROCK: f32 = 105.;
const METAL: f32 = 106.;
const CUT: f32 = 108.;
const GLOW: f32 = 110.;
const BARK: Vec3 = v(0.29, 0.13, 0.061);
const TIMBER: Vec3 = v(0.48, 0.235, 0.092);
const CANE: Vec3 = v(0.68, 0.417, 0.171);
const FLAX: Vec3 = v(0.73, 0.536, 0.293);
const IRON: Vec3 = v(0.125, 0.115, 0.136);
const COPPER: Vec3 = v(0.74, 0.36, 0.126);
const CLAY: Vec3 = v(0.66, 0.245, 0.143);
const BASALT: Vec3 = v(0.303, 0.291, 0.318);
const INDIGO: Vec3 = v(0.122, 0.27, 0.334);
const COIR: Vec3 = v(0.475, 0.296, 0.145);
const MOSS: Vec3 = v(0.257, 0.431, 0.127);
const LINEN: Vec3 = v(0.83, 0.723, 0.494);

fn ray(theta: f32) -> Vec3 {
    v(theta.cos(), 0., theta.sin())
}
fn seed(q: f32) -> f32 {
    (q.mul_add(13.85, 0.56).sin() * 7154.37).fract().abs()
}
fn frame(dir: Vec3) -> (Vec3, Vec3) {
    let u = if dir.y.abs() > 0.97 { X } else { Y };
    let a = dir.cross(u).normalize();
    (a, dir.cross(a))
}
pub(super) struct Art<'a> {
    pub(super) m: &'a mut Mesh,
    pub(super) fine: bool,
}
impl Art<'_> {
    fn n(&self, f: u32, coarse: u32) -> u32 {
        if self.fine {
            f
        } else {
            coarse
        }
    }
    fn vertex(&mut self, p: Vec3, n: Vec3, dye: Vec3, mat: f32, u: f32, w: f32) -> u32 {
        let stock = mat == OAK || mat == CORD;
        let idx = self.m.v(p, n, dye, if stock { 4.25 } else { mat }, 0.96);
        self.m.motion(if stock {
            [mat, 64. + u, w, 0.]
        } else {
            [u, w, 0., 0.]
        });
        idx
    }
    pub(super) fn face(&mut self, pts: [Vec3; 4], dye: Vec3, mat: f32) {
        let [a, b, c, d] = pts;
        let long = (b - a).normalize();
        let normal = long.cross(d - a).normalize();
        let cross = normal.cross(long);
        let offset = a.dot(v(2.7, 4.31, 1.71));
        let first = self.m.vtx.len() as u32;
        for p in [a, b, c, d] {
            self.vertex(
                p,
                normal,
                dye,
                mat,
                (p - a).dot(long) + offset,
                p.dot(cross),
            );
        }
        self.m.quad(first, first + 1, first + 2, first + 3);
    }
    pub(super) fn sheet(&mut self, q: [Vec3; 4], dye: Vec3, mat: f32) {
        self.face(q, dye, mat);
        self.face([q[3], q[2], q[1], q[0]], dye * 0.91, mat)
    }
    // Chamfered milled board. Grain always follows its long axis.
    pub(super) fn beam(&mut self, a: Vec3, b: Vec3, width: f32, height: f32, dye: Vec3) {
        let axis = (b - a).normalize();
        let (x, y) = frame(axis);
        let (w, h) = (width * 0.5, height * 0.5);
        let c = if self.fine { w.min(h) * 0.19 } else { 0. };
        let mut pts = [O; 8];
        let mut len = 0;
        for (s, t) in [(1., 1.), (-1., 1.), (-1., -1.), (1., -1.)] {
            let corner = x * w * s + y * h * t;
            let inset = [x * s * c, y * t * c];
            let i = (s == t) as usize;
            pts[len] = corner - inset[i];
            len += 1;
            if c > 0. {
                pts[len] = corner - inset[1 - i];
                len += 1;
            }
        }
        for i in 0..len {
            let u = pts[i];
            let w = pts[(i + 1) % len];
            self.face([a + w, b + w, b + u, a + u], dye, OAK);
        }
        for (p, n) in [(a, -axis), (b, axis)] {
            let first = self.m.vtx.len() as u32;
            for &u in &pts[..len] {
                self.vertex(p + u, n, dye * 1.18, CUT, u.dot(x) / w, u.dot(y) / h);
            }
            for j in 2..len as u32 {
                if p == a {
                    self.m.tri(first, first + j, first + j - 1)
                } else {
                    self.m.tri(first, first + j - 1, first + j)
                }
            }
        }
    }
    pub(super) fn board(&mut self, p: Vec3, len: f32, depth: f32, thick: f32, dye: Vec3) {
        self.beam(p - X * (len * 0.5), p + X * (len * 0.5), depth, thick, dye)
    }
    // A revolved profile is a list of axial positions and radii. The last
    // section can turn back on itself, forming a lip or hollow vessel.
    pub(super) fn lathe(
        &mut self,
        p: Vec3,
        d: Vec3,
        profile: &[(f32, f32)],
        steps: u32,
        col: Vec3,
        mat: f32,
        caps: bool,
    ) {
        let (u, w) = frame(d);
        let ring = |i: u32| {
            let (s, c) = (TAU * i as f32 / steps as f32).sin_cos();
            u * c + w * s
        };
        let first = self.m.vtx.len() as u32;
        let l = profile.len() - 1;
        for (i, &(y, r)) in profile.iter().enumerate() {
            let (ya, ra) = profile[i.saturating_sub(1)];
            let (yb, rb) = profile[(i + 1).min(l)];
            for j in 0..=steps {
                let n = ring(j);
                let normal = (n * (yb - ya) - d * (rb - ra)).normalize_or_zero();
                let pigment = col * (1. + 0.042 * (i as f32 * 1.62).sin());
                let ix = self.vertex(
                    p + d * y + n * r,
                    normal,
                    pigment,
                    mat,
                    y,
                    j as f32 * r * TAU / steps as f32,
                );
                if j > 0 && i > 0 {
                    self.m.quad(ix - 2 - steps, ix - 1 - steps, ix, ix - 1)
                }
            }
        }
        if caps {
            for (i, n) in [(0, -d), (l, d)] {
                let (y, r) = profile[i];
                let q = p + d * y;
                let tag = if mat == OAK { CUT } else { mat };
                let f = self.vertex(q, n, col, tag, 0., 0.);
                for j in 0..steps {
                    let h = ring(j);
                    self.vertex(q + h * r, n, col, tag, u.dot(h), w.dot(h));
                    let a = f + 1 + j;
                    let b = f + 1 + (j + 1) % steps;
                    if i == 0 {
                        self.m.tri(f, b, a)
                    } else {
                        self.m.tri(f, a, b)
                    }
                }
            }
        }
        debug_assert!(self.m.vtx.len() > first as usize)
    }
    pub(super) fn vessel(&mut self, p: Vec3, profile: &[(f32, f32)], col: Vec3, mat: f32) {
        self.lathe(p, Y, profile, self.n(20, 10), col, mat, true)
    }
    pub(super) fn rod(&mut self, a: Vec3, b: Vec3, r: f32, col: Vec3, mat: f32) {
        let len = a.distance(b);
        if len < 0.0001 {
            return;
        }
        let detail = if r < 0.025 {
            self.n(6, 4)
        } else {
            self.n(11, 6)
        };
        self.lathe(
            a,
            (b - a) / len,
            &[(0., r), (len, r)],
            detail,
            col,
            mat,
            true,
        )
    }
    fn pole(&mut self, a: Vec3, b: Vec3, r: f32) {
        self.rod(a, b, r, TIMBER, OAK)
    }
    fn cable(&mut self, a: Vec3, b: Vec3, r: f32) {
        self.rod(a, b, r, FLAX, CORD)
    }
    fn iron(&mut self, a: Vec3, b: Vec3, r: f32) {
        self.rod(a, b, r, IRON, METAL)
    }
    pub(super) fn bead(&mut self, p: Vec3, d: Vec3, len: f32, r: f32, col: Vec3, mat: f32) {
        self.lathe(
            p,
            d,
            &[
                (-0.99 * len, 0.14 * r),
                (-0.72 * len, 0.69 * r),
                (-0.25 * len, 0.97 * r),
                (0.25 * len, 0.97 * r),
                (0.72 * len, 0.69 * r),
                (0.99 * len, 0.14 * r),
            ],
            self.n(10, 6),
            col,
            mat,
            true,
        )
    }
    pub(super) fn hoop(&mut self, p: Vec3, axis: Vec3, r: f32, thick: f32, dye: Vec3, mat: f32) {
        let (u, w) = frame(axis);
        let rows = self.n(18, 9);
        let sides = self.n(6, 4);
        let start = self.m.vtx.len() as u32;
        for y in 0..=rows {
            let (s, c) = (TAU * y as f32 / rows as f32).sin_cos();
            let dir = u * c + w * s;
            for j in 0..=sides {
                let (h, k) = (TAU * j as f32 / sides as f32).sin_cos();
                let n = dir * k + axis * h;
                let i = self.vertex(
                    p + dir * r + n * thick,
                    n,
                    dye,
                    mat,
                    TAU * r * y as f32 / rows as f32,
                    TAU * thick * j as f32 / sides as f32,
                );
                if y != 0 && j != 0 {
                    self.m.quad(i - sides - 2, i - 1, i, i - sides - 1)
                }
            }
        }
        debug_assert!(self.m.vtx.len() > start as usize)
    }
    fn knot(&mut self, p: Vec3, axis: Vec3, r: f32) {
        let d = axis.normalize();
        self.rod(p - d * 0.043, p + d * 0.043, r * 1.22, COIR, CORD);
        if self.fine {
            for y in [-0.027, 0., 0.027] {
                self.hoop(p + d * y, d, r * 1.18, 0.011, FLAX, CORD)
            }
        }
    }
    fn pegs(&mut self, a: Vec3, b: Vec3) {
        if self.fine {
            for p in [a, b] {
                self.rod(p, p + Z * 0.023, 0.021, COPPER, METAL)
            }
        }
    }
    fn foot(&mut self, p: Vec3, h: f32, r: f32) {
        self.pole(p - Y * 0.095, p + Y * h, r);
        self.knot(p + Y * (h - 0.104), Y, r);
        if self.fine {
            self.rod(p - Y * 0.062, p + Y * 0.11, r * 1.06, BARK, OAK)
        }
    }
}
