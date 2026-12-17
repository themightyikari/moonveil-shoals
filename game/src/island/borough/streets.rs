//! Metres in the district's local coordinates. The same centre lines reserve
//! land, attract front doors, and cut the paving. No rasterised map is saved.
use super::land::offset;
use super::*;
use glam::{vec2, Vec2};
mod courts;

pub(super) struct Town {
    pub blocks: Vec<[f32; 4]>,
    pub sites: Vec<(usize, Vec2, u8)>,
    pub court_start: usize,
    pub compact_start: usize,
}
#[derive(Clone, Copy)]
pub(in crate::island) struct Shape {
    pub extent: Vec2,
    pub exit: Vec2,
    pub walls: (i32, i32),
    pub form: usize,
}
const BACK: f32 = -8.;
const BAY: f32 = 9.6;
fn style(seed: u64, kind: usize) -> usize {
    (world::mix(seed ^ (0xc17a + kind as u64)) % 4) as usize
}
pub(in crate::island) fn shape(seed: u64, kind: usize) -> Shape {
    let form = style(seed, kind);
    let walls = [(3, 9), (4, 6), (3, 8), (4, 7)][form];
    let extent = match kind {
        0 => vec2(
            walls.0 as f32 * BAY + 4.9,
            walls.1 as f32 * BAY * 0.5 + 4.9 - BACK,
        ),
        1 => [
            vec2(24., 22.),
            vec2(30., 19.5),
            vec2(21., 27.),
            vec2(25., 24.),
        ][form],
        _ => [
            vec2(19.8, 30.),
            vec2(26., 22.),
            vec2(25., 27.),
            vec2(29., 20.),
        ][form],
    };
    Shape {
        extent,
        exit: vec2(
            if kind == 1 { 6. } else { 0. },
            extent.y - if kind == 2 { 0. } else { 1.5 },
        ),
        walls,
        form,
    }
}
fn dir(t: u8) -> Vec2 {
    [Vec2::Y, Vec2::X, Vec2::NEG_Y, Vec2::NEG_X][t as usize]
}

