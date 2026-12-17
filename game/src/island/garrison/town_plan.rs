// A survey is shared by foliage, camps and rendering. It never depends on
// vegetation or the garrison state. Road samples use the actual dry surface.
use std::sync::{Arc, Mutex};
use upland::Province;
const STRIDE: f32 = 2.;
const LOT: f32 = 5.86;
const BAY: f32 = 6.68;
#[derive(Clone, Copy)]
struct Plot {
    p: Vec3,
    face: Vec3,
    stamp: u64,
    trade: usize,
    role: usize,
}
impl Plot {
    fn at(&self, x: f32, z: f32) -> Vec3 {
        self.p + Y.cross(self.face) * x + self.face * z
    }
}
struct Square {
    p: Vec3,
    axis: Vec3,
    town: usize,
    lots: Vec<Plot>,
}
impl Square {
    // These points match the last straight stretch in borough::streets.
    // Port Saffron's middle axis ends at a shop, so follow its east lane.
    fn district(d: terrain::District) -> Self {
        let axis = [Vec3::Z, Vec3::X, Vec3::NEG_Z, Vec3::NEG_X][d.turn as usize % 4];
        let (x,z)=borough::town_exit(d);
        Self {
            p: d.p + axis * z + Y.cross(axis) * x,
            axis,
            town: d.kind,
            lots: vec![],
        }
    }
    fn junction(&self) -> Vec3 {
        if self.lots.is_empty() {
            self.p + self.axis * if self.town == 2 { 2. } else { 4. }
        } else {
            self.p
        }
    }
}
struct Chart {
    m: atoll::Island,
    n: usize,
    points: Vec<Vec3>,
    flat: Vec<bool>,
    zones: Vec<Province>,
    squares: Vec<Square>,
    prev: Vec<usize>,
    dist: Vec<u32>,
    road: Vec<u8>,
    capital: usize,
}
fn seat(q: Vec3) -> Vec3 {
    q.with_y(terrain::rock_top(q.x, q.z))
}
fn grade_ok(q: Vec3, y: f32, r: f32) -> bool {
    let p = seat(q);
    p.y > 0.27
        && (p.y - y).abs() < r
        && !temples::reserved(p)
        && (p.y - terrain::floor(p.x, p.z)).abs() < 0.25
}
impl Chart {
    fn new(m: atoll::Island, districts: &[terrain::District], modern: bool) -> Self {
        let squares: Vec<_> = districts
            .iter()
            .filter(|d| d.island == m.id)
            .map(|&d| Square::district(d))
            .collect();
        // Grading may extend the natural island at the chosen entrance.
        let extent = squares.iter().fold(m.extent(), |r, s| {
            let (u, v) = m.local(s.junction());
            r.max(u.abs().max(v.abs()) + STRIDE * 3.)
        });
        let n = 2 * (extent / STRIDE).ceil() as usize + 1;
        let mut points = Vec::with_capacity(n * n);
        let mut flat = Vec::with_capacity(n * n);
        let mut zones = Vec::with_capacity(n * n);
        for j in 0..n {
            for i in 0..n {
                let u = (i as isize - (n / 2) as isize) as f32 * STRIDE;
                let v = (j as isize - (n / 2) as isize) as f32 * STRIDE;
                let q = m.point(u, v, 0.);
                let outside = m.margin(u, v) < 2. || q.abs().max_element() > 247.;
                let p = if outside
                    && !districts.iter().any(|d| {
                        d.island == m.id && d.distance(q) < 7. && q.abs().max_element() < 254.
                    }) {
                    q.with_y(-99.)
                } else {
                    seat(q)
                };
                points.push(p);
                let dry = p.y > 0.52 && p.y < 81. && !temples::reserved(p);
                flat.push(dry && (p.y - terrain::floor(p.x, p.z)).abs() < 0.19);
                zones.push(if dry {
                    upland::province_at(m, u, v, p.y)
                } else {
                    Province::Coast
                });
            }
        }
        let mut s = Self {
            m,
            n,
            points,
            flat,
            zones,
            squares,
            prev: vec![usize::MAX; n * n],
            dist: vec![u32::MAX; n * n],
            road: vec![0; n * n],
            capital: 0,
        };
        if !modern {
            let mainland = s.mainland();
            for role in [0, 2, 1] {
                if let Some(town) = s.choose(role, &mainland) {
                    s.squares.push(town);
                }
            }
        }
        if !s.squares.is_empty() || modern {
            s.routes(districts);
        }
        s
    }
    fn index(&self, p: Vec3) -> usize {
        let (u, v) = self.m.local(p);
        let f = |x: f32| {
            ((x / STRIDE).round() as isize + (self.n / 2) as isize).clamp(0, self.n as isize - 1)
                as usize
        };
        f(u) + f(v) * self.n
    }
    // Survey contiguous walkable land before choosing towns. A tempting
    // flat bit of beach can actually be a sandbar across a deep channel.
    fn mainland(&self) -> Vec<bool> {
        let n = self.n;
        let mut seen = vec![false; n * n];
        let mut best = Vec::new();
        for i in 0..self.points.len() {
            if seen[i] || self.points[i].y < 0.12 {
                continue;
            }
            seen[i] = true;
            let mut cells = vec![i];
            let mut next = 0;
            while next < cells.len() {
                let k = cells[next];
                next += 1;
                if k % n == 0 || k % n == n - 1 || k < n || k >= n * (n - 1) {
                    continue;
                }
                for j in [
                    k - 1,
                    k + 1,
                    k - n,
                    k + n,
                    k - n - 1,
                    k - n + 1,
                    k + n - 1,
                    k + n + 1,
                ] {
                    let y = self.points[j].y;
                    if !seen[j] && y >= 0.12 && (self.points[k].y - y).abs() <= 1.55 {
                        seen[j] = true;
                        cells.push(j);
                    }
                }
            }
            if cells.len() > best.len() {
                best = cells;
            }
        }
        seen.fill(false);
        for i in best {
            seen[i] = true;
        }
        seen
    }
    fn choose(&self, role: usize, mainland: &[bool]) -> Option<Square> {
        use Province::*;
        let mut options = Vec::new();
        let mut rng = Rng::new(world::key(
            self.m.seed,
            0x63747941,
            role as i32,
            self.m.id as i32,
            77,
        ));
        let n = self.n;
        // Score the whole neighbourhood so a flat beach cell below a
        // precipice cannot beat a complete, slightly higher market street.
        for (i, &p) in self.points.iter().enumerate() {
            if !self.flat[i]
                || i % n < 6
                || i % n + 6 >= n
                || i / n < 6
                || i / n + 6 >= n
                || self
                    .squares
                    .iter()
                    .any(|t| flat(p - t.p).length_squared() < 30. * 30.)
            {
                continue;
            }
            let z = self.zones[i];
            let mood = match (role, z) {
                (0, Coast) => 8.,
                (0, _) if p.y < 3. => 5.,
                (1, DarkForest) => 9.,
                (1, Swamp | Meadow) => 4.,
                (2, Snow) => 8.,
                (2, Plains | Grassland) => 5.,
                _ => 0.,
            };
            let mut score = mood
                + if mainland[i] { 50. } else { 0. }
                + rng.f32() * 1.8
                + if role == 2 {
                    p.y.min(16.) * 0.27
                } else if role == 0 {
                    -(p.y - 2.4).abs() * 0.72
                } else {
                    0.
                };
            let mut good = 0;
            for y in [-4isize, -2, 0, 2, 4] {
                for x in [-4isize, -2, 0, 2, 4] {
                    let j = (i as isize + x + y * n as isize) as usize;
                    if self.flat[j] {
                        let d = (self.points[j].y - p.y).abs();
                        if d < 2.5 {
                            good += 1;
                            score += 0.76 - 0.26 * d;
                        }
                    }
                }
            }
            if good >= 9 {
                options.push((score, i))
            }
        }
        options.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
        let mut best = None;
        let mut merit = f32::MIN;
        for (base, i) in options.into_iter().take(88) {
            let p = self.points[i];
            if base + 6. * 4.5 < merit {
                break;
            }
            let spin = rng.f32() * std::f32::consts::PI;
            for turn in 0..3 {
                let a = spin + turn as f32 * 1.047198;
                let axis = vec3(a.sin(), 0., a.cos());
                let cross = Y.cross(axis);
                let mut lots = Vec::new();
                'plots: for (idx, (hand, row)) in [
                    (1., 0.),
                    (-1., 0.),
                    (-1., 1.),
                    (1., -1.),
                    (1., 1.),
                    (-1., -1.),
                ]
                .into_iter()
                .enumerate()
                {
                    let offset = axis * row * BAY;
                    for shift in [0., 1.35, -0.72] {
                        let center = seat(p + cross * hand * (LOT + shift) + offset);
                        let face = -cross * hand;
                        if (center.y - p.y).abs() > 2.3 || !grade_ok(center, center.y, 0.3) {
                            continue;
                        }
                        let site = Plot {
                            p: center,
                            face,
                            role,
                            stamp: world::key(
                                self.m.seed,
                                0x504c4f54,
                                i as i32,
                                idx as i32,
                                role as u64,
                            ),
                            trade: usize::MAX,
                        };
                        // Reject boulders, steep corners, narrow stairs, temple
                        // roofs and discontinuities between the door and road.
                        if ![-2.46, 0., 2.46].into_iter().all(|x| {
                            [-2.05, 0., 2.26]
                                .into_iter()
                                .all(|z| grade_ok(site.at(x, z), center.y, 1.04))
                        }) {
                            continue;
                        }
                        if ![1.1, 2.35, 3.4, 4.6, 5.85]
                            .into_iter()
                            .all(|z| grade_ok(site.at(0., z), center.y, 1.42))
                        {
                            continue;
                        }
                        if !grade_ok(site.at(1.21, 2.63), center.y, 0.92) {
                            continue;
                        }
                        if row != 0.
                            && !(1..=5).all(|q| grade_ok(p + offset * q as f32 / 5., p.y, 1.96))
                        {
                            continue;
                        }
                        lots.push(site);
                        continue 'plots;
                    }
                }
                if lots.is_empty() {
                    continue;
                }
                let score = base + lots.len() as f32 * 4.5;
                if score > merit {
                    let b = lots.len();
                    lots[0].trade = role;
                    if b > 1 {
                        lots[1].trade = role + 3;
                    }
                    best = Some(Square {
                        p,
                        axis,
                        town: role,
                        lots,
                    });
                    merit = score;
                    if b == 6 {
                        return best;
                    }
                }
            }
        }
        best
    }
    fn routes(&mut self, districts: &[terrain::District]) {
        // Weighted least-cost paths favor contours, and share trunk roads
        // before branching down to each habitat. Crossings in deeper water
        // end at a pair of shore markers rather than painting on the sea.
        use std::{cmp::Reverse, collections::BinaryHeap};
        // Do not let a shortcut through a building or a curtain wall win
        // against the walk around the outside to the actual entrance.
        let mut exits = Vec::new();
        for square in &self.squares {
            let p = square.junction();
            let i = self.index(p);
            if square.lots.is_empty() {
                self.points[i] = seat(p);
            }
            exits.push(i);
        }
        // Islands without a town still have a trail between their camps
        // and an accessible coastal point, never a placeholder settlement.
        let Some(root) = exits.first().copied().or_else(|| {
            self.points
                .iter()
                .enumerate()
                .filter(|(i, _)| self.flat[*i])
                .min_by_key(|(i, p)| (self.zones[*i] != Province::Coast, (p.y * 10.) as u32))
                .map(|(i, _)| i)
        }) else {
            return;
        };
        self.capital = root;
        let mut heap = BinaryHeap::new();
        let mut cost = vec![0u32; self.points.len()];
        if !districts.is_empty() {
            for (i, &p) in self.points.iter().enumerate() {
                if !exits.contains(&i) && districts.iter().any(|d| d.distance(p) < 1.) {
                    cost[i] = u32::MAX;
                }
            }
        }
        for t in &self.squares {
            for lot in &t.lots {
                let i = self.index(lot.p);
                let n = self.n;
                for row in [i - n, i, i + n] {
                    for j in row - 1..=row + 1 {
                        cost[j] = 740;
                    }
                }
            }
        }
        heap.push(Reverse((0, root)));
        self.dist[root] = 0;
        while let Some(Reverse((d, i))) = heap.pop() {
            if d != self.dist[i] {
                continue;
            }
            let n = self.n;
            if i % n == 0 || i % n == n - 1 || i < n || i >= n * (n - 1) {
                continue;
            }
            let p = self.points[i];
            for j in [
                i + 1,
                i - 1,
                i - n,
                i + n,
                i - n - 1,
                i + n - 1,
                i - n + 1,
                i + n + 1,
            ] {
                let q = self.points[j];
                if q.y < -50. || cost[j] == u32::MAX {
                    continue;
                }
                let step = (q.y - p.y).abs();
                let edge = if i.abs_diff(j) == 1 || i.abs_diff(j) == n {
                    24
                } else {
                    34
                };
                let slope = (step * step * 47.).min(2400.) as u32;
                let penalty = if q.y < 0.12 {
                    40_000 + (-q.y * 9.).max(0.) as u32
                } else if !self.flat[j] {
                    192
                } else {
                    0
                };
                let value =
                    d + cost[j] + edge + slope + penalty + if step > 1.55 { 24_000 } else { 0 };
                if value < self.dist[j] {
                    self.dist[j] = value;
                    self.prev[j] = i;
                    heap.push(Reverse((value, j)))
                }
            }
        }
        let mut road = vec![0; self.points.len()];
        for i in exits {
            self.trace(i, 2, &mut road);
        }
        for zone in Province::ALL {
            let goal = upland::province_anchor(self.m, zone).unwrap_or(self.m.o);
            if let Some(i) = (0..self.points.len())
                .filter(|&i| self.zones[i] == zone && self.flat[i] && self.dist[i] != u32::MAX)
                .min_by_key(|&i| {
                    (
                        self.dist[i] >= 24_000,
                        self.points[i].distance_squared(goal) as u32,
                    )
                })
            {
                self.trace(i, 1, &mut road);
            }
        }
        self.road = road;
    }
    fn trace(&self, mut j: usize, kind: u8, road: &mut [u8]) {
        while j != self.capital && j != usize::MAX && road[j] < kind {
            road[j] = kind;
            j = self.prev[j];
        }
    }
}
struct StreetPlan {
    spec: world::Spec,
    charts: Vec<Chart>,
    cleared: Vec<u8>,
    camps: Vec<Camp>,
    trails: Trails,
}
include!("trails.rs");
fn ground_cell(p: Vec3) -> usize {
    let x = (p.x + 256.).floor().clamp(0., 511.) as usize;
    let z = (p.z + 256.).floor().clamp(0., 511.) as usize;
    z * 512 + x
}
impl StreetPlan {
    fn new(spec: world::Spec) -> Self {
        let mut charts = Vec::new();
        let mut cleared = vec![0; 512 * 512];
        let districts = if spec.generator >= 12 {
            terrain::districts()
        } else {
            vec![]
        };
        for &d in &districts {
            clear_district(&mut cleared, d);
        }
        let mut mask = |p: Vec3, r: f32| {
            let ix = ground_cell(p);
            let n = r.ceil() as isize;
            for z in -n..=n {
                for x in -n..=n {
                    if spec.generator >= 12 && !(0..512).contains(&(ix as isize % 512 + x)) {
                        continue;
                    }
                    let i = ix as isize + z * 512 + x;
                    if i >= 0 && i < cleared.len() as isize && (x * x + z * z) as f32 <= r * r {
                        cleared[i as usize] = 1;
                    }
                }
            }
        };
        for m in atoll::islands(spec.seed) {
            let chart = Chart::new(m, &districts, spec.generator >= 12);
            for t in &chart.squares {
                if t.lots.is_empty() {
                    for step in 0..=4 {
                        mask(t.p.lerp(t.junction(), step as f32 * 0.25), 2.65);
                    }
                    continue;
                }
                mask(t.p, 7.);
                for q in &t.lots {
                    mask(q.p, 4.64);
                    mask(q.p + q.face * 3.66, 3.4);
                }
                for i in -10..=10 {
                    mask(t.p + t.axis * i as f32, 2.73);
                }
            }
            for (j, &kind) in chart.road.iter().enumerate() {
                if kind > 0 {
                    mask(chart.points[j], if kind == 1 { 1.51 } else { 2.2 })
                }
            }
            charts.push(chart);
        }
        // Keep the original reservations while choosing camps so their
        // addresses do not change when a better route is found. Then let
        // botany and the terrain material use the final, shared survey.
        let mut trails = Trails::default();
        let mut camps = vec![];
        if spec.generator >= 12 {
            camps = generate(spec, &|p| {
                cleared[ground_cell(p)] != 0
                    || spec.generator >= 13
                        && p.with_y(0.).distance(terrain::lagoon::CENTRE) < 30.
            });
            cleared.fill(0);
            for &d in &districts {
                clear_district(&mut cleared, d);
            }
            for chart in &charts {
                trails.connect(chart, &districts, &camps);
            }
            trails.reserve(&mut cleared);
            for camp in &camps {
                if matches!(camp.class, 4 | 5 | 9) {
                    continue;
                }
                for p in [camp.p, camp.approach, camp.cache].into_iter()
                    .chain(camp.roster.iter().map(|s| s.p))
                    .chain(camp.props.iter().map(|s| s.p))
                {
                    let lo = ground_cell(p - Vec3::splat(1.35));
                    let hi = ground_cell(p + Vec3::splat(1.35));
                    for row in lo / 512..=hi / 512 {
                        cleared[row * 512 + lo % 512..=row * 512 + hi % 512].fill(1);
                    }
                }
            }
            charts.clear();
        }
        Self {
            spec,
            charts,
            cleared,
            camps,
            trails,
        }
    }
}
fn survey<T>(f: impl FnOnce(&StreetPlan) -> T) -> T {
    // Keep an immutable mask hot on each vegetation worker. The slow path
    // runs once per seed, independently of when enemy camps stream in.
    static PLANS: Mutex<Option<Arc<StreetPlan>>> = Mutex::new(None);
    thread_local! { static PLAN:RefCell<Option<Arc<StreetPlan>>>=const{RefCell::new(None)}; }
    let spec = world::active();
    PLAN.with_borrow_mut(|local| {
        if local.as_ref().is_none_or(|old| old.spec != spec) {
            let mut common = PLANS.lock().unwrap_or_else(|x| x.into_inner());
            if common.as_ref().is_none_or(|old| old.spec != spec) {
                *common = Some(Arc::new(StreetPlan::new(spec)));
            }
            *local = common.clone();
        }
        f(local.as_deref().unwrap())
    })
}
pub(in crate::island) fn street(p: Vec3) -> bool {
    let generation = world::active().generator;
    let limit = if generation >= 12 { 256. } else { 249. };
    if p.x.abs().max(p.z.abs()) >= limit || generation < 10 {
        return false;
    }
    survey(|map| map.cleared[ground_cell(p)] != 0)
}

