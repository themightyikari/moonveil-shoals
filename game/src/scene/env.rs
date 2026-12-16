//! Deniz tabanı: kum, kayalar, deniz çayırı, yosun, mercanlar, resif sakinleri.
//! Hepsi işlemsel olarak üretilir; tek bir köşe/dizin arabelleğinde toplanır.

mod garden;
pub(crate) use garden::{island_specimen, Form as CoralForm, Specimen};
mod floors;
mod landmarks;
pub(crate) mod recovery;
pub mod residents;
pub use floors::SURFACE as FLOOR_SURFACE_INDICES;
pub(crate) mod wreck;
mod biomes;
pub mod bed;
use super::FLOOR_Y;
use crate::util::*;
use bytemuck::{Pod, Zeroable};
use glam::{Mat3, Mat4, Quat, Vec3};
use std::collections::HashMap;

/// env.wgsl'deki `SIn` ile aynı düzen (56 bayt).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct SceneVertex {
    pub pos: [f32; 3],
    pub nrm: [f32; 3],
    /// rgb + malzeme (0 kum, 1 kaya, 2 bitki, 3 mercan)
    pub col: [f32; 4],
    /// salınım ağırlığı, faz, hız
    pub sway: [f32; 4],
}

const SAND: f32 = 0.0;
const ROCK: f32 = 1.0;
const PLANT: f32 = 2.0;
const CORAL: f32 = 3.0;

#[derive(Clone, Copy, Debug)]
pub struct Obstacle {
    pub pos: Vec3,
    pub r: f32,
    pub coral: bool,
}

pub struct Scenery {
    pub verts: Vec<SceneVertex>,
    pub idx: Vec<u32>,
    /// İlk bu kadar dizin kum tabandır (gölge geçişinde çizilmez).
    pub floor_indices: u32,
    pub trails:[residents::Trail;7],
    pub solid_end:[u32;7],
    pub floors: [std::ops::Range<u32>;7],
    /// Permanent geometry in the shared acceleration structure. The next
    /// range is selected per reef and participates in the raster shadows.
    pub static_indices: u32,
    pub bare_indices: u32,
    /// Mutually exclusive, contiguous index ranges in Reef::ALL order.
    pub gardens: [std::ops::Range<u32>; 7],
    pub obstacles: Vec<Obstacle>,
    /// Palyaço balıklarının yuvası.
    pub anemone: Vec3,
}

/// Taban yüksekliği: yumuşak kum tepeleri; arkaya ve yanlara doğru yükselir.
pub fn floor_height(x: f32, z: f32) -> f32 {
    let dunes = (fbm2(x * 0.06 + 11.0, z * 0.06 + 5.0, 4, 77) - 0.5) * 2.4;
    let ripples = (fbm2(x * 0.3, z * 0.3, 2, 91) - 0.5) * 0.3;
    let back = smoothstep(-14.0, -52.0, z) * 8.0;
    // Below the far rim the channel falls into deep water. The last visible
    // contour is a broken shoulder, so the mesh boundary never cuts the sky.
    let channel = smoothstep(24., 49., -z) *
        (-3.2 + 4.8 * (fbm2(x*0.082, z*0.052, 3, 794)-0.5) + 1.8 * smoothstep(1.,14.,x.abs()));
    let back = back + channel - 10. * smoothstep(52.,69.,-z);
    let sides = smoothstep(18.0, 46.0, x.abs()) * 5.5;
    FLOOR_Y + dunes + ripples + back + sides
}

pub fn floor_normal(x: f32, z: f32) -> Vec3 {
    let e = 0.25;
    let dx = floor_height(x + e, z) - floor_height(x - e, z);
    let dz = floor_height(x, z + e) - floor_height(x, z - e);
    Vec3::new(-dx, 2.0 * e, -dz).normalize()
}

struct Mb {
    verts: Vec<SceneVertex>,
    idx: Vec<u32>,
}

