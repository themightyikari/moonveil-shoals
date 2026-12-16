//! Wrecks and moorings from the island shelf to the deep basins. Their
//! bearing follows a clear approach across the slope. A separate survey
//! preserves the original named chart entries and their sightlines.
use super::*;
use std::f32::consts::TAU;
#[path = "instruments.rs"]
mod instruments;
#[path = "moorings.rs"]
pub(in crate::island) mod moorings;

const TYPES: [&str; 9] = [
    "Merchant wreck",
    "Lost submersible",
    "Drowned flying boat",
    "Whale fall",
    "Listening buoy",
    "Tidal astrolabe",
    "Lagoon outrigger",
    "Kelp tug",
    "Sunken galley",
];
const MODELS: [Option<usize>; TYPES.len()] = [
    Some(0),
    Some(3),
    Some(4),
    Some(5),
    None,
    None,
    Some(1),
    Some(2),
    Some(6),
];
const TOP: [f32; TYPES.len()] = [8., 7., 7., 5., 16., 12., 8., 7., 7.];
const SPACING: f32 = 96.;
const SAME_KIND: f32 = 202.;
const MAX_SITES: usize = 196;

// The Cove templates preserve these local headings after recovery. Probe
// along each hull and across its beam, independent of the approach camera.
fn facing(k: usize, yaw: f32) -> Vec3 {
    let a = yaw + [0.19, -0.569, -0.762, -0.258, 0., 0., -0.197, 0.123, -0.245][k];
    vec3(a.sin(), 0., a.cos())
}

