//! Plan aircraft as a group so the water in between remains swimmable.
//! Mesh ownership stays with each hull's tile, including the ray tracing pass.
use super::*;
use crate::util::Rng;

pub struct Graveyard {
    pub centre: Vec3,
    pub sites: Vec<Site>,
    paint: usize,
}

impl Graveyard {
    pub(super) fn near(&self, p: Vec3, r: f32) -> bool {
        (p - self.centre).with_y(0.).length_squared() < (r + 48.).powi(2)
            && self.sites.iter().any(|s| s.near(p, r))
    }
    pub(super) fn distance(&self, p: Vec3) -> f32 {
        if (p - self.centre).with_y(0.).length_squared() > 78. * 78. {
            return 48.;
        }
        self.sites
            .iter()
            .map(|s| (p - s.p).with_y(0.).length() - s.radius)
            .fold(48., f32::min)
    }
    pub(super) fn populate(&self, m: &mut Mesh, i: i32, j: i32) {
        for (n, s) in self.sites.iter().enumerate() {
            if (s.p.x / 64.).floor() as i32 != i || (s.p.z / 64.).floor() as i32 != j {
                continue;
            }
            let paint = (self.paint + n * 2) % 5;
            if n == 0 {
                relics::place_variant(m, 4, false, s.p, s.yaw, s.scale, paint);
            } else {
                relics::castaway(m, *s, paint, n == 2);
            }
        }
    }
}
static CACHE: RwLock<Option<(world::Spec, Arc<Vec<Graveyard>>)>> = RwLock::new(None);
pub(in crate::island) fn graveyards() -> Arc<Vec<Graveyard>> {
    let spec = world::active();
    if let Some((k, v)) = &*CACHE.read().unwrap() {
        if *k == spec {
            return v.clone();
        }
    }
    let mut cache = CACHE.write().unwrap();
    if let Some((k, v)) = &*cache {
        if *k == spec {
            return v.clone();
        }
    }
    let mut yards = Vec::new();
    if spec.generator >= 5 {
        let mut paths = Vec::new();
        clearance::routes(|a, b| paths.push((a, b)));
        let chart = habitat::sites();
        let stations = world::outer();
        for b in pacific::banks(spec.seed).iter().filter(|b| b.large) {
            let base = b.basin;
            let centre = base.with_y(terrain::rock_top(base.x, base.z));
            let salt = world::key(
                spec.seed,
                0x6169726c696674,
                base.x.floor() as i32,
                base.z.floor() as i32,
                0,
            );
            let ok = |q: Vec3, r: f32| {
                if q.x.abs().max(q.z.abs()) + r > world::bound() - 1.
                    || q.y > -7.
                    || chart
                        .iter()
                        .chain(stations.iter())
                        .any(|&eye| (eye - q).with_y(0.).length_squared() < (r + 4.).powi(2))
                    || past::reserved(q, r + 0.55)
                {
                    return false;
                }
                !paths.iter().any(|&(a, b)| {
                    let d = b - a;
                    let t = d.dot(q + Vec3::Y * 2.25 - a) / d.length_squared().max(0.00001);
                    (a + d * t.clamp(0., 1.) - q - Vec3::Y * 2.25).length_squared()
                        < (r + 1.2).powi(2)
                })
            };
            let mut best = vec![];
            let mut best_score = f32::NEG_INFINITY;
            let wanted = if (salt >> 32) % 5 == 0 { 2 } else { 3 };
            for attempt in 0..12 {
                let mut rng = Rng::new(world::mix(salt ^ attempt));
                let group = proposal(centre, b.out, &mut rng);
                let mut sites = vec![];
                for (n, s) in group.into_iter().take(wanted).enumerate() {
                    if let Some(site) = survey(s, &ok, &sites) {
                        sites.push(site);
                    } else if n == 0 {
                        break;
                    }
                }
                let score = sites.len() as f32 * 4. - sites.iter().map(|s| s.relief).sum::<f32>();
                if score > best_score {
                    best_score = score;
                    best = sites;
                    if best.len() == wanted && score > wanted as f32 * 4. - 1.5 {
                        break;
                    }
                }
            }
            if best.len() < 2 {
                eprintln!("No safe group of aircraft at {centre:?}");
                continue;
            }
            // Keep the lead survey bearing. Subsequent bays alternate a
            // low, nose-on dive and a higher broadside approach. Derive the
            // bearing *after* the group is seated so the planes never move.
            if !yards.is_empty() {
                let mode = (yards.len() - 1 + (spec.seed as usize & 1)) % 2;
                alternate(&mut best, mode, hash(salt, 13));
            }
            let paint = salt as usize % 5;
            eprintln!(
                "Aircraft graveyard {centre:?}, {} aircraft, eye {:?} target {:?} colour {paint}",
                best.len(),
                best[0].eye,
                best[0].target
            );
            if std::env::var_os("MOONVEIL_HABITAT_LOG").is_some() {
                for (index, site) in best.iter().enumerate() {
                    eprintln!("Pacific aircraft {index} at {:?} yaw {:.4} scale {:.3} eye {:?} target {:?}",
                        site.p,site.yaw,site.scale,site.eye,site.target);
                }
            }
            yards.push(Graveyard {
                centre,
                sites: best,
                paint,
            });
        }
        eprintln!(
            "Aircraft graveyards {} groups, {} aircraft",
            yards.len(),
            yards.iter().map(|y| y.sites.len()).sum::<usize>()
        );
    }
    let result = Arc::new(yards);
    *cache = Some((spec, result.clone()));
    result
}