impl Mb {
    fn v(&mut self, p: Vec3, n: Vec3, col: [f32; 3], mat: f32, sway: [f32; 4]) -> u32 {
        self.verts.push(SceneVertex { pos: p.to_array(), nrm: n.to_array(), col: [col[0], col[1], col[2], mat], sway });
        (self.verts.len() - 1) as u32
    }

    fn tri(&mut self, a: u32, b: u32, c: u32) {
        self.idx.extend_from_slice(&[a, b, c]);
    }

    fn quad(&mut self, a: u32, b: u32, c: u32, d: u32) {
        self.idx.extend_from_slice(&[a, b, c, a, c, d]);
    }
}

fn icosphere(level: u32) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let t = (1.0 + 5.0f32.sqrt()) / 2.0;
    let mut verts: Vec<Vec3> = [
        (-1.0, t, 0.0), (1.0, t, 0.0), (-1.0, -t, 0.0), (1.0, -t, 0.0),
        (0.0, -1.0, t), (0.0, 1.0, t), (0.0, -1.0, -t), (0.0, 1.0, -t),
        (t, 0.0, -1.0), (t, 0.0, 1.0), (-t, 0.0, -1.0), (-t, 0.0, 1.0),
    ]
    .iter()
    .map(|&(x, y, z)| Vec3::new(x, y, z).normalize())
    .collect();
    let mut faces: Vec<[u32; 3]> = vec![
        [0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11],
        [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8],
        [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9],
        [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1],
    ];
    for _ in 0..level {
        let mut cache: HashMap<(u32, u32), u32> = HashMap::new();
        let mut next = Vec::with_capacity(faces.len() * 4);
        let mut mid = |a: u32, b: u32, verts: &mut Vec<Vec3>| -> u32 {
            let key = (a.min(b), a.max(b));
            *cache.entry(key).or_insert_with(|| {
                verts.push(((verts[a as usize] + verts[b as usize]) * 0.5).normalize());
                (verts.len() - 1) as u32
            })
        };
        for f in &faces {
            let ab = mid(f[0], f[1], &mut verts);
            let bc = mid(f[1], f[2], &mut verts);
            let ca = mid(f[2], f[0], &mut verts);
            next.push([f[0], ab, ca]);
            next.push([f[1], bc, ab]);
            next.push([f[2], ca, bc]);
            next.push([ab, bc, ca]);
        }
        faces = next;
    }
    (verts, faces)
}

/// Konumları verilmiş kapalı bir ağ için yumuşak, dışa bakan normaller.
fn smooth_normals(pos: &[Vec3], faces: &[[u32; 3]], center: Vec3) -> Vec<Vec3> {
    let mut n = vec![Vec3::ZERO; pos.len()];
    for f in faces {
        let (a, b, c) = (pos[f[0] as usize], pos[f[1] as usize], pos[f[2] as usize]);
        let fnorm = (b - a).cross(c - a);
        for i in f {
            n[*i as usize] += fnorm;
        }
    }
    n.iter()
        .zip(pos)
        .map(|(n, p)| {
            let mut v = n.normalize_or_zero();
            if v == Vec3::ZERO {
                v = (*p - center).normalize_or_zero();
            }
            if v.dot(*p - center) < 0.0 {
                v = -v;
            }
            v
        })
        .collect()
}

mod geology;
mod court;
mod marble;
mod jade;
mod galley;
mod kelp;
mod atoll;
mod bommies;
mod albatross;
mod lagoon;
mod caldera;
mod firegarden;
mod nautilus;
mod trench;
mod nightgarden;
mod whalefall;
use trench::height as abyss_height;
use caldera::height as ember_height;
mod tidepool;
mod outrigger;
use lagoon::height as lagoon_height;
use atoll::height as atoll_height;
mod salvage;
mod canopy;
use kelp::height as kelp_height;
use court::height as court_height;

