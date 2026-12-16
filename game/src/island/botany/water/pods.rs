//! Shoals at the forest edge and above deeper shelves. Each group owns a
//! whole crossing, independent of the viewer and of tile generation order.
use super::*;
use crate::island::lagoon;
use crate::island::{discoveries, surface};

const SHARK: usize = 8;
const RAY: usize = 9;
const DOLPHIN: usize = shoal::DOLPHIN_KIND;

#[derive(Clone, Copy)]
struct Member {
    angle: f32,
    side: f32,
    rise: f32,
    size: f32,
}

// The wing tips and the long trailing tail set the bounding sphere for a
// ray. The shark guard includes side-to-side tail beats and its tall fin.
// Includes body flex and the independent 18 cm vertical stroke.
fn envelope(kind: usize, size: f32) -> f32 {
    let reach = match kind {
        DOLPHIN => 0.71,
        RAY => 1.48,
        _ => 0.90,
    };
    size * reach + 0.20
}

fn formation(g: &mut Rng, kind: usize, r: f32, size: f32, sign: f32) -> Vec<Member> {
    let count = match kind {
        DOLPHIN => 3 + g.below(2),
        RAY => 3 + g.below(3),
        _ => 1 + usize::from(g.chance(0.34)),
    };
    let phase = g.f32() * TAU;
    let across = if g.chance(0.5) { 1. } else { -1. };
    let mut group = Vec::with_capacity(count);
    let mut lag = 0.;
    let mut prev = size;
    for n in 0..count {
        let size = size
            * if n == 0 {
                1.
            } else if kind == DOLPHIN && n == 1 {
                g.range(0.69, 0.85)
            } else {
                g.range(0.80, 1.02)
            };
        if n > 0 {
            // Chord length, not arc length. Keep aft members behind the
            // tail of the one in front, even on the inside of the turn.
            let spacing = envelope(kind, prev) + envelope(kind, size) + g.range(0.14, 0.39);
            lag += 2. * (spacing / (2. * (r - 0.58))).asin();
            if lag > 3.9 {
                break;
            }
        }
        let (side, rise) = if n == 0 {
            (0., 0.)
        } else {
            let direction = if n % 2 == 1 { across } else { -across };
            (direction * g.range(0.19, 0.56), g.sym() * 0.34)
        };
        group.push(Member {
            angle: phase - sign * lag,
            side,
            rise,
            size,
        });
        prev = size;
    }
    group
}

// Reserve the tube swept by every member, including the arcs between
// samples. Allow a resident shoal to swim inside the open middle.
fn available(lane: Circuit, paths: &[clearance::Orbit], field: &[Patch]) -> bool {
    let Circuit {
        pivot,
        radius,
        guard,
    } = lane;
    let steps = (TAU * radius / 1.96).ceil() as usize;
    let halo =
        (guard * guard + 2. * radius * (radius + guard) * (1. - (PI / steps as f32).cos())).sqrt();
    (0..steps).all(|n| {
        let p = pivot + ray(TAU * n as f32 / steps as f32) * radius;
        !paths.iter().any(|path| path.overlaps(p, halo)) && !clearance::reserved(p, halo)
    }) && safe_ring(pivot, radius, guard, field)
}

fn preference(bed: usize, g: &mut Rng) -> usize {
    let (dolphin, ray) = match bed {
        2 => (0.43, 0.32), // kelp edge
        1 | 4 => (0.39, 0.36),
        0 | 6 => (0.22, 0.49),
        _ => (0.12, 0.35),
    };
    let t = g.f32();
    if t < dolphin {
        DOLPHIN
    } else if t < dolphin + ray {
        RAY
    } else {
        SHARK
    }
}

fn describe(kind: usize, lane: Circuit, turn: f32, group: &[Member]) {
    if std::env::var_os("MOONVEIL_POD_LOG").is_none() {
        return;
    }
    let Vec3 { x, y, z } = lane.pivot;
    let i = (x / 64.).floor() as i32;
    let j = (z / 64.).floor() as i32;
    let bed = habitat::column(x, z).dominant();
    let species = match kind {
        DOLPHIN => "dolphin",
        RAY => "ray",
        _ => "shark",
    };
    let n = group.len();
    let phase = group[0].angle;
    let radius = lane.radius;
    eprintln!("pod tile {i} {j} bed {bed} {species} x{n} center {x:.2} {y:.2} {z:.2} radius {radius:.2} phase {phase:.4} turn {turn:.5}");
}

