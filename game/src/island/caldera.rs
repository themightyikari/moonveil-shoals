//! Dive sites and suggested swimming routes are derived from the same channel
//! geometry that defines the molten floor, quenched lavas and smoker walls.
use super::*;
pub(super) const GUIDE: usize = 27;
pub(super) const NAMES: [&str; 3] = ["Active fissure", "Dormant lava field", "Smoking chimneys"];
fn floor(p: Vec3, h: f32) -> Vec3 {
    p.with_y((terrain::rock_top(p.x, p.z) + h).min(-1.5))
}
pub(super) fn visit(
    mut cam: Camera,
    stop: usize,
    next: bool,
    pinned: Option<usize>,
) -> Option<(Camera, usize, usize)> {
    let sites = ember::fields(world::active().seed);
    let near = sites
        .iter()
        .enumerate()
        .min_by_key(|(_, f)| {
            [f.fissure, f.dormant, f.chimney]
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
                floor(f.channel(-12. * wide) + side * (1.2 * lateral), 4.8 + rise),
                floor(f.channel(4.), 1.),
                71.,
            ),
            1 => (
                floor(f.dormant - f.along * 11. * wide, 4.8 + rise),
                floor(f.dormant, 2.3),
                69.,
            ),
            _ => (
                floor(
                    f.chimney - f.along * 14. * wide + side * lateral,
                    5.6 + rise,
                ),
                floor(f.chimney, 5.),
                64.,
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
pub(super) fn guide(c: Camera) -> Vec<(Vec3, &'static str)> {
    let Some((start, i, _)) = visit(c, 0, false, None) else {
        return vec![];
    };
    let f = ember::fields(world::active().seed)[i];
    let Some((dormant, _, _)) = visit(c, 1, false, Some(i)) else {
        return vec![];
    };
    let Some((chimney, _, _)) = visit(c, 2, false, Some(i)) else {
        return vec![];
    };
    let mut points = vec![
        (start.eye, "Fissure mouth"),
        (floor(f.channel(0.), 3.25), "Molten channel"),
        (floor(f.channel(15.), 3.6), "Basalt banks"),
        (floor(f.channel(23.), 4.7), "Upper ledge"),
        (chimney.eye, NAMES[2]),
        (floor(f.channel(4.), 6.), "Rift crossing"),
        (dormant.eye, NAMES[1]),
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
