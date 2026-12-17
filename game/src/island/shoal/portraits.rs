//! Draw the original Cove species in the water occupied by the island schools.
//! A tile owns only the course records. All tiles share each species' material.
use super::*;
use crate::{
    fish::{meshgen::FishMesh, species::ALL_SPECIES, texgen, SpeciesAssets},
    gfx::{
        self,
        fishdraw::{FishDraw, FishInstance},
        Gpu,
    },
    island::{wildlife::lod, Camera, Frame},
    util::TAU,
};
use wgpu::BindingResource as R;
mod sharks;

type Matrix = [[f32; 4]; 4];
#[repr(C)]
#[derive(bytemuck::Pod, bytemuck::Zeroable, Clone, Copy)]
struct Rig {
    view_proj: Matrix,
    previous: Matrix,
    light_vp: Matrix,
    cam_pos: [f32; 4],
    sun_dir: [f32; 4],
    jitter: [f32; 4],
    absorb: [f32; 4],
    misc: [f32; 4],
    cam_right: [f32; 4],
}

pub(in crate::island) struct School {
    pub(in crate::island) prior: Option<(f32, Matrix, [f32; 2])>,
    flock: flock::Flock,
    program: FishDraw,
    globals: wgpu::BindGroup,
    rig: wgpu::Buffer,
    material: [usize; ALL_SPECIES.len()],
    dolphin: usize,
    lagoon_ray: usize,
    stride: Vec<f32>,
    lists: Vec<Vec<FishInstance>>,
    indices: Vec<u32>,
    levels: lod::Selector,
    sharks: HashMap<u64, sharks::Frame>,
}

