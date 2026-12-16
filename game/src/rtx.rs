//! Windows-only Streamline presentation path. One native direct queue shared with wgpu.
//! Each external use restores the state left by wgpu before returning control.
pub mod dxr;
pub(crate) mod ocean;
mod interpolate;
use crate::{
    app::Core,
    gfx::{self, renderer::Frame, Gpu},
    streamline as sl,
    tune::*,
};
use glam::Mat4;
use interpolate::{Interpolator, Output};
use std::{mem::ManuallyDrop as MD, sync::OnceLock};
use wgpu::{Texture, TextureFormat as F, TextureUsages as U};
use windows::{
    core::{Interface, Result},
    Win32::{
        Foundation::HWND,
        Graphics::{
            Direct3D12::*,
            Dxgi::{Common::*, *},
        },
    },
};
static START: OnceLock<[u32; 7]> = OnceLock::new();

// Only native DLSS-G requires the provider's VSync capability. Cove's own
// wallpaper interpolation submits every frame directly to the swap chain.
fn sync_interval(t: Tune, provider_fg: bool, provider_vsync: Option<bool>) -> u32 {
    u32::from(t.vsync() && (!provider_fg || provider_vsync == Some(true)))
}

#[test]
fn vsync_follows_the_active_presenter() {
    let mut t = Tune::default();
    for support in [None, Some(false), Some(true)] {
        t.0[VSYNC] = 1;
        assert_eq!(sync_interval(t, false, support), 1);
        assert_eq!(sync_interval(t, true, support), u32::from(support == Some(true)));
        t.0[VSYNC] = 0;
        assert_eq!(sync_interval(t, true, support), 0);
        assert_eq!(sync_interval(t, false, support), 0);
    }
}