// A point on the nose or tail advances *along* the course. The extra
// radial reach from that length is the sagitta of the swimming arc. Use
// this tighter swept volume when fitting a group through the canopy.
fn tube(kind: usize, r: f32, b: Member) -> f32 {
    let l = b.size;
    let curve = (r + b.side).hypot(0.69 * l) - (r + b.side);
    let reach = match kind {
        DOLPHIN => (0.25 * l + curve).max(0.39 * l + 0.19),
        RAY => 1.32 * l + 0.14,
        _ => (0.40 * l + curve).max(0.45 * l + 0.19),
    };
    reach + b.side.hypot(b.rise)
}

fn passage_clear(lane: Circuit, scenery: &clearance::Tile, paths: &[clearance::Orbit]) -> bool {
    let Circuit {
        pivot,
        radius,
        guard,
    } = lane;
    let steps = (TAU * radius / 1.14).ceil() as usize;
    let halo =
        (guard * guard + 2. * radius * (radius + guard) * (1. - (PI / steps as f32).cos())).sqrt();
    (0..steps).all(|n| {
        let q = pivot + ray(TAU * n as f32 / steps as f32) * radius;
        q.y + guard < surface::trough(q.x, q.z) - 0.04
            && !paths.iter().any(|path| path.overlaps(q, halo))
            && !discoveries::reserved(q, halo)
            && terrain::sphere_clear(q, halo + 0.63)
            && scenery.clear(q, halo)
    })
}

// The sand flats have room for smaller rays travelling nearly level with
// one another. Stagger their wing beats while preserving the turn spacing.
fn sand_rays(g: &mut Rng, radius: f32, sign: f32) -> Vec<Member> {
    let size = g.range(0.43, 0.66);
    let mut group = formation(g, RAY, radius, size, sign);
    for b in &mut group {
        b.side *= 0.28;
        b.rise *= 0.29;
    }
    group
}

fn emit_rays(m: &mut Mesh, lane: Circuit, turn: f32, group: &[Member]) {
    let first = m.swimmers.len();
    for b in group {
        shoal::migrant(
            m,
            RAY,
            lane.pivot + Y * b.rise,
            b.angle,
            lane.radius + b.side,
            turn,
            b.size,
        );
    }
    for ray in &mut m.swimmers[first..] {
        ray.lagoon_ray = true;
    }
    if std::env::var_os("MOONVEIL_POD_LOG").is_some() {
        eprintln!(
            "Lagoon spotted rays x{} at {:?} lead size {:.3}",
            group.len(),
            lane.pivot,
            group[0].size
        );
    }
    describe(RAY, lane, turn, group);
}

// A resident formation can cross a tile boundary. Reserve one on a
// channel, then let the streamed gardens grow around the full crossing.
fn channel(
    m: &mut Mesh,
    seed: u64,
    eye: Vec3,
    scenery: &clearance::Tile,
    paths: &[clearance::Orbit],
) -> Option<Circuit> {
    for n in 0..310 {
        let mut g = Rng::new(world::key(seed, TIDE, 1, -1, 0x7cd0 + n));
        let p = eye
            + if n < 100 {
                vec3(g.sym() * 6.8, 0., -g.range(5., 14.8))
            } else {
                ray(g.f32() * TAU) * g.range(4., 21.6)
            };
        let floor = terrain::rock_top(p.x, p.z);
        if !(-15.0..-3.1).contains(&floor) || habitat::column(p.x, p.z).dominant() != 1 {
            continue;
        }
        let bed = lagoon::sample(seed, p.with_y(floor));
        if n < 66 && bed.channel < 0.21 && bed.shoal < 0.48 {
            continue;
        }
        let sign = if g.chance(0.5) { 1. } else { -1. };
        let radius = g.range(2.74, 4.37);
        let group = sand_rays(&mut g, radius, sign);
        let guard = group
            .iter()
            .map(|&b| tube(RAY, radius, b))
            .fold(0., f32::max);
        let high = -1.16 - guard;
        let low = floor + guard + 0.89;
        if low > high {
            continue;
        }
        for y in [(floor * 0.58).clamp(low, high), high] {
            let lane = Circuit {
                pivot: p.with_y(y),
                radius,
                guard,
            };
            if !passage_clear(lane, scenery, paths) {
                continue;
            }
            let speed = sign * g.range(0.57, 0.82);
            emit_rays(m, lane, speed / radius, &group);
            return Some(lane);
        }
    }
    None
}