fn rock(mb: &mut Mb, obstacles: &mut Vec<Obstacle>, x: f32, z: f32, r: f32, scale: Vec3, seed: u32, level: u32, sink: f32) {
    let center = Vec3::new(x, floor_height(x, z) + r * scale.y * (1.0 - sink) * 0.55, z);
    if residents::in_lane(x,z,1.3*r*scale.max_element()) {return;}
    if level > 1 {
        geology::outcrop(mb, center, r * scale, seed);
        obstacles.push(Obstacle { pos: center, r: r * scale.max_element() * 1.05, coral: false });
    } else {
        geology::rubble(mb, center, r * scale, seed, level);
    }
}

/// Yol boyunca kesiti değişen boru: mercan dalları, anemon kolları.
#[allow(clippy::too_many_arguments)]
fn tube(mb: &mut Mb, path: &[Vec3], radius: &[f32], sides: u32, col: &dyn Fn(f32) -> [f32; 3], mat: f32, sway: &dyn Fn(f32) -> [f32; 4], cap: bool) {
    let n = path.len();
    if n < 2 {
        return;
    }
    let mut prev_normal = {
        let t = (path[1] - path[0]).normalize_or_zero();
        let a = if t.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
        t.cross(a).normalize_or_zero()
    };
    let start = mb.verts.len() as u32;
    for i in 0..n {
        let tangent = if i == 0 {
            path[1] - path[0]
        } else if i == n - 1 {
            path[n - 1] - path[n - 2]
        } else {
            path[i + 1] - path[i - 1]
        }
        .normalize_or_zero();
        // Çerçeveyi yol boyunca burulmadan taşı.
        let mut normal = (prev_normal - tangent * prev_normal.dot(tangent)).normalize_or_zero();
        if normal == Vec3::ZERO {
            normal = tangent.any_orthonormal_vector();
        }
        prev_normal = normal;
        let binormal = tangent.cross(normal);
        let t = i as f32 / (n - 1) as f32;
        for s in 0..sides {
            let a = s as f32 / sides as f32 * TAU;
            let dir = normal * a.cos() + binormal * a.sin();
            mb.v(path[i] + dir * radius[i], dir, col(t), mat, sway(t));
        }
    }
    for i in 0..n as u32 - 1 {
        for s in 0..sides {
            let s1 = (s + 1) % sides;
            mb.quad(start + i * sides + s, start + i * sides + s1, start + (i + 1) * sides + s1, start + (i + 1) * sides + s);
        }
    }
    if cap {
        let tip = path[n - 1];
        let dir = (path[n - 1] - path[n - 2]).normalize_or_zero();
        let c = mb.v(tip + dir * radius[n - 1] * 0.6, dir, col(1.0), mat, sway(1.0));
        let base = start + (n as u32 - 1) * sides;
        for s in 0..sides {
            mb.tri(base + s, base + (s + 1) % sides, c);
        }
    }
}

/// İnce yaprak şeridi (deniz çayırı, yosun).
#[allow(clippy::too_many_arguments)]
fn ribbon(mb: &mut Mb, path: &[Vec3], width: &dyn Fn(f32) -> f32, facing: &dyn Fn(f32) -> Vec3, col: &dyn Fn(f32) -> [f32; 3], sway: &dyn Fn(f32) -> [f32; 4]) {
    let n = path.len();
    let start = mb.verts.len() as u32;
    for i in 0..n {
        let t = i as f32 / (n - 1) as f32;
        let tangent = if i == 0 { path[1] - path[0] } else if i == n - 1 { path[n - 1] - path[n - 2] } else { path[i + 1] - path[i - 1] }.normalize_or_zero();
        let f = facing(t);
        let side = tangent.cross(f).normalize_or_zero();
        let normal = side.cross(tangent).normalize_or_zero();
        let w = width(t) * 0.5;
        mb.v(path[i] - side * w, normal, col(t), PLANT, sway(t));
        mb.v(path[i] + side * w, normal, col(t), PLANT, sway(t));
    }
    for i in 0..n as u32 - 1 {
        mb.quad(start + i * 2, start + i * 2 + 1, start + i * 2 + 3, start + i * 2 + 2);
    }
}

