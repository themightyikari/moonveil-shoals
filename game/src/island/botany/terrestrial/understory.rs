//! Ground layers for the high islands. Wind, aspect and drainage select
//! whole plant colonies. Within a colony the young plants use a smaller
//! silhouette, and the exposed edges of the colony thin out.
use super::*;
use crate::island::upland::{self, Kind};

const BANK: u64 = 0x554e44455253544f;
const BANK_VERTS: usize = 423_000;

// Long foxtails lean with the prevailing wind. Several smaller plants
// shelter behind the seed-bearing tufts. Soft blades leave the trail walkable.
pub(super) fn rye(
    m: &mut Mesh,
    p: Vec3,
    h: f32,
    wind: Vec3,
    tint: Vec3,
    seeded: bool,
    g: &mut Rng,
) {
    m.grow_at(p, |m| {
        let variety = variety(p, 0x525945);
        let breadth = [0.71, 1., 1.38][variety];
        let phase = g.f32() * TAU;
        for i in 0..6 {
            let d = ray(phase + i as f32 * GOLD);
            let f = i as f32 * 0.17;
            let height = h * g.range(0.74, 1.14);
            let end = p + height
                * (Y * (0.34 + 0.54 * f)
                    + wind * [0.24, 0.43, 0.56][variety]
                    + d * (0.56 - 0.43 * f));
            let side = d.cross(Y) * height * (0.016 + 0.013 * g.f32()) * breadth;
            ribbon(
                m,
                p,
                end,
                side,
                Y * (0.20 - f * 0.15) * height,
                tint * g.range(0.79, 1.14),
                0.32 + f * 0.12,
            );
        }
        if seeded {
            let end = p + (Y * 1.26 + wind * 0.45) * h;
            let side = wind.cross(Y);
            ribbon(m, p, end, side * h * 0.012, Y * h * 0.06, tint * 1.15, 0.12);
            let plume = tint.lerp(rgb(0xffdec0), 0.71);
            for i in 0..5 {
                let d = ray(phase + i as f32 * GOLD);
                let q = end.lerp(p, i as f32 * 0.046);
                lamina(
                    m,
                    q,
                    (d * [0.022, 0.042, 0.09][variety] + Y * 0.13 + wind * 0.052) * h,
                    d.cross(Y) * 0.023 * h,
                    0.014 * h,
                    plume,
                    NEEDLE,
                    0.17,
                );
            }
        }
    });
}

// Thick succulent leaves shelter rocky shores. At elevation the same
// rosette forms paler, tighter cushions with purple bell flowers.
pub(super) fn rosette(
    m: &mut Mesh,
    p: Vec3,
    h: f32,
    n: Vec3,
    tint: Vec3,
    petal: Vec3,
    bloom: bool,
    g: &mut Rng,
) {
    m.grow_at(p, |m| {
        let phase = g.f32() * TAU;
        let axis = Y.lerp(n, 0.66).normalize_or_zero();
        let form = variety(p, 0x524f5345);
        for i in 0..12 {
            let d = ray(phase + GOLD * i as f32);
            let f = i as f32 / 12.;
            let side = axis.cross(d).normalize_or_zero();
            let out = side.cross(axis);
            let length = h * g.range(0.79, 1.23);
            let head = axis * (0.16 + f * f * [1.14, 0.99, 0.68][form])
                + out * ([0.71, 0.87, 1.01][form] - f * 0.67);
            let blade =
                tint.lerp(rgb([0xdda199, 0xcbedd2, 0xe4be58][form]), 0.39 * f) * (0.61 + 0.49 * f);
            canopy::curled(
                m,
                p,
                head * length,
                side * length * ([0.17, 0.23, 0.34][form] - f * 0.12),
                length * 0.16,
                blade,
                BROAD,
                0.061,
            );
        }
        if bloom {
            let top = p + axis * h * 1.39;
            pedicel(m, p, top, h * 0.026, tint, 0.066);
            flower(m, top, h * 0.36, petal, phase);
        }
    });
}

