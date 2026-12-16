//! Native direct-queue effects for the island. No swapchain proxy, no hooks.
//! Inputs start/end as render attachments in wgpu's resource state tracker.
use super::*;
use glam::Vec3;
pub(crate) struct Effects {
    device: ID3D12Device,
    stream: Commands,
    rays: Option<dxr::Trace>,
    serial: u64,
    pub support: u32,
}
impl Drop for Effects {
    fn drop(&mut self) {
        self.drain();
    }
}
impl Effects {
    pub fn new(gpu: &Gpu) -> Option<Self> {
        // SAFETY: the DX12 backend and adapter have already been selected.
        // Both handles are retained COM references on wgpu's own direct queue.
        unsafe {
            let (device, queue) = gpu.device.as_hal::<wgpu::hal::api::Dx12, _, _>(|d| {
                d.map(|d| (d.raw_device().clone(), d.raw_queue().clone()))
            })?;
            let stream = Commands::new(&device, queue).ok()?;
            let mut info = D3D12_FEATURE_DATA_D3D12_OPTIONS5::default();
            let rt = device
                .CheckFeatureSupport(
                    D3D12_FEATURE_D3D12_OPTIONS5,
                    (&mut info as *mut D3D12_FEATURE_DATA_D3D12_OPTIONS5).cast(),
                    std::mem::size_of_val(&info) as u32,
                )
                .is_ok()
                && info.RaytracingTier.0 >= D3D12_RAYTRACING_TIER_1_1.0;
            sl::init(&device);
            eprintln!(
                "Island DX12 capabilities. DXR 1.1={rt}, DLSS SR={}, status={:?}",
                sl::available(),
                sl::status()
            );
            Some(Self {
                device,
                stream,
                rays: None,
                serial: 0,
                support: u32::from(rt) | u32::from(sl::available()) * 2,
            })
        }
    }
    pub fn drain(&mut self) {
        // SAFETY: all submissions share the same ID3D12CommandQueue.
        unsafe {
            let _ = self.stream.flush();
        }
        if let Some(t) = &mut self.rays {
            t.invalidate();
        }
    }
    pub fn rebuild(&mut self, points: Vec<[f32; 3]>, indices: Vec<u32>) -> bool {
        if indices.is_empty() {
            return false;
        }
        self.drain();
        // SAFETY: a single triangle list with in-bounds u32 indices.
        let mesh = dxr::Geometry::island(points, indices);
        match unsafe { dxr::Trace::new(&self.device, &mut self.stream, &mesh) } {
            Ok(t) => {
                self.rays = Some(t);
                true
            }
            Err(e) => {
                eprintln!("DXR terrain build: {e}");
                false
            }
        }
    }
    pub fn trace(
        &mut self,
        input: &Texture,
        depth: &Texture,
        lit: &Texture,
        params: [[f32; 4]; 13],
    ) -> bool {
        // SAFETY: all three textures are in RENDER_TARGET state immediately
        // following the reprojection pass. The trace restores that state.
        self.rays.as_mut().is_some_and(|t| {
            unsafe { t.island(&self.device, &mut self.stream, input, depth, lit, params) }
                .map_err(|e| eprintln!("DXR: {e}"))
                .is_ok()
        })
    }
    pub fn upscale(
        &mut self,
        input: &Texture,
        z: &Texture,
        motion: &Texture,
        result: &Texture,
        eye: Vec3,
        dir: Vec3,
        proj: Mat4,
        to_prior: Mat4,
        jitter: [f32; 2],
        reset: bool,
    ) -> bool {
        let (w, h) = (input.width(), input.height());
        let (ow, oh) = (result.width(), result.height());
        let mut k = sl::Constants::default();
        k.view_to_clip = proj.to_cols_array_2d();
        k.clip_to_view = proj.inverse().to_cols_array_2d();
        k.clip_to_prev_clip = to_prior.to_cols_array_2d();
        k.prev_clip_to_clip = to_prior.inverse().to_cols_array_2d();
        k.position = eye.to_array();
        k.forward = dir.to_array();
        let right = dir.cross(Vec3::Y).normalize();
        k.right = right.to_array();
        k.up = right.cross(dir).to_array();
        k.near = 0.043;
        k.far = 1100.;
        k.aspect = w as f32 / h as f32;
        k.fov = 2. * (1. / proj.y_axis.y).atan();
        k.reset = reset as u8;
        k.camera_motion_included = 1;
        k.jitter = jitter;
        k.mvec_scale = [1. / w as f32, 1. / h as f32];
        self.serial += 1;
        let n = self.serial;
        let (a, d, m, b) = (
            resource(input),
            resource(z),
            resource(motion),
            resource(result),
        );
        let ext = sl::Extent {
            top: 0,
            left: 0,
            width: w,
            height: h,
        };
        // SAFETY: transition/restore the three tagged inputs and UAV using
        // the same command list that evaluates DLSS. Images live across frames.
        unsafe {
            self.stream
                .record(|cmd| {
                    for r in [&a, &d, &m] {
                        barrier(cmd, r, RT, READ);
                    }
                    barrier(cmd, &b, RT, WRITE);
                    let ok = sl::set_constants(n, &k)
                        && sl::tag(
                            n,
                            cmd,
                            sl::Tag {
                                texture: &d,
                                state: READ.0 as _,
                                extent: ext,
                            },
                            sl::Tag {
                                texture: &m,
                                state: READ.0 as _,
                                extent: ext,
                            },
                            None,
                            Some((
                                sl::Tag {
                                    texture: &a,
                                    state: READ.0 as _,
                                    extent: ext,
                                },
                                sl::Tag {
                                    texture: &b,
                                    state: WRITE.0 as _,
                                    extent: sl::Extent {
                                        width: ow,
                                        height: oh,
                                        ..ext
                                    },
                                },
                                3,
                            )),
                        );
                    barrier(cmd, &b, WRITE, RT);
                    for r in [&a, &d, &m] {
                        barrier(cmd, r, READ, RT);
                    }
                    ok
                })
                .unwrap_or(false)
        }
    }
}
