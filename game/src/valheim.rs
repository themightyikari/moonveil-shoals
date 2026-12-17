//! Read-only inspection of user-supplied structures, worlds and profiles.
//! Keep the source transform in its own coordinate system. Never load mod code.
use serde_json::{json, Value};
use std::{fs::File, io::Read, path::Path};

mod blueprint;
mod profile;
#[cfg(test)]
mod tests;
mod world;

type Parsed<T> = Result<T, String>;
const MIB: usize = 1024 * 1024;
const MAX_PIECES: usize = 400_000;

pub fn cli() -> Option<Parsed<String>> {
    let mut args = std::env::args_os().skip(1);
    args.find(|arg| arg == "--valheim-read")?;
    Some(match args.next() {
        Some(file) if file != "--valheim-output" => inspect(Path::new(&file)),
        _ => Err("Expected --valheim-read <file> [--valheim-output <new.json>]".into()),
    })
}

fn read(path: &Path, max: usize) -> Parsed<Vec<u8>> {
    let f = File::open(path).map_err(|e| format!("Cannot open input file: {e}"))?;
    let meta = f.metadata().map_err(|e| e.to_string())?;
    if !meta.is_file() || meta.len() > max as u64 {
        return Err(format!(
            "Expected a regular file no larger than {max} bytes"
        ));
    }
    let mut bytes = Vec::with_capacity(meta.len() as usize);
    f.take(max as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if meta.len() != bytes.len() as u64 {
        return Err("Input changed in size while reading".into());
    }
    Ok(bytes)
}

fn inspect(path: &Path) -> Parsed<String> {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let limit = match ext.as_str() {
        "db" => 512,
        "chunk" | "db2" | "fch" => 64,
        "blueprint" | "vbuild" => 16,
        "chunks" | "fwl" | "fwl2" => 4,
        _ => {
            return Err(
                "Expected .blueprint, .vbuild, .db, .fwl, .fch, .chunk, .chunks, .db2 or .fwl2"
                    .into(),
            )
        }
    };
    let bytes = read(path, limit * MIB)?;
    let mut input = Input(&bytes);
    let mut assembly = Assembly::default();
    let mut result = match ext.as_str() {
        "blueprint" | "vbuild" => blueprint::parse(&bytes, ext == "vbuild", &mut assembly)?,
        "fch" => profile::character(&mut input)?,
        "fwl" | "fwl2" => profile::metadata(&mut input, ext == "fwl2")?,
        _ => world::parse(&mut input, &ext, path, &mut assembly)?,
    };
    result["format"] = json!(ext);
    if result.get("space").is_some() {
        Ok(assembly.attach(result))
    } else {
        Ok(result.to_string())
    }
}

// ZPackage integers are little-endian. Strings count UTF-8 bytes with a
// .NET 7-bit integer. Nested packages have their own hard end.
struct Input<'a>(&'a [u8]);

impl<'a> Input<'a> {
    fn take(&mut self, n: usize) -> Parsed<&'a [u8]> {
        let (b, rest) = self.0.split_at_checked(n).ok_or("Truncated record")?;
        self.0 = rest;
        Ok(b)
    }
    fn array<const N: usize>(&mut self) -> Parsed<[u8; N]> {
        self.take(N)?.try_into().map_err(|_| "Short field".into())
    }
    fn u8(&mut self) -> Parsed<u8> {
        Ok(self.array::<1>()?[0])
    }
    fn u16(&mut self) -> Parsed<u16> {
        Ok(u16::from_le_bytes(self.array()?))
    }
    fn i32(&mut self) -> Parsed<i32> {
        Ok(i32::from_le_bytes(self.array()?))
    }
    fn i64(&mut self) -> Parsed<i64> {
        Ok(i64::from_le_bytes(self.array()?))
    }
    fn flag(&mut self) -> Parsed<bool> {
        match self.u8()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err("Invalid boolean".into()),
        }
    }
    fn count(&mut self, max: usize) -> Parsed<usize> {
        let n = self.i32()?;
        if n < 0 || n as usize > max {
            return Err(format!("Invalid length or count {n} (limit {max})"));
        }
        Ok(n as usize)
    }
    fn blob(&mut self) -> Parsed<&'a [u8]> {
        let n = self.count(self.0.len())?;
        self.take(n)
    }
    fn string(&mut self) -> Parsed<&'a str> {
        let mut n = 0usize;
        for shift in [0, 7, 14, 21] {
            let b = self.u8()?;
            n |= ((b & 127) as usize) << shift;
            if b < 128 && n <= 16 * MIB {
                return std::str::from_utf8(self.take(n)?).map_err(|_| "Invalid UTF-8".into());
            }
        }
        Err("String exceeds 16 MiB or has a malformed length".into())
    }
    fn number(&mut self) -> Parsed<f32> {
        let v = f32::from_le_bytes(self.array()?);
        if !v.is_finite() {
            return Err("Non-finite value".into());
        }
        Ok(v)
    }
    fn xyz(&mut self) -> Parsed<[f32; 3]> {
        Ok([self.number()?, self.number()?, self.number()?])
    }
    fn finished(&self) -> Parsed<()> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(format!("{} unexpected trailing bytes", self.0.len()))
        }
    }
}

#[derive(Default)]
struct Assembly {
    count: usize,
    pieces: String,
    bounds: Option<[[f32; 3]; 2]>,
}

impl Assembly {
    fn push(
        &mut self,
        mut item: Value,
        position: [f32; 3],
        quaternion: [f32; 4],
        scale: [f32; 3],
    ) -> Parsed<()> {
        if self.count >= MAX_PIECES {
            return Err(format!("More than {MAX_PIECES} pieces"));
        }
        let norm = quaternion.iter().map(|n| n * n).sum::<f32>();
        if !norm.is_finite() || norm < 1e-12 {
            return Err("Invalid quaternion".into());
        }
        let [lo, hi] = self.bounds.get_or_insert([position; 2]);
        for (axis, x) in position.iter().enumerate() {
            lo[axis] = lo[axis].min(*x);
            hi[axis] = hi[axis].max(*x);
        }
        item["position"] = json!(position);
        item["quaternion_xyzw"] = json!(quaternion);
        item["scale"] = json!(scale);
        // Encode once per piece. Keeping millions of JSON nodes alive would
        // dominate memory on large worlds.
        if self.count == 0 {
            self.pieces.push_str("{\"pieces\":[")
        } else {
            self.pieces.push(',')
        }
        self.pieces.push_str(&item.to_string());
        self.count += 1;
        Ok(())
    }

    fn attach(mut self, mut report: Value) -> String {
        report["piece_count"] = json!(self.count);
        report["origin_bounds"] = json!(self.bounds);
        if self.count == 0 {
            report["pieces"] = json!([]);
            return report.to_string();
        }
        self.pieces.push_str("],");
        self.pieces.push_str(&report.to_string()[1..]);
        self.pieces
    }
}
