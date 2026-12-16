//! World rendering effects use the real scene depth and a second depth layer
//! for the moving surface. The HUD is drawn at display resolution after both.
use super::*;
use crate::rtx::ocean::Effects;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
const RT: u32 = 1;
const SR: u32 = 2;
const FG: u32 = 4;
static ENABLED: AtomicU32 = AtomicU32::new(0);
static CAPABLE: AtomicU32 = AtomicU32::new(0);
pub fn flags() -> u32 {
    ENABLED.load(Relaxed) & available()
}
pub fn available() -> u32 {
    CAPABLE.load(Relaxed)
}
pub fn toggle(bit: u32) {
    if bit & available() == 0 {
        return;
    }
    ENABLED.fetch_xor(bit, Relaxed);
    if let Ok(folder) = library::directory() {
        let _ = std::fs::create_dir_all(&folder);
        if let Err(e) = std::fs::write(folder.join("tempest-render.txt"), flags().to_string()) {
            eprintln!("Could not retain graphics setting: {e}");
        }
    }
}
pub fn restore() {
    let testing = std::env::args().any(|x| {
        matches!(
            x.as_str(),
            "--island-review" | "--island-smoke" | "--island-film"
        )
    });
    let pref = if testing {
        0
    } else {
        library::directory()
            .ok()
            .and_then(|p| {
                let file = "tempest-render.txt";
                std::fs::read_to_string(p.join(file)).ok().or_else(|| {
                    if std::env::var_os("MOONVEIL_WORLD_DIR").is_some() {
                        return None;
                    }
                    std::fs::read_to_string(p.parent()?.join("Shoals 16").join(file))
                        .ok()
                        .or_else(|| {
                            std::fs::read_to_string(p.parent()?.join("Shoals 15").join(file)).ok()
                        })
                        .or_else(|| {
                            std::fs::read_to_string(p.parent()?.join("Shoals 14").join(file)).ok()
                        })
                        .or_else(|| {
                            std::fs::read_to_string(p.parent()?.join("Shoals 13").join(file)).ok()
                        })
                        .or_else(|| {
                            std::fs::read_to_string(p.parent()?.join("Shoals 12").join(file)).ok()
                        })
                        .or_else(|| {
                            std::fs::read_to_string(p.parent()?.join("Shoals 11").join(file)).ok()
                        })
                        .or_else(|| {
                            std::fs::read_to_string(p.parent()?.join("Shoals 10").join(file)).ok()
                        })
                        .or_else(|| {
                            std::fs::read_to_string(p.parent()?.join("Shoals 9").join(file)).ok()
                        })
                        .or_else(|| {
                            std::fs::read_to_string(p.parent()?.join("Shoals 8").join(file)).ok()
                        })
                        .or_else(|| {
                            std::fs::read_to_string(p.parent()?.join("Shoals 7").join(file)).ok()
                        })
                        .or_else(|| {
                            std::fs::read_to_string(p.parent()?.join("Shoals 6").join(file)).ok()
                        })
                        .or_else(|| {
                            std::fs::read_to_string(p.parent()?.join("Shoals 5").join(file)).ok()
                        })
                        .or_else(|| {
                            std::fs::read_to_string(p.parent()?.join("Shoals 4").join(file)).ok()
                        })
                })
            })
            .and_then(|s| s.trim().parse::<u32>().ok())
            .unwrap_or(RT)
    };
    ENABLED.store(pref & 7, Relaxed);
}
pub(in crate::island) fn review_set(bits: u32) {
    ENABLED.store(bits, Relaxed)
}
fn halton(mut n: u32, base: u32) -> f32 {
    let mut v = 0.;
    let mut k = 1.;
    while n != 0 {
        k /= base as f32;
        v += k * (n % base) as f32;
        n /= base;
    }
    v - 0.5
}
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Zeroable, bytemuck::Pod)]
struct Flow {
    inv: [[f32; 4]; 4],
    old: [[f32; 4]; 4],
    offset: [f32; 4],
    tide: [f32; 4],
}
fn pipe(
    d: &wgpu::Device,
    label: &str,
    code: &[&str],
    bgl: &wgpu::BindGroupLayout,
    targets: &[F],
) -> wgpu::RenderPipeline {
    let colors = targets
        .iter()
        .map(|&f| gfx::color_target(f, None))
        .collect::<Vec<_>>();
    let module = gfx::shader(d, label, code);
    let l = d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some(label),
        bind_group_layouts: &[bgl],
        push_constant_ranges: &[],
    });
    gfx::pipeline(
        d,
        gfx::PipeDesc {
            label,
            layout: &l,
            module: &module,
            vs: "vs",
            fs: Some("fs"),
            buffers: &[],
            targets: &colors,
            depth: None,
            samples: 1,
            alpha_to_coverage: false,
        },
    )
}
struct Buffers {
    graded: wgpu::Texture,
    color: wgpu::Texture,
    z: wgpu::Texture,
    motion: wgpu::Texture,
    lit: wgpu::Texture,
    scaled: wgpu::Texture,
    info: wgpu::Texture,
    info_last: wgpu::Texture,
    history: wgpu::Texture,
    data: wgpu::Buffer,
    jitter: wgpu::Buffer,
    flow: wgpu::BindGroup,
}
fn attach(v: &wgpu::TextureView) -> Option<wgpu::RenderPassColorAttachment<'_>> {
    Some(wgpu::RenderPassColorAttachment {
        view: v,
        resolve_target: None,
        ops: wgpu::Operations {
            load: L::Clear(wgpu::Color::BLACK),
            store: wgpu::StoreOp::Store,
        },
    })
}
pub(super) struct Post {
    engine: Option<Effects>,
    flow: wgpu::RenderPipeline,
    blend: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    final_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    frames: Option<Buffers>,
    active: u32,
    last: Option<(Camera, Mat4, [f32; 2], world::Spec)>,
    terrain: Option<(i32, i32, world::Spec)>,
    output: Option<wgpu::BindGroup>,
    pending: bool,
    n: u32,
    pub counts: [u32; 4],
    pub size: (u32, u32),
    pub jitter: [f32; 2],
}
impl Post {
    pub fn new(gpu: &Gpu, fmt: F, w: u32, h: u32) -> Self {
        let d = &gpu.device;
        // Native offline movies stream unframed RGBA to stdout. Initializing
        // Streamline emits DLL signature messages there when the process exits.
        let raw = std::env::args().any(|arg| {
            matches!(
                arg.as_str(),
                "--island-film" | "--tempest-film" | "--swim-movie" | "--tide-film"
            )
        });
        let measure = std::env::args().any(|a| {
            a.strip_prefix("--film-fx=")
                .and_then(|n| n.parse::<u32>().ok())
                .is_some_and(|bits| bits > 0)
        });
        let engine = if raw && !measure {
            None
        } else {
            Effects::new(gpu)
        };
        CAPABLE.store(FG | engine.as_ref().map_or(0, |e| e.support), Relaxed);
        let vis = S::FRAGMENT;
        let layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Displacement"),
            entries: &[
                gfx::bgl_uniform(0, vis),
                gfx::bgl_uniform(1, vis),
                gfx::bgl_texture(2, vis),
                gfx::bgl_depth(3, vis, false),
                gfx::bgl_depth(4, vis, false),
                gfx::bgl_texture(5, vis),
                gfx::bgl_depth(6, vis, false),
            ],
        });
        let final_layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Resolve"),
            entries: &[
                gfx::bgl_texture(0, vis),
                gfx::bgl_texture(1, vis),
                gfx::bgl_texture(2, vis),
                gfx::bgl_texture(3, vis),
                gfx::bgl_texture(4, vis),
                gfx::bgl_sampler(5, vis, false),
                gfx::bgl_uniform(6, vis),
            ],
        });
        let flow = pipe(
            d,
            "Water motion",
            &[HEADER, include_str!("flow.wgsl")],
            &layout,
            &[F::Rgba8Unorm, F::R32Float, F::Rg16Float, HDR],
        );
        let blend = pipe(
            d,
            "Tide resolve",
            &[include_str!("blend.wgsl")],
            &final_layout,
            &[fmt],
        );
        Self {
            engine,
            flow,
            blend,
            layout,
            final_layout,
            sampler: gfx::sampler(d, "History", false, 1),
            frames: None,
            active: 0,
            last: None,
            terrain: None,
            output: None,
            pending: false,
            n: 0,
            counts: [0; 4],
            size: (w, h),
            jitter: [0.; 2],
        }
    }
    pub(super) fn drain(&mut self) {
        if let Some(e) = self.engine.as_mut() {
            e.drain()
        }
        self.output = None;
        self.last = None;
        self.pending = false;
        self.frames = None;
        self.active = 0;
    }
    fn alloc(&mut self, gpu: &Gpu, globe: &wgpu::Buffer, t: &Targets, fmt: F) {
        let d = &gpu.device;
        let (w, h) = (t.z.width(), t.z.height());
        let (ow, oh) = self.size;
        let graded = texture(d, w, h, fmt, BASE);
        let color = texture(d, w, h, F::Rgba8Unorm, BASE | U::COPY_SRC);
        let z = texture(d, w, h, F::R32Float, BASE);
        let motion = texture(d, w, h, F::Rg16Float, BASE | U::COPY_SRC);
        let lit = texture(
            d,
            w,
            h,
            F::Rgba8Unorm,
            BASE | U::STORAGE_BINDING | U::COPY_SRC,
        );
        let scaled = texture(
            d,
            ow,
            oh,
            F::Rgba8Unorm,
            BASE | U::STORAGE_BINDING | U::COPY_SRC,
        );
        let history = texture(d, ow, oh, F::Rgba8Unorm, U::COPY_DST | U::TEXTURE_BINDING);
        let info = texture(d, w, h, HDR, BASE | U::COPY_SRC);
        let info_last = texture(d, w, h, HDR, U::TEXTURE_BINDING | U::COPY_DST);
        let buf = |size| {
            d.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let data = buf(std::mem::size_of::<Flow>() as u64);
        let jitter = buf(16);
        let flow = bind(
            d,
            &self.layout,
            &[
                globe.as_entire_binding(),
                data.as_entire_binding(),
                R::TextureView(&gfx::view(&graded)),
                R::TextureView(&gfx::view(&t.waves)),
                R::TextureView(&gfx::view(&t.z)),
                R::TextureView(&gfx::view(&info_last)),
                R::TextureView(&gfx::view(&t.submerged)),
            ],
        );
        self.frames = Some(Buffers {
            graded,
            color,
            z,
            motion,
            lit,
            scaled,
            info,
            info_last,
            history,
            data,
            jitter,
            flow,
        });
    }
}
fn island_mesh(i: i32, j: i32) -> (Vec<[f32; 3]>, Vec<u32>) {
    let mut points = Vec::new();
    let mut indices = Vec::new();
    for x in i - 1..=i + 1 {
        for z in j - 1..=j + 1 {
            let mut remains = Mesh::default();
            past::populate(&mut remains, x, z);
            discoveries::deep_mesh(&mut remains, x, z);
            let first = points.len() as u32;
            points.extend(remains.vtx.iter().map(|v| v.p));
            indices.extend(remains.idx.iter().map(|k| first + k));
            terrain::visit_faces(x, z, |tri, _| {
                let first = points.len() as u32;
                points.extend(tri.map(|p| p.to_array()));
                indices.extend([first, first + 1, first + 2]);
            });
        }
    }
    for s in discoveries::all().iter() {
        if ((s.p.x / 64.).floor() as i32 - i).abs() > 1
            || ((s.p.z / 64.).floor() as i32 - j).abs() > 1
        {
            continue;
        }
        let mut asset = Mesh::default();
        relics::place(&mut asset, s.key % 7, s.key >= 7, s.p, s.yaw, s.scale);
        let first = points.len() as u32;
        points.extend(asset.vtx.iter().map(|v| v.p));
        indices.extend(
            asset
                .idx
                .chunks_exact(3)
                .filter(|t| asset.vtx[t[0] as usize].mat != 4.375)
                .flatten()
                .map(|k| first + k),
        );
    }
    (points, indices)
}
impl Render {
    pub fn history_reset(&mut self) {
        self.fx.last = None;
        self.fx.pending = false;
        self.fx.output = None;
    }
    pub fn has_pending(&self) -> bool {
        self.fx.pending && flags() == self.fx.active
    }
    pub fn present_pending(&mut self, view: &wgpu::TextureView, hud: bool) -> wgpu::CommandEncoder {
        self.fx.pending = false;
        self.finish_effects(view, hud, false)
    }
    pub(in crate::island) fn review_velocity(&self) -> &wgpu::Texture {
        &self
            .fx
            .frames
            .as_ref()
            .expect("motion test requires graphics enabled")
            .motion
    }
    pub(in crate::island) fn counters(&self) -> [u32; 4] {
        self.fx.counts
    }
    fn finish_effects(
        &mut self,
        out: &wgpu::TextureView,
        hud: bool,
        mid: bool,
    ) -> wgpu::CommandEncoder {
        let d = &self.gpu.device;
        let mut enc = d.create_command_encoder(&Default::default());
        let pipe = &self.fx;
        let b = pipe.frames.as_ref().unwrap();
        {
            let mut p = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Display native HUD"),
                color_attachments: &[attach(out)],
                ..Default::default()
            });
            p.set_pipeline(&pipe.blend);
            p.set_bind_group(0, pipe.output.as_ref().unwrap(), &[]);
            p.draw(0..3, mid as u32..mid as u32 + 1);
            if hud {
                self.ui.draw(&mut p);
            }
        }
        if !mid && pipe.active & FG != 0 {
            let new = if pipe.active & SR != 0 {
                &b.scaled
            } else if pipe.active & RT != 0 {
                &b.lit
            } else {
                &b.color
            };
            enc.copy_texture_to_texture(new.as_image_copy(), b.history.as_image_copy(), new.size());
            enc.copy_texture_to_texture(
                b.info.as_image_copy(),
                b.info_last.as_image_copy(),
                b.info.size(),
            );
        }
        enc
    }
    pub fn draw(
        &mut self,
        cam: Camera,
        out: &wgpu::TextureView,
        hud: bool,
    ) -> wgpu::CommandEncoder {
        let bits = flags();
        let (ow, oh) = self.fx.size;
        let (w, h) = if bits & SR != 0 {
            ((ow * 2 / 3).max(1), (oh * 2 / 3).max(1))
        } else {
            (ow, oh)
        };
        if self.fx.active != bits || self.t.scene.width() != w || self.t.scene.height() != h {
            self.fx.drain();
            if (self.t.scene.width(), self.t.scene.height()) != (w, h) {
                self.rebuild_targets(w, h);
            }
            self.fx.active = bits;
            eprintln!("Render flags {bits}, {w}x{h} to {ow}x{oh}");
        }
        self.fx.jitter = [0.; 2];
        if bits == 0 {
            return self.raster(cam, out, hud);
        }
        if self.fx.frames.is_none() {
            self.fx
                .alloc(&self.gpu, &self.globe, &self.t, self.line.lower.format());
        }
        let spec = world::active();
        let line = cam.eye.y - cam.sea();
        let prior = self.fx.last.filter(|(c, _, _, s)| {
            let then = c.eye.y - c.sea();
            *s == spec
                && (0.00001..0.118).contains(&(cam.t - c.t))
                && cam.eye.distance(c.eye) < 1.55
                && cam.dir().dot(c.dir()) > 0.973
                && (cam.fov - c.fov).abs() < 1.5
                && line.abs() > 0.242
                && then.abs() > 0.242
                && line.signum() == then.signum()
                && (c.day - cam.day).abs() < 0.13
                && (cam.sky.flash - c.sky.flash).abs() < 0.04
        });
        let reset = prior.is_none() || self.fx.pending;
        self.fx.pending = false;
        let phase = (self.fx.n % 16) + 1;
        self.fx.n = self.fx.n.wrapping_add(1);
        // Projection jitter must stop when the eye settles. History can
        // reset during a hitch, after a cut or on a menu pause, and there
        // is then no previous sample to compensate a shifted projection.
        let gain = sample_motion(prior.map(|p| p.0), cam, reset);
        let jitter = if bits & SR != 0 && gain > 0. && line.abs() > 0.242 {
            [halton(phase, 2) * gain, halton(phase, 3) * gain]
        } else {
            [0., 0.]
        };
        self.fx.jitter = jitter;
        let fv = cam.uniform(w, h);
        let vp = Mat4::from_cols_array_2d(&fv.vp);
        let (old, prev, last, _) = prior.unwrap_or((cam, vp, jitter, spec));
        let mut frame = fv;
        apply_jitter(&mut frame, jitter, w, h);
        let ray = if bits & RT != 0 {
            let tile = (
                (cam.eye.x / 64.).floor() as i32,
                (cam.eye.z / 64.).floor() as i32,
                spec,
            );
            // The overlapping 3×3 patch has enough margin to keep the same
            // acceleration structure for a swimmer turning on a tile border.
            let covered = self.fx.terrain.is_some_and(|(x, z, s)| {
                s == spec
                    && (cam.eye.x - 64. * x as f32 - 32.).abs() < 40.
                    && (cam.eye.z - 64. * z as f32 - 32.).abs() < 40.
            });
            if !covered {
                let (v, i) = island_mesh(tile.0, tile.1);
                if self.fx.engine.as_mut().unwrap().rebuild(v, i) {
                    self.fx.terrain = Some(tile);
                } else {
                    Self::failed(RT);
                    return self.draw(cam, out, hud);
                }
            }
            true
        } else {
            false
        };
        let view = gfx::view(&self.fx.frames.as_ref().unwrap().graded);
        // The generic reprojection sees rock and water motion. Each near
        // fish can also replay its own bones at the previous sample time.
        // The same reset test excludes jumps, seed changes and split views.
        let swim_motion = !reset && bits & (SR | FG) != 0 && line.abs() > 0.242;
        self.school.prior = swim_motion.then_some((old.t, prev.to_cols_array_2d(), jitter));
        let mut enc = self.raster(cam, &view, false);
        let b = self.fx.frames.as_ref().unwrap();
        let dx = [jitter[0], jitter[1], last[0], last[1]];
        // Reconstruct relative to this eye. At distant spawns, translating into
        // world space and back lost several tenths of a pixel on still stone.
        let mut rel = Mat4::from_cols_array_2d(&frame.vp);
        rel.w_axis = glam::Vec4::new(0., 0., -0.043 * 1100. / (1100. - 0.043), 0.);
        let relative_vp = |c: Camera| {
            Mat4::perspective_rh(c.fov.to_radians(), w as f32 / h as f32, 0.043, 1100.)
                * Mat4::look_to_rh(c.eye - cam.eye, c.dir(), glam::Vec3::Y)
        };
        let old_relative = relative_vp(old);
        let to_prior = if cam.eye == old.eye && cam.dir() == old.dir() && cam.fov == old.fov {
            Mat4::IDENTITY
        } else {
            old_relative * relative_vp(cam).inverse()
        };
        let flow = Flow {
            inv: rel.inverse().to_cols_array_2d(),
            old: old_relative.to_cols_array_2d(),
            offset: dx,
            tide: [
                old.t,
                old.rain,
                reset as u8 as f32,
                (!cam.float && line.abs() < 0.205) as u8 as f32,
            ],
        };
        self.gpu
            .queue
            .write_buffer(&b.data, 0, bytemuck::bytes_of(&flow));
        self.gpu
            .queue
            .write_buffer(&b.jitter, 0, bytemuck::bytes_of(&dx));
        {
            let mut p = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Visible and moving depths"),
                color_attachments: &[
                    attach(&gfx::view(&b.color)),
                    attach(&gfx::view(&b.z)),
                    attach(&gfx::view(&b.motion)),
                    attach(&gfx::view(&b.info)),
                ],
                ..Default::default()
            });
            p.set_pipeline(&self.fx.flow);
            p.set_bind_group(0, &b.flow, &[]);
            p.draw(0..3, 0..1);
        }
        if swim_motion {
            self.school.motion(&mut enc, &b.motion, &self.t.waves);
        }
        // Make both native UAVs resident as render targets. The external
        // encoder transitions them from and back to this exact state.
        if ray {
            let _p = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[attach(&gfx::view(&b.lit))],
                ..Default::default()
            });
        }
        if bits & SR != 0 {
            let _p = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[attach(&gfx::view(&b.scaled))],
                ..Default::default()
            });
        }
        self.gpu.queue.submit(Some(enc.finish()));
        let mut result = &b.color;
        if ray {
            let mut params = [[0.; 4]; 13];
            // Unproject in eye space before taking adjacent depth differences.
            // World translations hundreds of metres away otherwise quantize
            // the derivative to a checker pattern on nearby rock.
            let mut local = Mat4::from_cols_array_2d(&frame.vp);
            local.w_axis = glam::Vec4::new(0., 0., -0.043 * 1100. / (1100. - 0.043), 0.);
            params[..4].copy_from_slice(&local.inverse().to_cols_array_2d());
            params[4..8].copy_from_slice(&frame.vp);
            params[8] = frame.eye;
            params[9] = (-cam.sun()).extend(1.).into();
            params[10] = [1., 1., 1., cam.rain];
            params[11] = [0.34 * cam.day, 0.38, 0.26, 1.];
            params[12] = [cam.sea(), -0.078, 0.089, 2.2];
            if !self
                .fx
                .engine
                .as_mut()
                .unwrap()
                .trace(result, &b.z, &b.lit, params)
            {
                Self::failed(RT);
                return self.draw(cam, out, hud);
            }
            self.fx.counts[0] += 1;
            result = &b.lit;
        }
        if bits & SR != 0 {
            let proj =
                Mat4::perspective_rh(cam.fov.to_radians(), w as f32 / h as f32, 0.043, 1100.);
            if !self.fx.engine.as_mut().unwrap().upscale(
                result,
                &b.z,
                &b.motion,
                &b.scaled,
                cam.eye,
                cam.dir(),
                proj,
                to_prior,
                jitter,
                reset,
            ) {
                Self::failed(SR);
                return self.draw(cam, out, hud);
            }
            self.fx.counts[1] += 1;
            result = &b.scaled;
        }
        if reset {
            self.fx.counts[3] += 1
        }
        self.fx.last = Some((cam, vp, jitter, spec));
        self.fx.output = Some(bind(
            &self.gpu.device,
            &self.fx.final_layout,
            &[
                R::TextureView(&gfx::view(&b.history)),
                R::TextureView(&gfx::view(result)),
                R::TextureView(&gfx::view(&b.motion)),
                R::TextureView(&gfx::view(&b.info_last)),
                R::TextureView(&gfx::view(&b.info)),
                R::Sampler(&self.fx.sampler),
                b.jitter.as_entire_binding(),
            ],
        ));
        if hud {
            self.ui.upload(&self.gpu, &mut self.painter, ow, oh);
        }
        self.fx.pending = bits & FG != 0 && !reset;
        if self.fx.pending {
            self.fx.counts[2] += 1;
        }
        self.finish_effects(out, hud, self.fx.pending)
    }
    fn failed(bit: u32) {
        CAPABLE.fetch_and(!bit, Relaxed);
        eprintln!("Disabled failed graphics feature {bit}");
    }
}
fn sample_motion(old: Option<Camera>, cam: Camera, reset: bool) -> f32 {
    let Some(old) = old.filter(|_| !reset) else {
        return 0.;
    };
    let dt = (cam.t - old.t).max(0.004);
    let change = old.eye.distance(cam.eye)
        + 2.4 * old.dir().distance(cam.dir())
        + 0.035 * (cam.fov - old.fov).abs();
    let u = ((change / dt - 0.08) / 1.45).clamp(0., 1.);
    u * u * (3. - 2. * u)
}
#[cfg(test)]
#[test]
fn still_projection_survives_a_cut_or_a_slow_frame() {
    let mut a = Camera::new();
    a.eye = glam::vec3(-407.76, -21.62, -942.05);
    for dt in [0., 0.001, 0.016, 0.075, 0.44] {
        let mut b = a;
        b.t += dt;
        assert_eq!(sample_motion(Some(a), b, false), 0.);
        assert_eq!(sample_motion(None, b, false), 0.);
        b.eye.x += 0.6;
        assert_eq!(sample_motion(Some(a), b, true), 0.);
        assert!(sample_motion(Some(a), b, false) > 0.);
    }
}

pub(super) fn apply_jitter(f: &mut Frame, jitter: [f32; 2], w: u32, h: u32) {
    if jitter == [0., 0.] {
        return;
    }
    let mat = Mat4::from_translation(vec3(
        2. * jitter[0] / w as f32,
        -2. * jitter[1] / h as f32,
        0.,
    )) * Mat4::from_cols_array_2d(&f.vp);
    f.vp = mat.to_cols_array_2d();
    f.inv = mat.inverse().to_cols_array_2d();
}
