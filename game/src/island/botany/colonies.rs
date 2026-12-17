//! Island populations use the actual Cove coral, shell and stone generators.
//! Rotate and scale each specimen in its own local frame so the attachment
//! follows the new shelf, rather than importing a patch of Cove's old floor.
use super::super::habitat;
use super::*;
mod biomes;
use crate::scene::{
    env::{
        island_specimen,
        CoralForm::*,
        Specimen::{self, *},
    },
    Reef,
};
pub(crate) use biomes::drum;
pub(super) use biomes::regional;
pub(super) fn hues(i: usize, g: &mut Rng) -> (Vec3, Vec3, f32) {
    let d = BEDS[i];
    (rgb(d.pigment[g.below(6)]), rgb(d.tips[g.below(4)]), d.glow)
}
use glam::Quat;
#[derive(Clone, Copy)]
struct Habitat {
    reef: Reef,
    pigment: [u32; 6],
    tips: [u32; 4],
    crops: [Specimen; 7],
    edge: [Specimen; 4],
    glow: f32,
}
const BEDS: [Habitat; 7] = [
    Habitat {
        reef: Reef::Moonveil,
        pigment: [0x8052eb, 0xd4308f, 0x4078bf, 0x368db4, 0x713ca9, 0xc44dba],
        tips: [0x57ffee, 0x83eeff, 0xff9bed, 0xe3abff],
        crops: [
            Veil,
            Colony(Lace),
            Colony(Torch),
            Colony(Plume),
            Colony(Rose),
            Colony(Torch),
            Veil,
        ],
        edge: [Leaf, Jewel, Pen, Colony(Rose)],
        glow: 1.,
    },
    Habitat {
        reef: Reef::Lagoon,
        pigment: [0xf35133, 0xffb53f, 0x9e284c, 0xee6d2d, 0xf46078, 0x1db590],
        tips: [0xffe9ab, 0x9cffcd, 0xffc18e, 0xffe6d6],
        crops: [
            Colony(Antler),
            Colony(Rose),
            Colony(Lace),
            Colony(Antler),
            Colony(Torch),
            Colony(Table),
            Colony(Chalice),
        ],
        edge: [Colony(Dome), Colony(Rose), Jewel, Colony(Chalice)],
        glow: 0.38,
    },
    Habitat {
        reef: Reef::Kelp,
        pigment: [0xc1542d, 0x9faf4a, 0xe1793c, 0xe7cd71, 0xba242f, 0x679037],
        tips: [0xffdda1, 0xffb58b, 0xfdd871, 0xc4f16f],
        crops: [
            Colony(Plume),
            Colony(Lace),
            Colony(Plume),
            Colony(Chalice),
            Colony(Dome),
            Colony(Lace),
            Colony(Plume),
        ],
        edge: [Colony(Dome), Colony(Chalice), Colony(Rose), Colony(Chimney)],
        glow: 0.35,
    },
    Habitat {
        reef: Reef::Ember,
        pigment: [0xbf1020, 0xff6139, 0xfb9631, 0xc44657, 0xf53d26, 0xe94415],
        tips: [0xff964d, 0xffd17c, 0xff4e58, 0xffd986],
        crops: [
            Colony(Chimney),
            Colony(Torch),
            Colony(Lace),
            Colony(Antler),
            Colony(Chimney),
            Colony(Rose),
            Colony(Lace),
        ],
        edge: [Colony(Dome), Colony(Rose), Colony(Chimney), Colony(Chalice)],
        glow: 0.93,
    },
    Habitat {
        reef: Reef::Pacific,
        pigment: [0x336eae, 0x296e84, 0xd25070, 0x4cb9c2, 0x6385db, 0xee8458],
        tips: [0xffcbc6, 0x97fcff, 0xffe7c4, 0xbeccff],
        crops: [
            Colony(Table),
            Colony(Chalice),
            Colony(Table),
            Colony(Antler),
            Colony(Rose),
            Colony(Table),
            Colony(Dome),
        ],
        edge: [Colony(Dome), Colony(Rose), Colony(Torch), Colony(Chalice)],
        glow: 0.60,
    },
    Habitat {
        reef: Reef::Abyss,
        pigment: [0x2640a2, 0x048f96, 0x7932b1, 0x4261c2, 0x217f9a, 0x6639c2],
        tips: [0x7bfafe, 0x7effea, 0xff86c9, 0xb89bff],
        crops: [
            Colony(Plume),
            Pen,
            Bell,
            Colony(Chimney),
            Pen,
            Colony(Torch),
            Colony(Plume),
        ],
        edge: [Jewel, Bell, Leaf, Pen],
        glow: 1.,
    },
    Habitat {
        reef: Reef::Ruins,
        pigment: [0xc48445, 0x3d8a75, 0x10798b, 0x9b4c2b, 0xe3ab68, 0x7cb7a3],
        tips: [0xffe6b0, 0xffffde, 0xb1efd1, 0xb5f9fc],
        crops: [
            Colony(Antler),
            Colony(Chalice),
            Colony(Lace),
            Colony(Rose),
            Colony(Dome),
            Colony(Table),
            Colony(Plume),
        ],
        edge: [Colony(Rose), Colony(Dome), Colony(Plume), Colony(Lace)],
        glow: 0.48,
    },
];

