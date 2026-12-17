// Travel between settlements follows the walkable triangles. The terrain
// shader, the planting pass and the waymarkers use this one set of curves.
#[derive(Default)]
struct Trails {
    spans: Vec<Span>,
    bins: Vec<Vec<usize>>,
    // Indices into the finished, smoothed spans from the strand to the port.
    port: Vec<usize>,
}
#[derive(Clone, Copy)]
struct Span {
    a: Vec3,
    b: Vec3,
    main: bool,
}
impl Span {
    fn closest(self, p: Vec3) -> Vec3 {
        let d = flat(self.b - self.a);
        let u = (d.dot(p - self.a) / d.length_squared().max(1e-6)).clamp(0., 1.);
        self.a.lerp(self.b, u)
    }
    fn depth(self, p: Vec3) -> f32 {
        let d = flat(self.b - self.a);
        let q = self.closest(p);
        let grade = (self.b.y - self.a.y).abs() / d.length().max(0.01);
        let width = if self.main { 1.33 } else { 0.91 }
            + 0.11 * (q.x * 0.45 + q.z * 0.23).sin()
            + 0.075 * (q.z * 0.77 - q.x * 0.3).cos()
            - grade * 0.35;
        width - flat(q - p).length()
    }
}
fn trail_bin(p: Vec3) -> usize {
    let i = ground_cell(p);
    i / (512 * 4) * 128 + (i % 512) / 4
}
pub(in crate::island) fn trail_wear(p: Vec3) -> f32 {
    survey(|map| map.trails.wear(p))
}
impl Trails {
    fn wear(&self, p: Vec3) -> f32 {
        // Values up to one are the native upland tracks. The next metre
        // is the verge, with a distinct compacted centre beyond it.
        self.bins[trail_bin(p)]
            .iter()
            .filter(|&&i| (self.spans[i].closest(p).y - p.y).abs() < 1.6)
            .map(|&i| 1.45 + self.spans[i].depth(p))
            .fold(0., f32::max)
    }
    fn reserve(&mut self, cleared: &mut [u8]) {
        self.bins.resize_with(128 * 128, Vec::new);
        for (i, &span) in self.spans.iter().enumerate() {
            let lo = ground_cell(span.a.min(span.b) - Vec3::splat(3.));
            let hi = ground_cell(span.a.max(span.b) + Vec3::splat(3.));
            for z in lo / 512..=hi / 512 {
                for x in lo % 512..=hi % 512 {
                    let p = vec3(x as f32 - 255.5, 0., z as f32 - 255.5);
                    if span.depth(p) > -0.65 {
                        cleared[z * 512 + x] = 1;
                    }
                }
            }
            for z in lo / 2048..=hi / 2048 {
                for x in (lo % 512) / 4..=(hi % 512) / 4 {
                    self.bins[z * 128 + x].push(i);
                }
            }
        }
    }
    fn waymarks(&self, towns: &mut Towns, districts: &[terrain::District]) {
        let mut at = Vec::new();
        let mut mark = |a: Vec3, along: Vec3, main: bool, lamp: bool, setback: f32| {
            if at.iter().any(|&p: &Vec3| a.distance_squared(p) < 25. * 25.) {
                return;
            }
            for side in [-1., 1.] {
                let inward = -Y.cross(along) * side;
                let sign = seat(a - inward * if main { 2.1 } else { 1.8 });
                if self.wear(sign) < 1.
                    && grade_ok(sign, a.y, 0.41)
                    && districts.iter().all(|d| d.distance(sign) > setback)
                {
                    if lamp {
                        towns.prop(65, sign - Y * 0.12, inward, 0.86, 3.16, 1.02, 0.19);
                        // The iron post carries its glass on a projecting arm.
                        towns.lights.push(sign + Y * 2.11 + inward * 0.30);
                    } else {
                        towns.prop(59, sign - Y * 0.12, along, 1.43, 2.15, 1.12, 0.17);
                    }
                    at.push(sign);
                    break;
                }
            }
        };
        // Give forks the first pick of a clear verge. Otherwise a sign on a
        // straight section can suppress the only marker at a nearby turn.
        let mut degree = std::collections::HashMap::new();
        let key = |p: Vec3| p.to_array().map(f32::to_bits);
        for s in &self.spans {
            for p in [s.a, s.b] {
                *degree.entry(key(p)).or_insert(0) += 1;
            }
        }
        if !self.port.is_empty() {
            if let Some(d) = districts.iter().find(|d| d.kind == 1) {
                let s = Square::district(*d);
                mark(seat(s.junction() - s.axis * 0.8), s.axis, true, true, 0.);
            }
            for forks in [true, false] {
                for &i in &self.port {
                    let s = self.spans[i];
                    for (a, b) in [(s.a, s.b), (s.b, s.a)] {
                        if (degree[&key(a)] != 2) == forks {
                            mark(a, flat(b - a).normalize_or(Vec3::X), true, true, 2.4);
                        }
                    }
                }
            }
        }
        for forks in [true, false] {
            for &Span { a, b, main } in &self.spans {
                if (degree[&key(a)] > 2) == forks {
                    mark(a, flat(b - a).normalize_or(Vec3::X), main, false, 2.4);
                }
            }
        }
    }
    fn connect(&mut self, chart: &Chart, districts: &[terrain::District], camps: &[Camp]) {
        use std::{cmp::Reverse, collections::BinaryHeap};
        let points = &chart.points;
        let exits: Vec<_> = chart
            .squares
            .iter()
            .map(|s| chart.index(s.junction()))
            .collect();
        for square in &chart.squares {
            let a = seat(square.p);
            let b = seat(square.junction());
            if grade(a, b).is_some() {
                self.spans.push(Span { a, b, main: true });
            }
        }
        let allowed: Vec<_> = points
            .iter()
            .enumerate()
            .map(|(i, &p)| {
                (chart.flat[i]
                    || p.y > 0.18
                        && p.y < 81.
                        && !temples::reserved(p)
                        && (p.y - terrain::height(p.x, p.z)).abs() < 0.18
                    || exits.contains(&i))
                    && (exits.contains(&i) || districts.iter().all(|d| d.distance(p) > 1.))
            })
            .collect();
        let approaches: Vec<_> = camps
            .iter()
            .filter(|camp| {
                !matches!(camp.class, 4 | 5 | 9)
                    && flat(camp.p - chart.m.o).length() <= chart.m.extent()
            })
            .map(|camp| camp.approach)
            .collect();
        let mut roots = exits.clone();
        for &p in &approaches {
            if let Some(i) = (0..points.len())
                .filter(|&i| allowed[i])
                .min_by_key(|&i| (points[i].distance_squared(p) * 100.) as u32)
            {
                roots.push(i)
            }
        }
        let mut component = vec![usize::MAX; points.len()];
        let mut prev = vec![usize::MAX; points.len()];
        let mut dist = vec![u32::MAX; points.len()];
        let mut queue = BinaryHeap::new();
        let n = chart.n;
        let mut served = vec![false; approaches.len()];
        // A drowned valley can split a single island into several walkable
        // regions. Reuse completed searches and start a new tree only on
        // land with an unserved destination.
        for (r, &root) in roots.iter().enumerate() {
            if dist[root] != u32::MAX || (r >= exits.len() && served[r - exits.len()]) {
                continue;
            }
            dist[root] = 0;
            component[root] = root;
            queue.push(Reverse((0, root)));
            while let Some(Reverse((cost, i))) = queue.pop() {
                if dist[i] != cost || i < n || i >= n * (n - 1) || i % n == 0 || i % n == n - 1 {
                    continue;
                }
                let a = points[i];
                for j in [
                    i - 1,
                    i + 1,
                    i - n,
                    i + n,
                    i - n - 1,
                    i - n + 1,
                    i + n - 1,
                    i + n + 1,
                ] {
                    if !allowed[j]
                        || dist[j] <= cost
                        || (component[j] != usize::MAX && component[j] != root)
                    {
                        continue;
                    }
                    let b = points[j];
                    let run = flat(b - a).length();
                    let slope = (b.y - a.y).abs() / run;
                    let base = cost + (100. * run * (1. + 10. * slope * slope)) as u32;
                    if base >= dist[j] || slope > MAX_GRADE {
                        continue;
                    }
                    let Some(peak) = grade(a, b) else { continue };
                    let incoming = if i == root {
                        Vec3::ZERO
                    } else {
                        flat(a - points[prev[i]]).normalize_or_zero()
                    };
                    let bend = 1. - incoming.dot(flat(b - a).normalize_or_zero());
                    let value = base + (run * 750. * peak.powi(3) + 100. * bend) as u32;
                    if value < dist[j] {
                        dist[j] = value;
                        component[j] = root;
                        prev[j] = i;
                        queue.push(Reverse((value, j)));
                    }
                }
            }
            // Pick a real landing on this side of the water. Separate islands
            // have their own landing, never a line on the bed of a channel.
            let reachable = || (0..points.len()).filter(|&i| component[i] == root);
            let mut goals: Vec<_> = exits
                .iter()
                .copied()
                .filter(|&i| component[i] == root)
                .collect();
            let port = chart
                .squares
                .iter()
                .find(|s| s.town == 1 && grade(seat(s.p), seat(s.junction())).is_some())
                .map(|s| chart.index(s.junction()))
                .filter(|&i| component[i] == root);
            let landing = port.and_then(|gate| {
                // Compare actual walking costs, including shared towns whose
                // predecessor tree starts at a different district.
                let mut choices: Vec<_> = reachable()
                    .filter(|&i| i != gate && (0.16..=0.94).contains(&points[i].y))
                    .map(|i| {
                        let cost = path_to_gate(i, gate, &prev, &dist, |_| {});
                        (cost + (points[i].y * 1000.) as u32, i)
                    })
                    .collect();
                choices.sort_unstable();
                choices
                    .into_iter()
                    .find_map(|(_, i)| port_mooring(chart.m, points[i]).map(|_| i))
            });
            let mut harbour = std::collections::HashSet::new();
            if let (Some(i), Some(gate)) = (landing, port) {
                path_to_gate(i, gate, &prev, &dist, |j| {
                    harbour.insert(j);
                });
                goals.push(i);
            } else if let Some(i) = reachable()
                .filter(|&i| points[i].y < 0.65)
                .min_by_key(|&i| (points[i].y * 6000.) as u32 + dist[i])
            {
                goals.push(i);
            }
            let trunk = goals.len();
            for (k, &p) in approaches.iter().enumerate() {
                if served[k] {
                    continue;
                }
                if let Some(i) =
                    reachable().min_by_key(|&i| (points[i].distance_squared(p) * 100.) as u32)
                {
                    if points[i].distance(p) > 3.8 {
                        continue;
                    }
                    goals.push(i);
                    served[k] = true;
                    if points[i].distance(p) > 0.45 && grade(points[i], p).is_some() {
                        self.spans.push(Span {
                            a: points[i],
                            b: p,
                            main: false,
                        });
                    }
                }
            }
            for zone in Province::ALL {
                if goals.iter().any(|&i| chart.zones[i] == zone) {
                    continue;
                }
                let Some(q) = upland::province_anchor(chart.m, zone) else {
                    continue;
                };
                if let Some(i) = reachable()
                    .filter(|&i| chart.zones[i] == zone && points[i].distance(q) < 22.)
                    .min_by_key(|&i| points[i].distance_squared(q) as u32)
                {
                    goals.push(i)
                }
            }
            if goals.iter().all(|&i| i == root) {
                // A lone hilltop camp has a path to the foot of its climb.
                if let Some(i) = reachable()
                    .filter(|&i| i != root)
                    .min_by_key(|&i| (points[i].y * 1000.) as u32 + dist[i] / 5)
                {
                    goals.push(i)
                }
            }
            // A branch ends at its first shared vertex. Pin those junctions
            // during fairing so a bend can never pull away from a side path.
            let mut used = vec![false; points.len()];
            let mut pin = vec![false; points.len()];
            let mut lines = Vec::new();
            used[root] = true;
            for (k, mut i) in goals.into_iter().enumerate() {
                if dist[i] == u32::MAX {
                    continue;
                }
                let mut line = vec![i];
                while !used[i] {
                    used[i] = true;
                    i = prev[i];
                    line.push(i);
                }
                pin[i] = true;
                lines.push((line, k < trunk));
            }
            for (ids, main) in lines {
                let mut line: Vec<_> = ids.iter().map(|&i| points[i]).collect();
                for _ in 0..4 {
                    for j in 1..line.len().saturating_sub(1) {
                        if pin[ids[j]] {
                            continue;
                        }
                        let a = line[j - 1];
                        let b = line[j + 1];
                        let p = seat(line[j].lerp((a + b) * 0.5, 0.59));
                        if districts.iter().all(|d| d.distance(p) > 0.95)
                            && grade(a, p).is_some()
                            && grade(p, b).is_some()
                        {
                            line[j] = p;
                        }
                    }
                }
                for (pair, &id) in line.windows(2).zip(&ids) {
                    if harbour.contains(&id) {
                        self.port.push(self.spans.len());
                    }
                    self.spans.push(Span {
                        a: pair[0],
                        b: pair[1],
                        main,
                    });
                }
            }
        }
    }
}

