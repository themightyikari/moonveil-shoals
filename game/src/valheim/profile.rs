use super::*;
use sha2::{Digest, Sha512};

pub(super) fn metadata(file: &mut Input, chunked: bool) -> Parsed<Value> {
    let mut r = Input(file.blob()?);
    file.finished()?;
    let version = r.i32()?;
    if !(if chunked { 40..=42 } else { 26..=39 }).contains(&version) {
        return Err(format!("Unsupported world metadata version {version}"));
    }
    let name = r.string()?;
    let seed = r.string()?;
    let seed_number = r.i32()?;
    let uid = r.i64()?;
    let generator = r.i32()?;
    let needs_db = if version >= 30 { Some(r.flag()?) } else { None };
    let keys = if version >= 32 { r.count(100_000)? } else { 0 };
    for _ in 0..keys {
        r.string()?;
    }
    let players = if version >= 41 { r.count(100_000)? } else { 0 };
    for _ in 0..players * 4 {
        r.string()?;
    }
    r.finished()?;
    Ok(
        json!({"version":version,"name":name,"seed":seed,"seed_number":seed_number,"world_uid":uid.to_string(),"generator":generator,"needs_db":needs_db,"starting_keys":keys,"history_records":players}),
    )
}

fn skip_maps(r: &mut Input, maps: usize) -> Parsed<()> {
    for _ in 0..maps {
        for _ in 0..r.count(100_000)? {
            r.string()?;
            r.take(4)?;
        }
    }
    Ok(())
}

fn point(r: &mut Input) -> Parsed<Option<[f32; 3]>> {
    let present = r.flag()?;
    let point = r.xyz()?;
    Ok(present.then_some(point))
}

pub(super) fn character(file: &mut Input) -> Parsed<Value> {
    let payload = file.blob()?;
    let digest = file.blob()?;
    file.finished()?;
    if digest != &Sha512::digest(payload)[..] {
        return Err("Character SHA-512 mismatch".into());
    }
    let mut r = Input(payload);
    let version = r.i32()?;
    if !(36..=47).contains(&version) {
        return Err(format!("Unsupported character profile version {version}"));
    }
    let tiered = version == 44 || version >= 46;
    let stats = if version >= 38 { r.count(4096)? } else { 4 };
    let tiers = if tiered { r.count(64)? } else { 1 };
    for _ in 0..tiers {
        r.take(stats * 4)?;
        if tiered {
            skip_maps(&mut r, 3)?;
            let enemy_maps = r.count(256)?;
            skip_maps(&mut r, enemy_maps + 5)?;
        }
    }
    if version >= 40 {
        r.flag()?;
    }
    let mut worlds = Vec::new();
    for _ in 0..r.count(4096)? {
        let uid = r.i64()?;
        let spawn = point(&mut r)?;
        let logout = point(&mut r)?;
        let death = point(&mut r)?;
        let home = r.xyz()?;
        let map_bytes = if r.flag()? { r.blob()?.len() } else { 0 };
        worlds.push(json!({"world_uid":uid.to_string(),"spawn":spawn,"logout":logout,"death":death,"home":home,"map_bytes":map_bytes}));
    }
    let name = r.string()?;
    r.i64()?; // Character ID.
    r.string()?; // Starting seed.
    if version >= 38 {
        r.flag()?;
        r.i64()?;
        if !tiered {
            skip_maps(&mut r, if version >= 42 { 6 } else { 3 })?;
        }
    }
    let player = if r.flag()? {
        let data = r.blob()?;
        Some(json!({"bytes":data.len(),"version":Input(data).i32()?}))
    } else {
        None
    };
    r.finished()?;
    Ok(
        json!({"version":version,"name":name,"sha512_valid":true,"worlds":worlds,"player_data":player}),
    )
}
