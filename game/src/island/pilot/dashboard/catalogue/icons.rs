//! Tiny detached models, rasterized once per recipe on first display.
//! The UI then needs only runs of colour in its existing batch.
use super::*;
use std::sync::OnceLock;

const N: usize = 30;
struct Run {
    x: u8,
    y: u8,
    width: u8,
    rgb: u32,
}
static CACHE: [OnceLock<Vec<Run>>; BOOK] = [const { OnceLock::new() }; BOOK];

fn model(k: usize) -> Mesh {
    let mut m = Mesh::default();
    let p = Vec3::ZERO;
    let s = harbor::Site { k, p, rot: 0 };
    match k {
        4..=8 | 10..=33 | 80..=150 => {
            let mut pieces = construction::replica::Batch::default();
            pieces.push(if k >= 80 { k - 49 } else { k - 4 }, p, 0, p);
            pieces.draw(&mut m, 0);
        }
        39 | 40 => hearth::preview(&mut m, p, k == 40),
        42..=79 => campart::draw(&mut m, k - 42, p, 0, 0., true, 0),
        151..=204 => construction::cultivation::draw(&mut m, k, p, Vec3::Z, 1., 1., 0.6, false),
        205..=253 => routes::Site {
            k,
            p,
            rot: 0,
            open: false,
        }
        .draw(&mut m),
        261..=265 => voyage::Boat::new(k, p, 1.65).draw(&mut m, Camera::new()),
        254..=343 => s.draw(&mut m, Camera::new()),
        furnish::FIRST..BOOK => furnish::draw(
            &mut m,
            &furnish::Item {
                s,
                text: String::new(),
                open: false,
            },
        ),
        _ => {}
    }
    m
}

fn miniature(k: usize) -> Vec<Run> {
    let m = model(k);
    if m.idx.is_empty() {
        return Vec::new();
    }
    let front = Vec3::new(0.54, 0.57, 1.).normalize();
    let across = Vec3::Y.cross(front).normalize();
    let down = across.cross(front);
    let sun = Vec3::new(-0.4, 0.78, 0.52).normalize();
    let mut lo = Vec3::splat(f32::INFINITY);
    let mut hi = -lo;
    let mut points: Vec<_> = m
        .vtx
        .iter()
        .map(|v| {
            let p = Vec3::from_array(v.p);
            let projected = Vec3::new(p.dot(across), p.dot(down), p.dot(front));
            lo = lo.min(projected);
            hi = hi.max(projected);
            projected
        })
        .collect();
    let scale = (N - 1) as f32 / (hi - lo).truncate().max_element().max(0.001);
    for p in &mut points {
        *p = (*p - (lo + hi) * 0.5) * scale + Vec3::splat(N as f32 * 0.5)
    }
    let mut depth = [f32::NEG_INFINITY; N * N];
    let mut colors = [0u32; N * N];
    for tri in m.idx.chunks_exact(3) {
        let a = points[tri[0] as usize];
        let b = points[tri[1] as usize];
        let c = points[tri[2] as usize];
        let ab = b - a;
        let ac = c - a;
        let det = ab.x * ac.y - ab.y * ac.x;
        if det.abs() < 0.0001 {
            continue;
        }
        let corner = m.vtx[tri[0] as usize];
        let normal = Vec3::from_array(corner.n);
        let diffuse = 0.54 + 0.87 * normal.dot(sun).max(0.);
        let channel = |v: f32| -> u32 {
            let t = ((v.max(0.) * diffuse).sqrt() * 0.90 + 0.12).min(1.);
            ((t * 21.).round() as u32) * 12
        };
        let [r, g, b] = corner.col.map(channel);
        let color = (r << 16) | (g << 8) | b;
        let lower = a.min(a + ab).min(c);
        let upper = a.max(a + ab).max(c);
        for y in (lower.y as usize)..(upper.y.ceil() as usize).min(N) {
            for x in (lower.x as usize)..(upper.x.ceil() as usize).min(N) {
                let u = x as f32 + 0.5 - a.x;
                let v = y as f32 + 0.5 - a.y;
                let alpha = (u * ac.y - v * ac.x) / det;
                let beta = (ab.x * v - ab.y * u) / det;
                if alpha < -0.002 || beta < -0.002 || alpha + beta > 1.002 {
                    continue;
                }
                let z = a.z + alpha * ab.z + beta * ac.z;
                let at = y * N + x;
                if z > depth[at] {
                    depth[at] = z;
                    colors[at] = color;
                }
            }
        }
    }
    let mut out = vec![];
    for (y, row) in colors.chunks_exact(N).enumerate() {
        let mut x = 0;
        while x < N {
            let start = x;
            let rgb = row[x];
            x += 1;
            while x < N && row[x] == rgb {
                x += 1
            }
            if rgb != 0 {
                out.push(Run {
                    x: start as u8,
                    y: y as u8,
                    width: (x - start) as u8,
                    rgb,
                });
            }
        }
    }
    out
}

