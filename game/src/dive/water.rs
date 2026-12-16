//! Clearance around the rendered meshes, with a real three-dimensional
//! navigation volume. A height map would incorrectly seal the arch.
use super::*;
use crate::scene::{env::wreck, Reef};
use glam::IVec3;

const GRID: Vec3 = Vec3::new(-18., -8., -426.);
const LO: Vec3 = Vec3::new(-17., -7., -425.);
const HI: Vec3 = Vec3::new(19., 4.8, 18.);
const NX: usize = 191;
const NY: usize = 70;
const NZ: usize = 2226;
const PLANE: usize = NX * NY;
const N: usize = PLANE * NZ;
const STRIDES: [usize; 3] = [1, NX, PLANE];
const SCALE: f32 = 5.;
const LIMIT: f32 = 2.80; // grid units, enough for the corners of the near plane
const NO: u32 = u32::MAX;

fn slot(c: IVec3) -> usize {
    c.x as usize + c.y as usize * NX + c.z as usize * PLANE
}
fn grid(p: Vec3) -> Vec3 {
    (p - GRID) * SCALE
}
fn index(p: Vec3) -> usize {
    slot(grid(p).round().as_ivec3())
}
fn point(i: usize) -> Vec3 {
    GRID + Vec3::new((i % NX) as f32, (i / NX % NY) as f32, (i / PLANE) as f32) / SCALE
}

pub(crate) struct Water {
    distance: Vec<f32>, // truncated Euclidean distance to the solid cells
    parent: Vec<u32>,   // predecessor in the water connected to the home camera
}

fn paint(field: &mut [u8], lo: Vec3, hi: Vec3) {
    let min = grid(lo).round().as_ivec3().max(IVec3::ZERO);
    let max =
        grid(hi)
            .round()
            .as_ivec3()
            .min(IVec3::new(NX as i32 - 1, NY as i32 - 1, NZ as i32 - 1));
    if min.cmpgt(max).any() {
        return;
    }
    for z in min.z..=max.z {
        for y in min.y..=max.y {
            let start = slot(IVec3::new(min.x, y, z));
            field[start..=start + (max.x - min.x) as usize].fill(0);
        }
    }
}

