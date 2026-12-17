//! Soft shoots share a mesh with the rest of the island, with fine
//! silhouettes defined in a local frame by vegetation.wgsl. The material
//! number identifies the leaf arrangement. Its fraction varies per shoot.
//! The midrib stays attached to its parent while the margins flutter.
use super::*;
use crate::island::upland::{self, Kind::*};

pub(super) const SEDGE: f32 = 7.;
const OATS: f32 = 8.;
pub(super) const FERN: f32 = 9.;
pub(super) const LAUREL: f32 = 10.;
pub(super) const FIR: f32 = 11.;
pub(super) const PALM: f32 = 12.;
pub(super) const THORN: f32 = 13.;
pub(super) const BEECH: f32 = 14.;
pub(super) const IVY: f32 = 15.;
pub(super) const CEDAR: f32 = 16.;

pub(super) fn shoot(
    m: &mut Mesh,
    p: Vec3,
    end: Vec3,
    bend: Vec3,
    wing: Vec3,
    tint: Vec3,
    style: f32,
    g: &mut Rng,
) {
    let axis = end - p;
    let Some(across) = wing.try_normalize() else {
        return;
    };
    let Some(mut face) = across.cross(axis).try_normalize() else {
        return;
    };
    if face.y < 0. {
        face = -face;
    }
    let droop = g.range(0.17, 0.42);
    let twist = g.sym() * 0.52;
    let index = 1 + g.below(42);
    let variant = style + index as f32 / 96.;
    let rows = if style == BEECH || style == IVY {
        6
    } else if style == PALM {
        12
    } else if style == FERN {
        7
    } else if style == FIR || style == CEDAR {
        3
    } else {
        4
    };
    let flex = if style == BEECH || style == IVY {
        0.19
    } else if style == PALM {
        0.63
    } else if style == FERN {
        0.45
    } else {
        0.34
    };
    for k in 0..=rows {
        let t = k as f32 / rows as f32;
        let f = 4. * t * (1. - t);
        let stem = p + axis * t + bend * f;
        let normal = (face
            + (axis.normalize() * (t - 0.5) * bend.length() / axis.length().max(0.0001) * 3.5))
            .normalize_or_zero();
        // The scanned masks already taper at both ends. Preserve their
        // profile while pulling shadow casters in towards the petiole.
        let width = if style == FIR || (style == CEDAR && index > 8) {
            (0.53 + 0.57 * f.sqrt()) * (1.14 - 0.29 * t)
        } else if (style == IVY || style == BEECH) && index > 4 {
            (0.48 + 0.61 * f.sqrt()) * (1.18 - 0.25 * t)
        } else if style == SEDGE && index < 18 {
            0.48 + 0.40 * f.sqrt() + 0.38 * t
        } else if style == IVY {
            (0.04 + f.powf(0.64)) * (1.56 - 1.26 * t)
        } else if style == BEECH {
            (0.015 + f.powf(0.6)) * (1.19 - 0.28 * t)
        } else {
            (0.045 + 0.955 * f.sqrt()) * (1.17 - 0.48 * t)
        };
        let c = tint * (0.54 + 0.59 * t + 0.14 * f);
        for side in [-1., 0., 1.] {
            let droop = droop * (if style == PALM { 1.35 } else { 1. });
            let d = side * (twist * (t - 0.43) - side * droop);
            let pos = stem + (wing * side + normal * d * wing.length()) * width;
            let n = (normal + across * (side * (0.34 + droop) - twist * t)).normalize();
            let ink = c * (1. + 0.1 * side - 0.03 * side * side);
            let tip = node(
                m,
                pos,
                n,
                ink,
                variant,
                side,
                t,
                (t + 0.21 * f * side * side) * flex,
            );
            if side > -1. && k > 0 {
                stitch(m, tip, 3);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Foliage shares the terrain bind group, vertex/fragment interface
    // and noise functions. Compile the assembled shader even without a GPU.
    #[test]
    fn island_vegetation_materials_validate_with_terrain() {
        use wgpu::naga::{
            front::wgsl,
            valid::{Capabilities, ValidationFlags, Validator},
        };
        let source = crate::island::render::SHORE_SOURCE.join("\n");
        let module = wgsl::parse_str(&source)
            .unwrap_or_else(|err| panic!("{}", err.emit_to_string(&source)));
        Validator::new(ValidationFlags::all(), Capabilities::empty())
            .validate(&module)
            .unwrap_or_else(|err| panic!("{}", err.emit_to_string(&source)));
    }

    #[test]
    fn every_shoot_has_an_attached_root_and_stable_material() {
        let p = vec3(141., 11., -172.);
        for style in [FERN, LAUREL, FIR, PALM, THORN, BEECH, IVY, CEDAR] {
            for seed in [0, 1, 405, 693417, u64::MAX] {
                let mut g = Rng::new(seed);
                let mut m = Mesh::default();
                shoot(
                    &mut m,
                    p,
                    p + vec3(1., 0.7, -0.4),
                    Y * 0.61,
                    Vec3::Z * 0.36,
                    rgb(0x56862b),
                    style,
                    &mut g,
                );
                assert!(m.blocks.is_empty() && m.soft.is_empty());
                assert_eq!(Vec3::from(m.vtx[1].p), p);
                assert_eq!(m.vtx[1].aux, 0.);
                let tag = m.vtx[0].motion[2];
                assert_eq!(tag.round(), style);
                assert!((1.0..=42.).contains(&(tag.fract() * 96.).round()));
                for v in &m.vtx {
                    assert_eq!((v.mat, v.motion[2], v.motion[3]), (LEAF, tag, -7.));
                    assert!(Vec3::from(v.n).is_normalized() && Vec3::from(v.p).is_finite());
                    assert!(
                        (-1.0..=1.).contains(&v.motion[0]) && (0.0..=1.).contains(&v.motion[1])
                    );
                }
                assert!(m.idx.iter().all(|&k| (k as usize) < m.vtx.len()));
            }
        }
    }
    #[test]
    fn crag_and_meadow_growth_are_soft_at_every_slope() {
        for seed in [0, 1, 405, 693417, u64::MAX] {
            let mut g = Rng::new(seed);
            let mut m = Mesh::default();
            for pitch in [0.013, 0.26, 0.65, 0.83, 0.97] {
                let n = vec3(1. - pitch, pitch, 0.).normalize();
                let p = vec3(12., 4., 3.);
                let color = rgb(0x7d8851);
                cascade(&mut m, p, n, 1.3, &mut g);
                fringe(&mut m, p, n, 1.4, &mut g);
                brake(&mut m, p, 1.6, true, &mut g);
                blades(&mut m, p, n, 0.66, Vec3::Z, color, true, &mut g);
                blades(&mut m, p, n, 0.24, Vec3::X, color, false, &mut g);
            }
            assert!(m.blocks.is_empty() && m.soft.is_empty());
            for style in [OATS, SEDGE] {
                assert!(m.vtx.iter().any(|v| v.motion[2].round() == style));
            }
            for v in &m.vtx {
                assert_eq!((v.mat, v.motion[3]), (LEAF, -7.));
                assert!(Vec3::from(v.n).is_normalized() && Vec3::from(v.p).is_finite());
            }
            assert!(m.idx.iter().all(|&k| (k as usize) < m.vtx.len()));
        }
    }
}

// Young round-tipped rosette leaves have a variable section and a
// shallow cup. Rolled margins catch the sun along a narrow, torn lip.
pub(super) fn curled(
    m: &mut Mesh,
    p: Vec3,
    delta: Vec3,
    breadth: Vec3,
    arch: f32,
    c: Vec3,
    style: f32,
    flex: f32,
) {
    let Some(across) = breadth.try_normalize() else {
        return;
    };
    let Some(mut n) = delta.cross(across).try_normalize() else {
        return;
    };
    if n.y < 0. {
        n = -n;
    }
    let axis = delta.normalize();
    let phase = (p.x * 2.5 + p.z * 1.93 + delta.x * 9.5).sin();
    for k in 0..=5 {
        let t = k as f32 * 0.2;
        let wave = 4. * t * (1. - t);
        let width = if style == PETAL {
            (0.035 + wave.sqrt()) * (0.44 + 0.87 * t) + 0.38 * t.powi(3)
        } else {
            (0.015 + wave.powf(0.76)) * (1.15 - t * 0.37)
        };
        let core = p + delta * t + Y * arch * wave + breadth * phase * 0.23 * t * t;
        for x in [-1., 0., 1.] {
            let fold = if style == PETAL { 0.36 } else { -0.24 };
            let roll = x * (x * fold + phase * (t - 0.3) * 0.35);
            let slope =
                (n + (t - 0.5) * axis * 0.7 - across * (fold * x * 1.7 + phase * 0.15)).normalize();
            let point = core + width * (breadth * x + n * breadth.length() * roll);
            let ink = c * (0.54 + t * 0.53 + wave * 0.22 - 0.083 * x * x + 0.05 * phase * x);
            let i = node(m, point, slope, ink, style, x, t, flex * (0.11 + 0.89 * t));
            if k > 0 && x > -1. {
                stitch(m, i, 3);
            }
        }
    }
}

// A spray of individual needle tips or forked fern leaves on a cliff
// ledge. The first row is sunk into the actual rock triangle.
pub(super) fn fringe(m: &mut Mesh, p: Vec3, n: Vec3, h: f32, g: &mut Rng) {
    m.grow_at(p, |m| {
        let side = n.cross(Y).normalize_or_zero();
        let base = rgb(0x486642).lerp(rgb(0x8ea847), g.f32());
        for k in 0..8 {
            let u = k as f32 / 7.;
            let stem = p - n * 0.043 + side * h * g.sym() * 0.26;
            let fan = (side * (u * 2. - 1.) + n * 0.35).normalize_or_zero();
            let len = g.range(0.39, 1.16) * h;
            let axis = fan * 0.71 + Y * g.range(-1.14, 0.78);
            shoot(
                m,
                stem,
                stem + axis * len,
                (Y * 0.21 + n * 0.18) * len,
                fan.cross(Y) * len * 0.27,
                base * g.range(0.66, 1.24),
                FERN,
                g,
            );
        }
    });
}

// Crevice plants spill over the edge of ledges. Long downwind sprays
// shelter beneath a skirt of stiffer, outward-pointing shoots.
pub(super) fn cascade(m: &mut Mesh, p: Vec3, n: Vec3, h: f32, g: &mut Rng) {
    m.grow_at(p, |m| {
        let root = p - n * 0.028;
        let across = n.cross(Y).normalize_or_zero();
        let face = across.cross(Y) * -1.;
        let hue = rgb(0x3f682a).lerp(rgb(0x719448), g.f32());
        let extent = g.range(1.3, 3.7).min((p.y - 0.51) / h);
        for k in 0..12 {
            let side = g.sym();
            let reach = face + across * side;
            let height = if k < 5 {
                g.range(0.21, 0.67)
            } else {
                -g.range(0.44, 1.) * extent
            };
            let tip = root + h * (reach * g.range(0.32, 0.89) + Y * height);
            let bend = (face * g.range(0.21, 0.39) + Y * 0.26 + across * side * 0.29) * h;
            let width = (across - face * side) * h * g.range(0.21, 0.39);
            let tone = hue * g.range(0.76, 1.18);
            let style = if k < 5 {
                FIR
            } else if k % 3 == 0 {
                THORN
            } else {
                LAUREL
            };
            shoot(m, root, tip, bend, width, tone, style, g);
        }
    });
}

// A crown of divided leaves along an articulated stem, including old
// leaves now drooping beneath the newer shoots.
pub(super) fn brake(m: &mut Mesh, p: Vec3, h: f32, tree: bool, g: &mut Rng) {
    m.grow_at(p, |m| {
        // Erect sword ferns, a soft arch and a wide drooping shield.
        let form = variety(p, 0x46524f4e);
        let hue = rgb([0x5c913a, 0x89b448, 0x609446, 0x3b864e][g.below(4)]);
        let phase = g.f32() * TAU;
        let count = if tree { 21 } else { 10 };
        for k in 0..count {
            let t = k as f32 / count as f32;
            let d = ray(phase + GOLD * k as f32 + g.sym() * 0.23);
            let len = h * g.range(0.73, 1.22);
            let lift = if tree {
                -0.84 + 1.62 * t
            } else {
                0.11 + t * 0.72
            };
            let tip = p + len
                * (d * ([0.79, 1., 1.18][form] - 0.71 * t.powi(4))
                    + Y * (lift + [0.31, 0., -0.17][form]));
            let tint = rgb(0x214f39)
                .lerp(hue, 0.04 + t)
                .lerp(rgb(0xd0d975), 0.23 * t * t);
            let side = d.cross(Y);
            let bend = Y * len * g.range(0.24, 0.52) + side * g.sym() * len * 0.096;
            shoot(
                m,
                p,
                tip,
                bend,
                side * len * g.range(0.15, 0.25) * [0.73, 1., 1.33][form],
                tint,
                FERN,
                g,
            );
            if tree && k % 2 == 0 {
                // Withered leaves curl into a skirt underneath the active crown.
                let start = p - Y * h * g.range(0.025, 0.153);
                let end = start + (d * g.range(0.07, 0.22) - Y * g.range(0.24, 0.52)) * len;
                let twist = side * g.sym() * len * 0.032;
                let tint = rgb(0x5d4226).lerp(rgb(0x8e7b3e), g.f32());
                shoot(
                    m,
                    start,
                    end,
                    d * len * 0.092 + twist,
                    side * len * 0.061,
                    tint,
                    FERN,
                    g,
                );
            }
        }
    });
}

fn blades(
    m: &mut Mesh,
    p: Vec3,
    n: Vec3,
    h: f32,
    wind: Vec3,
    tint: Vec3,
    seeded: bool,
    g: &mut Rng,
) {
    m.grow_at(p, |m| {
        let phase = g.f32() * TAU;
        let radius = (h * 0.57).clamp(0.085, 0.32);
        let axis = n.lerp(Y, 0.77).normalize();
        for i in 0..2 {
            let d = ray(phase + i as f32 * 1.69);
            let side = n.cross(d).normalize_or_zero();
            let foot = p + (side.cross(n) * 0.41 - n * 0.28) * radius;
            let span = radius * g.range(0.78, 1.23);
            let top = h * g.range(0.68, 1.28);
            let style =
                if i == 0 && seeded { OATS } else { SEDGE } + (1 + g.below(42)) as f32 / 96.;
            let c = tint * g.range(0.74, 1.02);
            let flex = (0.85 * top).clamp(0.12, 0.81);
            for k in 0..=4 {
                let t = k as f32 * 0.25;
                let root =
                    foot + top * (axis * t + d * (0.09 * t + 0.45 * t * t) + wind * 0.31 * t * t);
                for x in [-1., 1.] {
                    let point = root + side * x * span * (0.69 + t * 0.41);
                    let normal = (n * 0.88 + d * (0.92 - 0.71 * t) + side * x * 0.47).normalize();
                    let idx = node(
                        m,
                        point,
                        normal,
                        c * (0.37 + 0.85 * t + 0.13 * (1. - x * t)),
                        style,
                        x,
                        t,
                        t * flex,
                    );
                    if k > 0 && x > 0. {
                        stitch(m, idx, 2);
                    }
                }
            }
        }
    });
}

// Ground-level succession. The primary banks are large plants. This layer
// joins their roots on sweeps of damp terrain and retreats from open stone,
// traffic, wind-scoured dune faces and the most arid patches of savanna.
pub(super) fn sward(m: &mut Mesh, isle: atoll::Island) {
    let first = m.vtx.len();
    let detail = world::mix(isle.seed ^ 0x4f41545322 ^ isle.id as u64) as u32;
    let wind = ray(isle.phase);
    let edge = isle.extent() - 5.;
    let budget = if atoll::islands(isle.seed).len() <= 3 {
        491_000
    } else {
        344_000
    };
    let spin = ray(isle.phase * 2.76);
    // A spiralling disk, combined with perpendicular trail shoulders,
    // distributes rare wide-bank sites before the first dense thicket.
    for i in 0..21500 {
        if m.vtx.len() - first + 310 > budget {
            break;
        }
        let mut g = Rng::new(pass_key(isle, 0x475241535322, i as u64));
        let d = ray(TAU * g.f32());
        let r = g.f32().sqrt();
        let cell = match i % 12 {
            0..=2 => {
                let line = upland::trail(isle, g.below(9));
                let k = g.below(7);
                let dir = (line[k + 1] - line[k]).cross(Y).normalize_or_zero();
                let side = if g.chance(0.5) { 1. } else { -1. };
                line[k].lerp(line[k + 1], g.f32()) + dir * side * (0.89 + r * r * 3.78)
            }
            3..=5 => upland::anchor(isle, g.below(6)) + d * r * 12.6,
            _ => ray(i as f32 * GOLD + g.sym() * 0.091) * r * edge,
        };
        let (u, v) = (cell.x, cell.z);
        if u.abs() < 1.42 || u.abs() < 4. && (v.abs() - 28.).abs() < 5. {
            continue;
        }
        let Some((origin, n)) = ground(isle.point(u, v, 0.), 0.57) else {
            continue;
        };
        if n.y < 0.65 {
            continue;
        }
        let kind = upland::zone(isle, u, v).kind;
        let (tall, damp, forest) = match kind {
            Savanna => (0.68, 0.73, false),
            Wildflowers => (0.34, 0.96, false),
            Grassland => (0.62, 1.0, false),
            AlpineMeadow => (0.36, 0.94, false),
            CloudForest | FernGully | OrchidWood => (0.48, 0.71, true),
            PineRidge => (0.29, 0.73, true),
            Sinkhole | CliffGarden | Limestone => (0.23, 0.58, true),
            Crags => (0.19, 0.3, false),
            SaltScrub | Dunes | PalmBay => (0.38, 0.52, false),
        };
        let tint = understory::color(kind);
        let a = spin.dot(origin);
        let b = spin.cross(Y).dot(origin);
        let drift = vnoise2(
            a * 0.16,
            b * 0.34 + 1.05 * vnoise2(a * 0.23, b * 0.26, detail),
            detail ^ 71,
        );
        if !g.chance((0.32 + drift * 1.29) * damp) {
            continue;
        }
        let pigment = tint
            .lerp(rgb(0xc8b97e), 0.45 * ramp(0.51, 0.93, drift))
            .lerp(rgb(0x416337), 0.57 * (1. - drift));
        // The seed sets ribbons of older, drier grass that bend in the
        // wind. Along the trail grazing pressure breaks the uniform verge.
        let exposure = vnoise2(a * 0.33 + drift, b * 0.58, detail ^ 625);
        let age = ramp(0.2, 0.82, exposure);
        let crop = ramp(0.21, 0.69, vnoise2(a * 0.63, b * 0.78, detail ^ 643));
        let along = wind + ray(g.f32() * TAU) * 0.57;
        let extent = g.range(0.51, 1.94);
        let cover = 1 + g.below(3) + (drift * 6.) as usize;
        for j in 0..cover {
            let s = j as f32 / cover as f32;
            let q = origin + (ray(g.f32() * TAU) * 0.43 + along * g.sym()) * s * extent;
            let Some((q, n)) = ground(q, 0.46) else {
                continue;
            };
            if n.y < 0.61 || (q.y - origin.y).abs() > 1.2 {
                continue;
            }
            let (x, z) = isle.local(q);
            let track = upland::path_wear(isle, x, z);
            if track >= upland::GRASS_TREAD
                || x.abs() < 1.33
                || crate::island::garrison::sites::wild_grass_blocked(q)
            {
                continue;
            }
            let h = (tall
                * (0.61 + 0.52 * age)
                * (1. - ramp(0., 0.41, track) * (1. - crop) * 0.83)
                * (1. - track * 0.84)
                * (1. - 0.49 * s)
                * g.range(0.65, 1.39)
                * (0.66 + 0.69 * drift))
                .max(0.092);
            let c = pigment * g.range(0.79, 1.05);
            if forest && j == 0 && track < 0.2 && g.chance(0.38) {
                brake(m, q - Y * 0.032, h * 1.61, false, &mut g);
            } else if !forest
                && j == 0
                && track < 0.44
                && crop > 0.49
                && g.chance(0.17 * crate::island::bloom_patch(q, n.y, isle.seed))
            {
                let petal = match kind {
                    Dunes | SaltScrub | PalmBay => rgb(0xe4b692),
                    AlpineMeadow | Crags => rgb(0x9383cc),
                    Wildflowers | Grassland => rgb(0xffbc46),
                    _ => rgb(0xe5d3a3),
                };
                herb(
                    m,
                    q - Y * 0.035,
                    (h * 1.19).clamp(0.22, 0.62),
                    petal,
                    &mut g,
                );
            } else {
                blades(
                    m,
                    q,
                    n,
                    h,
                    along,
                    c,
                    !forest && age > 0.56 && s < 0.48,
                    &mut g,
                );
            }
        }
    }
}
