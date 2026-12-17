//! Subterranean transects. The garden, the animals, the HUD and Places use
//! the same island-local coordinates. No world positions are saved in this table.
use super::{atoll::Island, karst, terrain, walking, Camera};
use glam::Vec3;

pub const DISTRICTS: [&str; 4] = [
    "Root caverns",
    "Limestone halls",
    "Pearl reef caves",
    "Blackwater caves",
];
pub const NOTES: [&str; 4] = [
    "On foot     ·     Lantern moths flutter along the fern banks.",
    "On foot     ·     Watch the bats bank beneath the stone ribs.",
    "Dive     ·     Look for glass minnows between the bells.",
    "Dive     ·     Veil rays glide above the sponge beds.",
];
pub const SITES: [&str; 12] = [
    "Fern stair",
    "Moth roost",
    "Hanging springs",
    "Moss gate",
    "Amber court",
    "Candle vault",
    "Pearl fringe",
    "Bell gardens",
    "Glass nursery",
    "Feather channel",
    "Sponge hollow",
    "Ray shelter",
];
pub fn gallery_name(m: Island) -> &'static str {
    karst::layout(m)
}

/// Stand just inside the aisle and look along the side-cut. Paired halls
/// look back through the first chamber so both arches read in silhouette.
pub fn gallery_view(mut c: Camera, m: Island) -> Camera {
    if m.cave == 0 {
        return view(c, m, 4);
    }
    let (x, v) = karst::transept(m);
    let axis = karst::axis(m, v);
    let side = (x - axis).signum();
    let (stand, target, lift) = match m.cave & 7 {
        1 => (axis + side * 2.85, x, 2.45),
        2 => (axis + side * 4.7, x, 1.84),
        3 => (x + 2.1, 47., 2.25),
        4 => (axis + side * 5.72, x, 0.92),
        _ => (axis + side * 3.3, x, 3.16),
    };
    let p = m.point(stand, v, 0.);
    let eye = p.with_y(terrain::floor(p.x, p.z) + walking::EYE);
    let turn = match m.cave & 7 {
        2 => -v.signum() * 3.6,
        4 => -v.signum() * 4.62,
        5 => -v.signum() * 2.4,
        _ => 0.,
    };
    let aim = m.point(target, v + turn, eye.y + lift);
    c.look(eye, aim);
    c.eye = eye;
    c.float = false;
    c.motion = Default::default();
    c.motion.foot = true;
    c.fov = 78.;
    c
}
pub fn center(m: Island, k: usize) -> (f32, f32) {
    let offset = 1.17 * (m.phase + k as f32 * 1.7).sin();
    match k {
        0..=2 => {
            let v = [16.5, -12.9, -27.3][k] * super::upland::sign(m) + offset;
            (karst::west_axis(m, v), v)
        }
        3..=5 => {
            let v = [27., -24., 15.][k - 3] + offset;
            (karst::axis(m, v), v)
        }
        _ => {
            let u = [43., 32., 22., -44., -34., -24.][k - 6] + offset;
            (u, m.stream(u))
        }
    }
}
pub fn region(m: Island, u: f32, v: f32, y: f32) -> Option<usize> {
    let within = if u < 0. { u < -21.0 } else { u > 17.6 };
    let lateral = v - m.stream(u);
    let wet = y < -0.41
        && within
        && u.abs() < 53.1
        && lateral.abs() < 6.3 + karst::side_bay(m, u, lateral);
    if y > 13.5 || y < -13. || (!wet && karst::shelter(m, u, v, y) < 0.2) {
        return None;
    }
    let first = if y < -0.15 {
        if u < 0. {
            9
        } else {
            6
        }
    } else if u < 9. {
        0
    } else {
        3
    };
    let dist = |k| {
        let (x, z) = center(m, k);
        (x - u).hypot(z - v)
    };
    (first..first + 3).min_by(|&a, &b| dist(a).total_cmp(&dist(b)))
}
pub fn view(mut c: Camera, m: Island, k: usize) -> Camera {
    let (u, v) = center(m, k);
    let land = k < 6;
    let point = |d: f32| {
        if land {
            let z = v + d * v.signum();
            let x = if k < 3 {
                karst::west_axis(m, z)
            } else {
                karst::axis(m, z)
            };
            let p = m.point(x, z, 0.);
            p.with_y(terrain::floor(p.x, p.z) + walking::EYE)
        } else {
            let x = u + d * u.signum();
            m.point(x, m.stream(x), if k < 9 { -4.36 } else { -5.32 })
        }
    };
    let eye = point(if land {
        if k == 5 {
            -2.0
        } else if k == 1 {
            -0.68
        } else {
            2.28
        }
    } else {
        3.65
    });
    let mut aim = point(if k == 5 || k == 1 { 5.0 } else { -5.0 });
    if m.cave != 0 {
        let (branch, entry) = karst::transept(m);
        if k == 7 || k == 10 {
            // Turn slightly towards the deep loop so the way around the
            // pier is legible from the same mapped drop point.
            let (_, hand) = karst::reef(m, k == 10);
            aim += m.b * hand * 2.84;
        } else if (k == 3 || k == 4) && v.signum() == entry.signum() {
            aim += m.a * (branch - u).signum() * 2.68;
        }
    }
    let lift = match k {
        1 => 0.85,
        3..=5 => 1.18,
        0 => -0.47,
        2 => 0.09,
        _ => -0.78,
    };
    c.look(eye, aim.with_y(eye.y + lift));
    c.eye = eye;
    c.float = false;
    c.motion = Default::default();
    c.motion.foot = land;
    c.fov = 74.;
    c
}
pub fn spine(m: Island, k: usize, along: f32, side: f32) -> Vec3 {
    let (u, v) = center(m, k);
    if k < 6 {
        let z = v + along;
        let x = if k < 3 {
            karst::west_axis(m, z)
        } else {
            karst::axis(m, z)
        };
        m.point(x + side, z, 0.)
    } else {
        let x = u + along;
        m.point(x, m.stream(x) + side, 0.)
    }
}

