//! Small reef residents and squid stations. Every site is derived from a
//! stable tile key. Motion is evaluated on the mesh rather than billboards.
use super::{atlas, botany, clearance, discoveries, ember, habitat, terrain, world, Camera, Mesh};
use crate::util::{Rng, TAU};
use glam::{vec3, Mat3, Vec3};
mod anatomy;
mod reef;
mod swimmers;
#[cfg(test)]
mod tests;
use anatomy::*;
// Float32 vertex channels carry two exact 12-bit values to the vertex
// shader. Decode them before interpolation. This avoids a larger stride on
// millions of unrelated reef vertices. Each local axis spans [-8,8).
pub(super) fn skin_payload(color: Vec3, local: Vec3) -> Vec3 {
    let pigment = (color * 1024.)
        .round()
        .clamp(Vec3::ZERO, Vec3::splat(4095.));
    let rest = (local * 256. + Vec3::splat(2048.))
        .round()
        .clamp(Vec3::ZERO, Vec3::splat(4095.));
    pigment * 4096. + rest
}

#[cfg(test)]
#[test]
fn rest_coordinates_survive_color_upload() {
    for i in 0..101 {
        let x = i as f32 * 0.01;
        let c = vec3(x, 1.81 - x, 0.021 + x * x);
        let p = vec3(1.5 * x, 0.31 - x, x * 10. - 4.);
        let code = skin_payload(c, p);
        let hi = (code / 4096.).floor();
        let low = code - hi * 4096.;
        assert!((hi / 1024. - c).abs().max_element() <= 0.00049);
        assert!((low / 256. - Vec3::splat(8.) - p).abs().max_element() <= 0.00196);
    }
}

pub(super) const NAMES: [&str; 7] = [
    "Pearl clam",
    "Giant squid",
    "Moray eel",
    "Seahorse",
    "Sea star",
    "Sea snail",
    "Giant clam",
];
pub(super) const FIRST: usize = 80;
// Metres along the body and the radius enclosing each moving section.
const SQUID: [(f32, f32); 6] = [
    (-2.38, 1.36),
    (-1.05, 1.28),
    (0.21, 1.17),
    (1.55, 1.82),
    (2.86, 1.84),
    (4.04, 1.9),
];
// Centre of the swimming envelope, radius, and photographic focus.
const SHAPE: [(f32, f32, f32); 7] = [
    (0.39, 0.73, 0.37),
    (0., 0., 0.),
    (0.60, 1.13, 0.86),
    (1.05, 0.95, 1.05),
    (0.11, 0.65, 0.115),
    (0.30, 0.77, 0.316),
    (0.39, 0.73, 0.37),
];
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;

// Pass only nearby swimmers to the reef shader. Fade at the score of the
// first excluded animal, so swimming across a crowd does not make a clam snap.
pub(super) fn contacts<const N: usize>(
    out: &mut [[f32; 4]; N],
    eye: Vec3,
    fish: impl Iterator<Item = (Vec3, f32)>,
) {
    let mut rank = [f32::INFINITY; N];
    let mut limit = 42.;
    out.fill([0.; 4]);
    for (p, r) in fish {
        let d2 = p.distance_squared(eye);
        if d2 > 51. * 51. || r < 0.065 || !d2.is_finite() {
            continue;
        }
        let score = d2.sqrt() / (0.73 + 0.56 * r.min(1.3));
        if score >= limit {
            continue;
        }
        let index = rank.partition_point(|x| *x <= score);
        if index == N {
            limit = score;
            continue;
        }
        limit = limit.min(rank[N - 1]);
        rank.copy_within(index..N - 1, index + 1);
        out.copy_within(index..N - 1, index + 1);
        rank[index] = score;
        out[index] = p.extend(r.min(2.6)).to_array();
    }
    for (m, d) in out.iter_mut().zip(rank) {
        m[3] *= ((limit - d) * 0.21).clamp(0., 1.);
    }
}

fn suited(kind: usize, id: usize, depth: f32) -> bool {
    match kind {
        0 | 6 => matches!(id, 0 | 1 | 4) && depth < 47.,
        1 => depth > 34. && matches!(id, 0 | 3 | 4 | 5),
        2 => matches!(id, 1 | 3 | 4 | 6) && depth < 71.,
        3 => matches!(id, 1 | 2 | 6) && depth < 42.,
        _ => true,
    }
}
fn allowed(key: u64, kind: usize) -> usize {
    let b = world::mix(key ^ (kind as u64 * 11091));
    match kind {
        1 => usize::from(b % 4 != 0),
        4 | 5 => 2 + (b % 5) as usize,
        0 | 2 | 3 | 6 => 1 + (b % 2) as usize,
        _ => 0,
    }
}
fn salt(seed: u64, i: i32, j: i32) -> u64 {
    world::key(seed, 0x54494445504f4f4c, i, j, 0)
}

