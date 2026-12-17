use super::*;
use glam::{EulerRot, Quat};
use std::collections::{HashMap, HashSet};

const MAX_OBJECTS: usize = 10_000_000;

// Prefab hashes are authoritative. This partial dictionary is only a convenience
// for common building pieces. Unknown and modded prefabs keep their hashes.
const PREFABS: &str = "
wood_floor wood_floor_1x1 woodwall woodwall_half woodwall_quarter wood_wall_half
wood_wall_roof wood_wall_roof_45 wood_wall_roof_top wood_wall_roof_top_45
wood_door wood_gate wood_stair wood_stepladder wood_pole wood_pole2 wood_beam
wood_beam_1 wood_beam_26 wood_beam_45 wood_pole_log wood_pole_log_4 wood_log
wood_log_4 wood_log_26 wood_log_45 wood_roof wood_roof_45 wood_roof_icorner
wood_roof_icorner_45 wood_roof_ocorner wood_roof_ocorner_45 wood_roof_top
wood_roof_top_45 wood_fence wood_window wood_ladder woodwall_log woodwall_log_4
stone_wall_1x1 stone_wall_2x1 stone_wall_4x2 stone_floor_2x2 stone_stair
stone_pillar stone_arch stone_floor woodiron_beam woodiron_pole iron_gate
darkwood_gate darkwood_pole darkwood_pole4 darkwood_beam darkwood_beam4
piece_workbench piece_stonecutter forge piece_chest_wood piece_chest_private
piece_chest piece_bed bed piece_groundtorch piece_walltorch piece_table
piece_chair piece_portal portal_wood portal_stone fire_pit hearth bonfire
piece_cartographytable piece_oven piece_cookingstation piece_smelter smelter
charcoal_kiln windmill piece_brazier piece_banner01 piece_sign sign itemstand
itemstandh piece_beehive piece_spinningwheel piece_artisanstation";

fn hash(name: &str) -> i32 {
    let mut h = [5381_i32; 2];
    for (i, ch) in name.encode_utf16().enumerate() {
        h[i % 2] = h[i % 2].wrapping_mul(33) ^ i32::from(ch);
    }
    h[0].wrapping_add(h[1].wrapping_mul(1566083941))
}

struct Objects {
    names: HashMap<i32, &'static str>,
    count: usize,
    assembly: Assembly,
}

impl Objects {
    fn new() -> Self {
        Self {
            names: PREFABS.split_whitespace().map(|s| (hash(s), s)).collect(),
            count: 0,
            assembly: Assembly::default(),
        }
    }

    fn records(&mut self, r: &mut Input, v: i32, count: usize) -> Parsed<()> {
        if self.count + count > MAX_OBJECTS {
            return Err("Too many world objects".into());
        }
        for _ in 0..count {
            let obj = if v < 31 { legacy(r, v) } else { inline(r, v) }
                .map_err(|e| format!("Object {}: {e}", self.count))?;
            if obj.creator {
                let mut piece = json!({"object_index":self.count,"prefab_hash":obj.prefab,"prefab":self.names.get(&obj.prefab)});
                if let Some(angles) = obj.angles {
                    piece["euler_xyz_deg"] = json!(angles);
                }
                self.assembly.push(piece, obj.pos, obj.q, obj.scale)?;
            }
            self.count += 1;
        }
        Ok(())
    }
}

struct Object {
    prefab: i32,
    pos: [f32; 3],
    q: [f32; 4],
    angles: Option<[f32; 3]>,
    creator: bool,
    scale: [f32; 3],
}

fn legacy(r: &mut Input, v: i32) -> Parsed<Object> {
    r.take(12)?; // ZDO ID
    let mut data = Input(r.blob()?);
    data.take(31)?; // revisions, persistence, owner, creation time, PGW, type, distance
    let prefab = data.i32()?;
    data.take(8)?; // sector
    let pos = data.xyz()?;
    let q = [
        data.number()?,
        data.number()?,
        data.number()?,
        data.number()?,
    ];
    let mut obj = Object {
        prefab,
        pos,
        q,
        angles: None,
        creator: false,
        scale: [1.; 3],
    };
    properties(&mut data, v, if v == 26 { 0x7e } else { 0xfe }, &mut obj)?;
    data.finished()?;
    Ok(obj)
}