fn bed() -> Habitat {
    BEDS[world::palette(world::active())]
}

// Grow a full Cove specimen on a mature shoulder out in the streamed
// world. The caller supplies the usable clearance of its limestone base.
pub(super) fn companion(
    m: &mut Mesh,
    id: usize,
    p: Vec3,
    span: f32,
    yaw: f32,
    family: f32,
    g: &mut Rng,
) {
    let bed = BEDS[id];
    let slot = (family * 7.).floor() as usize;
    let yaw = Quat::from_rotation_y(yaw);
    place(m, bed.crops[slot.min(6)], p, span, yaw, bed, g);
}

/// Grow a full specimen into a seaward lip. The shoulder, the crown
/// and its smaller recruits all lie inside the same reserved volume.
pub(crate) fn ledge(
    m: &mut Mesh,
    id: usize,
    p: Vec3,
    n: Vec3,
    span: f32,
    grove: ecology::Grove,
    g: &mut Rng,
) {
    let bed = BEDS[id];
    let axis = (n + Y * g.range(0.23, 0.56)).normalize_or_zero();
    let heading = grove.flow + g.sym() * 1.21;
    let frame = Quat::from_rotation_arc(Y, axis) * Quat::from_rotation_y(heading);
    let slot = ((grove.family * 7.).floor() as usize + g.below(3)) % 7;
    let foot = p - axis * (span * 0.055);
    let first = m.idx.len();
    place(m, bed.crops[slot], foot, span, frame, bed, g);
    // Shorter tendrils and tube worms grow in the shelter of the stalk.
    let (c, tip, light) = hues(id, g);
    let recruits = 4 + g.below(8);
    for j in 0..recruits {
        let a = GOLD * j as f32 + heading;
        let dir = frame * ray(a);
        let t = g.range(0.25, 0.51);
        let end = foot + (axis * g.range(0.29, 0.61) + dir * t) * span;
        let side = dir.cross(axis);
        let neck = (foot + end) * 0.5 - dir * span * t * 0.27;
        let w = span * g.range(0.009, 0.023);
        twig(m, foot, neck, w * 1.6, w, c * 0.49, c, CORAL);
        twig(m, neck, end, w, w * 1.19, c, tip, CORAL);
        twig(
            m,
            end,
            end + axis * w * 2. + side * w,
            w * 1.55,
            w * 0.83,
            tip,
            tip,
            CORAL,
        );
        for v in m.vtx.iter_mut().rev().take(11) {
            v.motion[3] = light * grove.glow;
        }
    }
    // Reserve the entire stand for wildlife. Swimmers can pass between
    // the arms. Use a tight swept cover including thin recruits and the
    // animated branch tips, leaving no free passage through a solid table.
    m.soft_block(foot + axis * (0.43 * span), 0.71 * span);
    ledge_surface(m, first, foot);
    super::water::skirt(m, p, n, span, heading, c, tip);
}

fn ledge_surface(m: &mut Mesh, first: usize, origin: Vec3) {
    const GRID: f32 = 0.098;
    let mut voxels = std::collections::HashMap::<[i32; 3], usize>::new();
    for tri in m.idx[first..].chunks_exact(3) {
        let a = &m.vtx[tri[0] as usize];
        let b = &m.vtx[tri[1] as usize];
        let c = &m.vtx[tri[2] as usize];
        let p = Vec3::from(a.p) - origin;
        let u = Vec3::from(b.p) - origin - p;
        let v = Vec3::from(c.p) - origin - p;
        let width = u
            .length_squared()
            .max(v.length_squared())
            .max((u - v).length_squared())
            .sqrt();
        let n = (width / GRID).ceil().max(1.) as i32;
        let swing = |v: &super::super::Vertex| {
            if (CORAL..CORAL + 0.01).contains(&v.mat) {
                1.124 * v.motion[0].abs()
            } else {
                0.
            }
        };
        // Each barycentric subtriangle is covered by its three sample
        // points, using the maximum edge length divided by sqrt(3).
        let extent = width * 0.578 / n as f32 + swing(a).max(swing(b)).max(swing(c)) + 0.001;
        for j in 0..=n {
            for i in 0..=n - j {
                let q = p + (u * (j as f32) + v * (i as f32)) / n as f32;
                let k = (q / GRID).round();
                let center = k * GRID;
                let r = q.distance(center) + extent;
                let index = *voxels.entry(k.as_ivec3().to_array()).or_insert_with(|| {
                    let id = m.blocks.len();
                    m.blocks.push((origin + center, r));
                    id
                });
                m.blocks[index].1 = m.blocks[index].1.max(r);
            }
        }
    }
}

