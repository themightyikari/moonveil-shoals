//! Eroded edges and loose material at the base of exposed reef faces.
//! Each cluster has its own stream. Its satellites stay on the same
//! measured triangle, including on the underside of a shelf.
use super::*;
use crate::util::Rng;
use std::f32::consts::TAU;

struct Bed {
    u: Vec3,
    v: Vec3,
    n: Vec3,
    kind: usize,
    hue: Vec3,
    edge: Vec3,
    wall: bool,
}

impl Bed {
    // Detached limpet and scallop shells. The hinge sits below the sand.
    fn valve(&self, m: &mut Mesh, p: Vec3, r: f32, g: &mut Rng) {
        let t = g.range(0., TAU);
        let x = self.u * t.cos() + self.v * t.sin();
        let y = self.n.cross(x);
        let hue = vec3(0.96, 0.86, 0.68).lerp(self.edge, g.range(0.18, 0.73));
        let a = m.v(p - self.n * r * 0.13, self.n, hue * 0.3, 4., 0.6);
        let steps = 16;
        for row in 1..=5 {
            let f = row as f32 * 0.2;
            for j in 0..=steps {
                let angle = (j as f32 * 2. / steps as f32 - 1.) * 1.22;
                let rib = if j % 2 == 0 { 0. } else { 1. };
                let radial = x * angle.cos() + y * angle.sin();
                let height = (0.45 * (f * 3.05).sin() + 0.07 * rib) * angle.cos() - 0.068;
                let normal = (self.n + radial * (f - 0.5) * 2.2 + y * (0.5 * angle)).normalize();
                let patina = 0.59 + 0.22 * row as f32 / 5. + 0.21 * rib;
                let q = p
                    + (radial * (0.83 + angle.cos() * 0.22 + 0.055 * rib) * f + self.n * height)
                        * r;
                let b = m.v(q, normal, hue * patina, 4., 0.88);
                if j != 0 {
                    if row == 1 {
                        m.tri(a, b - 1, b)
                    } else {
                        m.quad(b - 18, b - 1, b, b - 17)
                    }
                }
            }
        }
    }
    fn slab(&self, m: &mut Mesh, p: Vec3, r: f32, size: f32, g: &mut Rng) {
        let t = if self.wall {
            g.sym() * 0.17
        } else {
            g.range(0., TAU)
        };
        let x = self.u * t.cos() + self.v * t.sin();
        let y = self.n.cross(x);
        let pillow = matches!(self.kind, 3 | 5) && g.chance(0.84);
        let tablet = self.kind == 6 && g.chance(0.62);
        let oval = if pillow {
            g.range(0.61, 0.94)
        } else if self.wall {
            g.range(0.21, 0.54)
        } else {
            g.range(0.39, 0.87)
        };
        let h = (r * if pillow { 0.73 } else { g.range(0.19, 0.44) }).min(0.094);
        let phase = g.range(0., TAU);
        let grain = g.range(0., TAU);
        let shade = self.hue.lerp(self.edge, g.f32().powi(3) * 0.68) * g.range(0.77, 1.11);
        let glaze = self.edge.lerp(shade, g.range(0.28, 0.91));
        let layers = if pillow {
            [1., 0.96, 0.85, 0.64, 0.34]
        } else {
            [0.94, 1., 0.84, 0.86, 0.61]
        };
        let seg = if size > 0.8 { 12 } else { 7 };
        let start = m.vtx.len() as u32;
        for (row, width) in layers.into_iter().enumerate() {
            let rise = [-0.96, 0.09, 0.41, 0.61, 0.89][row];
            let value = [0.27, 0.46, 0.63, 0.85, 1.][row];
            for k in 0..seg {
                let a = k as f32 / seg as f32 * TAU;
                let (s, c) = a.sin_cos();
                let wave = (3. * a + phase).cos() + 0.47 * (7. * a + grain).sin();
                let rim = if tablet {
                    1. / c.abs().max(s.abs())
                } else {
                    1. + wave * if pillow { 0.075 } else { 0.15 }
                };
                let pos = p
                    + ((x * c + y * s * oval) * rim * width + x * 0.08 * rise) * r
                    + self.n * h * (rise + 0.084 * wave + 0.1 * s);
                let norm = ((x * c + y * s / oval) * (1.13 - 0.98 * rise)
                    + self.n * (0.17 + rise * 0.86))
                    .normalize();
                let color = if (row == 3 || row == 1 && pillow) && wave > -0.62 {
                    glaze
                } else {
                    shade
                };
                let a = m.v(pos, norm, color * value, 1.8, value);
                let b = start + seg * row as u32 + (k + 1) % seg;
                if row > 0 {
                    m.quad(a - seg, b - seg, b, a)
                } else if k > 0 && k < seg - 1 {
                    m.tri(start, a + 1, a)
                }
            }
        }
        let top = m.v(p + self.n * h, self.n, shade, 1.8, 1.);
        for k in 0..seg {
            m.tri(top, top - seg + k, top - seg + (k + 1) % seg);
        }
    }
}

pub(super) fn deposit(m: &mut Mesh, p: Vec3, n: Vec3, tri: [Vec3; 3], seed: u64) {
    let mut g = Rng::new(seed);
    let kind = habitat::sample(p + n * 0.32).dominant();
    let (hue, edge) = match kind {
        0 => (0x564680, 0xe59fd7),
        1 => (0xb89c7c, 0xffefcd),
        2 => (0x405245, 0x947741),
        3 => (0x36333e, 0x994329),
        4 => (0x6f797e, 0xe0c3a3),
        5 => (0x303347, 0x6e839e),
        _ => (0x9f7661, 0xe1c69c),
    };
    let rgb = |c: u32| vec3((c >> 16) as f32, ((c >> 8) & 255) as f32, (c & 255) as f32) / 255.;
    let wall = n.y < 0.72;
    let u = if n.y.abs() < 0.96 {
        n.cross(Vec3::Y).normalize()
    } else {
        n.any_orthonormal_vector()
    };
    let bed = Bed {
        n,
        u,
        v: n.cross(u),
        hue: rgb(hue),
        edge: rgb(edge),
        kind,
        wall,
    };
    let major = if wall {
        g.range(0.14, 0.46)
    } else {
        g.range(0.045, 0.175)
    };
    let island = if g.chance(0.25) {
        5
    } else {
        1 + (g.f32() * 2.) as usize
    };
    for k in 0..island {
        let q = if k == 0 {
            p
        } else {
            let dir = tri[k % 3] - p;
            p + dir * g.range(0.27, 0.94) * (2.31 * major / dir.length().max(0.01)).min(1.)
        };
        let size = if k == 0 { 1. } else { g.range(0.19, 0.68) };
        if !wall && !matches!(kind, 3 | 5) && g.chance(if kind == 1 { 0.34 } else { 0.12 }) {
            bed.valve(m, q, (major * size).min(0.129), &mut g);
        } else {
            bed.slab(m, q, major * size, size, &mut g);
        }
    }
}
