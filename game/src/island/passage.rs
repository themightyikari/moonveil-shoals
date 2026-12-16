//! Mid-Pacific bearings. Use the same living reef and wreck sites as the
//! streaming tiles. The guide supplies directions; it never moves the player.
use super::*;
use pacific::Bank;

pub(super) const NAMES: [&str; 3] = ["Coral towers", "Aircraft graveyard", "Shelf drop-off"];
pub(super) const GUIDE: usize = 25;
pub(super) enum Visit {
    First,
    Next,
    Stop(usize),
}
pub(super) struct Arrival {
    pub view: Camera,
    pub index: usize,
    pub total: usize,
    pub stop: usize,
}
fn dist(a: Vec3, b: Vec3) -> f32 {
    (a - b).with_y(0.).length()
}
fn floor(p: Vec3) -> Vec3 {
    p.with_y(terrain::rock_top(p.x, p.z))
}

fn yard(b: &Bank) -> Option<(Vec3, discoveries::Site)> {
    discoveries::graveyards()
        .iter()
        .filter(|g| dist(b.basin, g.centre) < 42. && g.sites.len() >= 2)
        .min_by(|a, z| dist(b.basin, a.centre).total_cmp(&dist(b.basin, z.centre)))
        .map(|g| (g.centre, g.sites[0]))
}

fn proximity(b: &Bank, p: Vec3) -> f32 {
    dist(b.basin, p).min(dist(b.lip, p)).min(dist(b.tower, p))
}

// A bank's prominence is structural. The seed decides which of its
// beaches can collect debris and where the cliff actually starts.
fn banks() -> Vec<Bank> {
    let mut all = pacific::banks(world::active().seed);
    let rating = |b: &Bank| {
        let reach = dist(b.tower, Vec3::ZERO);
        let water = -floor(b.tower).y;
        let cluster = pacific::towers(world::active().seed)
            .into_iter()
            .filter(|q| dist(*q, b.tower) < 34. && floor(*q).y > -19.)
            .count() as f32;
        let relief = (floor(b.tower).y - floor(b.lip + b.out * 13.).y).clamp(0., 45.);
        (if yard(b).is_some() { 0. } else { 180. }) + reach * 0.004 + (water - 9.).abs() * 1.17
            - relief * 0.23
            - cluster * 1.9
    };
    all.sort_by_cached_key(|b| (rating(b) * 100.).round() as i32);
    all
}