#[derive(Default)]
struct Survey {
    // Berths lie well inside their owning tile. The tile index also lets
    // thousands of kelp and colony queries bypass a scan of the entire map.
    sites: Vec<Site>,
    yards: Arc<Vec<yards::Graveyard>>,
    next: Vec<usize>,
    index: Vec<Option<(usize, usize)>>,
}
static CACHE: RwLock<Option<(world::Spec, Arc<Survey>)>> = RwLock::new(None);
fn index(i: i32, j: i32) -> usize {
    ((j + 16) * 32 + i + 16) as usize
}
fn layout() -> Arc<Survey> {
    let spec = world::active();
    if let Some((k, v)) = &*CACHE.read().unwrap() {
        if *k == spec {
            return v.clone();
        }
    }
    let mut slot = CACHE.write().unwrap();
    if let Some((k, v)) = &*slot {
        if *k == spec {
            return v.clone();
        }
    }
    let survey = Arc::new(if spec.generator >= 5 {
        survey(spec)
    } else {
        Survey::default()
    });
    *slot = Some((spec, survey.clone()));
    survey
}
fn floor(p: Vec3) -> f32 {
    terrain::rock_top(p.x, p.z)
}
fn survey(spec: world::Spec) -> Survey {
    let start = Instant::now();
    let chart = all();
    let yards = graveyards();
    let outer = world::outer();
    let entries = habitat::sites();
    let mut paths = Vec::new();
    clearance::routes(|a, b| paths.push((a, (b - a).with_y(0.))));
    let mut sites: Vec<Site> = Vec::new();
    let mut order = Vec::new();
    // Random priority across the entire map. Keep one owner per tile for
    // streaming, but measure separation in metres across tile boundaries.
    for j in -16..16 {
        for i in -16..16 {
            let k = world::key(spec.seed, 0x626174687973, i, j, 0);
            order.push((k, i, j));
        }
    }
    order.sort_unstable();
    let mut counts = [0; TYPES.len()];
    for (key, i, j) in order {
        if sites.len() == MAX_SITES {
            break;
        }
        let gap = SPACING + 26. * hash(key, 16);
        for n in 1..=16 {
            let salt = world::key(spec.seed, key, i, j, n);
            let x = (i * 64) as f32 + 13. + 38. * hash(salt, 0);
            let z = (j * 64) as f32 + 13. + 38. * hash(salt, 16);
            let extent = x.abs().max(z.abs());
            if extent > world::bound() - 13. {
                continue;
            }
            let distance = |q: Vec3| (x - q.x).powi(2) + (z - q.z).powi(2);
            if sites.iter().any(|s| distance(s.p) < gap * gap)
                || yards.iter().any(|y| distance(y.centre) < 67. * 67.)
                || chart.iter().any(|s| distance(s.p) < 63. * 63.)
                || outer.iter().any(|q| distance(*q) < 41. * 41.)
            {
                continue;
            }
            // Protect chart arrivals, the arch and the actual swim routes.
            // Dropping the old 512 m square exclusion opens the inner shelf.
            if extent < 288.
                && (x.hypot(z - 54.) < 22.
                    || (x - x.clamp(32., 94.)).hypot(z - 51.) < 19.
                    || entries.iter().any(|&q| distance(q) < 19. * 19.)
                    || paths.iter().any(|&(a, v)| {
                        let t = v.dot(vec3(x, 0., z) - a) / v.length_squared().max(0.0001);
                        distance(a + v * t.clamp(0., 1.)) < 14. * 14.
                    }))
            {
                continue;
            }
            // The habitat depth is measured at swimming height above an
            // interpolated bed. Set draft from the rendered triangles.
            let p = vec3(x, terrain::rock_top(x, z), z);
            if !(-120.0..-8.0).contains(&p.y)
                || past::reserved(p, 18.)
                || ruins::distance(spec.seed, p) < 28.
                || crate::island::midnight::gap(spec.seed, p) < 22.
                || crate::island::nacre::gap(spec.seed, p) < 22.
            {
                continue;
            }
            let h = habitat::column(x, z);
            let biome = h.dominant();
            // Restrict the three regional silhouettes to their own biomes.
            // A plane needs open water, whale bones need depth. Instruments
            // with small feet can stand on broken ledges too narrow for keels.
            let mut preferences = [
                0.88 + h.shelter + 2.5 * h.weights[0],
                0.73 + h.volcanic + 2.5 * h.weights[3],
                1.26 + 2.6 * h.weights[4] + 0.5 * h.light,
                0.68 + 2.4 * h.weights[5] + h.shelter * 0.7,
                0.58 + h.current * 0.82,
                0.62 + h.substrate * 0.82,
                2.3 + h.weights[1],
                2.2 + h.weights[2],
                2.2 + h.weights[6],
            ];
            let mut kinds = [0, 1, 2, 3, 4, 5, 6, 7, 8];
            for k in kinds {
                preferences[k] += hash(world::key(spec.seed, salt, i, j, k as u64), 0) * 1.75;
                preferences[k] -= counts[k] as f32 * 0.055;
            }
            kinds.sort_unstable_by(|&a, &b| preferences[b].total_cmp(&preferences[a]));
            let mut found = None;
            let mut tried = 0;
            for k in kinds {
                if (k == 6 && biome != 1)
                    || (k == 2 && biome != 4)
                    || (k == 7 && biome != 2)
                    || (k == 8 && biome != 6)
                    || (k == 3 && p.y > -26.)
                    || (k == 1 && p.y > -17.)
                    || (MODELS[k].is_none() && n < 4 && h.slope < 0.55)
                    || (MODELS[k].is_some() && tried >= 2)
                {
                    continue;
                }
                if sites
                    .iter()
                    .any(|s| s.key == k && distance(s.p) < SAME_KIND * SAME_KIND)
                    || chart
                        .iter()
                        .any(|s| MODELS[k] == Some(s.key) && distance(s.p) < SAME_KIND * SAME_KIND)
                {
                    continue;
                }
                if MODELS[k].is_some() {
                    tried += 1;
                }
                if let Some(site) = fit(k, p, salt) {
                    found = Some(site);
                    break;
                }
            }
            if let Some(s) = found {
                #[cfg(test)]
                assert!(crate::island::midnight::gap(spec.seed, s.p) >= 22.);
                #[cfg(test)]
                assert!(crate::island::nacre::gap(spec.seed, s.p) >= 22.);
                counts[s.key] += 1;
                sites.push(s);
                break;
            }
        }
    }
    sites.sort_by(|a, b| a.key.cmp(&b.key).then(a.relief.total_cmp(&b.relief)));
    let mut bins = vec![None; 1024];
    let mut ordinals = [0usize; TYPES.len()];
    for (n, s) in sites.iter().enumerate() {
        let bin = index((s.p.x / 64.).floor() as i32, (s.p.z / 64.).floor() as i32);
        bins[bin] = Some((n, ordinals[s.key]));
        ordinals[s.key] += 1;
    }
    let interior = sites
        .iter()
        .filter(|s| s.eye.x.abs().max(s.eye.z.abs()) < 900.)
        .count();
    let shelf = sites.iter().filter(|s| s.p.y > -36.).count();
    eprintln!(
        "Deep landmarks {counts:?}, {} total, {interior} interior, {shelf} shelf, {:.3}s",
        sites.len(),
        start.elapsed().as_secs_f32()
    );
    let next = itinerary(sites.iter().map(|s| s.key));
    Survey {
        sites,
        yards,
        next,
        index: bins,
    }
}