// Narrow scarlet bracts surround a water-holding cup. The dark outer
// strap leaves arch past the edge of the rosette as it matures.
pub(super) fn bromeliad(m: &mut Mesh, p: Vec3, h: f32, g: &mut Rng) {
    m.grow_at(p, |m| {
        let form = variety(p, 0x42524143);
        let phase = g.f32() * TAU;
        let bloom = rgb([0xff5338, 0xf46b86, 0xffb233, 0xf03949][g.below(4)]);
        for k in 0..15 {
            let d = ray(phase + GOLD * k as f32);
            let t = k as f32 / 15.;
            let curve = Y * (t * t * [1.18, 1., 0.72][form] + 0.17)
                + d * ([0.91, 1.01, 1.21][form] - t * 0.92);
            let ink = if k > 9 {
                bloom.lerp(rgb(0xffde74), 0.69 * ramp(11., 15., k as f32))
            } else {
                rgb(0x16563f).lerp(rgb(0x75bf5b), t)
            };
            let length = h * g.range(0.89, 1.26);
            canopy::curled(
                m,
                p,
                curve * length,
                d.cross(Y) * length * ([0.229, 0.154, 0.124][form] - 0.06 * t),
                length * [0.24, 0.46, 0.67][form] * (1. - t),
                ink,
                NEEDLE,
                0.17,
            );
        }
    });
}

fn blossoms(isle: atoll::Island, kind: Kind, u: f32, v: f32) -> Vec3 {
    let salt = world::mix(isle.seed ^ BANK ^ isle.id as u64) as u32;
    let c = vnoise2((u + v * 0.52) / 6., (v - u * 0.52) / 6., salt);
    let index = (c * 4.9) as usize % 5;
    let palette = match kind {
        Kind::AlpineMeadow | Kind::PineRidge | Kind::Crags => {
            [0xe8f3ff, 0x769af2, 0xb695ff, 0xff80bc, 0xf9d7fa]
        }
        Kind::Grassland | Kind::Savanna => [0xfdd153, 0xf26e34, 0xffc17f, 0xffeca9, 0xffcd28],
        Kind::SaltScrub | Kind::Dunes => [0xff90b6, 0xfff4c9, 0xff8f8c, 0xffd054, 0xf0baf6],
        _ => return flower_ink(isle, u, v),
    };
    rgb(palette[index]) * 1.16
}

pub(super) fn color(kind: Kind) -> Vec3 {
    use Kind::*;
    rgb(match kind {
        CloudForest => 0x396535,
        FernGully => 0x599146,
        OrchidWood => 0x608451,
        Grassland => 0x91964e,
        Savanna => 0xc19c55,
        Wildflowers => 0x79963c,
        PineRidge => 0x566d46,
        AlpineMeadow => 0x7b9846,
        Crags => 0x909971,
        Dunes => 0xdfc264,
        SaltScrub => 0x7cac8c,
        PalmBay => 0x6fac43,
        CliffGarden => 0x669c4b,
        Sinkhole => 0x419c66,
        Limestone => 0xa4ab5b,
    })
}

