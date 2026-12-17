//! Outlines are built once from the installed serif face. Keep both sides of
//! each sign as ordinary triangles so construction previews, the catalog and
//! the world use exactly the same lettering.
use super::*;
use glam::{vec2, Vec2};
use ttf_parser::{Face, OutlineBuilder};
struct Letter {
    advance: f32,
    strips: Vec<[Vec2; 4]>,
}
#[derive(Default)]
struct Outline {
    start: Vec2,
    last: Vec2,
    edges: Vec<[Vec2; 2]>,
}
impl Outline {
    fn line(&mut self, p: Vec2) {
        if (p.y - self.last.y).abs() > 0.00001 {
            self.edges.push([self.last, p])
        }
        self.last = p;
    }
    fn fill(&self, unit: f32) -> Vec<[Vec2; 4]> {
        let mut levels = self.edges.iter().flatten().map(|p| p.y).collect::<Vec<_>>();
        levels.sort_by(f32::total_cmp);
        levels.dedup();
        let mut result = vec![];
        let mut ends = vec![];
        for band in levels.windows(2) {
            let (lo, hi) = (band[0], band[1]);
            ends.clear();
            for &[a, b] in &self.edges {
                if a.y.min(b.y) > lo || a.y.max(b.y) < hi {
                    continue;
                }
                let sample = |y| a.x + (b.x - a.x) * (y - a.y) / (b.y - a.y);
                ends.push((sample(lo), sample(hi)))
            }
            ends.sort_by(|a, b| (a.0 + a.1).total_cmp(&(b.0 + b.1)));
            for pair in ends.chunks_exact(2) {
                let (a, b) = (pair[0], pair[1]);
                result.push([
                    vec2(a.0, lo) / unit,
                    vec2(b.0, lo) / unit,
                    vec2(b.1, hi) / unit,
                    vec2(a.1, hi) / unit,
                ]);
            }
        }
        result
    }
}
impl OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.last = vec2(x, y);
        self.start = self.last
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.line(vec2(x, y))
    }
    fn quad_to(&mut self, x: f32, y: f32, u: f32, w: f32) {
        let a = self.last;
        let b = vec2(x, y);
        let c = vec2(u, w);
        let n = ((a - 2. * b + c).length().sqrt() * 0.19)
            .ceil()
            .clamp(2., 8.) as usize;
        for i in 1..=n {
            let t = i as f32 / n as f32;
            self.line(a.lerp(b, t).lerp(b.lerp(c, t), t))
        }
    }
    fn curve_to(&mut self, x: f32, y: f32, u: f32, w: f32, s: f32, t: f32) {
        let a = self.last;
        let b = vec2(x, y);
        let c = vec2(u, w);
        let d = vec2(s, t);
        for i in 1..=8 {
            let f = i as f32 / 8.;
            self.line(
                a.lerp(b, f)
                    .lerp(b.lerp(c, f), f)
                    .lerp(b.lerp(c, f).lerp(c.lerp(d, f), f), f),
            )
        }
    }
    fn close(&mut self) {
        self.line(self.start)
    }
}
fn alphabet() -> Option<&'static [Letter]> {
    static CACHE: OnceLock<Option<Vec<Letter>>> = OnceLock::new();
    CACHE
        .get_or_init(|| {
            let root = std::env::var_os("WINDIR")
                .map(std::path::PathBuf::from)
                .unwrap_or_else(|| "C:/Windows".into())
                .join("Fonts");
            for name in [
                "palab.ttf",
                "georgiab.ttf",
                "cambriab.ttf",
                "timesbd.ttf",
                "georgia.ttf",
            ] {
                let Ok(data) = std::fs::read(root.join(name)) else {
                    continue;
                };
                let Ok(font) = Face::parse(&data, 0) else {
                    continue;
                };
                let em = font.units_per_em() as f32;
                let mut chars = vec![];
                for code in 32u8..=126 {
                    let id = font.glyph_index(code as char)?;
                    let mut path = Outline::default();
                    font.outline_glyph(id, &mut path);
                    chars.push(Letter {
                        advance: font.glyph_hor_advance(id)? as f32 / em,
                        strips: path.fill(em),
                    });
                }
                return Some(chars);
            }
            None
        })
        .as_deref()
}
struct Line {
    strokes: Vec<[Vec2; 4]>,
    size: Vec2,
}
fn compose(chars: &[Letter], s: &str) -> Line {
    let mut cursor = 0.;
    let mut strokes = vec![];
    let mut prev = ' ';
    for c in s.chars() {
        let glyph = &chars[if (' '..='~').contains(&c) {
            c as usize - 32
        } else {
            31
        }];
        if matches!(
            (prev, c),
            ('T' | 'Y' | 'V' | 'W', 'a' | 'e' | 'o') | ('A', 'V' | 'W' | 'T')
        ) {
            cursor -= 0.066
        }
        for strip in &glyph.strips {
            strokes.push(strip.map(|q| q + vec2(cursor, 0.)))
        }
        cursor += glyph.advance + 0.016;
        prev = c;
    }
    let lo = strokes
        .iter()
        .flatten()
        .copied()
        .fold(Vec2::splat(f32::INFINITY), Vec2::min);
    let hi = strokes
        .iter()
        .flatten()
        .copied()
        .fold(Vec2::splat(f32::NEG_INFINITY), Vec2::max);
    for p in strokes.iter_mut().flatten() {
        *p -= (hi + lo) * 0.5
    }
    Line {
        strokes,
        size: (hi - lo).max(Vec2::splat(0.05)),
    }
}
// Fill real negative space on either end of short lines with a painted sprig.
// Keep the letters and ornaments in separate, non-overlapping regions.
fn sprigs(a: &mut Art, available: f32, center: f32, half_line: f32, z: f32, max_h: f32) {
    let w = (available - half_line - 0.045).min(0.195);
    if w < 0.091 {
        return;
    }
    let h = (w * 0.43).min(max_h);
    let gold = v(0.91, 0.48, 0.108);
    let glint = v(1., 0.78, 0.31);
    for edge in [-1., 1.] {
        let base = half_line + 0.025;
        for side in [-1., 1.] {
            let mut draw = |points: [[f32; 2]; 4], color: Vec3| {
                let i = a.m.vtx.len() as u32;
                for [x, y] in points {
                    a.m.v(
                        v((base + w * x) * edge, center + h * y, (z + 0.009) * side),
                        Z * side,
                        color,
                        110.,
                        1.,
                    );
                }
                if edge > 0. {
                    a.m.quad(i, i + 1, i + 2, i + 3)
                } else {
                    a.m.quad(i + 3, i + 2, i + 1, i)
                }
            };
            draw([[0., 0.], [0.29, -0.065], [0.77, 0.], [0.32, 0.063]], gold);
            for s in [-1., 1.] {
                for (x, size) in [(0.13, 0.61), (0.35, 0.90), (0.59, 0.69)] {
                    let p = |t: f32, v: f32| [x + size * t, s * (0.04 + size * v)];
                    let mut leaf = [p(0., 0.), p(0.21, 0.19), p(0.32, 0.89), p(0.076, 0.55)];
                    if s < 0. {
                        leaf.reverse()
                    }
                    draw(leaf, if s > 0. { glint } else { gold })
                }
            }
            draw([[0.77, 0.], [0.9, -0.15], [1., 0.], [0.9, 0.15]], glint);
        }
    }
}

