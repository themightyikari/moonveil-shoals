//! Per-species instanced rendering. No animal is baked into the island mesh.
//! Meshes survive a world switch, but territories belong to each new seed.
use super::super::wildlife::{self, lod, Population};
use super::*;
pub(super) struct Herd {
    species: Vec<(Draw, u32)>,
    poses: wgpu::Buffer,
    batches: lod::Bins<5>,
    pipeline: wgpu::RenderPipeline,
    shade: wgpu::RenderPipeline,
    pub(super) residents: Population,
}
impl Herd {
    pub(super) fn new(
        d: &wgpu::Device,
        global: &wgpu::BindGroupLayout,
        light: &wgpu::BindGroupLayout,
        model: &wgpu::VertexBufferLayout,
    ) -> Self {
        let module = gfx::shader(
            d,
            "Land wildlife",
            &[HEADER, include_str!("../wildlife/models.wgsl")],
        );
        let layout = d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Land wildlife"),
            bind_group_layouts: &[global, light],
            push_constant_ranges: &[],
        });
        let attrs = wgpu::vertex_attr_array![5=>Float32x4,6=>Float32x4,7=>Float32x4,8=>Float32x4,9=>Float32x4];
        let pose = wgpu::VertexBufferLayout {
            array_stride: 80,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &attrs,
        };
        let make = |shadow: bool| {
            gfx::pipeline(
                d,
                gfx::PipeDesc {
                    label: if shadow {
                        "Wildlife contact shadows"
                    } else {
                        "Wildlife"
                    },
                    layout: &layout,
                    module: &module,
                    vs: "vs_animal",
                    fs: Some(if shadow { "fs_shade" } else { "fs_animal" }),
                    buffers: &[model.clone(), pose.clone()],
                    targets: &[gfx::color_target(
                        HDR,
                        Some(wgpu::BlendState::ALPHA_BLENDING),
                    )],
                    depth: Some(gfx::depth_state(!shadow, C::Less)),
                    samples: 1,
                    alpha_to_coverage: false,
                },
            )
        };
        let pipeline = make(false);
        let shade = make(true);
        let mut species = Vec::new();
        for (kind, tier) in wildlife::KINDS
            .into_iter()
            .flat_map(|k| (0..lod::LEVELS).map(move |level| (k, level)))
        {
            let m = wildlife::model(kind, tier);
            let shade_start = m
                .idx
                .iter()
                .position(|&i| m.vtx[i as usize].mat == 9.)
                .expect("animal contact patch follows its body");
            debug_assert!(
                shade_start % 3 == 0
                    && m.idx[shade_start..]
                        .iter()
                        .all(|&i| m.vtx[i as usize].mat == 9.)
            );
            species.push((Draw::new(d, &m.vtx, &m.idx), shade_start as u32));
        }
        let poses = d.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Land animal positions"),
            size: 80 * wildlife::MAX as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let batches = lod::Bins::new(wildlife::KINDS.len(), wildlife::MAX);
        Self {
            species,
            poses,
            batches,
            pipeline,
            shade,
            residents: Population::default(),
        }
    }
    pub(super) fn prepare(&mut self, gpu: &Gpu, cam: Camera, view: &sectors::View, focal: f32) {
        self.residents.advance(cam);
        self.batches.begin(view.full);
        self.residents.visible(
            cam,
            |p| view.sees(p - Vec3::splat(2.), p + Vec3::splat(2.5)),
            |kind, id, span, pose| self.batches.push(cam.eye, focal, kind, id, span, pose),
        );
        self.batches.pack();
        if !self.batches.data.is_empty() {
            gpu.queue
                .write_buffer(&self.poses, 0, bytemuck::cast_slice(&self.batches.data));
        }
    }
    pub(super) fn costs(&self) -> [u64; 5] {
        self.batches.costs(|i| self.species[i].0.count)
    }
    pub(super) fn draw(
        &self,
        p: &mut wgpu::RenderPass<'_>,
        global: &wgpu::BindGroup,
        light: &wgpu::BindGroup,
    ) {
        if self.batches.data.is_empty() {
            return;
        }
        p.set_bind_group(0, global, &[]);
        p.set_bind_group(1, light, &[]);
        p.set_vertex_buffer(1, self.poses.slice(..));
        // The transparent receiver must not replace ground depth. Otherwise
        // ambient occlusion outlines the edge of the faded shadow in post.
        for (pipeline, shadow) in [(&self.pipeline, false), (&self.shade, true)] {
            p.set_pipeline(pipeline);
            for ((m, split), r) in self.species.iter().zip(&self.batches.ranges) {
                if r.is_empty() {
                    continue;
                }
                p.set_vertex_buffer(0, m.vb.slice(..));
                p.set_index_buffer(m.ib.slice(..), wgpu::IndexFormat::Uint32);
                let indices = if shadow { *split..m.count } else { 0..*split };
                p.draw_indexed(indices, 0, r.clone());
            }
        }
    }
}