// Visit each edge once, named by its child in the survey tree. The two
// endpoint costs meet at their first common ancestor, which can precede
// both the port and the beach when another town shares their island.
fn path_to_gate(
    mut i: usize,
    mut j: usize,
    prev: &[usize],
    dist: &[u32],
    mut visit: impl FnMut(usize),
) -> u32 {
    let total = dist[i] + dist[j];
    while i != j {
        if dist[i] < dist[j] {
            std::mem::swap(&mut i, &mut j);
        }
        visit(i);
        i = prev[i];
    }
    total - 2 * dist[i]
}

fn port_mooring(m: atoll::Island, shore: Vec3) -> Option<Vec3> {
    use crate::island::voyage;
    let outward = flat(shore - m.o).try_normalize()?;
    if !camp_room(shore + Y * walking::EYE) {
        return None;
    }
    // Look offshore around the island radius. A low inland pool may be a
    // shorter walk but fails the open water and low-tide hull tests.
    for skew in [0., -0.4, 0.4] {
        let axis = (outward + Y.cross(outward) * skew).normalize();
        let at = |distance: f32| shore + axis * distance;
        let mut wet = false;
        let mut previous = shore.y;
        for half in 1..=82 {
            let q = at(half as f32 * 0.5);
            let h = terrain::rock_top(q.x, q.z);
            // A swimmer must be able to stand and walk out. Reject lips
            // and submerged ledges on the way to the first dry sample.
            if h > 0.94
                || wet && h > 0.
                || half > 8 && !wet
                || previous.max(h) >= -1.17 && (h - previous).abs() > 0.38
                || h >= -1.17 && !camp_room(q.with_y(h + walking::EYE))
            {
                break;
            }
            previous = h;
            wet |= h < 0.;
            if !matches!(half, 22 | 30 | 38 | 46 | 56 | 68 | 82) || h >= -2.3 || h <= -114. {
                continue;
            }
            // Sweep all the way to the outside of the island, and at
            // least one hull length. This also rules out enclosed lagoons.
            let mut run = 0.;
            while voyage::landing_clear(q + axis * run, axis) {
                let (u, v) = m.local(q + axis * run);
                if run >= 8. && m.margin(u, v) <= 0. {
                    return Some(q.with_y(0.));
                }
                run += 1.;
            }
        }
    }
    None
}