fn packed_angles(r: &mut Input) -> Parsed<[f32; 3]> {
    let a = u32::from(r.u16()?);
    if a & 0x8000 != 0 {
        return Ok([0., (a & 0x7fff) as f32 * 0.5, 0.]);
    }
    let packed = (a << 16) | u32::from(r.u16()?);
    Ok([0, 10, 20].map(|shift| ((packed >> shift) & 1023) as f32 * 0.5))
}

fn inline(r: &mut Input, v: i32) -> Parsed<Object> {
    let flags = r.u16()?;
    if flags & 0xc000 != 0 || (v < 40 && flags & 0x2000 != 0) {
        return Err("Invalid object flags".into());
    }
    if v < 40 {
        r.take(4)?;
    }
    let pos = if flags & 0x2000 != 0 {
        [r.u16()? as i16 as f32, 0., r.u16()? as i16 as f32]
    } else {
        r.xyz()?
    };
    let prefab = r.i32()?;
    let angles = if flags & 0x1000 == 0 {
        [0.; 3]
    } else if v >= 40 {
        packed_angles(r)?
    } else {
        r.xyz()?
    };
    if flags & 1 != 0 {
        r.take(5)?;
    }
    // Unity Euler angles apply Z, then X, then Y.
    let [x, y, z] = angles.map(f32::to_radians);
    let q = Quat::from_euler(EulerRot::YXZ, y, x, z).to_array();
    let mut obj = Object {
        prefab,
        pos,
        q,
        angles: Some(angles),
        creator: false,
        scale: [1.; 3],
    };
    properties(r, v, flags, &mut obj)?;
    Ok(obj)
}

fn properties(r: &mut Input, v: i32, flags: u16, obj: &mut Object) -> Parsed<()> {
    for flag in [2, 4, 8, 16, 32, 64, 128] {
        if flags & flag == 0 {
            continue;
        }
        let first = usize::from(r.u8()?);
        let count = if v < 31 && first >= 128 {
            // BinaryWriter.Write(char) encoded this count as UTF-8.
            let n = match first {
                194..=223 => 2,
                224..=239 => 3,
                _ => return Err("Invalid legacy property count".into()),
            };
            let mut encoded = [first as u8; 3];
            encoded[1..n].copy_from_slice(r.take(n - 1)?);
            std::str::from_utf8(&encoded[..n])
                .ok()
                .and_then(|s| s.chars().next())
                .ok_or("Malformed legacy count")? as usize
        } else if v >= 33 && first >= 128 {
            ((first & 127) << 8) | usize::from(r.u8()?)
        } else {
            first
        };
        for _ in 0..count {
            let key = r.i32()?;
            match flag {
                2 if key == hash("scaleScalar") => obj.scale = [r.number()?; 3],
                4 if key == hash("scale") => obj.scale = r.xyz()?,
                32 if key == hash("creator") => obj.creator = r.i64()? != 0,
                2 | 16 => {
                    r.take(4)?;
                }
                4 => {
                    r.take(12)?;
                }
                8 => {
                    r.take(16)?;
                }
                32 => {
                    r.take(8)?;
                }
                64 => {
                    r.string()?;
                }
                128 => {
                    r.blob()?;
                }
                _ => unreachable!(),
            }
        }
    }
    Ok(())
}

fn zones(r: &mut Input, compact: bool) -> Parsed<Value> {
    let zones = r.count(1_000_000)?;
    r.take(zones * if compact { 4 } else { 8 })?;
    if !compact {
        r.i32()?;
    }
    let location_version = r.i32()?;
    let keys = r.count(100_000)?;
    for _ in 0..keys {
        r.string()?;
    }
    r.flag()?;
    let locations = r.count(1_000_000)?;
    let mut placed = 0;
    for _ in 0..locations {
        if compact {
            r.i32()?;
        } else {
            r.string()?;
        }
        r.take(12)?;
        if r.flag()? {
            placed += 1;
        }
    }
    Ok(
        json!({"generated_zones":zones,"location_version":location_version,"locations":locations,"placed_locations":placed,"global_keys":keys}),
    )
}