// Sample at the growing tips. Within an ecotone neighbouring species can
// take root without interpolating unrelated coral shapes into one another.
fn local_bed(p: Vec3, slot: usize) -> Habitat {
    if world::active().generator < 3 {
        return bed();
    }
    let s = habitat::sample(p);
    let mut g = Rng::new(address(50, p.x, p.z, slot));
    let mut pick = g.f32();
    for (i, w) in s.weights.into_iter().enumerate() {
        pick -= w;
        if pick <= 0. {
            return BEDS[i];
        }
    }
    BEDS[s.dominant()]
}

fn field_color(col: [f32; 4]) -> Vec3 {
    // Cove supplies linear color, while the island vertex format stores sRGB.
    vec3(
        col[0].max(0.).sqrt(),
        col[1].max(0.).sqrt(),
        col[2].max(0.).sqrt(),
    )
}
// Static specimens keep all four motion components. Use the fractional
// material slots between rigid coral and the 6.03125 jelly pass instead.
pub(super) fn tissue(family: u8) -> f32 {
    CORAL + family as f32 / 1024.
}

fn surface_kind(kind: Specimen) -> f32 {
    match kind {
        Colony(Antler | Table) => tissue(1),
        Colony(Lace) | Veil => tissue(2),
        Colony(Plume) | Leaf | Pen => tissue(3),
        Jewel | Bell => tissue(4),
        Colony(Chimney | Chalice) => tissue(5),
        Colony(Torch | Rose) => tissue(6),
        Colony(Dome) => tissue(7),
        Scallop | Dollar | Turban => SHELL,
        Rock(_, _) => CORAL,
    }
}

#[test]
fn reef_colony_materials_cannot_overlap_jellies_or_shells() {
    for bed in BEDS {
        for specimen in bed.crops.into_iter().chain(bed.edge) {
            let mat = surface_kind(specimen);
            match specimen {
                Scallop | Dollar | Turban => assert_eq!(mat, SHELL),
                _ => assert!((CORAL..CORAL + 0.01).contains(&mat)),
            }
        }
    }
    for family in 0..=7 {
        assert_eq!((tissue(family) - CORAL) * 1024., family as f32);
    }
}

