//! Navigation targets are derived from the same seeded sites as the architecture.
use super::*;
pub(super) const NAMES: [&str; 3] = ["Collapsed courtyard", "Buried street", "Isolated monument"];
pub(super) fn visit(
    mut c: Camera,
    stop: usize,
    next: bool,
    select: Option<usize>,
) -> Option<(Camera, usize, usize)> {
    let ds = ruins::districts(world::active().seed);
    let near = ds
        .iter()
        .enumerate()
        .min_by_key(|(_, d)| {
            [d.court, d.street, d.monument]
                .map(|q| (q - c.eye).with_y(0.).length_squared() as i32)
                .into_iter()
                .min()
        })?
        .0;
    let index = select.unwrap_or(near + usize::from(next)) % ds.len();
    let d = ds[index];
    let up = Vec3::Y;
    let along = d.along;
    let side = up.cross(along);
    let floor = |q: Vec3| q.with_y(terrain::rock_top(q.x, q.z));
    let court = floor(d.court);
    let mon = floor(d.monument);
    for (wide, rise, dx) in [
        (1., 0., 1.),
        (0.9, 0.45, -1.),
        (1.12, 1.3, 0.),
        (0.73, 1.8, 0.),
        (1.05, 3.5, 0.),
        (1.24, 5.4, 0.),
    ] {
        let (eye, at, fov) = match stop {
            0 => (
                court + along * (10.6 * wide) + side * (1.2 * dx) + up * (4.65 + rise),
                court + up * 2.15 - along,
                68.,
            ),
            1 => {
                let (q, t) = d.road(19.8 * wide);
                (
                    floor(q) + up * (2.68 + rise) + up.cross(t) * (0.68 * dx),
                    floor(d.road(37.).0) + up * 2.,
                    67.,
                )
            }
            _ => (
                mon + along * (12.85 * wide) + side * (4. * dx) + up * (4.62 + rise),
                mon + up * if d.key % 3 == 1 { 5.35 } else { 4.2 },
                if d.key % 3 == 1 { 63. } else { 56. },
            ),
        };
        if eye.y > -0.9 || !terrain::sphere_clear(eye, 0.65) || !clearance::clear(eye, 0.63) {
            continue;
        }
        if !(1..=4).all(|i| {
            let q = eye.lerp(at, 0.087 * i as f32);
            terrain::sphere_clear(q, 0.18) && clearance::clear(q, 0.14)
        }) {
            continue;
        }
        c.look(eye, at);
        c.fov = fov;
        if world::can_swim(c, &[]) {
            return Some((c, index, ds.len()));
        }
    }
    None
}
pub(super) const GUIDE: usize = 26;
pub(super) fn guide(c: Camera) -> Vec<(Vec3, &'static str)> {
    let Some((_, index, _)) = visit(c, 0, false, None) else {
        return vec![];
    };
    let ds = ruins::districts(world::active().seed);
    let d = ds[index];
    let Some((mon, _, _)) = visit(c, 2, false, Some(index)) else {
        return vec![];
    };
    let foot = |p: Vec3, h: f32| p.with_y((terrain::rock_top(p.x, p.z) + h).min(-1.4));
    let mut targets = vec![
        (foot(d.court, 2.4), "Courtyard mosaic"),
        (foot(d.court - d.along * 9.2, 2.5), "Through the arch"),
        (mon.eye, NAMES[2]),
        (foot(d.road(54.).0, 2.45), "Far end of the street"),
        (foot(d.road(39.).0, 2.5), "Buried street"),
        (foot(d.road(26.).0, 2.6), "Street arcade"),
        (foot(d.road(14.).0, 2.7), "Court approach"),
    ];
    targets.retain(|(q, _)| terrain::sphere_clear(*q, 0.58) && clearance::swimmable(*q, 0.52));
    if let Some(start) = targets
        .iter()
        .enumerate()
        .min_by_key(|(_, q)| q.0.distance_squared(c.eye) as i32)
        .map(|(i, p)| i + usize::from(p.0.distance(c.eye) < 6.))
    {
        let n = targets.len();
        targets.rotate_left(start % n);
    }
    passage::bearings(c, targets)
}