// Distribute each family across as many rounds as the largest family has
// members. A round contains at most one site of each kind. Every press of
// I follows this same circuit, independent of the point of entry.
fn itinerary(keys: impl Iterator<Item = usize>) -> Vec<usize> {
    let mut families: [Vec<usize>; TYPES.len()] = Default::default();
    for (site, kind) in keys.enumerate() {
        families[kind].push(site);
    }
    families.sort_by_key(|family| std::cmp::Reverse(family.len()));
    let stride = families[0].len();
    let mut rounds = vec![Vec::new(); stride];
    for (n, site) in families.into_iter().flatten().enumerate() {
        rounds[n % stride].push(site);
    }
    let order: Vec<_> = rounds.into_iter().flatten().collect();
    let mut next = vec![0; order.len()];
    for (&here, &there) in order.iter().zip(order.iter().cycle().skip(1)) {
        next[here] = there;
    }
    next
}

fn fit(k: usize, p: Vec3, salt: u64) -> Option<Site> {
    let size = hash(salt, 32);
    let instrument = MODELS[k].is_none();
    let scale = if instrument {
        0.97 + size * 0.31
    } else if k == 2 {
        0.74 + size * 0.33
    } else {
        0.80 + size * 0.39
    };
    if p.y + TOP[k] * scale > -1.5 {
        return None;
    }
    let radius = match MODELS[k] {
        Some(id) => R[id],
        None if k == 4 => 3.3,
        None => 5.5,
    } * scale;
    let aim = [2.1, 1.9, 1.9, 1.12, 6.25, 6.3, 2.0, 1.85, 1.85][k] * scale;
    let mut best = None;
    let mut lowest = f32::INFINITY;
    let target = p + Vec3::Y * aim;
    // The relic renderer tilts the rigid body to this least-squares plane.
    // A smooth inclined apron supports the keel just as well as a flat one.
    let mut slope = Vec3::ZERO;
    if !instrument {
        let reach = radius * 0.58;
        for j in 0..8 {
            let a = TAU * j as f32 / 8.;
            let axis = vec3(a.sin(), 0., a.cos());
            slope += axis * (floor(p + axis * reach) - p.y);
        }
        slope = (slope / (4. * reach)).clamp_length_max(0.16);
    }
    let residual = |delta: Vec3| {
        let rise = floor(p + delta) - p.y - slope.dot(delta);
        // Loose sediment fills a hollow under a rigid keel. An uphill
        // projection needs stricter treatment to avoid breaking the deck.
        if rise > 0. {
            rise
        } else {
            -rise * 0.77
        }
    };
    for t in 0..6 {
        let yaw = hash(salt, 47) * TAU + t as f32 * 2.399963;
        let dir = vec3(yaw.sin(), 0., yaw.cos());
        let beam = facing(k, yaw);
        let side = beam.cross(Vec3::Y);
        let mut relief = 0.0f32;
        // The instruments sit on much narrower pedestals than their crowns.
        // Check beneath all feet and underneath the lower hoop.
        let span = if instrument {
            2.25 * scale
        } else {
            radius * 0.84
        };
        let mut limit = [1.58, 1.54, 1.43, 1.23, 1.32, 1.32, 1.36, 1.55, 1.44][k] * scale.min(1.);
        // On the resident island mesh there is no sediment grid to fill a
        // void under a wing or keel. These hulls need closer support.
        if !instrument && p.x.abs().max(p.z.abs()) < 256. {
            limit = limit.min(0.55);
        }
        for axis in [side, -side, beam, -beam] {
            let w = if instrument || axis.dot(side).abs() > 0.5 {
                1.
            } else {
                [0.36, 0.38, 0.86, 0.27, 1., 1., 0.66, 0.37, 0.47][k]
            };
            relief = relief.max(residual(axis * span * w));
            if relief > limit {
                break;
            }
        }
        if relief > limit {
            continue;
        }
        if !instrument {
            for along in [-0.68, -0.33, 0.33, 0.68] {
                for across in [-1., 1.] {
                    let width = [0.24, 0.33, 0.46, 0.18, 1., 1., 0.55, 0.34, 0.39][k];
                    let q = (side * along + beam * width * across) * radius;
                    relief = relief.max(residual(q));
                }
            }
            // Protect the float and the low broken wing just inboard of
            // its tip. Both sit below the flight deck on all five boats.
            if relief > limit
                || k == 2
                    && [-0.72, -0.42, 0.42, 0.72]
                        .into_iter()
                        .any(|t| residual(beam * (radius * t)) > limit * 0.80)
            {
                continue;
            }
        } else if k == 5
            && [side, -side, dir, -dir]
                .iter()
                .any(|&u| floor(p + u * scale * 4.3) > p.y + 2.75 * scale)
        {
            continue;
        }
        let dist = if instrument {
            14.7 * scale
        } else {
            radius * 1.61
        };
        let elevation = match k {
            0 | 6 => 0.6,
            1 | 7 | 8 => 1.05,
            2 => 1.95,
            3 => 1.65,
            _ => 0.55,
        };
        let eye = p + dir * dist + Vec3::Y * (aim + elevation);
        // A site inside the last tile can still have an approach beyond
        // the swimming boundary. Try the remaining bearings in that case.
        if eye.x.abs().max(eye.z.abs()) > world::bound() - 2. || eye.y > -4. {
            continue;
        }
        // Reject blind approaches and any outriggers from a nearby street.
        if floor(eye) > eye.y - 2.1 || past::reserved(eye, 3.) {
            continue;
        }
        if !(1..8).all(|n| {
            let q = target.lerp(eye, n as f32 / 8.);
            floor(q) + 0.8 < q.y
        }) {
            continue;
        }
        if !terrain::sphere_clear(eye, 1.4) || !terrain::safe(eye) {
            continue;
        }
        let openness = (eye.y - floor(eye + dir * 5.)).clamp(0., 18.);
        // A channel behind the object makes its silhouette readable.
        let beyond = (target.y - floor(p - dir * (radius + 7.))).clamp(-4., 14.);
        let cost = relief - 0.021 * openness - 0.064 * beyond;
        if cost < lowest {
            lowest = cost;
            best = Some(Site {
                p,
                eye,
                target,
                yaw,
                scale,
                radius,
                key: k,
                coverage: 0,
                relief: cost,
            });
        }
    }
    best
}

