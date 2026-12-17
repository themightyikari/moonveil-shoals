//! Dune roots follow the leeward edge of the storm line. Adjacent
//! tussocks share a wind direction and height envelope. Short heath
//! replaces the dry straw in the sheltered gaps farther up the dune.
use super::*;
use crate::island::{atoll, garrison, upland};
const FOLIAGE: f32 = 5.;
fn ribbon_vertex(mesh: &mut Mesh, p: Vec3, n: Vec3, tint: Vec3, flex: f32, uv: [f32; 3]) -> u32 {
    let id = mesh.v(p, n, tint, FOLIAGE, flex);
    mesh.motion([uv[0], uv[1], uv[2], -7.]);
    id
}
fn bunch(mesh: &mut Mesh, p: Vec3, h: f32, lean: Vec3, straw: f32, g: &mut Rng) {
    let root = vec3(0.24, 0.29, 0.092).lerp(vec3(0.39, 0.29, 0.12), straw);
    let shoots = vec3(0.60, 0.71, 0.26).lerp(vec3(0.87, 0.74, 0.43), straw);
    let theta = g.range(0., TAU);
    let count = 12 + g.below(8);
    for i in 0..count {
        let radial = (i as f32 + 0.5) / count as f32;
        let angle = theta + 2.39996 * i as f32 + g.sym() * 0.12;
        let (s, c) = angle.sin_cos();
        let toward = vec3(s, 0., c);
        let axis = toward.cross(Vec3::Y);
        let base = p + toward * radial * h * 0.079 - Vec3::Y * 0.037;
        let reed = i <= 1 && h > 0.37 && g.chance(0.41);
        let length = h * if reed {
            g.range(1.08, 1.39)
        } else {
            g.range(0.81, 1.16) * (1. - 0.19 * radial)
        };
        let bend = if reed {
            0.12
        } else {
            radial * g.range(0.58, 1.05)
        };
        let width = h * if reed { 0.0079 } else { g.range(0.013, 0.032) };
        let end = shoots * g.range(0.78, 1.16);
        let at = |u: f32| {
            base + length
                * (toward * (bend * u * u * 0.73)
                    + lean * (0.24 * u * u)
                    + Vec3::Y * (u - 0.62 * bend * u * u * u))
        };
        let strength = (0.55 * h).sqrt().clamp(0.22, 0.76);

        for j in 0..=3 {
            let u = j as f32 / 3.;
            let n = (toward + Vec3::Y * (0.25 + 0.79 * bend * u)).normalize();
            let tint = root.lerp(end, u) * (0.62 + 0.38 * u);
            let w = width * (1. - 0.94 * u * u);
            let point = at(u);
            for side in [-1., 1.] {
                let norm = (n + 0.32 * axis * side).normalize();
                let id = ribbon_vertex(
                    mesh,
                    point + axis * (side * w),
                    norm,
                    tint,
                    strength * u,
                    [side, u, 6.],
                );
                if j > 0 && side > 0. {
                    mesh.quad(id - 3, id - 1, id, id - 2);
                }
            }
        }
        if reed {
            // Paired flanges make a narrow grain head visible from either side.
            let a = at(1.);
            let stem = (a - at(0.86)).normalize_or_zero();
            let w = h * g.range(0.014, 0.024);
            for side in [axis, toward] {
                let head = vec3(0.94, 0.81, 0.52) * g.range(0.7, 1.);
                let normal = stem.cross(side).normalize_or_zero();
                let u = ribbon_vertex(mesh, a, normal, head * 0.65, strength, [0., 0., 6.]);
                let v = ribbon_vertex(
                    mesh,
                    a + side * w + stem * h * 0.053,
                    normal,
                    head,
                    strength,
                    [1., 0.38, 6.],
                );
                let hi = ribbon_vertex(
                    mesh,
                    a + stem * h * 0.18,
                    normal,
                    head * 1.08,
                    strength,
                    [0., 1., 6.],
                );
                let b = ribbon_vertex(
                    mesh,
                    a - side * w + stem * h * 0.053,
                    normal,
                    head,
                    strength,
                    [-1., 0.38, 6.],
                );
                mesh.quad(u, v, hi, b)
            }
        }
    }
}
fn heath(mesh: &mut Mesh, p: Vec3, size: f32, lean: Vec3, g: &mut Rng) {
    let deep = vec3(0.18, 0.26, 0.095);
    let grey = vec3(0.46, 0.57, 0.33).lerp(vec3(0.59, 0.59, 0.23), g.f32());
    for i in 0..9 {
        let a = i as f32 * 2.4 + 0.17 * g.sym();
        let out = vec3(a.cos(), 0., a.sin());
        let side = Vec3::Y.cross(out);
        let h = size * g.range(0.84, 1.1);
        let base = p - Vec3::Y * 0.042;
        let tip =
            p + h * (Vec3::Y * (1. - i as f32 * 0.061) + out * (i as f32 * 0.11) + lean * 0.16);
        let tint = grey * g.range(0.84, 1.13);
        for j in 0..=3 {
            let u = j as f32 / 3.;
            let center = base.lerp(tip, u);
            let v = ribbon_vertex(
                mesh,
                center - side * h * 0.04,
                out,
                deep.lerp(tint, u * 0.61),
                u * 0.23,
                [-1., u, 5.],
            );
            ribbon_vertex(
                mesh,
                center + side * h * 0.04,
                out,
                deep.lerp(tint, u * 0.61),
                u * 0.23,
                [1., u, 5.],
            );
            if j > 0 {
                let prev = v - 2 - 8;
                mesh.quad(prev, v, v + 1, prev + 1);
            }
            for t in [-1., 1.] {
                let spur = (t * side + out * 0.36 + Vec3::Y * g.range(0.43, 1.13)).normalize();
                let width = spur.cross(Vec3::Y).normalize_or_zero();
                let n = (Vec3::Y - spur * 0.45).normalize();
                let tone = deep.lerp(tint, 0.44 + 0.56 * u);
                let flex = u * 0.23;
                let leaf = center + spur * h * g.range(0.29, 0.5);
                let middle = center.lerp(leaf, 0.59) + Vec3::Y * h * 0.08;
                let index = ribbon_vertex(mesh, center, n, tone * 0.59, flex, [0., 0., 1.]);
                ribbon_vertex(
                    mesh,
                    middle - width * h * 0.096,
                    n,
                    tone * 0.95,
                    flex,
                    [-1., 0.59, 1.],
                );
                ribbon_vertex(mesh, leaf, n, tone * 1.09, flex, [0., 1., 1.]);
                ribbon_vertex(
                    mesh,
                    middle + width * h * 0.096,
                    n,
                    tone,
                    flex,
                    [1., 0.59, 1.],
                );
                mesh.quad(index, index + 1, index + 2, index + 3)
            }
        }
    }
}
pub(super) fn grow(s: &Survey, mesh: &mut Mesh) {
    let n = s.axis.len();
    let seed = world::active().seed;
    let mut clumps = [0, 0];
    for (i, &cm) in s.cm.iter().enumerate() {
        if !(85..=1480).contains(&cm) {
            continue;
        }
        let (x, z) = (i % n, i / n);
        if x == 0 || z == 0 {
            continue;
        }
        let cell_x = s.axis[x] - s.axis[x - 1];
        let cell_z = s.axis[z] - s.axis[z - 1];
        let mut g = Rng::new(world::key(
            seed,
            STRAND ^ 0x4d415252414d,
            x as i32,
            z as i32,
            0,
        ));
        if !g.chance(0.75 * cell_x * cell_z) {
            continue;
        }
        let u = s.axis[x] - cell_x * g.f32();
        let v = s.axis[z] - cell_z * g.f32();
        let (p, normal) = terrain::bed_contact(u, v);
        let Some(b) = s.sample(p, normal.y) else {
            continue;
        };
        if !matches!(b.kind, Kind::Dune | Kind::Shingle)
            || b.run < 0.31
            || p.y < 0.66
            || normal.y < 0.79
            || terrain::in_temple(p)
            || garrison::sites::wild_grass_blocked(p)
            || (p.y - terrain::floor(u, v)).abs() > 0.028
        {
            continue;
        }
        let shoreward = s.toward_water(p);
        let along = shoreward.cross(Vec3::Y);
        let shelter = vnoise2(u * 0.17, v * 0.17, s.salt ^ 221);
        let pockets = vnoise2(u * 0.58, v * 0.58, s.salt ^ 336);
        let density = ramp(0.23, 0.74, 0.64 * shelter + 0.36 * pockets + 0.14)
            * ramp(0.31, 0.49, b.run)
            * (1. - 0.84 * b.shingle);
        if !g.chance(density) {
            continue;
        }
        let lean = along * 0.57 - shoreward * 0.67;
        let straw = (0.84 - 0.56 * shelter + 0.28 * g.f32()).min(1.);
        let size = g.range(0.37, 0.82) * (0.8 + 0.29 * pockets);
        let shrub = b.run > 0.51 && shelter > 0.46 && g.chance(0.42);
        for k in 0..(3 + g.below(4)) {
            let pos = p + along * g.sym() * 0.8 + shoreward * g.sym() * 0.4;
            let (q, n) = terrain::bed_contact(pos.x, pos.z);
            // A child can land almost a metre from its colony. A clear
            // parent does not guarantee the child is off the paved lane.
            if n.y < 0.80
                || q.y < 0.62
                || (q.y - pos.y).abs() > 0.35
                || terrain::in_temple(q)
                || garrison::sites::wild_grass_blocked(q)
                || (q.y - terrain::floor(q.x, q.z)).abs() > 0.027
            {
                continue;
            }
            if s.sample(q, n.y).is_none_or(|zone| zone.run < 0.30) {
                continue;
            }
            if let Some(island) = atoll::near(seed, q.x, q.z) {
                let (u, v) = island.local(q);
                if upland::path_wear(island, u, v) >= upland::GRASS_TREAD {
                    continue;
                }
            }
            if shrub && k == 0 {
                heath(mesh, q, size * 0.71, lean, &mut g);
                clumps[1] += 1;
            } else {
                bunch(mesh, q, size * g.range(0.57, 1.12), lean, straw, &mut g);
                clumps[0] += 1;
            }
        }
    }
    eprintln!(
        "Shore vegetation {} marram clumps, {} heath shrubs",
        clumps[0], clumps[1]
    );
}