fn seagrass_patch(
    mb: &mut Mb,
    reef: crate::scene::Reef,
    cx: f32,
    cz: f32,
    radius: f32,
    count: u32,
    seed: u64,
) {
    let mut rng = Rng::new(seed);
    for _ in 0..count {
        let a = rng.range(0.0, TAU);
        let d = radius * rng.f32().sqrt();
        let (x, z) = (cx + a.cos() * d, cz + a.sin() * d * 0.7);
        let base = Vec3::new(
            x,
            floors::profile(reef, x, z, floor_height(x, z)) - 0.063,
            z,
        );
        let tuft = 0.72 + 0.34 * (x * 2.17 - z * 1.33).sin() + 0.22 * (z * 3.4 + x).cos();
        let h = rng.range(1.1, 3.1) * (1.0 - 0.35 * d / radius) * tuft;
        let lean = Vec3::new(rng.sym(), 0.0, rng.sym()) * rng.range(0.1, 0.5);
        // Reserve room for blade width, static lean and maximum current.
        // The shader's lateral displacement is at most (1.5 * 0.45 + 1.4) * w.
        let weight = 0.61 + 0.33 * h / 3.0;
        if residents::in_lane(x, z, 0.24 + h * lean.abs().max_element() + 2.075 * weight) {
            continue;
        }
        let segs = 13;
        let path: Vec<Vec3> = (0..=segs)
            .map(|i| {
                let t = i as f32 / segs as f32;
                base + Vec3::Y * h * t
                    + lean * h * t * t
                    + Vec3::X * (t * 0.101 * (t * 7.6 + x * 1.7).sin())
            })
            .collect();
        let face_a = rng.range(0.0, TAU);
        let facing = Vec3::new(face_a.cos(), 0.0, face_a.sin());
        let w0 = rng.range(0.07, 0.13);
        let hue = rng.f32();
        let (foot, stem, tip) = [
            (0x153420, 0x3c8d5b, 0x9fc94b),
            (0x46281d, 0x87492c, 0xd79844),
            (0x183d50, 0x247179, 0x98bdf6),
            (0x111a31, 0x174759, 0x49a3a2),
            (0x264b41, 0x3a846c, 0x7bb297),
            (0x344012, 0x788135, 0xc4a336),
            (0x1e3c23, 0x267960, 0x96aa61),
        ][reef as usize];
        let dark = mix3(hex(foot), hex(stem), hue * 0.37);
        let light = mix3(hex(stem), hex(tip), hue);
        let phase = rng.range(0.0, TAU);
        let speed = rng.range(0.7, 1.15);
        ribbon(
            mb,
            &path,
            &|t| w0 * (1.0 - 0.75 * t * t),
            &|t| Quat::from_rotation_y(t * 1.64 + 0.19 * (t * 11.).sin()) * facing,
            &|t| mix3(dark, light, t.powf(0.8)),
            &|t| [t * t * weight, phase, speed, 0.0],
        );
    }
}

fn kelp(mb: &mut Mb, x: f32, z: f32, height: f32, seed: u64) {
    let mut rng = Rng::new(seed);
    let base = Vec3::new(x, floor_height(x, z) - 0.1, z);
    let segs = 34;
    let lean = Vec3::new(rng.sym() * 0.12, 0.0, rng.sym() * 0.12);
    let wav = rng.range(0.0, TAU);
    let path: Vec<Vec3> = (0..=segs)
        .map(|i| {
            let t = i as f32 / segs as f32;
            base + Vec3::Y * height * t
                + lean * height * t * t
                + Vec3::new(
                    (t * 7.0 + wav).sin() * 0.14 * t,
                    0.0,
                    (t * 5.0 + wav).cos() * 0.1 * t,
                )
        })
        .collect();
    let twist0 = rng.range(0.0, TAU);
    let twist = rng.range(2.0, 4.5);
    let phase = rng.range(0.0, TAU);
    let speed = rng.range(0.5, 0.8);
    let w = rng.range(0.34, 0.52);
    let dark = hex(0x3b3a10);
    let light = hex(0x9a8a22);
    ribbon(
        mb,
        &path,
        &|t| w * (0.25 + 0.75 * (t * PI).sin().max(0.0).sqrt()) * (1.0 + 0.2 * (t * 31.0).sin()),
        &|t| {
            let a = twist0 + t * twist;
            Vec3::new(a.cos(), 0.0, a.sin())
        },
        &|t| mix3(dark, light, 0.25 + 0.75 * t),
        &|t| [t * t * 1.5, phase, speed, 0.0],
    );
}