// Habitat sites exist before the atlas cameras are finalized. Fit residents
// against the actual planted geometry, prior schools and landmarks. The
// streaming pass then reserves these exact annuli on both sides of a seam.
pub(in crate::island) fn entrances(m: &mut Mesh, flora: &Mesh) {
    let seed = world::active().seed;
    let sites = habitat::sites();
    let scenery = clearance::build(flora);
    let paths = clearance::orbits(m);
    let mut lanes: Vec<Circuit> = vec![];
    if let Some(lane) = channel(m, seed, sites[1], &scenery, &paths) {
        lanes.push(lane);
    }
    let mut targets = vec![];
    for (index, eye) in sites.into_iter().enumerate() {
        let kind = [RAY, DOLPHIN, DOLPHIN, SHARK, DOLPHIN, RAY, SHARK][index];
        targets.push((eye, kind));
    }
    // The diving bell and tug are on opposite sides of the forest. Stagger
    // the encounters between the two so their courses never form a crowd.
    for site in discoveries::all().iter().filter(|s| matches!(s.key, 2 | 9)) {
        let dir = (sites[2] - site.p).with_y(0.).normalize_or_zero();
        let p = site.p + dir * (site.radius + 3.) + Y * 5.;
        targets.push((p, if site.key == 2 { SHARK } else { RAY }));
    }
    for (index, (eye, kind)) in targets.into_iter().enumerate() {
        for n in 0..182 {
            let mut g = Rng::new(world::key(seed, TIDE, index as i32, 0, 0x76c0 + n));
            let tight = n >= 58;
            let radius = if tight {
                g.range(3.78, 5.04)
            } else {
                g.range(4.47, 7.1)
            };
            let (size, speed) = match kind {
                DOLPHIN => (g.range(1.67, 2.03), g.range(1.81, 2.27)),
                RAY => (g.range(0.82, 1.03), g.range(0.78, 1.06)),
                _ => (g.range(1.59, 2.01), g.range(1.03, 1.69)),
            };
            let sign = if g.chance(0.5) { 1. } else { -1. };
            let mut group = formation(&mut g, kind, radius, size, sign);
            for member in &mut group {
                member.rise *= 0.50;
                member.side *= 0.57;
            }
            let guard = group
                .iter()
                .map(|&b| tube(kind, radius, b))
                .fold(0., f32::max);
            let p = eye
                + if n < 66 && index < 7 {
                    vec3(g.sym() * 6.8, 0., -g.range(6.1, 15.5))
                } else {
                    ray(g.f32() * TAU) * g.range(3.3, if index >= 7 { 13. } else { 20. })
                };
            let high = -1.17 - guard;
            let lift = if kind == DOLPHIN { 0.95 } else { -0.4 };
            let depth = (eye.y + lift + g.sym() * 2.1).min(high);
            let mut placed = false;
            for y in [depth, high, depth - 2.8] {
                if (eye.y - y).abs() > 11. || (kind == DOLPHIN && y < -20.) {
                    continue;
                }
                let pivot = p.with_y(y);
                let lane = Circuit {
                    pivot,
                    radius,
                    guard,
                };
                if lanes
                    .iter()
                    .any(|&a| lane.intersects(a) || pivot.distance(a.pivot) < 10.)
                    || !passage_clear(lane, &scenery, &paths)
                {
                    continue;
                }
                let turn = sign * speed / radius;
                describe(kind, lane, turn, &group);
                for b in &group {
                    shoal::migrant(
                        m,
                        kind,
                        pivot + Y * b.rise,
                        b.angle,
                        radius + b.side,
                        turn,
                        b.size,
                    );
                }
                lanes.push(lane);
                placed = true;
                break;
            }
            if placed {
                break;
            }
        }
    }
}

