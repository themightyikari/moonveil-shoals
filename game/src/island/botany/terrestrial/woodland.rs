//! Details added only after the island has picked its stands. Each tree
//! gets its own random stream, separate from route selection and wildlife.
use super::*;
use crate::island::upland::Kind::{self, *};

const DETAIL: u64 = 0x524f4f5446414e;
const SPECIMEN: u64 = 0x434f415354504e;
const DRESSING_LIMIT: usize = 52_000;
const RIDGE: u64 = 0x5249444745504e;

// Forest and coastal candidates can consume a whole island's stand budget
// before reaching its mountain. Give the pass, meadow edge and summit
// their own stream. A tree only takes root where the actual walking mesh
// supports its footprint, outside trails, cave mouths and existing stands.
pub(super) fn ridge(m: &mut Mesh, isle: atoll::Island, start: usize, source: usize) {
    use crate::island::upland;
    let prior = m.specimen_pines.len() - start;
    let mut tally = [0; 5];
    let mut g = Rng::new(pass_key(isle, RIDGE, 0));
    let number = 10 + g.below(8);
    let wind = ray(isle.phase);
    for i in 0..920 {
        if m.specimen_pines.len() - start >= number {
            break;
        }
        let mut rng = Rng::new(pass_key(isle, RIDGE, 1 + i));
        let centre = upland::anchor(isle, [3, 4, 2, 3][(i % 4) as usize]);
        let loc = centre + ray(rng.f32() * TAU) * rng.range(2.79, 23.);
        let (u, v) = (loc.x, loc.z);
        let kind = upland::zone(isle, u, v).kind;
        let h = match kind {
            PineRidge => rng.range(5.7, 10.9),
            AlpineMeadow => rng.range(3.7, 7.3),
            Crags => rng.range(3.6, 6.7),
            _ => continue,
        };
        tally[0] += 1;
        if reserve(isle, u, v) || sample(isle, u, v).trail > 0.16 {
            continue;
        }
        tally[1] += 1;
        let site = isle.point(u, v, 0.);
        let (p, n) = terrain::bed_contact(site.x, site.z);
        if n.y < 0.71
            || p.y < 1.3
            || crate::island::temples::reserved(p)
            || crate::island::garrison::sites::street(p)
            || ecology::reserved(p + Y * h * 0.37, h * 0.53)
        {
            continue;
        }
        tally[2] += 1;
        if m.blocks.iter().any(|(q, r)| {
            (p.y - q.y).abs() < 3.
                && (p - *q).with_y(0.).length_squared() < (r + h * 0.31 + 0.8).powi(2)
        }) {
            continue;
        }
        tally[3] += 1;
        let angle = (-wind.x).atan2(-wind.z) + rng.range(-1.28, 1.28);
        let Some(foot) = settle(p, h, angle, |q, crown| {
            let (x, z) = isle.local(crown);
            if sample(isle, x, z).trail > 0.24
                && terrain::floor(crown.x, crown.z) + 2.63 > p.y + h * 0.19
            {
                return None;
            }
            let (q, n) = terrain::bed_contact(q.x, q.z);
            (n.y > 0.48 && q.y > 0.61).then_some(q.y)
        }) else {
            continue;
        };
        tally[4] += 1;
        let blocks = m.blocks.len();
        m.specimen_pines.push((foot, h, angle));
        for j in 0..13 {
            let t = (j as f32 * 0.22 + 0.07) / h;
            m.block(
                p + h * (Y * t + wind * 0.055 * t * t),
                h * (0.033 - 0.019 * t),
            );
        }
        m.tree_record(pass_key(isle, RIDGE, 1+i), m.vtx.len(), blocks, p, h, "Pine", Some(m.specimen_pines.len()-1));
    }
    eprintln!("Pine ridge island {} gen {} conifers {} replaced {}; mountain/free/grade/space/rooted {:?}",isle.id,world::active().generator,source,prior,tally);
}

// The imported pine is 8.625 m tall, its bend is mostly toward -Z. The
// trunk centre at walking height sits off the root pivot. Account for that
// shift, then sink the outermost root tips against the actual land mesh.
pub(super) fn study_pine(
    isle: atoll::Island,
    p: Vec3,
    n: Vec3,
    h: f32,
    wind: Vec3,
    i: u64,
) -> Option<(Vec3, f32, f32)> {
    let mut g = Rng::new(pass_key(isle, SPECIMEN, i));
    if n.y < 0.73 || !g.chance(if h < 3.9 { 0.58 } else { 0.91 }) {
        return None;
    }
    let angle = (-wind.x).atan2(-wind.z) + g.range(-1.12, 1.12);
    let base = settle(p, h, angle, |pos, crown| {
        let (u, v) = isle.local(crown);
        if reserve(isle, u, v) && sample(isle, u, v).trail > 0.2 {
            // A tall crown may overhang a lower path. Keep low branches
            // clear and continue to reject any trunk rooted on the tread.
            if p.y + h * 0.21 < terrain::floor(crown.x, crown.z) + 2.52 {
                return None;
            }
        }
        ground(pos, 0.55).map(|(q, _)| q.y)
    })?;
    Some((base, h, angle))
}

