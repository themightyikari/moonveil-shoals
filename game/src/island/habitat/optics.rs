//! The visible water mass spans several metres around the eye. Averaging
//! its optical properties in world space keeps steep changes in substrate
//! from repainting the whole view in a single stroke of the fins.
use super::*;
use std::cell::RefCell;

// Across a plane separating two pure colors, the cubic basis below takes
// about 20 m horizontally and 13 m vertically to travel from 10% to 90%.
// This also accounts for diagonal crossings and dives at 10 m/s.
const STEP_M: Vec3 = Vec3::new(15., 10., 15.);

// The four weights are nonnegative, sum to one and have matching first
// and second derivatives across lattice faces. This avoids ringing in the
// colors and eliminates a visible boundary even at negative coordinates.
fn kernel(t: f32) -> [f32; 4] {
    let s = 1. - t;
    [
        s * s * s / 6.,
        (4. - 6. * t * t + 3. * t * t * t) / 6.,
        (4. - 6. * s * s + 3. * s * s * s) / 6.,
        t * t * t / 6.,
    ]
}

struct Neighborhood {
    spec: world::Spec,
    origin: Vec3,
    cells: [[[Sample; 4]; 4]; 4],
}

impl Neighborhood {
    fn read(field: &Field, origin: Vec3) -> Self {
        let cells = std::array::from_fn(|z| {
            std::array::from_fn(|x| {
                let q = (origin + vec3(x as f32 - 1., 0., z as f32 - 1.)) * STEP_M;
                let bed = field.bed(q.x, q.z);
                std::array::from_fn(|y| {
                    let level = q.y + (y as f32 - 1.) * STEP_M.y;
                    // Continue surface conditions above sea level. Use
                    // the true optical depth beside cliffs so a brightly
                    // lit shelf overhead cannot leak into a dark trench.
                    field.evaluate(q.with_y(level.min(0.)), bed)
                })
            })
        });
        Self {
            spec: field.spec,
            origin,
            cells,
        }
    }