impl School {
    pub(in crate::island) fn review_swimmer(&self, cam: Camera) -> Option<Camera> {
        self.flock.review_swimmer(cam)
    }
    pub(in crate::island) fn shoal_view(
        &self,
        cam: Camera,
        avoid: Option<u64>,
    ) -> Option<(Camera, usize, u64)> {
        self.flock.shoal_view(cam, avoid)
    }
    pub(in crate::island) fn neighbors(&self) -> impl Iterator<Item = (Vec3, f32)> + '_ {
        self.flock.neighbors()
    }
    pub(in crate::island) fn pursuit(&self, cam: Camera, dolphin: bool) -> Option<Camera> {
        self.flock.pursuit(cam, dolphin)
    }
    pub(in crate::island) fn neighborhood(&self, cam: Camera) -> Option<Camera> {
        self.flock.neighborhood(cam)
    }
    pub(in crate::island) fn seek(&self, cam: Camera, which: usize) -> Option<Camera> {
        self.flock.seek(cam, which, true)
    }
    pub(in crate::island) fn settle<'a>(
        &mut self,
        cam: Camera,
        which: usize,
        actors: impl Iterator<Item = &'a Swimmer>,
    ) -> Option<Camera> {
        self.flock.step(cam, actors);
        self.flock.seek(cam, which, false)
    }
    pub(in crate::island) fn watch(&self, cam: Camera, giant: bool) -> Option<Camera> {
        self.flock.watch(cam, giant, true)
    }
    pub(in crate::island) fn refocus<'a>(
        &mut self,
        cam: Camera,
        giant: bool,
        actors: impl Iterator<Item = &'a Swimmer>,
    ) -> Option<Camera> {
        self.flock.step(cam, actors);
        self.flock.watch(cam, giant, false)
    }
    pub(in crate::island) fn bake() -> Vec<SpeciesAssets> {
        std::thread::scope(|scope| {
            let workers: Vec<_> = ALL_SPECIES
                .iter()
                .copied()
                .map(|id| {
                    scope.spawn(move || {
                        let species = species(id);
                        let mesh = meshgen::generate(&species);
                        let tex = texgen::paint(&species, mesh.eye_uv);
                        let albedo_mips = texgen::mip_chain_owned(tex.albedo, tex.size, true);
                        let detail_mips = texgen::mip_chain_owned(tex.detail, tex.size, false);
                        SpeciesAssets {
                            species,
                            mesh,
                            tex_size: tex.size,
                            albedo_mips,
                            detail_mips,
                        }
                    })
                })
                .collect();
            let dolphin = scope.spawn(dolphin::assets);
            let lagoon_ray = scope.spawn(lagoon_ray::assets);
            let mut art: Vec<_> = workers
                .into_iter()
                .map(|thread| thread.join().expect("fish skins"))
                .collect();
            art.push(dolphin.join().expect("dolphin skin"));
            art.push(lagoon_ray.join().expect("spotted ray skin"));
            art.extend(fauna::ALL.map(|kind| kind.asset()));
            art
        })
    }
    pub(in crate::island) fn new(
        gpu: &Gpu,
        frame: &wgpu::Buffer,
        shadow: &wgpu::TextureView,
        cmp: &wgpu::Sampler,
        assets: Vec<SpeciesAssets>,
    ) -> Self {
        let d = &gpu.device;
        let vf = wgpu::ShaderStages::VERTEX_FRAGMENT;
        let f = wgpu::ShaderStages::FRAGMENT;
        let layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Open water school"),
            entries: &[
                gfx::bgl_uniform(0, vf),
                gfx::bgl_uniform(1, vf),
                gfx::bgl_texture(2, f),
                gfx::bgl_sampler(3, f, false),
                gfx::bgl_depth(4, f, false),
                gfx::bgl_sampler(5, f, true),
            ],
        });
        let rig = d.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Island camera for Cove rigs"),
            mapped_at_creation: false,
            size: std::mem::size_of::<Rig>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let tex = gfx::texture_rgba8(
            d,
            &gpu.queue,
            "Scale grain",
            256,
            false,
            &texgen::mip_chain_owned(gfx::renderer::noise_pixels(256), 256, false),
        );
        let noise = gfx::view(&tex);
        let samp = gfx::sampler(d, "Scale repeat", true, 1);
        let resources = [
            frame.as_entire_binding(),
            rig.as_entire_binding(),
            R::TextureView(&noise),
            R::Sampler(&samp),
            R::TextureView(shadow),
            R::Sampler(cmp),
        ];
        let entries: Vec<_> = resources
            .into_iter()
            .enumerate()
            .map(|(i, resource)| wgpu::BindGroupEntry {
                binding: i as u32,
                resource,
            })
            .collect();
        let globals = d.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("School light"),
            layout: &layout,
            entries: &entries,
        });
        let island_fish=gfx::SH_FISH.replace("vec3<f32>(0.06,1.0,0.77) * G.absorb.w", "vec3<f32>(0.065,0.98,0.93) * max(G.absorb.w, 0.85 + 0.57*smoothstep(5.,36.,-in.wpos.y)+0.24*G.misc.x)");
        let island_fish = fauna::shader(&island_fish);
        let mut program = FishDraw::program(
            gpu,
            &assets,
            &layout,
            &layout,
            &[
                include_str!("../shared.wgsl"),
                include_str!("light.wgsl"),
                island_fish.as_str(),
            ],
            1,
        );
        let mut material = [usize::MAX; ALL_SPECIES.len()];
        let mut stride = Vec::with_capacity(assets.len());
        let mut indices = Vec::with_capacity(assets.len() * lod::LEVELS);
        indices.extend(assets.iter().map(|asset| asset.mesh.idx.len() as u32));
        // Kept outside the process-species table so old saves and all
        // process fish (including the resident orca) keep their materials.
        let dolphin = ALL_SPECIES.len();
        let lagoon_ray = dolphin + 1;
        for (i, art) in assets.iter().enumerate() {
            if i < dolphin {
                material[art.species.id.index()] = i;
            }
            stride.push(art.species.swim.stride);
            let lod = if i > lagoon_ray {
                fauna::ALL[i - lagoon_ray - 1].mesh(true)
            } else {
                distant(&art.mesh, art.species.id)
            };
            program.append_lod(d, i, &lod);
            indices.push(lod.idx.len() as u32);
        }
        // All three models share the species uniforms, pigment maps and pose
        // stream. Only the extra vertex and index buffers are resident.
        for (i, art) in assets.iter().enumerate() {
            let coarse = if i > lagoon_ray {
                fauna::ALL[i - lagoon_ray - 1].silhouette()
            } else {
                simplify(&art.mesh, art.species.id, true)
            };
            program.append_lod(d, i, &coarse);
            indices.push(coarse.idx.len() as u32);
        }
        let lists = vec![vec![]; assets.len() * lod::LEVELS];
        Self {
            prior: None,
            flock: flock::Flock::default(),
            program,
            globals,
            rig,
            material,
            dolphin,
            lagoon_ray,
            stride,
            lists,
            indices,
            levels: lod::Selector::default(),
            sharks: HashMap::new(),
        }
    }

    pub(in crate::island) fn prepare<'a>(
        &mut self,
        gpu: &Gpu,
        frame: &Frame,
        cam: Camera,
        actors: impl Iterator<Item = &'a Swimmer>,
        visible: impl Fn(Vec3, Vec3) -> bool,
        force_full: bool,
    ) {
        let sun = frame.sun;
        let history = self.prior.take();
        let data = Rig {
            view_proj: frame.vp,
            previous: history.map_or(frame.vp, |(_, vp, _)| vp),
            light_vp: frame.light,
            cam_pos: frame.eye,
            sun_dir: [-sun[0], -sun[1], -sun[2], 0.],
            jitter: history.map_or([0.; 4], |(_, _, j)| [j[0], j[1], 1., 0.]),
            absorb: frame.water,
            misc: [1. - sun[3], 0., 0., 0.],
            cam_right: [0., 0., 0., frame.habitat[0]],
        };
        gpu.queue
            .write_buffer(&self.rig, 0, bytemuck::bytes_of(&data));
        for batch in &mut self.lists {
            batch.clear();
        }
        // Preserve detail while zooming or rendering at high resolution.
        let focal = frame.viewport[1] * 0.5 / frame.gaze[3];
        self.levels.begin(force_full);
        for fish in self.flock.step(cam, actors) {
            let swimmer = &fish.fish;
            let len = swimmer.length;
            let (pos, dir) = (fish.p, fish.dir);
            let r = Vec3::splat(len * 1.44);
            if !visible(pos - r, pos + r) {
                continue;
            }
            let distance = pos.distance(cam.eye);
            if distance > 104. + len {
                continue;
            }
            let slot = if let Some(kind) = swimmer.visitor {
                self.lagoon_ray + 1 + kind as usize
            } else if swimmer.dolphin {
                self.dolphin
            } else if swimmer.lagoon_ray {
                self.lagoon_ray
            } else {
                self.material[swimmer.id.index()]
            };
            let projected = focal
                * len
                * if swimmer.id == SpeciesId::Manta {
                    2. * meshgen::MANTA_HALF_SPAN
                } else {
                    1.
                }
                / distance.max(0.01);
            let lod = self.levels.level(fish.key, projected) * self.stride.len();
            let mut actor = swimmer.moving(
                pos,
                dir,
                cam.t,
                self.stride[slot],
                fish.bend,
                [fish.stroke.time, fish.stroke.effort, fish.stroke.jaw],
            );
            if lod < self.stride.len() * 2 {
                if let Some((time, _, _)) = history {
                    swimmer.replay(&mut actor, time, self.stride[slot], fish);
                }
            }
            if swimmer.visitor.is_none() && matches!(swimmer.id, SpeciesId::Shark | SpeciesId::Megalodon)
                && distance < 40. {
                sharks::pose(&mut self.sharks, fish.key, slot + lod, &mut actor, history.is_some());
            }
            self.lists[slot + lod].push(actor);
        }
        sharks::finish(&mut self.sharks, &mut self.lists);
        self.program.upload(gpu, &self.lists);
    }
    pub(in crate::island) fn costs(&self) -> [u64; 5] {
        let mut total = [0; 5];
        let width = self.stride.len();
        for (i, list) in self.lists.iter().enumerate() {
            lod::tally(
                &mut total,
                i / width,
                list.len(),
                self.indices[i % width],
                self.indices[i],
            );
        }
        total
    }
    pub(in crate::island) fn draw(&self, p: &mut wgpu::RenderPass<'_>) {
        p.set_bind_group(0, &self.globals, &[]);
        self.program.draw(p, false);
    }
    pub(in crate::island) fn motion(
        &self,
        enc: &mut wgpu::CommandEncoder,
        velocity: &wgpu::Texture,
        z: &wgpu::Texture,
    ) {
        let count = self.stride.len() * 2;
        if self.lists[..count].iter().all(Vec::is_empty) {
            return;
        }
        // The post-water depth hides actors behind either a reef or the
        // moving surface. Preserve existing wave and background vectors.
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Visible school motion"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &gfx::view(velocity),
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &gfx::view(z),
                depth_ops: None,
                stencil_ops: None,
            }),
            ..Default::default()
        });
        pass.set_bind_group(0, &self.globals, &[]);
        self.program.motion_prefix(&mut pass, count);
    }
}