#[derive(Clone, Copy)]
struct Spine {
    p: Vec2,
    half: f32,
}
fn avenue(samples: &mut Vec<Spine>, nodes: &[Vec2], half: f32) {
    for pair in nodes.windows(2) {
        let n = (pair[0].distance(pair[1]) * 4.).ceil().max(1.) as usize;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            samples.push(Spine {
                p: pair[0].lerp(pair[1], t),
                half,
            });
        }
    }
}
fn lanes(key: u64, kind: usize, s: Shape) -> Vec<Spine> {
    let mut paths = vec![];
    let mut line = |w, n: &[Vec2]| avenue(&mut paths, n, w);
    let hand = if key & 1 == 0 { 1. } else { -1. };
    let shift = offset(key, 7) * 2.4;
    match kind {
        0 => {
            let gate = s.extent.y - 4.9 + 2. * BACK;
            let back = 2. * BACK - gate;
            let q = |x, z| vec2(hand * x, BACK + z);
            let g = vec2(0., gate - 6.);
            line(1.58, &[s.exit, g]);
            line(1.07, &[vec2(-29., gate + 6.38), vec2(29., gate + 6.38)]);
            for x in [-29., 29.] {
                line(0.82, &[vec2(x, gate + 6.38), vec2(x, gate + 8.64)]);
            }
            // A fork, a court around the guilds, a winding climb and an
            // offset high street. The gate stays wide enough for two people.
            match s.form {
                0 => {
                    let j = q(shift, 7.);
                    line(1.32, &[g, j, q(-10., -6.), q(-11., -16.)]);
                    line(1.14, &[j, q(11., -2.), q(14., -13.)]);
                }
                1 => {
                    let a = q(shift, 10.);
                    line(
                        1.26,
                        &[
                            g,
                            a,
                            q(15., 9.),
                            q(18., -6.),
                            q(-2., -9.),
                            q(-14., -6.),
                            q(-14., 8.),
                            a,
                        ],
                    );
                    line(0.95, &[q(-14., -6.), q(-23., -9.)]);
                }
                2 => {
                    line(
                        1.45,
                        &[g, q(-5., 17.), q(-5., 6.), q(6., -7.), q(5. + shift, -22.)],
                    );
                    line(0.98, &[q(-5., 6.), q(-14., 3.)]);
                    line(1., &[q(6., -7.), q(15., -4.)]);
                }
                _ => {
                    let j = q(8., 3. + shift);
                    line(1.52, &[g, q(8., 13.), j, vec2(8. * hand, back + 14.)]);
                    line(1.11, &[q(-23., -6.), q(-8., -6.), j, q(23., 6.)]);
                }
            }
        }
        1 => {
            // A reserved quay sightline runs straight to the fish counter.
            line(1.43, &[s.exit, vec2(6., 6.), vec2(3., 6.)]);
            match s.form {
                0 => line(
                    1.13,
                    &[
                        vec2(-16., 11.),
                        vec2(-7., 6.),
                        vec2(-6., -6.),
                        vec2(6., -6.),
                        vec2(6., 6.),
                    ],
                ),
                1 => line(
                    1.31,
                    &[
                        vec2(-21., shift - 5.),
                        vec2(-6., -6.),
                        vec2(7., -6.),
                        vec2(21., shift + 1.),
                    ],
                ),
                2 => line(
                    1.22,
                    &[
                        vec2(-6., 18.),
                        vec2(-6., 5.),
                        vec2(-6., -7.),
                        vec2(shift, -19.),
                    ],
                ),
                _ => {
                    line(1.2, &[vec2(-6., 6.), vec2(-15., 13.)]);
                    line(1.2, &[vec2(6., -6.), vec2(12., -15.)]);
                    line(1., &[vec2(-6., -6.), vec2(-15., -11.)]);
                }
            }
        }
        _ => {
            let p = |x, z| vec2(x * hand, z);
            match s.form {
                0 => line(
                    1.04,
                    &[
                        s.exit,
                        p(-4., 15.),
                        p(-4., 8.),
                        p(4., -6.),
                        p(4., -15.),
                        p(0., -24.),
                    ],
                ),
                1 => {
                    line(
                        1.16,
                        &[
                            s.exit,
                            p(0., 10.),
                            p(-9., 0.),
                            p(0., -10.),
                            p(9., 0.),
                            p(0., 10.),
                        ],
                    );
                    line(0.85, &[p(-9., 0.), p(-18., -1.)]);
                }
                2 => {
                    let centre = p(shift, 2.);
                    line(1.08, &[s.exit, centre, p(-12., -14.)]);
                    line(0.94, &[centre, p(14., -6.)]);
                }
                _ => line(
                    1.04,
                    &[
                        s.exit,
                        p(6., 5.),
                        p(13., 0.),
                        p(20., 0.),
                        p(8., 1.),
                        p(-10., -2.),
                        p(-21., -1.),
                    ],
                ),
            }
        }
    }
    paths
}

#[derive(Clone, Copy, Debug)]
struct Parcel {
    p: Vec2,
    face: u8,
}

fn distance(a: Vec2, b: Vec2) -> f32 {
    (a - b).abs().max_element()
}
fn point(key: u64, i: usize) -> f32 {
    offset(key, i) * 0.5 + 0.5
}