fn db(r: &mut Input, compact: bool, objects: &mut Objects) -> Parsed<Value> {
    let v = r.i32()?;
    if !(if compact { 40..=42 } else { 26..=39 }).contains(&v) {
        return Err(format!("Unsupported database version {v}"));
    }
    let seconds = f64::from_le_bytes(r.array()?);
    if !seconds.is_finite() {
        return Err("Non-finite elapsed time".into());
    }
    let mut result = if compact {
        let mut gzip = flate2::bufread::GzDecoder::new(r.blob()?);
        let mut buffer = Vec::new();
        let limit = 64 * MIB;
        gzip.by_ref()
            .take(limit as u64 + 1)
            .read_to_end(&mut buffer)
            .map_err(|e| format!("Invalid zone data: {e}"))?;
        if buffer.len() > limit || !gzip.into_inner().is_empty() {
            return Err("Excess zone data".into());
        }
        let mut data = Input(&buffer);
        let report = zones(&mut data, true)?;
        data.finished()?;
        report
    } else {
        r.take(12)?; // session / next UID
        let count = r.count(MAX_OBJECTS)?;
        objects.records(r, v, count)?;
        if v < 31 {
            let dead = r.count(MAX_OBJECTS)?;
            r.take(dead * 20)?;
        }
        zones(r, false)?
    };
    r.take(4)?; // random event timer
    r.string()?;
    r.take(16)?; // event time and position
    if v >= 35 && !r.0.is_empty() {
        r.blob()?;
    }
    r.finished()?;
    result["version"] = json!(v);
    result["elapsed_seconds"] = json!(seconds);
    Ok(result)
}

fn version(r: &mut Input) -> Parsed<i32> {
    let v = i32::from(r.u16()?);
    if !(40..=42).contains(&v) {
        return Err(format!("Unsupported chunk version {v}"));
    }
    Ok(v)
}

fn chunk(r: &mut Input, objects: &mut Objects, expected: Option<usize>) -> Parsed<i32> {
    let v = version(r)?;
    let count = r.count(MAX_OBJECTS)?;
    if expected.is_some_and(|n| n != count) {
        return Err("Chunk object count mismatch".into());
    }
    objects.records(r, v, count)?;
    r.finished()?;
    Ok(v)
}

fn chunks(r: &mut Input, objects: &mut Objects, path: &Path) -> Parsed<Value> {
    let v = version(r)?;
    let total = r.count(MAX_OBJECTS)?;
    let n = r.count(4096)?;
    let mut remaining = 512 * MIB;
    let mut visited = HashSet::new();
    for _ in 0..n {
        let x = r.u8()?;
        let y = r.u8()?;
        let size = r.u8()?;
        let revision = r.i32()? as u32;
        let expected = r.count(MAX_OBJECTS)?;
        if x >= 64 || y >= 64 || size > 3 || !visited.insert((x, y, size)) {
            return Err("Invalid or duplicate chunk".into());
        }
        let name = format!("{y:02x}_{x:02x}__{size}_{revision}.chunk");
        let sibling = path.with_file_name(&name);
        if sibling.is_symlink() {
            return Err(format!("Refusing linked chunk {name}"));
        }
        let data = read(&sibling, remaining.min(64 * MIB)).map_err(|e| format!("{name}: {e}"))?;
        remaining -= data.len();
        chunk(&mut Input(&data), objects, Some(expected)).map_err(|e| format!("{name}: {e}"))?;
    }
    r.finished()?;
    if objects.count != total {
        return Err("Total object count mismatch".into());
    }
    Ok(json!({"version":v,"chunks":n}))
}

pub(super) fn parse(
    r: &mut Input,
    ext: &str,
    path: &Path,
    assembly: &mut Assembly,
) -> Parsed<Value> {
    let mut objects = Objects::new();
    let mut result = match ext {
        "db2" => return db(r, true, &mut objects),
        "db" => db(r, false, &mut objects)?,
        "chunk" => json!({"version":chunk(r,&mut objects,None)?}),
        "chunks" => chunks(r, &mut objects, path)?,
        _ => return Err("Unsupported world type".into()),
    };
    result["object_count"] = json!(objects.count);
    result["space"] = json!("world");
    result["selection"] = json!("nonzero creator property");
    *assembly = objects.assembly;
    Ok(result)
}
