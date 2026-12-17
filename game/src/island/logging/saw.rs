//! GPU-local deformation for non-instanced trees. Tree spans are copied
//! before the first cut, including detached detail ranges. Ordinary frames
//! do no per-tree work. Only the falling stems need repeated dispatches.
use super::*;
use wgpu::{Buffer, BufferUsages as U, CommandEncoder, ComputePipeline, Device, Queue};
const VERTEX: u64 = std::mem::size_of::<Vertex>() as u64;
const SOURCE: &str = include_str!("wood.wgsl");
fn pipeline(d: &Device) -> ComputePipeline {
    let shader = d.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("Hinged tree"),
        source: wgpu::ShaderSource::Wgsl(SOURCE.into()),
    });
    d.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("Wood fracture and fall"),
        layout: None,
        module: &shader,
        entry_point: Some("hew"),
        compilation_options: Default::default(),
        cache: None,
    })
}
#[derive(Default)]
pub(super) struct Saw {
    pipeline: Option<ComputePipeline>,
    saved: BTreeMap<u64, Backup>,
}
struct Backup {
    rest: Buffer,
    active: Option<Rig>,
    hidden: bool,
}
struct Rig {
    out: Buffer,
    pose: Buffer,
    bindings: wgpu::BindGroup,
}
fn alloc(d: &Device, size: u64, usage: U) -> Buffer {
    d.create_buffer(&wgpu::BufferDescriptor {
        label: Some("Tree edit"),
        size,
        usage,
        mapped_at_creation: false,
    })
}
fn transfer(cmd: &mut CommandEncoder, t: &Tree, main: &Buffer, patch: Option<&Buffer>, send: bool) {
    let mut cursor = 0;
    for span in &t.spans {
        let size = span.len() as u64 * VERTEX;
        let start = span.start as u64 * VERTEX;
        if let Some(patch) = patch {
            if send {
                cmd.copy_buffer_to_buffer(patch, cursor, main, start, size);
            } else {
                cmd.copy_buffer_to_buffer(main, start, patch, cursor, size);
            }
        } else {
            cmd.clear_buffer(main, start, Some(size));
        }
        cursor += size;
    }
}
impl Saw {
    fn apply(
        &mut self,
        d: &Device,
        q: &Queue,
        cmd: &mut CommandEncoder,
        main: &Buffer,
        t: &Tree,
        cut: Option<Cut>,
    ) -> bool {
        let Some(c) = cut else {
            if let Some(backup) = self.saved.remove(&t.id) {
                transfer(cmd, t, main, Some(&backup.rest), true);
                return true;
            }
            return false;
        };
        if t.spans.is_empty() {
            return false;
        }
        let item = self.saved.entry(t.id).or_insert_with(|| {
            let bytes = t.spans.iter().map(|s| s.len() as u64 * VERTEX).sum();
            let rest = alloc(d, bytes, U::COPY_SRC | U::COPY_DST | U::STORAGE);
            transfer(cmd, t, main, Some(&rest), false);
            Backup {
                rest,
                active: None,
                hidden: false,
            }
        });
        if !c.visible(t) {
            if item.hidden {
                return false;
            }
            item.active = None;
            item.hidden = true;
            transfer(cmd, t, main, None, true);
            return true;
        }
        let pipe = self.pipeline.get_or_insert_with(|| pipeline(d));
        let state = item.active.get_or_insert_with(|| {
            let out = alloc(d, item.rest.size(), U::STORAGE | U::COPY_SRC);
            let pose = alloc(d, 32, U::UNIFORM | U::COPY_DST);
            let bindings = d.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("Timber pose"),
                layout: &pipe.get_bind_group_layout(0),
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: pose.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: item.rest.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: out.as_entire_binding(),
                    },
                ],
            });
            Rig {
                out,
                pose,
                bindings,
            }
        });
        item.hidden = false;
        let params = c.direction_and_angle(t);
        q.write_buffer(&state.pose, 0, bytemuck::bytes_of(&params));
        {
            let mut pass = cmd.begin_compute_pass(&Default::default());
            pass.set_pipeline(pipe);
            pass.set_bind_group(0, &state.bindings, &[]);
            pass.dispatch_workgroups((item.rest.size() / VERTEX).div_ceil(64) as u32, 1, 1);
        }
        transfer(cmd, t, main, Some(&state.out), true);
        true
    }
}
pub(super) fn edit(f: &mut Forest, d: &Device, q: &Queue, vb: &Buffer, full: bool) {
    if f.cuts.is_empty() && f.saw.saved.is_empty() {
        return;
    }
    let mut cmd = d.create_command_encoder(&Default::default());
    let mut writes = false;
    for t in &f.trees {
        if t.instance.is_some() {
            continue;
        }
        let cut = f.cuts.get(&t.id).copied();
        if !(full || cut.is_some_and(|c| c.moving() || c.age < 0.45)) {
            continue;
        }
        let main = if t.garden {
            f.garden.as_ref().unwrap()
        } else {
            vb
        };
        writes |= f.saw.apply(d, q, &mut cmd, main, t, cut);
    }
    if writes {
        q.submit([cmd.finish()]);
    }
}
#[test]
fn tree_vertex_stride_and_deformation_shader() {
    use wgpu::naga::{
        front::wgsl,
        valid::{Capabilities, ValidationFlags, Validator},
    };
    assert_eq!(VERTEX, 60);
    let ast = wgsl::parse_str(SOURCE).unwrap_or_else(|e| panic!("{}", e.emit_to_string(SOURCE)));
    Validator::new(ValidationFlags::all(), Capabilities::all())
        .validate(&ast)
        .unwrap_or_else(|e| panic!("{}", e.emit_to_string(SOURCE)));
}
