//! Cull complete water patches. The same 497 x 497 vertices and shared edges
//! are used everywhere, including the two opposing waterline cameras.
use super::*;
use std::ops::Range;

const HALF: u32 = 248;
const SIDE: u32 = HALF * 2 + 1;
const PATCH: u32 = 16;
const ACROSS: u32 = (SIDE - 1) / PATCH;
const SPAN: u32 = PATCH * PATCH * 6;
const COUNT: u32 = SPAN * ACROSS * ACROSS;

pub(super) struct Grid {
    model: Draw,
    edges: [f32; ACROSS as usize + 1],
    runs: Vec<Range<u32>>,
}

fn offset(i: u32) -> f32 {
    let a = i as f32 - HALF as f32;
    a.signum() * ((a.abs() * (0.0368 * 198. / HALF as f32)).exp() - 1.) * 0.98
}

fn indices() -> Vec<u32> {
    let mut ids = Vec::with_capacity(COUNT as usize);
    for row in 0..ACROSS {
        for col in 0..ACROSS {
            for z in 1..=PATCH {
                for x in 1..=PATCH {
                    let a = (row * PATCH + z) * SIDE + col * PATCH + x;
                    ids.extend([a - SIDE - 1, a - SIDE, a, a - SIDE - 1, a, a - 1]);
                }
            }
        }
    }
    ids
}

fn edges() -> [f32; ACROSS as usize + 1] {
    std::array::from_fn(|n| offset(n as u32 * PATCH))
}

fn select(
    edges: &[f32],
    eye: Vec3,
    rain: f32,
    runs: &mut Vec<Range<u32>>,
    mut visible: impl FnMut(Vec3, Vec3) -> bool,
) -> u64 {
    // shared.wgsl sea_wave is a weather amplitude times four weighted
    // harmonics. Exposure is at most 1, and there is no lateral displacement.
    let height = (0.16 + 0.43 * rain).abs() * (1. + 0.47 + 0.22 + 0.09) + 0.04;
    let mut index = 0;
    let mut submitted = 0;
    for z in edges.windows(2) {
        for x in edges.windows(2) {
            let lo = vec3(eye.x + x[0] - 0.01, -height, eye.z + z[0] - 0.01);
            let hi = vec3(eye.x + x[1] + 0.01, height, eye.z + z[1] + 0.01);
            if visible(lo, hi) {
                submitted += SPAN;
                if let Some(run) = runs.last_mut().filter(|r| r.end == index) {
                    run.end += SPAN;
                } else {
                    runs.push(index..index + SPAN);
                }
            }
            index += SPAN;
        }
    }
    u64::from(submitted / 3)
}

impl Grid {
    pub(super) fn new(d: &wgpu::Device) -> Self {
        let mut vertices = Vec::with_capacity((SIDE * SIDE) as usize);
        for z in 0..SIDE {
            for x in 0..SIDE {
                vertices.push([offset(x), offset(z)]);
            }
        }
        Self {
            model: Draw::new(d, &vertices, &indices()),
            edges: edges(),
            runs: Vec::with_capacity(ACROSS as usize * 2),
        }
    }
    pub(super) fn prepare(&mut self, cam: Camera, view: &sectors::View) -> u64 {
        self.runs.clear();
        if !view.check_surfaces() {
            self.runs.push(0..self.model.count);
            return u64::from(self.model.count / 3);
        }
        select(&self.edges, cam.eye, cam.rain, &mut self.runs, |lo, hi| {
            view.surface_visible(lo, hi)
        })
    }
    pub(super) fn draw(&self, p: &mut wgpu::RenderPass<'_>) {
        p.set_vertex_buffer(0, self.model.vb.slice(..));
        p.set_index_buffer(self.model.ib.slice(..), wgpu::IndexFormat::Uint32);
        for run in &self.runs {
            p.draw_indexed(run.clone(), 0, 0..1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tiled_ocean_keeps_each_original_quad_and_diagonal_once() {
        let mut seen = vec![false; (SIDE * SIDE) as usize];
        let ids = indices();
        assert_eq!(ids.len(), ((SIDE - 1) * (SIDE - 1) * 6) as usize);
        for (k, block) in ids.chunks_exact(SPAN as usize).enumerate() {
            for face in block.chunks_exact(6) {
                let a = face[2];
                assert_eq!(face, [a - SIDE - 1, a - SIDE, a, a - SIDE - 1, a, a - 1]);
                let (x, z) = (a % SIDE, a / SIDE);
                assert!(x > 0 && z > 0 && z < SIDE);
                assert_eq!(((z - 1) / PATCH * ACROSS + (x - 1) / PATCH) as usize, k);
                assert!(!std::mem::replace(&mut seen[a as usize], true));
            }
        }
    }

    #[test]
    fn storm_bounds_cover_all_crests_and_merge_adjacent_draws() {
        let mut runs = vec![];
        let eye = vec3(150., -12., -875.);
        let n = select(&edges(), eye, 1., &mut runs, |lo, hi| {
            assert!(lo.y < -1.051 && hi.y > 1.051);
            assert!(lo.x < hi.x && lo.z < hi.z);
            true
        });
        assert_eq!(n, 492032);
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0], 0..COUNT);
        runs.clear();
        let n = select(&edges(), eye, 0., &mut runs, |lo, hi| {
            lo.z <= eye.z && hi.z >= eye.z
        });
        assert_eq!(n, u64::from(SPAN * ACROSS / 3));
        assert_eq!(runs.len(), 1);
    }
}