fn alternate(group: &mut [Site], mode: usize, v: f32) {
    let s = group[0];
    let d = (s.eye - s.p).with_y(0.);
    let (angle, height, reach) = if mode == 0 {
        (0.46 + 0.19 * v, 5.48 + 0.75 * v, 1.10)
    } else {
        (-0.48 - 0.22 * v, 9.73 + 1.88 * v, 0.92)
    };
    let target = s.p.lerp(s.target, if mode == 0 { 0.91 } else { 0.84 });
    for fraction in [1., 0.66] {
        let turn = glam::Quat::from_rotation_y(angle * fraction);
        let eye = s.p + turn * d * reach + Vec3::Y * (height * s.scale);
        if eye.y > -1.5
            || eye.x.abs().max(eye.z.abs()) > world::bound() - 1.
            || !terrain::safe(eye)
            || !terrain::sphere_clear(eye, 1.45)
            || past::reserved(eye, 2.)
        {
            continue;
        }
        if (0..=12).any(|i| {
            let q = eye.lerp(target, i as f32 / 12.);
            terrain::rock_top(q.x, q.z) + 0.68 > q.y
                || group[1..]
                    .iter()
                    .any(|other| (q - other.p).with_y(0.).length() < other.radius + 1.72)
        }) {
            continue;
        }
        group[0].eye = eye;
        group[0].target = target;
        return;
    }
}