fn open(mut c: Camera, eye: Vec3, at: Vec3, fov: f32) -> Option<Camera> {
    if eye.y > -0.85
        || eye.distance(at) < 1.
        || !terrain::sphere_clear(eye, 0.58)
        || !clearance::clear(eye, 0.52)
    {
        return None;
    }
    c.look(eye, at);
    c.fov = fov;
    if !world::can_swim(c, &[]) {
        return None;
    }
    for i in 1..=9 {
        let q = eye.lerp(at, i as f32 * 0.09);
        if !terrain::sphere_clear(q, 0.18) || !clearance::clear(q, 0.095) {
            return None;
        }
    }
    Some(c)
}
fn tower(c: Camera, b: &Bank) -> Option<Camera> {
    let crown = floor(b.tower);
    let spur = (b.lip - b.tower).with_y(0.).normalize_or_zero();
    let toward = (b.basin - b.tower).with_y(0.).normalize_or_zero();
    // Stand off the tinted outer fans and look past one tower to the
    // next. Rank by vertical relief, surrounding water and visible stands.
    let mut fans = clearance::features();
    fans.retain(|(p, _, _, k)| *k == 9 && dist(*p, crown) < 23. && p.y > crown.y - 13.);
    fans.sort_by(|a, b| {
        a.0.x
            .total_cmp(&b.0.x)
            .then_with(|| a.0.z.total_cmp(&b.0.z))
    });
    let mut best = None;
    let mut score = f32::NEG_INFINITY;
    let ledges: Vec<_> = pacific::towers(world::active().seed)
        .into_iter()
        .filter(|&p| dist(p, crown) < 39. && dist(p, crown) > 4.)
        .map(floor)
        .collect();
    for i in 0..16 {
        let (sn, cs) = (std::f32::consts::TAU * i as f32 / 16.).sin_cos();
        let axis = vec3(cs, 0., sn);
        let tangent = axis.cross(Vec3::Y);
        let mut weight = 0.;
        let mut focus = Vec3::ZERO;
        for &(p, n, size, _) in &fans {
            let d = p - crown;
            if d.dot(axis) < 1.6 || d.dot(tangent).abs() > 6.5 || d.y < -10. {
                continue;
            }
            let f = size * size * (0.48 + n.dot(axis).abs()) / (1. + 0.08 * (d.y + 2.8).abs());
            weight += f;
            focus += p * f;
        }
        let at = if weight > 0. {
            (focus / weight).lerp(crown - Vec3::Y * 2.4, 0.25)
        } else {
            crown + axis * 4. - Vec3::Y * 1.3
        };
        for reach in [14.7, 18.4] {
            let q = crown + axis * reach;
            let bottom = floor(q);
            let eye = q.with_y((crown.y - 1.82).max(bottom.y + 3.9).min(-1.68));
            if eye.y > crown.y + 3.4 || eye.distance(at) < 7. {
                continue;
            }
            let mut rank = weight.sqrt().min(10.) + ((crown.y - bottom.y) * 0.25).clamp(-3., 5.)
                - 0.33 * (eye.y - crown.y + 2.).abs()
                - 0.16 * (eye.distance(at) - 10.).abs();
            for &p in &ledges {
                let off = p - eye;
                let bearing = off.dot(tangent).abs() / (-off.dot(axis)).max(1.);
                if off.dot(axis) < -8. && p.y > eye.y - 8. && (0.28..1.03).contains(&bearing) {
                    rank += 2.0;
                }
            }
            if rank <= score {
                continue;
            }
            if let Some(view) = open(c, eye, at, 68.) {
                score = rank;
                best = Some(view)
            }
        }
    }
    if best.is_some() {
        return best;
    }
    let at = crown + Vec3::Y * 0.67;
    // Approaching from the channel leaves a strip of blue behind the crown.
    for (height, d) in [
        (2.2, 11.5),
        (-1.1, 14.),
        (4.8, 12.),
        (7., 16.),
        (11., 15.),
        (17., 10.),
    ] {
        for axis in [
            toward + spur * 0.53,
            spur + b.out * 0.72,
            toward - spur * 0.52,
            b.out,
            -b.out,
            -toward,
        ] {
            let p = crown + axis.normalize_or_zero() * d;
            let y = (crown.y + height)
                .max(terrain::rock_top(p.x, p.z) + 3.6)
                .min(-1.8);
            if let Some(v) = open(c, p.with_y(y), at, 67.) {
                return Some(v);
            }
        }
    }
    None
}
fn wall(c: Camera, b: &Bank) -> Option<Camera> {
    // Look along the contour with the near shoulder at one side of the
    // screen. Looking straight outward tends to show only open water.
    let lip = floor(b.lip);
    let side = Vec3::Y.cross(b.out);
    let sign = if side.dot(b.tower - b.lip) > 0. {
        1.
    } else {
        -1.
    };
    for (off, h) in [
        (8.5, 6.7),
        (12., 7.),
        (6.8, 8.),
        (15., 8.),
        (9., 12.),
        (14., 17.),
    ] {
        for hand in [sign, -sign] {
            let along = side * hand;
            let e = lip + b.out * off - along * 6.;
            let y = (lip.y + h).max(floor(e).y + 3.2).min(-1.55);
            let at = lip + along * 10. + b.out * (off * 0.97) - Vec3::Y * 5.6;
            if let Some(v) = open(c, e.with_y(y), at, 71.) {
                return Some(v);
            }
        }
    }
    None
}
fn wreck(c: Camera, b: &Bank) -> Option<Camera> {
    let (centre, site) = yard(b)?;
    let q = site.camera();
    if world::can_swim(q, &[]) && clearance::clear(q.eye, 0.56) {
        return Some(q);
    }
    for d in [11., 16., 21.] {
        for axis in [b.out, -b.out, Vec3::Y.cross(b.out), b.out.cross(Vec3::Y)] {
            let eye = centre + axis * d;
            let y = (centre.y + 0.8 * d).max(floor(eye).y + 3.).min(-1.6);
            if let Some(v) = open(c, eye.with_y(y), site.target, 68.) {
                return Some(v);
            }
        }
    }
    world::can_swim(q, &[]).then_some(q)
}
fn camera(c: Camera, b: &Bank, kind: usize) -> Option<Camera> {
    match kind {
        0 => tower(c, b),
        1 => wreck(c, b),
        _ => wall(c, b),
    }
}
pub(super) fn visit(c: Camera, what: Visit) -> Option<Arrival> {
    let all = banks();
    let total = all.len();
    let current = (0..total)
        .min_by(|&a, &b| proximity(&all[a], c.eye).total_cmp(&proximity(&all[b], c.eye)))?;
    let near = proximity(&all[current], c.eye) < 106.;
    let (start, kind, n) = match what {
        Visit::First => (0, 0, total),
        Visit::Next if near => (current + 1, 0, total.saturating_sub(1)),
        Visit::Next => (0, 0, total),
        Visit::Stop(i) => (if near { current } else { 0 }, i, total),
    };
    for j in 0..n {
        let index = (start + j) % total;
        if let Some(view) = camera(c, &all[index], kind) {
            return Some(Arrival {
                view,
                index,
                total,
                stop: kind,
            });
        }
    }
    None
}

