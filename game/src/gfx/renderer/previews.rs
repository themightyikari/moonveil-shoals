//! Seven live reef tiles. One miniature MSAA target, no readback and no
//! repeated simulation, motion synthesis, bloom or ray tracing.
use super::*;
use crate::scene::{self, Reef, Studio};
const W: u32 = 128;
const H: u32 = 72;
pub(super) struct Habitats {
    groups: [(wgpu::Buffer, wgpu::BindGroup); Reef::ALL.len()],
    color: wgpu::TextureView,
    depth: wgpu::TextureView,
    resolved: wgpu::Texture,
    single: wgpu::TextureView,
    next: usize,
    homes: [scene::env::residents::Posture; 7],
}
impl Habitats {
    pub(super) fn new(
        device: &wgpu::Device,
        bind: impl Fn(&wgpu::Buffer) -> wgpu::BindGroup,
        routes: &[scene::env::residents::Trail; 7],
    ) -> Self {
        use wgpu::TextureUsages as U;
        let groups = std::array::from_fn(|_| {
            let b = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("habitat globals"),
                size: std::mem::size_of::<Globals>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let g = bind(&b);
            (b, g)
        });
        let tile = |f| {
            view(&target_texture(
                device,
                "habitat",
                W,
                H,
                f,
                SAMPLES,
                U::RENDER_ATTACHMENT,
            ))
        };
        let resolved = target_texture(
            device,
            "tile",
            W,
            H,
            HDR_FORMAT,
            1,
            U::RENDER_ATTACHMENT | U::COPY_SRC,
        );
        Self {
            groups,
            color: tile(HDR_FORMAT),
            depth: tile(DEPTH_FORMAT),
            single: view(&resolved),
            resolved,
            next: 0,
            homes: Reef::ALL.map(|r| routes[r as usize].pose(r, 0.25, 0.)),
        }
    }
}
impl Renderer {
    pub(super) fn habitats(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        g: &Globals,
        (hour, glows): (f32, crate::tune::glow::Glows),
        all: bool,
        indices: u32,
        portrait: bool,
    ) {
        let p = &mut self.previews;

        for _ in 0..if all && !portrait { Reef::ALL.len() } else { 1 } {
            let i = if portrait {
                (g.cam_right[3] as usize).min(6)
            } else {
                p.next
            };
            if !portrait {
                p.next = (i + 1) % Reef::ALL.len();
            }
            let cam = if portrait {
                scene::env::residents::camera(
                    g.shore,
                    W as f32 / H as f32,
                    true,
                    scene::Reef::ALL[i],
                )
            } else {
                scene::Camera::new(W as f32 / H as f32, g.cam_pos[3] as f64)
            };
            let studio = Studio {
                reef: Reef::ALL[i],
                life: g.deep[0] > 0.,
                garden: g.cam_up[3] > 0.,
                glow: g.absorb[3] > 0.,
            };
            let look = scene::look_for(hour, g.water_top[3], studio);
            let mut bg =
                scene::globals(&cam, &look, g.cam_pos[3], g.misc[1], g.water_deep[3], W, H);
            bg.coral = glows.uniforms(studio.reef, g.coral[0]);
            bg.ocean = g.ocean;
            bg.berth = scene::env::wreck::berth(studio.reef, g.ocean[0] as u32);
            bg.deep = g.deep;
            if i == g.cam_right[3] as usize {
                bg.shore = g.shore;
                bg.prior_shore = g.prior_shore;
                bg.gait = g.gait;
                bg.feet = g.feet;
                bg.prior_feet = g.prior_feet;
                bg.stance = g.stance;
            } else {
                scene::env::residents::rest(&mut bg, p.homes[i]);
            }
            let (buffer, group) = &p.groups[i];
            gpu.queue.write_buffer(buffer, 0, bytemuck::bytes_of(&bg));
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("reef preview"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &p.color,
                    resolve_target: Some(&p.single),
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Discard,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &p.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_bind_group(0, group, &[]);
            pass.set_pipeline(&self.background_pl);
            pass.draw(0..3, 0..1);
            pass.set_pipeline(&self.scenery_pl);
            pass.set_vertex_buffer(0, self.scenery_vb.slice(..));
            pass.set_index_buffer(self.scenery_ib.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(self.floors[i].clone(), 0, 0..1);
            pass.draw_indexed(self.floor_count..indices, 0, 0..1);
            if studio.garden {
                pass.draw_indexed(self.gardens[i].clone(), 0, 0..1);
            }
            if !portrait {
                self.fish.draw(&mut pass, false);
            }
            pass.set_pipeline(&self.surface_pl);
            pass.set_vertex_buffer(0, self.surface_vb.slice(..));
            pass.draw(0..6, 0..1);
            if bg.deep[0] > 0. {
                pass.set_pipeline(&self.jelly_pl);
                pass.draw(0..6 * CELLS, 0..12);
            }
            drop(pass);
            let mut dest = self.ui.preview.as_image_copy();
            let i = if portrait { 7 } else { i };
            dest.origin = wgpu::Origin3d {
                x: i as u32 % 4 * W,
                y: i as u32 / 4 * H,
                z: 0,
            };
            enc.copy_texture_to_texture(p.resolved.as_image_copy(), dest, p.resolved.size());
        }
    }
}