impl Water {
    pub(super) fn bake(scene: &Scenery) -> Self {
        let mut raw = vec![36u8; N];
        let id = Reef::Moonveil as usize;
        let berth = Vec3::from_slice(&wreck::berth(Reef::Moonveil, 0));
        for range in [
            scene.floors[id].clone(),
            scene.floor_indices..scene.bare_indices,
            scene.gardens[id].clone(),
        ] {
            for tri in scene.idx[range.start as usize..range.end as usize].chunks_exact(3) {
                let a = &scene.verts[tri[0] as usize];
                let mat = a.col[3];
                // Animated residents have no world-space location in the static mesh.
                if mat >= 30. || mat == 11. || (a.sway[3] <= -10. && a.sway[3] != -10. - id as f32)
                {
                    continue;
                }
                let mut lo = Vec3::splat(f32::INFINITY);
                let mut hi = -lo;
                for &i in tri {
                    let v = &scene.verts[i as usize];
                    let mut p = Vec3::from(v.pos);
                    let w = v.sway[0].abs();
                    let (minus, plus) = if mat == 8. {
                        p += berth;
                        let gust = Vec3::new(0.06, 0.14, 0.39) * w * w;
                        (gust, gust)
                    } else if mat != 0. && w > 0. {
                        // Match the extreme sway and the positive current in env.wgsl.
                        (
                            Vec3::new(0.68, 0.15, 0.30) * w,
                            Vec3::new(2.08, 0., 0.30) * w,
                        )
                    } else {
                        (Vec3::ZERO, Vec3::ZERO)
                    };
                    lo = lo.min(p - minus);
                    hi = hi.max(p + plus);
                }
                paint(&mut raw, lo, hi);
            }
        }
        // Regent's full walking corridor including antennae and claws.
        paint(
            &mut raw,
            Vec3::new(1.9, -4.98, -55.3),
            Vec3::new(6.45, -3.85, -50.6),
        );
        // Moss patrols the broad basalt shelf below the forest entrance.
        paint(
            &mut raw,
            Vec3::new(0.9, -5., -107.9),
            Vec3::new(5.1, -3.62, -104.3),
        );
        // Allow Skipper's antennae to sweep past both ends of the ledge.
        paint(
            &mut raw,
            Vec3::new(1.65, -5., -164.58),
            Vec3::new(6.38, -3.62, -158.52),
        );
        // Poppy's sideways path uses the entire sand pad including her claws.
        paint(
            &mut raw,
            Vec3::new(1.68, -4., -233.35),
            Vec3::new(6.48, -2.93, -230.5),
        );
        // Cinder on the ember shelf, including the outside of both pincers.
        paint(
            &mut raw,
            Vec3::new(1.77, -5.17, -309.16),
            Vec3::new(6.62, -3.97, -306.1),
        );
        // Tuft's antennae and claws sweep the soft sediment beside the clock.
        paint(
            &mut raw,
            Vec3::new(1.73, -5.26, -389.24),
            Vec3::new(6.62, -4.02, -386.03),
        );
        for node in scene.trails[id].nodes.iter() {
            let p = Vec3::from_slice(node);
            paint(
                &mut raw,
                p - Vec3::new(1.1, 0.2, 1.1),
                p + Vec3::new(1.1, 0.92, 1.1),
            );
        }
        // A separable squared distance transform, truncated at six cells. The
        // gradient gives a sliding normal at curved edges without per-frame
        // traversal of the millions of source triangles.
        let mut temp = raw.clone();
        for (stride, len) in STRIDES.into_iter().zip([NX, NY, NZ]) {
            for i in 0..N {
                let at = i / stride % len;
                let mut d = raw[i];
                let mut j = 1;
                while j * j < d as usize {
                    let sq = (j * j) as u8;
                    if j <= at {
                        d = d.min(raw[i - j * stride] + sq);
                    }
                    if at + j < len {
                        d = d.min(raw[i + j * stride] + sq);
                    }
                    j += 1;
                }
                temp[i] = d;
            }
            std::mem::swap(&mut raw, &mut temp);
        }
        drop(temp);
        let distance = raw
            .into_iter()
            .map(|v| (v as f32).sqrt())
            .collect::<Vec<_>>();
        let mut parent = vec![NO; N];
        let home = index(HOME);
        parent[home] = home as u32;
        let mut q = std::collections::VecDeque::new();
        q.push_back(home);
        // Six-connected flood prevents cutting diagonally through solid cells.
        // A separate band allows subcell motion at the edge of the safe region.
        while let Some(i) = q.pop_front() {
            let cell = [i % NX, i / NX % NY, i / PLANE];
            for k in 0..3 {
                let edge = [NX, NY, NZ][k] - 6;
                let step = STRIDES[k];
                for j in [
                    if cell[k] > 5 { i - step } else { i },
                    if cell[k] < edge { i + step } else { i },
                ] {
                    if parent[j] == NO && distance[j] >= LIMIT {
                        parent[j] = i as u32;
                        q.push_back(j);
                    }
                }
            }
        }
        Self { distance, parent }
    }
    pub(crate) fn clear(&self, p: Vec3) -> bool {
        p.cmpge(LO).all()
            && p.cmple(HI).all()
            && self.parent[index(p)] != NO
            && self.distance_at(p) >= LIMIT
    }
    #[cfg(test)]
    pub(super) fn free(&self, p: Vec3) -> bool {
        p.cmpge(LO).all() && p.cmple(HI).all() && self.distance_at(p) >= LIMIT - 0.24
    }
    pub(crate) fn room(&self, p: Vec3) -> f32 {
        let q = p.clamp(LO, HI);
        let edge = (p - LO).min(HI - p).min_element();
        (self.distance_at(q) * 0.20 - 0.56).min(edge)
    }
    fn distance_at(&self, p: Vec3) -> f32 {
        let c = grid(p);
        let f = c.fract();
        let i = slot(c.as_ivec3());
        let row = |i: usize| self.distance[i] * (1. - f.x) + f.x * self.distance[i + 1];
        let slab = |i: usize| row(i) * (1. - f.y) + f.y * row(i + NX);
        slab(i) * (1. - f.z) + slab(i + PLANE) * f.z
    }
    pub(crate) fn reachable(&self, p: Vec3) -> Vec3 {
        let p = p.clamp(LO, HI);
        if self.clear(p) {
            return p;
        }
        let mut cost = f32::MAX;
        let mut best = HOME;
        for (i, &via) in self.parent.iter().enumerate() {
            if via == NO {
                continue;
            }
            let q = point(i);
            let a = (q - p) * Vec3::new(1.1, 1., 1.1);
            let score = a.length_squared() + 0.08 * (6. - self.distance[i]);
            if score < cost && self.clear(q) {
                best = q;
                cost = score;
            }
        }
        best
    }
    pub(crate) fn move_eye(&self, p: &mut Vec3, v: &mut Vec3, dt: f32) -> bool {
        let n = (v.length() * dt / 0.046).ceil().max(1.) as u32;
        let mut blocked = false;
        for _ in 0..n {
            let delta = *v * (dt / n as f32);
            let trial = (*p + delta).clamp(LO, HI);
            if trial != *p + delta {
                blocked = true;
            }
            if self.clear(trial) {
                *p = trial;
                continue;
            }
            blocked = true;
            let gradient = |axis: Vec3| {
                self.distance_at(trial + axis * 0.13) - self.distance_at(trial - axis * 0.13)
            };
            let norm = Vec3::new(gradient(Vec3::X), gradient(Vec3::Y), gradient(Vec3::Z))
                .normalize_or_zero();
            let tangent = delta - norm * norm.dot(delta).min(0.);
            let next = (*p + tangent).clamp(LO, HI);
            if self.clear(next) {
                *p = next;
            } else {
                for k in [0, 2, 1] {
                    let mut q = *p;
                    q[k] = trial[k];
                    if self.clear(q) {
                        *p = q
                    }
                }
            }
            *v -= norm * norm.dot(*v).min(0.);
        }
        blocked
    }
    fn line(&self, p: Vec3, q: Vec3) -> bool {
        let n = (p.distance(q) / 0.036).ceil().max(1.) as usize;
        (1..=n)
            .rev()
            .all(|j| self.clear(p.lerp(q, j as f32 / n as f32)))
    }
    // Pull taut the connected path after the user elects to leave a dive.
    // Avoid reversing the entire swim if they spent ages circling the reef.
    pub(super) fn route(&self, p: Vec3, goal: Vec3) -> Vec<Vec3> {
        // Validate both endpoints before walking the flood tree. A new
        // prop may overlap a pose saved against a previous version.
        let p = self.reachable(p);
        let goal = self.reachable(goal);
        let mut raw = Vec::new();
        let mut i = index(p);
        while self.parent[i] != i as u32 {
            raw.push(point(i));
            i = self.parent[i] as usize;
        }
        raw.push(point(i));
        // All home rails share a flood tree. Trim the common tail before
        // checking line of sight to avoid detouring through the old cove.
        if goal != HOME {
            let mut j = index(goal);
            let mut other = vec![point(j)];
            while self.parent[j] != j as u32 {
                j = self.parent[j] as usize;
                other.push(point(j));
            }
            while raw.len() > 1 && other.len() > 1 && raw[raw.len() - 2] == other[other.len() - 2] {
                raw.pop();
                other.pop();
            }
            other.pop();
            raw.extend(other.into_iter().rev());
        }
        raw.push(goal);
        let mut path = vec![];
        let mut previous = p;
        let mut start = 0;
        while start < raw.len() {
            let j = (start..raw.len())
                .rev()
                .find(|&j| self.line(previous, raw[j]))
                .unwrap_or(start);
            previous = raw[j];
            path.push(previous);
            start = j + 1;
        }
        path.reverse();
        path
    }
}