impl Survey {
    fn site(&self, i: i32, j: i32) -> Option<&Site> {
        if !(-16..16).contains(&i) || !(-16..16).contains(&j) {
            return None;
        }
        self.index.get(index(i, j))?.map(|(n, _)| &self.sites[n])
    }
    fn close(&self, p: Vec3, r: f32, mut visit: impl FnMut(&Site) -> bool) -> bool {
        // Include neighbours when the swept sphere or the viewing corridor
        // crosses a tile edge, even when only one of the tiles has loaded.
        let span = |x: f32| {
            (((x - r) / 64.).floor() as i32).max(-16)..=(((x + r) / 64.).floor() as i32).min(15)
        };
        for j in span(p.z) {
            for i in span(p.x) {
                if self.site(i, j).is_some_and(&mut visit) {
                    return true;
                }
            }
        }
        false
    }
}
fn footprint(s: &Site, p: Vec3) -> f32 {
    let d = (p - s.p).with_y(0.);
    if MODELS[s.key].is_none() {
        return d.length() - s.radius;
    }
    let face = facing(s.key, s.yaw);
    let w = [0.58, 0.63, 1., 0.52, 1., 1., 0.81, 0.56, 0.64][s.key] * s.radius;
    // Capsule along the actual hull, leaving room for sea fans at its sides.
    let axis = face.cross(Vec3::Y);
    let a = s.radius - w;
    (d - axis * d.dot(axis).clamp(-a, a)).length() - w
}
pub(super) fn reserved(p: Vec3, r: f32) -> bool {
    if p.y - r > 0.5 {
        return false;
    }
    let plan = layout();
    plan.yards.iter().any(|y| y.near(p, r))
        || plan.close(p, r + 24., |s| {
            let d = p.y - s.p.y;
            if d < -r - 2. || d > r + 22. {
                return false;
            }
            // Protect the photo station as well as the ray to the structure.
            let ray = s.eye - s.target;
            let t = ((p - s.target).dot(ray) / ray.length_squared()).clamp(0., 1.);
            if p.distance_squared(s.target + ray * t) < (1.5 + r).powi(2) {
                return true;
            }
            let top = TOP[s.key] * s.scale;
            if d > r + top {
                return false;
            }
            if MODELS[s.key].is_none() {
                return (p - s.p).with_y(0.).length_squared() < (s.radius + r + 0.42).powi(2);
            }
            // Use a full swept disk for large swimmers and the large colonies.
            // Small fringing growth can nestle closer to the ship.
            if r > 0.65 {
                (p - s.p).with_y(0.).length_squared() < (s.radius + r + 0.45).powi(2)
            } else {
                footprint(s, p) < r + 0.46
            }
        })
}
pub(super) fn distance(p: Vec3) -> f32 {
    let mut nearest = 48.0f32;
    if p.y < 0.5 {
        let plan = layout();
        for y in &*plan.yards {
            nearest = nearest.min(y.distance(p));
        }
        plan.close(p, 24., |s| {
            nearest = nearest.min(footprint(s, p));
            false
        });
    }
    nearest
}

