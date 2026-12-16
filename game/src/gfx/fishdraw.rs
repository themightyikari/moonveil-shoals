//! Balıkların GPU kaynakları: tür başına ağ ve doku, ortak örnek arabelleği.

use super::*;
use crate::fish::meshgen::{FishVertex, MANTA_HALF_SPAN};
use crate::fish::species::{SpeciesId,SwimMode};
use crate::fish::SpeciesAssets;
use wgpu::util::DeviceExt;

/// fish.wgsl'deki örnek girdileriyle aynı düzen (168 bayt).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct FishInstance {
    pub m0: [f32; 4],
    pub m1: [f32; 4],
    pub m2: [f32; 4],
    /// faz, efor, bükülme, göğüs yüzgeci fazı
    pub swim: [f32; 4],
    /// rgb çarpan, w = vurgu
    pub tint: [f32; 4],
    pub last: [[f32;4];4],
    /// Jaw opening in the current and previous rendered poses.
    pub bite: [f32; 2],
    /// Current and previous gill expansion, pigment seed, visual maturity.
    pub life:[f32;4],
}

impl FishInstance {
    /// Pigmentation belongs to a program, regardless of its current position
    /// or draw order. Age is time in this tank, not OS process uptime.
    pub fn identify(&mut self, id:SpeciesId, seed:u32, age:f32, clock:f32) {
        use crate::util::{hash2,smoothstep,TAU};
        let noise=|n| hash2(seed as i32,n,713);
        let phase=hash2(seed as i32,1,711);
        let frequency=match id {
            SpeciesId::Whale|SpeciesId::Orca=>0.,
            SpeciesId::Shark|SpeciesId::Megalodon=>0.28+noise(2)*0.15,
            SpeciesId::Manta=>0.38,
            _=>0.62+0.45*noise(2)
        };
        let breath=if frequency==0. {0.} else {
            // Opercular expansion follows the oral intake, then vents.
            let cycle=(clock*frequency+phase+0.38).fract();
            let g=0.5-0.5*(cycle*TAU).cos();
            let wave=g*(0.54+0.46*g);
            let pumping=0.11+(0.64+0.15*noise(5))*wave;
            (pumping+0.40*smoothstep(0.32,0.98,self.bite[0])).min(1.24)
        };
        let maturity=0.12+0.54*noise(3)+0.34*smoothstep(30.,1800.,age);
        self.life=[breath,breath,noise(7),maturity];
    }

