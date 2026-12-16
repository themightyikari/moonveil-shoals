//! Occasional marine visitors, independent of the RAM-backed fish. The six
//! meshes share one static vertex stream. Each pass submits at most one range.
use super::*;
use std::ops::Range;
use wgpu::util::DeviceExt;
mod models;
const SH_VISITORS: &str = include_str!("shaders/visitors.wgsl");

#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
struct Vertex {
    p: [f32; 3],
    n: [f32; 3],
    uv: [f32; 2],
    // material, joint, distance along joint, side or arm azimuth
    tags: [f32; 4],
    species: u32,
}

pub struct Visitors {
    vb: wgpu::Buffer,
    ib: wgpu::Buffer,
    ranges: [Range<u32>; 6],
    scene: wgpu::RenderPipeline,
    depth: wgpu::RenderPipeline,
    velocity: wgpu::RenderPipeline,
}

// 0 disabled, 1 automatic, 2..=7 single-species framing. Rows start with
// the most characteristic animal of each reef. Prehistory adds one extra
// visit to the cycle without displacing a living species.
fn choose(mode: f32, prehistory: bool, reef: f32, seconds: f32) -> Option<u32> {
    scheduled(mode as u32, prehistory, reef, seconds, [1; 6])
}

pub(crate) fn scheduled(
    mode: u32,
    prehistory: bool,
    reef: f32,
    seconds: f32,
    weights: [u8; 6],
) -> Option<u32> {
    const ROUTES: [[u32; 5]; 7] = [
        [0, 4, 2, 3, 1],
        [3, 0, 4, 1, 2],
        [4, 1, 0, 2, 3],
        [1, 2, 4, 3, 0],
        [3, 4, 0, 1, 2],
        [2, 0, 3, 4, 1],
        [2, 3, 1, 0, 4],
    ];
    match mode {
        0 => None,
        1 => {
            // Same 58 s clock as journey() in visitors.wgsl. Keep the
            // entry and exit beyond the frustum before skipping the draw.
            let t = seconds + 18.;
            if t.rem_euclid(58.) >= 36. {
                return None;
            }
            let route = ROUTES[(reef as usize).min(6)];
            let total: usize = weights[..if prehistory { 6 } else { 5 }]
                .iter()
                .map(|x| *x as usize)
                .sum();
            if total == 0 {
                return None;
            }
            let mut slot = (t / 58.).floor() as usize % total;
            // Interleave repeats so a frequent visitor still leaves room
            // for other species. No allocations in the frame loop.
            for round in 0..3 {
                for id in prehistory.then_some(5).into_iter().chain(route) {
                    if weights[id as usize] <= round {
                        continue;
                    }
                    if slot == 0 {
                        return Some(id);
                    }
                    slot -= 1;
                }
            }
            None
        }
        x @ 2..=7 => Some(x - 2),
        x @ 8..=13 => Some(x - 8),
        _ => None,
    }
}

