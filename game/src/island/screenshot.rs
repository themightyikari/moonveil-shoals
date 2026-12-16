//! A clean frame from the actual renderer. No desktop pixels or process names.
use super::*;
use std::{
    fs, io,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};
fn folder() -> io::Result<PathBuf> {
    if let Some(p) = std::env::var_os("MOONVEIL_WORLD_DIR") {
        if p.is_empty() {
            return Err(io::Error::other("Empty review path"));
        }
        return Ok(PathBuf::from(p).join("Pictures"));
    }
    #[cfg(windows)]
    {
        use std::{ffi::OsString, os::windows::ffi::OsStringExt, ptr::null_mut};
        use windows_sys::Win32::UI::Shell::{
            SHGetFolderPathW, CSIDL_MYPICTURES, SHGFP_TYPE_CURRENT,
        };
        let mut buf = [0u16; 260];
        if unsafe {
            SHGetFolderPathW(
                null_mut(),
                CSIDL_MYPICTURES as i32,
                null_mut(),
                SHGFP_TYPE_CURRENT as u32,
                buf.as_mut_ptr(),
            )
        } == 0
            && buf[0] != 0
        {
            let end = buf.iter().position(|x| *x == 0).unwrap_or(buf.len());
            return Ok(PathBuf::from(OsString::from_wide(&buf[..end])).join("Moonveil"));
        }
    }
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(|s| PathBuf::from(s).join("Pictures").join("Moonveil"))
        .ok_or_else(|| io::Error::other("Pictures is unavailable"))
}
pub(super) fn save(c: Camera, w: u32, h: u32, rgba: &[u8]) -> Result<String, String> {
    let d = folder().map_err(|e| e.to_string())?;
    fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let s = world::active();
    let flags = render::fx::flags();
    let description = serde_json::json!({"version":17,"seed":s.seed,"generator":s.generator,"relief":s.relief,"revision":s.revision,"camera":library::pose(c),"width":w,"height":h,"dxr":flags&1!=0,"dlss_sr":flags&2!=0,"interpolation":flags&4!=0,"particles":surface::particles(),"caustics":surface::caustics(),"wave_motion":surface::mode(),"waterline":surface::effects()});
    let id = format!("Moonveil-{}-{stamp}", s.seed);
    let mut blob = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut blob, w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_compression(png::Compression::Fast);
        enc.add_text_chunk("Moonveil".into(), description.to_string())
            .map_err(|e| e.to_string())?;
        let mut out = enc.write_header().map_err(|e| e.to_string())?;
        out.write_image_data(rgba).map_err(|e| e.to_string())?;
        out.finish().map_err(|e| e.to_string())?;
    }
    use io::Write;
    fs::File::create_new(d.join(format!("{id}.png")))
        .and_then(|mut f| f.write_all(&blob))
        .map_err(|e| e.to_string())?;
    if let Err(e) = fs::File::create_new(d.join(format!("{id}.json")))
        .and_then(|mut f| write!(f, "{description:#}"))
    {
        eprintln!("Camera details embedded in PNG only: {e}");
    }
    Ok(format!("Pictures / Moonveil / {id}.png"))
}