pub(in crate::island) fn deep_mesh(m: &mut Mesh, i: i32, j: i32) {
    if world::active().generator < 5 || !(-16..16).contains(&i) || !(-16..16).contains(&j) {
        return;
    }
    let plan = layout();
    for y in &*plan.yards {
        y.populate(m, i, j);
    }
    if let Some(&Some((n, ordinal))) = plan.index.get(index(i, j)) {
        let s = plan.sites[n];
        if let Some(id) = MODELS[s.key] {
            relics::place_variant(m, id, false, s.p, s.yaw, s.scale, ordinal);
        } else {
            instruments::build(m, s);
        }
    }
}
pub(in crate::island) fn deep_views() -> Vec<(Camera, &'static str)> {
    layout()
        .sites
        .iter()
        .map(|s| (s.camera(), TYPES[s.key]))
        .collect()
}
pub(in crate::island) fn deep_visit(from: Vec3) -> Option<(Camera, &'static str)> {
    let plan = layout();
    let (index, nearest) = plan.sites.iter().enumerate().min_by(|(_, a), (_, b)| {
        a.eye
            .distance_squared(from)
            .total_cmp(&b.eye.distance_squared(from))
    })?;
    let chosen = if nearest.eye.distance_squared(from) < 16. {
        &plan.sites[plan.next[index]]
    } else {
        nearest
    };
    Some((chosen.camera(), TYPES[chosen.key]))
}

#[cfg(test)]
#[test]
fn itinerary_reaches_every_arrival_once() {
    assert!(itinerary(std::iter::empty()).is_empty());
    assert_eq!(itinerary([1].into_iter()), [0]);
    let keys = [0, 0, 0, 0, 1, 1, 2, 2, 2, 2, 2, 4, 5, 5, 7, 8];
    let next = itinerary(keys.into_iter());
    let mut visited = [false; 16];
    let mut site = 6;
    for _ in 0..keys.len() {
        assert!(!visited[site]);
        visited[site] = true;
        assert_ne!(keys[site], keys[next[site]]);
        site = next[site];
    }
    assert_eq!(site, 6);
}