impl Swimmer {
    fn replay(&self, current: &mut FishInstance, time: f32, stride: f32, fish: &flock::Animal) {
        let prior = self.moving(
            fish.old,
            fish.facing,
            time,
            stride,
            fish.flex,
            [fish.previous.time, fish.previous.effort, fish.previous.jaw],
        );
        current.last = [prior.m0, prior.m1, prior.m2, prior.swim];
        current.bite[1] = prior.bite[0];
        current.life[1] = prior.life[0];
    }
    // Fallback placement on the original surveyed arc. Pitch and roll follow
    // the vertical velocity and turning radius instead of sliding sideways.
    pub(super) fn pose(&self, t: f32) -> (Vec3, Vec3) {
        // All members share the surge but each breathes and beats its own
        // tail. Offsetting time along a surveyed arc cannot move a swimmer
        // onto the reef or let the faster juveniles overtake the leader.
        let (amplitude, rate, bob) = match self.id {
            SpeciesId::Orca if self.dolphin => (0.53, 0.77, 1.35),
            SpeciesId::Manta => (0.43, 0.54, 0.60),
            SpeciesId::Shark => (0.39, 0.48, 0.51),
            _ => (0., 0., 0.71),
        };
        let (delay, acceleration) = if amplitude > 0. {
            let (s, c) = (rate * t + self.center.x * 0.077 + self.center.z * 0.061).sin_cos();
            (amplitude * s, 1. + amplitude * rate * c)
        } else {
            (0., 1.)
        };
        let (s, c) = (self.angle + (t + delay) * self.speed).sin_cos();
        let phase = self.length * 79. + self.speed * 124.;
        let (heave, rise) = (t * bob + phase).sin_cos();
        let height = 0.18f32.min(self.length * 0.36);
        let p = self.center + vec3(c * self.radius, heave * height, s * self.radius);
        let rate = self.radius * self.speed * acceleration;
        let tangent = vec3(
            -s * rate,
            (rise * bob * height).clamp(-rate.abs() * 0.16, rate.abs() * 0.16),
            c * rate,
        );
        (p, tangent.try_normalize().unwrap_or(Vec3::X))
    }
    #[cfg(test)]
    fn instance(&self, p: Vec3, dir: Vec3, t: f32, stride: f32) -> FishInstance {
        self.moving(p, dir, t, stride, 0., [t, 0.5, 0.])
    }
    fn moving(
        &self,
        p: Vec3,
        dir: Vec3,
        t: f32,
        stride: f32,
        bend: f32,
        stroke: [f32; 3],
    ) -> FishInstance {
        // Integrate propulsive phase from the animal's actual velocity. Don't
        // speed up its breathing or age when a passing shark scatters a shoal.
        let [clock, work, bite] = stroke;
        let seed = self.pigment;
        let rand = |k| crate::util::hash2(seed as i32, k, 713);
        let phase = TAU * rand(43);

        let speed = self.speed.abs() * self.radius / self.length.max(0.01);
        let rate = self
            .visitor
            .map_or((TAU * speed / stride).clamp(1.25, 16.), |k| {
                k.rhythm() * (0.9 + 0.19 * rand(87))
            });
        let push = if self.dolphin {
            // Apply power just before the speed crest, then coast.
            (t * 0.77 + self.center.x * 0.077 + self.center.z * 0.061 + 0.40 + 0.42 * rand(12))
                .cos()
        } else {
            (t * (0.84 + rand(16) * 0.68) + phase).sin()
        };
        let beat = clock * rate + phase + 0.51 * push;
        let effort = match self.id {
            SpeciesId::Orca if self.dolphin => 0.58 + 0.35 * push,
            SpeciesId::Manta => 0.63 + 0.24 * push,
            SpeciesId::Shark => 0.54 + 0.16 * push,
            _ => (0.48 + 0.11 * push + 0.20 * speed).clamp(0.39, 0.95),
        };
        let effort = (effort * 0.52 + work * 0.62).clamp(0.14, 1.);
        let scull = phase + clock * (2.8 + rand(4) * 2.5) + 0.36 * push;
        let bank = match self.id {
            SpeciesId::Orca if self.dolphin => bend * (0.58 + 0.19 * push) + 0.039 * scull.sin(),
            SpeciesId::Manta => bend * 0.63 + 0.058 * (t * 0.59 + phase).sin(),
            SpeciesId::Shark => bend * (0.52 + 0.12 * push),
            _ => bend * 0.38,
        };
        let up = Vec3::Y + dir.cross(Vec3::Y) * (bank + beat.sin() * 0.021);
        let marker = if self.lantern {
            -1.
        } else if self.id == SpeciesId::Sardine && rand(185) < 0.07 {
            -2.
        } else {
            0.
        };
        // Translucent yellows pick up enough backlight in shallow water
        // to trigger the island's wide bloom. Keep the pigment legible.
        let tint = match self.id {
            SpeciesId::Sardine if self.lantern => [0.13, 0.38, 0.66, marker],
            SpeciesId::YellowTang => [0.69, 0.55, 0.36, marker],
            SpeciesId::Idol => [0.86, 0.86, 0.87, marker],
            SpeciesId::Manta if self.lagoon_ray => [
                0.82 + 0.31 * rand(10),
                0.89 + 0.17 * rand(11),
                0.84 + 0.21 * rand(12),
                marker,
            ],
            _ => [1., 1., 1., marker],
        };
        let mut instance =
            FishInstance::new(p, dir, up, self.length, [beat, effort, bend, scull], tint);
        let intake = 0.5
            - 0.5
                * (TAU * (t * (0.62 + 0.45 * rand(2)) + crate::util::hash2(seed as i32, 1, 711)))
                    .cos();
        let stretch = (0.5 + 0.5 * (t * (0.44 + rand(3) * 0.18) + phase).sin()).powi(19);
        let gape = match self.id {
            SpeciesId::Orca => 0.013 + 0.06 * stretch,
            SpeciesId::Shark => 0.09 + 0.07 * (t * 1.72 + phase).sin() + 0.13 * stretch,
            _ => 0.04 + 0.126 * intake + 0.19 * stretch,
        };
        let rest = if let Some(kind) = self.visitor {
            match kind {
                fauna::Kind::Angler => 0.055 + 0.14 * intake,
                fauna::Kind::Green | fauna::Kind::Hawksbill | fauna::Kind::Leatherback => {
                    0.014 + stretch * 0.106
                }
                _ => 0.009 + 0.082 * stretch,
            }
        } else {
            gape
        };
        instance.bite = [rest.max(bite); 2];
        instance.identify(self.id, seed, 470. + rand(5) * 1600., t);
        instance
    }
}