    /// `fwd`: burnun baktığı yön, `up`: sırt yönü (yaklaşık), `len`: boy (dünya birimi).
    pub fn new(pos: glam::Vec3, fwd: glam::Vec3, up: glam::Vec3, len: f32, swim: [f32; 4], tint: [f32; 4]) -> FishInstance {
        let f = fwd.normalize_or_zero();
        let mut r = f.cross(up).normalize_or_zero();
        if r == glam::Vec3::ZERO {
            r = f.any_orthonormal_vector();
        }
        let u = r.cross(f);
        FishInstance {
            m0: [f.x * len, u.x * len, r.x * len, pos.x],
            m1: [f.y * len, u.y * len, r.y * len, pos.y],
            m2: [f.z * len, u.z * len, r.z * len, pos.z],
            swim,
            tint,
            last:[[0.;4];4],
            bite: [0.; 2],
            life:[0.32,0.32,0.43,0.65],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct SpeciesUniform {
    swim: [f32; 4],
    env: [f32; 4],
    fin: [f32; 4],
    mat: [f32; 4],
    eye: [f32; 4],
    anatomy:[f32;4],
}

struct SpeciesGpu {
    vb: wgpu::Buffer,
    ib: wgpu::Buffer,
    index_count: u32,
    bind_group: wgpu::BindGroup,
    range: std::ops::Range<u32>,
}

pub struct FishDraw {
    species: Vec<SpeciesGpu>,
    instances: DynBuffer,
    pipeline: wgpu::RenderPipeline,
    shadow_pipeline: wgpu::RenderPipeline,
    velocity:wgpu::RenderPipeline,
}

impl FishDraw {
    pub fn new(gpu: &Gpu, assets: &[SpeciesAssets], scene_bgl: &wgpu::BindGroupLayout, globals_bgl: &wgpu::BindGroupLayout) -> FishDraw {
        Self::program(gpu, assets, scene_bgl, globals_bgl, &[SH_COMMON, SH_SCENE, SH_FISH], SAMPLES)
    }
    /// The island supplies its own light, shadow map and water attenuation.
    /// Both scenes share the same species rigs, skin maps and material shader.
    pub(crate) fn program(gpu: &Gpu, assets: &[SpeciesAssets], scene_bgl: &wgpu::BindGroupLayout, globals_bgl: &wgpu::BindGroupLayout, sources: &[&str], samples: u32) -> FishDraw {
        let device = &gpu.device;
        let vf = wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT;
        let f = wgpu::ShaderStages::FRAGMENT;
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("fish bgl"),
            entries: &[bgl_uniform(0, vf), bgl_texture(1, f), bgl_texture(2, f), bgl_sampler(3, f, false)],
        });
        let samp = sampler(device, "fish sampler", false, 8);
        let module = shader(device, "fish", sources);

        let vattrs = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Float32x2, 4 => Float32x3];
        let iattrs = wgpu::vertex_attr_array![5 => Float32x4, 6 => Float32x4, 7 => Float32x4, 8 => Float32x4, 9 => Float32x4, 10=>Float32x4, 11=>Float32x4,12=>Float32x4,13=>Float32x4,14=>Float32x2,15=>Float32x4];
        let buffers = [
            wgpu::VertexBufferLayout { array_stride: std::mem::size_of::<FishVertex>() as u64, step_mode: wgpu::VertexStepMode::Vertex, attributes: &vattrs },
            wgpu::VertexBufferLayout { array_stride: std::mem::size_of::<FishInstance>() as u64, step_mode: wgpu::VertexStepMode::Instance, attributes: &iattrs },
        ];
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("fish layout"), bind_group_layouts: &[scene_bgl, &bgl], push_constant_ranges: &[] });
        let shadow_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("fish shadow layout"), bind_group_layouts: &[globals_bgl, &bgl], push_constant_ranges: &[] });
        let pipeline = super::pipeline(
            device,
            PipeDesc {
                label: "fish",
                layout: &layout,
                module: &module,
                vs: "vs_main",
                fs: Some("fs_main"),
                buffers: &buffers,
                targets: &[color_target(HDR_FORMAT, (samples == 1).then_some(wgpu::BlendState::ALPHA_BLENDING))],
                depth: Some(depth_state(true, wgpu::CompareFunction::Less)),
                samples,
                alpha_to_coverage: samples > 1,
            },
        );
        let shadow_pipeline = super::pipeline(
            device,
            PipeDesc {
                label: "fish shadow",
                layout: &shadow_layout,
                module: &module,
                vs: "vs_shadow",
                fs: None,
                buffers: &buffers,
                targets: &[],
                depth: Some(shadow_depth_state()),
                samples: 1,
                alpha_to_coverage: false,
            },
        );

        let species = assets
            .iter()
            .map(|a| {
                let sp = &a.species;
                let name = crate::lang::in_lang(sp.id.name(), crate::lang::Lang::En);
                let vb = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some(name), contents: bytemuck::cast_slice(&a.mesh.verts), usage: wgpu::BufferUsages::VERTEX });
                let ib = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some(name), contents: bytemuck::cast_slice(&a.mesh.idx), usage: wgpu::BufferUsages::INDEX });
                let albedo = texture_rgba8(device, &gpu.queue, name, a.tex_size, true, &a.albedo_mips);
                // Retain the high-frequency normal and roughness layer in close-ups.
                let detail = texture_rgba8(device, &gpu.queue, name, a.tex_size, false, &a.detail_mips);
                let k = crate::util::TAU / sp.swim.wavelength;
                let pivot = if sp.swim.mode == SwimMode::Ray { MANTA_HALF_SPAN } else { sp.swim.pivot };
                let uni = SpeciesUniform {
                    swim: [sp.swim.mode as u32 as f32, k, sp.swim.tail_amp, 0.0],
                    env: [sp.swim.env[0], sp.swim.env[1], sp.swim.env[2], pivot],
                    fin: [sp.swim.fin_ripple, sp.swim.caudal_lag, sp.swim.pect_amp, sp.mat.fin_translucency],
                    mat: [sp.mat.silver, sp.mat.rough, sp.mat.irid, sp.mat.scale_bump],
                    anatomy:[sp.id.index() as f32,sp.gill_u,sp.scales.count,
                        match sp.id {SpeciesId::Orca|SpeciesId::Whale=>0.,SpeciesId::Shark|SpeciesId::Megalodon=>0.76,_=>1.}],
                    eye: [sp.mat.iris[0], sp.mat.iris[1], sp.mat.iris[2], sp.mat.pupil],
                };
                let ubuf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some(name), contents: bytemuck::bytes_of(&uni), usage: wgpu::BufferUsages::UNIFORM });
                let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some(name),
                    layout: &bgl,
                    entries: &[
                        wgpu::BindGroupEntry { binding: 0, resource: ubuf.as_entire_binding() },
                        wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&view(&albedo)) },
                        wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&view(&detail)) },
                        wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::Sampler(&samp) },
                    ],
                });
                SpeciesGpu { vb, ib, index_count: a.mesh.idx.len() as u32, bind_group, range: 0..0 }
            })
            .collect();
        let velocity=super::pipeline(device,PipeDesc{label:"Fish motion",layout:&layout,module:&module,vs:"vs_main",fs:Some("fs_velocity"),buffers:&buffers,
            targets:&[color_target(wgpu::TextureFormat::Rg16Float,None)],depth:Some(depth_state(false,wgpu::CompareFunction::LessEqual)),samples,alpha_to_coverage:false});
        let instances = DynBuffer::new(device, "fish instances", 256 * std::mem::size_of::<FishInstance>() as u64);
        FishDraw { species, instances, pipeline, shadow_pipeline, velocity }
    }

    pub(crate) fn append_lod(&mut self, device:&wgpu::Device, source:usize, mesh:&crate::fish::meshgen::FishMesh) {
        let buffer = |contents:&[u8],usage| device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Distant fish"), contents, usage,
        });
        let vb = buffer(bytemuck::cast_slice(&mesh.verts),wgpu::BufferUsages::VERTEX);
        let ib = buffer(bytemuck::cast_slice(&mesh.idx),wgpu::BufferUsages::INDEX);
        let bind_group = self.species[source].bind_group.clone();
        self.species.push(SpeciesGpu {vb, ib, bind_group, index_count:mesh.idx.len() as u32, range:0..0});
    }

    /// `lists[i]`: i. türün bu karede çizilecek örnekleri.
    pub fn upload(&mut self, gpu: &Gpu, lists: &[Vec<FishInstance>]) {
        // All three passes use the same packed stream. Write straight into
        // one mapped staging allocation, including when some species are absent.
        let mut total = 0;
        for (i, sp) in self.species.iter_mut().enumerate() {
            let n = lists.get(i).map_or(0, Vec::len) as u32;
            sp.range = total..total + n;
            total += n;
        }
        let bytes = u64::from(total) * std::mem::size_of::<FishInstance>() as u64;
        let Some(size) = wgpu::BufferSize::new(bytes) else { return };
        self.instances.ensure_capacity(&gpu.device, bytes);
        let mut staging = gpu.queue.write_buffer_with(&self.instances.buf, 0, size);
        let mut offset = 0;
        for list in lists.iter().take(self.species.len()).filter(|list| !list.is_empty()) {
            let data: &[u8] = bytemuck::cast_slice(list);
            if let Some(dst) = &mut staging {
                dst[offset..offset + data.len()].copy_from_slice(data);
            } else {
                gpu.queue.write_buffer(&self.instances.buf, offset as u64, data);
            }
            offset += data.len();
        }
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>, shadow: bool) {
        pass.set_pipeline(if shadow { &self.shadow_pipeline } else { &self.pipeline });
        self.meshes(pass, self.species.len());
    }
    pub fn motion(&self,pass:&mut wgpu::RenderPass<'_>){
        self.motion_prefix(pass,self.species.len());
    }
    pub(crate) fn motion_prefix(&self,pass:&mut wgpu::RenderPass<'_>,count:usize){
        pass.set_pipeline(&self.velocity);
        self.meshes(pass,count);
    }
    fn meshes(&self,pass:&mut wgpu::RenderPass<'_>,count:usize){
        pass.set_vertex_buffer(1, self.instances.buf.slice(..));
        for sp in self.species.iter().take(count) {
            if sp.range.is_empty() {
                continue;
            }
            pass.set_bind_group(1, &sp.bind_group, &[]);
            pass.set_vertex_buffer(0, sp.vb.slice(..));
            pass.set_index_buffer(sp.ib.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..sp.index_count, 0, sp.range.clone());
        }
    }
}

