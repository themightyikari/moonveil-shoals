//! CPU-only title card. A frame remains drawable before a graphics adapter exists.
//! Shoals uses an in-engine view from the western ridge of seed 405.
//! Fonts come from Windows, just like the aquarium dock.

use crate::gfx::ui::load_font;
use fontdue::Font;

pub(super) const WIDTH: i32 = 720;
pub(super) const HEIGHT: i32 = 405;
const MARGIN: i32 = 42;
const BAR: i32 = 356;
const TRACK: i32 = WIDTH - 2 * MARGIN;
const PHOTO: &[u8] = include_bytes!("../../assets/loading/cove.png");
const RIDGE: &[u8] = include_bytes!("../../assets/loading/shoals.png");
const MARK: &[u8] = include_bytes!("../../assets/loading/mark.png");
const MINT: u32 = 0x8effeb;

pub(super) struct Art {
    shoals: bool,
    scene: Canvas,
    frame: Canvas,
    font: Option<Font>,
}

// Pixel order matches a 32-bit, top-down Windows DIB.
struct Canvas(Vec<u8>);

fn decode(bytes: &[u8], w: u32, h: u32, channels: usize) -> Option<Vec<u8>> {
    let mut reader = png::Decoder::new(bytes).read_info().ok()?;
    let mut data = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut data).ok()?;
    (info.width == w && info.height == h && data.len() == w as usize * h as usize * channels)
        .then_some(data)
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Canvas {
    fn paint(&mut self, x: i32, y: i32, rgb: u32, alpha: f32) {
        if !(0..WIDTH).contains(&x) || !(0..HEIGHT).contains(&y) || alpha <= 0. {
            return;
        }
        let i = ((y * WIDTH + x) * 4) as usize;
        for (pixel, target) in self.0[i..i + 3].iter_mut().zip(rgb.to_le_bytes()) {
            *pixel = (*pixel as f32 + (target as f32 - *pixel as f32) * alpha.min(1.)) as u8;
        }
    }

    fn light(&mut self, x: f32, y: f32, r: f32, color: u32, strength: f32) {
        let radius = r.ceil() as i32;
        for j in y as i32 - radius..=y as i32 + radius {
            for i in x as i32 - radius..=x as i32 + radius {
                let d = ((i as f32 - x).powi(2) + (j as f32 - y).powi(2)) / (r * r);
                if d < 1. {
                    self.paint(i, j, color, strength * (1. - d).powi(2));
                }
            }
        }
    }

    fn text(
        &mut self,
        face: &Font,
        text: &str,
        origin: [i32; 2],
        size: f32,
        spacing: f32,
        color: u32,
    ) {
        let mut x = origin[0] as f32;
        for ch in text.chars() {
            let (g, bitmap) = face.rasterize(ch, size);
            let top = origin[1] - g.ymin - g.height as i32;
            for (i, a) in bitmap.into_iter().enumerate() {
                self.paint(
                    x.round() as i32 + g.xmin + (i % g.width) as i32,
                    top + (i / g.width) as i32,
                    color,
                    a as f32 / 255.,
                );
            }
            x += g.advance_width + spacing;
        }
    }
}

