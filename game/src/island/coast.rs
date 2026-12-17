//! The same flow field drives tidal sand, the nursery and swimming views.
//! Keep the material fixed in world space across streamed tile edges.
use super::*;
use crate::util::smoothstep as ramp;

pub(super) fn sand(m: &mut Mesh) {
    let spec = world::active();
    if spec.generator < 5 || m.vtx.is_empty() {
        return;
    }
    let mut low = Vec2::splat(f32::INFINITY);
    let mut high = Vec2::splat(f32::NEG_INFINITY);
    for v in &m.vtx {
        if !(-19.0..=3.).contains(&v.p[1]) {
            continue;
        }
        let q = vec2(v.p[0], v.p[2]) * 0.5;
        low = low.min(q);
        high = high.max(q);
    }
    if !low.is_finite() {
        return;
    }
    let min = low.floor();
    let span = high.floor() - min;
    let stride = span.x as usize + 2;
    let mut samples = vec![Vec2::splat(f32::NAN); stride * (span.y as usize + 2)];
    let mut at = |x: usize, z: usize| {
        let item = &mut samples[z * stride + x];
        if !item.x.is_finite() {
            let p = vec3((min.x + x as f32) * 2., -2., (min.y + z as f32) * 2.);
            let weight = ramp(0.14, 0.81, habitat::column(p.x, p.z).weights[1]);
            let cut = if weight > 0. {
                lagoon::sample(spec.seed, p).channel
            } else {
                0.
            };
            *item = vec2(weight, weight * cut);
        }
        *item
    };
    for v in &mut m.vtx {
        if !(-19.0..=3.).contains(&v.p[1]) || v.mat > 1.001 || v.motion[1] <= -19. {
            continue;
        }
        let q = vec2(v.p[0], v.p[2]) * 0.5 - min;
        let (x, z) = (q.x as usize, q.y as usize);
        let a = at(x, z).lerp(at(x + 1, z), q.x.fract());
        let b = at(x, z + 1).lerp(at(x + 1, z + 1), q.x.fract());
        let bed = a.lerp(b, q.y.fract()) * ramp(-19., -8., v.p[1]) * ramp(3., 1.4, v.p[1]);
        v.motion[0] = bed.x;
        v.motion[2] = bed.y;
    }
}

pub(super) const NAMES: [&str; 3] = ["Sheltered beach", "Tidal channel", "Coral garden"];

fn safe(mut c: Camera, eye: Vec3, at: Vec3) -> Option<Camera> {
    c.look(eye, at);
    c.fov = 67.;
    if world::can_swim(c, &[])
        && terrain::sphere_clear(c.eye, 0.3)
        && clearance::clear(c.eye, 0.23)
        && (1..=6).all(|i| {
            let q = c.eye.lerp(at, i as f32 / 10.);
            terrain::sphere_clear(q, 0.09) && clearance::clear(q, 0.08)
        })
    {
        Some(c)
    } else {
        None
    }
}

// Each island has a stable slot in the coastal chart. Find an approach
// on the seaward side, with enough space below the surface to dive.
pub(super) fn next(c: Camera, first: bool) -> Option<(Camera, usize, usize)> {
    let sites = lagoon::coves(world::active().seed);
    let current = sites
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            a.0.distance_squared(c.eye)
                .total_cmp(&b.0.distance_squared(c.eye))
        })?
        .0;
    let start = if first { 0 } else { current + 1 };
    for offset in 0..if first {
        1
    } else {
        sites.len().saturating_sub(1)
    } {
        let index = (start + offset) % sites.len();
        let (mut entry, target) = sites[index];
        if habitat::column(entry.x, entry.z).weights[1] < 0.4 {
            entry = entry.lerp(target, 0.2).with_y(0.38);
        }
        let dir = (entry - target).with_y(0.).normalize_or_zero();
        for along in [0., 3., 6., -2., 10.] {
            for side in [0., -2.8, 2.8, -5.3, 5.3] {
                let eye = entry + dir * along + dir.cross(Vec3::Y) * side;
                if terrain::rock_top(eye.x, eye.z) > -2.35
                    || !terrain::sphere_clear(eye.with_y(-0.6), 0.65)
                {
                    continue;
                }
                if let Some(mut camera) = safe(c, eye, target.with_y(1.9)) {
                    camera.fov = 68.;
                    return Some((camera, index, sites.len()));
                }
            }
        }
    }
    None
}