// A shallow spatial field avoids comparing every proposed porch to every stone.
// One half-metre cell is small enough to keep the approach to a door clear.
const N: usize = 256;
fn cell(p: Vec2) -> usize {
    let x = (p.x * 2.).round() as i32 + N as i32 / 2;
    let z = (p.y * 2.).round() as i32 + N as i32 / 2;
    (z as usize) * N + x as usize
}
fn pos(i: usize) -> Vec2 {
    (vec2((i % N) as f32, (i / N) as f32) - Vec2::splat(N as f32 / 2.)) * 0.5
}
fn square(lo: Vec2, hi: Vec2, mut f: impl FnMut(usize)) {
    let (a, b) = (cell(lo), cell(hi));
    for row in a / N..=b / N {
        for i in row * N + a % N..=row * N + b % N {
            f(i);
        }
    }
}
fn choose_sites(key: u64, kind: usize, shape: Shape, paths: &[Spine], count: usize) -> Vec<Parcel> {
    let mid = if kind == 0 {
        vec2(0., BACK)
    } else {
        Vec2::ZERO
    };
    let span = if kind == 0 {
        shape.extent - vec2(15.45, 15.45 - BACK)
    } else {
        shape.extent - Vec2::splat(5.62)
    };
    let mut open = vec![true; N * N];
    for s in paths {
        let r = Vec2::splat(s.half + 5.01);
        square(s.p - r, s.p + r, |i| open[i] = false);
    }
    if kind == 1 {
        square(Vec2::splat(-12.25), Vec2::splat(12.25), |i| open[i] = false);
    }
    let mut candidates = Vec::new();
    square(mid - span, mid + span, |i| {
        if open[i] {
            let p = pos(i);
            let mut best = f32::INFINITY;
            for s in paths.iter().step_by(4) {
                best = best.min(distance(s.p, p) - s.half);
            }
            if kind == 1 {
                best = best.min(p.abs().max_element() - 7.);
            }
            candidates.push((p, best));
        }
    });
    // Try alternative parcel combinations when an early reservation traps a
    // narrow strip. Later attempts favour the edges of the buildable land.
    let mut placed = Vec::with_capacity(count);
    let mut order = vec![];
    for round in 0..24 {
        placed.clear();
        order.clear();
        for (i, &(p, d)) in candidates.iter().enumerate() {
            let corner = ((p - mid).abs() / span).element_sum();
            let weight =
                point(key ^ world::mix(round + 1), i) * if round % 2 == 0 { 5.2 } else { 1.8 };
            let score = match round % 3 {
                0 => weight - d * 0.67,
                1 => weight + corner * 5. - d * 0.32,
                _ => weight + corner * 2.,
            };
            order.push((score, i));
        }
        order.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
        let gap = match round {
            0 => 12.6,
            1..=4 => 11.9,
            _ => 11.38,
        };
        for &(_, i) in &order {
            let p = candidates[i].0;
            if placed.iter().all(|q: &Vec2| distance(*q, p) >= gap) {
                placed.push(p);
                if placed.len() == count {
                    break;
                }
            }
        }
        if placed.len() == count {
            break;
        }
    }
    // A bounded fallback for crowded streets: repack from the outer corners
    // against a clear central aisle. Leave the port's square and gate untouched.
    if placed.len() != count {
        placed.clear();
        let mut reserve = vec![];
        for &sign in &[-1., 1.] {
            let mut x = span.x;
            while x > 5.7 {
                let mut y = span.y;
                while y >= -span.y {
                    let p = mid + vec2(x * sign, y);
                    if (kind != 1 || p.abs().max_element() > 12.42)
                        && !(kind == 1 && (p.x - 6.).abs() < 6.5 && p.y > 0.)
                    {
                        reserve.push(p);
                    }
                    y -= 11.55;
                }
                x -= 11.55;
            }
        }
        reserve.sort_by_key(|p| world::mix(key ^ cell(*p) as u64));
        placed.extend(reserve.into_iter().take(count));
    }
    placed
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            let face = (0..4)
                .min_by(|&a, &b| {
                    let cost = |t: u8| {
                        let q = p + dir(t) * 5.85;
                        let mut dst = f32::INFINITY;
                        for s in paths.iter().step_by(4) {
                            dst = dst.min(q.distance(s.p));
                        }
                        if kind == 1 {
                            dst = dst.min((q.abs() - Vec2::splat(6.)).max(Vec2::ZERO).length());
                        }
                        let outside =
                            ((q - mid).abs() - span - Vec2::splat(4.6)).max_element() > 0.;
                        dst + if outside { 100. } else { 0. } + point(key, i * 4 + t as usize) * 1.7
                    };
                    cost(a).total_cmp(&cost(b))
                })
                .unwrap();
            Parcel {
                p: p + vec2(offset(key, i + 64), offset(key, i + 128)) * 0.13,
                face,
            }
        })
        .collect()
}