impl Art {
    pub(super) fn new() -> Self {
        Self::for_mode(crate::island::requested())
    }
    fn for_mode(shoals: bool) -> Self {
        let blank = || Canvas(vec![255; (WIDTH * HEIGHT * 4) as usize]);
        let mut scene = blank();
        let photo = if shoals {
            decode(RIDGE, 1280, 720, 4)
        } else {
            decode(PHOTO, WIDTH as u32, HEIGHT as u32, 3)
        };
        for y in 0..HEIGHT {
            let foot = ease((y as f32 - 264.) / 110.);
            for x in 0..WIDTH {
                let dest = (y * WIDTH + x) as usize * 4;
                if let Some(p) = &photo {
                    let i = if shoals {
                        ((y * 720 / HEIGHT) * 1280 + x * 1280 / WIDTH) as usize * 4
                    } else {
                        (y * WIDTH + WIDTH - 1 - x) as usize * 3
                    };
                    scene.0[dest..dest + 3].copy_from_slice(&[p[i + 2], p[i + 1], p[i]]);
                }
                let side = ease((x as f32 - 18.) / 485.);
                let light = if photo.is_some() {
                    (0.055 + 0.945 * side) * (1. - 0.972 * foot)
                } else {
                    0.
                };
                scene.paint(x, y, 0x030f20, 1. - light);
            }
        }
        if let Some(mark) = decode(MARK, 30, 30, 4) {
            for (i, p) in mark.chunks(4).enumerate() {
                scene.paint(
                    MARGIN + (i % 30) as i32,
                    36 + (i / 30) as i32,
                    u32::from_be_bytes([0, p[0], p[1], p[2]]),
                    p[3] as f32 / 255.,
                );
            }
        }

        // The host maps the upper-right 38 px target to the cancel action.
        for j in -16..=16 {
            for i in -16..=16 {
                let r = ((i * i + j * j) as f32).sqrt();
                let (x, y) = (678 + i, 40 + j);
                scene.paint(x, y, 0x061929, 0.56 * ease(16. - r));
                scene.paint(x, y, 0xd8fffb, (1. - (r - 15.).abs()) * 0.33);
                if r < 8. {
                    let edge = 1.4
                        - ((i as f32).abs() - (j as f32).abs()).abs()
                            * std::f32::consts::FRAC_1_SQRT_2;
                    scene.paint(x, y, 0xfaffff, edge * (8. - r).min(1.));
                }
            }
        }
        let font = load_font(&["seguisb.ttf", "segoeui.ttf", "arial.ttf", "tahoma.ttf"]);
        if let Some(label) = font.as_ref() {
            let roman = load_font(&["georgia.ttf", "times.ttf"]);
            scene.text(
                roman.as_ref().unwrap_or(label),
                "Moonveil",
                [39, 159],
                68.,
                -1.,
                0xfaffff,
            );
            let italic = load_font(&["georgiai.ttf", "timesi.ttf"]);
            scene.text(
                italic.as_ref().unwrap_or(label),
                if shoals { "Shoals" } else { "Cove" },
                [39, 232],
                80.,
                -1.,
                MINT,
            );
        }
        Self {
            shoals,
            scene,
            frame: blank(),
            font,
        }
    }

