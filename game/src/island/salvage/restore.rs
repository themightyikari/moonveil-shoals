//! Keep the existing terrain and collision data when the tide brings a
//! resident back. A saved vertex span belongs to a single tile upload. A
//! replacement upload gets a fresh copy of the plant or animal automatically.
use super::*;
use crate::island::Vertex;
use wgpu::{Buffer, BufferUsages, CommandEncoder, Device, Queue};

fn sync(
    tile: &mut Tile,
    ledger: &BTreeMap<u64, Option<Drop>>,
    alerts: &BTreeMap<u64, hunt::Alert>,
    vb: &Buffer,
    device: &Device,
    encoder: &mut Option<CommandEncoder>,
) {
    let stride = std::mem::size_of::<Vertex>() as u64;
    for site in &tile.sites {
        let cut = match site.kind {
            Kind::Reef(..) => crate::island::quarry::retired(site.id),
            Kind::Walker { .. } if alerts.get(&site.id).is_some_and(hunt::Alert::folding) => false,
            _ => ledger.contains_key(&site.id),
        };
        for span in [&site.body, &site.food] {
            if span.is_empty() || cut == tile.hidden.contains_key(&span.start) {
                continue;
            }
            let offset = span.start as u64 * stride;
            let bytes = span.len() as u64 * stride;
            let cmd = encoder.get_or_insert_with(|| {
                device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("Reef harvest"),
                })
            });
            if cut {
                let keep = device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("Reef regrowth"),
                    size: bytes,
                    usage: BufferUsages::COPY_SRC | BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                cmd.copy_buffer_to_buffer(vb, offset, &keep, 0, bytes);
                cmd.clear_buffer(vb, offset, Some(bytes));
                tile.hidden.insert(span.start, keep);
            } else if let Some(keep) = tile.hidden.remove(&span.start) {
                cmd.copy_buffer_to_buffer(&keep, 0, vb, offset, bytes);
            }
        }
    }
}

pub(in crate::island) fn resident_flush(d: &Device, q: &Queue, vb: &Buffer) {
    BOOK.with_borrow_mut(|b| {
        if !b.dirty.remove(&RESIDENT) {
            return;
        }
        if let Some(tile) = b.tiles.get_mut(&RESIDENT) {
            let mut cmd = None;
            sync(tile, &b.ledger, &b.alerts, vb, d, &mut cmd);
            if let Some(cmd) = cmd {
                q.submit([cmd.finish()]);
            }
        }
    })
}

pub(in crate::island) fn flush<'a>(
    d: &Device,
    q: &Queue,
    buffer: impl Fn(usize) -> Option<&'a Buffer>,
) {
    BOOK.with_borrow_mut(|b| {
        let mut cmd = None;
        for k in std::mem::take(&mut b.dirty) {
            if k == RESIDENT {
                continue;
            }
            if let (Some(tile), Some(vb)) = (b.tiles.get_mut(&k), buffer(k)) {
                sync(tile, &b.ledger, &b.alerts, vb, d, &mut cmd);
            }
        }
        if let Some(cmd) = cmd {
            q.submit([cmd.finish()]);
        }
    })
}
