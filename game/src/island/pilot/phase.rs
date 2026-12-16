//! Verify the compiled water shader on the selected graphics adapter. The
//! points straddle signed tile boundaries as well as the sheltered bay.
use super::*;
pub(super) fn parity(gpu: &Gpu) -> Result<(), String> {
    use wgpu::BufferUsages as U;
    let d = &gpu.device;
    let shader = d.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("Water phase check"),
        source: wgpu::ShaderSource::Wgsl(
            concat!(
                include_str!("../shared.wgsl"),
                r#"
@group(0) @binding(1) var<storage,read_write> values:array<f32>;
@compute @workgroup_size(64)
fn heights(@builtin(global_invocation_id) id:vec3<u32>){
 let i=id.x;
 let stride=select(.5,8.,(i%2u)==0u);
 let p=vec2<f32>(f32(i%256u)-128.,f32((i*73u)%251u)-125.)*stride;
 values[i]=sea_wave(p);
}"#
            )
            .into(),
        ),
    });
    let pipe = d.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("Test wave phases"),
        layout: None,
        module: &shader,
        entry_point: Some("heights"),
        compilation_options: Default::default(),
        cache: None,
    });
    let make = |size: u64, usage| {
        d.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size,
            usage,
            mapped_at_creation: false,
        })
    };
    let frame = make(
        std::mem::size_of::<Frame>() as u64,
        U::UNIFORM | U::COPY_DST,
    );
    const COUNT: u32 = 4096;
    let bytes = COUNT as u64 * 4;
    let heights = make(bytes, U::STORAGE | U::COPY_SRC);
    let read = make(bytes, U::COPY_DST | U::MAP_READ);
    let group = d.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipe.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: frame.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: heights.as_entire_binding(),
            },
        ],
    });
    let mut peak = 0.0f32;
    let mut c = Camera::new();
    for (rain, t) in [(0., 0.), (0.2, 6.7), (0.76, 17.3), (1., 98.2), (1., 1280.5)] {
        c.t = t;
        c.rain = rain;
        gpu.queue
            .write_buffer(&frame, 0, bytemuck::bytes_of(&c.uniform(1280, 720)));
        let mut cmd = d.create_command_encoder(&Default::default());
        {
            let mut pass = cmd.begin_compute_pass(&Default::default());
            pass.set_pipeline(&pipe);
            pass.set_bind_group(0, &group, &[]);
            pass.dispatch_workgroups(COUNT / 64, 1, 1);
        }
        cmd.copy_buffer_to_buffer(&heights, 0, &read, 0, bytes);
        gpu.queue.submit(Some(cmd.finish()));
        let slice = read.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        d.poll(wgpu::Maintain::Wait);
        {
            let data = slice.get_mapped_range();
            for (i, &h) in bytemuck::cast_slice::<u8, f32>(&data).iter().enumerate() {
                let k = if i % 2 == 0 { 8. } else { 0.5 };
                let actual = wave(
                    ((i % 256) as f32 - 128.) * k,
                    ((i * 73 % 251) as f32 - 125.) * k,
                    t,
                    rain,
                );
                if !h.is_finite() {
                    return Err("Nonfinite GPU wave".into());
                }
                peak = peak.max((actual - h).abs());
            }
        }
        read.unmap();
    }
    eprintln!(
        "{} CPU/GPU water samples, peak difference {:.4} mm",
        5 * COUNT,
        peak * 1000.
    );
    if peak > 0.001 {
        return Err(format!("Wave phase mismatch: {peak} m"));
    }
    Ok(())
}