fn tuft(
    m: &mut Mesh,
    p: Vec3,
    n: Vec3,
    wind: Vec3,
    kind: Kind,
    h: f32,
    tint: Vec3,
    petal: Vec3,
    k: usize,
    g: &mut Rng,
) {
    m.grow_at(p, |m| {
        use Kind::*;
        match kind {
            CloudForest | FernGully | OrchidWood => {
                if k == 0 && g.chance(if kind == FernGully { 0.82 } else { 0.29 }) {
                    canopy::brake(m, p, h * g.range(0.64, 1.49), false, g);
                } else if k < 2 && g.chance(0.31) {
                    sapling(m, p, h * g.range(0.55, 1.28), tint * 1.27, g);
                } else if k < 3 && g.chance(0.46) {
                    bromeliad(m, p, h * 0.63, g);
                } else if kind == OrchidWood && g.chance(0.28) {
                    spike(m, p, h * 0.66, petal, g);
                } else {
                    tussock(m, p, h * 0.49, tint, g);
                }
            }
            Wildflowers | Grassland | Savanna => {
                let blooms = if kind == Wildflowers {
                    0.65
                } else if kind == Grassland {
                    0.13
                } else {
                    0.054
                };
                if g.chance(blooms) {
                    if k == 0 || g.chance(0.18) {
                        spike(m, p, h * 0.87, petal, g)
                    } else {
                        herb(m, p, h * g.range(0.36, 0.76), petal, g)
                    }
                } else if kind == Wildflowers && g.chance(0.64) {
                    tussock(m, p, h * 0.32, tint, g)
                } else {
                    let high = if kind == Savanna { 0.72 } else { 0.52 };
                    rye(m, p, h * high, wind, tint, k < 2 || g.chance(0.19), g);
                }
            }
            PineRidge | AlpineMeadow | Crags => {
                if (kind == Crags && g.chance(0.48)) || (kind == PineRidge && k == 0) {
                    let ink = rgb(0x645f61).lerp(rgb(0x928b81), g.f32());
                    litter::pebble(
                        m,
                        p,
                        n,
                        (h * g.range(0.055, 0.28)).min(0.29),
                        ink,
                        wind + ray(g.f32() * TAU),
                        false,
                        g,
                    );
                } else if kind == AlpineMeadow && g.chance(0.42) {
                    herb(m, p, h * g.range(0.21, 0.49), petal, g)
                } else if k < 2 || g.chance(0.22) {
                    rosette(m, p, h * 0.31, n, tint, petal, g.chance(0.49), g);
                } else {
                    rye(m, p, h * 0.27, wind, tint, false, g)
                }
            }
            Dunes => rye(m, p, h * 0.48, wind, tint, k <= 2, g),
            PalmBay => {
                if k == 0 {
                    fan_palm(m, p, h * 1.05, tint, g)
                } else if g.chance(0.29) {
                    bromeliad(m, p, h * 0.48, g)
                } else {
                    tussock(m, p, h * 0.43, tint, g)
                }
            }
            SaltScrub | Limestone | CliffGarden | Sinkhole => {
                if kind == Sinkhole && k == 0 {
                    elephant_ear(m, p, h, g)
                } else if k == 0 && kind == CliffGarden {
                    bromeliad(m, p, h * 0.66, g)
                } else if k < 2 || g.chance(0.29) {
                    rosette(m, p, h * 0.41, n, tint, petal, g.chance(0.34), g)
                } else {
                    tussock(m, p, h * 0.38, tint, g)
                }
            }
        }
    });
}

fn candidate(isle: atoll::Island, index: u64, g: &mut Rng) -> Vec3 {
    let arm = ray(TAU * g.f32());
    let radius = g.f32().sqrt();
    let id = (index % 20) as usize;
    match id {
        0..=6 => {
            let (zone, radius_m) = [
                (0, 14.),
                (0, 12.),
                (1, 16.),
                (1, 12.),
                (3, 14.),
                (4, 12.),
                (5, 12.),
            ][id];
            upland::anchor(isle, zone) + arm * radius * radius_m
        }
        7..=11 => {
            let line = upland::trail(isle, g.below(9));
            let k = g.below(7);
            let offset = line[k + 1] - line[k];
            let side = offset.cross(Y).normalize_or_zero() * if g.chance(0.5) { 1. } else { -1. };
            line[k].lerp(line[k + 1], g.f32()) + side * (1.12 + 2.57 * radius * radius)
        }
        12 => arm * (isle.bowl + radius * 8.),
        13 | 14 => {
            // A carpet of blooms on the low saddle between the court
            // and the sea. Its centre follows the wandering meadow trail.
            let path = upland::trail(isle, 0);
            let seed = path[2].lerp(path[3], g.f32() * 0.61);
            seed + arm * radius * 9.4
        }
        15 => upland::anchor(isle, 4) + arm * radius * 6.2,
        _ => {
            arm * (isle.bowl.powi(2)
                + radius * radius * ((isle.extent() - 4.).powi(2) - isle.bowl.powi(2)))
            .sqrt()
        }
    }
}

