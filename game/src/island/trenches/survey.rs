//! One search per seed. The soundings read the untouched shelf, including
//! its erosion, banks and biome uplifts. Sites are local lows, not prefab
//! holes in a fixed square layout. Favour rock divides between two lows.
use super::*;

fn occupied(a: &Link, b: &Link) -> bool {
    if a.a.xz().distance(b.a.xz()) > a.length + b.length + 33. {
        return false;
    }
    let shared = if a.a == b.a || a.a == b.b {
        Some(a.a)
    } else if a.b == b.a || a.b == b.b {
        Some(a.b)
    } else {
        None
    };
    if let Some(p) = shared {
        let axis = |l: &Link| if l.a == p { l.axis } else { -l.axis };
        if axis(a).dot(axis(b)) > 0.148 {
            return true;
        }
    }
    // Check the curved path, not only the straight chords. In a junction
    // the two open approaches meet, then the roofed sections diverge.
    let intersects = |l: &Link, r: &Link| {
        let count = (l.length / 6.5).ceil() as usize;
        (0..=count).any(|i| {
            let d = l.length * i as f32 / count as f32;
            let p = l.point(d);
            let closest = r.point((p - r.a).dot(r.axis));
            if let Some(j) = shared {
                if p.xz().distance(j.xz()) < 14. {
                    return false;
                }
                p.xz().distance_squared(closest.xz()) < 12.7 * 12.7
            } else {
                p.xz().distance_squared(closest.xz()) < 28. * 28.
            }
        })
    };
    intersects(a, b) || intersects(b, a)
}

pub(super) fn choose((seed, generator, relief): Key) -> Vec<Link> {
    let bed = terrain::trench_source(seed, generator, relief);
    let sound = |p: Vec3| bed(p.x.round(), p.z.round());
    let mut sites = Vec::new();
    for z in -14i32..=14 {
        for x in -14i32..=14 {
            let key = world::key(seed, 0x64656570626f7265, x, z, 0);
            let mut rng = Rng::new(key);
            let mut low = vec3(0., -33., 0.);
            for _ in 0..5 {
                let u = (x as f32 * 66. + rng.sym() * 26.).round();
                let v = (z as f32 * 66. + rng.sym() * 26.).round();
                if !(304. ..=951.).contains(&u.abs().max(v.abs())) {
                    continue;
                }
                let y = bed(u, v);
                if y < low.y {
                    low = vec3(u, y, v);
                }
            }
            if low.y >= -33. {
                continue;
            }
            // Keep the bed clear of the lower navigation limit even when
            // an abyssal plain itself runs down to -122 metres.
            low.y = (low.y + 1.4).clamp(-104., -38.);
            sites.push((low, key));
        }
    }
    let mut edges = Vec::new();
    for (i, &(a, ka)) in sites.iter().enumerate() {
        for (j, &(b, kb)) in sites.iter().enumerate().skip(i + 1) {
            let d = a.xz().distance(b.xz());
            if !(65. ..=148.).contains(&d) || (a.y - b.y).abs() > 0.31 * d {
                continue;
            }
            let key = world::mix(ka ^ kb);
            let at = (a + b) * 0.5;
            if at.x.abs().max(at.z.abs()) < 304. {
                continue;
            }
            let ridge = sound(at);
            if ridge > -6. {
                continue;
            }
            let profile = (ridge - at.y).clamp(-7., 23.);
            // The permutation breaks ties between nearby spurs without
            // flooding a single abyssal basin with every possible link.
            let score = profile + 0.13 * (-at.y) - 0.079 * (d - 101.).abs()
                + 29. * (key & 65535) as f32 / 65535.;
            edges.push((i, j, key, score));
        }
    }
    edges.sort_unstable_by(|a, b| b.3.total_cmp(&a.3).then_with(|| a.2.cmp(&b.2)));
    let mut degree = vec![0usize; sites.len()];
    let mut links: Vec<Link> = Vec::new();
    let mut density = [0usize; 64];
    for join in [false, true, true] {
        for &(i, j, key, _) in &edges {
            if links.len() >= 72 {
                break;
            }
            let linked = degree[i] != 0 || degree[j] != 0;
            if linked != join || degree[i] >= 3 || degree[j] >= 3 {
                continue;
            }
            let mut link = Link::new(sites[i].0, sites[j].0, key);
            let mid = link.point(link.length * 0.5);
            let group = cell(mid.x) / 8 + 8 * (cell(mid.z) / 8);
            if density[group] >= if join { 5 } else { 1 } {
                continue;
            }
            if links.iter().any(|other| occupied(&link, other)) {
                continue;
            }
            // Reject shallow sills or islands. The whole arch, from the
            // gravel of the approach to the shoulders, must be submerged.
            let count = (link.length / 7.).ceil() as usize;
            let mut ridge = 0.;
            if !(0..=count).all(|k| {
                let d = k as f32 / count as f32 * link.length;
                let p = link.point(d);
                let axis = link.side * 8.3;
                let y = sound(p);
                if y > -8. || p.x.abs().max(p.z.abs()) < 294. {
                    return false;
                }
                ridge += (y - p.y).clamp(0., 34.);
                sound(p - axis) < -5. && sound(p + axis) < -5.
            }) {
                continue;
            }
            link.span = (4.8 + 0.39 * ridge / (count + 1) as f32 + 0.24 * link.span).clamp(8., 17.);
            link.build_runs();
            links.push(link);
            degree[i] += 1;
            degree[j] += 1;
            density[group] += 1;
        }
    }
    links
}