const MAX_GRADE: f32 = 0.58;
fn dry_height(p: Vec3) -> Option<f32> {
    let (q, normal) = terrain::bed_contact(p.x, p.z);
    // The upper limestone skin is a walkable hill. Exclude loose rocks
    // above it and retain the gallery floor as a separate surface.
    (q.y >= 0.16
        && normal.y >= 0.69
        && (q.y - terrain::height(q.x, q.z)).abs() <= 0.18
        && !temples::reserved(q))
    .then_some(q.y)
}
fn grade(a: Vec3, b: Vec3) -> Option<f32> {
    let run = flat(b - a).length();
    if run < 0.05 || a.y.min(b.y) < 0.16 {
        return None;
    }
    let n = (run / 0.36).ceil() as usize;
    let mut prev = (a.y, a.y);
    let mut peak = 0f32;
    for i in 0..=n {
        // Search and backtracking cross each edge in opposite directions.
        // Rounding at a limestone seam can put the two probes on different
        // faces. Require both faces and bound the rise in either direction.
        let p = a.lerp(b, i as f32 / n as f32);
        let q = b.lerp(a, (n - i) as f32 / n as f32);
        let h = dry_height(p)?;
        let k = if p.x == q.x && p.z == q.z {
            h
        } else {
            dry_height(q)?
        };
        let heights = (h.min(k), h.max(k));
        if i > 0 {
            let rise = (heights.1 - prev.0).max(prev.1 - heights.0);
            peak = peak.max(rise * n as f32 / run);
        }
        if peak > MAX_GRADE {
            return None;
        }
        prev = heights;
    }
    Some(peak)
}