#[cfg(test)]
mod life_tests {
    use super::*;
    use crate::fish::species::ALL_SPECIES;
    use glam::Vec3;

    fn actor() -> FishInstance {
        FishInstance::new(Vec3::ZERO, Vec3::X, Vec3::Y, 1., [0.;4], [1.;4])
    }

    #[test]
    fn instance_layout_matches_wgsl() {
        assert_eq!(std::mem::size_of::<FishInstance>(), 168);
        assert_eq!(std::mem::offset_of!(FishInstance, life), 152);
    }

    #[test]
    fn only_gill_breathers_pump_even_when_the_jaw_is_still() {
        for species in ALL_SPECIES {
            let mut f = actor();
            let mut range = (2.0_f32, 0.0_f32);
            for tick in 0..280 {
                f.identify(species, 34, 800., tick as f32 / 60.);
                let g = f.life[0];
                assert!((0.0..=1.24).contains(&g));
                range = (range.0.min(g), range.1.max(g));
            }
            if matches!(species, SpeciesId::Orca | SpeciesId::Whale) {
                assert_eq!(range, (0., 0.));
            } else {
                assert!(range.1 - range.0 > 0.6);
            }
        }
    }

    #[test]
    fn pigment_is_persistent_and_age_is_bounded() {
        let mut f = actor();
        f.identify(SpeciesId::BlueTang, 100, 0., 0.);
        let initial = f.life;
        f.identify(SpeciesId::BlueTang, 100, 7200., 7200.);
        assert_eq!(f.life[2], initial[2]);
        assert!((f.life[3] - initial[3] - 0.34).abs() < 1e-5);
        assert!(f.life[3] <= 1.);
        f.identify(SpeciesId::BlueTang, 101, 7200., 7200.);
        assert_ne!(f.life[2], initial[2]);
    }
}