// Deep sites are picked before looking at neighbouring tiles. The entire
// mantle and the sweeping reach of the arms must fit in open water.
fn deep(key: u64, i: i32, j: i32, ord: u64) -> Option<(Vec3, f32, f32)> {
    let mut g = Rng::new(world::mix(key ^ ord ^ 0x423066));
    let x = i as f32 * 64. + g.range(12., 52.);
    let z = j as f32 * 64. + g.range(12., 52.);
    let d = -terrain::rock_top(x, z);
    if d < 34. {
        return None;
    }
    let p = vec3(x, -d * g.range(0.45, 0.74), z);
    let id = habitat::sample(p).dominant();
    if !suited(1, id, d) {
        return None;
    }
    Some((p, g.range(0., TAU), g.range(1.15, 1.73)))
}

// Sea stars approach the side of a clam, where the fixed shell is
// widest. Reserve both their resting place and their full slow crawl.
// The clam's hard rim lies within .52 of its axis. No approach crosses it.
fn clam_hunter(
    m: &mut Mesh,
    t: &mut clearance::Tile,
    root: Vec3,
    f: Mat3,
    scale: f32,
    id: usize,
    key: u64,
    first_vertex: usize,
    valid: &impl Fn(Vec3, f32) -> bool,
) -> Option<(Vec3, Vec3, f32)> {
    let mut g = Rng::new(world::mix(key ^ 0x73656173746172));
    if !g.chance(0.65) {
        return None;
    }
    let mirror = if g.chance(0.5) { -1. } else { 1. };
    let s = scale * g.range(0.48, 0.69);
    for sign in [mirror, -mirror] {
        let d = -f.x_axis * sign;
        let q = root - d * (0.579 * scale + 0.853 * s);
        let (p, n) = terrain::bed_contact(q.x, q.z);
        if (p.y - q.y).abs() > 0.068 * s || n.y < 0.72 || n.dot(f.y_axis) < 0.97 {
            continue;
        }
        let x = (d - n * d.dot(n)).normalize();
        let z = x.cross(n);
        let center = p + n * (0.11 * s);
        let r = 0.89 * s;
        if (p - root).dot(-d) < 0.526 * scale + r
            || !t.clear(center, r)
            || !valid(center, r)
            || ember::sample(world::active().seed, p).lava > 0.56
        {
            continue;
        }
        if (0..10).any(|k| {
            let a = TAU * k as f32 * 0.1;
            let u = p + (x * (0.57 * a.cos() + 0.11) + z * (0.57 * a.sin())) * s;
            (terrain::bed_contact(u.x, u.z).0.y - u.y).abs() > 0.044 * s
        }) {
            continue;
        }
        // The integer extension of the hinge angle identifies the hunter.
        // Its own phase stores the same clock and the signed track slope.
        let clock = 1. + g.below(64) as f32;
        for vertex in &mut m.vtx[first_vertex..] {
            if vertex.mat == 73. {
                vertex.motion[3] += 8. * clock;
            }
        }
        let mut star = Rig::new(m, p, Mat3::from_cols(x, n, z), s, world::mix(key));
        star.phase = -(clock + 0.5 + 0.49 * x.y);
        star.star(id);
        t.add_soft_blocks(&[(center, r)]);
        return Some((center, (n + x * 0.58).normalize(), s));
    }
    None
}

