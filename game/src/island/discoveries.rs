//! Regional placement precedes vegetation. A location is only eligible
//! where its biome covers a continuous footprint; all candidates are
//! determined by the seed before tiles or cameras are scheduled.
use super::*;
use std::sync::RwLock;
mod deeps;
mod forum;
mod yards;
pub(super) use deeps::moorings::{forest_path, salvage};
pub(super) use deeps::{deep_mesh, deep_views, deep_visit};
pub(super) use yards::graveyards;
const SALT: u64 = 0x61746c61735f3564;
pub const NAMES: [&str; 14] = [
    "Moonveil wreck",
    "Lagoon outrigger",
    "Kelp tug",
    "Submarine",
    "Flying boat",
    "Whale fall",
    "Sunken galley",
    "Brass sphere",
    "Beach chair",
    "Diving bell",
    "Shrine",
    "Weather station",
    "Clock",
    "David",
];
const R: [f32; 7] = [7., 7., 8., 8., 10., 9., 9.];
const H: [f32; 7] = [7., 6., 6., 6., 5., 5., 5.];
#[derive(Clone, Copy, Debug)]
pub struct Site {
    pub key: usize,
    pub p: Vec3,
    pub yaw: f32,
    pub scale: f32,
    pub radius: f32,
    pub coverage: usize,
    pub relief: f32,
    pub eye: Vec3,
    pub target: Vec3,
}
impl Site {
    pub fn camera(self) -> Camera {
        let mut c = Camera::new();
        c.look(self.eye, self.target);
        c.fov = 60.;
        c
    }
    fn near(&self, p: Vec3, r: f32) -> bool {
        let d = p - self.p;
        if d.x.abs() > r + 24. || d.z.abs() > r + 24. || d.y < -r - 2. || d.y > r + 12. {
            return false;
        }
        if d.with_y(0.).length_squared() < (self.radius + 0.65 + r).powi(2) {
            return true;
        }
        let arm = self.eye - self.target;
        let at =
            self.target + arm * ((p - self.target).dot(arm) / arm.length_squared()).clamp(0., 1.);
        p.distance_squared(at) < (1.48 + r).powi(2)
    }
}
static DATA: RwLock<Option<(world::Spec, Arc<Vec<Site>>)>> = RwLock::new(None);
pub fn all() -> Arc<Vec<Site>> {
    let s = world::active();
    if let Some((k, v)) = &*DATA.read().unwrap() {
        if *k == s {
            return v.clone();
        }
    }
    let mut slot = DATA.write().unwrap();
    if let Some((k, v)) = &*slot {
        if *k == s {
            return v.clone();
        }
    }
    let found = Arc::new(if s.generator >= 5 { plan(s) } else { vec![] });
    *slot = Some((s, found.clone()));
    found
}
pub fn reserved(p: Vec3, r: f32) -> bool {
    if world::active().generator < 5 {
        return false;
    }
    super::midnight::gap(world::active().seed, p) < r + 0.4
        || super::nacre::gap(world::active().seed, p) < r + 0.4
        || super::ember::gap(world::active().seed, p) < r + 0.4
        || forum::gap(p) < r + 0.22
        || all().iter().any(|site| site.near(p, r))
        || past::reserved(p, r)
        || deeps::reserved(p, r)
}
// The scatter pass can grow in close to a beam or a keel. Fish and large
// formations retain a larger exclusion volume including approach clearance.
pub fn distance(p: Vec3) -> f32 {
    let mut nearest = 48.0f32;
    for s in all().iter() {
        let d = (p - s.p).with_y(0.);
        if d.length_squared() > 59. * 59. {
            continue;
        }
        let axis = vec3(s.yaw.sin(), 0., s.yaw.cos());
        let b = d.dot(axis).abs();
        let a = d.dot(axis.cross(Vec3::Y)).abs();
        let along = s.radius
            * [
                0.86, 0.97, 0.94, 0.91, 0.99, 0.96, 0.96, 0.64, 0.73, 0.84, 0.66, 0.6, 0.93, 0.87,
            ][s.key];
        let beam = s.radius
            * [
                0.52, 0.67, 0.39, 0.55, 0.93, 0.41, 0.52, 0.64, 0.78, 0.86, 0.66, 0.6, 0.64, 0.82,
            ][s.key];
        let q = glam::vec2(a - along + 0.45 * beam, b - 0.55 * beam);
        nearest =
            nearest.min(q.max(glam::Vec2::ZERO).length() + q.max_element().min(0.) - 0.45 * beam);
    }
    nearest
        .min(deeps::distance(p))
        .min(forum::gap(p))
        .min(super::ember::gap(world::active().seed, p))
        .min(super::midnight::gap(world::active().seed, p))
        .min(super::nacre::gap(world::active().seed, p))
}
pub fn bed_reserved(p: Vec3, r: f32) -> bool {
    if distance(p) < r + 0.12 || past::reserved(p, r) || deeps::reserved(p, r) {
        return true;
    }
    all().iter().any(|s| {
        if p.distance_squared(s.eye) > 625. {
            return false;
        }
        let arm = s.eye - s.target;
        let at = s.target + arm * ((p - s.target).dot(arm) / arm.length_squared()).clamp(0., 1.);
        p.distance_squared(at) < (r + 0.53).powi(2)
    })
}
pub fn populate(m: &mut Mesh, i: i32, j: i32) {
    if world::active().generator < 5 {
        return;
    }
    let start = m.idx.len();
    past::populate(m, i, j);
    deep_mesh(m, i, j);
    forum::populate(m, i, j);
    for site in all().iter() {
        if (site.p.x / 64.).floor() as i32 == i && (site.p.z / 64.).floor() as i32 == j {
            relics::place(m, site.key % 7, site.key >= 7, site.p, site.yaw, site.scale);
        }
    }
    super::fouling::colonize(m, start, i, j);
    super::ember::populate(m, i, j);
    super::midnight::populate(m, i, j);
    super::nacre::populate(m, i, j);
}
fn hash(k: u64, shift: u32) -> f32 {
    ((k >> shift) & 65535) as f32 / 65535.
}
fn plan(s: world::Spec) -> Vec<Site> {
    let started = Instant::now();
    let mut choices: [Vec<(f32, Vec3, u64)>; 7] = Default::default();
    let h = |x, z| terrain::preview(s.seed, s.generator, s.relief, x, z);
    let outer = world::outer();
    let basins = pacific::banks(s.seed);
    // Preserve the actual passages and the seven chart entries. A retired
    // blanket exclusion used to leave 512 m of the most visited water empty.
    let mut paths = Vec::new();
    clearance::routes(|a, b| paths.push((a, b)));
    let entries = habitat::sites();
    let bay = vec3(0., -3., 54.);
    let route_distance = |p: Vec3| {
        paths
            .iter()
            .map(|&(a, b)| {
                let ab = b - a;
                let f = (ab.dot(p - a) / ab.length_squared().max(0.0001)).clamp(0., 1.);
                p.distance(a + ab * f)
            })
            .fold(f32::INFINITY, f32::min)
    };
    for j in -15i32..15 {
        for i in -15i32..15 {
            let local = i.abs().max(j.abs()) <= 4;
            for n in 0..if local { 105 } else { 46 } {
                let salt = world::key(s.seed, SALT, i, j, n + 1);
                let x = (i * 64) as f32 + 11. + 42. * hash(salt, 0);
                let z = (j * 64) as f32 + 11. + 42. * hash(salt, 16);
                let y = if local {
                    terrain::rock_top(x, z)
                } else {
                    h(x, z)
                };
                if !(-113.0..-5.1).contains(&y) {
                    continue;
                }
                let p = vec3(x, y, z);
                if ruins::distance(s.seed, p) < 21.
                    || super::midnight::gap(s.seed, p) < 22.
                    || super::nacre::gap(s.seed, p) < 22.
                {
                    continue;
                }
                // Preserve the sand apron and approaches to grouped aircraft.
                if basins
                    .iter()
                    .any(|b| b.large && (b.basin - p).with_y(0.).length_squared() < 47. * 47.)
                {
                    continue;
                }
                if local
                    && ((p - bay).length() < 20.
                        || entries.iter().any(|&e| (p - e).with_y(0.).length() < 17.)
                        || route_distance(p + Vec3::Y * 2.5) < 11.
                        || ((x - x.clamp(32., 94.)).hypot(z - 51.) < 19.))
                {
                    continue;
                }
                if outer
                    .iter()
                    .any(|c| (p - *c).with_y(0.).length_squared() < 40. * 40.)
                {
                    continue;
                }
                let b = habitat::column(x, z);
                let id = b.dominant();
                if id == 5 && y > -37. || id == 1 && y < -17. || id == 3 && y > -9. {
                    continue;
                }
                let slope =
                    (h(x + 3., z) - h(x - 3., z)).abs() + (h(x, z + 3.) - h(x, z - 3.)).abs();
                let deep = if id == 0 {
                    (-y - 11.).clamp(0., 10.) * 0.22
                } else {
                    0.
                };
                // Score a feasible approach from the matching habitat, with an
                // additional bay preference for the first wreck. Relief and
                // keel support are still hard constraints below.
                let access = (1. - p.distance(entries[id]) / 348.).max(0.).powi(2);
                let near_bay = (1. - p.distance(bay) / 269.).max(0.);
                let score = b.weights[id] * 4. - slope * 0.73
                    + hash(salt, 32) * 1.05
                    + deep
                    + 28. * access
                    + near_bay * if id == 0 { 59. } else { 7. };
                choices[id].push((score, p, salt));
            }
        }
    }
    let mut sites: Vec<Site> = Vec::new();
    for key in 0..14 {
        let id = key % 7;
        let small = key >= 7;
        let list = &mut choices[id];
        list.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut best = None;
        let mut merit = f32::NEG_INFINITY;
        let mut inspected = 0;
        for &(weight, mut p, salt) in list.iter() {
            if sites
                .iter()
                .any(|s| (s.p - p).with_y(0.).length() < if small { 31. } else { 62. })
            {
                continue;
            }
            let scale = if small {
                0.96 + hash(salt, 30) * 0.19
            } else {
                0.78 + hash(salt, 31) * 0.29
            };
            let radius = if small { 2.65 } else { R[id] } * scale;
            let top = if small {
                [2.6, 3.1, 4., 4.6, 4.2, 5.4, 5.25][id]
            } else {
                H[id]
            } * scale;
            if -p.y < top + 1.05 {
                continue;
            }
            inspected += 1;
            if inspected
                > if small {
                    140
                } else if id == 0 || id == 5 {
                    515
                } else {
                    280
                }
                && best.is_some()
            {
                break;
            }
            p.y = terrain::rock_top(p.x, p.z);
            let mut coverage = 0;
            let mut rough = 0.0f32;
            let mut inner = 0usize;
            for n in 0..12 {
                let theta = n as f32 * std::f32::consts::TAU / 12.;
                let d = vec3(theta.sin(), 0., theta.cos());
                let q = p + d * radius;
                let y = h(q.x, q.z);
                rough = rough.max((p.y - y).abs());
                if habitat::column(q.x, q.z).dominant() == id {
                    inner += 1;
                    coverage += 1;
                }
                let a = p + d * (if small { 10. } else { 19. });
                if habitat::column(a.x, a.z).dominant() == id {
                    coverage += 1;
                }
            }
            // A major hull needs a coherent interior and an apron. Smaller
            // remnants are also eligible in narrow arms of the same biome.
            if inner < if small { 5 } else { 7 }
                || coverage < if small { 9 } else { 12 }
                || rough > if small { 1.38 } else { 3.1 }
            {
                continue;
            }
            let proximity = if small {
                sites
                    .iter()
                    .find(|s| s.key == id)
                    .map_or(0., |a| 1.65 * (1. - (p - a.p).length() / 480.).max(0.))
            } else {
                0.
            };
            let depth = match id {
                0 => (-p.y - 9.).clamp(0., 10.) * 0.54,
                2 | 6 => (-p.y - 7.).clamp(0., 6.) * 0.11,
                _ => 0.,
            };
            let score = weight * 0.64 + coverage as f32 * 0.17 - rough * 1.63
                + proximity
                + hash(salt, 47) * 0.93
                + depth;
            if score <= merit {
                continue;
            }
            let dist = if small {
                [4.6, 5.4, 6.5, 6.5, 6.5, 8.9, 8.9][id]
            } else {
                [1.67, 1.67, 1.48, 1.40, 1.52, 1.40, 1.67][id] * radius
            };
            let focus = p + Vec3::Y
                * if small {
                    if id >= 5 {
                        2.55
                    } else {
                        1.55
                    }
                } else {
                    if id == 5 {
                        1.15 * scale
                    } else {
                        1.62 * scale
                    }
                };
            for turn in 0..8 {
                let yaw = hash(salt, 43) * std::f32::consts::TAU + turn as f32 * 2.399963;
                let dir = vec3(yaw.sin(), 0., yaw.cos());
                let eye = p
                    + dir * dist
                    + Vec3::Y
                        * if small {
                            if id >= 5 {
                                3.6
                            } else {
                                2.3
                            }
                        } else {
                            (0.25 * dist + 1.22).min(-1.8 - p.y)
                        };
                if eye.y > -1.25
                    || !terrain::safe(eye)
                    || !terrain::sphere_clear(eye, 1.2)
                    || habitat::sample(eye).dominant() != id
                {
                    continue;
                }
                if !(1..7).all(|k| {
                    let b = focus.lerp(eye, k as f32 / 7.);
                    b.y > terrain::rock_top(b.x, b.z) + 0.75
                }) {
                    continue;
                }
                // Measure the keel and both gunwales, not just a circle. A flat
                // cross-section in a sloping valley can seat a long narrow hull.
                let mut fit = score;
                if !small {
                    let along = dir.cross(Vec3::Y);
                    let width = [0.32, 0.52, 0.33, 0.43, 0.66, 0.26, 0.31][id];
                    let mut rise = 0.0f32;
                    for j in -3..=3 {
                        let long = j as f32 * 0.28;
                        for z in -1..=1 {
                            let a = p
                                + (along * long
                                    + dir * (width * z as f32 * (1. - 0.62 * long.abs())))
                                    * radius;
                            let dy = terrain::rock_top(a.x, a.z) - p.y;
                            rise = rise.max(dy.abs());
                        }
                    }
                    fit -= rise * if id == 0 || id == 5 { 4.3 } else { 2.15 };
                }
                if fit <= merit {
                    continue;
                }
                merit = fit;
                best = Some(Site {
                    key,
                    p,
                    yaw,
                    scale,
                    radius,
                    coverage,
                    relief: rough,
                    eye,
                    target: focus,
                });
                if small {
                    break;
                }
            }
        }
        if let Some(v) = best {
            eprintln!(
                "Site {} in {} at {:?}, fit {}/24, relief {:.2}m",
                NAMES[key],
                atlas::NAMES[id],
                v.p,
                v.coverage,
                v.relief
            );
            #[cfg(test)]
            assert!(super::midnight::gap(s.seed, v.p) >= 22.);
            #[cfg(test)]
            assert!(super::nacre::gap(s.seed, v.p) >= 22.);
            sites.push(v);
        } else {
            eprintln!("No fit for {} in {} candidates", NAMES[key], list.len());
        }
    }
    eprintln!(
        "{} discoveries planned in {:.3}s",
        sites.len(),
        started.elapsed().as_secs_f32()
    );
    sites
}