#[test]
fn port_branch_stops_at_the_shared_turn_instead_of_the_castle() {
    // The castle is node 0. The gate and beach share a route only as far
    // as node 1. Node 4 is a different, slightly lower beach.
    let prev = [usize::MAX, 0, 1, 2, 0, 1];
    let dist = [0, 700, 900, 1300, 100, 900];
    let mut edges = vec![];
    assert_eq!(path_to_gate(3, 5, &prev, &dist, |i| edges.push(i)), 800);
    edges.sort_unstable();
    assert_eq!(edges, [2, 3, 5]);
    assert_eq!(path_to_gate(4, 5, &prev, &dist, |_| {}), 1000);
    assert_eq!(path_to_gate(5, 1, &prev, &dist, |_| {}), 200);
    assert_eq!(path_to_gate(3, 0, &prev, &dist, |_| {}), 1300);
}

#[test]
fn country_path_bends_and_forks_share_one_surface() {
    let start = vec3(-6., 4., -4.);
    let fork = vec3(0., 4., 0.);
    let end = vec3(7., 4., -1.);
    let mut trails = Trails::default();
    trails.spans.extend([
        Span {
            a: start,
            b: fork,
            main: true,
        },
        Span {
            a: fork,
            b: end,
            main: true,
        },
        Span {
            a: fork,
            b: Vec3::Z * 6. + Y * 4.,
            main: false,
        },
    ]);
    let mut cleared = vec![0; 512 * 512];
    trails.reserve(&mut cleared);
    for span in &trails.spans {
        for i in 0..=100 {
            let p = span.a.lerp(span.b, i as f32 * 0.01);
            assert!(trails.wear(p) > 2.);
            assert_ne!(cleared[ground_cell(p)], 0);
        }
    }
    assert!(trails.wear(fork) < 3.);
    assert_eq!(trails.wear(fork - Y * 4.), 0.);
    assert!(trails.wear(end) > trails.wear(fork + Vec3::Z * 5.));
    assert_eq!(trails.wear(fork - Vec3::Z * 7.), 0.);
}