    /// Only the light moves on a long stage. The bar always reflects reported work.
    pub(super) fn draw(&mut self, progress: f32, stage: &str, seconds: f32) -> &[u8] {
        let frame = &mut self.frame;
        frame.0.copy_from_slice(&self.scene.0);
        let t = seconds;
        // Thin shafts of light follow the angle of the rays in the opening view.
        for y in 0..210 {
            let d = y as f32;
            let fade = 0.10 * (1. - d / 210.).powi(2);
            for (offset, radius) in [(283., 15.), (307., 6.), (537., 23.)] {
                let x = offset
                    + 15. * (t * 0.5 + offset).sin()
                    + d * (0.22 + 0.16 * (t * 0.4 + offset).cos());
                let radius = radius + 0.04 * d;
                for i in (x - radius) as i32..=(x + radius) as i32 {
                    let k = 1. - ((x - i as f32) / radius).powi(2);
                    frame.paint(i, y, 0xb6fbff, fade * k);
                }
            }
        }
        // Suspended plankton and the soft pulse of the pearl.
        for n in 0..if self.shoals { 14 } else { 58 } {
            let seed = n as f32 * 13.765;
            let x = 15. + (seed * 17.67) % 690. + 8. * (t * 0.5 + seed).sin();
            let y = 305. - (seed * 4.683 + t * (4. + seed.cos() * 2.)) % 305.;
            let a = 0.5 + (t * 1.7 + seed).sin() * 0.38;
            let intensity = a * ease(y / 28.) * ease((305. - y) / 40.) * ease((x - 210.) / 140.);
            let c = if n % 3 == 0 { 0xf4b3ff } else { 0x95fdff };
            frame.light(x, y, 5., c, intensity * 0.2);
            frame.light(x, y, 1.6, c, intensity);
        }
        let pulse = 0.5 + 0.5 * (t * 2.6).sin();
        if !self.shoals {
            frame.light(519., 138., 42., 0x91e3ff, (1. - pulse) * 0.22);
            frame.light(446., 304., 36., 0xffd586, pulse * 0.3);
            frame.light(446., 304., 13., 0xfff4c0, 0.6 + pulse * 0.4);
        }
        frame.light(63., 42., 8., MINT, pulse * 0.45);

        let fraction = progress.clamp(0., 1.);
        let end = MARGIN + (fraction * TRACK as f32).round() as i32;
        if let Some(face) = self.font.as_ref() {
            if self.shoals {
                let tips = [
                    "Shift + M changes the scale of the map or hides it.",
                    "Choose Temple on the map to visit the landing.",
                    "Choose Trench to explore a deep passage.",
                    "A turquoise line on the map traces a flooded tunnel.",
                    "Look behind the stone guardians for a way around the bridge.",
                ];
                let hint = tips[(t / 6.) as usize % tips.len()];
                frame.text(face, hint, [MARGIN, 387], 13., 0., 0xc2dee1);
                let secs = t as u32;
                frame.text(
                    face,
                    &format!("{:02}:{:02}", secs / 60, secs % 60),
                    [WIDTH - MARGIN - 38, 387],
                    13.,
                    0.,
                    MINT,
                );
            }
            let width = |s: &str, size: f32| {
                s.chars()
                    .map(|c| face.metrics(c, size).advance_width)
                    .sum::<f32>()
            };
            let n = if fraction == 1. {
                100
            } else {
                ((fraction * 100.).round() as u32).min(99)
            };
            let pct = format!("{n}%");
            let right = WIDTH - MARGIN - width(&pct, 18.).ceil() as i32;
            frame.text(face, &pct, [right, 336], 18., 0., MINT);
            let size = 16. * ((right - MARGIN - 20) as f32 / width(stage, 16.)).min(1.);
            frame.text(face, stage, [MARGIN, 336], size, 0., 0xf0f7ff);
        }

        let glint = (t * 160.) % (TRACK as f32 + 88.) - 44.;
        for x in MARGIN..MARGIN + TRACK {
            let shine = ease(1. - ((x - MARGIN) as f32 - glint).abs() / 44.);
            for y in BAR..BAR + 4 {
                if x < end {
                    frame.paint(x, y, 0x8c9cff, 1.);
                    frame.paint(x, y, 0x47efdb, (x - MARGIN) as f32 / TRACK as f32);
                    frame.paint(x, y, 0xf0ffff, shine * 0.8);
                } else {
                    frame.paint(x, y, 0x224258, 1.);
                }
            }
        }
        let (x, y) = (end as f32, BAR as f32 + 1.5);
        frame.light(x, y, 19., MINT, 0.25 + 0.22 * pulse);
        frame.light(x, y, 7., MINT, 1.);
        frame.light(x, y, 4., 0xffffff, 1.);
        &frame.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shoals_loading_frame() {
        assert!(decode(RIDGE, 1280, 720, 4).is_some());
        let mut art = Art::for_mode(true);
        let mut frame = art.draw(0.62, "Growing the island meadows", 15.5).to_vec();
        assert_eq!(frame.len(), (WIDTH * HEIGHT * 4) as usize);
        if let Some(path) = std::env::var_os("SHOALS_LOADING_PROOF") {
            for c in frame.chunks_exact_mut(4) {
                c.swap(0, 2)
            }
            crate::gfx::renderer::save_png(
                std::path::Path::new(&path),
                WIDTH as u32,
                HEIGHT as u32,
                &frame,
            )
            .unwrap();
        }
    }
    #[test]
    fn loaded_scene_is_a_top_down_opaque_frame() {
        assert!(decode(PHOTO, WIDTH as u32, HEIGHT as u32, 3).is_some());
        assert!(decode(MARK, 30, 30, 4).is_some());
        let mut art = Art::new();
        let pixels = art.draw(0., "Opening Moonveil Cove", 0.);
        assert_eq!(pixels.len(), (WIDTH * HEIGHT * 4) as usize);
        assert!(pixels.iter().skip(3).step_by(4).all(|a| *a == 255));
    }

    #[test]
    fn animation_does_not_invent_progress_or_leave_trails() {
        let mut art = Art::new();
        let stage = "Mapping the swim routes";
        let point = ((BAR * WIDTH + MARGIN + TRACK * 3 / 4) * 4) as usize;
        let original = art.draw(0.5, stage, 0.).to_vec();
        let later = art.draw(0.5, stage, 60.);
        assert_ne!(original, later);
        assert_eq!(&later[point..point + 4], &[0x58, 0x42, 0x22, 0xff]);
        assert_ne!(art.draw(1., "Ready", 61.)[point], original[point]);
        assert_eq!(art.draw(0.5, stage, 0.), original);
    }
}