fn corridor(a: Vec3, b: Vec3) -> bool {
    let length = a.distance(b);
    let steps = (length / 0.46).ceil().max(1.) as usize;
    (0..=steps).all(|i| {
        let f = i as f32 / steps as f32;
        let p = a.lerp(b, f);
        let margin = 0.32 + (length * f.min(1. - f) * 0.27).min(0.58);
        terrain::sphere_clear(p, margin) && clearance::swimmable(p, margin)
    })
}

fn bend(a: Vec3, b: Vec3) -> Option<Vec3> {
    let length = a.distance(b);
    if !(9.0..=117.).contains(&length) {
        return None;
    }
    let side = (b - a).cross(Vec3::Y).normalize_or_zero();
    for (width, rise) in [
        (6., 2.),
        (12., 4.),
        (0., 11.),
        (20., 7.),
        (10., 14.),
        (0., 32.),
    ] {
        for t in [0.5, 0.27, 0.73] {
            for sign in [1., -1.] {
                let mut mid = a.lerp(b, t) + side * width * sign;
                mid.y = (mid.y + rise).min(-1.9);
                if mid.distance(a).min(mid.distance(b)) > 5.
                    && terrain::sphere_clear(mid, 1.6)
                    && clearance::swimmable(mid, 1.6)
                    && corridor(a, mid)
                    && corridor(mid, b)
                {
                    return Some(mid);
                }
                if width == 0. {
                    break;
                }
            }
        }
    }
    None
}

// Resolve all targets once when the guide is requested. The route begins
// just past the diver's closest stop and completes at that stop on return.
pub(super) fn guide(c: Camera) -> Vec<(Vec3, &'static str)> {
    let all = banks();
    let Some(b) = all
        .iter()
        .min_by(|a, b| proximity(a, c.eye).total_cmp(&proximity(b, c.eye)))
    else {
        return vec![];
    };
    let mut targets: Vec<_> = (0..3)
        .filter_map(|i| camera(c, b, i).map(|v| (v.eye, NAMES[i])))
        .collect();
    if let Some(i) = (0..targets.len()).min_by(|&a, &b| {
        c.eye
            .distance(targets[a].0)
            .total_cmp(&c.eye.distance(targets[b].0))
    }) {
        let offset = usize::from(c.eye.distance(targets[i].0) < 6.);
        let n = targets.len();
        targets.rotate_left((i + offset) % n);
    }
    bearings(c, targets)
}
pub(super) fn bearings(c: Camera, targets: Vec<(Vec3, &'static str)>) -> Vec<(Vec3, &'static str)> {
    // Without a turn the next bearing might point straight through a
    // pinnacle. Prefer a pass at the same depth to an ascent over the reef.
    let mut course = Vec::with_capacity(8);
    let mut from = c.eye;
    for (end, name) in targets {
        if from.distance(end) < 117. && !corridor(from, end) {
            if let Some(turn) = bend(from, end) {
                course.push((turn, "Reef passage"));
            } else {
                // The inside of a tight bend may need a climb, a traverse,
                // then a descent on the opposite side of a whole ridge.
                for level in [-12.0_f32, -7.0, -3.2, -1.65] {
                    let left = from.with_y(level.max(from.y));
                    let right = end.with_y(level.max(end.y));
                    if corridor(from, left) && corridor(left, right) && corridor(right, end) {
                        if from.distance(left) > 3. {
                            course.push((left, "Reef passage"));
                        }
                        if end.distance(right) > 3. {
                            course.push((right, "Reef passage"));
                        }
                        break;
                    }
                }
            }
        }
        course.push((end, name));
        from = end;
    }
    course.reverse();
    course
}

#[cfg(test)]
pub(super) fn check_banks(seed: u64) -> usize {
    let all = banks();
    let mut count = 0;
    let mut group = 0;
    for b in &all {
        let mut n = 0;
        for i in 0..3 {
            if i == 1 && yard(b).is_none() {
                continue;
            }
            let c =
                camera(Camera::new(), b, i).unwrap_or_else(|| panic!("No camera {i} for {b:?}"));
            assert!(world::can_swim(c, &[]), "Blocked {i} on {b:?}");
            n += 1;
        }
        group += usize::from(n == 3);
        count += n;
    }
    eprintln!(
        "Pacific seed {seed}: {} banks, {group} graveyards, {count} clear stops",
        all.len()
    );
    count
}