fn place(m: &mut Mesh, kind: Specimen, p: Vec3, r: f32, tilt: Quat, dye: Habitat, g: &mut Rng) {
    let material = surface_kind(kind);
    let shell = material == SHELL;
    let pigment = dye.pigment[g.below(6)];
    let tip = dye.tips[g.below(4)];
    let (v, i) = island_specimen(kind, g.next_u64(), pigment, tip);
    let first = m.vtx.len() as u32;
    let h = v.iter().map(|v| v.pos[1]).fold(0.001f32, f32::max);
    let radius = v
        .iter()
        .map(|v| v.pos[0] * v.pos[0] + v.pos[2] * v.pos[2])
        .fold(0.001f32, f32::max)
        .sqrt();
    let width = if shell { r } else { r / (h.max(radius * 1.32)) };
    let height = if shell { r } else { (r / h).min(width * 1.29) };
    let stretch = vec3(width, height, width);
    let tone = g.range(0.91, 1.08);
    let intensity = if p.y < -17. { 1. } else { dye.glow };
    // Layered Acropora need a low, spreading stony base. The old
    // cylinder from the profile view reads as a black pillar up close.
    // Bend the entire colony together to preserve the polyp attachments.
    let table = matches!(kind, Colony(Table));
    let direction = ray(tone * 41.);
    let bone = rgb(pigment).lerp(rgb(tip), 0.38);
    for node in v {
        let mut local = Vec3::from(node.pos) * stretch;
        let t = (local.y / r).clamp(0., 1.);
        let mut normal = Vec3::from(node.nrm) / stretch;
        if table {
            let turn = local.dot(direction) / r;
            let scale = 0.59 + 0.11 * (tone * 31.).sin();
            let skew = 0.14 - 0.27 * t;
            let u = t * 4.81;
            local = local.with_y(local.y * scale + turn * r * skew);
            local += direction * (r * 0.122 * t * u.sin());
            let drift = 0.122 * (u.sin() + u * u.cos());
            normal.y =
                (normal.y - normal.dot(direction) * drift) / (scale - 0.27 * turn - drift * skew);
            normal -= direction * (normal.y * skew);
        }
        let pos = p + tilt * local;
        let n = tilt * normal.try_normalize().unwrap_or(Y);
        let y = (local.y / r).clamp(0., 1.);
        let polyp = if matches!(
            kind,
            Colony(Plume) | Veil | Jewel | Colony(Torch) | Pen | Bell
        ) {
            1.
        } else {
            0.79
        };
        let light = (node.sway[3] * polyp * intensity).clamp(0., 1.);
        let mut color = field_color(node.col) * tone;
        if matches!(kind, Colony(Rose)) {
            let stain = (0.26 + 0.31 * (1. - t * 2.4).clamp(0., 1.))
                * (0.91 + 0.09 * (local.dot(direction) * 19. / r + t * 22.).cos());
            color = color.lerp(bone, stain);
        }
        if table {
            let radial = local.with_y(0.).length() / r;
            let trunk = (1. - radial * 3.1).clamp(0., 1.);
            let ribs = (t * 41. + 15. * local.dot(direction) / r).cos();
            color = color.lerp(bone, (0.27 + 0.45 * trunk) * (0.91 + 0.09 * ribs));
        }
        if !shell {
            // Variegation follows the skeleton in the frame of the colony.
            let u = local.dot(direction) / r;
            let v = local.dot(direction.cross(Y)) / r;
            let ripple = (u * 17. + v * 3. + y * 9.).sin();
            let bands = (21. * y + 5. * u + 1.8 * ripple).cos();
            let mineral = (0.5 + 0.5 * bands).powi(4);
            let ridge = if matches!(kind, Colony(Dome | Chalice | Rose)) {
                0.31
            } else {
                0.11
            };
            color = color.lerp(bone, ridge * mineral)
                * (0.914 + 0.081 * ripple + 0.056 * bands + 0.17 * y);
        }
        m.v(
            pos,
            n,
            color,
            material,
            if shell {
                0.99
            } else {
                0.62 + 0.38 * (y * 2.28).min(1.)
            },
        );
        if !shell {
            let mut motion = node.sway;
            motion[0] = (motion[0] * width * 0.38).min(0.25);
            motion[3] = light;
            m.motion(motion);
        }
    }
    m.idx.extend(i.into_iter().map(|k| first + k));
    if table && r > 0.62 {
        // Branchlets encrust the lower flanks, hiding the axial support
        // while leaving the raised plates readable through the gaps.
        for j in 0..12 {
            let a = j as f32 * GOLD + tone * TAU;
            let d = ray(a);
            let side = d.cross(Y);
            let run = 0.19 + 0.063 * (a * 4.9).sin();
            let root = p + tilt * (d * r * 0.10);
            let joint = root + tilt * (r * (d * run + Y * (0.099 + 0.066 * (a * 3.).cos())));
            twig(
                m,
                root,
                joint,
                r * 0.036,
                r * 0.018,
                bone * 0.62,
                bone,
                CORAL,
            );
            for sign in [-1., 1.] {
                let end = joint
                    + tilt * (r * (side * 0.06 * sign + Y * (0.069 + 0.042 * a.cos()) + d * 0.055));
                twig(m, joint, end, r * 0.022, r * 0.012, bone, rgb(tip), CORAL);
            }
        }
    }
}
// A keyed local boulder serves as a holdfast. Derive its crown from the
// displaced vertices, so a plant never floats above the stone's actual top.
fn boulder(m: &mut Mesh, p: Vec3, shape: Vec3, dye: Habitat, g: &mut Rng, detail: bool) -> Vec3 {
    let (v, i) = island_specimen(Rock(dye.reef, detail), g.next_u64(), 0, 0);
    let first = m.vtx.len() as u32;
    let mut best = -f32::INFINITY;
    let mut anchor = p;
    let tint = g.range(0.88, 1.18);
    let spin = Quat::from_rotation_y(TAU * g.f32());
    for vert in v {
        let d = Vec3::from(vert.pos);
        let n = spin * (Vec3::from(vert.nrm) / shape).try_normalize().unwrap_or(Y);
        let score = d.y - 0.92 * (d.x * d.x + d.z * d.z);
        let q = p + spin * (d * shape);
        if score > best {
            best = score;
            anchor = q;
        }
        let lit = (0.73 + 0.45 * d.y).clamp(0.3, 1.);
        m.v(q, n, field_color(vert.col) * tint, 1., lit);
    }
    m.idx.extend(i.into_iter().map(|k| first + k));
    if shape.y > 0.25 {
        m.block(p, shape.min_element() * 0.91);
    }
    anchor
}
fn safe_height(p: Vec3) -> f32 {
    // Keep the shore swim, both routes across the ledge and the sea arch clear.
    let mut top = -0.78;
    let line = if p.x < 0. {
        54.
    } else {
        54. - 3. * (p.x / 39.).min(1.)
    };
    if (p.z - line).abs() < 2.6 || ((p.x + 54.).abs() < 2.3 && p.z >= 36.) {
        top = -3.72;
    }
    if (p.x - 52.).abs() < 2.7 && p.z < 41. {
        top = -4.3;
    }
    if world::active().generator >= 3
        && p.z > 51.
        && p.z < 88.
        && ((p.z - 54.) - p.x.abs()).abs() < 4.8
    {
        top = -4.48;
    }
    top - p.y
}
// Find attachment points on the actual displaced flanks. A colony on a
// steep face grows outward at its foot and then turns towards the light.
fn settle(m: &mut Mesh, stone: std::ops::Range<usize>, center: Vec3, r: f32, slot: usize) {
    let dye = local_bed(center + Y * r, slot);
    let crown = [0.93, 0.72, 0.49, 0.24, 0.56, 0.39, 0.66, 0.27];
    let n = if r > 1.33 { 8 } else { 4 };
    for (j, &lift) in crown[..n].iter().enumerate() {
        let mut g = Rng::new(address(36, center.x, center.z, j));
        let a = 1.26 + j as f32 * GOLD + g.sym() * 0.36;
        let slope = ray(a) * (1.14 - lift * 0.63) + Y * lift;
        let mut cost = f32::INFINITY;
        let mut foot = center;
        let mut normal = Y;
        for v in &m.vtx[stone.clone()] {
            let p = Vec3::from(v.p);
            let d = (p - center) / r;
            let s = d.distance_squared(slope) - 0.16 * d.dot(slope);
            if s < cost {
                cost = s;
                foot = p;
                normal = Vec3::from(v.n);
            }
        }
        let h = (r * g.range(0.48, 0.94)).min(safe_height(foot) * 0.89);
        if h < 0.25 || foot.y < terrain::rock_top(foot.x, foot.z) {
            continue;
        }
        let axis = (slope.normalize() + normal * 0.4 + Y * 0.71).normalize();
        let q = foot - axis * h * 0.09;
        let spin = Quat::from_rotation_y(g.sym() * 0.73);
        let frame = Quat::from_rotation_arc(Y, axis) * spin;
        if j == 0 || j == 1 || j == 5 {
            let form = if j == 0 {
                dye.crops[(slot + 3) % 7]
            } else {
                dye.edge[g.below(4)]
            };
            place(m, form, q, h * 1.12, frame, dye, &mut g);
        } else if j == 2 || j == 7 {
            let a = rgb(dye.pigment[g.below(6)]);
            let b = rgb(dye.tips[g.below(4)]);
            fan(
                m,
                q,
                axis * h,
                frame * Vec3::X * h * 0.67,
                a,
                b,
                false,
                &mut g,
            );
        } else if j == 3 {
            grass(m, q, h * 0.79, &mut g);
        } else {
            let c = rgb(dye.pigment[g.below(6)]);
            let tip = rgb(dye.tips[g.below(4)]);
            for k in 0..3 {
                let t = k as f32 / 3.;
                let offset = axis * (0.08 + t * 0.23) + Y * (t - 0.35) * 0.36;
                plate(
                    m,
                    q + h * offset,
                    h * (0.57 - 0.28 * t),
                    c,
                    tip,
                    a + t * GOLD,
                    dye.glow > 0.8,
                );
            }
        }
    }
}
fn head(m: &mut Mesh, p: Vec3, desired: f32, slot: usize, foreground: bool) {
    if ecology::reserved(p + Y * desired * 0.42, desired * 1.19) {
        return;
    }
    if p.y > -1.52 || p.y < -28. || ((p.x - 39.).hypot(p.z - 51.) < 7.) {
        return;
    }
    let mut g = Rng::new(address(30, p.x, p.z, slot));
    let dye = local_bed(p + Y * desired * 0.67, slot);
    let h = desired.min(safe_height(p) * 0.98);
    if h < 0.48 {
        return;
    }
    let near = foreground && h > 1.4;
    let r = h * if near {
        g.range(0.39, 0.51)
    } else {
        g.range(0.29, 0.43)
    };
    let size = vec3(r * g.range(0.95, 1.18), r, r * g.range(0.83, 1.13));
    let start = m.vtx.len();
    let center = p + Y * r * 0.057;
    let cap = boulder(m, center, size, dye, &mut g, near);
    if near {
        settle(m, start..m.vtx.len(), center, r, slot);
    }
    let form = if foreground {
        dye.crops[slot % 7]
    } else {
        dye.crops[g.below(7)]
    };
    let growth = (h - (cap.y - p.y)).max(0.22);
    let yaw = if foreground {
        g.sym() * 0.56
    } else {
        g.f32() * TAU
    };
    let tilt = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(g.sym() * 0.18);
    let foot = cap - Y * (growth * 0.09);
    place(m, form, foot, growth, tilt, dye, &mut g);
    // Additional low settlers stand on exposed substrate, with offsets chosen
    // independently of the centre colony's complexity.
    for j in 0..if foreground { 6 } else { 3 } {
        let mut g = Rng::new(address(31, p.x, p.z, j));
        let a = j as f32 * GOLD + g.sym() * 0.31;
        let d = ray(a);
        let q = p + d * r * g.range(1.02, 1.67);
        let q = root(q.x, q.z);
        if q.y > -1.1 || (q.y - p.y).abs() > 1.8 {
            continue;
        }
        let s = r * g.range(0.5, 1.16).min(1.05);
        let s = s.min(safe_height(q) * 0.72);
        if s < 0.14 {
            continue;
        }
        if foreground && j == 0 {
            let form = dye.edge[g.below(4)];
            place(
                m,
                form,
                q - Y * 0.05 * s,
                s * 1.24,
                Quat::from_rotation_y(a),
                dye,
                &mut g,
            );
        } else if j == 1 {
            let c = rgb(dye.pigment[g.below(6)]);
            let tip = rgb(dye.tips[g.below(4)]);
            let b = boulder(m, q, vec3(s * 0.66, s * 0.47, s * 0.56), dye, &mut g, false);
            for k in 0..4 {
                let u = k as f32 / 4.;
                let r = s * (0.57 - u * 0.29);
                plate(
                    m,
                    b + Y * s * (u * 0.41 - 0.061) + ray(a + k as f32) * r * 0.26,
                    r,
                    c,
                    tip,
                    a + k as f32 * GOLD,
                    dye.glow > 0.8,
                );
            }
        } else {
            if j == 2 && foreground {
                let c = rgb(dye.pigment[g.below(6)]);
                let tip = rgb(dye.tips[g.below(4)]);
                fan(
                    m,
                    q,
                    Y * s * 1.19,
                    d * s * 0.68,
                    c,
                    tip,
                    dye.glow > 0.8,
                    &mut g,
                );
            }
            for _ in 0..4 {
                let t = q + ray(g.f32() * TAU) * g.range(0.04, 0.36) * s;
                let ground = root(t.x, t.z);
                if ground.y < -1. {
                    grass(m, ground, s * g.range(0.26, 0.63), &mut g);
                }
            }
        }
    }
}