// Rebuild the parameter grid, including both halves of the dorsal seam.
// Keep a jaw surface and distinct eyes at medium range. Only the smallest
// silhouettes lose the internal mouth. The two halves of a fin stay paired.
fn distant(src: &FishMesh, id: SpeciesId) -> FishMesh {
    simplify(src, id, false)
}
fn simplify(src: &FishMesh, id: SpeciesId, tiny: bool) -> FishMesh {
    use glam::Vec2;
    let mut verts = vec![];
    let mut idx = vec![];
    let mut counts = vec![];
    let mut cells = HashMap::new();
    let mut map = Vec::with_capacity(src.verts.len());
    for &v in &src.verts {
        if v.part > PART_MOUTH || tiny && v.part == PART_MOUTH {
            map.push(u32::MAX);
            continue;
        }
        let p = Vec3::from(v.pos);
        let [u, vv, _] = v.aux;
        let s = if tiny { 0.55 } else { 1. };
        let key = if v.part == PART_MOUTH {
            p * 144.
        } else if v.part == PART_EYE {
            vec3(u * 2.8 * s, vv * 2.8 * s, p.z.signum())
        } else if id == SpeciesId::Manta && p.x < -0.5 {
            vec3(p.x * 26. * s, v.nrm[1] * 1.6, v.nrm[2] * 1.6)
        } else if id == SpeciesId::Manta {
            vec3(
                p.x * 24. * s,
                p.y * 71. * s + v.nrm[1].signum(),
                p.z * 20. * s,
            )
        } else if v.part == PART_BODY && vv < 0. {
            // Giant shark dentition uses negative aux.y and a separate tile.
            if tiny {
                map.push(u32::MAX);
                continue;
            }
            p * 190.
        } else if v.part == PART_BODY {
            let steps = if tiny { 5. } else { 8. };
            let angle = (vv * steps).round();
            let side = if angle == 0. || angle == steps {
                0.
            } else {
                p.z.signum()
            };
            vec3(u * 30. * s, angle, side)
        } else if v.part == PART_CAUDAL && matches!(id, SpeciesId::Orca | SpeciesId::Whale) {
            vec3(p.x * 52. * s, v.nrm[1].signum(), p.z * 45. * s)
        } else if v.part == PART_CAUDAL && matches!(id, SpeciesId::Shark | SpeciesId::Megalodon) {
            vec3(p.x * 54. * s, p.y * 49. * s, v.nrm[2].signum())
        } else if v.part == PART_CAUDAL {
            vec3(u * 18. * s, vv * 5. * s, 0.)
        } else {
            p * (48. * s)
        };
        let cell = (
            v.part as u8,
            vv < 0. && v.part == PART_BODY,
            key.round().as_ivec3().to_array(),
        );
        let i = *cells.entry(cell).or_insert_with(|| {
            verts.push(v);
            counts.push(0u32);
            verts.len() - 1
        });
        counts[i] += 1;
        let f = 1. / counts[i] as f32;
        let w = &mut verts[i];
        w.pos = Vec3::from(w.pos).lerp(p, f).into();
        w.nrm = Vec3::from(w.nrm).lerp(v.nrm.into(), f).into();
        w.uv = Vec2::from(w.uv).lerp(v.uv.into(), f).into();
        w.aux = Vec3::from(w.aux).lerp(v.aux.into(), f).into();
        w.flex += (v.flex - w.flex) * f;
        map.push(i as u32);
    }
    for w in &mut verts {
        w.nrm = Vec3::from(w.nrm).try_normalize().unwrap_or(Vec3::Y).into();
    }
    for tri in src.idx.chunks_exact(3) {
        let [a, b, c] = [0, 1, 2].map(|k| map[tri[k] as usize]);
        if a != b && b != c && c != a && a.max(b).max(c) != u32::MAX {
            idx.extend([a, b, c]);
        }
    }
    FishMesh {
        verts,
        idx,
        eye_uv: src.eye_uv,
        radius: src.radius,
    }
}

