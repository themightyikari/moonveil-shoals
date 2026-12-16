//! A proof for one open-water channel. Project the actual indexed garden
//! into a conservative canopy instead of guessing sphere positions. This
//! intentionally closes gaps under branches. It is not a cave or ray solver.
use super::Fish;
use crate::scene::{env::Scenery, Reef};
use glam::Vec3;
use std::sync::OnceLock;
const W: usize = 225;
const H: usize = 185;
const S: f32 = 6.;
pub static MAP: OnceLock<Canopy> = OnceLock::new();
pub struct Canopy {
    y: Vec<f32>,
    pub guide: bool,
}
impl Canopy {
    pub fn bake(s: &Scenery, guide: bool) -> Self {
        let mut v = vec![-12f32; W * H];
        let range = s.gardens[Reef::Moonveil as usize].clone();
        let index = |x: f32, z: f32| {
            (
                ((x + 18.) * S).floor() as i32,
                ((z + 19.) * S).floor() as i32,
            )
        };
        for tri in s.idx[range.start as usize..range.end as usize].chunks_exact(3) {
            let mut hi = Vec3::splat(-99.);
            let mut lo = Vec3::splat(99.);
            let mut wave = 0.0f32;
            for &i in tri {
                let p = s.verts[i as usize];
                wave = wave.max(p.sway[0].abs());
                hi = hi.max(Vec3::from(p.pos));
                lo = lo.min(Vec3::from(p.pos));
            }
            // Enclose both oscillations and the strongest positive current
            // of scenery_position, then a modest radius on the body axis.
            let (x0, z0) = index(lo.x - 0.68 * wave - 0.21, lo.z - 0.31 * wave - 0.21);
            let (x1, z1) = index(hi.x + 2.08 * wave + 0.21, hi.z + 0.31 * wave + 0.21);
            for z in z0.max(0)..=z1.min(H as i32 - 1) {
                for x in x0.max(0)..=x1.min(W as i32 - 1) {
                    let p = z as usize * W + x as usize;
                    v[p] = v[p].max(hi.y);
                }
            }
        }
        // A slope outside the vertical face makes approaches gradual.
        let mut y = v.clone();
        for z in 0..H {
            for x in 0..W {
                let h = v[z * W + x];
                if h <= -11. {
                    continue;
                }
                for b in z.saturating_sub(14)..=(z + 14).min(H - 1) {
                    for a in x.saturating_sub(14)..=(x + 14).min(W - 1) {
                        let d = (a as f32 - x as f32).hypot(b as f32 - z as f32);
                        y[b * W + a] = y[b * W + a].max(h - 1.6 * (d - 1.42).max(0.) / S);
                    }
                }
            }
        }
        Self { y, guide }
    }
    fn level(&self, p: Vec3) -> f32 {
        let u = (p.x + 18.) * S - 0.5;
        let v = (p.z + 19.) * S - 0.5;
        if u < 0. || v < 0. || u >= (W - 1) as f32 || v >= (H - 1) as f32 {
            return -12.;
        }
        let i = u as usize + W * v as usize;
        let row = |i: usize| self.y[i] + u.fract() * (self.y[i + 1] - self.y[i]);
        row(i) + (row(i + W) - row(i)) * v.fract()
    }
    pub fn deficit(&self, p: Vec3, f: &Fish, scale: f32) -> f32 {
        let len = f.shown_len(scale);
        let mut lack = -100f32;
        for k in -3..=3 {
            let q = p + f.fwd * (k as f32 * 0.16 * len);
            let height = self.level(q) + 0.085 + 0.17 * len;
            lack = lack.max(height - q.y);
        }
        // Give the foreground resident a quiet patch of water.
        let ease = (1. - (p.x / 3.7).powi(2) - ((p.z - 1.5) / 3.3).powi(2)).clamp(0., 1.);
        lack.max(-5.9 + 2.48 * ease + 0.17 * len - p.y)
    }
}