fn settle(
    p: Vec3,
    h: f32,
    angle: f32,
    mut contact: impl FnMut(Vec3, Vec3) -> Option<f32>,
) -> Option<Vec3> {
    let scale = h / 8.625;
    let foot = p - glam::Quat::from_rotation_y(angle) * vec3(0.09, 0., -0.155) * scale;
    let mut sink = 0.037 * scale;
    for spoke in 0..8 {
        let ray = ray(spoke as f32 * TAU / 8.);
        let y = contact(foot + ray * (1.22 * scale), foot + ray * (h * 0.337))?;
        sink = sink.max(p.y - y - 0.042 * scale);
        // On mountain slopes, bury the downhill roots up to the collar.
        // A steeper break needs the procedural tree with a longer trunk.
        if sink > 0.84 * scale || y - p.y > 1.02 * scale {
            return None;
        }
    }
    Some(foot - Y * sink)
}

fn bark(m: &mut Mesh, first: usize, wood: f32) {
    for v in &mut m.vtx[first..] {
        if v.mat == BARK {
            v.motion = [wood, 0., 0., -8.];
        }
    }
}

// Replace each floating fruit with a stem, green calyx and ridged husk.
// The parent tree used seven rings of eight vertices for this fruit. Keep
// the same footprint so even a large bay retains the original tree count.
pub(super) fn coconut(m: &mut Mesh, p: Vec3, d: Vec3, width: f32, phase: f32) {
    let side = d.cross(Y);
    let size = (0.91 + 0.16 * phase.cos()) * width;
    let ripe = 0.5 + (phase * 3.61).sin() * 0.5;
    let rind = rgb(0x98a930).lerp(rgb(0xbb7132), ripe);
    let neck = p + width * (d * (1.51 + 0.18 * phase.sin()) + Y * 0.21);
    let tilt = (d * 0.21 - Y + side * (0.19 * phase.sin())).normalize();
    let across = tilt.cross(side).normalize();
    let mut prior = 0;
    for (i, (length, r, normal)) in [
        (0., 0.091, 0.),
        (0., 0.16, -0.8),
        (0.22, 0.45, -0.59),
        (0.69, 0.65, -0.16),
        (1.23, 0.61, 0.31),
        (1.68, 0.39, 0.62),
        (1.87, 0.12, 0.96),
    ]
    .into_iter()
    .enumerate()
    {
        let center = if i == 0 {
            p + d * width * 0.71
        } else {
            neck + tilt * size * length
        };
        let first = m.vtx.len() as u32;
        for j in 0..8 {
            let a = TAU * j as f32 / 8.;
            let rib = (3. * a + phase).cos();
            let radial = side * a.cos() + across * a.sin();
            let n = (radial + tilt * normal).normalize();
            let color = if i < 2 {
                rgb(0x746035)
            } else {
                rind * (0.94 + 0.08 * rib - 0.08 * length)
            };
            let q = center + radial * (r * size * (1. + 0.075 * rib));
            node(m, q, n, color, 6., a.sin(), length * 0.51, 0.012 * length);
            if i > 0 {
                let k = (j + 1) % 8;
                m.quad(prior + j, prior + k, first + k, first + j);
            }
        }
        prior = first;
    }
    let cap = node(
        m,
        neck + tilt * size * 1.93,
        tilt,
        rgb(0x463b1e),
        6.,
        0.,
        1.,
        0.024,
    );
    for j in 0..8 {
        m.tri(prior + j, prior + (j + 1) % 8, cap);
    }
}

