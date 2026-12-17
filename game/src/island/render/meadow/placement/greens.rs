//! Low grass on the graded village terraces. Wild plants still respect the
//! coarse street mask. This second pass has the actual buildings and paving.
use super::*;
use crate::island::garrison::sites::{paved, trail_wear, GRASS_WEAR_LIMIT};

const GREEN: u64 = 0x475245454e;
const SIDE: i32 = 6;
// Borough bounds already include 0.54 m. Allow another 0.21 m for the
// third-metre coursing grid and the eased corners at intersections.
const KERB: f32 = 0.21;

fn cover(d: terrain::District, p: Vec3, up: f32, wear: f32) -> bool {
    d.distance(p) < 0.
        && (p.y - d.p.y).abs() < 0.16
        && up > 0.91
        && p.y > 0.8
        && wear < GRASS_WEAR_LIMIT
}

// Run on the render thread after the terrain survey. The borough state is
// thread local. Keep just its immutable footprints while sampling the soil.
pub(in crate::island::render::meadow) fn populate(
    out: &mut Vec<Patch>,
    counts: &mut [usize; FAMILIES],
    islands: &atoll::Islands,
) {
    let reservations = crate::island::borough::grass_reservations();
    if reservations.is_empty() {
        return;
    }
    let coast = terrain::littoral();
    let start = counts[0];
    for d in terrain::districts() {
        let isle = islands[d.island];
        let seed = world::mix(isle.seed ^ GREEN ^ d.kind as u64) as u32;
        let nx = d.rx.ceil() as i32;
        let nz = d.rz.ceil() as i32;
        let mut nearby = Vec::new();
        for z in (-nz..nz).step_by(SIDE as usize) {
            for x in (-nx..nx).step_by(SIDE as usize) {
                let corner = d.p + vec3(x as f32, 0., z as f32);
                let end = corner + Vec3::splat(SIDE as f32);
                nearby.clear();
                nearby.extend(reservations.iter().copied().filter(|(lo, hi)| {
                    hi.x >= corner.x - KERB
                        && hi.z >= corner.z - KERB
                        && lo.x <= end.x + KERB
                        && lo.z <= end.z + KERB
                }));
                let mut patch = Patch {
                    low: Vec3::splat(f32::INFINITY),
                    high: Vec3::splat(f32::NEG_INFINITY),
                    clumps: vec![],
                };
                for j in z..(z + SIDE).min(nz) {
                    for i in x..(x + SIDE).min(nx) {
                        let mut g = Rng::new(world::key(isle.seed, GREEN, i, j, d.kind as u64));
                        let base = d.p + vec3(i as f32, 0., j as f32);
                        let (u, v) = isle.local(base + vec3(0.5, 0., 0.5));
                        let trail = upland::path_wear(isle, u, v);
                        if trail > 0.68 {
                            continue;
                        }
                        let shift = (g.f32(), g.f32());
                        for k in 0..16 {
                            let dx =
                                (shift.0 + k as f32 * 0.75487767 + g.sym() * 0.052).rem_euclid(1.);
                            let dz =
                                (shift.1 + k as f32 * 0.5698403 + g.sym() * 0.052).rem_euclid(1.);
                            let q = base + vec3(dx, 0., dz);
                            if paved(q, &nearby, KERB) {
                                continue;
                            }
                            let field = vnoise2(q.x * 0.29, q.z * 0.37, seed);
                            let tuft = vnoise2(q.x * 1.09, q.z * 1.31, seed ^ 0x153);
                            let patchiness = ramp(0.22, 0.74, 0.67 * field + 0.33 * tuft);
                            if !g.chance((0.35 + 0.64 * patchiness) * (1. - trail)) {
                                continue;
                            }
                            let (p, n) = terrain::bed_contact(q.x, q.z);
                            let wear = trail_wear(p);
                            let (u, v) = isle.local(p);
                            if !cover(d, p, n.y, wear)
                                || upland::path_wear(isle, u, v) >= upland::GRASS_TREAD
                                || crate::island::temples::reserved(p)
                                || coast
                                    .sample(p, n.y)
                                    .is_some_and(|b| b.kind == littoral::Kind::Swash)
                            {
                                continue;
                            }
                            let height = (0.12 + 0.16 * patchiness)
                                * g.range(0.79, 1.10)
                                * (1. - 0.45 * trail.max(wear));
                            let tint = color(0x396531)
                                .lerp(color(0xa3b959), 0.21 + field * 0.44 + 0.27 * tuft)
                                * g.range(0.91, 1.09);
                            let variant = g.below(3);
                            let angle = g.f32() * TAU;
                            sprout(
                                &mut patch, counts, variant, p, n, height, tint, angle, &mut g,
                            );
                        }
                    }
                }
                if !patch.clumps.is_empty() {
                    out.push(patch);
                }
            }
        }
    }
    eprintln!("Village greens {} short grass clumps", counts[0] - start);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn low_grass_respects_the_terrace_pavement_and_slope() {
        let p = vec3(42., 3., -55.);
        let d = terrain::District {
            p,
            rx: 17.,
            rz: 21.,
            turn: 1,
            kind: 2,
            island: 0,
        };
        let lane = [(p - vec3(0.9, 0.2, 13.), p + vec3(0.9, 0.2, 13.))];
        assert!(cover(d, p, 1., 0.));
        assert!(paved(p + Vec3::Z * 12.99, &lane, KERB));
        assert!(paved(p + Vec3::X, &lane, KERB));
        assert!(!paved(p + Vec3::X * 1.15, &lane, KERB));
        assert!(!cover(d, p, 1., 0.81));
        assert!(!cover(d, p, 0.75, 0.));
        assert!(!cover(d, p + Vec3::Y, 1., 0.));
        assert!(!cover(d, p + Vec3::X * 17.1, 1., 0.));
    }
}