// Moist crags support dense little communities at the mouth of
// fractures. Use the steep face's normal to turn leaves out of the
// slope. Keep the creepers short on exposed alpine ridges.
fn crevices(m: &mut Mesh, isle: atoll::Island) {
    let first = m.vtx.len();
    for i in 0..1000 {
        if m.vtx.len() - first > 58_000 {
            break;
        }
        let mut g = Rng::new(pass_key(isle, BANK ^ 0x1de2, i));
        let line = upland::trail(isle, [1, 6, 7, 1, 6][g.below(5)]);
        let k = g.below(7);
        let dir = (line[k + 1] - line[k]).cross(Y).normalize_or_zero();
        let root = line[k].lerp(line[k + 1], g.f32())
            + dir * g.range(1.38, 4.87) * if g.chance(0.5) { 1. } else { -1. };
        let anchor = isle.point(root.x, root.z, 0.);
        let (p, n) = terrain::bed_contact(anchor.x, anchor.z);
        if p.y < 2.
            || crate::island::garrison::sites::street(p)
            || n.y > 0.70
            || n.y < 0.22
            || (p.y < 4.61 && crate::island::littoral::sample(p, n.y).is_some())
            || p.y > terrain::height(p.x, p.z) + 0.12
        {
            continue;
        }
        let wet = p.y < 11.3;
        let field = vnoise2(p.x * 0.68, p.z * 0.52, isle.seed as u32 ^ 0x133c0f);
        if !g.chance(ramp(0.22, 0.68, field)) {
            continue;
        }
        let reach = if wet { 0.83 } else { 0.39 };
        let side = n.cross(Y).normalize_or_zero();
        let foot = p - n * 0.027;
        let leaf = if wet { rgb(0x46973a) } else { rgb(0x738946) };
        let ink = leaf.lerp(rgb(0xb4c873), g.f32() * 0.27);
        for f in 0..if wet { 4 } else { 3 } {
            let height = g.range(0.35, 1.26) * reach;
            let spread = g.sym();
            let point = |t: f32| {
                foot + height
                    * ((n + side * spread) * t * 0.64
                        + Y * (t * (0.4 + 0.28 * f as f32) - 1.04 * t * t))
            };
            for j in 0..5 {
                let t = j as f32 / 5.;
                let a = point(t);
                let b = point(t + 0.2);
                let width = n.cross(b - a).normalize_or_zero();
                ribbon(m, a, b, width * height * 0.022, Vec3::ZERO, ink, 0.07);
                for sign in [-1., 1.] {
                    let blade = height * (width * sign * 0.20 + n * 0.16) * (1. - 0.52 * t)
                        + (b - a) * 0.75;
                    lamina(
                        m,
                        a,
                        blade,
                        (b - a) * 0.45,
                        height * 0.053,
                        ink * (0.64 + t * 0.64),
                        NEEDLE,
                        0.10,
                    );
                }
            }
        }
        if world::active().generator < 11 && g.chance(0.21) {
            let bud = foot + n * reach * 0.31;
            pedicel(m, foot, bud, reach * 0.016, leaf, 0.06);
            flower(
                m,
                bud,
                reach * 0.19,
                if wet { rgb(0xf89645) } else { rgb(0xc5affc) },
                g.f32() * TAU,
            );
        }
    }
}