// Planar patches in the surge zone contain shell drifts and a few scattered
// turban shells. Align the domes and opening of each shell to the local bed.
fn shellbars(m: &mut Mesh) {
    for i in 0..27 {
        let mut g = Rng::new(address(32, 0., 0., i));
        let (x, z) = match i {
            0 => (0.04, 51.59),
            1 => (-0.88, 52.09),
            2 => (0.32, 53.19),
            3 => (-0.36, 49.82),
            4..=15 => (g.range(-2.1, 2.), g.range(37., 58.)),
            _ => (g.range(-24., 24.), g.range(28., 47.)),
        };
        for j in 0..5 {
            let mut r = Rng::new(address(33, x, z, j));
            let theta = GOLD * j as f32 + r.sym() * 0.23;
            let center = vec3(x, 0., z) + ray(theta) * (j as f32 * 0.24);
            let p = root(center.x, center.z);
            if p.y > 0.28 || p.y < -11. {
                continue;
            }
            let up = vec3(
                p.y - terrain::rock_top(p.x + 0.11, p.z),
                0.11,
                p.y - terrain::rock_top(p.x, p.z + 0.11),
            )
            .normalize();
            if up.y < 0.87 {
                continue;
            }
            let q = Quat::from_rotation_arc(Y, up) * Quat::from_rotation_y(theta);
            let s = r.range(0.082, 0.176);
            let (kind, size) = match j {
                0 => (Dollar, s * 1.64),
                1 | 4 => (Turban, s * 0.74),
                _ => (Scallop, s * 1.16),
            };
            place(m, kind, p - Y * 0.007, size, q, bed(), &mut r);
        }
    }
}

