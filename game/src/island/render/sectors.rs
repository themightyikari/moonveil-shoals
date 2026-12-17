//! Bin static triangles once, on load. A batch bound encloses the full
//! sweep of fins, blades, bubbles and circular fish courses.
use super::*;
pub(super) struct Batch {
    parts: Vec<Part>,
    levels: [std::ops::Range<u32>; 3],
    last: std::cell::Cell<usize>,
    lo: Vec3,
    hi: Vec3,
}
// Large sectors can contain many unrelated plants, terrain shelves or
// trees. Keep their existing index order and LOD welds. An endpoint at
// each tier maps a source span to exactly its surviving triangles.
const PART: usize = 768 * 3;
const HEAVY: usize = 4096 * 3;
struct Part {
    lo: Vec3,
    hi: Vec3,
    rigid: bool,
    end: [u32; 3],
}
impl Part {
    fn visible(&self, view: &View) -> bool {
        if !self.rigid {
            return view.sees(self.lo, self.hi);
        }
        // Keep the original distance/fog policy. Only tighten projection
        // for the static branch of vs_land. The original box includes a
        // 1.10 m motion allowance plus 0.25 m to cover welded LOD edges.
        // Leave the latter and 0.03 m of rasterisation slack intact.
        let inset = Vec3::splat(1.07);
        !fully_fogged(view.cam.eye, self.lo, self.hi)
            && view.surface_visible(self.lo + inset, self.hi - inset)
    }
}
pub(super) struct View {
    haze: bool,
    cover: Option<std::sync::Arc<occlusion::Mask>>,
    clip: Option<Mat4>,
    occluded: std::cell::Cell<[u64; 2]>,
    cam: Camera,
    pub(super) pixels: f32,
    pub(super) full: bool,
    stats: std::cell::Cell<[u64; 5]>,
    planes: [Vec3; 5],
}
impl View {
    pub(super) fn new(cam: Camera, w: u32, h: u32) -> Self {
        let d = cam.dir();
        let side = d.cross(Vec3::Y).normalize_or_zero();
        let up = side.cross(d);
        let v = d * (cam.fov.to_radians() * 0.5).tan();
        let u = v * (w as f32 / h as f32);
        Self {
            cam,
            cover: None,
            clip: None,
            haze: false,
            occluded: Default::default(),
            pixels: h as f32 * 0.5 / (cam.fov.to_radians() * 0.5).tan(),
            full: full_geometry(),
            stats: Default::default(),
            planes: [d, u + side, u - side, v + up, v - up],
        }
    }
    pub(super) fn sees(&self, lo: Vec3, hi: Vec3) -> bool {
        self.in_frame(lo, hi) && !self.hidden(lo, hi)
    }
    pub(super) fn prepare_cover(&mut self, cache: &mut occlusion::Cache, state: &Frame) {
        if !self.full {
            self.haze = cache.enabled();
            self.clip = self.haze.then(|| Mat4::from_cols_array_2d(&state.vp));
            self.cover = cache.prepare(self.cam.eye, state.vp);
        }
    }
    // The distant seabed and waves are both inputs to refraction. Keep
    // their depth in fog and check the submitted lens, including jitter.
    pub(super) fn surface_visible(&self, lo: Vec3, hi: Vec3) -> bool {
        let Some(matrix) = self.clip else { return true };
        let p = matrix * ((lo + hi) * 0.5).extend(1.);
        let r = (hi - lo) * 0.5;
        let b = matrix.x_axis.abs() * r.x + matrix.y_axis.abs() * r.y + matrix.z_axis.abs() * r.z;
        let w = p.w + b.w + 0.01;
        p.x.abs() <= w + b.x
            && p.y.abs() <= w + b.y
            && p.z + b.z >= -0.01
            && !self.cover.as_ref().is_some_and(|m| m.hidden(lo, hi))
    }
    pub(super) fn check_surfaces(&self) -> bool {
        self.clip.is_some()
    }
    pub(super) fn cover_counts(&self) -> [u64; 3] {
        let [b, t] = self.occluded.get();
        [self.cover.as_ref().map_or(0, |m| m.covered() as u64), b, t]
    }
    fn hidden(&self, lo: Vec3, hi: Vec3) -> bool {
        (self.haze && fully_fogged(self.cam.eye, lo, hi))
            || self.cover.as_ref().is_some_and(|m| m.hidden(lo, hi))
    }
    pub(super) fn in_frame(&self, lo: Vec3, hi: Vec3) -> bool {
        let c = (lo + hi) * 0.5 - self.cam.eye;
        let r = (hi - lo) * 0.5;
        // The fog integral only saturates if the entire path is submerged.
        // Keep above-water islets at full horizon distance.
        if self.cam.eye.y < -0.7
            && hi.y < -0.65
            && (c.abs() - r).max(Vec3::ZERO).length_squared() > 202. * 202.
        {
            return false;
        }
        self.planes
            .iter()
            .all(|n| c.dot(*n) + r.dot(n.abs()) > -0.01)
    }
}
// Both ends must stay below the trough of the waves. water_fog reaches
// the sky's sea_haze by 60 m. Keep 16 m extra around the transition.
fn fully_fogged(eye: Vec3, lo: Vec3, hi: Vec3) -> bool {
    eye.y < -1.4 && hi.y < -1.4 && eye.distance_squared(eye.clamp(lo, hi)) > 76. * 76.
}