// The 1 m camp mask samples cell centres. A tuft at a corner can be
// 0.71 m nearer the road. Use the actual curved trail at its root, leaving
// 0.95 m for spread and wind beyond the tread (wear = 1.45 at the edge).
pub(in crate::island) const GRASS_WEAR_LIMIT: f32 = 0.50;

fn grass_on_road(p: Vec3, cleared: &[u8], trails: &Trails) -> bool {
    let cell = ground_cell(p);
    if cleared[cell] != 0 {
        return true;
    }
    if !trails.bins.is_empty() {
        return trails.wear(p) >= GRASS_WEAR_LIMIT;
    }
    // The older road mesh joins samples up to 2√2 metres apart and
    // has no trail bins. Close diagonal gaps without moving saved camps.
    let (x, z) = (cell % 512, cell / 512);
    (z.saturating_sub(1)..=(z + 1).min(511)).any(|row| {
        cleared[row * 512 + x.saturating_sub(1)..=row * 512 + (x + 1).min(511)].contains(&1)
    })
}

pub(in crate::island) fn wild_grass_blocked(p: Vec3) -> bool {
    if world::active().generator < 10 || p.x.abs().max(p.z.abs()) >= 256. {
        return false;
    }
    survey(|map| grass_on_road(p, &map.cleared, &map.trails))
}

