//! Inline ray queries on the same D3D12 queue as rasterization and Streamline.
//! Static geometry is built once. Each frame updates only the visible instances.
use super::*;
use crate::{fish::SpeciesAssets, scene::env::Scenery};
type Inputs = D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS;
type Source = D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS_0;
type Buffer = ID3D12Resource;
const STRUCTURE_STATE: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_RAYTRACING_ACCELERATION_STRUCTURE;
const MAX_INSTANCES: usize = 4096;
// Each index denotes a physical mesh, not a slot in the habitat picker.
// All seven preview slots currently reference the same Moonveil terrain.
const BED: usize = 0;
const WRECK: usize = 1;
const GARDEN: usize = 2;
const FIRST_FISH: usize = 3;

pub struct Geometry {
    positions: Vec<[f32; 3]>,
    indices: Vec<u32>,
    meshes: Vec<(usize, usize, usize, usize)>,
}
impl Geometry {
    pub(super) fn island(positions:Vec<[f32;3]>, indices:Vec<u32>)->Self{
        let meshes=vec![(0,positions.len(),0,indices.len())];
        Self{positions,indices,meshes}
    }
    pub fn new(s: &Scenery, fish: &[SpeciesAssets]) -> Self {
        let reef = crate::scene::Reef::Moonveil as usize;
        let mut g = Self {
            positions: s.verts.iter().map(|v| v.pos).collect(),
            indices: Vec::with_capacity(s.idx.len()),
            meshes: Vec::new(),
        };
        // Include the same solid bed, shelves, detached rubble and arch seen in
        // the color pass. Dynamic shoals and the lobster are never frozen into
        // the BVH at their modeling coordinates.
        let floor = s.floors[reef].start as usize..s.solid_end[reef] as usize;
        g.indices.extend_from_slice(&s.idx[floor]);
        g.indices.extend_from_slice(&s.idx[s.floor_indices as usize..s.static_indices as usize]);
        let extras = &s.idx[s.static_indices as usize..s.bare_indices as usize];
        let material = |tri: &[u32]| s.verts[tri[0] as usize].col[3];
        for tri in extras.chunks_exact(3) {
            let v = &s.verts[tri[0] as usize];
            if material(tri) < 30. && material(tri) != 8. && material(tri) != 11.
                && (v.sway[3] > -10. || v.sway[3] == -10. - reef as f32)
            {
                g.indices.extend_from_slice(tri);
            }
        }
        let hull = g.indices.len();
        g.meshes.push((0, s.verts.len(), 0, hull));
        // Wreck triangles use the same per-frame berth translation as the
        // raster pass. Adjacent rubble already has world coordinates.
        for tri in extras.chunks_exact(3).filter(|tri| material(tri) == 8.) {
            g.indices.extend_from_slice(tri);
        }
        let garden = g.indices.len();
        g.meshes.push((0, s.verts.len(), hull, garden - hull));
        let range = &s.gardens[reef];
        g.indices.extend_from_slice(&s.idx[range.start as usize..range.end as usize]);
        g.meshes.push((0, s.verts.len(), garden, range.len()));
        for asset in fish {
            let m = &asset.mesh;
            g.meshes.push((g.positions.len(), m.verts.len(), g.indices.len(), m.idx.len()));
            g.positions.extend(m.verts.iter().map(|v| v.pos));
            g.indices.extend_from_slice(&m.idx);
        }
        g
    }
}