pub fn anemone_home(reef: crate::scene::Reef) -> Vec3 {
    let (x, z) = [
        (3.34, -3.68),
        (-4.18, -3.63),
        (4.36, -3.66),
        (-3.13, -5.51),
        (3.28, -4.31),
        (-4.13, -2.57),
        (4.12, -2.96),
    ][reef as usize];
    Vec3::new(x, floors::profile(reef, x, z, floor_height(x, z)) + 0.91, z)
}

fn tide_pool(mb: &mut Mb, bed: floors::Bed, reef: crate::scene::Reef, seed: u64) {
    let i = reef as usize;
    let mut rng = Rng::new(seed * 101 + i as u64 * 59);
    let home = anemone_home(reef);
    let (base, up) = bed.anchor(mb, home.x, home.z, 0.);
    let (stalk, tip, star) = [
        (0xa8bc59, 0xffbfd1, 0xe17628),
        (0xbf471e, 0xfbb455, 0x953629),
        (0x7e43b2, 0x96ffec, 0xf1679b),
        (0x213260, 0x61cfed, 0xbb8563),
        (0xcd744c, 0xff9481, 0xd64945),
        (0x78694d, 0xe3a73a, 0xe5994e),
        (0xbd8855, 0x84ece0, 0xc57650),
    ][i];
    let crown = base + up * 0.36;
    tube(
        mb,
        &[base - up * 0.19, base + up * 0.13, crown, crown + up * 0.09],
        &[0.70, 0.51, 0.66, 0.58],
        36,
        &|t| mul3(hex(stalk), 0.21 + 0.54 * t),
        CORAL,
        &|_| [0.; 4],
        true,
    );
    let frame = Quat::from_rotation_arc(Vec3::Y, up);
    for k in 0..154 {
        let a = k as f32 * 2.39996;
        let radius = (k as f32 / 154.).sqrt();
        let dir = frame * Vec3::new(a.cos(), 0., a.sin());
        let root = crown + up * 0.034 + dir * (radius * 0.58);
        let len = rng.range(0.37, 0.98) * (1.08 - 0.24 * radius);
        let bend = dir * (0.38 + radius * 0.62) + Vec3::X * (0.14 * a.cos());
        let phase = rng.range(0., TAU);
        let path: Vec<_> = (0..=12)
            .map(|j| {
                let f = j as f32 / 12.;
                root + (up * f
                    + bend * f * f * 0.79
                    + up.cross(dir) * 0.16 * f * (phase + 6.2 * f).sin())
                    * len
            })
            .collect();
        let r: Vec<_> = (0..=12)
            .map(|j| {
                let f = j as f32 / 12.;
                0.045 - 0.024 * f + 0.03 * (-((f - 0.91) * 15.).powi(2)).exp()
            })
            .collect();
        tube(
            mb,
            &path,
            &r,
            7,
            &|t| {
                mix3(
                    mul3(hex(stalk), 0.42 + 0.69 * t),
                    hex(tip),
                    smoothstep(0.63, 1., t),
                )
            },
            PLANT,
            &|t| [t * t * 0.28, phase, 1.1 + radius * 0.51, 0.],
            true,
        );
    }
    for j in 0..2 + i % 3 {
        let side = if (i + j) % 2 == 0 { -1. } else { 1. };
        let x = side * rng.range(1.31, 4.51);
        let z = rng.range(-3.62, -1.27);
        let r = rng.range(0.17, 0.36);
        if residents::in_lane(x, z, 1.19 * r + 0.04) {
            continue;
        }
        let (p, n) = bed.anchor(mb, x, z, 0.);
        if (p - base).length() > 1.15 {
            starfish(mb, p, n, r, rng.range(0., TAU), hex(star));
        }
    }
    if reef == crate::scene::Reef::Kelp {
        for k in 0..9 {
            let x = if k % 2 == 0 { -13.1 } else { 14.5 };
            kelp(
                mb,
                x + rng.sym() * 1.12,
                -10. + rng.sym() * 2.,
                rng.range(7.42, 11.42),
                seed * 149 + k,
            );
        }
    }
}