// Inside the district the broad mask covers the entire terrace. Keep
// natural greens and sown grass on the soil between individual buildings.
pub(in crate::island) fn paved(p: Vec3, areas: &[(Vec3, Vec3)], pad: f32) -> bool {
    areas.iter().any(|&(min, max)| {
        p.x >= min.x - pad && p.x <= max.x + pad && p.z >= min.z - pad && p.z <= max.z + pad
    })
}

fn clear_district(cleared: &mut [u8], d: terrain::District) {
    // rx/rz already include district orientation. Reserve the whole terrace
    // and a strip wide enough to keep plant crowns outside the walls.
    let lo = ground_cell(d.p - vec3(d.rx + 1.85, 0., d.rz + 1.85));
    let hi = ground_cell(d.p + vec3(d.rx + 1.85, 0., d.rz + 1.85));
    for row in lo / 512..=hi / 512 {
        cleared[row * 512 + lo % 512..=row * 512 + hi % 512].fill(1);
    }
}

#[test]
fn grass_avoids_bends_and_legacy_diagonal_gaps_without_changing_the_camp_mask() {
    let mut cleared = vec![0; 512 * 512];
    let mut trails = Trails::default();
    let centre = vec3(-2.3, 4., 7.4);
    cleared[ground_cell(centre)] = 1;
    let child = centre + vec3(0.61, 0., 0.65);
    assert_eq!(cleared[ground_cell(child)], 0);
    assert!(grass_on_road(child, &cleared, &trails));
    assert!(!grass_on_road(centre + Vec3::X * 3., &cleared, &trails));
    assert!(!grass_on_road(vec3(255.9, 0., 255.9), &cleared, &trails));
    assert!(!grass_on_road(vec3(-256., 0., -256.), &cleared, &trails));

    cleared.fill(0);
    let span = Span {
        a: centre - vec3(6., 0., 6.),
        b: centre + vec3(6., 0., 6.),
        main: true,
    };
    trails.spans.push(span);
    trails.reserve(&mut cleared);
    let normal = vec3(1., 0., -1.).normalize();
    let mut missed = 0;
    for i in 0..=100 {
        let root = span.a.lerp(span.b, i as f32 / 100.);
        let edge = root + normal * (span.depth(root) + 0.81);
        if cleared[ground_cell(edge)] == 0 {
            missed += 1;
        }
        assert!(grass_on_road(edge, &cleared, &trails));
        assert!(!grass_on_road(root + normal * 4., &cleared, &trails));
    }
    assert!(
        missed > 0,
        "the fixture must exercise roots missed by the coarse cells"
    );
}

