//! A short, interruptible dissolve between distant reef openings. Store only
//! the previous colour, with no old UI, depth, motion or temporal history.
use super::*;
use std::time::Instant;
const SECONDS: f32 = 1.45;
struct Still {
    colour: wgpu::BindGroup,
    extent: (u32, u32),
    start: Option<Instant>,
    previous: f32,
    current: f32,
}
pub(super) struct Departure {
    pipeline: wgpu::RenderPipeline,
    still: Option<Still>,
}
fn weight(seconds: f32) -> f32 {
    1. - crate::util::smoothstep(0., SECONDS, seconds)
}
impl Departure {
    pub(super) fn new(
        device: &wgpu::Device,
        layout: &wgpu::PipelineLayout,
        module: &wgpu::ShaderModule,
        format: wgpu::TextureFormat,
    ) -> Self {
        Self {
            pipeline: pipeline(
                device,
                PipeDesc {
                    label: "Reef dissolve",
                    layout,
                    module,
                    vs: "vs_departure",
                    fs: Some("fs_departure"),
                    buffers: &[],
                    targets: &[color_target(format, Some(wgpu::BlendState::ALPHA_BLENDING))],
                    depth: None,
                    samples: 1,
                    alpha_to_coverage: false,
                },
            ),
            still: None,
        }
    }
    pub(super) fn advance(&mut self, extent: (u32, u32)) {
        let Some(s) = &mut self.still else {
            return;
        };
        // Keep both weights until interpolated presents have been submitted.
        if s.extent != extent || s.current <= 0. {
            self.still = None;
            return;
        }
        let now = Instant::now();
        let start = *s.start.get_or_insert(now);
        s.previous = s.current;
        s.current = weight(now.duration_since(start).as_secs_f32());
    }
}
impl Renderer {
    pub(crate) fn finish_departure(&mut self) {
        self.departure.still = None;
    }
    pub(crate) fn draw_departure(&self, pass: &mut wgpu::RenderPass<'_>, fraction: f32) {
        let Some(s) = &self.departure.still else {
            return;
        };
        let opacity = crate::util::lerp(s.previous, s.current, fraction);
        let i = (opacity * 65535.).round() as u32;
        if i == 0 {
            return;
        }
        pass.set_pipeline(&self.departure.pipeline);
        pass.set_bind_group(0, &s.colour, &[]);
        pass.draw(0..3, i..i + 1);
    }
    pub(crate) fn capture_departure(
        &mut self,
        gpu: &Gpu,
        clean: Option<&wgpu::Texture>,
        old: Option<&Frame>,
    ) {
        use wgpu::TextureUsages as U;
        let (w, h) = self.out;
        let tex = target_texture(
            &gpu.device,
            "Departure without controls",
            w,
            h,
            self.out_format,
            1,
            U::COPY_DST | U::TEXTURE_BINDING | U::RENDER_ATTACHMENT,
        );
        let target = view(&tex);
        let enc = if let Some(src) = clean {
            if tex.size() != src.size() || tex.format() != src.format() {
                self.finish_departure();
                return;
            }
            let mut e = gpu.device.create_command_encoder(&Default::default());
            e.copy_texture_to_texture(src.as_image_copy(), tex.as_image_copy(), tex.size());
            // Reversing midway starts at the current blend instead of popping
            // all the way back to the last destination.
            if self.departure.still.is_some() {
                let mut pass = fullscreen_pass(&mut e, "Interrupted dissolve", &target, false);
                self.draw_departure(&mut pass, 1.);
            }
            e
        } else if let Some(frame) = old {
            // A raster swapchain doesn't guarantee COPY_SRC. Redraw the old
            // camera once into a temporary texture, without its control panel.
            self.encode(gpu, frame, None, &target, None)
        } else {
            return;
        };
        gpu.queue.submit(Some(enc.finish()));
        let colour = self.composite_input(gpu, &tex);
        self.departure.still = Some(Still {
            colour,
            extent: (w, h),
            start: None,
            previous: 1.,
            current: 1.,
        });
    }
}
#[test]
fn dissolve_stays_monotonic_between_rendered_and_generated_frames() {
    assert_eq!(weight(0.), 1.);
    assert_eq!(weight(SECONDS / 2.), 0.5);
    assert_eq!(weight(SECONDS), 0.);
    for steps in [1, 2, 3] {
        let mut last = 1.;
        for frame in 0..100 {
            let w = |i: i32| weight(i as f32 * steps as f32 / 60.);
            for phase in 1..=steps {
                let q = crate::util::lerp(w(frame), w(frame + 1), phase as f32 / steps as f32);
                assert!(q <= last + 0.00001 && (last - q) < 0.019);
                last = q;
            }
        }
        assert_eq!(last, 0.);
    }
}
