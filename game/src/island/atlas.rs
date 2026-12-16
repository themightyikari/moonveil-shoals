//! Dive chart, route checks and a shared set of optical coefficients for the island.
use super::*;
use std::{collections::VecDeque, sync::RwLock};
pub const NAMES: [&str; 7] = [
    "Moonveil",
    "Tropical Lagoon",
    "Kelp Forest",
    "Ember Reef",
    "Mid-Pacific",
    "Abyss",
    "Ruins",
];
pub const INK: [u32; 7] = [
    0xcdadff, 0x62efd2, 0xbfdc76, 0xff936a, 0x65b5ff, 0xa2a5ff, 0xffd599,
];
pub const TINT: [[f32; 3]; 7] = [
    [0.48, 0.22, 0.68],
    [0.79, 0.86, 0.89],
    [0.77, 0.75, 0.47],
    [1.04, 0.34, 0.37],
    [0.46, 0.60, 1.08],
    [0.24, 0.22, 0.54],
    [0.64, 0.85, 0.70],
];
struct Survey {
    cameras: [Camera; 7],
    routes: [Vec<Vec3>; 7],
}
static REPORT: RwLock<Option<Survey>> = RwLock::new(None);
pub fn reset() {
    *REPORT.write().unwrap() = None;
}
pub fn points() -> Option<[Camera; 7]> {
    REPORT.read().unwrap().as_ref().map(|r| r.cameras)
}
pub fn lighting(p: Vec3, s: world::Spec) -> [[f32; 4]; 5] {
    let mut data = [[0.; 4]; 5];
    data[0][0] = world::palette(s) as f32;
    if s.generator < 3 || REPORT.read().unwrap().is_none() {
        return data;
    }
    // Water, particles, fog, transmitted light and reflected color share
    // a single field. Chart labels and placement retain the local habitat.
    let t = habitat::water(p);
    let w = t.weights;
    let mut tint = Vec3::ZERO;
    for i in 0..7 {
        tint += Vec3::from(TINT[i]) * w[i];
    }
    data[0] = [t.dominant() as f32, 1., t.slope, t.substrate];
    data[1] = tint
        .extend((w[0] + w[5] + w[3] * 0.18).clamp(0., 1.))
        .into();
    data[2] = [t.shelter, t.current, t.light, t.volcanic];
    data[3] = [w[0], w[1], w[2], w[3]];
    data[4] = [w[4], w[5], w[6], t.depth];
    data
}
pub fn bearing(v: Vec3) -> (&'static str, f32) {
    let deg = v.x.atan2(-v.z).to_degrees().rem_euclid(360.);
    (
        ["N", "NE", "E", "SE", "S", "SW", "W", "NW"][((deg + 22.5) / 45.) as usize % 8],
        deg,
    )
}
const SIDE: usize = 165;
const SEA: f32 = -1.55;
fn node(i: usize) -> Vec3 {
    vec3((i % SIDE) as f32 - 82., 0., (i / SIDE) as f32 - 82.) * 3. + Vec3::Y * SEA
}
fn grid(p: Vec3) -> usize {
    let ix = |a: f32| (a / 3. + 82.).round().clamp(0., 164.) as usize;
    ix(p.x) + SIDE * ix(p.z)
}
// A route can first reach the column through open water and then dive.
// Inflate the shallows by half a grid cell to stay well clear of land.
struct Net {
    parent: Vec<usize>,
}
impl Net {
    fn build(blocks: &[(Vec3, f32)]) -> Self {
        let mut wet: Vec<_> = (0..SIDE * SIDE)
            .map(|i| {
                let p = node(i);
                terrain::rock_top(p.x, p.z) < SEA - 0.58
            })
            .collect();
        for &(p, r) in blocks {
            if (p.y - SEA).abs() > r + 1.6 {
                continue;
            }
            let k = grid(p);
            let d = (r / 3.).ceil() as usize + 1;
            for j in (k / SIDE).saturating_sub(d)..=(k / SIDE + d).min(SIDE - 1) {
                for x in (k % SIDE).saturating_sub(d)..=(k % SIDE + d).min(SIDE - 1) {
                    let i = j * SIDE + x;
                    if node(i).distance(p) < r + 1.65 {
                        wet[i] = false;
                    }
                }
            }
        }
        // Reject a narrow skerry between two ocean samples.
        let mut parent = vec![usize::MAX; SIDE * SIDE];
        let start = grid(Camera::new().eye);
        let mut queue = VecDeque::from([start]);
        parent[start] = start;
        while let Some(i) = queue.pop_front() {
            let p = node(i);
            for j in [i.wrapping_sub(1), i + 1, i.wrapping_sub(SIDE), i + SIDE] {
                if j >= wet.len() || !wet[j] || parent[j] != usize::MAX {
                    continue;
                }
                let q = node(j);
                if q.distance_squared(p) > 10. {
                    continue;
                }
                let mid = (p + q) * 0.5;
                if terrain::rock_top(mid.x, mid.z) > SEA - 0.58 {
                    continue;
                }
                parent[j] = i;
                queue.push_back(j);
            }
        }
        Self { parent }
    }
    fn path(&self, eye: Vec3) -> Option<Vec<Vec3>> {
        let mut i = grid(eye);
        if self.parent[i] == usize::MAX {
            i = (0..self.parent.len())
                .filter(|&j| self.parent[j] != usize::MAX)
                .min_by_key(|&j| (node(j).distance_squared(eye.with_y(SEA)) * 100.) as u32)?;
            if node(i).distance(eye.with_y(SEA)) > 7. {
                return None;
            }
        }
        let mut path = vec![eye, eye.with_y(SEA)];
        loop {
            path.push(node(i));
            let next = self.parent[i];
            if next == i {
                break;
            }
            i = next;
        }
        path.reverse();
        Some(path)
    }
}
fn clear(p: Vec3, blocks: &[(Vec3, f32)]) -> bool {
    terrain::resolve(p, 0.36).distance_squared(p) < 0.00001
        && blocks
            .iter()
            .all(|(q, r)| p.distance_squared(*q) > (r + 0.35).powi(2))
}
fn vertical(eye: Vec3, blocks: &[(Vec3, f32)]) -> bool {
    if !terrain::safe(eye) || terrain::rock_top(eye.x, eye.z) > eye.y - 0.35 {
        return false;
    }
    let near = blocks
        .iter()
        .filter(|&&(q, r)| q.with_y(0.).distance(eye.with_y(0.)) < r + 0.5)
        .copied()
        .collect::<Vec<_>>();
    let n = ((-eye.y) * 2.5).ceil() as usize;
    (0..=n).all(|j| clear(eye.with_y(eye.y * (1. - j as f32 / n.max(1) as f32)), &near))
}
fn swimmable(path: &[Vec3], blocks: &[(Vec3, f32)]) -> bool {
    let mut probe = Camera::new();
    for &p in path {
        probe.swim(p - probe.eye, blocks);
        if probe.eye.distance(p) > 0.10 {
            return false;
        }
    }
    true
}
pub fn install(blocks: &[(Vec3, f32)]) {
    let spec = world::active();
    if spec.generator < 3 {
        return;
    }
    let mut net = None;
    let desired = habitat::sites();
    let mut routes: [Vec<Vec3>; 7] = std::array::from_fn(|_| vec![]);
    let mut cameras = [Camera::new(); 7];
    for (i, mut p) in desired.into_iter().enumerate() {
        let first = habitat::route(i);
        // Habitat selection checks terrain. Also test the actual, fully planted collision spheres.
        if !first.is_empty()
            && vertical(p, blocks)
            && habitat::sample(p).dominant() == i
            && cameras[..i].iter().all(|c| c.eye.distance(p) > 14.)
            && swimmable(&first, blocks)
        {
            cameras[i].look(p, p + vec3(0., -2.77, -10.));
            routes[i] = first;
            continue;
        }
        let net = net.get_or_insert_with(|| Net::build(blocks));
        let acceptable = |q: Vec3| {
            q.y < -0.45
                && q.y >= -119.
                && cameras[..i].iter().all(|c| c.eye.distance(q) > 14.)
                && habitat::sample(q).dominant() == i
                && vertical(q, blocks)
                && net.path(q).is_some_and(|path| swimmable(&path, blocks))
        };
        // Keep a displaced view looking at the same reef. Try a spiral near
        // the camera first, then search the connected shelf for that habitat.
        let mut target = p + vec3(0., -2.77, -10.);
        if !acceptable(p) {
            let mut found = false;
            for j in 1..=520 {
                let angle = j as f32 * 2.399963;
                let q = p + vec3(angle.cos(), 0., angle.sin()) * (0.38 * (j as f32).sqrt());
                for dy in [0., 1., -1.5, 3., -3.] {
                    let candidate = q + Vec3::Y * dy;
                    if acceptable(candidate) {
                        p = candidate;
                        found = true;
                        break;
                    }
                }
                if found {
                    break;
                }
            }
            if !found {
                let mut cells = (0..net.parent.len())
                    .filter(|&j| net.parent[j] != usize::MAX)
                    .collect::<Vec<_>>();
                cells.sort_by_key(|&j| (node(j).distance_squared(p) * 10.) as usize);
                'find: for j in cells {
                    let q = node(j);
                    let bottom = terrain::rock_top(q.x, q.z);
                    for y in [p.y, bottom + 5., bottom + 2., -3., -12., -28., -60.] {
                        if y > bottom + 0.75 && acceptable(q.with_y(y)) {
                            p = q.with_y(y);
                            target = p + vec3(0., -2.77, -10.);
                            found = true;
                            break 'find;
                        }
                    }
                }
            }
            eprintln!(
                "Repositioned {} from {:?} to {:?}  clear {}",
                NAMES[i], desired[i], p, found
            );
        }
        cameras[i].look(p, target);
        routes[i] = net.path(p).unwrap_or_default();
        eprintln!(
            "Habitat {} at {:?}  route {} nodes  weight {:0.3}",
            NAMES[i],
            p,
            routes[i].len(),
            habitat::sample(p).weights[i]
        );
    }
    for (i, c) in cameras.iter().enumerate() {
        eprintln!(
            "Chart {} {:?}  depth {:.1}  dominant {}  weight {:.2}",
            NAMES[i],
            c.eye,
            -c.eye.y,
            NAMES[habitat::sample(c.eye).dominant()],
            habitat::sample(c.eye).weights[i]
        );
    }
    *REPORT.write().unwrap() = Some(Survey { cameras, routes });
}
pub fn verify(blocks: &[(Vec3, f32)]) -> Result<(), String> {
    if world::active().generator < 3 {
        return Ok(());
    }
    let guard = REPORT.read().unwrap();
    let report = guard.as_ref().ok_or("Chart missing")?;
    for (i, c) in report.cameras.iter().enumerate() {
        let t = habitat::sample(c.eye);
        if report.routes[i].is_empty()
            || !world::can_swim(*c, blocks)
            || t.dominant() != i
            || !vertical(c.eye, blocks)
            || (t.weights.iter().sum::<f32>() - 1.).abs() > 0.001
            || t.weights.iter().any(|x| !x.is_finite() || *x < 0.)
        {
            return Err(format!(
                "Check seed {} at {} {:?}",
                world::active().seed,
                NAMES[i],
                c.eye
            ));
        }
        let mut swim = Camera::new();
        for &p in &report.routes[i] {
            let delta = p - swim.eye;
            swim.swim(delta, blocks);
            if swim.eye.distance(p) > 0.12 {
                return Err(format!(
                    "Route to {} blocked at {:?}, expected {:?}",
                    NAMES[i], swim.eye, p
                ));
            }
        }
        swim.swim(Vec3::Y * (1.6 - c.eye.y), blocks);
        if !swim.float {
            return Err(format!("Blocked ascent from {}", NAMES[i]));
        }
        eprintln!("Swam to {} and surfaced", NAMES[i]);
    }
    Ok(())
}