// Route all secondary lanes against the same obstacle field. Direction is
// chosen at each threshold, so the last few metres never run behind a shop.
fn access(kind: usize, s: Shape, sites: &[(usize, Vec2, u8)], routes: &mut Vec<Spine>) {
    use std::{cmp::Reverse, collections::BinaryHeap};
    let mut costs = vec![u32::MAX; N * N];
    let mut back = vec![usize::MAX; N * N];
    let mut clear = vec![false; N * N];
    square(
        -s.extent + Vec2::splat(0.9),
        s.extent - Vec2::splat(0.9),
        |i| clear[i] = true,
    );
    let mut porch = vec![];
    for &(role, p, t) in sites {
        let half = match role {
            15 | 20 => 4.93,
            21 => 1.,
            22 => 1.82,
            23 if kind == 0 => 4.83,
            23 => 2.3,
            19 => continue,
            _ => 5.04,
        };
        let edge = Vec2::splat(half);
        square(p - edge, p + edge, |i| clear[i] = false);
        if matches!(role,0..=14|16..=18|24|PLAYER) {
            let front = dir(t);
            let at = if role == PLAYER {
                p + vec2(front.y, -front.x) * 1.60
            } else {
                p
            };
            let base = at
                + front
                    * if matches!(role, 11..=14 | 16) {
                        4.6
                    } else {
                        3.18
                    };
            porch.push((base, at + front * 5.94, role));
        }
    }
    let mut heap = BinaryHeap::new();
    for spot in routes.iter() {
        let i = cell(spot.p);
        if costs[i] > 0 && clear[i] {
            costs[i] = 0;
            back[i] = i;
            heap.push(Reverse((0u32, i)));
        }
    }
    while let Some(Reverse((g, i))) = heap.pop() {
        if costs[i] != g {
            continue;
        }
        for (j, w) in [
            (i - 1, 10),
            (i + 1, 10),
            (i - N, 10),
            (i + N, 10),
            (i - N - 1, 14),
            (i - N + 1, 14),
            (i + N - 1, 14),
            (i + N + 1, 14),
        ] {
            if !clear[j] || costs[j] <= g + w {
                continue;
            }
            let h = if j % N < i % N { i - 1 } else { i + 1 };
            let v = if j / N < i / N { i - N } else { i + N };
            if w == 14 && (!clear[h] || !clear[v]) {
                continue;
            }
            let turn = if back[i] != i && j + back[i] != i * 2 {
                3
            } else {
                0
            };
            let next = g + w + turn;
            if costs[j] > next {
                costs[j] = next;
                back[j] = i;
                heap.push(Reverse((next, j)));
            }
        }
    }
    for (a, b, role) in porch {
        let mut i = cell(b);
        let half = if matches!(role, 11..=13) {
            1.03
        } else if kind == 2 {
            0.63
        } else {
            0.78
        };
        // Try both sides of the doorstep when the nearest cell grazes a fence.
        if back[i] == usize::MAX {
            square(b - Vec2::splat(1.), b + Vec2::splat(1.), |j| {
                if costs[j] < costs[i] {
                    i = j
                }
            });
        }
        debug_assert!(
            back[i] != usize::MAX,
            "unreachable role {role} at {b:?}, district {kind}, form {}",
            s.form
        );
        avenue(routes, &[a, b, pos(i)], half);
        while back[i] != usize::MAX && i != back[i] {
            let j = back[i];
            avenue(routes, &[pos(i), pos(j)], half);
            i = j;
        }
    }
}

