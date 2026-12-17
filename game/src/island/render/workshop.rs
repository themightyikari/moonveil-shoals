//! Update the parts of the scene touched by the player. Static structures
//! cast shadows. A pending placement is deliberately absent from that pass.
use super::*;
impl Render {
    pub(in crate::island) fn sync_site(&mut self, rebuild: bool) {
        let d = &self.gpu.device;
        let q = &self.gpu.queue;
        let mut changed = rebuild;
        for (first, row) in terrain::digging::drain() {
            if !row.is_empty() {
                q.write_buffer(
                    &self.objects[0].vb,
                    first as u64 * std::mem::size_of::<Vertex>() as u64,
                    bytemuck::cast_slice(&row),
                );
                changed = true;
            }
        }
        if world::active().generator >= 7
            && self.objects.len() >= 2
            && logging::flush(d, q, &self.objects[1].vb, &mut self.blocks)
        {
            changed = true;
        }
        if rebuild {
            let mut m = Mesh::default();
            construction::draw(&mut m);
            self.buildings = (!m.idx.is_empty()).then(|| Draw::new(d, &m.vtx, &m.idx));
        }
        if changed && self.objects.len() >= 2 {
            logging::soil(d, q, &self.objects[1].vb);
        }
        if changed {
            self.cover = Default::default();
            self.shadow_day = -1.;
            self.history_reset();
        }
    }
    pub(in crate::island) fn placement_mesh(&mut self, m: &Mesh) {
        std::mem::swap(&mut self.phantom, &mut self.tools);
        self.tool_mesh(m);
        std::mem::swap(&mut self.phantom, &mut self.tools);
    }
    pub(in crate::island) fn tool_mesh(&mut self, m: &Mesh) {
        if m.idx.is_empty() {
            self.tools = None;
            return;
        }
        let v = bytemuck::cast_slice(&m.vtx);
        let i = bytemuck::cast_slice(&m.idx);
        if self
            .tools
            .as_ref()
            .is_none_or(|b| b.vb.size() < v.len() as u64 || b.ib.size() < i.len() as u64)
        {
            let alloc = |size: usize, usage| {
                self.gpu.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("Workshop preview"),
                    size: size.next_power_of_two().max(4096) as u64,
                    usage: usage | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                })
            };
            self.tools = Some(Draw {
                vb: alloc(v.len(), wgpu::BufferUsages::VERTEX),
                ib: alloc(i.len(), wgpu::BufferUsages::INDEX),
                batches: vec![],
                count: 0,
            });
        }
        let draw = self.tools.as_mut().unwrap();
        draw.count = m.idx.len() as u32;
        self.gpu.queue.write_buffer(&draw.vb, 0, v);
        self.gpu.queue.write_buffer(&draw.ib, 0, i);
    }
}