    fn blend(&self, p: Vec3, t: Vec3) -> Sample {
        let (x, y, z) = (kernel(t.x), kernel(t.y), kernel(t.z));
        let mut out = Sample {
            weights: [0.; 7],
            depth: (-p.y).max(0.),
            slope: 0.,
            substrate: 0.,
            current: 0.,
            light: 0.,
            shelter: 0.,
            volcanic: 0.,
        };
        for (plane, wz) in self.cells.iter().zip(z) {
            for (column, wx) in plane.iter().zip(x) {
                for (s, wy) in column.iter().zip(y) {
                    let w = wz * wx * wy;
                    for (a, b) in out.weights.iter_mut().zip(s.weights) {
                        *a += w * b;
                    }
                    out.slope += w * s.slope;
                    out.substrate += w * s.substrate;
                    out.current += w * s.current;
                    out.light += w * s.light;
                    out.shelter += w * s.shelter;
                    out.volcanic += w * s.volcanic;
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::island::atlas;

    #[test]
    fn sharp_color_boundary_is_continuous_at_fast_swim_speed() {
        // Worst case: neighboring nodes contain pure but opposite colors.
        // Probe in both directions at 10 m/s and 60 frames per second.
        for step in [STEP_M.x, STEP_M.y, STEP_M.z] {
            let blend = |frame: i32| {
                let grid = (frame as f32 / 6.) / step - 0.5;
                let start = grid.floor();
                kernel(grid - start)
                    .into_iter()
                    .enumerate()
                    .filter_map(|(i, w)| (start + i as f32 >= 1.).then_some(w))
                    .sum::<f32>()
            };
            let mut width = 0;
            for frame in -180..=180 {
                let strength = blend(frame);
                let delta = strength - blend(frame - 1);
                assert!((-0.000001..=0.014).contains(&delta));
                assert!((1. - strength - blend(-frame)).abs() < 0.000002);
                width += i32::from((0.1..0.9).contains(&strength));
            }
            // At least 1.8 s laterally, 1.2 s vertically.
            assert!(width >= if step == STEP_M.y { 72 } else { 108 });
        }
    }

    fn rgb(s: Sample) -> Vec3 {
        s.weights
            .into_iter()
            .zip(atlas::TINT)
            .fold(Vec3::ZERO, |sum, (w, c)| sum + Vec3::from(c) * w)
    }

    /// Export identical poses for both native executables. Use a stretch of
    /// open water with a strong transition near the middle. Leave an extra
    /// six metres of room for the replay's forward clearance probes.
    fn export_swim(folder: std::path::PathBuf, mut routes: Vec<(f32, Vec3, Vec3)>) {
        use crate::island::{track, weather};
        use std::fmt::Write;
        routes.sort_by(|a, b| b.0.total_cmp(&a.0));
        let (_, origin, axis) = routes
            .into_iter()
            .find(|&(_, a, d)| {
                (0..=224).all(|i| {
                    let p = a + d * (i as f32 * 0.25);
                    p.y - terrain::rock_top(p.x, p.z) > 6. && terrain::safe(p)
                })
            })
            .expect("No uninterrupted swim above the seabed");
        let spec = world::active();
        let mut cam = spec.start(0);
        cam.eye = origin;
        cam.float = false;
        cam.yaw = axis.x.atan2(-axis.z);
        cam.pitch = (-12f32).to_radians();
        cam.t = 122.06545;
        cam.fov = 60.5;
        weather::scene(&mut cam, spec, 0, 15.88121, 119.06542);
        let mut bytes = b"Moonveil Swim 2 30\n".to_vec();
        let mut csv=String::from("frame,seconds,metres,x,y,z,yaw_deg,pitch_deg,bed,old_r,old_g,old_b,new_r,new_g,new_b\n");
        for frame in 0..=150 {
            let seconds = frame as f32 / 30.;
            let metres = frame as f32 / 3.;
            let p = origin + axis * metres;
            cam.eye = p;
            cam.t = 122.06545 + seconds;
            if frame > 0 {
                weather::advance(&mut cam, spec, 1. / 30., 0., false);
            }
            track::write_frame(&mut bytes, cam).unwrap();
            let a = rgb(sample(p));
            let b = rgb(water(p));
            writeln!(
                csv,
                "{frame},{seconds},{metres},{},{},{},{},{},{},{},{},{},{},{},{}",
                p.x,
                p.y,
                p.z,
                cam.yaw.to_degrees(),
                cam.pitch.to_degrees(),
                terrain::rock_top(p.x, p.z),
                a.x,
                a.y,
                a.z,
                b.x,
                b.y,
                b.z
            )
            .unwrap();
        }
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("FastSwim.mvisland"), bytes).unwrap();
        std::fs::write(folder.join("FastSwim.csv"), csv).unwrap();
        eprintln!("Fast swim: {origin:?} to {:?}, {:?}", cam.eye, folder);
    }

    #[test]
    #[ignore = "samples actual seed across the map, run with one test thread"]
    fn fast_swim_transects() {
        let saved = world::active();
        let seed = std::env::var("MOONVEIL_SAMPLE_SEED")
            .map(|s| s.parse().unwrap())
            .unwrap_or(693417);
        world::activate(world::Spec {
            seed,
            ..world::DEFAULT
        });
        let mut old = Vec::new();
        let mut new = Vec::new();
        let mut routes = Vec::new();
        let folder = std::env::var_os("MOONVEIL_SAMPLE_DIR");
        let mut line = |a: Vec3, step: Vec3, n: usize| {
            let mut previous = None;
            let mut wet = Vec::new();
            for i in 0..n {
                let p = a + step * i as f32;
                if !terrain::safe(p) {
                    previous = None;
                    wet.clear();
                    continue;
                }
                let s = water(p);
                assert!((s.weights.iter().sum::<f32>() - 1.).abs() < 0.000002);
                assert!(s.weights.into_iter().all(|w| w >= 0.));
                assert_eq!(s.depth, -p.y);
                let point = (rgb(sample(p)), rgb(s));
                if folder.is_some() && step.y == 0. {
                    wet.push(point);
                    if wet.len() >= 51 {
                        let window = &wet[wet.len() - 51..];
                        let sharpest = window[18..33]
                            .windows(2)
                            .map(|pair| pair[0].0.distance(pair[1].0))
                            .fold(0., f32::max);
                        let contrast = window[0].1.distance(window[50].1);
                        let score = contrast * 0.75
                            + sharpest.min(0.30)
                            + if p.y > -12. { 0.11 } else { 0. };
                        routes.push((score, p - step * 50., step));
                    }
                }
                if let Some((a0, a1)) = previous {
                    old.push(point.0.distance(a0));
                    new.push(point.1.distance(a1));
                }
                previous = Some(point);
            }
        };
        // 1 metre per sample corresponds to 100 ms at full swim speed.
        for i in -4..=4 {
            let s = 211. * i as f32;
            line(vec3(-968., -6., s), Vec3::X, 1937);
            line(vec3(s, -24., -968.), Vec3::Z, 1937);
            line(vec3(-145., -8., s * 0.18), Vec3::X, 291);
            for j in -4..=4 {
                line(vec3(s, -1., j as f32 * 208.), -Vec3::Y, 118);
            }
        }
        if let Some(dir) = folder {
            export_swim(dir.into(), routes);
        }
        let sites = sites();
        let centers: [f32; 7] = std::array::from_fn(|i| water(sites[i]).weights[i]);
        let a = water(sites[0]);
        let _ = water(sites[4]);
        assert_eq!(water(sites[0]).weights, a.weights);
        old.sort_unstable_by(f32::total_cmp);
        new.sort_unstable_by(f32::total_cmp);
        let n = new.len();
        let k = n * 99 / 100;
        eprintln!("Optics seed {seed}, {n} wet 1 m intervals. Tint RGB distance P99 {:.5} -> {:.5}, max {:.5} -> {:.5}. Chart center weights {centers:.3?}",old[k],new[k],old[n-1],new[n-1]);
        world::activate(saved);
        assert!(n > 1000);
        assert!(new[k] < old[k]);
        assert!(new[n - 1] < 0.086);
    }
}

// Sample the same field from either direction, on a teleport, or on a
// replay. Only the fixed lattice nodes are cached, never a camera history.
// A fresh neighborhood evaluates the terrain for just 16 columns. All
// intermediate frames need only the weighted sum.
pub(in crate::island) fn water(p: Vec3) -> Sample {
    let f = field();
    if f.spec.generator < 5 {
        return f.evaluate(p, f.bed(p.x, p.z));
    }
    let coord = p / STEP_M;
    let origin = coord.floor();
    thread_local! {
        static LAST:RefCell<Option<Neighborhood>>=const {RefCell::new(None)};
    }
    LAST.with(|cache| {
        let mut cache = cache.borrow_mut();
        if cache
            .as_ref()
            .is_none_or(|c| c.origin != origin || c.spec != f.spec)
        {
            *cache = Some(Neighborhood::read(&f, origin));
        }
        cache.as_ref().unwrap().blend(p, coord - origin)
    })
}