// Croziers on the sheltered face of a mossy bole. The growing tip
// describes an inward spiral in a plane above the rooted stipe.
fn fiddlehead(m: &mut Mesh, root: Vec3, d: Vec3, h: f32, tint: Vec3) {
    let side = d.cross(Y);
    let mut prev = [0; 3];
    for i in 0..=19 {
        let t = i as f32 / 19.;
        let rise = (t / 0.31).min(1.);
        let roll = ((t - 0.31) / 0.69).max(0.);
        let angle = 8.97 * roll;
        let radius = 0.17 * (1. - 0.86 * roll);
        let center = root
            + h * (d * (0.37 * rise * (2. - rise) + 0.17 - angle.cos() * radius)
                + Y * (rise * rise * 0.81 + angle.sin() * radius));
        let front = d * angle.cos() - Y * angle.sin();
        let wide = (1. + 0.23 * (angle * 3.).cos()) * h * (0.024 - 0.011 * roll);
        let mut next = [0; 3];
        for j in 0..3 {
            let s = j as f32 - 1.;
            let n = (front + s * side * 0.82).normalize();
            let pos = center + wide * (side * s - front * s * s * 0.49);
            next[j] = node(m, pos, n, tint * (0.46 + 0.68 * t), 5., s, t, t * 0.07);
            if j > 0 && i > 0 {
                m.quad(prev[j - 1], prev[j], next[j], next[j - 1]);
            }
        }
        prev = next;
    }
}

// Corky surface roots split near the end and die away into the duff.
// Sample the contact plane on every bend so a buttress never bridges a
// cliff. Project the last knuckle into the ground to conceal the cap.
fn roots(m: &mut Mesh, isle: atoll::Island, p: Vec3, h: f32, wood: f32, g: &mut Rng) {
    let first = m.vtx.len();
    let phase = g.f32() * TAU;
    let length = (h * g.range(0.103, 0.16)).clamp(0.55, 1.64);
    let hue = if wood == 2. {
        rgb(0x927359)
    } else {
        rgb(0x635341)
    };
    'root: for j in 0..5 {
        let d = ray(phase + j as f32 * GOLD + g.sym() * 0.24);
        let side = d.cross(Y);
        let turn = g.sym() * 0.19;
        let reach = length * g.range(0.67, 1.);
        let thick = reach * g.range(0.074, 0.13);
        let mut points = [p; 6];
        for k in 1..=5 {
            let t = k as f32 / 5.;
            let pos = p + reach * (d * t + side * (turn * (t * 4.).sin()));
            let Some((q, _)) = ground(pos, 0.45) else {
                continue 'root;
            };
            if (q.y - points[k - 1].y).abs() > 0.21 * reach {
                continue 'root;
            }
            points[k] = q;
        }
        let (u, v) = isle.local(points[5]);
        if reserve(isle, u, v) || sample(isle, u, v).trail > 0.15 {
            continue;
        }
        let collar = thick * g.range(2.1, 3.46);
        let moss = hue.lerp(rgb(0x6e792a), g.range(0.16, 0.61));
        pipe(m, 6, BARK, 5, |t| {
            let a = t * 5.;
            let k = (a as usize).min(4);
            let curve = points[k].lerp(points[k + 1], a - k as f32);
            let height = collar * (1. - t).powi(5) - thick * (0.34 * t + 0.3 * t.powi(5));
            (
                curve + Y * height,
                thick * (1.09 - 0.94 * t),
                hue.lerp(moss, t.sqrt()),
                0.61 + 0.24 * t,
            )
        });
        let s = if turn > 0. { 1. } else { -1. };
        let fork = points[3] + reach * (d * 0.29 + side * s * 0.24);
        if let Some((end, _)) = ground(fork, 0.45) {
            if (end.y - points[3].y).abs() < reach * 0.11 {
                twig(
                    m,
                    points[3],
                    end - Y * thick * 0.3,
                    thick * 0.42,
                    thick * 0.09,
                    moss,
                    hue,
                    BARK,
                );
            }
        }
    }
    bark(m, first, wood);
}

// A pair of staggered shelves. Four radial sections follow a crescent
// rather than a horizontal disk. Both faces share the thin cream lip.
fn bracket(m: &mut Mesh, p: Vec3, d: Vec3, width: f32, tone: Vec3) {
    let first = m.vtx.len();
    let cross = d.cross(Y);
    let lipped = rgb(0xe2c89e);
    let mut previous = [0; 5];
    for j in 0..=8 {
        let t = j as f32 * 0.25 - 1.;
        let q = p + cross * width * t;
        let sweep = width * (0.18 + 0.67 * (1. - t * t)) * (1. + 0.07 * (t * 19.).sin());
        let mut row = [0; 5];
        for (i, (reach, lift, up, c)) in [
            (-0.27, 0.05, 0.8, tone * 0.47),
            (0.65, 0.11, 0.84, tone),
            (1., -0.035, 0.29, lipped),
            (0.72, -0.13, -0.83, lipped * 0.69),
            (-0.29, -0.19, -0.96, tone * 0.59),
        ]
        .into_iter()
        .enumerate()
        {
            let normal = (Y * up + d * (1. - up * up) + cross * t * 0.42).normalize();
            let q =
                q + d * (reach * sweep) + Y * (lift * sweep + 0.065 * width * (7. * t + 2.).sin());
            row[i] = m.v(q, normal, c, BARK, 0.81);
            if j > 0 && i > 0 {
                m.quad(previous[i - 1], previous[i], row[i], row[i - 1]);
            }
        }
        previous = row;
    }
    bark(m, first, 0.);
}