fn design(seed: u64, kind: usize, rev14: bool) -> Town {
    let key = world::mix(seed ^ 0x4302 ^ kind as u64);
    let shape = shape(seed, kind);
    let mut routes = lanes(key, kind, shape);
    let mut sites = Vec::new();
    let mut roles = match kind {
        0 => vec![13, 12, 14, 25, 2, 5, 3, 6, 1, 7, 0, 8, 16],
        1 => vec![0, 11, 3, 6, 1, 2, 7, 8],
        _ => vec![3, 6, 4, 16, 10, 9, 17, 18],
    };
    let mut lots = choose_sites(key, kind, shape, &routes, roles.len());
    assert_eq!(lots.len(), roles.len());
    // Reserve the first pair of frontages for the destination and its neighbour.
    // The forge and fighters' guild, inn and baker or farm and garden share a lane.
    let mut prior = Vec2::ZERO;
    for (i, role) in roles.drain(..).enumerate() {
        let target = match (kind, i) {
            (0, 0) => vec2(
                offset(key, 71) * 13.,
                BACK - shape.walls.1 as f32 * 4.8 + 12.,
            ),
            (0, 1) => vec2(-prior.x, BACK - 7.),
            (0, 3) => vec2(0., shape.extent.y - 34.),
            (1, 0) => vec2(6., 14.),
            (1, 1) => vec2(-9., -12.),
            (_, 0) => vec2(0., shape.extent.y * 0.58),
            (0, 5 | 7 | 9 | 11) | (1, 3 | 5 | 7) | (2, 1 | 3 | 5 | 7) => prior,
            _ => vec2(offset(key, i + 31), offset(key, i + 53)) * shape.extent * 0.82,
        };
        let best = lots
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| {
                let score = |c: &Parcel| (c.p + dir(c.face) * 4.9).distance(target);
                score(a).total_cmp(&score(b))
            })
            .unwrap()
            .0;
        let lot = lots.swap_remove(best);
        prior = lot.p + dir(lot.face) * 5.;
        sites.push((role, lot.p, lot.face));
    }
    if kind == 0 {
        let (wide, deep) = shape.walls;
        let end = deep as f32 * 4.8;
        for x in -wide..=wide {
            let dx = x as f32 * BAY;
            let corner = x.abs() == wide;
            sites.push((
                if corner { 15 } else { 20 },
                vec2(dx, BACK - end),
                if corner { 0 } else { 2 },
            ));
            sites.push((
                if corner {
                    15
                } else if x == 0 {
                    19
                } else {
                    20
                },
                vec2(dx, BACK + end),
                if corner { 2 } else { 0 },
            ));
        }
        for z in 1..deep {
            let dz = BACK - end + z as f32 * BAY;
            sites.push((20, vec2(-wide as f32 * BAY, dz), 3));
            sites.push((20, vec2(wide as f32 * BAY, dz), 1));
        }
        // Productive land outside the gate. The working kitchen garden, farm,
        // stable master and seed merchant are still normal, editable properties.
        let hand = if key & 2 == 0 { 1. } else { -1. };
        for x in [-29., 29.] {
            sites.push((23, vec2(hand * x, BACK + end + 12.94), 2));
        }
        for (j, (role, x)) in [(16, -20.), (4, -7.2), (9, 7.4), (10, 20.)]
            .into_iter()
            .enumerate()
        {
            let dx = hand * (x + offset(key, j + 82) * 0.55);
            sites.push((
                role,
                vec2(dx, BACK + end + 12.69 + offset(key, j + 91) * 0.45),
                2,
            ));
        }
    } else if kind == 1 {
        for (x, z, t) in [(-3., -3., 0), (3., -3., 3), (3., 3., 2), (-3., 3., 1)] {
            sites.push((22, vec2(x, z), t));
        }
        for i in -6..=6 {
            let a = i as f32;
            for b in [-6., 0., 6.] {
                routes.push(Spine {
                    p: vec2(a, b),
                    half: 0.75,
                });
                routes.push(Spine {
                    p: vec2(b, a),
                    half: 0.75,
                });
            }
        }
    }
    access(kind, shape, &sites, &mut routes);
    // A stray planter used to consume the middle of an otherwise ideal
    // courtyard. Reserve useful public plots first and fit the verges last.
    let built = sites.len();
    if rev14 && kind == 0 {
        avenue(
            &mut routes,
            &[shape.exit - Vec2::Y, shape.exit + Vec2::Y * 4.],
            1.42,
        );
    }
    if rev14 {
        courts::place(key, kind, shape, &routes, courts::HALF, &mut sites);
    }
    let full = sites.len() - built;
    if rev14 {
        for &(_, p, t) in &sites[built..] {
            courts::approach(kind, p, t, courts::HALF, &mut routes);
        }
        if full < [5, 3, 3][kind] {
            courts::place(key, kind, shape, &routes, courts::SMALL, &mut sites);
            for &(_, p, t) in &sites[built + full..] {
                courts::approach(kind, p, t, courts::SMALL, &mut routes);
            }
        }
    }
    let gardens = sites.split_off(built);
    {
        // Pick gaps in the verges only after the door connectors are reserved.
        let r = if kind == 0 { 1.28 } else { 2.31 };
        let mut spots = vec![];
        let span = shape.extent - Vec2::splat(r + 0.65);
        for i in 0..2500 {
            let p = span * vec2(offset(key, i + 801), offset(key, i + 2001));
            if kind == 1 && p.abs().max_element() < 10.1 {
                continue;
            }
            if sites.iter().any(|(_, q, _)| distance(*q, p) < 5.09 + r)
                || gardens.iter().any(|(_, q, _)| distance(*q, p) < 5.09 + r)
            {
                continue;
            }
            let edge = routes
                .iter()
                .map(|s| distance(s.p, p) - s.half)
                .fold(f32::INFINITY, f32::min);
            if edge > r && edge < r + 5.5 {
                spots.push((edge + point(key, i) * 1.2, p));
            }
        }
        spots.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut n = 0;
        let verge = if kind == 0 { 21 } else { 23 };
        for (_, p) in spots {
            if sites
                .iter()
                .any(|(role, q, _)| *role == verge && distance(*q, p) < 2. * r + 0.44)
            {
                continue;
            }
            sites.push((verge, p, if p.x < 0. { 1 } else { 3 }));
            n += 1;
            if n == [14, 6, 8][kind] {
                break;
            }
        }
    }
    // Number gardens separately, after all normal properties.
    let court_start = sites.len();
    let compact_start = court_start + full;
    sites.extend(gardens);
    let mut blocks = vec![];
    if kind == 1 {
        blocks.push([-7.33, -7.33, 7.33, 7.33]);
    }
    for s in routes {
        let (p, r) = (s.p, s.half);
        blocks.push([p.x - r, p.y - r, p.x + r, p.y + r]);
    }
    Town {
        blocks,
        sites,
        court_start,
        compact_start,
    }
}