pub(super) fn populate(m: &mut Mesh, isle: atoll::Island) {
    crevices(m, isle);
    let first = m.vtx.len();
    let salt = world::mix(isle.seed ^ BANK ^ ((isle.id as u64) << 42)) as u32;
    // Generator 9 keeps the fine filler layer below its habitat plantings.
    let limit = if world::active().generator >= 9 {
        244_000
    } else {
        BANK_VERTS
    };
    for i in 0..4020 {
        if m.vtx.len() - first > limit - 1600 {
            break;
        }
        let mut g = Rng::new(pass_key(isle, BANK, i));
        let q = candidate(isle, i, &mut g);
        let (u, v) = (q.x, q.z);
        let center = isle.point(u, v, 0.);
        let Some((root, _)) = ground(center, 0.47) else {
            continue;
        };
        let soil = sample(isle, u, v);
        let kind = upland::zone(isle, u, v).kind;
        let band = vnoise2((u + v * 0.62) * 0.18, (v - u * 0.62) * 0.37, salt);
        let clump = ramp(0.19, 0.86, band + 0.24 * (soil.moisture - 0.48));
        if !g.chance(0.37 + clump * 0.91) {
            continue;
        }
        let wind = ray(isle.phase + g.sym() * 0.24 + band * 0.46);
        let hue =
            color(kind).lerp(rgb(0x27864c), soil.moisture * 0.28) * (0.79 + soil.light * 0.26);
        let mut petals = blossoms(isle, kind, u, v);
        if world::active().generator >= 9 {
            petals *= 0.83;
        }
        let fill = if matches!(
            kind,
            Kind::Savanna | Kind::Grassland | Kind::Wildflowers | Kind::AlpineMeadow
        ) {
            5
        } else {
            3
        };
        let seeds = fill + g.below(4) + (4. * clump) as usize;
        let spread = g.range(0.73, 2.48);
        for k in 0..seeds {
            let age = 1. - k as f32 / seeds as f32;
            let d = wind * 0.29 + ray(g.f32() * TAU);
            let target = root + d * (1. - age).sqrt() * spread;
            let (x, z) = isle.local(target);
            if x.abs() < 1.45 || (x.abs() < 2.6 && z > 12. && z < 27.) {
                continue;
            }
            let Some((p, n)) = ground(target, 0.38) else {
                continue;
            };
            if (p.y - root.y).abs() > 1.42 {
                continue;
            }
            let lane = upland::path_wear(isle, x, z);
            if lane >= upland::GRASS_TREAD || crate::island::garrison::sites::wild_grass_blocked(p)
            {
                continue;
            }
            let h = g.range(0.72, 1.27)
                * (0.70 + age * 0.35)
                * (0.81 + clump * 0.51)
                * (1. - lane * 0.89);
            let tint = hue * g.range(0.84, 1.20);
            let foot = p - Y * 0.036;
            if lane > 0.18 || !g.chance(crate::island::bloom_patch(p, n.y, isle.seed)) {
                rye(
                    m,
                    foot,
                    h * if lane > 0.18 { 0.24 } else { 0.42 },
                    wind,
                    tint,
                    false,
                    &mut g,
                );
                continue;
            }
            let ink = if world::active().generator >= 9 && kind == Kind::Wildflowers {
                petals.lerp(rgb(0xe99838), 0.17 * band)
            } else if g.chance(0.88) {
                petals
            } else {
                blossoms(isle, kind, x + 1.96, z - 2.3)
            };
            tuft(m, foot, n, wind, kind, h, tint, ink, k, &mut g);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_habitats_grow_finite_walk_through_ground_cover() {
        use Kind::*;
        for kind in [
            CloudForest,
            FernGully,
            OrchidWood,
            Grassland,
            Savanna,
            Wildflowers,
            PineRidge,
            AlpineMeadow,
            Crags,
            Dunes,
            SaltScrub,
            PalmBay,
            Sinkhole,
            CliffGarden,
            Limestone,
        ] {
            let mut m = Mesh::default();
            let mut g = Rng::new(0x99563);
            let slope = vec3(0.4, 0.9, 0.12).normalize();
            for k in 0..24 {
                let root = Vec3::Z * k as f32;
                tuft(
                    &mut m,
                    root,
                    slope,
                    Vec3::X,
                    kind,
                    1.,
                    color(kind),
                    rgb(0xf5c8c8),
                    k % 6,
                    &mut g,
                );
            }
            assert!(m.blocks.is_empty() && !m.idx.is_empty());
            assert!(m.idx.iter().all(|&i| (i as usize) < m.vtx.len()));
            for v in m.vtx {
                assert!(Vec3::from(v.n).is_normalized());
                assert!(Vec3::from(v.p).is_finite() && Vec3::from(v.col).is_finite());
                assert!((v.mat == LEAF && v.motion[3] == -7.) || v.mat == 84.);
            }
        }
    }
}
