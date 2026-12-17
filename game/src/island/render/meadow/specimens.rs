//! The three meshes of a plant share a skeleton. Secondary shoots,
//! grains, sepals and stamens disappear in stages. Never flatten a
//! near patch into a camera-facing billboard at grazing angles.
use super::*;
mod bank;
mod scrub;
use std::f32::consts::TAU;
pub(super) struct Geometry {
    pub(super) points: Vec<[f32; 10]>,
    pub(super) indices: Vec<u32>,
}
const Y: Vec3 = Vec3::Y;
const GOLD: f32 = 2.3999631;
const BLADE: f32 = 0.;
const STEM: f32 = 1.;
const GRAIN: f32 = 2.;
const LEMON: f32 = 3.;
const CREAM: f32 = 4.;
const BELL: f32 = 5.;
const POLLEN: f32 = 6.;
const ROSE: f32 = 7.;
const BROAD: f32 = 8.;
const BARK: f32 = 10.;
fn ray(a: f32) -> Vec3 {
    vec3(a.cos(), 0., a.sin())
}
impl Geometry {
    // A strip follows a bowed midrib, rolls at the tip and changes its
    // width according to the tissue. Its margin never inverts at a bend.
    fn leaf(
        &mut self,
        p: Vec3,
        end: Vec3,
        bend: Vec3,
        wing: Vec3,
        rows: usize,
        mat: f32,
        ink: f32,
    ) {
        let axis = end - p;
        let mut n = axis.cross(wing).normalize_or_zero();
        if n.y < 0. {
            n = -n
        }
        if n == Vec3::ZERO {
            return;
        }
        let twist = 0.34 * (13.7 * end.x + 7.33 * end.z + 9.9 * p.y).sin();
        let mut last = 0;
        for k in 0..=rows {
            let t = k as f32 / rows as f32;
            let arc = 4. * t * (1. - t);
            let center = p + axis * t + bend * arc;
            let width = if mat == STEM || mat == BARK {
                1. - 0.38 * t
            } else if mat == BLADE {
                if rows == 1 {
                    1.10
                } else {
                    (1. - 0.98 * t.powf(1.6)) * (0.77 + 0.33 * arc)
                }
            } else if rows == 1 {
                if t == 0. {
                    0.92
                } else {
                    0.36
                }
            } else if mat == GRAIN {
                0.07 + 0.87 * arc.sqrt()
            } else if mat == BROAD {
                0.044 + 0.98 * arc.powf(0.71)
            } else {
                (0.21 + 0.86 * arc.sqrt()) * (0.43 + 0.81 * t)
            };
            let tangent = axis + bend * (4. - 8. * t);
            let cross = wing + wing.length() * twist * n * t;
            let mut normal = tangent.cross(cross).normalize_or_zero();
            if normal.dot(n) < 0. {
                normal = -normal;
            }
            if normal == Vec3::ZERO {
                normal = n;
            }
            let base = self.points.len() as u32;
            // Keep the pointed apex without the almost degenerate second
            // triangle. This cap is shared by all grass and sedge tiers.
            if mat == BLADE && k == rows {
                let n = (normal + Y * 0.26).normalize_or_zero();
                self.points.push([
                    center.x, center.y, center.z, n.x, n.y, n.z, 0., 1., ink, mat,
                ]);
                self.indices.extend([last, last + 1, base]);
                break;
            }
            let curl = if mat == BROAD { 0.48 } else { 0.31 };
            for s in [-1., 1.] {
                let q = center + cross * (s * width);
                let face = (normal - wing.normalize() * s * curl + Y * 0.26).normalize_or_zero();
                let pigment = ink * (0.92 + 0.077 * s + 0.08 * arc);
                self.points
                    .push([q.x, q.y, q.z, face.x, face.y, face.z, s, t, pigment, mat]);
            }
            if k > 0 {
                self.indices
                    .extend([last, last + 1, base + 1, last, base + 1, base]);
            }
            last = base;
        }
    }
    fn stalk(&mut self, p: Vec3, q: Vec3, d: Vec3, width: f32, lod: usize) {
        self.leaf(p, q, Vec3::ZERO, d * width, 1, STEM, 0.87);
        if lod < 2 {
            self.leaf(p, q, Vec3::ZERO, d.cross(Y) * width, 1, STEM, 1.05);
        }
    }
}
fn blades(m: &mut Geometry, kind: usize, form: usize, lod: usize) {
    let mut g = Rng::new(world::mix(0x4d4541444f57 + form as u64));
    let cultivar = form % 3;
    let count = match kind {
        0 => [16, 10, 6][lod],
        1 => [10, 7, 4][lod],
        2 => [9, 6, 4][lod],
        _ => [6, 4, 3][lod],
    };
    let broad = kind >= 2;
    let thick = match kind {
        0 => [0.028, 0.021, 0.032][cultivar],
        1 => [0.018, 0.022, 0.027][cultivar],
        2 => [0.048, 0.033, 0.065][cultivar],
        _ => 0.063,
    } * [1., 1.39, 2.12][lod];
    let spread = match kind {
        0 => [0.48, 0.32, 0.54][cultivar],
        1 => [0.29, 0.43, 0.34][cultivar],
        2 => [0.37, 0.27, 0.51][cultivar],
        _ => 0.34,
    };
    for j in 0..count {
        let angle = j as f32 * GOLD + g.sym() * 0.23 + 1.3 * form as f32;
        let d = ray(angle);
        let side = d.cross(Y);
        let trim = if j == 0 { 1. } else { g.range(0.44, 1.03) };
        let openness = g.range(0.34, 1.08);
        let root = d * (0.058 * openness) - Y * 0.054;
        let drift = if kind == 0 && cultivar == 1 {
            Vec3::Z * 0.20
        } else {
            Vec3::Z * 0.035
        };
        let tall = match kind {
            0 => 1.03,
            1 => 0.68,
            2 => 0.90,
            _ => 0.41,
        };
        let tip = root
            + d * (spread * openness)
            + drift * trim
            + Y * (tall * trim * (1.15 - 0.26 * openness));
        // The taller, outer blades bow gently above their tips. Shorter
        // inner blades remain more erect and catch the side light.
        let bend = Y * (spread * g.range(0.19, 0.46)) - d * (spread * 0.185 * openness)
            + side * g.sym() * 0.039;
        let size = thick * g.range(0.84, 1.25);
        let wing = side * size + d * (g.sym() * size * 0.34);
        let gain = g.range(0.78, 1.21);
        let mat = if kind > 2 || (broad && cultivar == 2) {
            BROAD
        } else {
            BLADE
        };
        let rows = if mat == BLADE {
            // Preserve the outline of three arching blades even when the
            // other distant blades fit the width of a single pixel.
            [4, if j < 3 { 3 } else { 2 }, if j < 3 { 2 } else { 1 }][lod]
        } else {
            [5, 3, 2][lod]
        };
        m.leaf(root, tip, bend, wing, rows, mat, gain);
    }
}
// A closed spike, an open panicle and a loose spray of paired spikelets.
fn inflorescence(m: &mut Geometry, form: usize, lod: usize) {
    let slender = form % 3;
    let tall = form < 6;
    let flowers = if tall { 2 } else { 1 };
    for stem in 0..flowers {
        let d = ray(form as f32 + stem as f32 * GOLD);
        let side = d.cross(Y);
        let top = d * 0.104 + Y * (0.80 - stem as f32 * 0.24);
        let axis = Y * 0.243 + d * (0.033 + slender as f32 * 0.042);
        m.stalk(-Y * 0.045, top, d, [0.006, 0.009, 0.014][lod], lod);
        // Sedges carry green spikes. Bright flowers are limited to actual
        // pollinator patches by the elevation and soil rules in placement.
        let color = if tall { GRAIN } else { BROAD };
        let size = [0.031, 0.017, 0.021][slender] * [1., 1.37, 1.84][lod];
        m.leaf(
            top,
            top + axis,
            d * 0.018,
            side * size,
            [6, 3, 2][lod],
            color,
            1.,
        );
        if lod < 2 {
            m.leaf(
                top,
                top + axis,
                d * 0.018,
                d * size,
                [4, 3][lod],
                color,
                0.86,
            );
            for j in 0..[11, 5][lod] {
                let t = j as f32 / [11., 5.][lod];
                let dir = ray(j as f32 * GOLD);
                let root = top + axis * t + d * 0.072 * t * (1. - t);
                let wing = dir.cross(Y);
                let spread = ([0.04, 0.12, 0.074][slender]) * (1. - 0.73 * t);
                let end = root + dir * spread + Y * (0.064 + 0.035 * t);
                m.leaf(
                    root,
                    end,
                    dir * 0.014,
                    wing * if tall { 0.009 } else { 0.019 },
                    [3, 1][lod],
                    color,
                    1.18 - 0.39 * t,
                );
                if lod == 0 && slender != 1 {
                    m.leaf(
                        end,
                        end + Y * 0.066 + dir * 0.019,
                        Vec3::ZERO,
                        wing * 0.0029,
                        1,
                        GRAIN,
                        1.25,
                    );
                }
            }
        }
    }
}
fn petals(m: &mut Geometry, center: Vec3, phase: f32, r: f32, ink: f32, lod: usize) {
    let count = if ink == CREAM {
        [11, 8, 6][lod]
    } else {
        [6, 5, 4][lod]
    };
    let bell = ink == BELL;
    for j in 0..count {
        let a = phase + TAU * j as f32 / count as f32;
        let d = ray(a);
        let swing = 0.18 * (2. * a).cos();
        let lift = if bell { -1.29 + swing } else { 0.2 + swing };
        let arc = if bell {
            d * 0.34 + Y * 0.12
        } else {
            Y * (0.13 + 0.065 * (3. * a).sin())
        };
        let w = if ink == CREAM { 0.28 } else { 0.5 };
        let wing = d.cross(Y) * r * w * [1., 1.1, 1.34][lod];
        m.leaf(
            center,
            center + (d + Y * lift) * r,
            arc * r,
            wing,
            [4, 2, 2][lod],
            ink,
            0.96 + 0.12 * a.sin(),
        );
    }
    if !bell {
        for j in 0..[6, 4, 3][lod] {
            let d = ray(j as f32 * GOLD);
            m.leaf(
                center,
                center + (d * 0.23 + Y * 0.31) * r,
                Y * r * 0.12,
                d.cross(Y) * r * 0.23,
                [2, 1, 1][lod],
                POLLEN,
                0.98,
            );
        }
    }
}
fn wildflowers(m: &mut Geometry, form: usize, lod: usize) {
    let d = ray(1.89 * form as f32);
    let top = Y * 0.87 + d * 0.18;
    let ink = [LEMON, CREAM, BELL][form % 3];
    m.stalk(-Y * 0.041, top, d, [0.011, 0.016, 0.023][lod], lod);
    for i in 0..[4, 3, 2][lod] {
        let t = 0.22 + i as f32 * 0.153;
        let dir = ray(i as f32 * 2.59);
        let center = top * t;
        m.leaf(
            center,
            center + dir * 0.28 + Y * 0.15,
            Y * 0.063,
            dir.cross(Y) * 0.071,
            [4, 3, 2][lod],
            BROAD,
            1.,
        );
    }
    if ink == BELL {
        for j in 0..[4, 3, 2][lod] {
            let dir = ray(j as f32 * GOLD);
            let root = top * (1. - j as f32 * 0.106);
            let end = root + dir * 0.13;
            m.leaf(root, end, Y * 0.031, dir.cross(Y) * 0.008, 2, STEM, 1.1);
            petals(m, end, j as f32 * GOLD, 0.097 - j as f32 * 0.01, ink, lod);
        }
    } else {
        petals(
            m,
            top,
            form as f32,
            if ink == LEMON { 0.17 } else { 0.213 },
            ink,
            lod,
        );
        if lod < 2 {
            let p = top * 0.62;
            let tip = p + Y * 0.19 + d.cross(Y) * 0.23;
            m.leaf(p, tip, Vec3::ZERO, d * 0.009, 1, STEM, 0.92);
            petals(m, tip, 0.16, 0.077, ink, lod);
        }
    }
}
fn low_shrubs(m: &mut Geometry, form: usize, lod: usize) {
    let v = form % 3;
    for j in 0..[4, 3, 2][lod] {
        let d = ray(j as f32 * GOLD + form as f32);
        let tip = d * 0.25 + Y * (0.71 - 0.12 * j as f32);
        m.stalk(-Y * 0.055, tip, d, [0.011, 0.015, 0.019][lod], lod);
        for k in 0..[3, 5, 7][v] {
            let dir = ray(k as f32 * TAU / [3., 5., 7.][v]);
            let base = tip * if v == 2 { 1. - 0.068 * k as f32 } else { 1. };
            let len = [0.28, 0.19, 0.18][v];
            let lift = if v == 2 { 0.169 } else { 0.021 };
            m.leaf(
                base,
                base + dir * len + Y * lift,
                Y * 0.09,
                dir.cross(Y) * [0.14, 0.084, 0.039][v],
                [4, 2, 2][lod],
                BROAD,
                1.2,
            );
        }
    }
}
pub(super) fn make(form: usize, lod: usize) -> Geometry {
    let mut m = Geometry {
        points: vec![],
        indices: vec![],
    };
    let family = form / 3;
    if form >= BUSH_FIRST {
        scrub::grow(&mut m, form - BUSH_FIRST, lod);
        return m;
    }
    if form >= BANK_FIRST {
        bank::grow(&mut m, form - BANK_FIRST, lod);
        return m;
    }
    blades(&mut m, family, form, lod);
    match family {
        1 | 2 => inflorescence(&mut m, form, lod),
        3 => wildflowers(&mut m, form, lod),
        4 => low_shrubs(&mut m, form, lod),
        _ => {}
    }
    m
}