pub(super) fn shelf(m: &mut Mesh, i: i32, j: i32, seed: u64, field: &[Patch]) -> Vec<Circuit> {
    let routes = clearance::orbits(m);
    let mut lanes: Vec<Circuit> = Vec::new();
    let mut seen = [false; 4];
    let mut picker = Rng::new(world::key(seed, TIDE, i, j, 0x5ea0));
    let origin = vec3(64. * i as f32, 0., 64. * j as f32);
    let center = origin + vec3(32., 0., 32.);
    let forest = habitat::column(center.x, center.z).dominant() == 2;
    let bank = crate::island::pacific::sample(seed, center);
    let exposed = bank.reef > 0.27;
    let goal = if forest || exposed {
        3 + picker.below(2)
    } else {
        2 + picker.below(2)
    };
    for attempt in 0..if forest || exposed { 164 } else { 112 } {
        if lanes.len() >= goal {
            break;
        }
        let mut g = Rng::new(world::key(seed, TIDE, i, j, 0x5eb0 + attempt));
        let x = origin.x + g.range(8.6, 55.4);
        let z = origin.z + g.range(8.6, 55.4);
        let water = -terrain::rock_top(x, z);
        if water < 4.7 {
            continue;
        }
        let bed = habitat::column(x, z).dominant();
        let shoal = bed == 1 && water < 13.8 && {
            let bank = lagoon::sample(seed, vec3(x, -water, z));
            g.chance(0.29 + 0.36 * bank.channel + 0.29 * bank.shoal)
        };
        if water < 7. && !shoal {
            continue;
        }
        let shelf = crate::island::pacific::sample(seed, vec3(x, -water, z));
        let rim = shelf.drop > 0.23;
        let kind = if shoal {
            RAY
        } else if rim && g.chance(0.66) {
            if g.chance(0.56) {
                SHARK
            } else {
                RAY
            }
        } else if shelf.sand > 0.23 && g.chance(0.62) {
            RAY
        } else {
            preference(bed, &mut g)
        };
        if seen[kind - SHARK] && attempt < 87 {
            continue;
        }
        let (size, speed) = match kind {
            RAY if shoal => (0.66, g.range(0.56, 0.83)),
            SHARK if rim => (g.range(2.59, 3.51), g.range(1.31, 1.86)),
            RAY if rim => (g.range(1.11, 1.37), g.range(0.93, 1.27)),
            DOLPHIN => (g.range(1.72, 2.29), g.range(2.16, 3.07)),
            RAY => (g.range(0.88, 1.24), g.range(0.74, 1.14)),
            _ => (g.range(1.66, 2.56), g.range(1.07, 1.65)),
        };
        let sign = if g.chance(0.5) { 1. } else { -1. };
        let radius = if shoal {
            g.range(2.74, 4.58)
        } else if water < 18. || bed == 2 {
            g.range(4.25, 7.58).max(size * 2.43)
        } else {
            g.range(4.75, 10.8).max(size * 2.73)
        };
        let group = if shoal {
            sand_rays(&mut g, radius, sign)
        } else {
            formation(&mut g, kind, radius, size, sign)
        };
        let guard = group
            .iter()
            .map(|&b| tube(kind, radius, b))
            .fold(0., f32::max);
        if (x - center.x).abs().max((z - center.z).abs()) + radius + guard > 29.6 {
            continue;
        }
        let low = guard + 1.18;
        let high = f32::min(
            water - guard - 2.15,
            if kind == DOLPHIN {
                13.
            } else if rim {
                47.
            } else {
                30.
            },
        );
        if low > high {
            continue;
        }
        let first = g.range(low, high.min(9.5));
        let next = g.range(low.max(high * 0.68), high);
        let depths = if rim && kind != DOLPHIN {
            [next, (high + low) * 0.5, first]
        } else if kind == DOLPHIN || g.chance(0.6) {
            [first, next, low]
        } else {
            [next, first, low]
        };
        for depth in depths {
            let pivot = vec3(x, -depth, z);
            let lane = Circuit {
                pivot,
                radius,
                guard,
            };
            if lanes
                .iter()
                .any(|other| lane.intersects(*other) || pivot.distance(other.pivot) < 15.0)
                || !available(lane, &routes, field)
            {
                continue;
            }
            let turn = sign * speed / radius;
            if shoal {
                emit_rays(m, lane, turn, &group);
                lanes.push(lane);
                seen[RAY - SHARK] = true;
                break;
            }
            for b in &group {
                shoal::migrant(
                    m,
                    kind,
                    pivot + Y * b.rise,
                    b.angle,
                    radius + b.side,
                    turn,
                    b.size,
                );
            }
            describe(kind, lane, turn, &group);
            lanes.push(lane);
            seen[kind - SHARK] = true;
            break;
        }
    }
    lanes
}

#[test]
fn juvenile_rays_have_wing_clearance_in_a_narrow_channel() {
    let mut g = Rng::new(5319);
    for n in 0..240 {
        let r = 2.74;
        let group = sand_rays(&mut g, r, if n % 2 == 0 { 1. } else { -1. });
        assert!(group.len() >= 3);
        let p = |b: &Member| ray(b.angle) * (r + b.side);
        for (k, b) in group.iter().enumerate() {
            assert!(tube(RAY, r, *b) < 1.24);
            for a in &group[..k] {
                assert!(p(a).distance(p(b)) > envelope(RAY, a.size) + envelope(RAY, b.size));
            }
        }
    }
}

#[test]
fn swimmers_clear_each_other_even_in_the_tightest_turn() {
    let mut g = Rng::new(5858);
    for (kind, size) in [(SHARK, 2.56), (RAY, 1.24), (DOLPHIN, 2.29)] {
        let r = 4.75f32.max(size * 2.73);
        for _ in 0..150 {
            let group = formation(&mut g, kind, r, size, 1.);
            if kind != SHARK {
                assert!(group.len() >= 3);
            }
            let pos = |b: &Member| ray(b.angle) * (r + b.side);
            for (n, b) in group.iter().enumerate() {
                for a in &group[..n] {
                    assert!(
                        pos(a).distance(pos(b)) > envelope(kind, a.size) + envelope(kind, b.size)
                    );
                }
            }
        }
    }
}