/// Survey the caves before grading the terrain. These coordinates come from
/// the same parameterized aisles as the cameras and colonies. Reading terrain
/// here would recurse while the island mesh is being built.
pub(super) fn reservation(seed: u64, generator: u32) -> Vec<Vec3> {
    let mut samples = Vec::new();
    if generator < 13 {
        return samples;
    }
    for m in super::atoll::islands_for(seed, generator) {
        for k in 0..SITES.len() {
            // Wildlife ranges 3.48 m either side of the centre. Wet visits
            // begin slightly farther down the same channel at 3.65 m.
            for along in [-3.65, 0., 3.65] {
                samples.push(spine(m, k, along, 0.));
            }
        }
        if m.cave != 0 {
            let (x, z) = karst::transept(m);
            let a = m.point(karst::axis(m, z), z, 0.);
            let b = m.point(x, z, 0.);
            let steps = (a.distance(b) / 3.5).ceil().max(1.) as usize;
            for i in 0..=steps {
                samples.push(a.lerp(b, i as f32 / steps as f32));
            }
        }
    }
    samples
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::island::{atoll, world};
    #[test]
    fn reservations_follow_the_camera_and_animal_aisles() {
        assert!(reservation(405, 12).is_empty());
        for seed in [405, 693417, 2036, 81, u64::MAX] {
            let survey = reservation(seed, 13);
            for m in atoll::islands_for(seed, 13) {
                for k in 0..SITES.len() {
                    for along in [-3.48, -2., -0.68, 0., 2.28, 3.48, 3.65] {
                        for side in [-1.97, 0., 1.97] {
                            let p = spine(m, k, along, side);
                            assert!(survey.iter().any(|q| p.distance(*q) < 5.), "{seed}/{} site {k}", m.id);
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn cave_spines_follow_each_island_frame() {
        for seed in [405, 693417, 2036, 81, 9597, 1317, 47, 0, u64::MAX] {
            for island in atoll::islands_for(seed, 10)
                .into_iter()
                .chain(atoll::islands_for(seed, 11))
            {
                for k in 0..12 {
                    let q = spine(island, k, 0., 0.);
                    let (u, v) = island.local(q);
                    let (x, z) = center(island, k);
                    assert!((x - u).hypot(z - v) < 0.001);
                    if k >= 6 {
                        assert!((v - island.stream(u)).abs() < 0.001);
                        assert!(u.abs() > 18. && u.abs() < 50.);
                    }
                }
            }
        }
    }
    #[test]
    fn cave_entrances_fit_the_camera_and_match_the_signs() {
        let saved = world::active();
        for seed in [405, 693417, 2036] {
            world::activate(world::Spec {
                seed,
                ..world::DEFAULT
            });
            for m in atoll::islands(seed) {
                if m.cave != 0 {
                    let c = gallery_view(Camera::new(), m);
                    assert!(terrain::safe(c.eye), "{seed}/{} {}", m.id, gallery_name(m));
                    let (x, v) = karst::transept(m);
                    // The walking line into the side room must stay open
                    // below the visible roots and between the stone piers.
                    for i in 0..=52 {
                        let u = crate::util::lerp(karst::axis(m, v), x, i as f32 / 52.);
                        let p = m.point(u, v, 0.);
                        let floor = terrain::floor(p.x, p.z);
                        for h in [0.52, walking::EYE] {
                            assert!(
                                terrain::safe(p.with_y(floor + h)),
                                "gallery approach {seed}/{} at {u} {v} {} height {h}",
                                m.id,
                                karst::layout(m)
                            );
                        }
                    }
                }
                for k in 0..12 {
                    let c = view(Camera::new(), m, k);
                    let (u, v) = m.local(c.eye);
                    assert_eq!(region(m, u, v, c.eye.y), Some(k), "{seed}/{} {k}", m.id);
                    assert_eq!(c.motion.foot, k < 6);
                    assert!(terrain::safe(c.eye));
                    let lid = terrain::soffit(c.eye).expect("cave above the stop");
                    assert!(
                        lid > c.eye.y + 0.26,
                        "{seed}/{} {k} local {u} {v}, eye {} lid {lid}",
                        m.id,
                        c.eye.y
                    );
                    if k >= 6 {
                        assert!(lid < 0.);
                    }
                }
            }
        }
        world::activate(saved);
    }
}
