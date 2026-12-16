//! Local habitats on the outskirts of older districts. All survey points and
//! orientations come from world geometry before individual tile requests.
use super::{
    botany, discoveries, ember, habitat, midnight, nacre, ruins, shoal, terrain, world, Camera,
    Mesh,
};
use crate::{
    fish::species::SpeciesId,
    util::{Rng, TAU},
};
use glam::{vec3, Vec3};
use std::sync::{Arc, RwLock};
mod art;
const Y: Vec3 = Vec3::Y;
const BAND: [usize; 4] = [3, 0, 6, 5];
const SALT: u64 = 0x686f_6c6c_6f77_3137;
#[derive(Clone, Copy, Debug)]
struct Site {
    kind: usize,
    key: u64,
    p: Vec3,
    x: Vec3,
    z: Vec3,
    eye: Vec3,
    focus: Vec3,
}
impl Site {
    fn local(self, x: f32, y: f32, z: f32) -> Vec3 {
        self.p + self.x * x + Y * y + self.z * z
    }
    fn floor(self, x: f32, z: f32) -> Vec3 {
        seat(self.local(x, 0., z))
    }
    fn camera(&self, mut c: Camera) -> Camera {
        c.look(self.eye, self.focus);
        c.fov = [63., 67., 66., 60.][self.kind];
        c
    }
    fn report(&self) {
        if std::env::var_os("MOONVEIL_SITES17").is_some() {
            eprintln!(
                "Hollow {} eye {:?} at {:?} fov {} seed {} key {}",
                self.kind,
                self.eye,
                self.focus,
                [63, 67, 66, 60][self.kind],
                world::active().seed,
                self.key
            );
        }
    }
}
fn seat(p: Vec3) -> Vec3 {
    p.with_y(terrain::rock_top(p.x, p.z))
}
fn ray(a: f32) -> Vec3 {
    vec3(a.cos(), 0., a.sin())
}
#[derive(Default)]
struct Places {
    sites: Vec<Site>,
    near: Vec<Vec<usize>>,
}
fn bin(p: Vec3) -> usize {
    let axis = |x: f32| ((x / 64.).floor() as i32 + 16).clamp(0, 31) as usize;
    axis(p.x) + 32 * axis(p.z)
}
impl Places {
    fn neighbors(&self, p: Vec3) -> impl Iterator<Item = &Site> {
        self.near
            .get(bin(p))
            .into_iter()
            .flatten()
            .map(|&k| &self.sites[k])
    }
}
static CACHE: RwLock<Option<(world::Spec, Arc<Places>)>> = RwLock::new(None);
fn plan() -> Arc<Places> {
    let spec = world::active();
    if let Some((s, h)) = &*CACHE.read().unwrap() {
        if *s == spec {
            return h.clone();
        }
    }
    let mut cache = CACHE.write().unwrap();
    if let Some((s, h)) = &*cache {
        if *s == spec {
            return h.clone();
        }
    }
    let h = Arc::new(if spec.generator >= 5 {
        survey(spec.seed)
    } else {
        Places::default()
    });
    *cache = Some((spec, h.clone()));
    h
}