// Review cameras track an existing fish without replacing the local school,
// changing the light or inserting a specimen into the scene.
pub(in crate::island) fn portrait<'a>(
    mut cam: Camera,
    index: usize,
    swimmers: impl Iterator<Item = &'a Swimmer>,
) -> Option<Camera> {
    use crate::island::clearance;
    use SpeciesId::*;
    let focus = [BlueTang, Clown, Idol, Shark, Orca, Manta, Grouper, Bream];
    let mut candidates: Vec<_> = swimmers.collect();
    let priority = |a: &&Swimmer| {
        let d = cam.eye.distance(a.center);
        let off = if a.id == focus[index % focus.len()] && !a.dolphin {
            0.
        } else {
            if index < 5 {
                4000.
            } else {
                42.
            }
        };
        d + off
    };
    candidates.sort_by(|a, b| priority(a).total_cmp(&priority(b)));
    for actor in candidates {
        let (p, dir) = actor.pose(cam.t);
        let side = dir.cross(Vec3::Y).normalize_or_zero();
        let framing = (actor.length * 1.5).max(1.08);
        for sign in [1., -1.] {
            let eye = p + (side * sign + dir * 0.25 + Vec3::Y * 0.055) * framing;
            if eye.y > -0.42
                || !(0..6).all(|j| {
                    let q = eye.lerp(p, j as f32 / 6.);
                    terrain::safe(q) && clearance::clear(q, 0.18)
                })
            {
                continue;
            }
            cam.fov = (actor.length * 0.68 / framing).atan().to_degrees() * 2.;
            cam.look(eye, p - dir * (0.074 * actor.length));
            eprintln!(
                "Native school {} {}, length {:.2} m, d {:.2} m, camera {:?}",
                index,
                if actor.dolphin {
                    "Dolphin".to_string()
                } else {
                    format!("{:?}", actor.id)
                },
                actor.length,
                eye.distance(p),
                eye
            );
            return Some(cam);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    fn course(speed: f32) -> Swimmer {
        Swimmer {
            visitor: None,
            id: SpeciesId::BlueTang,
            dolphin: false,
            lagoon_ray: false,
            lantern: false,
            pigment: 0xc3ad812b,
            center: vec3(-506., -3., 578.),
            angle: 1.9,
            radius: 2.6,
            speed,
            length: 0.56,
        }
    }

    #[test]
    fn every_school_and_giant_has_three_distinct_valid_models() {
        let schools = ALL_SPECIES
            .into_iter()
            .map(|id| (format!("{id:?}"), id, meshgen::generate(&species(id))));
        let variants = [
            ("Dolphin".to_string(), SpeciesId::Orca, dolphin::mesh()),
            (
                "LagoonRay".to_string(),
                SpeciesId::Manta,
                meshgen::generate(&species(SpeciesId::Manta)),
            ),
        ];
        for (name, id, near) in schools.chain(variants) {
            let mid = distant(&near, id);
            let far = simplify(&near, id, true);
            eprintln!(
                "School {name} triangles {} {} {}",
                near.idx.len() / 3,
                mid.idx.len() / 3,
                far.idx.len() / 3
            );
            assert!(
                near.idx.len() > mid.idx.len() && mid.idx.len() > far.idx.len(),
                "{name}"
            );
            for mesh in [mid, far] {
                assert!(mesh.idx.len() >= 9);
                for &i in &mesh.idx {
                    let v = mesh.verts[i as usize];
                    assert!(Vec3::from(v.nrm).is_normalized());
                    assert!(Vec3::from(v.pos).is_finite());
                    assert!(v
                        .uv
                        .iter()
                        .all(|uv| uv.is_finite() && (0.0..=1.).contains(uv)));
                }
            }
        }
    }

    #[test]
    fn distant_fish_keep_both_eyes_their_atlas_and_their_skeleton() {
        for id in ALL_SPECIES
            .into_iter()
            .filter(|id| !matches!(id, SpeciesId::Whale | SpeciesId::Megalodon))
        {
            let spec = species(id);
            let art = meshgen::generate(&spec);
            let lod = distant(&art, id);
            eprintln!(
                "{id:?}: {} near tris, {} distant tris",
                art.idx.len() / 3,
                lod.idx.len() / 3
            );
            assert!(
                lod.idx.len() < art.idx.len() && lod.idx.len() > 1200,
                "{id:?}"
            );
            assert_eq!(lod.idx.len() % 3, 0);
            for &i in &lod.idx {
                let v = lod.verts[i as usize];
                assert!(Vec3::from(v.nrm).is_normalized());
                assert!(
                    v.uv.iter()
                        .all(|u| u.is_finite() && (0.0..=1.0).contains(u)),
                    "{id:?} {:?}",
                    v.uv
                );
            }
            // Shark eyes use the shader's pigmented orbital patch.
            for sign in [-1., 1.].into_iter().filter(|_| id != SpeciesId::Shark) {
                assert!(
                    lod.verts
                        .iter()
                        .any(|v| v.part == PART_EYE && v.pos[2] * sign > 0.),
                    "{id:?}"
                );
            }
            assert!(lod
                .verts
                .iter()
                .any(|v| v.part == PART_BODY && v.pos[0] > 0.36));
            assert!(lod.verts.iter().any(|v| v.pos[0] < -0.5));
            if id != SpeciesId::Manta {
                assert!(art.verts.iter().any(|v| v.part >= PART_MOUTH), "{id:?}");
                assert!(lod.verts.iter().any(|v| v.part == PART_CAUDAL), "{id:?}");
            }
        }
    }

    #[test]
    fn a_deep_school_shares_its_photophores_but_each_fish_keeps_its_own_skin() {
        let proxy = Model::loft(SpeciesId::Sardine, true);
        let mut have = [false; 2];
        for lane in 0..32 {
            let mut fish = Mesh::default();
            let p = vec3(lane as f32 * 13.6, -68., -510.);
            for n in 0..6 {
                let t = n as f32;
                proxy.emit(
                    &mut fish,
                    p + Vec3::Y * t * 0.21,
                    t * 0.54,
                    3.1,
                    -0.21,
                    0.85 - t * 0.04,
                );
            }
            let first = fish.swimmers[0];
            have[first.lantern as usize] = true;
            for other in &fish.swimmers[1..] {
                assert_eq!(other.lantern, first.lantern);
                assert_ne!(other.pigment, first.pigment);
            }
        }
        assert_eq!(have, [true, true]);
    }

    #[test]
    fn fallback_uses_surveyed_course_and_maintains_identity_when_streamed() {
        for rate in [-0.32, 0.43] {
            let fish = course(rate);
            let mut pigmentation = None;
            let mut breath: Vec<f32> = vec![];
            let mut gape: Vec<f32> = vec![];
            for step in 0..144 {
                let time = step as f32 / 48.;
                let (p, d) = fish.pose(time);
                let radial = (p - fish.center).with_y(0.);
                assert!((radial.length() - fish.radius).abs() < 0.0001);
                assert!((p.y - fish.center.y).abs() <= 0.1801);
                assert!(radial.dot(d).abs() < 0.0001);
                assert!(d.dot(fish.pose(time + 0.01).0 - p) > 0.);
                let a = fish.instance(p, d, time, 0.67);
                let identity = [a.life[2], a.life[3]];
                assert_eq!(*pigmentation.get_or_insert(identity), identity);
                breath.push(a.life[0]);
                gape.push(a.bite[0]);
            }
            assert!(breath.iter().any(|b| (*b - breath[0]).abs() > 0.14));
            assert!(gape.iter().any(|b| (*b - gape[0]).abs() > 0.025));
        }
    }

    #[test]
    fn surveyed_dolphin_fallback_preserves_spacing() {
        let mut lead = course(-0.35);
        lead.id = SpeciesId::Orca;
        lead.dolphin = true;
        lead.length = 2.10;
        lead.radius = 7.2;
        let mut calf = lead;
        calf.length = 1.46;
        calf.radius = 6.73;
        calf.angle += 0.58;
        let mut speeds: Vec<f32> = vec![];
        for step in 0..360 {
            let t = step as f32 * 0.07;
            let (p, dir) = lead.pose(t);
            let (q, _) = calf.pose(t);
            let expected = (lead.radius.powi(2) + calf.radius.powi(2)
                - 2. * lead.radius * calf.radius * 0.58f32.cos())
            .sqrt();
            assert!(((p - q).with_y(0.).length() - expected).abs() < 0.0002);
            let velocity = (lead.pose(t + 0.02).0 - p) / 0.02;
            assert!(velocity.normalize().dot(dir) > 0.99);
            speeds.push(velocity.length());
        }
        assert!(speeds.iter().any(|&s| s < 1.65) && speeds.iter().any(|&s| s > 3.22));
    }

    #[test]
    fn extracting_streamed_actors_preserves_other_materials_and_indices() {
        let mut m = Mesh::default();
        let face = |m: &mut Mesh, mat| {
            let first = m.v(Vec3::ZERO, Vec3::Y, Vec3::ZERO, mat, 0.);
            m.v(Vec3::X, Vec3::Y, Vec3::ZERO, mat, 0.);
            m.v(Vec3::Z, Vec3::Y, Vec3::ZERO, mat, 0.);
            m.tri(first, first + 2, first + 1);
        };
        for mat in [5., 10., 12., 10., 11.] {
            face(&mut m, mat);
        }
        m.swimmers.extend([course(0.36), course(-0.29)]);
        let actors = super::super::take(&mut m);
        assert_eq!(actors.len(), 2);
        assert_eq!(actors[0].center, vec3(-506., -3., 578.));
        assert_eq!(m.idx, [0, 2, 1, 3, 5, 4, 6, 8, 7]);
        assert_eq!(m.vtx[3].mat, 12.);
        assert_eq!(m.vtx[8].mat, 11.);
        assert!(super::super::take(&mut m).is_empty());
    }
}
