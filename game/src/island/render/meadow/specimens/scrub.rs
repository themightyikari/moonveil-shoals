//! Three shrubs share a branching framework. Each retained cane and fork
//! uses its own random stream so leaf count never moves the branch at LOD.
use super::*;

fn cane(m: &mut Geometry, base: Vec3, tip: Vec3, dir: Vec3, width: f32, lod: usize) {
    let r = width * [1., 1.35, 1.92][lod];
    for axis in [dir, dir.cross(Y)]
        .into_iter()
        .take(if lod == 2 { 1 } else { 2 })
    {
        m.leaf(base, tip, Vec3::ZERO, axis * r, 1, BARK, 0.83);
    }
}

pub(super) fn grow(m: &mut Geometry, v: usize, lod: usize) {
    // A round crown, an upright jungle understory and a wind-pruned
    // spreading shrub for high ground and the back of the dunes.
    let radius = [0.49, 0.38, 0.55][v];
    let height = [0.81, 1.04, 0.63][v];
    let len = [0.156, 0.207, 0.135][v];
    let breadth = [0.081, 0.087, 0.052][v];
    let branches = [10, 8, 6][lod];
    for j in 0..branches {
        let mut g = Rng::new(world::mix(0x6f616b + v as u64 * 91 + j as u64));
        let heading = j as f32 * GOLD + v as f32 * 1.436 + g.sym() * 0.27;
        let dir = ray(heading);
        let reach = if j == 0 { 0.17 } else { g.range(0.55, 1.03) };
        let tall = height * (1.13 - 0.52 * reach + g.sym() * 0.12);
        let lean = if v == 2 { Vec3::X * 0.14 } else { Vec3::ZERO };
        let tip = Y * tall + dir * (radius * reach) + lean * tall;
        let heel = -Y * 0.064 + dir * 0.04;
        let elbow = heel.lerp(tip, 0.47) + dir * (0.089 * reach) + dir.cross(Y) * g.sym() * 0.053;
        cane(m, heel, elbow, dir, 0.023, lod);
        cane(m, elbow, tip, dir, 0.013, lod);
        for k in 0..[4, 3, 2][lod] {
            // Pin buds beneath the tips at alternating nodes.
            let seed = 0x5e7125 + v as u64 * 501 + j as u64 * 5 + k as u64;
            let mut shoot = Rng::new(world::mix(seed));
            let spur = ray(heading + GOLD * k as f32 + shoot.sym() * 0.39);
            let base = tip.lerp(elbow, k as f32 * 0.28);
            let end =
                base + spur * (radius * shoot.range(0.17, 0.34)) + Y * shoot.range(0.10, 0.17);
            cane(m, base, end, spur, 0.0065, lod);
            let count = [9, 6, 4][lod];
            for i in 0..count {
                let azimuth = heading + 2.246 * i as f32 + GOLD * k as f32;
                let d = ray(azimuth);
                let node = end.lerp(base, ((i * 4) % 9) as f32 * 0.104);
                let reach = len * shoot.range(0.81, 1.13) * [1., 1.08, 1.22][lod];
                let lift = shoot.range(-0.42, 0.62) + [0.12, 0.09, 0.28][v];
                let wing = d.cross(Y) + Y * shoot.sym() * 0.51;
                // Young tips are lighter than mature leaves in the crown.
                let shade = (1.18 - 0.13 * k as f32) * shoot.range(0.79, 1.19);
                m.leaf(
                    node,
                    node + (d + Y * lift) * reach,
                    Y * (0.41 * reach),
                    wing * breadth * [1., 1.26, 1.74][lod],
                    [3, 2, 1][lod],
                    BROAD,
                    shade,
                );
            }
        }
    }
}