pub(super) fn icon(ui: &mut Controls, x: f32, y: f32, id: usize, size: f32) {
    if matches!(id, 1 | 35 | 37 | 38 | 39) {
        equipment(ui, x, y, id);
        return;
    }
    if matches!(id, garden::TILL | garden::PATH | garden::GRADE | 2 | 3) {
        let mut p = cutout(ui, x, y, size / 36.);
        for i in 0..3 {
            let a = 7 * i - 8;
            let c = if id == garden::TILL {
                0xb27039
            } else if id == garden::PATH {
                0xd6a35f
            } else {
                0x75934a
            };
            p(c, &[(-17, a + 4), (6, a - 1), (17, a + 2), (-6, a + 7)]);
            p(
                0x784724,
                &[(-6, a + 7), (17, a + 2), (17, a + 4), (-6, a + 9)],
            );
        }
        if id == 2 {
            p(
                0xffefb8,
                &[
                    (-9, -9),
                    (0, -18),
                    (9, -9),
                    (3, -9),
                    (3, 2),
                    (-3, 2),
                    (-3, -9),
                ],
            );
        }
        if matches!(id, 3 | garden::GRADE) {
            p(0xffe19f, &[(-16, -15), (16, -15), (16, -11), (-16, -11)]);
        }
        if id == garden::GRADE {
            p(0xf9cd60, &[(-4, -9), (4, -9), (0, -3)]);
        }
        return;
    }
    if let Some(entry) = CACHE.get(id) {
        let runs = entry.get_or_init(|| miniature(id));
        if !runs.is_empty() {
            let s = ui.s;
            let step = size * s / N as f32;
            let left = (x - size * 0.5) * s;
            let top = (y - size * 0.5) * s;
            for run in runs {
                ui.p.rect(
                    left + run.x as f32 * step,
                    top + run.y as f32 * step,
                    run.width as f32 * step + 0.48,
                    step + 0.48,
                    0.,
                    rgba(run.rgb, 1.),
                );
            }
            return;
        }
    }
    glyph(ui, x, y, id, GOLD)
}

pub(super) fn library(ui: &mut Controls, x: f32, y: f32, tab: usize) {
    let mut p = cutout(ui, x, y, 1.);
    match tab {
        PINNED => {
            p(
                0xad5d21,
                &[
                    (0, -19),
                    (6, -7),
                    (19, -4),
                    (10, 5),
                    (12, 18),
                    (0, 12),
                    (-12, 18),
                    (-10, 5),
                    (-19, -4),
                    (-6, -7),
                ],
            );
            p(
                0xffcf68,
                &[
                    (0, -19),
                    (5, -7),
                    (19, -4),
                    (9, 4),
                    (11, 15),
                    (0, 9),
                    (-11, 15),
                    (-9, 4),
                    (-19, -4),
                    (-5, -7),
                ],
            );
            p(0xffefa6, &[(0, -19), (0, 0), (-19, -4), (-5, -7)]);
            p(0xda8a37, &[(0, 0), (19, -4), (9, 4), (11, 15)]);
        }
        BOOK_TAB => {
            p(0xb67738, &[(-15, -16), (16, -16), (14, 14), (-16, 17)]);
            p(0xfbe6ae, &[(-14, -15), (12, -15), (14, 13), (-12, 16)]);
            p(0x3a636c, &[(-10, -11), (10, -12), (12, 9), (-10, 11)]);
            p(
                0xcfe4dc,
                &[
                    (-8, -1),
                    (-1, -9),
                    (8, -2),
                    (6, -2),
                    (6, 7),
                    (-6, 7),
                    (-6, -1),
                ],
            );
            p(
                0x456775,
                &[
                    (-4, -2),
                    (-1, -6),
                    (4, -1),
                    (4, 5),
                    (1, 5),
                    (1, 1),
                    (-2, 1),
                    (-2, 5),
                    (-4, 5),
                ],
            );
            p(0xfae3a3, &[(-17, -17), (-11, -18), (-12, 15), (-18, 17)]);
            p(0xd59755, &[(-18, -17), (-16, -16), (-16, 15), (-18, 17)]);
        }
        _ => {
            for (r, col) in [(18., 0xac6534), (16., 0xefd891), (13., 0x244246)] {
                let points: [_; 16] = std::array::from_fn(|i| {
                    let t = i as f32 * std::f32::consts::TAU / 16.;
                    ((r * t.cos()).round() as i32, (r * t.sin()).round() as i32)
                });
                p(col, &points)
            }
            p(
                0xffe6ae,
                &[(-1, -11), (1, -11), (1, -1), (9, 4), (8, 6), (-1, 1)],
            );
            p(0xf2ad55, &[(0, -3), (3, 0), (0, 3), (-3, 0)]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_models_make_distinct_tiles() {
        let mut seen = std::collections::HashSet::new();
        for k in [
            5, 26, 39, 57, 83, 152, 204, 212, 329, 345, 440, 514, 544, 547,
        ] {
            let icon = miniature(k);
            assert!(!icon.is_empty(), "no geometry for {}", workshop::name(k));
            assert!(
                seen.insert(
                    icon.iter()
                        .map(|r| (r.x, r.y, r.width, r.rgb))
                        .collect::<Vec<_>>()
                ),
                "duplicate model for {k}"
            );
        }
    }
}