/// Dönel yüzey. `profile`: (yarıçap, yükseklik).
fn lathe(mb: &mut Mb, profile: &[(f32, f32)], xf: Mat4, col: &dyn Fn(f32, f32) -> [f32; 3], mat: f32) {
    let sides = 64u32;
    let n = profile.len();
    let nm = Mat3::from_mat4(xf);
    let start = mb.verts.len() as u32;
    for i in 0..n {
        let (r, y) = profile[i];
        let (pr, py) = profile[i.saturating_sub(1)];
        let (nr, ny) = profile[(i + 1).min(n - 1)];
        // Profilin teğetine dik, dışa bakan yön.
        let (tr, ty) = (nr - pr, ny - py);
        let len = (tr * tr + ty * ty).sqrt().max(1e-6);
        let (nrm_r, nrm_y) = (ty / len, -tr / len);
        for s in 0..sides {
            let a = s as f32 / sides as f32 * TAU;
            let p = Vec3::new(a.cos() * r, y, a.sin() * r);
            let nn = Vec3::new(a.cos() * nrm_r, nrm_y, a.sin() * nrm_r);
            mb.v(xf.transform_point3(p), (nm * nn).normalize_or_zero(), col(i as f32 / (n - 1) as f32, a), mat, [0.0; 4]);
        }
    }
    for i in 0..n as u32 - 1 {
        for s in 0..sides {
            let s1 = (s + 1) % sides;
            mb.quad(start + i * sides + s, start + i * sides + s1, start + (i + 1) * sides + s1, start + (i + 1) * sides + s);
        }
    }
}

fn starfish(mb: &mut Mb, p: Vec3, up: Vec3, r: f32, spin: f32, color: [f32; 3]) {
    let frame = Quat::from_rotation_arc(Vec3::Y, up);
    let center = p + up * (0.027 + 0.093 * r);
    for i in 0..5 {
        let a = spin + TAU * i as f32 / 5.;
        let dir = frame * Vec3::new(a.cos(), 0., a.sin());
        let point = |f: f32| {
            center
                + r * (dir * f + up.cross(dir) * (0.109 * f * f * (a * 2.).sin()) - up * f * 0.059)
        };
        let path: Vec<_> = (0..=8).map(|j| point(j as f32 / 8.)).collect();
        tube(
            mb,
            &path,
            &[0.23, 0.20, 0.17, 0.142, 0.12, 0.092, 0.071, 0.053, 0.016].map(|k| k * r),
            10,
            &|t| mul3(color, 0.79 + 0.39 * t),
            CORAL,
            &|_| [0.; 4],
            true,
        );
        for j in 0..6 {
            let f = 0.18 + j as f32 * 0.127;
            let q = point(f) + up * r * (0.198 - 0.16 * f);
            tube(
                mb,
                &[q, q + up * 0.034 * r],
                &[r * 0.034, r * 0.016],
                6,
                &|_| mix3(color, hex(0xffeda2), 0.77),
                CORAL,
                &|_| [0.; 4],
                true,
            );
        }
    }
}