#[test]
fn cove_ray_mesh_contains_one_real_bed_arch_and_separable_hull() {
    let s = crate::scene::env::build(7);
    let reef = crate::scene::Reef::Moonveil as usize;
    let g = Geometry::new(&s, &[]);
    assert_eq!(g.meshes.len(), FIRST_FISH);
    let range = |i: usize| {
        let (_, _, start, count) = g.meshes[i];
        assert!(count > 0 && count % 3 == 0);
        &g.indices[start..start+count]
    };
    let bed = range(BED);
    let solid = &s.idx[s.floors[reef].start as usize..s.solid_end[reef] as usize];
    assert!(bed.starts_with(solid));
    assert!(bed.iter().any(|&i| s.verts[i as usize].sway[3] == -10. - reef as f32));
    assert!(bed.iter().all(|&i| {
        let mat = s.verts[i as usize].col[3];
        mat != 8. && mat != 11. && mat < 30.
    }));
    assert!(range(WRECK).iter().all(|&i| s.verts[i as usize].col[3] == 8.));
    let garden = &s.gardens[reef];
    assert_eq!(range(GARDEN), &s.idx[garden.start as usize..garden.end as usize]);
    assert!(g.indices.len() <= s.idx.len());
}
unsafe fn buffer(dev: &ID3D12Device5, size: u64, state: D3D12_RESOURCE_STATES) -> Result<Buffer> {
    let upload = state == D3D12_RESOURCE_STATE_GENERIC_READ;
    let readback = state == D3D12_RESOURCE_STATE_COPY_DEST;
    let heap = D3D12_HEAP_PROPERTIES {
        Type: if upload {
            D3D12_HEAP_TYPE_UPLOAD
        } else if readback {
            D3D12_HEAP_TYPE_READBACK
        } else {
            D3D12_HEAP_TYPE_DEFAULT
        },
        CreationNodeMask: 1,
        VisibleNodeMask: 1,
        ..Default::default()
    };
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        Width: size.max(256),
        Height: 1,
        DepthOrArraySize: 1,
        MipLevels: 1,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        Flags: if upload || readback {
            D3D12_RESOURCE_FLAG_NONE
        } else {
            D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS
        },
        ..Default::default()
    };
    let mut out = None;
    dev.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, state, None, &mut out)?;
    Ok(out.unwrap())
}
unsafe fn fill(buf: &Buffer, bytes: &[u8]) -> Result<()> {
    let mut ptr = std::ptr::null_mut();
    buf.Map(0, Some(&D3D12_RANGE::default()), Some(&mut ptr))?;
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr.cast(), bytes.len());
    buf.Unmap(
        0,
        Some(&D3D12_RANGE {
            Begin: 0,
            End: bytes.len(),
        }),
    );
    Ok(())
}
unsafe fn upload(dev: &ID3D12Device5, bytes: &[u8]) -> Result<Buffer> {
    let b = buffer(dev, bytes.len() as u64, D3D12_RESOURCE_STATE_GENERIC_READ)?;
    fill(&b, bytes)?;
    Ok(b)
}
unsafe fn sync(cmd: &ID3D12GraphicsCommandList) {
    cmd.ResourceBarrier(&[D3D12_RESOURCE_BARRIER {
        Type: D3D12_RESOURCE_BARRIER_TYPE_UAV,
        Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
        Anonymous: D3D12_RESOURCE_BARRIER_0 {
            UAV: MD::new(D3D12_RESOURCE_UAV_BARRIER { pResource: MD::new(None) }),
        },
    }]);
}
fn top(address: u64, n: usize) -> Inputs {
    Inputs {
        Type: D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_TOP_LEVEL,
        Flags: D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_PREFER_FAST_BUILD,
        NumDescs: n as u32,
        DescsLayout: D3D12_ELEMENTS_LAYOUT_ARRAY,
        Anonymous: Source { InstanceDescs: address },
    }
}
fn bottom(geo: &D3D12_RAYTRACING_GEOMETRY_DESC) -> Inputs {
    Inputs {
        Type: D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL,
        Flags: D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_PREFER_FAST_TRACE,
        NumDescs: 1,
        DescsLayout: D3D12_ELEMENTS_LAYOUT_ARRAY,
        Anonymous: Source { pGeometryDescs: geo },
    }
}
unsafe fn allocate(dev: &ID3D12Device5, inputs: Inputs, scratch: &mut u64) -> Result<Buffer> {
    let mut info = D3D12_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO::default();
    dev.GetRaytracingAccelerationStructurePrebuildInfo(&inputs, &mut info);
    *scratch = (*scratch).max(info.ScratchDataSizeInBytes);
    if info.ResultDataMaxSizeInBytes == 0 {
        return Err(windows::Win32::Foundation::E_FAIL.into());
    }
    buffer(dev, info.ResultDataMaxSizeInBytes, STRUCTURE_STATE)
}
unsafe fn build(cmd: &ID3D12GraphicsCommandList4, inputs: Inputs, dest: &Buffer, scratch: &Buffer) {
    cmd.BuildRaytracingAccelerationStructure(
        &D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC {
            DestAccelerationStructureData: dest.GetGPUVirtualAddress(),
            Inputs: inputs,
            SourceAccelerationStructureData: 0,
            ScratchAccelerationStructureData: scratch.GetGPUVirtualAddress(),
        },
        None,
    );
    sync(cmd);
}
// Read timestamps only after the ordinary command-slot fence has completed.
pub(super) struct Timer {
    queries: ID3D12QueryHeap,
    readback: Buffer,
    frequency: u64,
    written: Vec<bool>,
    pub(super) sample: Option<f32>,
    ms: f32,
}
impl Timer {
    pub(super) unsafe fn new(dev: &ID3D12Device5, commands: &Commands) -> Result<Self> {
        let n = commands.slots.len();
        let mut q = None;
        dev.CreateQueryHeap(
            &D3D12_QUERY_HEAP_DESC {
                Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                Count: n as u32 * 2,
                NodeMask: 0,
            },
            &mut q,
        )?;
        Ok(Self {
            queries: q.unwrap(),
            readback: buffer(dev, n as u64 * 16, D3D12_RESOURCE_STATE_COPY_DEST)?,
            frequency: commands.queue.GetTimestampFrequency()?.max(1),
            written: vec![false; n],
            sample: None,
            ms: 0.,
        })
    }
    pub(super) unsafe fn begin(&mut self, cmd: &ID3D12GraphicsCommandList, slot: usize) {
        if self.written[slot] {
            let mut addr = std::ptr::null_mut();
            let offset = slot * 16;
            if self
                .readback
                .Map(
                    0,
                    Some(&D3D12_RANGE {
                        Begin: offset,
                        End: offset + 16,
                    }),
                    Some(&mut addr),
                )
                .is_ok()
            {
                let pair = addr.cast::<u64>().add(slot * 2);
                let dt = (*pair.add(1)).saturating_sub(*pair);
                self.readback.Unmap(0, Some(&D3D12_RANGE::default()));
                let ms = (dt as f64 * 1000. / self.frequency as f64) as f32;
                self.sample=Some(ms);
                self.ms = if self.ms == 0. { ms } else { self.ms * 0.90 + ms * 0.10 };
            }
        }
        cmd.EndQuery(&self.queries, D3D12_QUERY_TYPE_TIMESTAMP, slot as u32 * 2);
    }
    pub(super) unsafe fn end(&mut self, cmd: &ID3D12GraphicsCommandList, slot: usize) {
        cmd.EndQuery(&self.queries, D3D12_QUERY_TYPE_TIMESTAMP, slot as u32 * 2 + 1);
        cmd.ResolveQueryData(
            &self.queries,
            D3D12_QUERY_TYPE_TIMESTAMP,
            slot as u32 * 2,
            2,
            &self.readback,
            slot as u64 * 16,
        );
        self.written[slot] = true;
    }
}
pub(super) struct Trace {
    timer: Option<Timer>,
    root: ID3D12RootSignature,
    pso: ID3D12PipelineState,
    heap: ID3D12DescriptorHeap,
    bottom: Vec<Buffer>,
    top: Buffer,
    scratch: Buffer,
    uploads: Vec<Buffer>,
    instances: Vec<D3D12_RAYTRACING_INSTANCE_DESC>,
    bound: bool,
}
impl Trace {
    pub(super) unsafe fn new(device: &ID3D12Device, commands: &mut Commands, mesh: &Geometry) -> Result<Self> {
        let dev: ID3D12Device5 = device.cast()?;
        let mut info = D3D12_FEATURE_DATA_D3D12_OPTIONS5::default();
        dev.CheckFeatureSupport(
            D3D12_FEATURE_D3D12_OPTIONS5,
            (&mut info as *mut D3D12_FEATURE_DATA_D3D12_OPTIONS5).cast(),
            std::mem::size_of_val(&info) as u32,
        )?;
        if info.RaytracingTier.0 < D3D12_RAYTRACING_TIER_1_1.0 {
            return Err(windows::Win32::Foundation::E_NOTIMPL.into());
        }
        let root: ID3D12RootSignature = dev.CreateRootSignature(0, include_bytes!(concat!(env!("OUT_DIR"), "/reef.root")))?;
        let shader = include_bytes!(concat!(env!("OUT_DIR"), "/reef.dxil"));
        let mut desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
            pRootSignature: MD::new(Some(root.clone())),
            CS: D3D12_SHADER_BYTECODE {
                pShaderBytecode: shader.as_ptr().cast(),
                BytecodeLength: shader.len(),
            },
            ..Default::default()
        };
        let result = dev.CreateComputePipelineState(&desc);
        MD::drop(&mut desc.pRootSignature);
        let pso = result?;
        let heap = dev.CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
            Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
            NumDescriptors: 3,
            Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
            NodeMask: 0,
        })?;
        let vb = upload(&dev, bytemuck::cast_slice(&mesh.positions))?;
        let ib = upload(&dev, bytemuck::cast_slice(&mesh.indices))?;
        let mut geometries = Vec::new();
        let mut bases = Vec::new();
        let mut bytes = 0;
        for &(v, n, i, count) in &mesh.meshes {
            let tris = D3D12_RAYTRACING_GEOMETRY_TRIANGLES_DESC {
                Transform3x4: 0,
                IndexFormat: DXGI_FORMAT_R32_UINT,
                VertexFormat: DXGI_FORMAT_R32G32B32_FLOAT,
                IndexCount: count as u32,
                VertexCount: n as u32,
                IndexBuffer: ib.GetGPUVirtualAddress() + 4 * i as u64,
                VertexBuffer: D3D12_GPU_VIRTUAL_ADDRESS_AND_STRIDE {
                    StartAddress: vb.GetGPUVirtualAddress() + 12 * v as u64,
                    StrideInBytes: 12,
                },
            };
            let geo = D3D12_RAYTRACING_GEOMETRY_DESC {
                Type: D3D12_RAYTRACING_GEOMETRY_TYPE_TRIANGLES,
                Flags: D3D12_RAYTRACING_GEOMETRY_FLAG_OPAQUE,
                Anonymous: D3D12_RAYTRACING_GEOMETRY_DESC_0 { Triangles: tris },
            };
            bases.push(allocate(&dev, bottom(&geo), &mut bytes)?);
            geometries.push(geo);
        }
        let mut uploads = Vec::new();
        for _ in &commands.slots {
            uploads.push(buffer(&dev, (MAX_INSTANCES * 64) as u64, D3D12_RESOURCE_STATE_GENERIC_READ)?);
        }
        // The static build covers all five reefs and needs a much larger
        // working buffer than subsequent updates of the instance list.
        let mut live_bytes=0;
        let top = allocate(&dev, top(uploads[0].GetGPUVirtualAddress(), MAX_INSTANCES), &mut live_bytes)?;
        let scratch = buffer(&dev, bytes, WRITE)?;
        commands.record(|cmd| -> Result<()> {
            let cmd: ID3D12GraphicsCommandList4 = cmd.cast()?;
            for (geo, base) in geometries.iter().zip(bases.iter()) {
                build(&cmd, bottom(geo), base, &scratch);
            }
            Ok(())
        })??;
        // One startup fence keeps the temporary upload buffers alive through the BLAS builds.
        commands.flush()?;
        drop(scratch);
        let scratch=buffer(&dev,live_bytes,WRITE)?;
        eprintln!("DXR build scratch {:.1} MiB, retained {:.2} MiB",bytes as f64/1048576.,live_bytes as f64/1048576.);
        eprintln!(
            "DXR 1.1 ready: {} triangle meshes, {} triangles",
            bases.len(),
            mesh.indices.len() / 3
        );
        Ok(Self {
            timer: Timer::new(&dev, commands).ok(),
            root,
            pso,
            heap,
            bottom: bases,
            top,
            scratch,
            uploads,
            instances: Vec::new(),
            bound: false,
        })
    }
    pub(super) fn time_ms(&self) -> f32 {
        self.timer.as_ref().map_or(0., |v| v.ms)
    }
    pub(super) fn invalidate(&mut self) {
        self.bound = false;
    }
    unsafe fn bind(&self, device: &ID3D12Device, scene: &Buffer, depth: &Buffer, out: &Buffer) {
        let mut handle = self.heap.GetCPUDescriptorHandleForHeapStart();
        let stride = device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV) as usize;
        for (tex, fmt) in [(scene, DXGI_FORMAT_R8G8B8A8_UNORM), (depth, DXGI_FORMAT_R32_FLOAT)] {
            let desc = D3D12_SHADER_RESOURCE_VIEW_DESC {
                Format: fmt,
                ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
                Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                    Texture2D: D3D12_TEX2D_SRV {
                        MipLevels: 1,
                        ..Default::default()
                    },
                },
            };
            device.CreateShaderResourceView(tex, Some(&desc), handle);
            handle.ptr += stride;
        }
        let uav = D3D12_UNORDERED_ACCESS_VIEW_DESC {
            Format: DXGI_FORMAT_R8G8B8A8_UNORM,
            ViewDimension: D3D12_UAV_DIMENSION_TEXTURE2D,
            ..Default::default()
        };
        device.CreateUnorderedAccessView(out, None, Some(&uav), handle);
    }
    pub(super) unsafe fn draw(
        &mut self,
        device: &ID3D12Device,
        commands: &mut Commands,
        im: &Images,
        frame: &Frame<'_>,
        t: Tune,
    ) -> Result<()> {
        let src = resource(&im.color);
        let depth = resource(&im.depth);
        let dst = resource(&im.lit);
        if !self.bound {
            self.bind(device, &src, &depth, &dst);
            self.bound = true;
        }
        let g = &frame.globals;
        let identity = [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0.];
        self.instances.clear();
        let mut add = |index: usize, material:u32, transform: [f32; 12]| {
            if self.instances.len() < MAX_INSTANCES {
                self.instances.push(D3D12_RAYTRACING_INSTANCE_DESC {
                    Transform: transform,
                    _bitfield1: 0xff000000 | material,
                    _bitfield2: 0,
                    AccelerationStructure: self.bottom[index].GetGPUVirtualAddress(),
                });
            }
        };
        add(BED, 0, identity);
        if g.ocean[0] != 3. {
            let mut berth = identity;
            [berth[3], berth[7], berth[11]] = [g.berth[0], g.berth[1], g.berth[2]];
            add(WRECK, 0, berth);
        }
        if g.cam_up[3] > 0. {
            add(GARDEN, 1, identity);
        }
        for (i, list) in frame.fish.iter().enumerate() {
            for f in list {
                // The camera can pass through a school. Respect the near-lens
                // fade in fish.wgsl so invisible fish cannot eclipse the cove.
                let axis = glam::vec3(f.m0[0], f.m1[0], f.m2[0]);
                let to_eye = glam::Vec3::from_slice(&g.cam_pos) - glam::vec3(f.m0[3], f.m1[3], f.m2[3]);
                let t = (to_eye.dot(axis) / axis.length_squared().max(0.0001)).clamp(-0.49, 0.49);
                if (to_eye - axis*t).length() > 0.17 + 0.23 * axis.length() {
                    add(FIRST_FISH + i, (i+2) as u32, bytemuck::cast([f.m0, f.m1, f.m2]));
                }
            }
        }
        let mut params = [[0f32; 4]; 13];
        params[..4].copy_from_slice(&g.inv_view_proj);
        params[4..8].copy_from_slice(&g.view_proj);
        params[8] = g.cam_pos;
        params[9] = g.sun_dir;
        params[10] = g.sun_col;
        params[11] = [t.factor(RT_SHADOW), t.factor(RT_AO), t.factor(RT_REFLECT), t.0[RT_SAMPLES] as f32];
        params[12] = [g.amb_up[3], g.absorb[1], t.factor(RT_ROUGH) * 0.35, 2.5];
        self.dispatch(commands,&src,&depth,&dst,params,im.color.width(),im.color.height())
    }
    pub(super) unsafe fn island(&mut self,device:&ID3D12Device,commands:&mut Commands,color:&Texture,depth:&Texture,out:&Texture,params:[[f32;4];13])->Result<()>{
        let (src,z,dst)=(resource(color),resource(depth),resource(out));
        if !self.bound{
            self.bind(device,&src,&z,&dst);self.bound=true;
        }
        self.instances.clear();
        self.instances.push(D3D12_RAYTRACING_INSTANCE_DESC {
            Transform:[1.,0.,0.,0.,0.,1.,0.,0.,0.,0.,1.,0.],
            _bitfield1:0xff000000,_bitfield2:0,
            AccelerationStructure:self.bottom[0].GetGPUVirtualAddress(),
        });
        self.dispatch(commands,&src,&z,&dst,params,color.width(),color.height())
    }
    unsafe fn dispatch(&mut self,commands:&mut Commands,src:&Buffer,depth:&Buffer,dst:&Buffer,params:[[f32;4];13],w:u32,h:u32)->Result<()>{
        let slot = commands.next as usize % commands.slots.len();
        let upload = &self.uploads[slot];
        // Reuse only the upload range whose fence record() has waited on.
        commands.record(|cmd| -> Result<()> {
            let cmd: ID3D12GraphicsCommandList4 = cmd.cast()?;
            // The SDK instance descriptor is 12 floats, two packed u32s and one GPU VA, no padding.
            const _: () = assert!(std::mem::size_of::<D3D12_RAYTRACING_INSTANCE_DESC>() == 64);
            fill(
                upload,
                std::slice::from_raw_parts(self.instances.as_ptr().cast(), self.instances.len() * 64),
            )?;
            if let Some(timer) = &mut self.timer {
                timer.begin(&cmd, slot);
            }
            sync(&cmd);
            build(
                &cmd,
                top(upload.GetGPUVirtualAddress(), self.instances.len()),
                &self.top,
                &self.scratch,
            );
            barrier(&cmd, &src, RT, READ);
            barrier(&cmd, &depth, RT, READ);
            barrier(&cmd, &dst, RT, WRITE);
            cmd.SetPipelineState(&self.pso);
            cmd.SetComputeRootSignature(&self.root);
            cmd.SetDescriptorHeaps(&[Some(self.heap.clone())]);
            cmd.SetComputeRoot32BitConstants(0, 52, params.as_ptr().cast(), 0);
            cmd.SetComputeRootShaderResourceView(1, self.top.GetGPUVirtualAddress());
            cmd.SetComputeRootDescriptorTable(2, self.heap.GetGPUDescriptorHandleForHeapStart());
            cmd.Dispatch(w.div_ceil(8), h.div_ceil(8), 1);
            barrier(&cmd, &dst, WRITE, RT);
            barrier(&cmd, &src, READ, RT);
            barrier(&cmd, &depth, READ, RT);
            if let Some(timer) = &mut self.timer {
                timer.end(&cmd, slot);
            }
            Ok(())
        })?
    }
}