pub(super) fn settle(m: &mut Mesh, t: &mut clearance::Tile, flora: &Mesh, i: i32, j: i32) {
    let spec = world::active();
    if spec.generator < 5 {
        return;
    }
    let key = salt(spec.seed, i, j);
    let border = botany::border_routes(i, j);
    let paths = clearance::orbits(flora);
    // Include unpaired walkers. Their solitary tracks do not add any
    // barriers to the swim map, but later neighbours must avoid them.
    let stages: Vec<_> = t
        .fauna
        .iter()
        .map(|&(p, _, s, id)| (p, s * (botany::benthic::guard(id) + 0.36)))
        .collect();
    let valid = |p: Vec3, r: f32| {
        !clearance::reserved(p, r)
            && clearance::resident_clear(p, r)
            && !border(p, r)
            && !paths.iter().any(|o| o.overlaps(p, r))
            && !discoveries::bed_reserved(p, r)
            && stages
                .iter()
                .all(|&(q, d)| q.distance_squared(p) > (r + d).powi(2))
    };
    let trace = std::env::var_os("MOONVEIL_TIDE_LOG").is_some();
    let record = |tile: &mut clearance::Tile, k: usize, at: Vec3, f: Vec3, s: f32| {
        tile.features.push((at, f, s, FIRST + k));
        if trace {
            eprintln!(
                "Tide {k} {} {} {} {} {} {} {s}",
                at.x, at.y, at.z, f.x, f.y, f.z
            );
        }
    };
    if allowed(key, 1) > 0 {
        for ord in 0..27 {
            let Some((p, yaw, s)) = deep(key, i, j, ord) else {
                continue;
            };
            let f = Mat3::from_rotation_y(yaw);
            let cover = SQUID.map(|(z, r)| (p + f.z_axis * (z * s), s * r));
            if !cover
                .iter()
                .all(|&(p, r)| t.clear(p, r) && terrain::sphere_clear(p, r) && valid(p, r))
            {
                continue;
            }
            let first = m.vtx.len();
            let mut rig = Rig::new(m, p, f, s, world::mix(key ^ ord));
            rig.squid();
            crate::island::salvage::anchored(m, p, s, NAMES[1], first);
            t.add_soft_blocks(&cover);
            let aim = (f.x_axis + f.z_axis * 0.27 + Y * 0.07).normalize();
            record(t, 1, p + f.z_axis * s * 0.36, aim, s);
            break;
        }
    }
    let offset = vec3(64. * i as f32, 0., 64. * j as f32);
    // Avoid crowding established reefs. Reuse sheltered clear spots and sample
    // separate candidate sequences for the different families.
    for k in [0, 2, 3, 5, 4, 6] {
        let count = allowed(key, k);
        let mut done = 0;
        for attempt in 0..164 {
            if done == count {
                break;
            }
            let u = world::key(key, 0x72656566, k as i32, attempt, 13);
            let mut g = Rng::new(u);
            // Prefer scattered groups of grazers and den animals on
            // occupied banks. Preserve broad stretches of open sand.
            let q = if attempt % 3 == 0 && !t.fauna.is_empty() {
                let (home, _, size, _) = t.fauna[g.below(t.fauna.len())];
                let spot = home + ray(g.range(0., TAU)) * g.range(1.65 + size, 4.6);
                if (spot - offset - Vec3::splat(32.))
                    .with_y(0.)
                    .abs()
                    .max_element()
                    > 29.2
                {
                    continue;
                }
                spot
            } else {
                offset + vec3(g.range(2.8, 61.2), 0., g.range(2.8, 61.2))
            };
            let (root, y) = terrain::bed_contact(q.x, q.z);
            if root.y > -2.1
                || root.y < -112.
                || y.y
                    < if k == 3 {
                        0.53
                    } else if k == 4 {
                        0.68
                    } else {
                        0.84
                    }
            {
                continue;
            }
            let mut scale = match k {
                0 | 6 => g.range(0.91, 1.84),
                2 => g.range(0.64, 1.03),
                3 => g.range(0.48, 0.76),
                4 => g.range(0.41, 0.96),
                _ => g.range(0.32, 0.73),
            };
            if attempt > 65 {
                scale *= 0.81;
            }
            let (h, guard, focus) = SHAPE[k];
            let center = root + y * (h * scale);
            let r = guard * scale;
            if !t.clear(center, r)
                || !valid(center, r)
                || ember::sample(spec.seed, root).lava > 0.66
            {
                continue;
            }
            let id = habitat::sample(root).dominant();
            if !suited(k, id, -root.y) {
                continue;
            }
            if k == 3 && !terrain::sphere_clear(center, scale * 0.82) {
                continue;
            }
            let yaw = g.range(0., TAU);
            let direction = vec3(yaw.sin(), 0., yaw.cos());
            let z = (direction - direction.dot(y) * y).normalize();
            let f = Mat3::from_cols(y.cross(z), y, z);
            if k != 3
                && [f.x_axis, -f.x_axis, f.z_axis, -f.z_axis].iter().any(|d| {
                    let v = root + *d * (0.36 * scale);
                    (terrain::rock_top(v.x, v.z) - v.y).abs()
                        > scale * if k == 2 { 0.14 } else { 0.073 }
                })
            {
                continue;
            }
            let first_vertex = m.vtx.len();
            let mut rig = Rig::new(m, root, f, scale, u);
            let dir = match k {
                0 | 6 => {
                    rig.clam(k == 0);
                    z + y * 0.67
                }
                2 => {
                    rig.moray(id);
                    z * 0.62 + f.x_axis + y * 0.085
                }
                3 => {
                    rig.horse(id);
                    f.x_axis + z * 0.22 + y * 0.04
                }
                4 => {
                    rig.star(id);
                    z * 0.46 + y
                }
                _ => {
                    rig.snail(id);
                    f.x_axis + z * 0.57 + y * 0.28
                }
            }
            .normalize();
            crate::island::salvage::anchored(
                m,
                root + y * scale * focus,
                scale * 0.47,
                NAMES[k],
                first_vertex,
            );
            if matches!(k, 0 | 6) {
                let hunter = m.vtx.len();
                if let Some((c, d, s)) =
                    clam_hunter(m, t, root, f, scale, id, u, first_vertex, &valid)
                {
                    crate::island::salvage::anchored(m, c, s * 0.45, NAMES[4], hunter);
                    record(t, 4, c, d, s);
                }
            }
            t.add_soft_blocks(&[(center, r)]);
            record(t, k, root + y * scale * focus, dir, scale);
            done += 1;
        }
    }
}

