//! Projected animal extent, measured in pixels of the internal render target.
//! Only the previous frame's visible IDs participate in hysteresis. This state
//! belongs to the renderer, separate from persistent territory or behaviour.
use glam::Vec3;
use std::collections::HashMap;
use std::ops::Range;

pub(in crate::island) const LEVELS: usize = 3;

#[derive(Default)]
pub(in crate::island) struct Selector {
    last: HashMap<u64, usize>,
    visible: HashMap<u64, usize>,
    force_full: bool,
}
impl Selector {
    pub(in crate::island) fn begin(&mut self, force_full: bool) {
        std::mem::swap(&mut self.last, &mut self.visible);
        self.visible.clear();
        self.force_full = force_full;
    }
    pub(in crate::island) fn level(&mut self, id: u64, pixels: f32) -> usize {
        let previous = self.last.get(&id).copied();
        let threshold = |edge, nominal| match previous {
            Some(k) if k <= edge => nominal * 0.88,
            Some(_) => nominal * 1.12,
            None => nominal,
        };
        let k = if pixels >= threshold(0, 124.) {
            0
        } else if pixels >= threshold(1, 33.) {
            1
        } else {
            2
        };
        self.visible.insert(id, k);
        // A reference capture must not bias the next automatic selection.
        if self.force_full {
            0
        } else {
            k
        }
    }
}

// Count the exact index ranges submitted in the color pass. Shadows baked
// into body buffers count once. Motion-vector redraws are excluded.
pub(in crate::island) fn tally(total: &mut [u64; 5], tier: usize, n: usize, full: u32, shown: u32) {
    total[0] += u64::from(full / 3) * n as u64;
    total[1] += u64::from(shown / 3) * n as u64;
    total[2 + tier] += n as u64;
}

// Bins are ordered by species, then mesh detail. The simulation writes each
// visible animal once, without re-running interpolation or contacts per tier.
pub(in crate::island) struct Bins<const N: usize> {
    selector: Selector,
    groups: Vec<Vec<[[f32; 4]; N]>>,
    pub(in crate::island) data: Vec<[[f32; 4]; N]>,
    pub(in crate::island) ranges: Vec<Range<u32>>,
}
impl<const N: usize> Bins<N> {
    pub(in crate::island) fn new(species: usize, max: usize) -> Self {
        let count = species * LEVELS;
        Self {
            selector: Selector::default(),
            groups: vec![vec![]; count],
            data: Vec::with_capacity(max),
            ranges: vec![0..0; count],
        }
    }

    pub(in crate::island) fn begin(&mut self, force_full: bool) {
        self.selector.begin(force_full);
        for group in &mut self.groups {
            group.clear();
        }
    }
    pub(in crate::island) fn push(
        &mut self,
        eye: Vec3,
        focal: f32,
        kind: usize,
        id: u64,
        span: f32,
        pose: [[f32; 4]; N],
    ) {
        let [x, y, z, scale] = pose[0];
        let pixels = focal * scale * span / Vec3::new(x, y, z).distance(eye).max(0.01);
        let tier = self.selector.level(id, pixels);
        self.groups[kind * LEVELS + tier].push(pose);
    }

    pub(in crate::island) fn pack(&mut self) {
        self.data.clear();
        for (range, poses) in self.ranges.iter_mut().zip(&self.groups) {
            let start = self.data.len() as u32;
            self.data.extend_from_slice(poses);
            *range = start..self.data.len() as u32;
        }
    }
    pub(in crate::island) fn costs(&self, indices: impl Fn(usize) -> u32) -> [u64; 5] {
        let mut total = [0; 5];
        for (i, range) in self.ranges.iter().enumerate() {
            let level = i % LEVELS;
            tally(
                &mut total,
                level,
                range.len(),
                indices(i - level),
                indices(i),
            );
        }
        total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_do_not_oscillate_and_small_individuals_keep_their_own_detail() {
        let mut s = Selector::default();
        for (px, tier) in [
            (180., 0),
            (120., 0),
            (100., 1),
            (130., 1),
            (140., 0),
            (20., 2),
            (36., 2),
            (38., 1),
            (30., 1),
            (27., 2),
        ] {
            s.begin(false);
            assert_eq!(s.level(71, px), tier);
            assert_eq!(s.level(33, 20.), 2);
        }
        s.begin(false);
        s.begin(false);
        assert_eq!(s.level(33, 35.), 1);
    }

    #[test]
    fn batching_preserves_poses_and_responds_to_zoom_and_body_size() {
        let mut b = Bins::new(2, 3);
        let poses = [0.1, 0.5, 1.5].map(|scale| [[0., 0., 8., scale], [0.12, 0., 0.83, 0.4]]);
        for focal in [800., 1600.] {
            b.begin(false);
            for (j, p) in poses.iter().enumerate() {
                b.push(Vec3::ZERO, focal, j % 2, j as u64, 1.4, *p);
            }
            b.pack();
            assert_eq!(b.data, [poses[2], poses[0], poses[1]]);
            assert_eq!(b.ranges[0], 0..1);
            assert_eq!(b.ranges[2], 1..2);
            assert_eq!(b.ranges[if focal > 1000. { 3 } else { 4 }], 2..3);
        }
        b.begin(false);
        b.pack();
        assert!(b.data.is_empty() && b.ranges.iter().all(|r| r.is_empty()));
    }

    #[test]
    fn reference_capture_counts_every_instance_without_biasing_the_next_selection() {
        let mut b = Bins::new(2, 3);
        let indices = |i: usize| [300, 120, 30, 120, 60, 12][i];
        for full in [false, true, false] {
            b.begin(full);
            let pose = [[0., 0., 10., 1.]];
            b.push(Vec3::ZERO, 100., 0, 10, 1., pose);
            b.push(Vec3::ZERO, 100., 0, 11, 1., pose);
            b.push(
                Vec3::ZERO,
                if full { 1200. } else { 1100. },
                1,
                12,
                1.,
                pose,
            );
            b.pack();
            assert_eq!(
                b.costs(indices),
                if full {
                    [240, 240, 3, 0, 0]
                } else {
                    [240, 40, 0, 1, 2]
                }
            );
        }
    }
}