impl Visitors {
    pub fn new(
        device: &wgpu::Device,
        scene_bgl: &wgpu::BindGroupLayout,
        globals_bgl: &wgpu::BindGroupLayout,
    ) -> Self {
        let mut mesh = models::Mesh::default();
        let ranges = std::array::from_fn(|i| {
            let start = mesh.indices.len() as u32;
            // Pass the species through the vertex buffer. DX12 can expose
            // a draw-local instance zero in nested shader functions.
            let first = mesh.vertices.len();
            mesh.add(i);
            for v in &mut mesh.vertices[first..] { v.species = i as u32; }
            start..mesh.indices.len() as u32
        });
        let vb = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Visitor skins"),
            contents: bytemuck::cast_slice(&mesh.vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let ib = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Visitor triangles"),
            contents: bytemuck::cast_slice(&mesh.indices),
            usage: wgpu::BufferUsages::INDEX,
        });
        let attrs = wgpu::vertex_attr_array![0=>Float32x3,1=>Float32x3,2=>Float32x2,3=>Float32x4,4=>Uint32];
        let buffers = [wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &attrs,
        }];
        let layout = |bgl: &wgpu::BindGroupLayout| {
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("Visitors"),
                bind_group_layouts: &[bgl],
                push_constant_ranges: &[],
            })
        };
        let module = shader(device, "Visitors", &[SH_COMMON, SH_SCENE, SH_VISITORS]);
        let scene_layout = layout(scene_bgl);
        let scene = pipeline(
            device,
            PipeDesc {
                label: "Visitor skin",
                layout: &scene_layout,
                module: &module,
                vs: "vs_main",
                fs: Some("fs_main"),
                buffers: &buffers,
                targets: &[color_target(HDR_FORMAT, None)],
                depth: Some(depth_state(true, wgpu::CompareFunction::Less)),
                samples: SAMPLES,
                alpha_to_coverage: false,
            },
        );
        let depth = pipeline(
            device,
            PipeDesc {
                label: "Visitor shadow",
                layout: &layout(globals_bgl),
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
        let velocity = pipeline(
            device,
            PipeDesc {
                label: "Visitor motion",
                layout: &scene_layout,
                module: &module,
                vs: "vs_motion",
                fs: Some("fs_velocity"),
                buffers: &buffers,
                targets: &[color_target(wgpu::TextureFormat::Rg16Float, None)],
                depth: Some(depth_state(false, wgpu::CompareFunction::LessEqual)),
                samples: SAMPLES,
                alpha_to_coverage: false,
            },
        );
        Self {
            vb,
            ib,
            ranges,
            scene,
            depth,
            velocity,
        }
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>, g: &Globals, shadow: bool) {
        self.submit(pass, g, if shadow { &self.depth } else { &self.scene });
    }

    pub fn motion(&self, pass: &mut wgpu::RenderPass<'_>, g: &Globals) {
        self.submit(pass, g, &self.velocity);
    }

    fn submit(&self, pass: &mut wgpu::RenderPass<'_>, g: &Globals, pl: &wgpu::RenderPipeline) {
        let Some(i) = choose(g.ocean[1], g.ocean[2] > 0.5, g.cam_right[3], g.cam_pos[3]) else {
            return;
        };
        pass.set_pipeline(pl);
        pass.set_vertex_buffer(0, self.vb.slice(..));
        pass.set_index_buffer(self.ib.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(self.ranges[i as usize].clone(), 0, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn previews_and_routes_obey_theme() {
        for reef in 0..7 {
            for old in [false, true] {
                let count = if old { 6 } else { 5 };
                let mut ids = Vec::new();
                for n in 0..count {
                    let t = n as f32 * 58.;
                    ids.push(choose(1., old, reef as f32, t).unwrap());
                    assert_eq!(choose(1., old, reef as f32, t + 24.), None);
                    assert_eq!(choose(0., old, reef as f32, t), None);
                    assert_eq!(choose(n as f32 + 2., old, reef as f32, t + 24.), Some(n));
                }
                ids.sort_unstable();
                assert_eq!(ids, (0..count).collect::<Vec<_>>());
            }
        }
    }

    #[test]
    fn squid_has_eight_arms_and_two_long_feeding_tentacles() {
        let mut mesh = models::Mesh::default();
        mesh.add(1);
        let mut roots = Vec::new();
        let mut arm_count = [0, 0];
        for v in &mesh.vertices {
            let [material, joint, s, angle] = v.tags;
            if joint != 3. && joint != 9. {
                continue;
            }
            let long = joint == 9.;
            let span = v.uv[1];
            assert!((0.0..=1.).contains(&s));
            assert!(if long {
                (0.76..0.9).contains(&span)
            } else {
                (0.34..0.48).contains(&span)
            });
            // The shader transports a straight strand to a curved one.
            // Discs and cups must agree on the local rest frame at every ring.
            let r = if long { 0.020 } else { 0.036 };
            let center = glam::vec3(-0.014 - span * s, r * angle.cos(), r * angle.sin());
            let offset = glam::Vec3::from(v.p) - center;
            assert!(offset.length() < 0.031);
            if material == 0. {
                assert!(offset.x.abs() < 1e-6);
                if s == 0. && !roots.contains(&angle) {
                    roots.push(angle);
                    arm_count[long as usize] += 1;
                }
            } else {
                assert_eq!(material, 8.);
                if long {
                    assert!(s > 0.79);
                }
            }
        }
        assert_eq!(arm_count, [8, 2]);
        for angle in roots {
            let vertices = mesh.vertices.iter().filter(|v| v.tags[3] == angle);
            assert!(vertices.clone().any(|v| v.tags[2] == 1.));
            assert!(vertices.clone().any(|v| v.tags[0] == 8.));
            assert!(vertices.count() >= 750);
        }
    }

    #[test]
    fn octopus_cups_follow_all_eight_articulated_arms() {
        let mut mesh = models::Mesh::default();
        mesh.add(2);
        let mut roots = Vec::new();
        for v in &mesh.vertices {
            let [material, joint, u, w] = v.tags;
            if joint != 3. { continue; }
            let length = v.uv[1];
            assert!((0.62..0.77).contains(&length));
            let center = glam::vec3(-0.033 - length*u, -0.031 + 0.088*w.cos(), 0.088*w.sin());
            let delta = glam::Vec3::from(v.p) - center;
            assert!(delta.length() < 0.076);
            if material == 0. {
                assert!(delta.x.abs() < 1e-6);
                if u == 0. && !roots.contains(&w) { roots.push(w); }
            }
        }
        assert_eq!(roots.len(), 8);
        for w in roots {
            let mut strand = mesh.vertices.iter().filter(|v| v.tags[1] == 3. && v.tags[3] == w);
            assert!(strand.clone().any(|v| v.tags[2] == 1.));
            assert!(strand.any(|v| v.tags[0] == 8. && v.tags[2] > 0.8));
        }
    }

    #[test]
    fn all_animals_have_finite_local_geometry_and_joints() {
        for i in 0..6 {
            let mut m = models::Mesh::default();
            m.add(i);
            assert!(m.vertices.len() > 1500 && m.vertices.len() < 65000);
            assert!(
                m.indices.len() % 3 == 0
                    && m.indices.iter().all(|&x| (x as usize) < m.vertices.len())
            );
            assert!(m.vertices.iter().any(|v| v.tags[1] > 0.));
            for v in &m.vertices {
                assert!(v.p.iter().all(|x| x.abs() < 1.1), "visitor {i}, {:?}", v.p);
                assert!((glam::Vec3::from(v.n).length() - 1.).abs() < 0.01);
                assert!(v.tags.iter().chain(&v.uv).all(|x| x.is_finite()));
            }
        }
    }
}
