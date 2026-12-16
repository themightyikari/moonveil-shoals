//! The garden route goes under the roof along the actual cave axis.
use super::*;
fn floor(p: Vec3, h: f32) -> Vec3 {
    p.with_y((terrain::rock_top(p.x, p.z) + h).min(-1.5))
}
pub(in crate::island) fn visit(
    mut cam: Camera,
    stop: usize,
    next: bool,
    pinned: Option<usize>,
) -> Option<(Camera, usize, usize)> {
    let sites = fields(world::active().seed);
    let near = sites
        .iter()
        .enumerate()
        .min_by_key(|(_, f)| {
            [f.garden, f.cave, f.shelf]
                .into_iter()
                .map(|p| (p - cam.eye).with_y(0.).length_squared() as i32)
                .min()
        })?
        .0;
    let index = pinned.unwrap_or(near + usize::from(next)) % sites.len();
    let f = sites[index];
    let side = Vec3::Y.cross(f.along);
    for (wide, rise, lateral) in [
        (1., 0., 1.),
        (0.85, 0.7, -1.),
        (1.14, 1.6, 0.),
        (0.83, 2.6, 0.),
        (1., 4.5, 0.),
        (0.9, 7.6, 0.),
    ] {
        let (eye, at, lens) = match stop {
            0 => (
                floor(
                    f.garden - f.along * (7.92 * wide) + side * (2.24 * lateral),
                    2.66 + rise,
                ),
                floor(f.garden + f.along * 0.12, 1.51),
                67.,
            ),
            1 => (
                floor(f.throat(-13.6 * wide) + side * (0.56 * lateral), 3.1 + rise),
                floor(f.throat(0.), 3.52),
                75.,
            ),
            _ => (
                floor(
                    f.shelf - f.along * (11.1 * wide) + side * (0.76 * lateral),
                    3.96 + rise,
                ),
                floor(f.shelf + f.along * 2.9, 2.9),
                72.,
            ),
        };
        if !terrain::sphere_clear(eye, 0.63) || !clearance::clear(eye, 0.58) {
            continue;
        }
        if !(1..=5).all(|j| {
            let q = eye.lerp(at, 0.08 * j as f32);
            terrain::sphere_clear(q, 0.21) && clearance::clear(q, 0.15)
        }) {
            continue;
        }
        cam.look(eye, at);
        cam.fov = lens;
        if world::can_swim(cam, &[]) {
            return Some((cam, index, sites.len()));
        }
    }
    None
}
pub(in crate::island) fn guide(c: Camera) -> Vec<(Vec3, &'static str)> {
    let Some((start, i, _)) = visit(c, 0, false, None) else {
        return vec![];
    };

    let f = fields(world::active().seed)[i];
    let Some((gate, _, _)) = visit(c, 1, false, Some(i)) else {
        return vec![];
    };
    let Some((shelf, _, _)) = visit(c, 2, false, Some(i)) else {
        return vec![];
    };
    let mut points = vec![
        (start.eye, NAMES[0]),
        (
            floor(f.garden + f.side() * 5.1 + f.along * 2., 3.6),
            "Outer mantle",
        ),
        (floor(f.garden + f.along * 12., 4.), "Pearl beds"),
        (gate.eye, NAMES[1]),
        (floor(f.throat(-6.), 3.1), "Entrance column"),
        (floor(f.throat(0.), 3.2), "Inner vault"),
        (floor(f.throat(6.), 3.1), "Lantern tendrils"),
        (floor(f.throat(13.), 3.25), "Outer gate"),
        (shelf.eye, NAMES[2]),
        (floor(f.shelf + f.along * 8., 3.2), "Violet stair"),
    ];
    points.retain(|&(p, _)| terrain::sphere_clear(p, 0.48) && clearance::swimmable(p, 0.42));
    if let Some(i) = points
        .iter()
        .enumerate()
        .min_by_key(|(_, q)| q.0.distance_squared(c.eye) as i32)
        .map(|(i, p)| i + usize::from(p.0.distance(c.eye) < 5.))
    {
        let n = points.len();
        points.rotate_left(i % n);
    }
    passage::bearings(c, points)
}
