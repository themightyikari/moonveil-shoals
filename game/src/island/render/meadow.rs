//! Small, wind-driven plants. Each species has its own rooted mesh at
//! three levels of detail. Only root transforms are resident per island.
use super::*;
use crate::island::husbandry;
use crate::util::{smoothstep as ramp, vnoise2, Rng};
use std::ops::Range;
mod placement;
mod specimens;

const BANK_FIRST: usize = 15;
const BUSH_FIRST: usize = BANK_FIRST + 9;
const FAMILIES: usize = 9;
const FORMS: usize = FAMILIES * 3;
const MODELS: usize = FORMS * 3;
type Pose = [[f32; 4]; 3];
const UNSEEN: u8 = 3;
struct Clump {
    pose: Pose,
    form: u8,
    last: u8,
    cleared: bool,
}
struct Patch {
    low: Vec3,
    high: Vec3,
    clumps: Vec<Clump>,
}
pub(super) struct Meadow {
    device: wgpu::Device,
    pipeline: wgpu::RenderPipeline,
    models: Vec<Draw>,
    patches: Vec<Patch>,
    roots: wgpu::Buffer,
    visible: Vec<Vec<Pose>>,
    ranges: Vec<Range<u32>>,
    packed: Vec<Pose>,
    soil_revision: u64,
    mow_revision: u64,
    decks: Vec<Vec3>,
    beds: Vec<(Vec3, Vec3)>,
}
fn under_cover(p: Vec3, height: f32, decks: &[Vec3], beds: &[(Vec3, Vec3)]) -> bool {
    let pad = 0.31 + 0.24 * height;
    decks.iter().any(|&q| {
        let d = q - p;
        d.y >= -0.27 && d.y < 1.85 * height + 0.24 && d.x.abs().max(d.z.abs()) < 1.7 + 0.18 * height
    }) || beds.iter().any(|&(center, half)| {
        let d = (center - p).abs();
        d.y < 1.8 && d.x < half.x + pad && d.z < half.z + pad
    })
}
fn instances(d: &wgpu::Device, n: usize) -> wgpu::Buffer {
    d.create_buffer(&wgpu::BufferDescriptor {
        label: Some("Meadow roots"),
        size: (n.max(1) * std::mem::size_of::<Pose>()) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}
fn tier(salt: f32, height: f32, distance: f32, pixels: f32, previous: u8) -> usize {
    // Stagger geometric transitions by tuft, not by tile. All three
    // meshes retain the same principal blades, flowers and root pose.
    let projected = (height + 0.19) * pixels / distance.max(0.14);
    let weight = 0.77 + salt * 0.46;
    // Two narrow dead bands keep breathing and walking from flipping
    // hundreds of stalks between models at the periphery.
    let close = match previous {
        0 => 0.94,
        UNSEEN => 1.,
        _ => 1.06,
    };
    let middle = match previous {
        2 => 1.06,
        UNSEEN => 1.,
        _ => 0.94,
    };
    if projected > 41. * weight * close {
        0
    } else if projected > 15. * weight * middle {
        1
    } else {
        2
    }
}
impl Meadow {
    pub(super) fn new(
        d: &wgpu::Device,
        module: &wgpu::ShaderModule,
        frame: &wgpu::BindGroupLayout,
        light: &wgpu::BindGroupLayout,
    ) -> Self {
        let layout = d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Meadow light"),
            bind_group_layouts: &[frame, light],
            push_constant_ranges: &[],
        });
        let pipeline = gfx::pipeline(
            d,
            gfx::PipeDesc {
                label: "Wind through ground cover",
                layout: &layout,
                module,
                vs: "vs_meadow",
                fs: Some("fs_meadow"),
                buffers: &[
                    wgpu::VertexBufferLayout {
                        array_stride: 40,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![0=>Float32x3,1=>Float32x3,2=>Float32x4],
                    },
                    wgpu::VertexBufferLayout {
                        array_stride: 48,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &wgpu::vertex_attr_array![3=>Float32x4,4=>Float32x4,5=>Float32x4],
                    },
                ],
                targets: &[gfx::color_target(HDR, None)],
                depth: Some(gfx::depth_state(true, C::Less)),
                samples: 1,
                alpha_to_coverage: false,
            },
        );
        let models = (0..MODELS)
            .map(|k| {
                let m = specimens::make(k / 3, k % 3);
                Draw {
                    vb: buffer(d, &m.points, wgpu::BufferUsages::VERTEX),
                    ib: buffer(d, &m.indices, wgpu::BufferUsages::INDEX),
                    count: m.indices.len() as u32,
                    batches: vec![],
                }
            })
            .collect();
        Self {
            device: d.clone(),
            pipeline,
            models,
            patches: vec![],
            roots: instances(d, 1),
            visible: vec![vec![]; MODELS],
            ranges: vec![0..0; MODELS],
            packed: vec![],
            soil_revision: 0,
            mow_revision: 0,
            decks: vec![],
            beds: vec![],
        }
    }
    pub(super) fn reset(&mut self) {
        self.patches.clear();
        self.soil_revision = 0;
        self.mow_revision = 0;
        self.decks.clear();
        self.beds.clear();
        self.packed.clear();
        self.ranges.fill(0..0);
        let spec = world::active();
        if spec.generator < 11 {
            return;
        }
        let begin = std::time::Instant::now();
        let mut counts = [0usize; FAMILIES];
        // The island plans and terrain are read-only during setup. Join in
        // island order to keep draw order independent of worker scheduling.
        let islands = atoll::islands_for(spec.seed, spec.generator);
        std::thread::scope(|scope| {
            let jobs = islands.map(|island| {
                scope.spawn(move || {
                    let mut patches = Vec::new();
                    let mut totals = [0usize; FAMILIES];
                    placement::populate(&mut patches, island, &mut totals);
                    (patches, totals)
                })
            });
            for job in jobs {
                let (patches, totals) = job.join().expect("meadow placement");
                self.patches.extend(patches);
                for (count, amount) in counts.iter_mut().zip(totals) {
                    *count += amount;
                }
            }
        });
        if spec.generator >= 13 {
            placement::greens::populate(&mut self.patches, &mut counts, &islands);
        }
        let total: usize = counts.iter().sum();
        // Player-sown grass uses the same mesh variants, wind and transform
        // layout as wild grass. Keep a hard upper bound on instance slots.
        self.roots = instances(
            &self.device,
            total + husbandry::CAP * husbandry::GRASS_TUFTS,
        );
        husbandry::register(self.patches.iter().flat_map(|p| p.clumps.iter()).map(|v| {
            let [x, y, z, _] = v.pose[0];
            vec3(x, y, z)
        }));
        eprintln!(
            "Meadows {} patches, {} plants {:?} by family in {:.3}s",
            self.patches.len(),
            total,
            counts,
            begin.elapsed().as_secs_f32()
        );
    }
    // The original clump poses are retained for removal of a floor or
    // restoration of a world slot. Re-evaluate coverage only after an edit.
    fn refresh_plots(&mut self) {
        let plots = crate::island::construction::footprints();
        let beds = crate::island::garden::bed_bounds();
        let cleared = terrain::digging::mask();
        let revision = cleared.as_ref().map_or(0, |v| v.revision());
        let mown = husbandry::mask();
        if revision == self.soil_revision
            && self.decks == plots
            && self.beds == beds
            && self.mow_revision == mown.revision
        {
            return;
        }
        self.soil_revision = revision;
        self.mow_revision = mown.revision;
        self.decks = plots;
        self.beds = beds;
        let mut near = Vec::new();
        let mut crops = Vec::new();
        for patch in &mut self.patches {
            near.clear();
            crops.clear();
            for &(center, half) in &self.beds {
                let d = (center - center.clamp(patch.low, patch.high)).abs();
                if d.x < half.x + 0.75 && d.z < half.z + 0.75 && d.y < 1.8 {
                    crops.push((center, half));
                }
            }
            for &q in &self.decks {
                let d = q - q.clamp(patch.low, patch.high);
                if d.x.abs().max(d.z.abs()) < 1.95 && d.y.abs() < 3.5 {
                    near.push(q);
                }
            }
            for plant in &mut patch.clumps {
                let [x, y, z, h] = plant.pose[0];
                let p = vec3(x, y, z);
                plant.cleared = mown.contains(p)
                    || cleared.as_ref().is_some_and(|m| m.contains(p))
                    || under_cover(p, h, &near, &crops);
            }
        }
    }
    pub(super) fn prepare(&mut self, q: &wgpu::Queue, view: &sectors::View, cam: Camera) {
        self.packed.clear();
        for batch in &mut self.visible {
            batch.clear();
        }
        self.refresh_plots();
        for patch in &mut self.patches {
            let delta = cam.eye - cam.eye.clamp(patch.low, patch.high);
            if delta.length_squared() > 108. * 108. || !view.sees(patch.low, patch.high) {
                continue;
            }
            for plant in &mut patch.clumps {
                let pose = plant.pose;
                let form = plant.form as usize;
                let [x, y, z, h] = pose[0];
                let root = vec3(x, y, z);
                let range2 = cam.eye.distance_squared(root);
                let salt = pose[2][3].fract();
                // The shader eases short grasses into the coloured turf.
                // Use the same horizon for the full-detail comparison.
                let horizon = 78. + 24. * salt;
                if range2 > horizon * horizon || plant.cleared {
                    continue;
                }
                let bank = (BANK_FIRST..BUSH_FIRST).contains(&form);
                // The nearest 7 m patch may straddle the eye. Keep the
                // mask coarse but reject its offscreen stems individually,
                // including the envelope of their wind and contact bends.
                if range2 < 42. * 42. {
                    let reach = Vec3::splat(if bank {
                        1.54 * h + 0.018
                    } else {
                        1.81 * h + 0.018
                    });
                    let below = if bank {
                        reach
                    } else {
                        reach.with_y(0.37 * h + 0.024)
                    };
                    if !view.in_frame(root - below, root + reach) {
                        continue;
                    }
                }
                let level = if view.full {
                    0
                } else {
                    // Bank plants spread over a face. Their tall dimension
                    // and projected area are smaller than standing grasses.
                    let scale = if bank { 0.66 } else { 1. };
                    let selected = tier(salt, h, range2.sqrt(), view.pixels * scale, plant.last);
                    plant.last = selected as u8;
                    selected
                };
                self.visible[form * 3 + level].push(pose);
            }
        }
        if world::active().generator >= 11 {
            husbandry::grass(|blade, h| {
                let p = blade.p;
                let d2 = cam.eye.distance_squared(p);
                let bounds = Vec3::splat(h * 1.6);
                if d2 > 96. * 96. || !view.sees(p - bounds, p + bounds) {
                    return;
                }
                if under_cover(p, h, &self.decks, &self.beds) {
                    return;
                }
                let t = if view.full {
                    0
                } else {
                    tier(blade.salt, h, d2.sqrt(), view.pixels, UNSEEN)
                };
                let (sin, cos) = blade.angle.sin_cos();
                let tint = vec3(0.19, 0.39, 0.13).lerp(vec3(0.51, 0.72, 0.24), blade.salt);
                self.visible[blade.form * 3 + t].push([
                    [p.x, p.y - 0.008 - 0.018 * h, p.z, h],
                    [blade.n.x, blade.n.z, cos, sin],
                    [tint.x, tint.y, tint.z, blade.salt],
                ]);
            });
        }
        for (i, list) in self.visible.iter_mut().enumerate() {
            let start = self.packed.len() as u32;
            if !list.is_empty() {
                let n = list.len() as u32;
                view.record(
                    i % 3,
                    n * self.models[(i / 3) * 3].count,
                    n * self.models[i].count,
                );
                self.packed.append(list);
            }
            self.ranges[i] = start..self.packed.len() as u32;
        }
        if !self.packed.is_empty() {
            q.write_buffer(&self.roots, 0, bytemuck::cast_slice(&self.packed));
        }
    }
    pub(super) fn draw(
        &self,
        p: &mut wgpu::RenderPass<'_>,
        global: &wgpu::BindGroup,
        light: &wgpu::BindGroup,
    ) {
        if self.packed.is_empty() {
            return;
        }
        p.set_pipeline(&self.pipeline);
        p.set_bind_group(0, global, &[]);
        p.set_bind_group(1, light, &[]);
        p.set_vertex_buffer(1, self.roots.slice(..));
        for (model, range) in self.models.iter().zip(&self.ranges) {
            if range.is_empty() {
                continue;
            }
            p.set_vertex_buffer(0, model.vb.slice(..));
            p.set_index_buffer(model.ib.slice(..), wgpu::IndexFormat::Uint32);
            p.draw_indexed(0..model.count, 0, range.clone());
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dense_grasses_keep_their_tips_and_triangle_budget() {
        for form in 0..3 {
            let mut near_tips = vec![];
            for level in 0..3 {
                let m = specimens::make(form, level);
                let tips: Vec<_> = m
                    .points
                    .iter()
                    .filter(|p| p[7] == 1. && p[9] == 0.)
                    .map(|p| [p[0], p[1], p[2]])
                    .collect();
                assert_eq!(tips.len(), [34, 18, 9][level]);
                assert!(m.indices.len() / 3 <= [112, 36, 12][level]);
                assert!(tips.iter().any(|p| p[1] > 0.94));
                if level == 0 {
                    near_tips = tips;
                } else {
                    assert!(near_tips.starts_with(&tips));
                }
            }
        }
    }
    #[test]
    fn grass_avoids_rotated_beds_and_decks_but_survives_below_a_high_bridge() {
        let center = vec3(15., 2., -8.);
        let beds = [(center, vec3(0.46, 0.74, 1.34))];
        assert!(under_cover(center + Vec3::Z * 1.5, 0.63, &[], &beds));
        assert!(!under_cover(center + Vec3::X * 1.5, 0.63, &[], &beds));
        assert!(under_cover(center, 0.63, &[center + Vec3::Y], &[]));
        assert!(!under_cover(center, 0.63, &[center + Vec3::Y * 5.], &[]));
        assert!(!under_cover(center, 0.63, &[], &[]));
    }
    #[test]
    fn every_meadow_form_reduces_and_stays_rooted() {
        for form in 0..FORMS {
            let mut n = usize::MAX;
            for level in 0..3 {
                let m = specimens::make(form, level);
                assert!(
                    !m.indices.is_empty() && m.indices.len() < n,
                    "form {form} level {level}"
                );
                n = m.indices.len();
                assert_eq!(m.indices.len() % 3, 0);
                assert!(m.indices.iter().all(|&k| (k as usize) < m.points.len()));
                assert!(m.points.iter().flatten().all(|x| x.is_finite()));
                assert!(m.points.iter().any(|v| v[1] < 0.));
                assert!(m
                    .points
                    .iter()
                    .all(|v| v[1] < 1.67 && v[0].abs() < 1.2 && v[2].abs() < 1.2));
                assert_eq!(m.points, specimens::make(form, level).points);
            }
        }
    }
    #[test]
    fn bank_lod_preserves_the_footprint_without_inner_petal_costs() {
        for form in BANK_FIRST..BUSH_FIRST {
            let mid = specimens::make(form, 1);
            let far = specimens::make(form, 2);
            assert!(
                mid.indices.len() <= 3 * 64,
                "form {form} has {} middle triangles",
                mid.indices.len() / 3
            );
            assert!(
                far.indices.len() <= 3 * 18,
                "form {form} has {} far triangles",
                far.indices.len() / 3
            );
            for mesh in [&mid, &far] {
                assert!(mesh.points.iter().any(|p| p[1] > 0.1));
                assert!(mesh.points.iter().any(|p| p[0].hypot(p[2]) > 0.16));
                if form >= BANK_FIRST + 6 {
                    assert!(mesh.points.iter().any(|p| (2.5..7.5).contains(&p[9])));
                }
            }
        }
    }
    #[test]
    fn non_blooming_families_stay_green_at_every_lod() {
        for form in 0..FORMS {
            let flowers = matches!(form / 3, 3 | 7);
            for lod in 0..3 {
                let m = specimens::make(form, lod);
                assert_eq!(
                    m.points.iter().any(|v| (2.5..7.5).contains(&v[9])),
                    flowers,
                    "form {form} level {lod}"
                );
                if form >= BUSH_FIRST {
                    assert!(
                        m.points.iter().any(|p| p[9] == 10.),
                        "bush canopy lost its canes"
                    );
                    assert!(
                        m.points.iter().any(|p| p[9] == 8.),
                        "bush lost all its foliage"
                    );
                }
            }
        }
    }
    #[test]
    fn meadow_distance_and_zoom_agree() {
        for s in [0., 0.5, 1.] {
            assert_eq!(tier(s, 0.7, 4., 530., UNSEEN), 0);
            assert_eq!(tier(s, 0.7, 21., 530., UNSEEN), 1);
            assert_eq!(tier(s, 0.7, 60., 530., UNSEEN), 2);
            assert_eq!(tier(s, 0.7, 21., 1600., UNSEEN), 0);
        }
        for sway in [0.97, 1., 1.03] {
            assert_eq!(tier(0.5, 0.81, sway, 41., 0), 0);
            assert_eq!(tier(0.5, 0.81, sway, 41., 1), 1);
            assert_eq!(tier(0.5, 0.81, sway, 15., 1), 1);
            assert_eq!(tier(0.5, 0.81, sway, 15., 2), 2);
        }
    }
}