#[test]
fn rotated_paving_keeps_offset_roots_and_wind_clear_on_every_side() {
    let p = vec3(-28.47, 3., 194.2);
    for axis in [Vec3::Z, Vec3::X, Vec3::NEG_Z, Vec3::NEG_X] {
        let side = Y.cross(axis);
        let centre = p + axis * 8. + side * 2.;
        let extent = (side * 1.54 + axis * 7.54).abs();
        let lane = [(centre - extent, centre + extent)];
        for s in [-1., 1.] {
            let parent = centre + side * s * 2.12;
            let child = parent - side * s * 0.78;
            assert!(!paved(parent, &lane, 0.21));
            assert!(paved(child, &lane, 0.21));
            assert!(paved(centre + axis * s * 7.68, &lane, 0.21));
            assert!(paved(centre + side * s * 1.81, &lane, 0.48));
            assert!(!paved(centre + side * s * 2.08, &lane, 0.48));
        }
    }
}

#[test]
fn settlement_roads_meet_actual_entrances_and_keep_vegetation_out() {
    for turn in 0..4 {
        let axis = [Vec3::Z, Vec3::X, Vec3::NEG_Z, Vec3::NEG_X][turn];
        let right = Y.cross(axis);
        for (kind, x, z, end, rx, rz) in [
            (0, 0., 32., 36., 33.7, 33.7),
            (1, 6., 16., 20., 19., 19.),
            (2, 0., 21., 23., 17., 21.),
        ] {
            let p = vec3(54.3, 3., 32.2);
            let (rx, rz) = if turn % 2 == 1 { (rz, rx) } else { (rx, rz) };
            let d = terrain::District {
                p,
                rx,
                rz,
                turn: turn as u8,
                kind,
                island: 0,
            };
            let entrance = Square::district(d);
            assert!(entrance.lots.is_empty());
            assert!(entrance.p.distance(p + axis * z + right * x) < 0.001);
            assert!(entrance.junction().distance(p + axis * end + right * x) < 0.001);
            assert!(d.distance(entrance.junction()) >= 1.);
            let mut map = vec![0; 512 * 512];
            clear_district(&mut map, d);
            for x in [-1., 1.] {
                for z in [-1., 1.] {
                    assert_eq!(
                        map[ground_cell(p + vec3((rx + 1.) * x, 0., (rz + 1.) * z))],
                        1
                    );
                    assert_eq!(
                        map[ground_cell(p + vec3((rx + 4.) * x, 0., (rz + 4.) * z))],
                        0
                    );
                }
            }
        }
    }
}