pub(super) fn letter(a: &mut Art, k: usize, text: &str) -> bool {
    let Some(font) = alphabet() else { return false };
    let (y, x, h, z, _) = panel(k);
    let title = if text.trim().is_empty() {
        "Harbour"
    } else {
        text.trim()
    };
    let title = &title[..title.char_indices().nth(16).map_or(title.len(), |(i, _)| i)];
    let width = (x - 0.094) * 2.;
    let height = (h - if k == 422 { 0.064 } else { 0.083 }) * 2.;
    let mut lines = vec![compose(font, title)];
    let scale = |lines: &[Line]| {
        let w = lines.iter().map(|line| line.size.x).fold(0f32, f32::max);
        let h = lines.iter().map(|line| line.size.y).sum::<f32>() + 0.14 * (lines.len() - 1) as f32;
        (width / w).min(height / h).min(0.39)
    };
    if k != 422 {
        for (i, _) in title.match_indices(' ') {
            let (l, r) = title.split_at(i);
            if l.trim().len() < 2 || r.trim().len() < 2 {
                continue;
            }
            let two = [compose(font, l.trim()), compose(font, r.trim())];
            if scale(&two) > scale(&lines) * 1.08 {
                lines = Vec::from(two)
            }
        }
    }
    let size = scale(&lines);
    let full = lines.iter().map(|l| l.size.y).sum::<f32>() + 0.14 * (lines.len() - 1) as f32;
    let mut baseline = full * 0.5;
    for line in lines {
        baseline -= line.size.y * 0.5;
        sprigs(
            a,
            x - 0.058,
            y + baseline * size,
            line.size.x * size * 0.5,
            z,
            line.size.y * size * 0.54,
        );
        for side in [-1., 1.] {
            for strip in &line.strokes {
                let index = a.m.vtx.len() as u32;
                for q in strip {
                    let offset = (q.y + baseline) * size;
                    let pos = v(q.x * side * size, y + offset, (z + 0.009) * side);
                    let blend = (0.61 + q.y / line.size.y * 0.74).clamp(0., 1.);
                    let gild = v(0.74, 0.352, 0.079).lerp(v(1., 0.876, 0.52), blend);
                    a.m.v(pos, Z * side, gild, 110., 1.);
                }
                // At a serif tip a strip closes to a point. Emit only the
                // triangle with area, measured after scaling to panel units.
                for [b, c] in [[index + 1, index + 2], [index + 2, index + 3]] {
                    let p = |j: u32| Vec3::from_array(a.m.vtx[j as usize].p);
                    if (p(b) - p(index)).cross(p(c) - p(index)).length_squared() > 1.0e-17 {
                        a.m.tri(index, b, c)
                    }
                }
            }
        }
        baseline -= line.size.y * 0.5 + 0.14;
    }
    true
}

#[test]
fn proportional_letters_are_centered_and_keep_lowercase() {
    if let Some(font) = alphabet() {
        assert!(compose(font, "Willow").size.x > compose(font, "Illill").size.x);
        for s in [
            "Spice Market",
            "Net and Needle",
            "Wayfarer's",
            "Come in",
            "IIIIII",
        ] {
            let run = compose(font, s);
            let mut left = f32::INFINITY;
            let mut right = f32::NEG_INFINITY;
            for v in run.strokes.iter().flatten() {
                left = left.min(v.x);
                right = right.max(v.x)
            }
            assert!((right + left).abs() < 1e-5 && right > 0.);
        }
        assert_ne!(compose(font, "E").size, compose(font, "e").size)
    }
}
