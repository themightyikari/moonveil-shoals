use super::*;
pub(super) mod fx;
mod sectors;
mod stream;
use wgpu::{
    BindingResource as R, CompareFunction as C, LoadOp as L, ShaderStages as S, TextureFormat as F,
    TextureUsages as U,
};
const HDR: F = F::Rgba16Float;
const Z: F = F::Depth32Float;
const BASE: U = U::RENDER_ATTACHMENT.union(U::TEXTURE_BINDING);
const HEADER: &str = include_str!("shared.wgsl");

fn texture(d: &wgpu::Device, w: u32, h: u32, f: F, usage: U) -> wgpu::Texture {
    gfx::target_texture(d, "Island", w, h, f, 1, usage)
}
fn bind(d: &wgpu::Device, l: &wgpu::BindGroupLayout, items: &[R]) -> wgpu::BindGroup {
    let entries: Vec<_> = items
        .iter()
        .enumerate()
        .map(|(i, r)| wgpu::BindGroupEntry {
            binding: i as u32,
            resource: r.clone(),
        })
        .collect();
    d.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: l,
        entries: &entries,
    })
}
struct Targets {
    glow: [wgpu::TextureView; 2],
    glow_input: [wgpu::BindGroup; 2],
    scene: wgpu::Texture,
    z: wgpu::Texture,
    combined: wgpu::Texture,
    waves: wgpu::Texture,
    submerged: wgpu::Texture,
    refraction: wgpu::BindGroup,
    grade: wgpu::BindGroup,
}
impl Targets {
    fn new(d: &wgpu::Device, w: u32, h: u32, layout: &wgpu::BindGroupLayout) -> Self {
        let scene = texture(d, w, h, HDR, BASE | U::COPY_SRC);
        let z = texture(d, w, h, Z, BASE | U::COPY_SRC);
        let combined = texture(d, w, h, HDR, BASE | U::COPY_DST);
        let waves = texture(d, w, h, Z, BASE | U::COPY_DST | U::COPY_SRC);
        let submerged = texture(d, w, h, Z, U::TEXTURE_BINDING | U::COPY_DST);
        let smp = gfx::sampler(d, "Refraction", false, 1);
        let input = |c: &wgpu::Texture, z: &wgpu::Texture| {
            bind(
                d,
                layout,
                &[
                    R::TextureView(&gfx::view(c)),
                    R::TextureView(&gfx::view(z)),
                    R::Sampler(&smp),
                ],
            )
        };
        let refraction = input(&scene, &z);
        let grade = input(&combined, &waves);
        let blurred = || texture(d, w.div_ceil(4), h.div_ceil(4), HDR, BASE);
        let a = blurred();
        let b = blurred();
        let glow = [gfx::view(&a), gfx::view(&b)];
        let glow_input = [input(&a, &waves), input(&b, &waves)];
        Self {
            scene,
            z,
            combined,
            waves,
            submerged,
            refraction,
            grade,
            glow,
            glow_input,
        }
    }
}
fn buffer<T: bytemuck::Pod>(d: &wgpu::Device, a: &[T], usage: wgpu::BufferUsages) -> wgpu::Buffer {
    d.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: None,
        contents: bytemuck::cast_slice(a),
        usage,
    })
}
struct Draw {
    batches: Vec<sectors::Batch>,
    vb: wgpu::Buffer,
    ib: wgpu::Buffer,
    count: u32,
}
impl Draw {
    fn new<T: bytemuck::Pod>(d: &wgpu::Device, v: &[T], i: &[u32]) -> Self {
        Self {
            batches: Vec::new(),
            vb: buffer(d, v, wgpu::BufferUsages::VERTEX),
            ib: buffer(d, i, wgpu::BufferUsages::INDEX),
            count: i.len() as u32,
        }
    }
    fn set(&self, p: &mut wgpu::RenderPass<'_>) {
        p.set_vertex_buffer(0, self.vb.slice(..));
        p.set_index_buffer(self.ib.slice(..), wgpu::IndexFormat::Uint32);
        p.draw_indexed(0..self.count, 0, 0..1);
    }
    fn ocean(d: &wgpu::Device) -> Self {
        // Geometric progression keeps individual wave crests continuous at arm's length.
        let n = 248u32;
        let side = 2 * n + 1;
        let mut v = Vec::new();
        let mut i = Vec::new();
        let offset = |q: u32| {
            let a = q as f32 - n as f32;
            a.signum() * ((a.abs() * (0.0368 * 198. / n as f32)).exp() - 1.) * 0.98
        };
        for z in 0..side {
            for x in 0..side {
                v.push([offset(x), offset(z)]);
                if x * z != 0 {
                    let a = z * side + x;
                    i.extend([a - side - 1, a - side, a, a - side - 1, a, a - 1]);
                }
            }
        }
        Self::new(d, &v, &i)
    }
}
struct Waterline {
    lower: wgpu::Texture,
    upper: wgpu::Texture,
    images: wgpu::BindGroup,
}
impl Waterline {
    fn new(d: &wgpu::Device, w: u32, h: u32, format: F, layout: &wgpu::BindGroupLayout) -> Self {
        let lower = texture(d, w, h, format, BASE);
        let upper = texture(d, w, h, format, BASE);
        let glass = gfx::sampler(d, "Meniscus", false, 1);
        let images = bind(
            d,
            layout,
            &[
                R::TextureView(&gfx::view(&lower)),
                R::TextureView(&gfx::view(&upper)),
                R::Sampler(&glass),
            ],
        );
        Self {
            lower,
            upper,
            images,
        }
    }
}
pub(super) struct Render {
    line: Waterline,
    split: wgpu::RenderPipeline,
    layers: wgpu::BindGroupLayout,
    fx: fx::Post,
    pub gpu: Gpu,
    pub blocks: Vec<(Vec3, f32)>,
    objects: Vec<Draw>,
    pub(super) school: shoal::School,
    swimmers: Vec<shoal::Swimmer>,
    stream: Option<stream::Stream>,
    pub(super) waiting: bool,
    pub(super) previous: Camera,
    ocean: Draw,
    t: Targets,
    globe: wgpu::Buffer,
    global: wgpu::BindGroup,
    shadow: wgpu::TextureView,
    shadow_bind: wgpu::BindGroup,
    shadow_day: f32,
    shadow_light: [[f32; 4]; 4],
    shadow_anchor: Vec3,
    comp: wgpu::BindGroupLayout,
    sky: wgpu::RenderPipeline,
    land: wgpu::RenderPipeline,
    water: wgpu::RenderPipeline,
    cast: wgpu::RenderPipeline,
    post: wgpu::RenderPipeline,
    bloom: [wgpu::RenderPipeline; 3],
    pub ui: UiGpu,
    pub chart: wgpu::Texture,
    pub painter: Painter,
}
impl Render {
    pub fn new(gpu: Gpu, w: u32, h: u32, format: F, initial: Camera) -> Result<Self, String> {
        let d = &gpu.device;
        let build = Self::spawn_meshes();
        let animals = std::thread::spawn(shoal::School::bake);
        let horizon = stream::skyline();
        let layout = |entries: &[wgpu::BindGroupLayoutEntry]| {
            d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: None,
                entries,
            })
        };
        let frame = layout(&[gfx::bgl_uniform(0, S::VERTEX_FRAGMENT)]);
        let globe = buffer(
            d,
            &[Camera::new().uniform(w, h)],
            wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        );
        let global = bind(d, &frame, &[globe.as_entire_binding()]);
        let comp = layout(&[
            gfx::bgl_texture(0, S::FRAGMENT),
            gfx::bgl_depth(1, S::FRAGMENT, false),
            gfx::bgl_sampler(2, S::FRAGMENT, false),
        ]);
        let light = layout(&[
            gfx::bgl_depth(0, S::FRAGMENT, false),
            gfx::bgl_sampler(1, S::FRAGMENT, true),
        ]);
        let shadow = gfx::view(&texture(d, 4096, 4096, Z, BASE));
        let cmp = d.create_sampler(&wgpu::SamplerDescriptor {
            compare: Some(C::LessEqual),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let shadow_bind = bind(d, &light, &[R::TextureView(&shadow), R::Sampler(&cmp)]);
        let pipeline = |module: &wgpu::ShaderModule,
                        vs: &'static str,
                        fs: Option<&'static str>,
                        bind_group_layouts: &[&wgpu::BindGroupLayout],
                        buffers: &[wgpu::VertexBufferLayout],
                        depth: Option<wgpu::DepthStencilState>,
                        out: F| {
            let l = d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts,
                push_constant_ranges: &[],
            });
            let colors = [gfx::color_target(out, None)];
            gfx::pipeline(
                d,
                gfx::PipeDesc {
                    label: vs,
                    layout: &l,
                    module,
                    vs,
                    fs,
                    buffers,
                    targets: if fs.is_some() { &colors } else { &[] },
                    depth,
                    samples: 1,
                    alpha_to_coverage: false,
                },
            )
        };
        let attrs = wgpu::vertex_attr_array![0=>Float32x3,1=>Float32x3,2=>Float32x3,3=>Float32x2,4=>Float32x4];
        let model = [wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &attrs,
        }];
        let grid = [wgpu::VertexBufferLayout {
            array_stride: 8,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![0=>Float32x2],
        }];
        let sea = gfx::shader(d, "Island sea", &[HEADER, include_str!("sea.wgsl")]);
        let sky = pipeline(
            &sea,
            "vs_sky",
            Some("fs_sky"),
            &[&frame],
            &[],
            Some(gfx::depth_state(false, C::Always)),
            HDR,
        );
        let water = pipeline(
            &sea,
            "vs_water",
            Some("fs_water"),
            &[&frame, &comp],
            &grid,
            Some(gfx::depth_state(true, C::LessEqual)),
            HDR,
        );
        complete(Step::Water);
        let earth = gfx::shader(
            d,
            "Island shore",
            &[
                HEADER,
                include_str!("shore.wgsl"),
                include_str!("tidepool/tidepool.wgsl"),
                include_str!("coral.wgsl"),
                include_str!("strata.wgsl"),
                include_str!("crabs.wgsl"),
                include_str!("weathering.wgsl"),
                include_str!("vegetation.wgsl"),
            ],
        );
        let cast = pipeline(
            &earth,
            "vs_shadow",
            None,
            &[&frame],
            &model,
            Some(gfx::shadow_depth_state()),
            HDR,
        );
        let land = pipeline(
            &earth,
            "vs_land",
            Some("fs_land"),
            &[&frame, &light],
            &model,
            Some(gfx::depth_state(true, C::Less)),
            HDR,
        );
        complete(Step::Terrain);
        let grade = gfx::shader(d, "Island lens", &[HEADER, include_str!("lens.wgsl")]);
        let glsl = gfx::shader(d, "Polyp bloom", &[HEADER, include_str!("glow.wgsl")]);
        let bloom = ["extract", "blur_x", "blur_y"].map(|fs| {
            pipeline(
                &glsl,
                "vs_bloom",
                Some(fs),
                &[&frame, &comp],
                &[],
                None,
                HDR,
            )
        });
        let post = pipeline(
            &grade,
            "vs_post",
            Some("fs_post"),
            &[&frame, &comp, &light, &comp],
            &[],
            None,
            format,
        );
        complete(Step::Light);
        let layers = layout(&[
            gfx::bgl_texture(0, S::FRAGMENT),
            gfx::bgl_texture(1, S::FRAGMENT),
            gfx::bgl_sampler(2, S::FRAGMENT, false),
        ]);
        let line = Waterline::new(d, w, h, format, &layers);
        let meniscus = gfx::shader(d, "Waterline", &[HEADER, include_str!("waterline.wgsl")]);
        let split = pipeline(
            &meniscus,
            "vs_line",
            Some("fs_line"),
            &[&frame, &layers],
            &[],
            None,
            format,
        );
        let t = Targets::new(d, w, h, &comp);
        let ocean = Draw::ocean(d);
        let (objects, blocks, swimmers) =
            Self::upload(d, build.join().map_err(|_| "World generation stopped")??);
        let school = shoal::School::new(
            &gpu,
            &globe,
            &shadow,
            &cmp,
            animals.join().map_err(|_| "Fish generation stopped")?,
        );
        complete(Step::Fish);
        complete(Step::Upload);

        let img = texture(
            d,
            world::MAP_W,
            world::MAP_H,
            F::Rgba8UnormSrgb,
            BASE | U::COPY_DST,
        );
        let ui = UiGpu::new(&gpu, format, &gfx::view(&img));
        let painter = Painter::new();
        let mut r = Self {
            fx: fx::Post::new(&gpu, format, w, h),
            stream: None,
            waiting: false,
            previous: initial,
            line,
            split,
            layers,
            gpu,
            blocks,
            objects,
            school,
            swimmers,
            ocean,
            t,
            globe,
            global,
            shadow,
            shadow_bind,
            shadow_day: -1.,
            shadow_light: [[0.; 4]; 4],
            shadow_anchor: Vec3::ZERO,
            comp,
            sky,
            land,
            water,
            cast,
            post,
            bloom,
            ui,
            chart: img,
            painter,
        };
        r.start_stream(initial, horizon)?;
        complete(Step::Geometry);
        complete(Step::Life);
        r.check()?;
        Ok(r)
    }
    pub fn spawn_meshes() -> std::thread::JoinHandle<Result<[Mesh; 3], String>> {
        std::thread::spawn(|| {
            if std::env::var_os("MOONVEIL_SERIAL").is_some() {
                let mut land = Mesh::default();
                terrain::build(&mut land);
                botany::seabed_light(&mut land);
                super::coast::sand(&mut land);
                let mut plants = Mesh::default();
                botany::build(&mut plants);
                if world::active().generator >= 4 {
                    clearance::part_foliage(&mut plants);
                }
                let mut fish = Mesh::default();
                shoal::build(&mut fish, &plants);
                return Ok([land, plants, fish]);
            }
            let terrain = std::thread::spawn(|| {
                let mut m = Mesh::default();
                terrain::build(&mut m);
                botany::seabed_light(&mut m);
                super::coast::sand(&mut m);
                complete(Step::Sand);
                complete(Step::Routes);
                complete(Step::Giants);
                m
            });
            let flora = std::thread::spawn(|| {
                let mut m = Mesh::default();
                botany::build(&mut m);
                if world::active().generator >= 4 {
                    clearance::part_foliage(&mut m);
                }
                complete(Step::Reefs);
                m
            });
            let life = std::thread::spawn(move || {
                let plants = flora.join().expect("flora");
                let mut m = Mesh::default();
                shoal::build(&mut m, &plants);
                complete(Step::Shoals);
                complete(Step::Models);
                (plants, m)
            });
            let landforms = terrain
                .join()
                .map_err(|_| "Could not build island geometry")?;
            let (plants, fish) = life.join().map_err(|_| "Could not place the shoals")?;
            Ok([landforms, plants, fish])
        })
    }
    fn upload(
        d: &wgpu::Device,
        meshes: [Mesh; 3],
    ) -> (Vec<Draw>, Vec<(Vec3, f32)>, Vec<shoal::Swimmer>) {
        if world::active().generator >= 4 {
            clearance::resident(&meshes[1], &meshes[2]);
        }
        let mut objects = Vec::new();
        let mut blocks = Vec::new();
        let mut swimmers = Vec::new();
        for mut m in meshes {
            swimmers.extend(shoal::take(&mut m));
            eprintln!(
                "{} vertices, {} tris, {} colliders",
                m.vtx.len(),
                m.idx.len() / 3,
                m.blocks.len()
            );
            if !m.idx.is_empty() {
                objects.push(Draw::resident(d, &mut m));
            }
            blocks.append(&mut m.blocks);
        }
        atlas::install(&blocks);
        (objects, blocks, swimmers)
    }
    pub fn restart_stream(&mut self, cam: Camera) -> Result<(), String> {
        self.start_stream(cam, stream::skyline())
    }
    pub(super) fn species_view(&mut self, cam: Camera, kind: usize) -> Option<Camera> {
        self.school.settle(
            cam,
            kind,
            self.swimmers
                .iter()
                .chain(self.stream.iter().flat_map(|s| s.swimmers())),
        )
    }
    pub(super) fn refocus(&mut self, cam: Camera, giant: bool) -> Option<Camera> {
        self.school.refocus(
            cam,
            giant,
            self.swimmers
                .iter()
                .chain(self.stream.iter().flat_map(|s| s.swimmers())),
        )
    }
    pub(super) fn fish_portrait(&self, cam: Camera, index: usize) -> Option<Camera> {
        if index < 5 {
            shoal::portrait(cam, index, self.swimmers.iter())
        } else {
            shoal::portrait(cam, index, self.stream.as_ref()?.swimmers())
        }
    }
    pub fn replace_meshes(&mut self, meshes: [Mesh; 3], initial: Camera) -> Result<(), String> {
        let horizon = stream::skyline();
        let (objects, blocks, swimmers) = Self::upload(&self.gpu.device, meshes);
        self.swimmers = swimmers;
        self.objects = objects;
        self.blocks = blocks;
        self.history_reset();
        self.shadow_day = -1.;
        self.start_stream(initial, horizon)?;
        Ok(())
    }
    pub fn check(&self) -> Result<(), String> {
        use std::sync::atomic::Ordering::Relaxed;
        if self.gpu.errors.load(Relaxed) > 0 || self.gpu.lost.load(Relaxed) {
            Err("The island renderer could not finish a graphics operation.".into())
        } else {
            Ok(())
        }
    }
    pub fn resize(&mut self, w: u32, h: u32) {
        self.fx.drain();
        self.fx.size = (w, h);
        self.rebuild_targets(w, h);
    }
    fn rebuild_targets(&mut self, w: u32, h: u32) {
        self.t = Targets::new(&self.gpu.device, w, h, &self.comp);
        self.line = Waterline::new(
            &self.gpu.device,
            w,
            h,
            self.line.lower.format(),
            &self.layers,
        );
    }
    fn raster(&mut self, cam: Camera, out: &wgpu::TextureView, hud: bool) -> wgpu::CommandEncoder {
        let water = cam.sea();
        if (cam.eye.y - water).abs() >= 0.205 || cam.float {
            return self.single(cam, out, hud);
        }
        let below = gfx::view(&self.line.lower);
        let above = gfx::view(&self.line.upper);
        for (height, view) in [(-0.205, &below), (0.205, &above)] {
            let mut separate = cam;
            separate.eye.y = water + height;
            let mut enc = self.single(separate, view, false);
            if height < 0. && fx::flags() != 0 {
                // The air pass overwrites both shared depths. Retain the visible
                // bottom half of the lens for DXR and the upscaler.
                enc.copy_texture_to_texture(
                    self.t.waves.as_image_copy(),
                    self.t.submerged.as_image_copy(),
                    self.t.waves.size(),
                );
            }
            self.gpu.queue.submit(Some(enc.finish()));
        }
        let (w, h) = (self.t.scene.width(), self.t.scene.height());
        self.gpu
            .queue
            .write_buffer(&self.globe, 0, bytemuck::bytes_of(&cam.uniform(w, h)));
        if hud {
            self.ui.upload(&self.gpu, &mut self.painter, w, h);
        }
        let mut enc = self
            .gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        {
            let mut p = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: out,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: L::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            p.set_pipeline(&self.split);
            p.set_bind_group(0, &self.global, &[]);
            p.set_bind_group(1, &self.line.images, &[]);
            p.draw(0..3, 0..1);
            if hud {
                self.ui.draw(&mut p);
            }
        }
        enc
    }

    fn single(&mut self, cam: Camera, out: &wgpu::TextureView, hud: bool) -> wgpu::CommandEncoder {
        let d = &self.gpu.device;
        let t = &self.t;
        let size = t.scene.size();
        let mut state = cam.uniform(size.width, size.height);
        fx::apply_jitter(&mut state, self.fx.jitter, size.width, size.height);
        // Use the transform the cached depth was actually rendered with.
        let phase = if cam.sky.active() {
            2. + (cam.sky.hour * 120.).floor()
        } else {
            cam.day
        };
        let rebuild = self.shadow_day != phase || self.shadow_anchor != cam.shadow_center();
        if rebuild {
            self.shadow_light = state.light;
        } else {
            state.light = self.shadow_light;
        }
        let view = sectors::View::new(cam, size.width, size.height);
        self.school.prepare(
            &self.gpu,
            &state,
            cam,
            self.swimmers
                .iter()
                .chain(self.stream.iter().flat_map(|s| s.swimmers())),
            |lo, hi| view.sees(lo, hi),
        );
        tidepool::contacts(&mut state.neighbors, cam.eye, self.school.neighbors());
        shoal::memory::habits(&mut state.habits);
        state.visibility[1] = super::clearance::nearest_jets(cam.eye, &mut state.jets) as f32;
        state.visibility[2] = self.fx.jitter[0];
        state.visibility[3] = self.fx.jitter[1];
        self.gpu
            .queue
            .write_buffer(&self.globe, 0, bytemuck::bytes_of(&state));
        let mut enc = d.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        fn color(
            view: &wgpu::TextureView,
            load: wgpu::LoadOp<wgpu::Color>,
        ) -> Option<wgpu::RenderPassColorAttachment<'_>> {
            Some(wgpu::RenderPassColorAttachment {
                view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load,
                    store: wgpu::StoreOp::Store,
                },
            })
        }
        fn depth(
            view: &wgpu::TextureView,
            load: wgpu::LoadOp<f32>,
        ) -> Option<wgpu::RenderPassDepthStencilAttachment<'_>> {
            Some(wgpu::RenderPassDepthStencilAttachment {
                view,
                depth_ops: Some(wgpu::Operations {
                    load,
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            })
        }
        let black = L::Clear(wgpu::Color::BLACK);
        if rebuild {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                depth_stencil_attachment: depth(&self.shadow, L::Clear(1.)),
                ..Default::default()
            });
            pass.set_pipeline(&self.cast);
            pass.set_bind_group(0, &self.global, &[]);
            for group in self.objects.iter().take(2) {
                group.set(&mut pass);
            }
            if let Some(stream) = &self.stream {
                stream.shadow(&mut pass, cam);
            }
            self.shadow_anchor = cam.shadow_center();
            self.shadow_day = phase;
        }
        {
            let mut p = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[color(&gfx::view(&t.scene), black)],
                depth_stencil_attachment: depth(&gfx::view(&t.z), L::Clear(1.)),
                ..Default::default()
            });
            p.set_bind_group(0, &self.global, &[]);
            p.set_pipeline(&self.sky);
            p.draw(0..3, 0..1);
            p.set_pipeline(&self.land);
            p.set_bind_group(1, &self.shadow_bind, &[]);
            if world::active().generator >= 5 {
                // Render the offshore shelf behind the resident detail. Use the same
                // 32-bit projection on both sides of the cut for reflection tracing.
                if let Some(s) = &self.stream {
                    s.draw(&mut p, cam, &view, true);
                }
                drop(p);
                p = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("Near reef"),
                    color_attachments: &[color(&gfx::view(&t.scene), L::Load)],
                    depth_stencil_attachment: depth(&gfx::view(&t.z), L::Load),
                    ..Default::default()
                });
                p.set_bind_group(0, &self.global, &[]);
                p.set_pipeline(&self.land);
                p.set_bind_group(1, &self.shadow_bind, &[]);
            }
            for g in &self.objects {
                g.visible(&mut p, &view);
            }
            if let Some(s) = &self.stream {
                s.draw(&mut p, cam, &view, false);
            }
            self.school.draw(&mut p);
        }
        enc.copy_texture_to_texture(t.scene.as_image_copy(), t.combined.as_image_copy(), size);
        enc.copy_texture_to_texture(t.z.as_image_copy(), t.waves.as_image_copy(), size);
        {
            let mut p = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[color(&gfx::view(&t.combined), L::Load)],
                depth_stencil_attachment: depth(&gfx::view(&t.waves), L::Load),
                ..Default::default()
            });
            p.set_pipeline(&self.water);
            p.set_bind_group(0, &self.global, &[]);
            p.set_bind_group(1, &t.refraction, &[]);
            self.ocean.set(&mut p);
        }
        // At quarter resolution, the two separable taps spread light well
        // beyond a single tip without the thin geometry shimmering as it moves.
        for i in 0..3 {
            let mut p = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[color(&t.glow[i % 2], black)],
                ..Default::default()
            });
            p.set_pipeline(&self.bloom[i]);
            p.set_bind_group(0, &self.global, &[]);
            p.set_bind_group(
                1,
                if i == 0 {
                    &t.grade
                } else {
                    &t.glow_input[i - 1]
                },
                &[],
            );
            p.draw(0..3, 0..1);
        }
        if hud {
            self.ui
                .upload(&self.gpu, &mut self.painter, size.width, size.height);
        }
        {
            let mut p = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[color(out, black)],
                ..Default::default()
            });
            p.set_pipeline(&self.post);
            p.set_bind_group(0, &self.global, &[]);
            p.set_bind_group(1, &t.grade, &[]);
            p.set_bind_group(2, &self.shadow_bind, &[]);
            p.set_bind_group(3, &t.glow_input[0], &[]);
            p.draw(0..3, 0..1);
            if hud {
                self.ui.draw(&mut p);
            }
        }
        enc
    }
}