// The larger mail boat points obliquely out of the sand, with the smaller
// wrecks farther down the same channel. Their bearings are independently
// yawed. The third craft often settled almost perpendicular to the drift.
fn proposal(centre: Vec3, out: Vec3, rng: &mut Rng) -> [Site; 3] {
    let side = out.cross(Vec3::Y) * if rng.chance(0.5) { 1. } else { -1. };
    let angle = rng.sym() * 0.33;
    let drift = out * angle.cos() + side * angle.sin();
    let wide = side * angle.cos() - out * angle.sin();
    let skew = rng.sym() * 2.6;
    std::array::from_fn(|i| {
        let (along, across, radius) = match i {
            0 => (rng.range(-10.5, -6.9), skew, 10.),
            1 => (rng.range(8., 12.), rng.range(11.8, 16.9), 7.55),
            _ => (rng.range(3., 10.6), rng.range(-18.5, -13.5), 7.35),
        };
        let scale = match i {
            0 => rng.range(0.93, 1.105),
            1 => rng.range(0.89, 1.065),
            _ => rng.range(0.77, 0.975),
        };
        let radius = radius * scale;
        let p = centre + drift * along + wide * across;
        let look = if i == 0 {
            -drift + wide * (rng.sym() * 0.14)
        } else {
            centre - p
        }
        .normalize_or(-out);
        let yaw = 0.762
            + (-look.z).atan2(look.x)
            + match i {
                0 => rng.range(0.73, 1.07),
                1 => rng.range(-1.47, -0.23),
                _ => rng.range(1.48, 3.84),
            };
        let eye = p
            + look * (radius * if i == 0 { 1.34 } else { 1.26 })
            + Vec3::Y * scale * if i == 0 { 7.56 } else { 3.64 };
        let target = if i == 0 {
            p + Vec3::Y * 2.06 * scale + drift * 3.85 + wide * 0.77
        } else {
            p + Vec3::Y * 1.25 * scale
        };
        Site {
            p,
            scale,
            radius,
            yaw,
            eye,
            target,
            coverage: 0,
            relief: 0.,
            key: 4,
        }
    })
}

fn survey(mut s: Site, valid: &impl Fn(Vec3, f32) -> bool, others: &[Site]) -> Option<Site> {
    let floor = |q: Vec3| terrain::rock_top(q.x, q.z);
    let lift = floor(s.p) - s.p.y;
    s.p.y += lift;
    s.target.y += lift;
    s.eye.y += lift;
    if !valid(s.p, s.radius)
        || !terrain::sphere_clear(s.eye, 1.3)
        || !terrain::safe(s.eye)
        || s.eye.y > -1.2
        || s.eye.x.abs().max(s.eye.z.abs()) > world::bound() - 1.
    {
        return None;
    }
    // Preserve an open-water lane between wings, including the approach
    // from the centre. Fragments and shoals stop inside the same envelope.
    if others.iter().any(|a| {
        (s.p - a.p).with_y(0.).length() < s.radius + a.radius + 2.35
            || (s.eye - a.p).with_y(0.).length() < a.radius + 1.65
            || (a.eye - s.p).with_y(0.).length() < s.radius + 1.65
    }) {
        return None;
    }
    let r = s.radius * 0.55;
    let slope = vec3(
        floor(s.p + Vec3::X * r) - floor(s.p - Vec3::X * r),
        0.,
        floor(s.p + Vec3::Z * r) - floor(s.p - Vec3::Z * r),
    )
    .clamp_length_max(0.32 * r)
        / (2. * r);
    for i in 0..12 {
        let theta = i as f32 * std::f32::consts::TAU / 12.;
        let d = vec3(theta.cos(), 0., theta.sin()) * s.radius * 0.86;
        s.relief = s.relief.max((floor(s.p + d) - s.p.y - slope.dot(d)).abs());
    }
    if s.relief > if others.is_empty() { 1.03 } else { 0.71 } {
        return None;
    }
    if (1..=7).any(|i| {
        let q = s.eye.lerp(s.target, i as f32 / 8.);
        floor(q) + 0.56 > q.y
    }) {
        return None;
    }
    Some(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repeatable_wreck_headings_with_lanes_for_swimming() {
        for seed in [405, 2036, 693417, 3367, u64::MAX] {
            let c = vec3(454., -26., -75.);
            let a = proposal(c, Vec3::Z, &mut Rng::new(seed));
            let b = proposal(c, Vec3::Z, &mut Rng::new(seed));
            for (i, s) in a.iter().enumerate() {
                assert_eq!(s.p, b[i].p);
                assert_eq!(s.yaw, b[i].yaw);
                assert!(s.p.distance(s.eye) > s.radius + 0.65);
                assert!(s.p.distance(c) + s.radius < 32.);
                assert!(s.eye.y < 0.);
            }
        }
    }
}