pub fn prepare(t: Tune, wallpaper: bool) {
    let Ok(exe) = std::env::current_exe() else { return };
    let Some(dir) = exe.parent() else { return };
    if std::env::args().any(|s| s.eq_ignore_ascii_case("--native")) { return; }
    if !std::env::args().any(|s| s.eq_ignore_ascii_case("--dx12"))
        && dir.join("mfg/MFGUnlocker.dll").is_file()
        && dir.join("streamline/sl.interposer.dll").is_file()
        && configure(t,wallpaper).is_ok() {
        std::env::set_var("RTXMFG_DIAGNOSTIC_STATUS_HEARTBEAT", "1");
        sl::load_mfg_unlocker();
    }
    // DXR and motion interpolation also work without an optional SR runtime.
    std::env::set_var("PC_AQUARIUM_BACKEND", "dx12");
    let _ = START.set(t.neural());
}
fn configure(t: Tune, wallpaper: bool) -> std::io::Result<()> {
    // Never stack two generation paths. In wallpaper mode the app paces its own
    // interpolation, while Streamline still handles SR and the neural renderer.
    let dynamic = t.0[DYNAMIC] != 0 && !wallpaper;
    let path = std::env::current_exe()?.with_file_name("RTXMFG-Universal.json");
    let mut cfg: serde_json::Value = serde_json::json!({
       "version":13,"followGame":!dynamic,"mode":if dynamic {"dynamic"} else {"follow"},"dynamicTargetFrameRate":if dynamic {60}else{0},"multiplier":2,
       "dlss5":t.0[ENABLE]!=0,"dlss5HookStage":t.0[STAGE],"dlss5DefaultsVersion":3,
       "dlss5ResolutionScale":100,"dlss5ResolutionScaleAuto":false,
       "dlss5OverallIntensity":t.factor(NR),"dlss5StructureIntensity":t.factor(STRUCTURE),"dlss5ToneIntensity":t.factor(TONE),
       "dlss5UseDlssResources":1,"dlss5PassCount":t.0[PASSES],"dlss5CharacterIntensity":-1,
       "dlss5BlockHudless":t.0[STAGE]==1,"dlss5Model":0,"dlss5Boost":false,"intervalLogging":false
    });
    if let Ok(prev) = std::fs::read(&path) {
        if let Ok(serde_json::Value::Object(old)) = serde_json::from_slice(&prev) {
            for (k, v) in old {
                if cfg.get(&k).is_none() {
                    cfg[k] = v
                }
            }
        }
    }
    let temp = path.with_extension(format!("{}.tmp", std::process::id()));
    std::fs::write(&temp, serde_json::to_vec_pretty(&cfg).unwrap())?;
    std::fs::rename(temp, path)
}
pub fn ready() -> bool {
    START.get().is_some()
}
fn status() -> Option<serde_json::Value> {
    let path = std::env::current_exe().ok()?.with_file_name("RTXMFG-Universal.status.json");
    let data: serde_json::Value = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
    (data["pid"].as_u64() == Some(std::process::id() as u64)).then_some(data)
}
pub struct Images {
    sr_bg: wgpu::BindGroup,
    fallback_bg: wgpu::BindGroup,
    pub color: Texture,
    pub lit: Texture,
    pub trace_enabled: bool,
    lit_bg: wgpu::BindGroup,
    pub depth: Texture,
    pub motion: Texture,
    pub motion_ms: Texture,
    pub output: Texture,
    pub screen: Texture,
    pub clean: Texture,
}
impl Images {
    fn new(gpu: &Gpu, renderer: &gfx::renderer::Renderer, (w, h): (u32, u32), (ow, oh): (u32, u32), (tw, th): (u32, u32)) -> Self {
        let make =
            |name, w, h, fmt, samples, extra| gfx::target_texture(&gpu.device, name, w, h, fmt, samples, U::RENDER_ATTACHMENT | extra);
        let color = make("Input", w, h, F::Rgba8Unorm, 1, U::TEXTURE_BINDING);
        let lit = make("DXR lighting", w, h, F::Rgba8Unorm, 1, U::TEXTURE_BINDING | U::STORAGE_BINDING);
        let output = make("SR", tw, th, F::Rgba8Unorm, 1, U::TEXTURE_BINDING | U::STORAGE_BINDING);
        Self {
            lit_bg: renderer.composite_input(gpu, &lit),
            lit,
            trace_enabled: false,
            sr_bg: renderer.composite_input(gpu, &output),
            fallback_bg: renderer.composite_input(gpu, &color),
            color,
            depth: make("Depth", w, h, F::R32Float, 1, U::TEXTURE_BINDING | U::COPY_SRC),
            motion: make("Motion", w, h, F::Rg16Float, 1, U::TEXTURE_BINDING | U::COPY_SRC),
            motion_ms: make("Velocity MS", w, h, F::Rg16Float, gfx::SAMPLES, U::empty()),
            output,
            clean: make(
                "Before UI",
                ow,
                oh,
                F::Bgra8UnormSrgb,
                1,
                U::COPY_DST | U::TEXTURE_BINDING | U::COPY_SRC,
            ),
            screen: make("Present", ow, oh, F::Bgra8UnormSrgb, 1, U::COPY_SRC),
        }
    }
}
fn resource(t: &Texture) -> ID3D12Resource {
    // SAFETY: only created by a DX12 device. Keep a COM reference through submission.
    unsafe { t.as_hal::<wgpu::hal::api::Dx12, _, _>(|t| t.unwrap().raw_resource().clone()) }
}
const RT: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_RENDER_TARGET;
const READ: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE;
const WRITE: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_UNORDERED_ACCESS;
unsafe fn barrier(cmd: &ID3D12GraphicsCommandList, r: &ID3D12Resource, a: D3D12_RESOURCE_STATES, b: D3D12_RESOURCE_STATES) {
    let mut x = D3D12_RESOURCE_BARRIER {
        Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
        Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
        Anonymous: D3D12_RESOURCE_BARRIER_0 {
            Transition: MD::new(D3D12_RESOURCE_TRANSITION_BARRIER {
                pResource: MD::new(Some(r.clone())),
                Subresource: D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
                StateBefore: a,
                StateAfter: b,
            }),
        },
    };
    cmd.ResourceBarrier(std::slice::from_ref(&x));
    MD::drop(&mut (*x.Anonymous.Transition).pResource);
}
struct Slot {
    alloc: ID3D12CommandAllocator,
    cmd: ID3D12GraphicsCommandList,
    serial: u64,
}
struct Commands {
    queue: ID3D12CommandQueue,
    fence: ID3D12Fence,
    slots: Vec<Slot>,
    next: u64,
}
impl Commands {
    unsafe fn new(device: &ID3D12Device, queue: ID3D12CommandQueue) -> Result<Self> {
        let fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE)?;
        let mut slots = vec![];
        // One sampled base consumes four lists (timestamps, DXR, upscale)
        // and one queue signal. Up to three copies follow. Allocators and
        // ray-tracing uploads are fence-owned. Reserve a whole cycle for
        // each swap buffer so measuring a frame cannot force early reuse.
        const LISTS_PER_INTERVAL:usize=4+1+3;
        for _ in 0..3*LISTS_PER_INTERVAL {
            let alloc: ID3D12CommandAllocator = device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT)?;
            let cmd: ID3D12GraphicsCommandList = device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &alloc, None)?;
            cmd.Close()?;
            slots.push(Slot { alloc, cmd, serial: 0 });
        }
        Ok(Self {
            queue,
            fence,
            slots,
            next: 0,
        })
    }
    unsafe fn wait(&self, serial: u64) -> Result<()> {
        if self.fence.GetCompletedValue() < serial {
            self.fence
                .SetEventOnCompletion(serial, windows::Win32::Foundation::HANDLE::default())?
        }
        Ok(())
    }
    unsafe fn flush(&mut self) -> Result<()> {
        self.next += 1;
        self.queue.Signal(&self.fence, self.next)?;
        self.wait(self.next)
    }
    unsafe fn record<T>(&mut self, f: impl FnOnce(&ID3D12GraphicsCommandList) -> T) -> Result<T> {
        let index = self.next as usize % self.slots.len();
        self.wait(self.slots[index].serial)?;
        let slot = &mut self.slots[index];
        slot.alloc.Reset()?;
        slot.cmd.Reset(&slot.alloc, None)?;
        let v = f(&slot.cmd);
        slot.cmd.Close()?;
        self.queue.ExecuteCommandLists(&[Some(slot.cmd.cast()?)]);
        self.next += 1;
        self.queue.Signal(&self.fence, self.next)?;
        slot.serial = self.next;
        Ok(v)
    }
}
// The render thread never waits on status-file I/O. Only poll after rendered frames,
// so the reader blocks indefinitely while covered and cannot build a backlog.
struct Telemetry {
    poll: std::sync::mpsc::SyncSender<()>,
    latest: std::sync::mpsc::Receiver<serde_json::Value>,
}
impl Telemetry {
    fn new() -> Self {
        let (poll, rx) = std::sync::mpsc::sync_channel(1);
        let (tx, latest) = std::sync::mpsc::sync_channel(1);
        std::thread::spawn(move || {
            while rx.recv().is_ok() {
                if let Some(s) = status() {
                    let _ = tx.try_send(s);
                }
            }
        });
        Self { poll, latest }
    }
}
pub struct Present {
    device: ID3D12Device,
    span:Option<dxr::Timer>,
    sample_fence:u64,
    dxr: Option<dxr::Trace>,
    dxr_failed: bool,
    sr_failed: bool,
    telemetry: Telemetry,
    swap: IDXGISwapChain3,
    spare: Option<IDXGISwapChain3>,
    factory: IDXGIFactory2,
    commands: Commands,
    images: Option<Images>,
    blend: Option<Interpolator>,
    pub output: Output,
    last: Option<Mat4>,
    last_time: f32,
    frame: u64,
    fg: u32,
    attempts: u32,
    requested: [u32; 7],
    heartbeat: u64,
    stalled: u32,
    tries: u32,
    focused: bool,
    retry: bool,
}
impl Drop for Present {
    fn drop(&mut self) {
        unsafe {
            let _ = self.commands.flush();
            sl::resizing();
            let _ = self.commands.flush();
        }
    }
}
fn halton(mut i: u32, base: u32) -> f32 {
    let mut a = 0.;
    let mut b = 1.;
    while i != 0 {
        b /= base as f32;
        a += b * (i % base) as f32;
        i /= base
    }
    a - 0.5
}
static FRAME: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
impl Present {
    pub fn open(gpu: &Gpu, hwnd: isize, w: u32, h: u32) -> Option<Self> {
        if !ready() {
            return None;
        }
        // SAFETY: borrowed COM objects cloned before leaving the HAL callback. The window
        // owns its proxy until the frame queue drains and the swap chain has been dropped.
        unsafe {
            let (device, queue) = gpu
                .device
                .as_hal::<wgpu::hal::api::Dx12, _, _>(|d| d.map(|d| (d.raw_device().clone(), d.raw_queue().clone())))?;
            sl::init(&device);
            if let Some(why) = sl::status() {
                eprintln!("Streamline unavailable: {why}");
                if !sl::standalone() { return None; }
            }
            let base: IDXGIFactory2 = CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0)).ok()?;
            let factory = if sl::standalone() { base } else { sl::upgrade_factory(&base)? };
            let desc = DXGI_SWAP_CHAIN_DESC1 {
                Width: w,
                Height: h,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                BufferCount: 3,
                SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
                AlphaMode: DXGI_ALPHA_MODE_IGNORE,
                ..Default::default()
            };
            let swap: IDXGISwapChain3 = factory
                .CreateSwapChainForHwnd(&queue, HWND(hwnd as _), &desc, None, None)
                .inspect_err(|e| eprintln!("RTX swap: {e}"))
                .ok()?
                .cast()
                .ok()?;
            let commands = Commands::new(&device, queue).ok()?;
            sl::reflex_mode(1);
            eprintln!("Studio DX12 ready, Streamline available={}", sl::available());
            let span=device.cast::<ID3D12Device5>().ok().and_then(|d|dxr::Timer::new(&d,&commands).ok());
            Some(Self {
                span, sample_fence:0,
                device,
                dxr: None,
                dxr_failed: false,
                sr_failed: false,
                telemetry: Telemetry::new(),
                swap,
                spare: None,
                factory,
                commands,
                images: None,
                blend: None,
                output: Output::default(),
                last: None,
                last_time: 0.,
                frame: 0,
                fg: 0,
                attempts: 0,
                requested: [u32::MAX; 7],
                heartbeat: 0,
                stalled: 0,
                tries: 0,
                focused: false,
                retry: false,
            })
        }
    }
    // Both HWNDs belong to one aquarium. Only the swap chain changes when the
    // swimmer takes over. The device, simulation, DLSS viewport and BLAS survive.
    pub fn second_view(&mut self, hwnd: isize, w:u32, h:u32) -> Result<()> {
        unsafe {
            let mut desc = self.swap.GetDesc1()?;
            desc.Width=w;
            desc.Height=h;
            self.spare=Some(self.factory.CreateSwapChainForHwnd(
                &self.commands.queue, HWND(hwnd as _), &desc, None, None)?.cast()?);
        }
        Ok(())
    }
    pub fn swap_view(&mut self) {
        if let Some(next)=self.spare.as_mut() {
            std::mem::swap(&mut self.swap, next);
            self.reset_history();
        }
    }
    pub fn has_pending(&self) -> bool {
        self.blend.as_ref().is_some_and(|b| b.steps > 0)
    }
    pub fn evaluations(&self) -> u32 { self.attempts }
    pub fn resize(&mut self, w: u32, h: u32) -> Result<()> {
        unsafe {
            self.commands.flush()?;
            sl::resizing();
            self.commands.flush()?;
            self.blend = None;
            self.output = Output::default();
            self.images = None;
            self.last = None;
            self.fg = 0;
            if let Some(s)=self.spare.as_ref() {
                s.ResizeBuffers(0, w, h, DXGI_FORMAT_UNKNOWN, DXGI_SWAP_CHAIN_FLAG(0))?;
            }
            self.swap.ResizeBuffers(0, w, h, DXGI_FORMAT_UNKNOWN, DXGI_SWAP_CHAIN_FLAG(0))
        }
    }
    // Timed demo diagnostic only. No mapped readback during normal playback.
    pub fn probe(&self, c: &Core, n: u64) {
        if let Some(im) = &self.images {
            for (name, tex) in [("depth", &im.depth), ("motion", &im.motion)] {
                let enc = c.gpu.device.create_command_encoder(&Default::default());
                let pixels = c.renderer.readback(&c.gpu, enc, tex);
                eprintln!("probe {name} {}x{}", tex.width(), tex.height());
                std::fs::write(format!("{name}-{n}.raw"), pixels).unwrap();
            }
        }
    }
    pub fn last_scene(&self) -> Option<&Texture> {
        self.images.as_ref().map(|im| &im.clean)
    }
    pub fn shot(&self, c: &Core) -> Option<(u32, u32, Vec<u8>)> {
        let im = self.images.as_ref()?;
        let enc = c.gpu.device.create_command_encoder(&Default::default());
        let (w, h) = c.out_size();
        Some((w, h, c.renderer.readback(&c.gpu, enc, &im.screen)))
    }
    // Reef and garden changes invalidate geometry and temporal color history,
    // but the presentation interval is still part of the live FPS sample.
    pub fn cut_scene(&mut self) {
        if let Some(b)=&mut self.blend {b.reset();}
        self.last=None;
    }
    pub fn reset_history(&mut self) {
        if let Some(b) = &mut self.blend {
            b.reset();
        }
        self.output = Output::default();
        self.last = None;
        self.stalled = 0;
    }
    // A tick submits exactly one image. An intermediate tick never advances the
    // simulation, performs another ray trace or increments the base frame count.
    pub fn present_tick(&mut self, c: &mut Core, demo: bool,mut trace:Option<&mut crate::trace::Sample>) -> Result<Option<bool>> {
        let (Some(b), Some(im)) = (&mut self.blend, &self.images) else {
            return Ok(None);
        };
        if b.steps == 0 {
            return Ok(None);
        }
        b.phase += 1;
        let generated = b.phase < b.steps;
        let ready = unsafe { self.commands.fence.GetCompletedValue() } >= b.ready_fence;
        if b.phase + 1 == b.steps {
            b.early = ready;
        }

        let src = if generated { &b.generated } else { &im.screen };
        let screen = resource(src);
        unsafe {
            let back: ID3D12Resource = self.swap.GetBuffer(self.swap.GetCurrentBackBufferIndex())?;
            self.commands.record(|cmd| {
                barrier(cmd, &screen, RT, D3D12_RESOURCE_STATE_COPY_SOURCE);
                barrier(cmd, &back, D3D12_RESOURCE_STATE_PRESENT, D3D12_RESOURCE_STATE_COPY_DEST);
                cmd.CopyResource(&back, &screen);
                barrier(cmd, &back, D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_PRESENT);
                barrier(cmd, &screen, D3D12_RESOURCE_STATE_COPY_SOURCE, RT);
            })?;
            if let Some(t)=trace.as_deref_mut(){
                t.copy_done=crate::sys::vsync::qpc();
                t.generated=generated;
                t.ready=ready;
                t.stride=b.steps as u32;
                (t.cpu_ms,t.gpu_ms)=c.hud.dock.monitor.times();
                t.reef=c.studio.reef as u8;
                t.effects=(c.studio.garden as u8) | ((c.studio.glow as u8)<<1) | ((c.studio.life as u8)<<2)
                    | ((c.hud.dock.nr_active as u8)<<3) | ((c.hud.dock.tracing as u8)<<4)
                    | ((c.hud.dock.automatic as u8)<<5) | ((c.painter.preview_hour.is_some() as u8)<<6);
            }
            if !generated {
                sl::marker(4, self.frame);
            }
            if let Some(t)=trace.as_deref_mut(){t.present=crate::sys::vsync::qpc();}
            let interval = sync_interval(c.hud.dock.tune, false, None);
            self.swap.Present(interval, DXGI_PRESENT(0)).ok()?;
            if let Some(t)=trace{t.submitted=crate::sys::vsync::qpc();}
            if !generated {
                sl::marker(5, self.frame);
            }
        }
        self.output.record(generated, &mut c.hud.dock);
        let count = self.output.count;
        if count == 300 {
            eprintln!(
                "Wallpaper FG active at {count} presents, generated={}, measured={:.2} fps",
                self.output.generated, self.output.rate
            );
        }
        if demo && (310..=315).contains(&count) && std::env::var_os("STUDIO_MOTION").is_some() {
            let enc = c.gpu.device.create_command_encoder(&Default::default());
            let data = c.renderer.readback(&c.gpu, enc, src);
            let path = format!("motion-{count}-{generated}.png");
            let _ = gfx::renderer::save_png(std::path::Path::new(&path), src.width(), src.height(), &data);
        }
        if generated && b.phase + 1 < b.steps {
            b.draw(c, b.phase + 1, self.frame);
        }
        if !generated {
            b.save(&c.gpu, im);
            b.history = true;
            b.cadence.choose(c.hud.dock.monitor.cap(c.hud.dock.tune), ready, b.early);
            b.steps = 0;
        }
        Ok(Some(generated))
    }
    pub fn output_diagnostics(&self, diagnostics: &mut String) {
        use std::fmt::Write as _;
        let count = self.output.count;
        if count % 300 == 0 || count == 1 {
            let mut stats = DXGI_FRAME_STATISTICS::default();
            unsafe {
                let read = self.swap.GetFrameStatistics(&mut stats);
                let submitted = self.swap.GetLastPresentCount();
                if count > 1 && read.is_ok() {
                    let now = crate::sys::vsync::qpc();
                    let dwm = crate::sys::vsync::timing().unwrap_or_default();
                    let _ = writeln!(diagnostics,
                        "DXGI at {count}: submitted={submitted:?} present={} refresh={} sync={} sync_qpc={} now_qpc={now} dwm_refresh={} dwm_dx_refresh={} dwm_vblank={} dwm_period={}",
                        stats.PresentCount, stats.PresentRefreshCount, stats.SyncRefreshCount,
                        stats.SyncQPCTime, dwm.refresh, dwm.dx_refresh, dwm.vblank, dwm.period
                    );
                }
            }
        }
    }
    pub fn begin(&mut self, focused: bool) {
        if focused && !self.focused && self.fg > 1 && self.requested[6] == 0 {
            self.retry = true;
            self.tries = 0;
        }
        self.focused = focused;
        self.frame = FRAME.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        sl::reflex_sleep(self.frame);
        sl::marker(0, self.frame);
    }
    pub fn draw(&mut self, c: &mut Core, helm: &mut crate::cove::helm::Helm, full:bool) -> Result<()> {
        let wallpaper = helm.wall_session;
        let n = self.frame;
        sl::marker(1, n);
        sl::marker(2, n);
        let (ow,oh)=c.out_size();
        let request=c.hud.dock.tune;
        let (tw,th)=request.target((ow,oh),true);
        let sample=self.span.as_mut().and_then(|m|m.sample.take());
        let monitor=&mut c.hud.dock.monitor;
        let t=monitor.adapt(request,(tw,th),sample,wallpaper);
        let scene=monitor.scene(t,(tw,th));
        if c.renderer.size()!=scene && c.hud.dock.drag.is_none() && wallpaper {
            c.renderer.resize_scene(&c.gpu,(ow,oh),scene);
            c.render_scale=scene.1 as f32/oh.max(1) as f32;
        }
        let (rw,rh)=c.renderer.size();
        // Keep the neural provider at the selected input resolution. Resize
        // only the shaded raster, bloom and velocity buffers under load.
        let (w,h)=if !wallpaper {(rw,rh)}else if c.hud.dock.drag.is_none() {request.scene((tw,th))}
            else if let Some(im)=&self.images{(im.color.width(),im.color.height())}
            else {(rw,rh)};
        if t.0[RT_ON] != 0 && !self.dxr_failed && self.dxr.is_none() {
            let init = c
                .renderer
                .ray_mesh
                .as_ref()
                .map(|mesh| unsafe { dxr::Trace::new(&self.device, &mut self.commands, mesh) });
            match init {
                Some(Ok(trace)) => {
                    // Trace owns the completed GPU acceleration structures.
                    // The upload geometry is never needed after its fence.
                    c.renderer.ray_mesh = None;
                    self.dxr = Some(trace);
                },
                other => {
                    self.dxr_failed = true;
                    if let Some(Err(e)) = other {
                        eprintln!("DXR unavailable: {e}");
                    }
                }
            }
        }
        // A resolution adjustment replaces the surfaces, not the display
        // clock. Include even the resize interval in rolling low statistics.
        let continuing_output=self.blend.is_some();
        if self
            .images
            .as_ref()
            .is_none_or(|i| (i.color.width(), i.color.height()) != (w, h) || (i.output.width(), i.output.height()) != (tw, th))
        {
            unsafe { self.commands.flush()? };
            self.last = None;
            if let Some(trace) = &mut self.dxr {
                trace.invalidate();
            }
            let images=Images::new(&c.gpu, &c.renderer, (w, h), (ow, oh), (tw, th));
            if let Some(b)=self.blend.take() {
                self.blend=Some(b.resized(&c.gpu,&images));
            }
            self.images = Some(images);
        }
        let im = self.images.as_mut().unwrap();
        let trace_enabled = t.0[RT_ON] != 0 && self.dxr.is_some() && !self.dxr_failed;
        if im.trace_enabled != trace_enabled {
            self.last = None;
        }
        im.trace_enabled = trace_enabled;
        c.hud.dock.dxr_failed = self.dxr_failed;
        c.hud.dock.tracing = trace_enabled;
        c.hud.dock.ray_ms = if trace_enabled {self.dxr.as_ref().map_or(0., |v| v.time_ms())} else {0.};
        if !sl::standalone() && self.requested != t.neural() && c.hud.dock.drag.is_none() && n % 3 == 1 {
            match configure(t, wallpaper) {
                Ok(()) => {
                    self.requested = t.neural();
                    c.hud.dock.pending = true;
                    self.last = None;
                }
                Err(e) => {
                    eprintln!("Unable to save neural options: {e}");
                }
            }
        }
        let interpolating = wallpaper && t.0[DYNAMIC] != 0;
        c.hud.dock.interpolating = interpolating;
        c.hud.dock.automatic = interpolating || (!wallpaper && t.0[DYNAMIC]!=0 && !sl::standalone());
        if interpolating && self.blend.is_none() {
            self.blend = Some(Interpolator::new(&c.gpu, im));
            if !continuing_output {
                self.output = Output::default();
                c.hud.dock.measured = 0.;
                c.hud.dock.output_lows = (0., 0.);
                eprintln!("Wallpaper FG: GPU motion interpolation targeting 60 FPS");
            }
        } else if !interpolating && self.blend.take().is_some() {
            self.output = Output::default();
            c.hud.dock.measured = 0.;
        }
        let fg = if sl::standalone() || interpolating || ow.min(oh) < 540 {
            1
        } else if t.0[DYNAMIC] != 0 {
            2
        } else {
            t.0[FG]
        };
        if self.retry && fg > 1 {
            sl::dlssg_rearm(fg - 1);
            self.fg = 0;
            self.retry = false;
            self.stalled = 0;
        } else if self.fg != fg && c.hud.dock.drag != Some(FG) {
            sl::dlssg(fg > 1, fg.saturating_sub(1));
            self.fg = fg;
            self.stalled = 0;
        }
        let interval = sync_interval(request, self.fg > 1, sl::dlssg_vsync_supported());
        c.hud.dock.vsync_limited = request.vsync() && interval == 0;
        let cam = c.camera();
        let mut g = crate::cove::paint(c, helm, full);
        let mut k = sl::Constants::default();
        let proj = cam.view_proj * cam.view.inverse();
        k.view_to_clip = proj.to_cols_array_2d();
        k.clip_to_view = proj.inverse().to_cols_array_2d();
        let prior = self.last.unwrap_or(cam.view_proj);
        k.clip_to_prev_clip = (prior * cam.view_proj.inverse()).to_cols_array_2d();
        k.prev_clip_to_clip = (cam.view_proj * prior.inverse()).to_cols_array_2d();
        k.position = cam.pos.to_array();
        k.right = cam.right().to_array();
        k.up = cam.up().to_array();
        k.forward = (cam.target - cam.pos).normalize().to_array();
        k.near = 0.12;
        k.far = 220.;
        k.aspect = cam.aspect;
        k.fov = cam.fov_y;
        k.reset = u8::from(self.last.is_none());
        k.mvec_scale = [1. / w as f32, 1. / h as f32];
        let phase = ((n - 1) % 16 + 1) as u32;
        if t.0[ENABLE] == 0 { self.sr_failed = false; }
        let use_sr = sl::available() && (!sl::standalone() || (t.0[ENABLE] != 0 && !self.sr_failed));
        if use_sr != c.hud.dock.sr { k.reset = 1; }
        k.jitter = if use_sr { [halton(phase, 2), halton(phase, 3)] } else { [0.; 2] };
        g.previous = prior.to_cols_array_2d();
        g.jitter = [
            k.jitter[0]*rw as f32/w as f32,
            k.jitter[1]*rh as f32/h as f32,
            1.,
            if self.last.is_some() { self.last_time } else { g.cam_pos[3] },
        ];
        self.last_time = g.cam_pos[3];
        let offset = glam::Vec3::new(2. * k.jitter[0] / w as f32, -2. * k.jitter[1] / h as f32, 0.);
        let jittered = Mat4::from_translation(offset) * cam.view_proj;
        g.view_proj = jittered.to_cols_array_2d();
        g.inv_view_proj = jittered.inverse().to_cols_array_2d();
        let frame = Frame {
            globals: g,
            fish: &c.lists,
            bubbles: &c.bubbles,
        };
        let enc = c
            .renderer
            .encode(&c.gpu, &frame, Some(&mut c.painter), &gfx::view(&im.color), Some(im));
        let encoded=enc.finish();
        // Use the same direct queue as wgpu and Streamline. Read the prior
        // query only after its fence, with no blocking wait for statistics.
        let sample_gpu = n%2==0 && unsafe{self.commands.fence.GetCompletedValue()>=self.sample_fence};
        if sample_gpu {
            if let Some(span)=&mut self.span {
                unsafe{self.commands.record(|cmd|span.begin(cmd,0))?;}
            }
        }
        c.gpu.queue.submit(Some(encoded));
        if im.trace_enabled {
            if let Some(trace) = &mut self.dxr {
                if let Err(e) = unsafe { trace.draw(&self.device, &mut self.commands, im, &frame, t) } {
                    eprintln!("DXR dispatch failed: {e}");
                    self.dxr_failed = true;
                    im.trace_enabled = false;
                }
            }
        }
        let a = resource(if im.trace_enabled { &im.lit } else { &im.color });
        let d = resource(&im.depth);
        let m = resource(&im.motion);
        let b = resource(&im.output);
        // Pick a feature allocation large enough to contain the tagged input subrect.
        let (mw,mh)=(w,h);
        let mode = if mw * 3 > tw * 2 || mh * 3 > th * 2 {
            6
        } else if mw * 100 > tw * 57 || mh * 100 > th * 57 {
            3
        } else if mw * 2 > tw || mh * 2 > th {
            2
        } else {
            1
        };
        let extent = sl::Extent {
            top: 0,
            left: 0,
            width: w,
            height: h,
        };
        // The three inputs are read-only. The fourth target is owned by DLSS until
        // evaluation ends. All commands run in-order on wgpu's own direct queue.
        let ok = use_sr && unsafe {
            self.commands.record(|cmd| {
                for r in [&a, &d, &m] {
                    barrier(cmd, r, RT, READ)
                }
                barrier(cmd, &b, RT, WRITE);
                let result = sl::set_constants(n, &k)
                    && sl::tag(
                        n,
                        cmd,
                        sl::Tag {
                            texture: &d,
                            state: READ.0 as _,
                            extent,
                        },
                        sl::Tag {
                            texture: &m,
                            state: READ.0 as _,
                            extent,
                        },
                        None,
                        Some((
                            sl::Tag {
                                texture: &a,
                                state: READ.0 as _,
                                extent,
                            },
                            sl::Tag {
                                texture: &b,
                                state: WRITE.0 as _,
                                extent: sl::Extent {
                                    width: tw,
                                    height: th,
                                    ..extent
                                },
                            },
                            mode,
                        )),
                    );
                barrier(cmd, &b, WRITE, RT);
                for r in [&a, &d, &m] {
                    barrier(cmd, r, READ, RT)
                }
                result
            })?
        };
        if use_sr && !ok && sl::standalone() { self.sr_failed = true; }
        // Motion interpolation needs history even when Super Resolution is off.
        if n == 1 || ok != c.hud.dock.sr || k.reset != 0 && n % 30 == 1 {
            eprintln!("DX12 frame {n}: DXR={} SR={} input={w}x{h} output={tw}x{th}", im.trace_enabled, ok);
        }
        self.last = (ok || !use_sr).then_some(cam.view_proj);
        c.hud.dock.tracing = im.trace_enabled;
        c.hud.dock.sr = ok;
        c.renderer.composite(
            &c.gpu,
            if ok {
                &im.sr_bg
            } else if im.trace_enabled {
                &im.lit_bg
            } else {
                &im.fallback_bg
            },
            &im.screen,
            &im.clean,
            t.0[SHARP],
        );
        if sample_gpu {
            if let Some(span)=&mut self.span {
                unsafe{self.commands.record(|cmd|span.end(cmd,0))?;}
                self.sample_fence=self.commands.next;
            }
        }
        c.hud.dock.monitor.cpu_sample();
        if let Some(b) = &mut self.blend {
            b.steps = if b.history && k.reset == 0 && (!use_sr || ok) { b.cadence.stride } else { 1 };
            if b.steps > 1 {
                b.projection(&c.gpu, k.clip_to_prev_clip, ok);
                b.draw(c, 1, n);
            }
            // Prepare the next in-between right after rendering while the GPU has
            // a full refresh to finish. Presentation ticks only copy ready images.
            // A signal after compositing is a nonblocking measure of GPU headroom.
            self.commands.next += 1;
            unsafe {
                self.commands.queue.Signal(&self.commands.fence, self.commands.next)?;
            }
            b.ready_fence = self.commands.next;
            if b.cadence.stride == 0 {
                b.cadence.choose(c.hud.dock.monitor.cap(t), true, true);
            }
            b.phase = 0;
            b.early = false;
            sl::marker(3, n);
        } else {
            let screen = resource(&im.screen);
            let clean = resource(&im.clean);
            unsafe {
                let back: ID3D12Resource = self.swap.GetBuffer(self.swap.GetCurrentBackBufferIndex())?;
                self.commands.record(|cmd| {
                    if self.fg > 1 {
                        let copied = D3D12_RESOURCE_STATE_COPY_DEST;
                        barrier(cmd, &clean, copied, READ);
                        for r in [&d, &m] {
                            barrier(cmd, r, RT, READ)
                        }
                        sl::tag(
                            n,
                            cmd,
                            sl::Tag {
                                texture: &d,
                                state: READ.0 as _,
                                extent,
                            },
                            sl::Tag {
                                texture: &m,
                                state: READ.0 as _,
                                extent,
                            },
                            Some(sl::Tag {
                                texture: &clean,
                                state: READ.0 as _,
                                extent: sl::Extent {
                                    width: ow,
                                    height: oh,
                                    ..extent
                                },
                            }),
                            None,
                        );
                        for r in [&d, &m] {
                            barrier(cmd, r, READ, RT)
                        }
                        barrier(cmd, &clean, READ, copied);
                    }
                    barrier(cmd, &screen, RT, D3D12_RESOURCE_STATE_COPY_SOURCE);
                    barrier(cmd, &back, D3D12_RESOURCE_STATE_PRESENT, D3D12_RESOURCE_STATE_COPY_DEST);
                    cmd.CopyResource(&back, &screen);
                    barrier(cmd, &back, D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_PRESENT);
                    barrier(cmd, &screen, D3D12_RESOURCE_STATE_COPY_SOURCE, RT);
                })?;
                sl::marker(3, n);
                sl::marker(4, n);
                self.swap.Present(interval, DXGI_PRESENT(0)).ok()?;
                sl::marker(5, n);
            }
        }
        let (code, presented, _) = sl::dlssg_state().unwrap_or((999, 0, 0));
        c.hud.dock.actual = if let Some(b) = &self.blend {
            b.steps
        } else if code == 0 && self.fg > 1 {
            presented.min(6)
        } else {
            1
        };
        c.hud.dock.focused = self.focused;
        c.hud.dock.small = ow.min(oh) < 540;
        // A dynamic provider can intentionally present a single frame. Re-arming
        // on that signal would interrupt its pacing and repeatedly rebuild state.
        if t.0[DYNAMIC] == 0 && self.fg > 1 && presented < 2 && self.focused {
            self.stalled += 1;
            if self.stalled >= if self.tries < 3 { 90 } else { 900 } {
                self.retry = true;
                self.tries = self.tries.saturating_add(1);
            }
        } else {
            self.stalled = 0;
            if presented > 1 {
                self.tries = 0;
            }
        }
        if !sl::standalone() && n % 15 == 1 {
            let _ = self.telemetry.poll.try_send(());
        }
        {
            if let Ok(s) = self.telemetry.latest.try_recv() {
                let done = s["dlss5Evaluations"].as_u64().unwrap_or_default() as u32;
                let heartbeat = s["heartbeat"].as_u64().unwrap_or_default();
                if heartbeat != self.heartbeat {
                    self.heartbeat = heartbeat;
                    c.hud.dock.measured = if interpolating {
                        self.output.rate
                    } else if s["actualFramesPresented"].as_u64() == Some(presented as u64) {
                        s["dlssFpsMilli"].as_f64().unwrap_or(0.) as f32 / 1000.
                    } else {
                        0.
                    };
                    c.hud.dock.nr_active = done > self.attempts && s["dlss5Live"].as_u64().unwrap_or_default() > 0 && s["dlss5Result"] == 1;
                    self.attempts = done;
                    let applied = ["dlss5OverallIntensity", "dlss5StructureIntensity", "dlss5ToneIntensity"]
                        .map(|key| (100. * s[key].as_f64().unwrap_or(0.)).round() as u32);
                    let dock = &mut c.hud.dock;
                    let value = |k: &str| s[k].as_u64().unwrap_or_default() as u32;
                    dock.live_passes = value("dlss5Passes");
                    dock.live_stage = value("dlss5Stage");
                    dock.nr_size = (value("dlss5Width"), value("dlss5Height"));
                    dock.automatic = interpolating
                        || s["appliedMode"] == "dynamic"
                            && s["appliedDynamicTargetValid"] == true
                            && s["appliedDynamicTargetFrameRate"].as_f64() == Some(60.);
                    dock.pending = if self.requested[0] == 0 {
                        s["dlss5"] == true
                    } else {
                        applied != self.requested[1..4]
                            || s["dlss5"] != true
                            || value("dlss5PassCount") != self.requested[4]
                            || value("dlss5HookStage") != self.requested[5]
                            || (dock.nr_active && (dock.live_stage != self.requested[5] || dock.live_passes != self.requested[4]))
                    };
                    c.hud.dock.neural_ms = s["dlss5GpuMs"].as_f64().unwrap_or(-1.) as f32;
                }
            }
            if !sl::standalone() && n % 60 == 1 && (n <= 61 || std::env::var_os("STUDIO_CHECK").is_some()) {
                eprintln!(
                    "RTX frame {n}  SR={ok}  FG={code:#x} presented={presented}  NR={}  eval={}  {}x{}",
                    c.hud.dock.nr_active, self.attempts, w, h
                );
            }
        }
        Ok(())
    }
}