fn survey(seed: u64) -> Places {
    let mut sites: Vec<Site> = Vec::new();
    let mut centers = Vec::new();
    for f in ember::fields(seed) {
        centers.push((0, f.key, f.dormant));
    }
    for f in nacre::fields(seed) {
        centers.push((1, f.key, f.cave));
    }
    for f in ruins::districts(seed) {
        centers.push((2, f.key, f.court));
    }
    for f in midnight::fields(seed) {
        centers.push((3, f.key, f.fall));
    }
    // Prefer the sheltered end of each existing biome. Also survey isolated
    // shelves so even seeds with a short coast get more than one occurrence.
    for kind in 0..4 {
        let mut n = 0;
        for (_, key, center) in centers.iter().copied().filter(|&(k, _, _)| k == kind) {
            let mut g = Rng::new(world::mix(key ^ SALT));
            let mut best = None;
            let mut rank = f32::INFINITY;
            for j in 0..58 {
                let p = center + ray(g.range(0., TAU)) * g.range(23., 63.);
                if let Some((s, r)) = candidate(kind, p, world::mix(key ^ SALT ^ j), &sites) {
                    if r < rank {
                        best = Some(s);
                        rank = r;
                    }
                    if rank < 1.48 {
                        break;
                    }
                }
            }
            if let Some(s) = best {
                sites.push(s);
                n += 1;
            }
        }
        let mut g = Rng::new(world::mix(seed ^ SALT ^ kind as u64));
        for _ in 0..16000 {
            if n >= 6 {
                break;
            }
            let p = vec3(g.range(-989., 989.), 0., g.range(-989., 989.));
            if let Some((s, _)) = candidate(
                kind,
                p,
                world::key(seed, SALT, p.x as i32, p.z as i32, kind as u64),
                &sites,
            ) {
                sites.push(s);
                n += 1;
            }
        }
    }
    for s in &sites {
        s.report();
    }
    // Index across tile borders so neither colony reservation nor
    // feeding behavior has to visit the entire world for each sample.
    let mut near = vec![Vec::new(); 1024];
    for (k, site) in sites.iter().enumerate() {
        let center = bin(site.p);
        let (x, z) = (center % 32, center / 32);
        for i in x.saturating_sub(1)..=(x + 1).min(31) {
            for j in z.saturating_sub(1)..=(z + 1).min(31) {
                near[i + 32 * j].push(k)
            }
        }
    }
    Places { sites, near }
}
fn candidate(kind: usize, p: Vec3, key: u64, sites: &[Site]) -> Option<(Site, f32)> {
    let pos = p.with_y(0.);
    if pos.abs().max_element() > 998.
        || pos.abs().max_element() < 273.
        || sites
            .iter()
            .any(|s| s.p.with_y(0.).distance_squared(pos) < 68. * 68.)
    {
        return None;
    }
    let bed = habitat::column(p.x, p.z);
    if bed.dominant() != BAND[kind] || bed.weights[BAND[kind]] < 0.39 {
        return None;
    }
    let (p, up) = terrain::bed_contact(p.x, p.z);
    if up.y < 0.7 || p.y > -[11., 12., 10., 38.][kind] || discoveries::reserved(p, 11.) {
        return None;
    }
    let mut g = Rng::new(key);
    let z = ray(g.range(0., TAU));
    let x = Y.cross(z);
    let mut best = None;
    let mut rank = f32::INFINITY;
    for (x, z) in [(x, z), (-x, -z), (z, -x), (-z, x)] {
        let mut lo = p.y;
        let mut hi = p.y;
        for (a, b) in [
            (-4., 0.),
            (4., 0.),
            (0., -4.),
            (0., 4.),
            (-3., -3.),
            (-3., 3.),
            (3., -3.),
            (3., 3.),
            (0., -7.),
        ] {
            let y = seat(p + x * a + z * b).y;
            lo = lo.min(y);
            hi = hi.max(y);
        }
        let rough = hi - lo;
        if rough > [4.8, 4.4, 3.4, 2.35][kind] {
            continue;
        }
        let eye = p - x * [1., 0.65, 1.25, 1.8][kind] - z * [10.8, 9.8, 9.7, 10.7][kind]
            + Y * ([4.65, 3.65, 3.8, 4.6][kind] + (hi - p.y) * 0.78);
        let focus = p
            + Y * ([2.25, 2.6, 2.14, 1.12][kind] + (hi - p.y) * 0.36)
            + z * [0., 2.2, 0.92, 0.][kind];
        if eye.y > -2. || discoveries::reserved(eye, 1.5) {
            continue;
        }
        if (0..=8).any(|i| {
            let q = eye.lerp(focus, 0.076 * i as f32);
            seat(q).y > q.y - 2.1 || !terrain::sphere_clear(q, 0.97)
        }) {
            continue;
        }
        let r = rough + 0.7 * (1. - bed.weights[BAND[kind]]) + 0.35 * (1. - up.y);
        if r < rank {
            best = Some(Site {
                kind,
                p,
                x,
                z,
                eye,
                focus,
                key,
            });
            rank = r;
        }
    }
    best.map(|s| (s, rank))
}

pub(super) fn view(kind: usize, cam: Camera) -> Option<Camera> {
    let layout = plan();
    let options: Vec<_> = layout.sites.iter().filter(|s| s.kind == kind).collect();
    let index = options
        .iter()
        .position(|s| s.p.distance_squared(cam.eye) < 22. * 22.)
        .map_or(0, |i| i + 1);
    let next = options
        .iter()
        .cycle()
        .skip(index)
        .take(options.len())
        .find(|s| super::clearance::swimmable(s.eye, 0.39))?;
    next.report();
    Some(next.camera(cam))
}

pub(super) fn gap(p: Vec3) -> f32 {
    if p.x.abs().max(p.z.abs()) < 252. {
        return 99.;
    }
    let mut best: f32 = 99.;
    for s in plan().neighbors(p) {
        let q = (p - s.p).with_y(0.);
        if q.length_squared() > 22. * 22. {
            continue;
        }
        let x = q.dot(s.x);
        let z = q.dot(s.z);
        let core = (x * x + z * z).sqrt() - [5.65, 6.45, 6.35, 6.75][s.kind];
        let lane = ((x + 0.12 * (-z)).powi(2) + (z + (-z).clamp(0., 11.)).powi(2)).sqrt() - 2.28;
        best = best.min(core.min(lane));
    }
    best
}

