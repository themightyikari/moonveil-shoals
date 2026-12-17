//! Seedlings spread outward from one large woody plant. Sites are chosen
//! on a separate stream so a change in grass density cannot move the shrubs.
use super::*;
const SCRUB: u64 = 0x425553485f524f57;

pub(super) fn thicket(
    patch: &mut Patch,
    isle: atoll::Island,
    i: i32,
    j: i32,
    u: f32,
    v: f32,
    seed: u32,
    counts: &mut [usize; FAMILIES],
    shore: &littoral::Survey,
) {
    let mut g = Rng::new(world::key(isle.seed, SCRUB, i, j, isle.id as u64));
    if !g.chance(0.118) {
        return;
    }
    let u = u + g.sym() * STEP * 0.48;
    let v = v + g.sym() * STEP * 0.48;
    let env = upland::sample(isle, u, v);
    if env.trail > 0.06 {
        return;
    }
    let kind = upland::zone(isle, u, v).kind;
    let value = vnoise2(u * 0.084 + v * 0.029, v * 0.102 - u * 0.039, seed ^ 0x1225);
    let mix = vnoise2(u * 0.38, v * 0.31, seed ^ 0x5298);
    let fertile = ramp(0.42, 0.76, 0.69 * value + 0.13 * mix + 0.18 * env.moisture);
    let density = match kind {
        CloudForest | FernGully | OrchidWood | SaltScrub | PalmBay => 0.91,
        Grassland | Savanna | Wildflowers | AlpineMeadow => 0.40,
        Crags | CliffGarden | Limestone => 0.22,
        _ => 0.67,
    };
    if !g.chance(fertile * density) {
        return;
    }
    let point = isle.point(u, v, 0.);
    let (root, n) = terrain::bed_contact(point.x, point.z);
    if root.y < 0.85 || n.y < 0.83 || root.y > 31. || crate::island::temples::reserved(root) {
        return;
    }
    let exposure = exposure(isle, n, root.y);
    // Darker glossy leaf clusters in humid shade. Branches are shorter
    // on windward shorelines and alpine slopes.
    let beach = shore.sample(root, n.y).is_some();
    let alpine = root.y > 15. + mix * 3.;
    let form = if beach || alpine || matches!(kind, SaltScrub | Dunes | PineRidge) {
        2
    } else if env.moisture > 0.57 {
        1
    } else {
        0
    };
    let tint = match form {
        2 => {
            if beach {
                0x889052
            } else {
                0x477050
            }
        }
        1 => 0x498441,
        _ => 0x677e34,
    };
    let h = g.range(0.82, 1.52) * (1. - 0.42 * exposure) * if beach { 0.68 } else { 1. };
    let angle = TAU * g.f32();
    let companions = if g.chance(0.57) { 1 + g.below(2) } else { 0 };
    for k in 0..=companions {
        let (q, normal) = if k == 0 {
            (root, n)
        } else {
            let (sx, sz) = (angle + k as f32 * 2.73 + g.sym() * 0.5).sin_cos();
            let spread = h * g.range(0.69, 1.03);
            let p = isle.point(u + sx * spread, v + sz * spread, 0.);
            let (q, normal) = terrain::bed_contact(p.x, p.z);
            if (root.y - q.y).abs() > 0.55
                || normal.y < 0.83
                || q.y < 0.85
                || crate::island::temples::reserved(q)
                || upland::sample(isle, u + sx * spread, v + sz * spread).trail > 0.06
            {
                continue;
            }
            (q, normal)
        };
        if q.y > terrain::height(q.x, q.z) + 0.10
            || shore
                .sample(q, normal.y)
                .is_some_and(|b| b.kind == littoral::Kind::Swash || !g.chance(b.scrub))
        {
            if k == 0 {
                return;
            } else {
                continue;
            }
        }
        let size = if k == 0 { h } else { h * g.range(0.51, 0.79) };
        let green = color(tint).lerp(color(0xc8af6a), exposure * 0.19 + g.f32() * 0.094)
            * g.range(0.83, 1.13);
        root_plant(
            patch,
            counts,
            BUSH_FIRST + form,
            q,
            normal,
            size,
            green,
            &mut g,
        );
    }
}