/// A shell or sea star washed into a sand channel. Fit it against the
/// same fine triangles that provide the swimmer's floor.
pub(crate) fn tidepool(m: &mut Mesh, p: Vec3, n: Vec3, bed: usize, g: &mut Rng) {
    if n.y > 0.91 && g.chance(0.18) {
        let r = g.range(0.18, 0.38);
        let start = (m.vtx.len(), m.idx.len());
        let color = rgb([0xda522c, 0xb94061, 0xe89a3f, 0xea8f64][g.below(4)]);
        starfish(m, p, r, color, g);
        if m.vtx[start.0..]
            .iter()
            .any(|v| (p.y - v.p[1]).abs() > 0.52 * r)
        {
            m.vtx.truncate(start.0);
            m.idx.truncate(start.1);
        }
        return;
    }
    let kind = match g.below(6) {
        0 => Dollar,
        1 | 2 => Turban,
        _ => Scallop,
    };
    let r = if matches!(kind, Turban) {
        g.range(0.086, 0.176)
    } else {
        g.range(0.114, 0.247)
    };
    let frame = Quat::from_rotation_arc(Y, n) * Quat::from_rotation_y(g.f32() * TAU);
    place(m, kind, p - n * 0.008, r, frame, BEDS[bed], g);
}

pub(super) fn islands(m: &mut Mesh) {
    // The densest shoulders frame multiple sight lines, leaving broad angular
    // gaps for the kelp bed, shoreline and the descent to the shaft.
    for (i, (x, z, h)) in [
        (-4.1f32, 49.3, 4.31),
        (-2.86, 47.2, 2.35),
        (-5.97, 46.21, 3.21),
        (-3.45, 50.6, 2.),
        (-6.6, 50.6, 3.39),
        (3.82, 50.34, 4.28),
        (3.33, 47.65, 2.48),
        (5.5, 46.42, 2.86),
        (6.67, 49., 3.87),
        (3.01, 51.6, 1.45),
        (-7.93, 45., 3.6),
        (8.6, 45., 3.4),
        (-5.7, 42., 3.22),
        (-9.3, 42.1, 3.16),
        (-2.5, 41.7, 1.82),
        (1.8, 41.3, 1.81),
        (5.41, 41.8, 2.27),
        (7.4, 41.9, 2.8),
        (-1.82, 44.45, 1.58),
        (2.06, 46.04, 1.42),
        (-11.1, 49.41, 3.45),
        (10.1, 50.9, 2.88),
        (-13.1, 52.61, 3.61),
        (13.14, 55.55, 2.47),
        (-8.4, 57.3, 4.52),
        (8.12, 58.75, 3.82),
        (-2.22, 60.82, 2.46),
        (6.16, 64.3, 3.95),
        (-4.32, 65., 3.78),
        (-1.86, 61.88, 2.7),
        (-27., 46., 3.2),
        (26.1, 50.55, 3.81),
        (30.1, 45.45, 3.82),
        (28.9, 40.23, 3.18),
        (35.2, 39., 4.12),
        (42., 38.5, 4.71),
        (48., 41., 3.83),
        (53., 46., 4.62),
        (51., 56., 4.22),
        (45., 62., 3.7),
        (38., 64.1, 3.8),
        (32., 62., 3.81),
        (-50., 35.2, 3.17),
        (-57., 34., 3.66),
        (-56.4, 28., 4.1),
        (-48., 24.43, 4.16),
        (46., 12., 3.6),
        (58., 13., 3.52),
        (48., 22., 3.71),
        (58., 21., 4.12),
        (-12.7, 40.1, 3.89),
        (-10.8, 39.2, 2.93),
        (-8.6, 37.88, 3.44),
        (-7.2, 39.12, 4.24),
        (-5.29, 38.12, 4.12),
        (-4.74, 36.13, 2.8),
        (-3.8, 37.47, 2.21),
        (-1.58, 36.24, 2.01),
        (4.2, 36.79, 2.88),
        (2.53, 35.89, 1.78),
        (3.52, 38.1, 3.74),
        (7.7, 38.21, 4.83),
        (9.48, 37.76, 3.96),
        (10.82, 41.33, 3.53),
        (13.5, 40.7, 4.51),
        (-13.3, 44., 4.35),
        (13.21, 44.83, 4.32),
        (-11.58, 45.73, 3.74),
    ]
    .into_iter()
    .enumerate()
    {
        let mut g = Rng::new(address(34, x, z, 0));
        let foreground = i < 20 || i >= 50;
        let d = if foreground { 0.26 } else { 0.82 };
        let p = root(x + g.sym() * d, z + g.sym() * d);
        // Irregular fore-reef spurs rise close to the surface on the two
        // shoulders of the sand channel. The lower inboard edges give the
        // schools a winding open lane between them.
        let height = match i {
            0 | 5 => safe_height(p) * g.range(0.71, 0.81),
            2 | 7 | 10 | 13 | 16 | 51 | 57 | 61 | 64 => safe_height(p) * g.range(0.91, 1.),
            4 | 8 | 11 | 12 | 17 | 53 | 54 | 60 => safe_height(p) * g.range(0.78, 0.92),
            _ => h * g.range(0.9, 1.11),
        };
        let height = if world::active().generator >= 5 && !foreground {
            let s = habitat::column(p.x, p.z);
            let grove = ecology::grove(world::active().seed, p, Y, &s);
            if !g.chance(0.38 + 0.61 * grove.cover) {
                continue;
            }
            height * (0.56 + grove.age * 0.81)
        } else {
            height
        };
        head(m, p, height, i, foreground || i % 4 == 0);
    }
    // Independent twenty-metre tiles continue around the back of the island.
    // Perturbed pocket positions leave stretches of untouched sand.
    for i in -4..4 {
        for j in -4..4 {
            let x = i as f32 * 20.;
            let z = j as f32 * 20.;
            for n in 0..3 {
                let mut g = Rng::new(address(35, x, z, n));
                let a = x + g.range(0.3, 19.7);
                let b = z + g.range(0.3, 19.7);
                if (b > 30. && b < 69. && a.abs() < 16.)
                    || (a * 0.86).hypot(b) > 76.
                    || a.hypot(b) < 32.
                {
                    continue;
                }
                let p = root(a, b);
                if ecology::reserved(p, 5.) {
                    continue;
                }
                if world::active().generator >= 5 {
                    let s = habitat::column(p.x, p.z);
                    if !g.chance(0.12 + ecology::grove(world::active().seed, p, Y, &s).canopy) {
                        continue;
                    }
                }
                let s = g.range(1.31, 4.03);
                if n == 0 || g.chance(0.19) {
                    head(m, p, s, n, false)
                } else if p.y < -2.1 && p.y > -18. {
                    let r = (s * 0.46).min(safe_height(p) * 0.47);
                    if r < 0.16 {
                        continue;
                    }
                    let dye = local_bed(p + Y * r, n);
                    let rock = boulder(m, p, vec3(r * 1.16, r * 0.73, r), dye, &mut g, false);
                    for k in 0..3 {
                        let angle = k as f32 * GOLD;
                        let base = rock + ray(angle) * r * 0.25 - Y * 0.21 * r;
                        let c = rgb(dye.pigment[g.below(6)]);
                        let t = rgb(dye.tips[g.below(4)]);
                        let h = g.range(0.42, 0.93) * r;
                        if k == 1 {
                            fan(
                                m,
                                base,
                                Y * h * 1.6,
                                ray(angle) * h,
                                c,
                                t,
                                dye.glow > 0.8,
                                &mut g,
                            );
                        } else {
                            stack(m, base, h, c, t, dye.glow > 0.8, &mut g);
                        }
                    }
                }
            }
        }
    }
    // Amber fronds grow between the spurs on the green-water islands. The
    // other habitats keep their own canopy shapes at the entrance.
    if bed().reef == Reef::Kelp {
        for (x, z) in [
            (-7.1, 48.1),
            (-8.3, 45.2),
            (-12., 43.1),
            (-4.67, 40.33),
            (4.56, 41.3),
            (6., 48.2),
            (9.8, 45.),
            (11.3, 42.6),
            (-11., 58.),
            (10., 57.6),
        ] {
            for j in 0..5 {
                let mut g = Rng::new(address(37, x, z, j));
                let p = root(x + g.sym() * 1.33, z + g.sym() * 1.48);
                let h = safe_height(p) * g.range(0.63, 0.95);
                if h > 1.2 {
                    kelp(m, p, h, &mut g);
                }
            }
        }
    }
    shellbars(m);
}

pub(super) fn wall(m: &mut Mesh, p: Vec3, outward: Vec3, s: f32, g: &mut Rng) {
    let dye = if world::active().generator >= 3 {
        local_bed(p, 7)
    } else {
        BEDS[5]
    };
    let r = s * g.range(0.6, 0.92);
    let center = p - outward * 0.02;
    let cap = boulder(m, center, vec3(r, r * 0.71, r), dye, g, false);
    let q = Quat::from_rotation_arc(Y, (Y * 0.54 - outward).normalize());
    let t = Quat::from_rotation_y(g.sym() * 0.55);
    let point = center - outward * r * 0.69;
    let kind = [
        Bell,
        Pen,
        Veil,
        Colony(Lace),
        Colony(Torch),
        Colony(Plume),
        Colony(Rose),
    ][g.below(7)];
    place(m, kind, point, s * 1.35, q * t, dye, g);
    for j in 0..3 {
        let q = cap + ray(GOLD * j as f32) * s * 0.25 - Y * r * 0.37;
        place(
            m,
            if j == 0 { Bell } else { Leaf },
            q,
            r * g.range(0.54, 1.15),
            Quat::from_rotation_y(GOLD * j as f32),
            dye,
            g,
        );
    }
}
