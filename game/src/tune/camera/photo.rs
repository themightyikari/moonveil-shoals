//! One-shot still rendering, kept out of the live render loop.
use super::CameraSettings;
use crate::app::Core;
use crate::gfx::renderer::Frame;
use std::{
    fs::OpenOptions,
    io::{self, BufWriter, Write},
    path::{Path, PathBuf},
};

impl CameraSettings {
    /// Long edge of 3840 for 4K, preserving the actual viewport composition.
    /// Keep the MSAA target within the UHD pixel budget for portrait, square
    /// and panoramic monitors too.
    pub(super) fn photo_size(self, (w, h): (u32, u32)) -> (u32, u32) {
        let w = w.max(8) as f64;
        let h = h.max(8) as f64;
        let limit = (3840. * 2160. / (w * h)).sqrt().min(4096. / w.max(h));
        let scale = if self.capture == 2 {
            3840. / w.max(h)
        } else {
            1.
        }
        .min(limit);
        (
            (w * scale).round().max(8.) as u32,
            (h * scale).round().max(8.) as u32,
        )
    }
}

impl Core {
    /// Re-render this exact moment without UI, hover lighting or flags.
    /// This path is independent of presenter, temporal history and render
    /// scale. No window resize event, extra simulation tick or camera cut.
    pub fn photo(&mut self) -> (u32, u32, Vec<u8>) {
        let display = self.out_size();
        let scene = self.renderer.size();
        let (w, h) = self.hud.dock.camera.photo_size(display);
        // Take independent poses. The next live frame still has the
        // previous live poses and camera for temporal reconstruction.
        let globals = self.scene_globals(&self.camera(), self.hour(), (w, h));
        let mut fish = Vec::new();
        self.world.fill_fish(&mut fish);
        for f in fish.iter_mut().flatten() {
            // Negative values label lanternfish and cleaner wrasse.
            f.tint[3] = f.tint[3].min(0.);
        }
        let mut bubbles = Vec::new();
        self.world.fill_bubbles(&mut bubbles);
        bubbles.retain(|b| b.par[0] < 0.);
        let frame = Frame {
            globals,
            fish: &fish,
            bubbles: &bubbles,
        };
        self.renderer.resize_scene(&self.gpu, (w, h), (w, h));
        let pixels = self.renderer.render_to_image(&self.gpu, &frame, None);
        self.renderer.resize_scene(&self.gpu, display, scene);
        (w, h, pixels)
    }
}

/// Reserve a new file atomically, including rapid F12 presses or shots taken
/// by another instance within the same second. Never truncate a previous PNG.
pub fn save_photo(path: &Path, w: u32, h: u32, rgba: &[u8]) -> io::Result<PathBuf> {
    if w == 0
        || h == 0
        || u64::from(w) * u64::from(h) > (usize::MAX / 4) as u64
        || rgba.len() != w as usize * h as usize * 4
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Invalid photo dimensions",
        ));
    }
    let stem = path
        .file_stem()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Missing photo name"))?;
    let mut dest = path.to_path_buf();
    for i in 0..10_000 {
        if i != 0 {
            let mut name = stem.to_os_string();
            name.push(format!("-{i:02}.png"));
            dest.set_file_name(name);
        }
        let file = match OpenOptions::new().write(true).create_new(true).open(&dest) {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        };
        let result = (|| -> io::Result<()> {
            let mut out = BufWriter::new(file);
            let mut enc = png::Encoder::new(&mut out, w, h);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            enc.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
            enc.set_compression(png::Compression::Fast);
            enc.set_filter(png::FilterType::Sub);
            let mut writer = enc.write_header()?;
            writer.write_image_data(rgba)?;
            writer.finish()?;
            out.flush()
        })();
        if let Err(error) = result {
            // We exclusively created this file; discard only this partial PNG.
            let _ = std::fs::remove_file(&dest);
            return Err(error);
        }
        return Ok(dest);
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "Photo filename limit reached",
    ))
}