fn ridge_profile(reef: crate::scene::Reef) -> [(f32, f32, f32, Vec3); 13] {
    let rocks: [(f32, f32, f32, [f32; 3]); 13] = [
        (-12.0, -9.5, 3.3, [1.25, 1.0, 1.0]),
        (-8.3, -6.6, 1.7, [1.2, 0.75, 1.0]),
        (-14.6, -5.2, 1.4, [1.0, 0.8, 1.1]),
        (-16.5, -12.5, 2.6, [1.0, 1.5, 1.0]),
        (12.8, -10.8, 3.6, [1.15, 1.05, 1.0]),
        (9.2, -8.0, 2.0, [1.3, 0.7, 1.0]),
        (15.2, -6.2, 1.5, [1.0, 0.85, 1.0]),
        (17.5, -14.0, 2.9, [1.0, 1.6, 1.0]),
        (1.8, -18.0, 2.8, [1.6, 0.6, 1.0]),
        (-5.0, -21.0, 3.2, [1.5, 0.8, 1.0]),
        (7.5, -23.0, 3.4, [1.4, 0.9, 1.0]),
        (-22.0, -18.0, 4.2, [1.2, 1.3, 1.0]),
        (23.0, -20.0, 4.5, [1.2, 1.2, 1.0]),
    ];
    let k = reef as usize;
    std::array::from_fn(|i| {
        let (x, z, r, axes) = rocks[i];
        let a = i as f32 * 2.43 + k as f32 * 1.9;
        let scale = [0.92, 1.30, 0.91, 1.31, 0.47, 0.71, 0.57][k];
        let y = if i == 8 || i == 9 || (i == 10 && k == 4) {
            0.24
        } else {
            scale * (1. + 0.33 * a.cos())
        };
        let x = x + [0.52, -0.56, 0.19, -0.35, 1.5, 0.16, 0.62][k] * x.signum();
        let z = z + [0.34, -1.19, -0.21, -1.6, 0.24, 1.6, 0.13][k] * (i as f32 + 0.56).sin();
        (
            x + 0.96 * a.sin(),
            z + 1.56 * a.cos(),
            r,
            Vec3::from(axes) * Vec3::new(1. + 0.14 * a.sin(), y, 1.),
        )
    })
}
fn meadows(mb: &mut Mb, reef: crate::scene::Reef, seed: u64) {
    let k = reef as usize;
    let patches: [(f32, f32, f32, u32); 10] = [
        (-3.6, -7.8, 2.3, 110),
        (2.8, -10.5, 2.6, 120),
        (-15.5, -2.6, 2.0, 80),
        (15.8, -3.2, 2.2, 90),
        (7.2, -13.5, 2.4, 100),
        (-8.5, -13.5, 2.6, 110),
        (-9.8, 0.8, 1.7, 60),
        (10.8, 1.2, 1.8, 65),
        (-1.0, -15.0, 2.5, 90),
        (19.0, -9.0, 2.2, 70),
    ];
    for (i, (x, z, r, n)) in patches.iter().enumerate() {
        let f = i as f32 * 3.11 + k as f32 * 1.85;
        let mass = [1.12, 0.37, 0.56, 0.18, 0.53, 1.54, 0.69][k];
        seagrass_patch(
            mb,
            reef,
            x + 1.42 * f.cos(),
            z + 1.7 * f.sin(),
            r * (1. + 0.25 * f.sin()),
            (*n as f32 * mass * (0.92 + 0.29 * f.cos())) as u32,
            seed * 31 + i as u64 + 97 * k as u64,
        );
    }
}
fn reef_stone(mb: &mut Mb, r: crate::scene::Reef) {
    for (i, (x, z, radius, axes)) in ridge_profile(r).into_iter().enumerate() {
        let seed = 100 + i as u32 * 17 + 2003 * r as u32;
        let y = floors::profile(r, x, z, floor_height(x, z));
        let p = Vec3::new(x, y + radius * axes.y * 0.32, z);
        geology::formation(mb, r, p, axes * radius, seed);
    }
}

