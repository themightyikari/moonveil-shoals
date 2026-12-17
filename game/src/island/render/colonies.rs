//! Four species, each with three reusable detail levels driven by the same pose.
use super::*;
use crate::island::wildlife::colonies::{self, Pose};
use crate::island::wildlife::lod;

pub(super) struct Roosts {
    shapes: [Draw; 4 * lod::LEVELS],
    gpu: wgpu::Buffer,
    bins: lod::Bins<3>,
    pipeline: wgpu::RenderPipeline,
}
impl Roosts {
    pub(super) fn new(device: &wgpu::Device, pipeline: wgpu::RenderPipeline) -> Self {
        let shapes = std::array::from_fn(|k| {
            let mesh = botany::animal_model(k / lod::LEVELS, k % lod::LEVELS);
            Draw::new(device, &mesh.vtx, &mesh.idx)
        });
        let gpu = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Cave colony poses"),
            size: (std::mem::size_of::<Pose>() * colonies::MAX) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            shapes,
            gpu,
            bins: lod::Bins::new(4, colonies::MAX),
            pipeline,
        }
    }
    pub(super) fn prepare(&mut self, gpu: &Gpu, c: Camera, view: &sectors::View, focal: f32) {
        self.bins.begin(view.full);
        colonies::frame(
            c,
            |p| view.sees(p - Vec3::ONE, p + Vec3::ONE),
            |kind, id, span, pose| self.bins.push(c.eye, focal, kind, id, span, pose),
        );
        self.bins.pack();
        if !self.bins.data.is_empty() {
            gpu.queue
                .write_buffer(&self.gpu, 0, bytemuck::cast_slice(&self.bins.data));
        }
    }
    pub(super) fn costs(&self) -> [u64; 5] {
        self.bins.costs(|i| self.shapes[i].count)
    }
    pub(super) fn draw(
        &self,
        p: &mut wgpu::RenderPass<'_>,
        global: &wgpu::BindGroup,
        light: &wgpu::BindGroup,
    ) {
        if self.bins.data.is_empty() {
            return;
        }
        p.set_pipeline(&self.pipeline);
        p.set_bind_group(0, global, &[]);
        p.set_bind_group(1, light, &[]);
        p.set_vertex_buffer(1, self.gpu.slice(..));
        for (shape, range) in self.shapes.iter().zip(&self.bins.ranges) {
            if range.is_empty() {
                continue;
            }
            p.set_vertex_buffer(0, shape.vb.slice(..));
            p.set_index_buffer(shape.ib.slice(..), wgpu::IndexFormat::Uint32);
            p.draw_indexed(0..shape.count, 0, range.clone());
        }
    }
}