pub(super) fn populate(m: &mut Mesh, i: i32, j: i32, seed: u64) {
    if world::active().generator < 5 || i.abs().max(j.abs()) < 3 {
        return;
    }
    for &s in &plan().sites {
        if (s.p.x / 64.).floor() as i32 != i || (s.p.z / 64.).floor() as i32 != j {
            continue;
        }
        let mut g = Rng::new(s.key);
        art::build(m, s, &mut g);
        // Give each hunting ground a different small resident prey species.
        let kind = [2, 7, 0, 7][s.kind];
        let pivot = s.local(0., [2.56, 2.1, 2.05, 2.48][s.kind], -3.45);
        let n = 6 + g.below(8);
        for k in 0..n {
            let a = k as f32 * 2.39;
            shoal::migrant(
                m,
                kind,
                pivot + Y * g.sym() * 0.54,
                a,
                g.range(1.42, 2.49),
                0.39,
                g.range(0.19, 0.34),
            );
        }
        if s.kind == 3 || s.kind == 0 {
            shoal::migrant(
                m,
                3,
                s.local(0., 2.83, -3.4),
                g.range(0., TAU),
                2.54,
                -0.24,
                0.84,
            );
        }
        if std::env::var_os("MOONVEIL_SITES17").is_some() {
            eprintln!("Hollow tile {} {i} {j} seed {seed} school {n}", s.kind);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn steer(
    cam: Camera,
    p: Vec3,
    dir: Vec3,
    t: f32,
    length: f32,
    species: SpeciesId,
    dolphin: bool,
    goal: &mut Vec3,
) {
    if dolphin
        || length > 1.48
        || p.x.abs().max(p.z.abs()) < 251.
        || cam.eye.distance_squared(p) > 46. * 46.
    {
        return;
    }
    for &s in plan().neighbors(p) {
        let d = p - s.p;
        if d.length_squared() > 13. * 13. || d.y > 8. {
            continue;
        }
        let flow = d.dot(s.x);
        let phase = (s.key as u32 & 255) as f32 + length * 11.2;
        let a = 0.55 * t + phase;
        let depth = 0.3 * (1.68 * a).cos();
        let approach = (cam.eye - p).length();
        if approach < 2.2 {
            return;
        }
        // Pick at the slope of a bank before darting back into open water.
        // The large resident occasionally patrols the path to the feeding site.
        let (spot, strength) = if species == SpeciesId::Grouper {
            (
                s.local(2.7 * a.cos(), 1.99 + depth, -3.3 + 0.8 * a.sin()),
                0.36,
            )
        } else {
            let gather = (0.5 + 0.5 * (0.69 * t + phase * 0.04).sin()).powi(3);
            let sign = if flow < 0. { -1. } else { 1. };
            let pick = match s.kind {
                0 => s.local(
                    sign * (1.26 + 0.37 * a.cos()),
                    1.26 + depth,
                    -1.67 + 0.85 * a.sin(),
                ),
                1 => s.local(sign * 1.51, 2.47 + 0.54 * a.sin(), 2.87 * (a * 0.41).sin()),
                2 => s.local(
                    0.66 * a.cos(),
                    1.97 + depth,
                    -0.37 + 3.39 * (a * 0.83).sin(),
                ),
                _ => s.local(3.34 * a.sin(), 1.27 + depth, -1.77),
            };
            let wait = s.local(1.98 * (a * 0.44).cos(), 2.74 + depth, -3.18) + dir * 0.51;
            (wait.lerp(pick, gather), 0.27 + 0.54 * gather)
        };
        *goal = goal.lerp(spot, strength * (1. - d.length_squared() / 169.));
        return;
    }
}

pub(super) fn foragers(t: &mut super::clearance::Tile, _flora: &Mesh) {
    let animals = &mut t.fauna;
    t.features.retain(|&(p, n, size, id)| {
        if (1790..1797).contains(&id) {
            animals.push((p, n, size, id - 1790));
            false
        } else {
            true
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Changes active world. Run in isolation with --test-threads=1."]
    fn survey_channels() {
        let save = world::active();
        for seed in [693417, 405, 2036] {
            world::activate(world::Spec {
                seed,
                ..world::DEFAULT
            });
            let h = plan();
            for kind in 0..4 {
                let places: Vec<_> = h.sites.iter().filter(|s| s.kind == kind).collect();
                assert!(!places.is_empty(), "No habitat {kind} on {seed}");
                let mut walkers = 0;
                for &&s in &places {
                    let mut m = Mesh::default();
                    art::build(&mut m, s, &mut Rng::new(s.key));
                    assert!(m
                        .vtx
                        .iter()
                        .all(|v| Vec3::from(v.p).is_finite() && Vec3::from(v.n).is_normalized()));
                    assert!(m.idx.iter().all(|&i| (i as usize) < m.vtx.len()));
                    let mut solid = super::super::clearance::build(&m);
                    solid.features.append(&mut m.features);
                    foragers(&mut solid, &m);
                    walkers += solid.fauna.len();
                    for step in 0..=20 {
                        let q = s.eye + (s.focus - s.eye).normalize() * (step as f32 * 0.22);
                        assert!(
                            solid.passable(q, 0.21) && terrain::sphere_clear(q, 0.21),
                            "Blocked {kind} seed {seed} site {} step {step} at {q:?}",
                            s.key
                        );
                    }
                }
                eprintln!(
                    "Hollow survey {seed} kind {kind} sites {} scavengers {walkers}",
                    places.len()
                );
            }
        }
        world::activate(save);
    }
}