// Older authored clam beds keep their orientation and clearances.
pub(super) fn shell(m: &mut Mesh, p: Vec3, y: Vec3, x: Vec3, s: f32) {
    let seed = world::key(
        world::active().seed,
        0x7368656c6c,
        (p.x * 64.).round() as i32,
        (p.z * 64.).round() as i32,
        0,
    );
    let y = y.normalize();
    let z = x.normalize().cross(y).normalize();
    let f = Mat3::from_cols(y.cross(z), y, z);
    let first = m.vtx.len();
    Rig::new(m, p, f, s, seed).clam(seed % 4 == 0);
    crate::island::salvage::anchored(
        m,
        p + y * s * 0.18,
        s * 0.52,
        NAMES[if seed % 4 == 0 { 0 } else { 6 }],
        first,
    );
}

fn frame(mut c: Camera, (at, dir, s, id): clearance::Feature) -> Option<Camera> {
    let k = id - FIRST;
    let dist = match k {
        1 => 8.3,
        2 => 2.52,
        3 => 2.07,
        4 => 1.60,
        5 => 1.66,
        _ => 1.85,
    };
    for a in [0f32, 0.28, -0.5, 0.73, -0.89, 1.53, -1.34, 2.88] {
        let rise = if a.abs() > 0.7 { 0.21 } else { 0. };
        let axis = (Mat3::from_rotation_y(a) * dir + Y * rise).normalize();
        let eye = at + axis * (dist * s).max(if k == 5 { 0.675 } else { 0.82 });
        if eye.y > -0.49 || !terrain::sphere_clear(eye, 0.31) || !clearance::clear(eye, 0.24) {
            continue;
        }
        if !(1..8).all(|i| {
            let p = eye.lerp(at, i as f32 / 8.);
            terrain::sphere_clear(p, 0.06) && clearance::swimmable(p, 0.035)
        }) {
            continue;
        }
        c.look(eye, at);
        c.fov = if k == 1 { 42. } else { 49. };
        if world::can_swim(c, &[]) {
            return Some(c);
        }
    }
    None
}
pub(super) fn exact(c: Camera, index: usize) -> Option<Camera> {
    let mut pool = clearance::features();
    pool.retain(|f| f.3 == FIRST + index && c.eye.distance(f.0) < 102.);
    let score = |a: &clearance::Feature| {
        let d = c.eye.distance(a.0);
        d + if d < if index == 1 {
            9. * a.2
        } else {
            2.7 * a.2 + 0.5
        } {
            68.
        } else {
            0.
        }
    };
    pool.sort_by(|a, b| {
        score(a)
            .total_cmp(&score(b))
            .then_with(|| a.0.x.total_cmp(&b.0.x))
    });
    pool.into_iter().find_map(|a| frame(c, a))
}
pub(super) fn approach(mut c: Camera, index: usize) -> Option<Camera> {
    let targets = atlas::points()?;
    if index == 1 {
        let seed = world::active().seed;
        let mut sites = Vec::new();
        for i in -16..16 {
            for j in -16..16 {
                let key = salt(seed, i, j);
                if allowed(key, 1) == 0 {
                    continue;
                }
                let p = vec3(64. * i as f32 + 32., 0., 64. * j as f32 + 32.);
                let d = (p - c.eye).with_y(0.).length();
                if d < 98. {
                    continue;
                }
                sites.push((d, i, j, key));
            }
        }
        sites.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, i, j, key) in sites.into_iter().take(93) {
            for ord in 0..3 {
                if let Some((p, a, s)) = deep(key, i, j, ord) {
                    let eye = p + Mat3::from_rotation_y(a).x_axis * s * 8. + Y * s;
                    if terrain::sphere_clear(eye, 2.4) && terrain::sphere_clear(p, 5.) {
                        c.look(eye, p);
                        c.fov = 46.;
                        return Some(c);
                    }
                }
            }
        }
    }
    let biomes = match index {
        0 | 6 => [1, 4, 0],
        1 => [5, 0, 3],
        2 => [3, 4, 1],
        3 => [2, 1, 6],
        _ => [4, 6, 1],
    };
    biomes
        .into_iter()
        .map(|id| targets[id])
        .find(|v| v.eye.distance(c.eye) > 40.)
}