pub fn build(seed: u64) -> Scenery {
    let mut mb = Mb { verts: Vec::with_capacity(120_000), idx: Vec::with_capacity(400_000) };
    let mut obstacles = Vec::new();
    let mut rng = Rng::new(seed);

    // All passes select exactly one resident seabed.
    let (floors,trails,solid_end) = floors::build(&mut mb,seed);
    let floor_indices = mb.idx.len() as u32;

    // --- Kayalar -----------------------------------------------------------
    // Each layout supplies its own collision volumes in Walker::step.
    // Çakıllar.
    for i in 0..90 {
        let (x, z) = (rng.range(-17.0, 17.0), rng.range(-17.0, 3.5));
        let r = rng.range(0.07, 0.26);
        rock(&mut mb, &mut obstacles, x, z, r, Vec3::new(rng.range(1.0, 1.5), rng.range(0.45, 0.7), 1.0), 900 + i, 1, 0.5);
    }
    let shelf_start = mb.verts.len();
    geology::shelves(&mut mb, seed);

    // Lower the shared far rim to leave a visible opening under tidal arches
    // and a valley behind the temple. Keep DXR and the raster mesh coincident.
    for vertex in &mut mb.verts[shelf_start..] {
        if vertex.col[3] == ROCK {
            vertex.pos[1] -= 3.2 * smoothstep(16.,25.,-vertex.pos[2]);
        }
    }
    // --- Bitkiler ----------------------------------------------------------
    garden::refuges(&mut obstacles);
    let anemone_pos = anemone_home(crate::scene::Reef::Moonveil);

    court::build(&mut mb,seed);
    marble::build(&mut mb);
    galley::build(&mut mb);
    jade::build(&mut mb);
    kelp::build(&mut mb,seed);
    canopy::build(&mut mb,seed);
    salvage::build(&mut mb,seed);
    atoll::build(&mut mb,seed);
    bommies::build(&mut mb,seed);
    albatross::build(&mut mb,seed);
    lagoon::build(&mut mb,seed);
    tidepool::build(&mut mb,seed);
    outrigger::build(&mut mb,seed);
    caldera::build(&mut mb,seed);
    firegarden::build(&mut mb,seed);
    nautilus::build(&mut mb,seed);
    trench::build(&mut mb,seed);
    nightgarden::build(&mut mb,seed);
    whalefall::build(&mut mb,seed);
    let static_indices = mb.idx.len() as u32;
    wreck::build(&mut mb);
    biomes::build(&mut mb, seed);
    let regent = mb.verts.len();
    residents::build(&mut mb,crate::scene::Reef::Ruins);
    for v in &mut mb.verts[regent..] { v.col[3] += 10.; }
    let moss = mb.verts.len();
    residents::build(&mut mb,crate::scene::Reef::Kelp);
    for v in &mut mb.verts[moss..] { v.col[3] += 20.; }
    let skipper = mb.verts.len();
    residents::build(&mut mb,crate::scene::Reef::Pacific);
    for v in &mut mb.verts[skipper..] { v.col[3] += 30.; }
    let poppy = mb.verts.len();
    residents::build(&mut mb,crate::scene::Reef::Lagoon);
    for v in &mut mb.verts[poppy..] { v.col[3] += 40.; }
    let cinder=mb.verts.len();
    residents::build(&mut mb,crate::scene::Reef::Ember);
    for v in &mut mb.verts[cinder..] { v.col[3]+=50.; }
    let tuft=mb.verts.len();
    residents::build(&mut mb,crate::scene::Reef::Abyss);
    for v in &mut mb.verts[tuft..] { v.col[3]+=60.; }
    let bare_indices = mb.idx.len() as u32;
    let gardens = garden::populate(&mut mb, seed);
    Scenery { trails,solid_end,floors, static_indices, bare_indices, gardens, verts: mb.verts, idx: mb.idx, floor_indices, obstacles, anemone: anemone_pos }
}