thread_local! {
    static DISTRICTS: RefCell<[Option<((u64,bool),std::rc::Rc<Town>)>;3]> = const {RefCell::new([None,None,None])};
}
pub(super) fn plan(seed: u64, kind: usize) -> std::rc::Rc<Town> {
    let rev14 = world::active().generator >= 14;
    DISTRICTS.with_borrow_mut(|cache| {
        let row = &mut cache[kind];
        if let Some((id, plan)) = row {
            if *id == (seed, rev14) {
                return plan.clone();
            }
        }
        let plan = std::rc::Rc::new(design(seed, kind, rev14));
        *row = Some(((seed, rev14), plan.clone()));
        plan
    })
}

pub(in crate::island) fn grass_reservations() -> Vec<(Vec3, Vec3)> {
    let spec = world::active();
    let mut out = vec![];
    if spec.generator < 13 {
        return out;
    }
    for d in terrain::districts() {
        let town = plan(spec.seed, d.kind);
        let mut bound = |x: f32, z: f32, ex: f32, ez: f32| {
            let p = d.p + rotate(vec3(x, 0., z), d.turn);
            let half = rotate(vec3(ex + 0.54, 0., ez + 0.54), d.turn).abs();
            out.push((p - half, p + half));
        };
        let survey = if d.kind == 0 && spec.generator >= 14 {
            terrain::fort_survey(spec.seed)
        } else {
            None
        };
        for (j, &(role, p, face)) in town.sites.iter().enumerate() {
            if role == 20 && face != 0 {
                if let Some(map) = &survey {
                    let (q, _) = fort_bay(spec.seed, map, face, curtain::index(spec.seed, p, face));
                    bound(q.x, q.y, 4.9, 4.9);
                }
            }
            let r = match role {
                21 if j >= town.court_start => {
                    if j >= town.compact_start {
                        courts::SMALL
                    } else {
                        courts::HALF
                    }
                }
                21 => 1.1,
                22 => 1.9,
                23 if d.kind == 0 => 4.9,
                23 => 2.4,
                _ => 5.05,
            };
            bound(p.x, p.y, r, r);
        }
        for &[x, z, u, v] in &town.blocks {
            bound((x + u) * 0.5, (z + v) * 0.5, (u - x) * 0.5, (v - z) * 0.5);
        }
        bound(town_exit(d).0, town_exit(d).1, 1.8, 2.);
    }
    out
}
pub(in crate::island) fn town_exit(d: terrain::District) -> (f32, f32) {
    let z = if d.turn % 2 == 1 { d.rx } else { d.rz };
    match d.kind {
        0 => (0., if z < 34. { 32. } else { z - 1.5 }),
        1 => (6., if z <= 19. { 16. } else { z - 1.5 }),
        _ => (0., z),
    }
}