#[test]
fn haze_keeps_near_faces_and_air_paths() {
    let p = vec3(0., -12., 0.);
    let lo = vec3(77., -16., -6.);
    let hi = vec3(95., -3., 5.);
    assert!(fully_fogged(p, lo, hi));
    assert!(!fully_fogged(p, lo.with_x(76.), hi));
    assert!(!fully_fogged(p, lo, hi.with_y(-1.39)));
    assert!(!fully_fogged(p.with_y(-1.4), lo, hi));
    assert!(!fully_fogged(p, lo, hi.with_y(5.)));
}

pub(super) fn full_geometry() -> bool {
    static LOCK: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *LOCK.get_or_init(|| std::env::args().any(|arg| arg == "--full-geometry"))
}
impl View {
    pub(super) fn costs(&self) -> [u64; 5] {
        self.stats.get()
    }
    pub(super) fn record(&self, level: usize, source: u32, shown: u32) {
        let mut s = self.stats.get();
        s[0] += u64::from(source / 3);
        s[1] += u64::from(shown / 3);
        s[2 + level] += 1;
        self.stats.set(s);
    }
}
/// Bound the displacement of each collapsed edge rather than requesting a
/// fixed percentage. Union only *connected* vertices of one material in one
/// cell. Never weld crossing fronds, separate objects or neighbouring stones.
/// Triangles spanning sectors pin their vertices at every detail level.
const LOCKED: u32 = u32::MAX;
fn root(ids: &mut [u32], mut a: u32) -> u32 {
    while ids[a as usize] != a {
        let b = ids[a as usize];
        ids[a as usize] = ids[b as usize];
        a = b;
    }
    a
}
// Shared batches carry the animation contract on each vertex. Only reduce
// the parts that move as a unit. The outer valve, foot, trailing ribbons,
// and joints with changing weights always retain their original indices.
fn rig_step(v: &Vertex, coarse: bool) -> f32 {
    let m = v.mat;
    if m == 13. {
        // The crustacean's carapace, never the moving limbs.
        if v.aux.abs() >= 1. {
            return 0.;
        }
        return (v.motion[3] / 1024.).fract() * if coarse { 0.086 } else { 0.037 };
    }
    if m == 12. {
        if v.aux != 0. || v.col[2] % 4096. >= 2560. {
            return 0.;
        }
        return v.motion[3].abs() * if coarse { 0.33 } else { 0.18 };
    }
    if m == 24. {
        return if coarse { 0.056 } else { 0.029 };
    }
    if m == 72. || m == 74. || m == 75. {
        return v.motion[1].abs() * if coarse { 0.09 } else { 0.04 };
    }
    // Rigid centre of a star, shell of a snail, seahorse trunk and eel.
    // Only allow adjacent vertices with exactly matching swim weights.
    if (m == 70. || m == 71. || m == 77. || m == 78. || m == 79.)
        && v.motion[3] == 0.
        && v.aux == 0.
    {
        return v.motion[1].abs() * if coarse { 0.061 } else { 0.028 };
    }
    0.
}
fn flight_sweep(v: &Vertex, p: Vec3) -> (Vec3, Vec3) {
    if v.mat == 24. {
        let [x, z, _, omega] = v.motion;
        let r = 5.31 / omega.abs().max(0.01) + 0.86;
        (vec3(x, p.y, z), vec3(r, 1.6, r))
    } else {
        (p, Vec3::splat(1.15))
    }
}
fn compact(
    v: &[Vertex],
    source: &[u32],
    dst: &mut Vec<u32>,
    ids: &mut [u32],
    step: f32,
    parts: &mut [Part],
    level: usize,
) {
    // First vertex in a component wins. The original vertex keeps UV, wind,
    // colour, normal and material together. No averaged animation IDs.
    for tri in source.chunks_exact(3) {
        let a = &v[tri[0] as usize];
        if a.mat < 1.01 {
            continue;
        }
        let rig = (9.5..25.).contains(&a.mat) || (70.0..94.).contains(&a.mat);
        let step = if rig {
            rig_step(a, step > 0.1).min(step)
        } else {
            step
        };
        if step <= 0. {
            continue;
        }
        let inv = 1. / step;
        for (i, j) in [(0, 1), (1, 2), (2, 0)] {
            let x = tri[i];
            let y = tri[j];
            if ids[x as usize] == LOCKED || ids[y as usize] == LOCKED {
                continue;
            }
            let x = root(ids, x);
            let y = root(ids, y);
            if x == y {
                continue;
            }
            let l = &v[x as usize];
            let r = &v[y as usize];
            if l.mat != r.mat
                || (rig
                    && (l.mat != a.mat
                        || l.motion != r.motion
                        || l.motion != a.motion
                        || l.aux != r.aux
                        || l.aux != a.aux
                        || rig_step(l, true) <= 0.
                        || rig_step(r, true) <= 0.))
            {
                continue;
            }
            let diff = Vec3::from(l.p) - Vec3::from(r.p);
            if diff.length_squared() > step * step {
                continue;
            }
            if (Vec3::from(l.p) * inv).floor() != (Vec3::from(r.p) * inv).floor() {
                continue;
            }
            // Do not collapse the two faces of a thin wall together.
            if Vec3::from(l.n).dot(Vec3::from(r.n)) < (if rig { 0.78 } else { -0.15 }) {
                continue;
            }
            ids[x.max(y) as usize] = x.min(y);
        }
    }
    for (part, segment) in source.chunks(PART).enumerate() {
        for tri in segment.chunks_exact(3) {
            let mut map = |i: u32| {
                if ids[i as usize] == LOCKED {
                    i
                } else {
                    root(ids, i)
                }
            };
            let (a, b, c) = (map(tri[0]), map(tri[1]), map(tri[2]));
            if a != b && a != c && b != c {
                dst.extend([a, b, c]);
            }
        }
        if let Some(section) = parts.get_mut(part) {
            section.end[level] = dst.len() as u32;
        }
    }
    for &i in source {
        if ids[i as usize] != LOCKED {
            ids[i as usize] = i;
        }
    }
}
fn choose(previous: usize, pixels: f32) -> usize {
    let close = if previous == 0 { 20. } else { 23. };
    let middle = if previous == 2 { 8.8 } else { 7.5 };
    if pixels > close {
        0
    } else if pixels > middle {
        1
    } else {
        2
    }
}
/// The cached shadow follows the light, not the view. Include off-camera
/// casters whose conservative boxes overlap the orthographic shadow volume.
pub(super) struct SunView {
    projection: glam::Mat4,
    middle: Vec3,
    full: bool,
}
impl SunView {
    pub(super) fn new(light: [[f32; 4]; 4], cam: Camera, full: bool) -> Self {
        Self {
            projection: glam::Mat4::from_cols_array_2d(&light),
            middle: cam.shadow_center(),
            full,
        }
    }
    pub(super) fn touches(&self, lo: Vec3, hi: Vec3) -> bool {
        let m = self.projection;
        let p = m * ((lo + hi) * 0.5).extend(1.);
        let r = (hi - lo) * 0.5;
        let bound = m.x_axis.abs() * r.x + m.y_axis.abs() * r.y + m.z_axis.abs() * r.z;
        p.x.abs() <= p.w + bound.x
            && p.y.abs() <= p.w + bound.y
            && p.z >= -bound.z
            && p.z <= p.w + bound.z
    }
}
impl Draw {
    pub(super) fn shadows(&self, p: &mut wgpu::RenderPass<'_>, view: &SunView, id: u32) {
        p.set_vertex_buffer(0, self.vb.slice(..));
        p.set_index_buffer(self.ib.slice(..), wgpu::IndexFormat::Uint32);
        if self.batches.is_empty() || view.full {
            p.draw_indexed(0..self.count, 0, id..id + 1);
            return;
        }
        let mut run = 0..0;
        for b in &self.batches {
            if !view.touches(b.lo, b.hi) {
                continue;
            }
            let d = view.middle.distance_squared(view.middle.clamp(b.lo, b.hi));
            let tier = if d < 74. * 74. {
                0
            } else if d < 170. * 170. {
                1
            } else {
                2
            };
            let range = &b.levels[tier];
            if range.is_empty() {
                continue;
            }
            if run.end != range.start {
                if !run.is_empty() {
                    p.draw_indexed(run, 0, id..id + 1);
                }
                run = range.clone();
            } else {
                run.end = range.end;
            }
        }
        if !run.is_empty() {
            p.draw_indexed(run, 0, id..id + 1);
        }
    }
}
#[test]
fn casters_must_intersect_light_depth_and_width() {
    let view = SunView {
        projection: glam::Mat4::IDENTITY,
        middle: Vec3::ZERO,
        full: false,
    };
    assert!(view.touches(Vec3::splat(-2.), Vec3::splat(2.)));
    assert!(view.touches(vec3(-2., -2., -2.), vec3(0., 0., 0.1)));
    for d in [Vec3::Z, Vec3::X, Vec3::Y, -Vec3::Z] {
        assert!(!view.touches(d * 3. - Vec3::ONE, d * 3. + Vec3::ONE));
    }
}
impl Draw {
    pub(super) fn resident(d: &wgpu::Device, m: &mut Mesh) -> Self {
        if world::active().generator < 4 {
            return Self::new(d, &m.vtx, &m.idx);
        }
        let (batches, count) = partition(m, Vec3::ZERO);
        let mut g = Self::new(d, &m.vtx, &m.idx);
        g.count = count;
        g.batches = batches;
        g
    }
    pub(super) fn visible(&self, p: &mut wgpu::RenderPass<'_>, view: &View, id: u32) {
        p.set_vertex_buffer(0, self.vb.slice(..));
        p.set_index_buffer(self.ib.slice(..), wgpu::IndexFormat::Uint32);
        if self.batches.is_empty() {
            p.draw_indexed(0..self.count, 0, id..id + 1);
            view.record(0, self.count, self.count);
            return;
        }
        let mut run = 0..0;
        let mut append = |start: u32, end: u32| {
            if start == end {
                return;
            }
            if run.end != start {
                if !run.is_empty() {
                    p.draw_indexed(run.clone(), 0, id..id + 1);
                }
                run.start = start;
            }
            run.end = end;
        };
        // Record visible sectors once. A few near-to-far bands preserve
        // contiguous index runs within each band while letting rock and
        // foreground colonies mask the expensive material work behind them.
        let mut order = Vec::new();
        for (index, batch) in self.batches.iter().enumerate() {
            if !view.in_frame(batch.lo, batch.hi) {
                continue;
            }
            if view.hidden(batch.lo, batch.hi) {
                let [b, t] = view.occluded.get();
                view.occluded
                    .set([b + 1, t + (batch.levels[0].len() / 3) as u64]);
                continue;
            }
            let delta = view.cam.eye - view.cam.eye.clamp(batch.lo, batch.hi);
            let d = delta.length().max(1.);
            let band = if d < 9. {
                0
            } else if d < 24. {
                1
            } else if d < 52. {
                2
            } else if d < 110. {
                3
            } else {
                4
            };
            order.push((band, index, d));
        }
        order.sort_unstable_by_key(|&(band, index, _)| (band, index));
        for (_, index, d) in order {
            let batch = &self.batches[index];
            let pixels = view.pixels / d;
            let level = if view.full {
                0
            } else {
                choose(batch.last.get(), pixels)
            };
            if !view.full {
                batch.last.set(level);
            }
            let selected = &batch.levels[level];
            if view.haze && !batch.parts.is_empty() && !selected.is_empty() {
                let mut prev = 0;
                let mut raw = 0;
                let mut submitted = 0;
                let mut source = 0;
                let mut skipped = view.occluded.get();
                for part in &batch.parts {
                    let end = part.end[level];
                    let original = part.end[0] - raw;
                    if end > prev {
                        if part.visible(view) {
                            append(selected.start + prev, selected.start + end);
                            submitted += end - prev;
                            source += original;
                        } else {
                            skipped[0] += 1;
                            skipped[1] += u64::from(original / 3);
                        }
                    }
                    prev = end;
                    raw = part.end[0];
                }
                view.occluded.set(skipped);
                if submitted != 0 {
                    view.record(level, source, submitted);
                }
            } else {
                view.record(level, batch.levels[0].len() as u32, selected.len() as u32);
                append(selected.start, selected.end);
            }
        }
        if !run.is_empty() {
            p.draw_indexed(run, 0, id..id + 1);
        }
    }
}
/// The streamed variant runs on tile workers before handing a product to the
/// transfer queue. Bounds are in world space, vertices stay in tile space.
pub(super) fn partition(m: &mut Mesh, origin: Vec3) -> (Vec<Batch>, u32) {
    let modern = world::active().generator >= 11;
    let tile = origin != Vec3::ZERO;
    let stride = if tile {
        7
    } else if modern {
        36
    } else {
        24
    };
    let edge = if tile || modern { 16. } else { 24. };
    let shift = if tile { 16. } else { 288. };
    let vertical = if modern { 12 } else { 7 };
    let mut bins = vec![Vec::<u32>::new(); stride * stride * vertical];
    let loc = |x: f32| ((x + shift) / edge).clamp(0., (stride - 1) as f32) as usize;
    let mut keys: Vec<u16> = m
        .vtx
        .iter()
        .map(|v| {
            let [x, y, z] = v.p;
            (loc(x)
                + stride
                    * (loc(z)
                        + stride
                            * (((y + 128.) / if modern { 17. } else { 28. })
                                .clamp(0., (vertical - 1) as f32)
                                as usize))) as u16
        })
        .collect();
    for tri in m.idx.chunks_exact(3) {
        let id = keys[tri[0] as usize] & 0x7fff;
        bins[id as usize].extend_from_slice(tri);
        if modern && tri[1..].iter().any(|&i| keys[i as usize] & 0x7fff != id) {
            for &i in tri {
                keys[i as usize] |= 0x8000;
            }
        }
    }
    let mut batches = Vec::new();
    m.idx.clear();
    for indices in bins {
        if indices.is_empty() {
            continue;
        }
        let mut low = Vec3::splat(f32::MAX);
        let mut high = -low;
        let from = m.idx.len() as u32;
        let heavy = modern && indices.len() >= HEAVY;
        let mut parts = Vec::new();
        let mut offset = 0;
        for chunk in indices.chunks(if heavy { PART } else { indices.len() }) {
            let mut lo = Vec3::splat(f32::MAX);
            let mut hi = -lo;
            let mut rigid = true;
            for &idx in chunk {
                let v = &m.vtx[idx as usize];
                rigid &= v.mat < 3.5;
                let p = Vec3::from(v.p) + origin;
                lo = lo.min(p);
                hi = hi.max(p);
                if v.mat < 3.5 && origin == Vec3::ZERO {
                    lo.y = lo.y.min(p.y - crate::island::terrain::digging::CUT_METRES);
                    hi.y = hi.y.max(p.y + crate::island::terrain::digging::FILL_METRES);
                }
                if v.mat == 24. || v.mat == 83. {
                    let (pivot, sweep) = flight_sweep(v, p);
                    lo = lo.min(pivot - sweep);
                    hi = hi.max(pivot + sweep);
                } else if (90.0..94.0).contains(&v.mat) {
                    let pivot = vec3(v.motion[0], v.motion[1], v.motion[2]);
                    lo = lo.min(pivot - Vec3::splat(2.));
                    hi = hi.max(pivot + Vec3::splat(2.));
                } else if v.mat == 10. {
                    let [x, z, _, len] = v.motion;
                    let q = vec3(x, p.y, z);
                    let r = (q - p).length() + len.abs() * 0.2 + 0.3;
                    let span = vec3(r, 0.3, r);
                    lo = lo.min(q - span);
                    hi = hi.max(q + span);
                } else if v.mat == 11. {
                    let end = p + vec3(v.motion[3], v.motion[2], 0.);
                    lo = lo.min(end);
                    hi = hi.max(end);
                }
            }
            low = low.min(lo);
            high = high.max(hi);
            if heavy {
                // A compacted edge stays inside the same 0.247 m cell along
                // each axis, even when its representative is in another part.
                let padding = Vec3::splat(1.1 + 0.25);
                offset += chunk.len() as u32;
                parts.push(Part {
                    lo: lo - padding,
                    hi: hi + padding,
                    rigid,
                    end: [offset; 3],
                });
            }
        }
        m.idx.extend_from_slice(&indices);

        let full = from..m.idx.len() as u32;
        batches.push(Batch {
            levels: [full.clone(), full.clone(), full],
            parts,
            lo: low - Vec3::splat(1.1),
            hi: high + Vec3::splat(1.1),
            last: Default::default(),
        });
    }
    let count = m.idx.len() as u32;
    if !modern || count < 1200 {
        return (batches, count);
    }
    let mut ids: Vec<u32> = keys
        .into_iter()
        .enumerate()
        .map(|(i, k)| if k >= 32768 { LOCKED } else { i as u32 })
        .collect();
    let mut temp = Vec::new();
    let mut total = [count as usize, 0, 0];
    for (level, step) in [(1, 0.088), (2, 0.247)] {
        for b in &mut batches {
            let src = b.levels[0].clone();
            temp.clear();
            compact(
                &m.vtx,
                &m.idx[src.start as usize..src.end as usize],
                &mut temp,
                &mut ids,
                step,
                &mut b.parts,
                level,
            );
            let prev = &b.levels[level - 1];
            let prior = (prev.end - prev.start) as usize;
            if temp.len() * 10 < prior * 9 {
                let start = m.idx.len() as u32;
                m.idx.extend_from_slice(&temp);
                b.levels[level] = start..m.idx.len() as u32;
                total[level] += temp.len();
            } else {
                b.levels[level] = prev.clone();
                for part in &mut b.parts {
                    part.end[level] = part.end[level - 1];
                }
                total[level] += prior;
            }
        }
    }
    if !tile && count > 1500000 {
        eprintln!(
            "Scene LOD {:?} triangles, {} sectors",
            total.map(|q| q / 3),
            batches.len()
        );
    }
    (batches, count)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn surface_cull_accounts_for_lens_shift_and_near_crossings() {
        let mut view = View::new(Camera::new(), 1280, 720);
        let fov = std::f32::consts::FRAC_PI_2;
        let proj = Mat4::perspective_rh(fov, 1., 0.043, 1100.);
        let over = vec3(20.4, -0.1, -20.);
        let extent = Vec3::splat(0.1);
        assert!(view.surface_visible(over, over + extent));
        view.clip = Some(proj);
        assert!(!view.surface_visible(over, over + extent));
        assert!(!view.surface_visible(Vec3::Z, Vec3::ONE));
        assert!(view.surface_visible(-Vec3::ONE, Vec3::ONE));
        view.clip = Some(Mat4::from_translation(vec3(-0.025, 0., 0.)) * proj);
        assert!(view.surface_visible(over, over + extent));
    }
    #[test]
    fn solid_parts_retain_weld_allowance_and_moving_parts_keep_full_sweep() {
        let mut cam = Camera::new();
        cam.eye = Vec3::ZERO;
        cam.yaw = 0.;
        cam.pitch = 0.;
        cam.fov = 90.;
        let mut view = View::new(cam, 720, 720);
        view.clip = Some(Mat4::perspective_rh(90f32.to_radians(), 1., 0.043, 1100.));
        let part = |x, rigid| Part {
            lo: vec3(x, -0.1, -6.) - Vec3::splat(1.35),
            hi: vec3(x + 0.1, 0.1, -5.) + Vec3::splat(1.35),
            rigid,
            end: [3; 3],
        };
        assert!(part(6.4, true).visible(&view));
        assert!(!part(7., true).visible(&view));
        assert!(part(7., false).visible(&view));
    }
    #[test]
    fn partial_ranges_track_exact_surviving_indices_at_each_level() {
        let mut m = Mesh::default();
        for x in [0.003, 0.004, 2., 4., 6.] {
            m.v(vec3(x, 0.1, 0.3), Vec3::Y, Vec3::ONE, 5., 0.);
        }
        // A disappearing patch flanked by two surviving fragments.
        for group in [0, 1, 2] {
            for _ in 0..PART / 3 {
                if group == 1 {
                    m.tri(0, 1, 2)
                } else {
                    m.tri(0, 3, 4)
                }
            }
        }
        m.tri(2, 3, 4);
        let mut parts: Vec<_> = (1..=4)
            .map(|i| Part {
                lo: Vec3::ZERO,
                hi: Vec3::ONE,
                rigid: false,
                end: [(i * PART).min(m.idx.len()) as u32; 3],
            })
            .collect();
        let mut ids = vec![0, 1, 2, 3, 4];
        for (level, step) in [(1, 0.088), (2, 0.247)] {
            let mut tmp = Vec::new();
            compact(&m.vtx, &m.idx, &mut tmp, &mut ids, step, &mut parts, level);
            assert_eq!(
                parts
                    .iter()
                    .map(|part| part.end[level] as usize)
                    .collect::<Vec<_>>(),
                [PART, PART, 2 * PART, 2 * PART + 3]
            );
            assert_eq!(tmp.len(), 2 * PART + 3);
            assert_eq!(&tmp[2 * PART..], &[2, 3, 4]);
        }
    }
    #[test]
    fn flying_bounds_and_joints_are_conservative() {
        let mut m = Mesh::default();
        for x in [0.001, 0.002, 0.003, 0.004, 0.005] {
            m.v(vec3(x, 0., 0.), Vec3::Y, Vec3::ONE, 13., 0.);
            m.motion([22., 32., 44., 512.]);
        }
        m.vtx[2].aux = 3.1;
        m.vtx[3].motion[0] += 1.;
        let mut ids = vec![0, 1, 2, 3, 4];
        let mut out = Vec::new();
        compact(
            &m.vtx,
            &[0, 1, 2, 0, 2, 3],
            &mut out,
            &mut ids,
            0.247,
            &mut [],
            2,
        );
        assert_eq!(out, [0, 2, 3]);
        m.vtx[0].mat = 24.;
        m.vtx[0].motion = [420., -90., 0., -5.31 / 10.8];
        let (c, r) = flight_sweep(&m.vtx[0], Vec3::Y);
        assert_eq!(c, vec3(420., 1., -90.));
        assert!(r.x > 11.55 && r.z > 11.55 && r.y > 1.5);
    }
    #[test]
    fn hysteresis_covers_camera_noise() {
        assert_eq!(choose(0, 21.5), 0);
        assert_eq!(choose(1, 21.5), 1);
        assert_eq!(choose(1, 8.), 1);
        assert_eq!(choose(2, 8.), 2);
        assert_eq!(choose(0, 3.), 2);
        assert_eq!(choose(2, 200.), 0);
    }
    #[test]
    fn coarse_indices_preserve_pinned_boundaries_and_materials() {
        let mut m = Mesh::default();
        for x in [0.01, 0.02, 0.03, 1., 0.04, 0.05] {
            m.v(vec3(x, 0., 0.), Vec3::Y, Vec3::ONE, 5., 0.);
        }
        m.vtx[4].mat = 4.;
        let mut ids = vec![0, 1, LOCKED, 3, 4, 5];
        let mut out = vec![];
        compact(
            &m.vtx,
            &[0, 1, 3, 0, 2, 3, 0, 4, 3, 1, 2, 3],
            &mut out,
            &mut ids,
            0.1,
            &mut [],
            1,
        );
        assert_eq!(out, [0, 2, 3, 0, 4, 3, 0, 2, 3]);
        assert_eq!(ids, [0, 1, LOCKED, 3, 4, 5]);
    }
}
