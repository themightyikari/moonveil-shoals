use super::*;

enum Section {
    Pieces,
    Snaps,
    Terrain,
    Other,
}

fn number(s: &str) -> Parsed<f32> {
    s.trim()
        .replace(',', ".")
        .parse::<f32>()
        .ok()
        .filter(|v| v.is_finite())
        .ok_or_else(|| "Expected a finite decimal".into())
}

fn xyz(s: &[&str]) -> Parsed<[f32; 3]> {
    Ok([number(s[0])?, number(s[1])?, number(s[2])?])
}

fn piece(line: &str, vbuild: bool, assembly: &mut Assembly) -> Parsed<()> {
    let fields: Vec<_> = if vbuild {
        line.split_whitespace().take(11).collect()
    } else {
        line.split(';').take(16).collect()
    };
    let (category, p, q, scale) = match (vbuild, fields.len()) {
        (true, 8..=10) => ("Building", &fields[5..8], &fields[1..5], [1.; 3]),
        (false, 9 | 10 | 13..=15) => (
            fields[1],
            &fields[2..5],
            &fields[5..9],
            if fields.len() >= 13 && !fields[10..13].iter().all(|s| s.is_empty()) {
                xyz(&fields[10..])?
            } else {
                [1.; 3]
            },
        ),
        _ => return Err("Unexpected piece field count".into()),
    };
    let name = fields[0].trim().trim_end_matches("(Clone)").trim();
    if name.is_empty() || name.len() > 512 || category.len() > 512 {
        return Err("Missing or oversized prefab or category".into());
    }
    let quaternion = [number(q[0])?, number(q[1])?, number(q[2])?, number(q[3])?];
    // Preserve the optional placement rule without choosing an alternative
    // or evaluating the mod's embedded object data.
    let mut item = json!({"prefab":name,"category":category});
    let extra = if vbuild { 8 } else { 13 };
    if fields.get(extra).is_some_and(|s| !s.is_empty()) {
        item["has_object_data"] = json!(true);
    }
    if let Some(rule) = fields.get(extra + 1).filter(|s| !s.is_empty()) {
        let (chance, group) = rule.split_once('_').unwrap_or((rule, ""));
        let chance = number(chance)?;
        if !(0.0..=1.0).contains(&chance) || group.len() > 512 {
            return Err("Invalid placement chance or group".into());
        }
        item["chance"] = json!(chance);
        if !group.is_empty() {
            item["group"] = json!(group);
        }
    }
    assembly.push(item, xyz(p)?, quaternion, scale)
}

pub(super) fn parse(bytes: &[u8], vbuild: bool, assembly: &mut Assembly) -> Parsed<Value> {
    let text = std::str::from_utf8(bytes).map_err(|_| "Blueprint must use UTF-8")?;

    let mut snaps = Vec::new();
    let mut terrain = 0;
    let mut section = Section::Pieces;
    let mut title = None;
    let mut skipped = 0;
    for (i, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if line.len() > 65536 {
            return Err(format!("Line {} exceeds 64 KiB", i + 1));
        }
        if line.starts_with('#') {
            match line {
                "#Pieces" => section = Section::Pieces,
                "#SnapPoints" => section = Section::Snaps,
                "#Terrain" => section = Section::Terrain,
                _ if line.starts_with("#Name:") => title = Some(line[6..].trim()),
                _ if ["#Creator:", "#Description:", "#Category:"]
                    .iter()
                    .any(|s| line.starts_with(s)) => {}
                _ => section = Section::Other,
            }
            continue;
        }
        match section {
            Section::Pieces => piece(line, vbuild, assembly),
            Section::Snaps => {
                let parts: Vec<_> = line.split(';').take(4).collect();
                if parts.len() != 3 || snaps.len() >= MAX_PIECES {
                    return Err(format!("Invalid or excess snap point at line {}", i + 1));
                }
                xyz(&parts).map(|p| snaps.push(p))
            }
            Section::Terrain => {
                terrain += 1;
                Ok(())
            }
            Section::Other => {
                skipped += 1;
                Ok(())
            }
        }
        .map_err(|e| format!("Line {}: {e}", i + 1))?;
    }
    if assembly.count == 0 {
        return Err("No pieces found".into());
    }
    Ok(
        json!({"space":"local","name":title,"snap_points":snaps,"terrain_rows_skipped":terrain,"other_rows_skipped":skipped}),
    )
}
