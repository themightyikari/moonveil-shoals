//! Keep the gatehouse on the farm road. On the other three faces each
//! surveyed bay can reach out towards a spur or step down along a hollow.
//! The courtyard planner still reserves the full inside edge of the wall.
use super::*;
use glam::{vec2, Vec2};

const TILE: f32 = 3.2;
const SPAN: f32 = 3. * TILE;
const BACK: f32 = -8.;
const DECK: f32 = 2.66;
// One shallow step between adjacent galleries, including across a bend.
const STEP: f32 = 0.30;

pub(super) fn index(seed: u64, p: Vec2, face: u8) -> i32 {
    let (wide, deep) = shape(seed, 0).walls;
    if face % 2 == 0 {
        (p.x / SPAN).round() as i32 + wide
    } else {
        ((p.y - BACK) / SPAN + deep as f32 * 0.5).round() as i32
    }
}

pub(in crate::island) fn fort_bay(
    seed: u64,
    survey: &terrain::FortSurvey,
    face: u8,
    i: i32,
) -> (Vec2, f32) {
    let (wide, deep) = shape(seed, 0).walls;
    let n = if face % 2 == 0 { wide * 2 } else { deep };
    let right = wide as f32 * SPAN;
    let end = deep as f32 * SPAN * 0.5;
    let along = i as f32 * SPAN;
    let base = vec2(0., BACK)
        + match face {
            0 => vec2(along - right, end),
            1 => vec2(right, along - end),
            2 => vec2(along - right, -end),
            _ => vec2(-right, along - end),
        };
    if face == 0 || i == 0 || i == n {
        return (base, 0.);
    }
    // Smooth over the footprint rather than reacting to a single boulder.
    let raw = |j| survey.height(face, j) - survey.grade;
    let slope = |j| (raw(j - 1) + 2. * raw(j) + raw(j + 1)) * 0.25;
    let mean = (1..n).map(slope).sum::<f32>() / (n - 1) as f32;
    let mut reach = [0i32; 10];
    let mut level = [0i32; 10];
    for j in 1..n {
        let y = slope(j);
        // Reward convex parts of the skyline, even when a whole
        // hillside is below the grade of the internal streets.
        let lip = y - mean + y.clamp(-3., 3.) * 0.10;
        reach[j as usize] = if lip > 0.55 {
            2
        } else if lip > -0.65 {
            1
        } else {
            0
        };
        level[j as usize] = (y / 1.65).round().clamp(-4., 4.) as i32;
    }
    // Watch house thresholds project into the first and last gallery.
    // Keep the entire entrance landing at the tower's finished elevation.
    // Clamp only *between* the fixed thresholds. Including a terminal
    // landing in a pass could move it one step back up a sustained slope.
    for a in [&mut reach, &mut level] {
        let n = n as usize;
        a[1] = 0;
        a[n - 1] = 0;
        for j in 2..n - 1 {
            a[j] = a[j].clamp(a[j - 1] - 1, a[j - 1] + 1);
        }
        for j in (2..n - 1).rev() {
            a[j] = a[j].clamp(a[j + 1] - 1, a[j + 1] + 1);
        }
    }
    let normal = [Vec2::Y, Vec2::X, Vec2::NEG_Y, Vec2::NEG_X][face as usize];
    (
        base + normal * (reach[i as usize] as f32 * TILE),
        level[i as usize] as f32 * STEP,
    )
}

// Each 9.6 m property owns its two possible inward returns, so corners
// leave no shared pieces when a wall is dismantled or claimed.
pub(super) fn fit(
    lot: &mut Lot,
    d: terrain::District,
    seed: u64,
    map: &terrain::FortSurvey,
    p: Vec2,
    face: u8,
) {
    let i = index(seed, p, face);
    let (centre, y) = fort_bay(seed, map, face, i);
    let anchor = d.p + rotate(vec3(centre.x, 0.157 + y, centre.y), d.turn);
    let delta = anchor - lot.anchor;
    lot.anchor = anchor;
    for a in &mut lot.parts {
        a.p += delta;
    }
    let turn = lot.turn;
    for side in [-1i32, 1] {
        let j = i + if face == 3 { side } else { -side };
        let (near, h) = fort_bay(seed, map, face, j);
        let v = near - centre;
        let bend = local(vec3(v.x, 0., v.y), face).z < -1.;
        let x = side as f32 * TILE;
        let end = if side < 0 { 3 } else { 1 };
        if y > h {
            // At a drop the lower walker's feet are still inside the higher
            // arch's lintel collider. Keep the lower end's framing instead.
            lot.parts.retain(|a| {
                let q = local(a.p - anchor, turn);
                !(a.k == 456 && q.x * side as f32 > 4. && q.z.abs() < 0.1)
            });
        }
        if bend {
            // Remove the original end arch, balcony rail and inward arcade.
            // Keep the full roof, its posts, the stair and the outside wall.
            lot.parts.retain(|a| {
                let q = local(a.p - anchor, turn);
                !(q.x * side as f32 > 1.
                    && (q.z < -2.
                        || (q.z < -1. && matches!(a.k, 462 | 540))
                        || q.x.abs() > 4. && matches!(a.k, 454 | 456)))
            });
        }
        let mut add = |k, u, elev, z, r| {
            let mut a = Part::new(k, u, elev, z, r);
            a.p = anchor + rotate(a.p, turn);
            a.r = (r + turn) % 4;
            lot.parts.push(a);
        };
        if bend {
            for top in [0., DECK] {
                add(500, x, top - 0.16, -TILE, 0);
                let outer = if top == 0. { 441 } else { 464 };
                let inner = if top == 0. { 462 } else { 540 };
                add(outer, x + 1.42 * side as f32, top, 0., end);
                add(inner, x - 1.42 * side as f32, top, -TILE, 4 - end);
                add(inner, x, top, -TILE - 1.42, 2);
            }
        }
        // Bury two flagstone courses beneath the lip at changes in grade.
        // Their tops never intrude into the adjoining lower walking surface.
        for z in [0., -TILE] {
            if z < 0. && !bend {
                continue;
            }
            if y > h || bend && y > 0. {
                add(500, x, -0.32, z, 0);
                add(500, x, -0.48, z, 0);
            }
        }
    }
}