// New growth from an actual lit fork instead of random green dots in the
// crown. Keep every leaf rooted to its parent even when the wind rises.
fn flush(m: &mut Mesh, p: Vec3, d: Vec3, h: f32, kind: Kind, g: &mut Rng) {
    let first = m.vtx.len();
    let side = d.cross(Y);
    let pine = matches!(kind, PineRidge | AlpineMeadow | Crags);
    let palm = matches!(kind, PalmBay | Dunes | SaltScrub);
    let wet = matches!(kind, CloudForest | FernGully | Sinkhole | OrchidWood);
    let leaf = if pine {
        canopy::FIR
    } else if palm {
        canopy::PALM
    } else if wet {
        canopy::BEECH
    } else {
        canopy::THORN
    };
    let tone = if pine {
        rgb(0x68914e)
    } else if palm {
        rgb(0xa39248)
    } else if wet {
        rgb(0x89ad3e)
    } else {
        rgb(0xc79e48)
    };
    let tip = p + h * (d * 0.49 + Y * if palm { -0.82 } else { 0.25 });
    twig(
        m,
        p,
        tip,
        h * 0.028,
        h * 0.009,
        rgb(0x7d6646),
        rgb(0x655133),
        BARK,
    );
    let many = if palm { 3 } else { 6 };
    for j in 0..many {
        let t = j as f32 / (many - 1) as f32;
        let sign = if j % 2 == 0 { 1. } else { -1. };
        let root = p.lerp(tip, t);
        let reach = h
            * (d * (0.45 + 0.27 * t) + side * sign * (0.63 - 0.39 * t) + Y * g.range(-0.21, 0.52));
        let reach = if palm { reach - Y * h } else { reach };
        let across = reach.cross(Y).normalize_or_zero();
        let wide = if palm { 0.28 } else { 0.32 };
        let blush = tone.lerp(rgb(0xb6c961), 0.34 * t * t) * g.range(0.84, 1.12);
        canopy::shoot(
            m,
            root,
            root + reach,
            Y * h * g.range(0.08, 0.22),
            across * h * wide,
            blush,
            leaf,
            g,
        );
    }
    if pine {
        pipe(m, 6, BARK, 7, |t| {
            let ribs = 1. + 0.22 * (t * TAU * 3.5).sin();
            let q = tip - h * (Y + d * 0.21) * 0.26 * t;
            (
                q,
                h * (0.013 + 0.051 * (t * PI).sin()) * ribs,
                rgb(0x9e602e) * ribs,
                0.74,
            )
        })
    } else if kind == OrchidWood {
        flower(m, tip, h * 0.21, rgb(0xff90b1), g.f32() * TAU);
    }
    bark(m, first, if pine { 1. } else { 0. });
}