#[test]
#[ignore = "generates three full terrain surveys, run serially"]
fn country_paths_three_seeds() {
    let old = world::active();
    let mut landings = 0;
    for seed in [693417, 405, 408] {
        world::activate(world::Spec {
            seed,
            ..world::DEFAULT
        });
        survey(|plan| {
            let roads = &plan.trails;
            let mut lengths = [0f32; 2];
            let mut grades = Vec::new();
            let mut links = std::collections::BTreeMap::<_, Vec<usize>>::new();
            for (id, &s) in roads.spans.iter().enumerate() {
                for p in [s.a, s.b] {
                    links
                        .entry(p.to_array().map(f32::to_bits))
                        .or_default()
                        .push(id);
                }
                let len = flat(s.b - s.a).length();
                lengths[s.main as usize] += len;
                let peak = grade(s.a, s.b)
                    .unwrap_or_else(|| panic!("invalid path {seed}: {:?} -> {:?}", s.a, s.b));
                assert_eq!(grade(s.b, s.a), Some(peak));
                assert!(peak <= MAX_GRADE);
                grades.push(peak);
                for i in 0..=8 {
                    let q = s.a.lerp(s.b, i as f32 / 8.);
                    assert_ne!(plan.cleared[ground_cell(q)], 0);
                    assert!(roads.wear(q) > 1.9);
                }
            }
            grades.sort_by(f32::total_cmp);
            let nearest = |p: Vec3| {
                roads
                    .spans
                    .iter()
                    .map(|s| s.a.distance(p).min(s.b.distance(p)))
                    .fold(f32::MAX, f32::min)
            };
            let districts = terrain::districts();
            if !roads.port.is_empty() {
                let port = *districts.iter().find(|d| d.kind == 1).unwrap();
                let m = atoll::islands(seed)
                    .into_iter()
                    .find(|m| m.id == port.island)
                    .unwrap();
                let mut q = seat(Square::district(port).junction());
                let mut remaining = roads.port.clone();
                let mut towns = Towns::default();
                roads.waymarks(&mut towns, &districts);
                let mut length = 0.;
                while !remaining.is_empty() {
                    let pos = remaining
                        .iter()
                        .position(|&id| {
                            let s = roads.spans[id];
                            s.a == q || s.b == q
                        })
                        .expect("disconnected port branch");
                    let span = roads.spans[remaining.swap_remove(pos)];
                    assert!(span.main);
                    for k in 0..=8 {
                        let foot = span.a.lerp(span.b, k as f32 / 8.);
                        assert!(!towns.blocks(foot, 0.235));
                    }
                    length += flat(span.b - span.a).length();
                    q = if q == span.a { span.b } else { span.a };
                }
                let boat = port_mooring(m, q).expect("shore lost its approach");
                eprintln!(
                    "PORT seed={seed} beach={q:?} mooring={boat:?} lane={length:.1}m lanterns={}",
                    towns.lights.len()
                );
                landings += 1;
            } else {
                eprintln!("PORT seed={seed} fallback to low ground");
            }
            let mut linked = 0;
            for d in &districts {
                let sq = Square::district(*d);
                let p = seat(sq.junction());
                // Follow actual shared endpoints. A short apron or a disconnected
                // line passing close to the gate cannot satisfy this check.
                let mut stack = vec![seat(sq.p)];
                let mut visited = vec![false; roads.spans.len()];
                let mut connected = 0.;
                while let Some(q) = stack.pop() {
                    let Some(edges) = links.get(&q.to_array().map(f32::to_bits)) else {
                        continue;
                    };
                    for &id in edges {
                        if std::mem::replace(&mut visited[id], true) {
                            continue;
                        }
                        let span = roads.spans[id];
                        stack.push(if span.a == q { span.b } else { span.a });
                        connected += flat(span.a - span.b).length();
                    }
                }
                let mut c = Camera::new();
                let eye = p + Y * 4. + sq.axis * 5.;
                c.look(eye, sq.p + Y * 0.8);
                c.eye = eye;
                eprintln!(
                    "GATE {} {:?} connected={connected:.1}m eye={:?} yaw={} pitch={}",
                    d.kind, p, c.eye, c.yaw, c.pitch
                );
                linked += usize::from(connected > 8. && grade(seat(sq.p), p).is_some());
            }
            let mut goals = 0;
            let mut close = 0;
            for camp in &plan.camps {
                if matches!(camp.class, 4 | 5 | 9) {
                    continue;
                }
                goals += 1;
                let gap = nearest(camp.approach);
                close += usize::from(gap < 4.);
                if gap >= 4. {
                    eprintln!("{} {:?} gap={gap:.1}", camp.name, camp.approach)
                }
            }
            let s = roads
                .spans
                .iter()
                .filter(|s| s.main)
                .max_by_key(|s| (s.a.y * 100.) as i32)
                .unwrap();
            let mut c = Camera::new();
            c.look(s.a + Y * 3.6, s.b + flat(s.b - s.a) * 2.);
            c.eye = s.a + Y * 3.6;
            eprintln!("HIGH eye={:?} yaw={} pitch={}", c.eye, c.yaw, c.pitch);
            eprintln!("PATHS {seed} gates={linked}/{} POIs within 4m={close}/{goals} main={:.1}m branch={:.1}m peak grade p95={:.5} max={:.5}",districts.len(),lengths[1],lengths[0],grades[grades.len()*95/100],grades.last().unwrap());
            assert_eq!(districts.len(), 3);
            assert_eq!(linked, districts.len());
            assert!(goals > 0);
            assert_eq!(close, goals);
        });
    }
    world::activate(old);
    assert!(landings > 0);
}
