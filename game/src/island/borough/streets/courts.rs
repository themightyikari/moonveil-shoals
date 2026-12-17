//! Find public gardens only after all old plots, door routes and verges
//! have been placed. Every entrance has an open walk to existing paving.
use super::*;

pub(super) const HALF: f32 = 3.35;
pub(super) const SMALL: f32 = 2.25;

pub(super) fn place(
    key: u64,
    kind: usize,
    shape: Shape,
    routes: &[Spine],
    half: f32,
    sites: &mut Vec<(usize, Vec2, u8)>,
) {
    let (mid, span) = if kind == 0 {
        let (w, d) = shape.walls;
        (
            vec2(0., BACK),
            vec2(w as f32, d as f32 * 0.5) * BAY - Vec2::splat(10.),
        )
    } else {
        (Vec2::ZERO, shape.extent - Vec2::splat(half + 0.85))
    };

    // Use the door planner's half-metre grid. A street excludes the entire
    // garden from its edge. A doorway also reserves its own turning space.
    let mut free = vec![false; N * N];
    let mut walk = vec![true; N * N];
    let mut lane = vec![false; N * N];
    square(mid - span, mid + span, |i| {
        free[i] = ((pos(i) - mid).abs() - span).max_element() <= 0.;
    });
    let mut reserve_lane = |p: Vec2, r: f32| {
        let edge = Vec2::splat(r + half + 0.22);
        square(p - edge, p + edge, |i| free[i] = false);
        let inner = Vec2::splat(r - 0.15);
        square(p - inner, p + inner, |i| lane[i] = true);
    };
    for s in routes {
        reserve_lane(s.p, s.half);
    }
    if kind == 1 {
        reserve_lane(Vec2::ZERO, 7.33);
    }
    for &(role, p, t) in sites.iter() {
        let r = match role {
            21 if half == SMALL => HALF,
            21 => 1.28,
            22 => 1.9,
            23 if kind != 0 => 2.4,
            _ => 5.05,
        };
        let edge = Vec2::splat(r + half + 0.35);
        square(p - edge, p + edge, |i| free[i] = false);
        let edge = Vec2::splat(r + 0.62);
        square(p - edge, p + edge, |i| walk[i] = false);
        if matches!(role, 0..=14 | 16..=18 | 24 | PLAYER) {
            let forward = dir(t);
            let turn = if role == PLAYER { 1.6 } else { 0. };
            let door = p + forward * 5.86 + vec2(forward.y, -forward.x) * turn;
            let edge = Vec2::splat(half + 1.18);
            square(door - edge, door + edge, |i| free[i] = false);
        }
    }

    // Look from the entrance straight to a lane. A clear path is more
    // useful than a closer piece of paving hidden behind a neighbour.
    let mut choices = Vec::new();
    square(mid - span, mid + span, |i| {
        if !free[i] {
            return;
        }
        let p = pos(i);
        for turn in 0..4 {
            let front = dir(turn);
            for j in (half * 2.).ceil() as usize..=22 {
                let q = p + front * (j as f32 * 0.5);
                let at = cell(q);
                if !walk[at] {
                    break;
                }
                if lane[at] {
                    let score = (j as f32 - 2. * (half + 1.65)).abs() * 0.3
                        + ((p - mid).abs() / span).element_sum()
                        + point(key ^ 0x434f_5552, i * 4 + turn as usize);
                    choices.push((score, p, turn, q));
                    break;
                }
            }
        }
    });
    choices.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    let original = sites.len();
    let limit = if half == SMALL { 3 } else { [6, 4, 5][kind] };
    for (_, p, turn, q) in choices {
        if !free[cell(p)] {
            continue;
        }
        let mut clear = true;
        square(p.min(q), p.max(q), |i| clear &= walk[i]);
        if !clear {
            continue;
        }
        sites.push((21, p, turn));
        if sites.len() - original == limit {
            break;
        }
        let edge = Vec2::splat(half * 2. + 1.05);
        square(p - edge, p + edge, |i| free[i] = false);
        // Protect this entrance when placing the next garden, and keep
        // the next entrance out of this garden's planting and furniture.
        let edge = Vec2::splat(half + 0.65);
        square(p.min(q) - edge, p.max(q) + edge, |i| free[i] = false);
        square(p - edge, p + edge, |i| walk[i] = false);
    }
}

// The straight approach was checked at half-metre intervals by place().
// Stop the paving at the threshold so it never buries the garden floor.
pub(super) fn approach(kind: usize, p: Vec2, t: u8, half: f32, routes: &mut Vec<Spine>) {
    for j in (half * 2.).ceil() as usize..=22 {
        let q = p + dir(t) * (j as f32 * 0.5);
        if (kind == 1 && q.abs().max_element() <= 7.4)
            || routes.iter().any(|s| distance(s.p, q) <= s.half + 0.15)
        {
            avenue(routes, &[p + dir(t) * half, q], 0.58);
            break;
        }
    }
}

#[cfg(test)]
#[test]
fn gardens_face_clear_lanes_and_preserve_old_sites() {
    for kind in 0..3 {
        let mut routes = vec![];
        avenue(&mut routes, &[vec2(-16., -4.), vec2(16., -4.)], 1.);
        let shape = shape(405, kind);
        let original = [(PLAYER, vec2(-9., 3.), 2), (21, vec2(3., -6.7), 3)];
        let mut sites = original.to_vec();
        place(405, kind, shape, &routes, HALF, &mut sites);
        assert_eq!(&sites[..original.len()], &original);
        let gardens = &sites[original.len()..];
        assert!(!gardens.is_empty(), "kind {kind}");
        for (i, &(role, p, t)) in gardens.iter().enumerate() {
            assert_eq!(role, 21);
            assert!(distance(p, original[0].1) >= HALF + 5.05);
            assert!(distance(p, original[1].1) >= HALF + 1.28);
            assert!(routes.iter().all(|r| distance(p, r.p) > r.half + HALF));
            if kind == 1 {
                assert!(p.abs().max_element() > 7.33 + HALF);
            }
            if kind == 0 {
                let (w, d) = shape.walls;
                assert!(p.x.abs() <= w as f32 * BAY - 10.);
                assert!((p.y - BACK).abs() <= d as f32 * BAY * 0.5 - 10.);
            }
            let mut reached = false;
            for step in 7..=22 {
                let q = p + dir(t) * (step as f32 * 0.5);
                assert!(gardens
                    .iter()
                    .enumerate()
                    .all(|(j, (_, q2, _))| i == j || distance(q, *q2) > HALF));
                if (kind == 1 && q.abs().max_element() <= 7.5)
                    || routes.iter().any(|r| distance(q, r.p) <= r.half + 0.15)
                {
                    reached = true;
                    break;
                }
            }
            assert!(reached, "unconnected garden at {p:?}");
        }
    }
}
