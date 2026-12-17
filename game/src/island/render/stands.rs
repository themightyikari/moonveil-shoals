//! Imported tree and woodland scans. Only transforms are duplicated per stand.
//! All three levels use the same pivot and share the global lighting atlas.
use super::*;
use crate::island::husbandry;
use crate::util::Rng;
use std::ops::Range;
mod reserve;
const SCANS: usize = 14;
const FORMS: usize = SCANS + reserve::FORMS;
const MODELS: usize = FORMS * 3;
type Pose = [[f32; 4]; 4];
struct Plant {
    p: Vec3,
    size: f32,
    id: usize,
    a: f32,
    shade: f32,
}
impl Plant {
    fn pose(&self, coverage: f32, flex: [[f32; 4]; 2]) -> Pose {
        let s = if self.id == 0 {
            self.size / 8.625
        } else {
            self.size
        };
        [
            [self.p.x, self.p.y, self.p.z, s],
            [self.a.cos(), self.a.sin(), self.shade, coverage],
            flex[0],
            flex[1],
        ]
    }
}
struct Bank {
    models: Vec<Draw>,
    visible: Vec<Range<u32>>,
    ranges: Vec<Range<u32>>,
    poses: wgpu::Buffer,
    storage: Vec<Pose>,
    lists: Vec<Vec<Pose>>,
}
pub(super) struct Stand {
    bank: Bank,
    plants: Vec<Plant>,
    extra_blocks: Vec<(Vec3, f32)>,
    lit: wgpu::RenderPipeline,
    cast: wgpu::RenderPipeline,
    maps: wgpu::BindGroup,
}
fn baked() -> Vec<(&'static [u8], &'static [u8])> {
    let mut models = unpack(include_bytes!("../../../assets/woodland/stands.bin"), SCANS);
    models.extend(unpack(
        include_bytes!("../../../assets/woodland/reserve.bin"),
        reserve::FORMS,
    ));
    models
}
fn unpack(mut blob: &'static [u8], count: usize) -> Vec<(&'static [u8], &'static [u8])> {
    let models = (0..count * 3)
        .map(|_| {
            let n = u32::from_le_bytes(blob[..4].try_into().unwrap()) as usize;
            let t = u32::from_le_bytes(blob[4..8].try_into().unwrap()) as usize;
            let (verts, rest) = blob[8..].split_at(n * 40);
            let (indices, end) = rest.split_at(t * 4);
            blob = end;
            (verts, indices)
        })
        .collect();
    assert!(blob.is_empty());
    models
}
fn pose_buffer(d: &wgpu::Device, n: usize) -> wgpu::Buffer {
    d.create_buffer(&wgpu::BufferDescriptor {
        label: Some("Forest transforms"),
        size: (n.max(1) * std::mem::size_of::<Pose>()) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}
fn level(id: usize, pixels: f32, overhead: bool) -> (usize, f32) {
    // Cross-dissolve with complementary masks. An overhead view must keep
    // the actual branches as both silhouette planes are nearly edge-on.
    let (a, b) = if id == 0 {
        (309., 74.)
    } else if id >= SCANS {
        (280., 78.)
    } else {
        (165., 45.)
    };
    if pixels >= a {
        return (0, 1.);
    }
    if pixels > a * 0.79 {
        return (0, (pixels / a - 0.79) / 0.21);
    }
    if pixels >= b || (id == 0 && overhead) {
        return (1, 1.);
    }
    if pixels > b * 0.76 {
        return (1, (pixels / b - 0.76) / 0.24);
    }
    (2, 1.)
}
impl Stand {
    pub(super) fn new(
        d: &wgpu::Device,
        module: &wgpu::ShaderModule,
        frame: &wgpu::BindGroupLayout,
        light: &wgpu::BindGroupLayout,
        stone: &wgpu::TextureView,
        wrap: &wgpu::Sampler,
    ) -> Self {
        let mut tex = gfx::bgl_texture(2, S::FRAGMENT);
        tex.ty = wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2Array,
            multisampled: false,
        };
        let mask = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Canopy masks"),
            entries: &[tex, gfx::bgl_sampler(3, S::FRAGMENT, false)],
        });
        let maps = d.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Cutout shadows"),
            layout: &mask,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: R::TextureView(stone),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: R::Sampler(wrap),
                },
            ],
        });
        let make = |caster| {
            let layout = d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("Understory"),
                bind_group_layouts: &[frame, if caster { &mask } else { light }],
                push_constant_ranges: &[],
            });
            let target = [gfx::color_target(HDR, None)];
            gfx::pipeline(
                d,
                gfx::PipeDesc {
                    label: if caster {
                        "Canopy shade"
                    } else {
                        "Tree specimens"
                    },
                    layout: &layout,
                    module,
                    vs: if caster { "vs_pine_shadow" } else { "vs_pine" },
                    fs: Some(if caster { "fs_pine_shadow" } else { "fs_land" }),
                    buffers: &[
                        wgpu::VertexBufferLayout {
                            array_stride: 40,
                            step_mode: wgpu::VertexStepMode::Vertex,
                            attributes: &wgpu::vertex_attr_array![0=>Float32x3,1=>Float32x3,2=>Float32x4],
                        },
                        wgpu::VertexBufferLayout {
                            array_stride: 64,
                            step_mode: wgpu::VertexStepMode::Instance,
                            attributes: &wgpu::vertex_attr_array![5=>Float32x4,6=>Float32x4,7=>Float32x4,8=>Float32x4],
                        },
                    ],
                    targets: if caster { &[] } else { &target },
                    depth: Some(if caster {
                        gfx::shadow_depth_state()
                    } else {
                        gfx::depth_state(true, C::Less)
                    }),
                    samples: 1,
                    alpha_to_coverage: false,
                },
            )
        };
        let models = baked()
            .into_iter()
            .map(|(v, i)| Draw {
                vb: buffer(d, v, wgpu::BufferUsages::VERTEX),
                ib: buffer(d, i, wgpu::BufferUsages::INDEX),
                count: i.len() as u32 / 4,
                batches: vec![],
            })
            .collect();
        Self {
            lit: make(false),
            cast: make(true),
            maps,
            plants: vec![],
            extra_blocks: vec![],
            bank: Bank {
                models,
                visible: vec![0..0; MODELS],
                ranges: vec![0..0; MODELS],
                poses: pose_buffer(d, 1),
                storage: vec![],
                lists: vec![vec![]; MODELS],
            },
        }
    }
    pub(super) fn reset(
        &mut self,
        d: &wgpu::Device,
        trees: Vec<(Vec3, f32, f32)>,
        blocks: &[(Vec3, f32)],
    ) {
        self.plants.clear();
        let spec = world::active();
        let mut g = Rng::new(world::mix(spec.seed ^ 0x6e6565646c65));
        for (p, size, a) in trees {
            self.plants.push(Plant {
                p,
                size,
                a,
                id: 0,
                shade: g.range(0.81, 1.21),
            });
        }
        let n = self.plants.len();
        if spec.generator >= 11 {
            for isle in atoll::islands(spec.seed) {
                use super::super::upland::{self, Kind::*};
                let first = self.plants.len();
                for _ in 0..3650 {
                    if self.plants.len() >= first + 86 {
                        break;
                    }
                    let u = g.sym() * isle.extent();
                    let v = g.sym() * isle.extent();
                    if upland::reserve(isle, u, v) || u.hypot(v) > isle.extent() - 1. {
                        continue;
                    }
                    let q = isle.point(u, v, 0.);
                    let (p, normal) = terrain::bed_contact(q.x, q.z);
                    if p.y < 0.70
                        || p.y > terrain::height(q.x, q.z) + 0.24
                        || normal.y < 0.77
                        || crate::island::garrison::sites::street(p)
                        || (p.y < 4.61 && crate::island::littoral::sample(p, normal.y).is_some())
                    {
                        continue;
                    }
                    let biome = upland::zone(isle, u, v).kind;
                    let grove = matches!(
                        biome,
                        FernGully | CloudForest | OrchidWood | PineRidge | PalmBay | Sinkhole
                    );
                    if !grove
                        && !matches!(biome, Crags | Limestone | CliffGarden | AlpineMeadow)
                        && !g.chance(0.22)
                    {
                        continue;
                    }
                    let roll = g.f32();
                    let (id, size) = if grove && roll < 0.26 {
                        (8 + usize::from(g.chance(0.5)), g.range(0.56, 1.07))
                    } else if grove && roll < 0.36 {
                        (10, g.range(0.83, 1.58))
                    } else if grove && roll < 0.72 {
                        (11 + (g.next_u64() % 3) as usize, g.range(0.64, 1.33))
                    } else {
                        (1 + (g.next_u64() % 7) as usize, g.range(0.51, 1.32))
                    };
                    let extent = size * 0.5;
                    if self.plants[first..]
                        .iter()
                        .any(|s| p.distance_squared(s.p) < (extent + s.size * 0.58).powi(2))
                        || blocks
                            .iter()
                            .any(|&(at, r)| p.distance_squared(at) < (extent + r + 0.16).powi(2))
                        || clearance::reserved(p, extent + 0.23)
                    {
                        continue;
                    }
                    // Stay clear of path reservations and reject unsupported ends.
                    let a = g.range(0., std::f32::consts::TAU);
                    let test = extent * 0.8;
                    if [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z]
                        .into_iter()
                        .any(|axis| {
                            let spot = p + axis * test;
                            crate::island::garrison::sites::street(spot)
                                || (terrain::bed_contact(spot.x, spot.z).0.y - p.y).abs()
                                > 0.09 + extent * 0.21
                        })
                    {
                        continue;
                    }
                    let sink = if id >= 11 { 0.028 } else { size * 0.121 };
                    self.plants.push(Plant {
                        p: p - Vec3::Y * sink,
                        id,
                        size,
                        a,
                        shade: g.range(0.79, 1.13),
                    });
                }
            }
        }
        eprintln!(
            "Woodland instances: {} pine, {} fallen wood and rock",
            n,
            self.plants.len() - n
        );
        self.extra_blocks = reserve::generate(&mut self.plants, blocks);
        for (i, p) in self.plants.iter().enumerate() {
            if p.id >= SCANS {
                reserve::harvest(i, p);
            }
        }
        husbandry::register(
            self.plants
                .iter()
                .filter(|v| matches!(v.id.checked_sub(SCANS), Some(0 | 10 | 12)))
                .map(|v| v.p),
        );
        // Up to two overlapping LOD passes plus the cached caster for
        // every grown tree. No per-plant geometry uploads are needed.
        self.bank.poses = pose_buffer(d, (self.plants.len() + husbandry::CAP) * 3);
    }
    pub(super) fn reserve_blocks(&self) -> &[(Vec3, f32)] {
        &self.extra_blocks
    }
    pub(super) fn prepare(
        &mut self,
        q: &wgpu::Queue,
        view: &sectors::View,
        cam: Camera,
        rebuild: bool,
    ) {
        let b = &mut self.bank;
        b.storage.clear();
        for list in &mut b.lists {
            list.clear()
        }
        let removed = crate::island::logging::hidden_instances();
        let soil = terrain::digging::mask();
        let mown = husbandry::mask();
        let mut poses = crate::island::logging::poses();
        let living = husbandry::trees();
        for (j, t) in living.iter().enumerate() {
            if t.flex[0][3] > 0. {
                poses.insert(self.plants.len() + j, t.flex);
            }
        }
        let pose = |i: usize| poses.get(&i).copied().unwrap_or([[0.; 4]; 2]);
        let planted: Vec<_> = living
            .into_iter()
            .map(|v| Plant {
                p: v.at,
                size: v.height,
                id: SCANS + v.form,
                a: v.rotation,
                shade: v.tint,
            })
            .collect();
        let plots = crate::island::construction::footprints();
        let hidden = |i: usize, plant: &Plant| {
            removed.contains(&i)
                || (matches!(plant.id.checked_sub(SCANS), Some(0 | 10 | 12))
                    && (mown.contains(plant.p)
                        || soil.as_ref().is_some_and(|s| s.contains(plant.p))
                        || crate::island::construction::covered(&plots, plant.p)))
        };
        for (i, tree) in self.plants.iter().chain(planted.iter()).enumerate() {
            if hidden(i, tree) {
                continue;
            }
            let h = tree.size;
            let flex = pose(i);
            let half = if flex[0][2].abs() > 0.02 {
                Vec3::splat(h * 1.78)
            } else if tree.id == 0 {
                vec3(0.60, 0.62, 0.60) * h
            } else {
                Vec3::splat(h)
            };
            let center = tree.p + Vec3::Y * (0.46 * h);
            if !view.sees(center - half, center + half) {
                continue;
            }
            let to = center - cam.eye;
            let pixels = h * view.pixels / (to.length() - 0.5 * h).max(0.2);
            if tree.id != 0 && pixels < 4. && !view.full {
                continue;
            }
            let (tier, fade) = if view.full {
                (0, 1.)
            } else {
                level(tree.id, pixels, to.y.abs() > 0.63 * to.length())
            };
            let k = tree.id * 3 + tier;
            b.lists[k].push(tree.pose(fade, flex));
            let mut shown = b.models[k].count;
            if fade < 1. {
                b.lists[k + 1].push(tree.pose(-fade, flex));
                shown += b.models[k + 1].count;
            }
            view.record(tier, b.models[tree.id * 3].count, shown);
        }
        for (i, list) in b.lists.iter_mut().enumerate() {
            let start = b.storage.len() as u32;
            b.storage.append(list);
            b.visible[i] = start..b.storage.len() as u32;
        }
        if rebuild {
            for (i, plant) in self.plants.iter().chain(planted.iter()).enumerate() {
                if hidden(i, plant) {
                    continue;
                }
                let d = plant.p.distance(cam.shadow_center());
                let limit = if plant.id >= SCANS {
                    (112. * plant.size).clamp(74., 390.)
                } else {
                    390.
                };
                if d < limit {
                    let k = plant.id * 3 + if plant.id == 0 || d < 34. { 1 } else { 2 };
                    b.lists[k].push(plant.pose(1., pose(i)));
                }
            }
            for (i, list) in b.lists.iter_mut().enumerate() {
                let start = b.storage.len() as u32;
                b.storage.append(list);
                b.ranges[i] = start..b.storage.len() as u32;
            }
        }
        if !b.storage.is_empty() {
            q.write_buffer(&b.poses, 0, bytemuck::cast_slice(&b.storage));
        }
    }
    pub(super) fn draw(
        &self,
        p: &mut wgpu::RenderPass<'_>,
        global: &wgpu::BindGroup,
        light: Option<&wgpu::BindGroup>,
    ) {
        if self.bank.storage.is_empty() {
            return;
        }
        let b = &self.bank;
        p.set_pipeline(if light.is_some() {
            &self.lit
        } else {
            &self.cast
        });
        p.set_bind_group(0, global, &[]);
        p.set_bind_group(1, light.unwrap_or(&self.maps), &[]);
        p.set_vertex_buffer(1, b.poses.slice(..));
        for (model, r) in b.models.iter().zip(if light.is_some() {
            &b.visible
        } else {
            &b.ranges
        }) {
            if r.is_empty() {
                continue;
            }
            p.set_vertex_buffer(0, model.vb.slice(..));
            p.set_index_buffer(model.ib.slice(..), wgpu::IndexFormat::Uint32);
            p.draw_indexed(0..model.count, 0, r.clone());
        }
    }
}
impl Render {
    pub(in crate::island) fn specimen_views(&self) -> Vec<(String, Camera)> {
        let mut views = Vec::new();
        if std::env::var_os("SHOALS_RESERVE_VIEWS").is_some() {
            return reserve::views(&self.stands.plants);
        }
        for (min, max, label) in [(0, 0, "pine"), (1, 7, "outcrop"), (8, 13, "timber")] {
            let mut best = None;
            for tree in &self.stands.plants {
                if tree.id < min || tree.id > max {
                    continue;
                }
                let focus = tree.p + Vec3::Y * tree.size * if min == 0 { 0.42 } else { 0.17 };
                for j in 0..10 {
                    let a = j as f32 * 2.4;
                    let offset =
                        vec3(a.cos(), 0., a.sin()) * tree.size * if min == 0 { 1.11 } else { 1.38 };
                    let p = tree.p + offset;
                    let (base, _) = terrain::bed_contact(p.x, p.z);
                    let eye = vec3(p.x, base.y + if min == 0 { 1.78 } else { 1.06 }, p.z);
                    if eye.y < 0.9 || (base.y - tree.p.y).abs() > tree.size * 0.38 {
                        continue;
                    }
                    if !terrain::sphere_clear(eye, 0.3)
                        || (1..9)
                            .any(|i| !terrain::sphere_clear(eye.lerp(focus, i as f32 / 10.), 0.075))
                    {
                        continue;
                    }
                    let score = tree.size - 0.16 * (base.y - tree.p.y).abs();
                    if best.is_none_or(|(x, _)| x < score) {
                        let mut c = Camera::new();
                        c.look(eye, focus);
                        c.eye = eye;
                        c.float = false;
                        c.fov = 61.;
                        best = Some((score, c));
                    }
                }
            }
            if let Some((_, c)) = best {
                views.push((label.to_string(), c));
            }
        }
        views
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_woodland_model_has_three_valid_tiers() {
        let models = baked();
        assert_eq!(models.len(), MODELS);
        assert_eq!(models[0].1.len() / 12, 77628);
        assert_eq!(models[2].1.len() / 12, 4);
        for variants in models.chunks_exact(3) {
            assert!(variants.windows(2).all(|w| w[1].1.len() < w[0].1.len()));
            for (v, i) in variants {
                assert!(!v.is_empty() && !i.is_empty());
                assert!(v
                    .chunks_exact(4)
                    .all(|a| f32::from_le_bytes(a.try_into().unwrap()).is_finite()));
                assert!(i
                    .chunks_exact(4)
                    .all(|a| (u32::from_le_bytes(a.try_into().unwrap()) as usize) < v.len() / 40));
            }
        }
    }
    #[test]
    fn solid_woodland_scans_keep_closed_texture_seams() {
        // The pine uses cutouts and the stumps have deliberately open bases.
        // Match corners by position across UV charts, just as the baker does.
        for (i, (verts, idx)) in baked().into_iter().take(SCANS * 3).enumerate() {
            if matches!(i / 3, 0 | 8 | 9) {
                continue;
            }
            let pos = |ix: &[u8]| {
                let start = u32::from_le_bytes(ix.try_into().unwrap()) as usize * 40;
                let p = |k: usize| {
                    (f32::from_le_bytes(verts[start + k..start + k + 4].try_into().unwrap())
                        * 100000.)
                        .round() as i32
                };
                [p(0), p(4), p(8)]
            };
            let mut edges = std::collections::HashMap::new();
            for tri in idx.chunks_exact(12) {
                let [a, b, c] = [pos(&tri[..4]), pos(&tri[4..8]), pos(&tri[8..])];
                for (s, t) in [(a, b), (b, c), (c, a)] {
                    *edges.entry((s.min(t), s.max(t))).or_insert(0usize) += 1;
                }
            }
            assert!(
                !edges.values().any(|&n| n == 1),
                "Open edge in scan {} tier {}",
                i / 3,
                i % 3
            );
        }
    }
    #[test]
    fn far_under_zoom_and_from_overhead() {
        assert_eq!(level(0, 54., true).0, 1);
        assert_eq!(level(0, 42., false).0, 2);
        assert_eq!(level(0, 450., false), (0, 1.));
        assert!(level(0, 250., false).1 < 1.);
    }
}