pub(super) fn dress(
    m: &mut Mesh,
    isle: atoll::Island,
    records: &[(usize, usize, Vec3, f32, Kind, u64)],
) {
    let first = m.vtx.len();
    for &(start, end, p, h, kind, i) in records {
        if m.vtx.len() - first + 1440 > DRESSING_LIMIT {
            break;
        }
        let detail_start = m.vtx.len();
        let mut g = Rng::new(pass_key(isle, DETAIL, i));
        let wood = match kind {
            PineRidge | AlpineMeadow | Crags => 1.,
            PalmBay | SaltScrub | Dunes => 2.,
            _ => 0.,
        };
        // Roots stay off the trail. The older figs already have broad fins.
        if h > 3.7 && kind != CloudForest && g.chance(0.83) {
            roots(m, isle, p, h, wood, &mut g);
        }
        let mut shaded = false;
        let mut bright = 0;
        for _ in 0..148 {
            let v = m.vtx[start + g.below(end - start)];
            if v.mat != BARK {
                continue;
            }
            let q = Vec3::from(v.p);
            let lift = q.y - p.y;
            let Some(face) = Vec3::from(v.n).with_y(0.).try_normalize() else {
                continue;
            };
            if !shaded
                && wood == 0.
                && matches!(kind, CloudForest | FernGully | OrchidWood | Sinkhole)
                && (0.71..3.7).contains(&lift)
                && face.dot(ray(isle.phase)) < 0.2
            {
                let (u, z) = isle.local(q);
                if reserve(isle, u, z) {
                    continue;
                }
                let tone = rgb(0xc36830).lerp(rgb(0x6d3724), g.f32());
                let size = g.range(0.078, 0.234);
                bracket(m, q, face, size, tone);
                bracket(m, q - Y * size * 0.38, face, size * 0.71, tone * 1.24);
                let sprout = face.cross(Y);
                for offset in [-0.6, 0.48] {
                    let dir = (face + sprout * offset).normalize();
                    fiddlehead(m, q, dir, size * (2.34 + offset), rgb(0x99c848));
                }
                shaded = true;
            }
            if bright < 3
                && lift > h * 0.61
                && lift > 3.55
                && (wood != 2. || lift > h * 0.91)
                && q.y - terrain::floor(q.x, q.z) > 3.76
            {
                let span = match kind {
                    PalmBay | SaltScrub | Dunes => h * 0.11,
                    Crags | PineRidge | AlpineMeadow => h * 0.068,
                    _ => h * 0.049,
                }
                .clamp(0.22, 0.96);
                flush(m, q, face, span, kind, &mut g);
                bright += 1;
            }
            if bright == 3 && (shaded || wood != 0.) {
                break;
            }
        }
        m.tree_detail(start, detail_start);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pine_base_stays_on_ground_and_trunk_stays_over_its_collider() {
        let tree = vec3(-7., 12., 35.);
        for height in [5.42, 8.625, 11.7] {
            let scale = height / 8.625;
            for heading in [-PI, -0.83, 0., 1.236, PI] {
                let rot = glam::Quat::from_rotation_y(heading);
                let flat = settle(tree, height, heading, |_, _| Some(tree.y)).unwrap();
                let trunk = flat + rot * vec3(0.09, 0., -0.155) * scale;
                assert!(trunk.with_y(tree.y).distance(tree) < 0.001);
                let bank = settle(tree, height, heading, |q, _| {
                    Some(tree.y + 0.15 * (q.x - tree.x))
                })
                .unwrap();
                assert!(bank.y < flat.y && bank.y >= tree.y - 0.26 * scale);
                assert!(
                    settle(tree, height, heading, |q, _| Some(tree.y + q.x - tree.x)).is_none()
                );
                assert!(settle(tree, height, heading, |_, crown| {
                    (crown.z > tree.z - 1.).then_some(tree.y)
                })
                .is_none());
            }
        }
    }

    #[test]
    fn woody_details_are_repeatable_and_have_no_collision() {
        let p = vec3(12., 3., 11.);
        for seed in [0, 405, 2036, 693417, u64::MAX] {
            for (kind, style) in [
                (AlpineMeadow, canopy::FIR),
                (CloudForest, canopy::BEECH),
                (PalmBay, canopy::PALM),
                (OrchidWood, canopy::BEECH),
                (Savanna, canopy::THORN),
            ] {
                let grow = || {
                    let mut m = Mesh::default();
                    let mut g = Rng::new(seed);
                    let d = ray(g.f32() * TAU);
                    bracket(&mut m, p, d, 0.161, rgb(0xaf6e41));
                    let first = m.vtx.len();
                    coconut(&mut m, p, d, 0.21, 0.35);
                    assert_eq!(m.vtx.len() - first, 57);
                    fiddlehead(&mut m, p, d, 0.41, rgb(0x99c848));
                    flush(&mut m, p + 6. * Y, d, 0.65, kind, &mut g);
                    m
                };
                let m = grow();
                let repeated = grow();
                assert!(m.blocks.is_empty() && m.soft.is_empty());
                assert!(m.vtx.len() < 450);
                assert_eq!(m.idx, repeated.idx);
                assert!(m.idx.iter().all(|&idx| (idx as usize) < m.vtx.len()));
                assert!(m.vtx.iter().any(|v| v.motion[2].round() == style));
                for (v, second) in m.vtx.iter().zip(repeated.vtx) {
                    assert_eq!(v.p, second.p);
                    assert_eq!(v.motion, second.motion);
                    assert_eq!(v.motion[3], if v.mat == BARK { -8. } else { -7. });
                    assert!(Vec3::from(v.p).is_finite() && Vec3::from(v.n).is_normalized());
                }
            }
        }
    }
}