#[cfg(test)]
#[test]
#[ignore = "changes the active world and generates real streamed landmark tiles"]
fn deep_survey() {
    let saved = world::active();
    let seed = std::env::var("MOONVEIL_DEEP_SEED")
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(693417);
    world::activate(world::Spec {
        seed,
        ..world::DEFAULT
    });
    let plan = layout();
    let mut seen = [false; TYPES.len()];
    let mut seen_sites = [0; TYPES.len()];
    let mut quadrants = [0; 4];
    let mut interior = 0;
    let mut shelf = 0;
    let mut near = 0;
    let views = deep_views();
    assert_eq!(views.len(), plan.sites.len());
    for (ix, site) in plan.sites.iter().enumerate() {
        let i = (site.p.x / 64.).floor() as i32;
        let j = (site.p.z / 64.).floor() as i32;
        assert_eq!(plan.site(i, j).unwrap().p, site.p);
        let (_, ordinal) = plan.index[index(i, j)].unwrap();
        assert_eq!(ordinal, seen_sites[site.key]);
        seen_sites[site.key] += 1;
        let extent = site.eye.x.abs().max(site.eye.z.abs());
        if extent < 900. {
            interior += 1;
        }
        if extent < 500. {
            near += 1;
        }
        if site.p.y > -36. {
            shelf += 1;
        }
        quadrants[(site.eye.x > 0.) as usize + 2 * (site.eye.z > 0.) as usize] += 1;
        assert!(terrain::safe(site.eye));
        assert!(site.eye.x.abs().max(site.eye.z.abs()) <= world::bound() - 2.);
        assert!(site.eye.y <= -4.);
        assert!(site.p.y + TOP[site.key] * site.scale <= -1.5);
        assert!((site.p.y - floor(site.p)).abs() < 0.001);
        if site.key >= 6 {
            assert_eq!(
                habitat::column(site.p.x, site.p.z).dominant(),
                [1, 2, 6][site.key - 6]
            );
        }
        assert!(reserved(site.eye, 0.2));
        assert!(reserved(site.p, 0.2));
        assert!(distance(site.p) < 0.);
        let (view, name) = deep_visit(site.eye).expect("next landmark");
        assert_eq!(view.eye, plan.sites[plan.next[ix]].eye);
        assert_eq!(name, TYPES[plan.sites[plan.next[ix]].key]);
        assert_ne!(name, TYPES[site.key]);
        for other in &plan.sites[..ix] {
            let required = if other.key == site.key {
                SAME_KIND
            } else {
                SPACING
            };
            assert!((site.p - other.p).with_y(0.).length() >= required - 0.001);
        }
        if seen[site.key] {
            continue;
        }
        seen[site.key] = true;
        let mut asset = Mesh::default();
        deep_mesh(&mut asset, i, j);
        assert!(asset.vtx.len() > 1000 && asset.idx.len() % 3 == 0);
        assert!(asset
            .vtx
            .iter()
            .all(|v| Vec3::from(v.p).is_finite() && Vec3::from(v.n).is_finite()));
        assert!(asset.idx.iter().all(|n| (*n as usize) < asset.vtx.len()));
        let triangles = asset.idx.len() / 3;
        let shape = clearance::build(&asset);
        assert!(shape.clear(site.eye, 0.5));
        if site.key == 5 {
            let axis = vec3(site.yaw.sin(), 0., site.yaw.cos());
            for t in -28..=28 {
                let p = site.target + axis * (t as f32 * 0.17);
                assert!(shape.clear(p, 0.45), "astrolabe opening blocked at {p:?}");
            }
        }
        let eye = site.eye;
        let mut flora = botany::tile(i, j, true);
        populate(&mut flora, i, j);
        let mut shape = clearance::build(&flora);
        let mut detail = Mesh::default();
        mantle::fill(&mut detail, i, j, &flora);
        shape.add_blocks(&detail.blocks);
        shape.add_soft_blocks(&detail.soft);
        assert!(
            shape.clear(eye, 0.19),
            "{} approach obstructed",
            TYPES[site.key]
        );
        eprintln!(
            "{} on {seed}, {triangles} triangles, clear at {eye:?}",
            TYPES[site.key]
        );
    }
    world::activate(saved);
    let total = plan.sites.len();
    eprintln!("Landmarks seed {seed}, {seen_sites:?}, {total} approaches, {interior} interior, {near} inner 1 km, {shelf} shelf, quadrants {quadrants:?}");
    assert!(
        seen[..6].iter().all(|&present| present),
        "missing landmarks {seen:?}"
    );
    assert!(seen_sites[0] >= 5 && seen_sites[2] >= 5);
    assert!(total >= 130 && interior * 2 > total && near >= 15 && shelf >= 15);
    assert!(quadrants.iter().all(|&n| n >= 20));
}