// Try the local banks before looking for a suitable arrival near the chart.
// Do not require an artificial object to exist in order to visit a beach.
pub(super) fn visit(c: Camera, kind: usize) -> Option<Camera> {
    let spec = world::active();
    let atlas = atlas::points()?[1];
    let mut origin = atlas.eye;
    if habitat::column(c.eye.x, c.eye.z).weights[1] > 0.52 || lagoon::inlet(spec.seed, c.eye) > 0.40
    {
        origin = c.eye;
    }
    if kind == 2 {
        let mut gardens = clearance::features();
        gardens.retain(|&(p, _, _, id)| id == 8 && p.distance(origin) < 72.);
        let score = |(p, _, r, _): &clearance::Feature| {
            p.distance(origin) - r.min(3.) * 2.
                + (-p.y - 5.).max(0.) * 1.4
                + if p.distance(c.eye) < *r * 2.5 + 1. {
                    35.
                } else {
                    0.
                }
        };
        gardens.sort_by(|a, b| {
            score(a)
                .total_cmp(&score(b))
                .then_with(|| a.0.x.total_cmp(&b.0.x))
                .then_with(|| a.0.z.total_cmp(&b.0.z))
        });
        for (p, n, r, _) in gardens {
            let dir = n.with_y(0.).normalize_or_zero();
            if dir.length_squared() < 0.5 {
                continue;
            }
            for angle in [0.18f32, -0.48, 0.85, -1.27, 1.53, 2.25, -2.61, 3.13] {
                let axis = angle.cos() * dir + angle.sin() * dir.cross(Vec3::Y);
                let eye = p + axis * (r * 1.91 + 1.1);
                if let Some(view) = safe(c, eye.with_y((p.y + 0.63 * r + 0.38).min(-1.06)), p) {
                    return Some(view);
                }
            }
        }
    }
    let mut candidates = Vec::new();
    for here in [origin, atlas.eye] {
        for z in -22..=22 {
            for x in -22..=22 {
                let q = here + vec3(x as f32 * 1.75, 0., z as f32 * 1.75);
                if q.x.abs().max(q.z.abs()) > 1002. {
                    continue;
                }
                let (p, normal) = terrain::bed_contact(q.x, q.z);
                if p.y > 1.1 || p.y < -14. || normal.y < 0.68 {
                    continue;
                }
                let bed = lagoon::sample(spec.seed, p);
                let d = (p - here).with_y(0.).length();
                let score = match kind {
                    0 if (-0.47..=0.78).contains(&p.y) => {
                        bed.beach * 2. + normal.y * 2. - (p.y - 0.22).abs()
                    }
                    1 if p.y < -1.94 => bed.channel * 4. - 0.36 * (p.y + 2.92).abs() + normal.y,
                    2 if p.y < -2.4 => bed.garden * 2. + normal.y - 0.13 * (p.y + 5.4).abs(),
                    _ => continue,
                };
                let lagoon = habitat::column(p.x, p.z).weights[1];
                if lagoon < 0.40 || (kind == 1 && bed.channel < 0.44) {
                    continue;
                }
                candidates.push((score + 1.45 * lagoon - 0.042 * d, p, bed.flow));
            }
        }
        candidates.sort_by(|a, b| b.0.total_cmp(&a.0));
        for &(_, p, flow) in candidates.iter().take(48) {
            if kind == 0 {
                let toward = (here - p).with_y(0.).normalize_or_zero();
                let toward = if toward == Vec3::ZERO { flow } else { toward };
                for a in [0f32, -0.53, 0.53, 1., -1., 2.1, -2.1, 3.14] {
                    let axis = toward * a.cos() + toward.cross(Vec3::Y) * a.sin();
                    let eye = (p + axis * 10.8).with_y(0.38);
                    if terrain::rock_top(eye.x, eye.z) > -1.48 {
                        continue;
                    }
                    if let Some(v) = safe(c, eye, p.with_y(1.04)) {
                        return Some(v);
                    }
                }
            } else {
                let eye = p.with_y((p.y * 0.5).max(-3.5));
                for axis in [flow, -flow, flow.cross(Vec3::Y), -flow.cross(Vec3::Y)] {
                    let at = eye + axis * 7. - Vec3::Y * if kind == 1 { 0.43 } else { 1.65 };
                    if terrain::rock_top(at.x, at.z) > at.y - 0.12 {
                        continue;
                    }
                    if let Some(v) = safe(c, eye, at) {
                        return Some(v);
                    }
                }
            }
        }
        if here == atlas.eye {
            break;
        }
        candidates.clear();
    }
    None
}
