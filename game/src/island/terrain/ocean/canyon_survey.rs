//! Matched offshore soundings. Use a 12 m square in every streamed tile,
//! jittered independently of terrain and of any camera or review position.
use super::*;

thread_local! {
    pub(super) static BEFORE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

const SIDE: usize = 12;
const HALO: usize = 5;
const N: usize = SIDE + 2 * HALO;
const DEPTHS: [f32; 5] = [8., 20., 36., 62., 85.];
// Integer endpoints five metres from the origin, on six different axes.
const DIRECTIONS: [(isize, isize); 6] = [(5, 0), (4, 3), (3, 4), (0, 5), (-3, 4), (-4, 3)];

#[derive(Default)]
struct Survey {
    wet: usize,
    steep: [usize; 2],
    water: usize,
    pinch: [usize; 2],
}

impl Survey {
    fn count(&mut self, bed: &[[f32; 2]; N * N]) {
        for j in HALO..HALO + SIDE {
            for i in HALO..HALO + SIDE {
                let n = i + j * N;
                let p = bed[n];
                assert!(p[1] <= p[0] + 1e-5);
                if p[0] >= 0. {
                    continue;
                }
                self.wet += 1;
                for k in 0..=1 {
                    let dx = (bed[n + 1][k] - bed[n - 1][k]) * 0.5;
                    let dz = (bed[n + N][k] - bed[n - N][k]) * 0.5;
                    self.steep[k] += usize::from(dx * dx + dz * dz > 16.);
                }
                for depth in DEPTHS {
                    // Only include the same water that already existed in
                    // both versions, with at least a metre beneath the eye.
                    if p[0].max(p[1]) > -depth - 1. {
                        continue;
                    }
                    self.water += 1;
                    for k in 0..=1 {
                        let opposed = DIRECTIONS.iter().any(|&(dx, dz)| {
                            let step = dx + dz * N as isize;
                            bed[(n as isize + step) as usize][k] >= -depth
                                && bed[(n as isize - step) as usize][k] >= -depth
                        });
                        self.pinch[k] += usize::from(opposed);
                    }
                }
            }
        }
    }

    fn report(&self, label: &str) {
        eprintln!("Canyon {label}: wet {} steep_before {} steep_after {} water {} pinch_before {} pinch_after {}",
            self.wet, self.steep[0], self.steep[1], self.water, self.pinch[0], self.pinch[1]);
    }
}

#[test]
#[ignore = "native bathymetry survey of six worlds"]
fn compare_canyons() {
    let mut total = Survey::default();
    let mut tiles = 0;
    for seed in [2036, 81, 405, 1317, 507, 9597] {
        let g = Geology::new(seed, 5, 1);
        let mut stats = Survey::default();
        for j in -16..16 {
            for i in -16..16 {
                if (-4..4).contains(&i) && (-4..4).contains(&j) {
                    continue;
                }
                tiles += 1;
                let salt = key(seed, 0x43414e594f4e, i, j, 0);
                let span = (D + 1 - N as i32) as u64;
                let x = i * D + (salt % span) as i32;
                let z = j * D + ((salt >> 32) % span) as i32;
                let mut bed = [[0.; 2]; N * N];
                for (n, p) in bed.iter_mut().enumerate() {
                    let u = (x + (n % N) as i32) as f32;
                    let v = (z + (n / N) as i32) as f32;
                    // Shoals 3 used the unweathered bank and the same
                    // buttresses, without depth-dependent crest wear.
                    // Never write a baseline sample into a live-field cache.
                    BEFORE.set(true);
                    p[0] = outcrop(&g, u, v);
                    BEFORE.set(false);
                    p[1] = offshore(&g, u, v);
                }
                stats.count(&bed);
                total.count(&bed);
            }
        }
        stats.report(&format!("seed {seed}"));
    }
    eprintln!("Canyon {tiles} tiles, {} columns", tiles * SIDE * SIDE);
    total.report("all");
    assert_eq!(tiles, 6 * 960);
    assert!(total.steep[1] < total.steep[0]);
    assert!(total.pinch[1] < total.pinch[0]);
}

// Keep the held-out cameras separate from placement and from the 140
// regression views. The two builds replay the very same native track.
#[test]
#[ignore = "exports a fixed stratified random sample for offline paired review"]
fn holdout_track() {
    use crate::island::{habitat, track, weather, world};
    use std::io::Write;
    let dest = std::path::PathBuf::from(std::env::var_os("MOONVEIL_SAMPLE_DIR").unwrap());
    let spec = world::DEFAULT;
    world::activate(spec);
    let f = field();
    let g = &f.geo;
    let mut rand = Rng::new(0xe1f358d7a2b4935d);
    let mut left = [14, 14, 14, 15, 14, 15, 14];
    let mut rows = Vec::new();
    let mut bytes = b"Moonveil Swim 2 30\n".to_vec();
    let mut poses = Vec::<Vec3>::new();
    for _ in 0..200_000 {
        let x = rand.range(-1003., 1003.);
        let z = rand.range(-1003., 1003.);
        let a = if x.abs().max(z.abs()) < EDGE {
            super::super::rock_top(x, z)
        } else {
            // Evaluate the two historical triangles at this (x,z), avoiding the new cache.
            let u = x.floor();
            let v = z.floor();
            BEFORE.set(true);
            let [a, b, c, d] =
                [(u, v), (u, v + 1.), (u + 1., v + 1.), (u + 1., v)].map(|(i, j)| outcrop(g, i, j));
            BEFORE.set(false);
            let dz = z - v;
            let dx = x - u;
            if dz >= dx {
                a + (b - a) * dz + (c - b) * dx
            } else {
                a + (d - a) * dx + (c - d) * dz
            }
        };
        let b = super::super::rock_top(x, z);
        let bed = a.max(b);
        if !bed.is_finite() || bed > -3.2 {
            continue;
        }
        let height = if rand.chance(0.22) {
            rand.range(7., 29.)
        } else {
            rand.range(1.5, 6.5)
        };
        let p = vec3(x, (bed + height).min(-rand.range(1.02, 2.12)), z);
        let biome = habitat::sample(p).dominant();
        if left[biome] == 0 || poses.iter().any(|q| q.distance_squared(p) < 24. * 24.) {
            continue;
        }
        let mut cam = spec.start(0);
        cam.eye = p;
        cam.float = false;
        cam.yaw = rand.range(0., TAU);
        cam.pitch = rand.range(-27., 13.).to_radians();
        cam.t = 122.06545;
        cam.fov = 60.5;
        weather::scene(&mut cam, spec, 0, 15.88121, 119.06542);
        track::write_frame(&mut bytes, cam).unwrap();
        rows.push(format!(
            "{},{x},{},{z},{},{},{biome},{a},{b}",
            poses.len(),
            p.y,
            cam.yaw.to_degrees(),
            cam.pitch.to_degrees()
        ));
        left[biome] -= 1;
        poses.push(p);
        if poses.len() == 100 {
            break;
        }
    }
    assert_eq!(left, [0; 7]);
    std::fs::write(dest.join("Fresh100.mvisland"), bytes).unwrap();
    let mut csv = std::fs::File::create(dest.join("Fresh100.csv")).unwrap();
    writeln!(csv, "id,x,y,z,yaw_deg,pitch_deg,habitat4,bed3,bed4").unwrap();
    for row in rows {
        writeln!(csv, "{row}").unwrap();
    }
    assert_eq!(
        track::load(&dest.join("Fresh100.mvisland")).unwrap().len(),
        100
    );
}

// Grade deep shelves and the open column independently of landmark and animal locations.
#[test]
#[ignore = "exports stratified cameras for the paired deep-water review"]
fn new_ocean_sample() {
    use crate::island::{habitat, track, weather, world};
    use std::io::Write;
    let dest = std::path::PathBuf::from(std::env::var_os("MOONVEIL_SAMPLE_DIR").unwrap());
    let spec = world::Spec {
        seed: std::env::var("MOONVEIL_SAMPLE_SEED")
            .unwrap()
            .parse()
            .unwrap(),
        ..world::DEFAULT
    };
    world::activate(spec);
    let mut rand = Rng::new(world::mix(spec.seed ^ 0x9c5d00d12eb2a93a));
    let mut banks = [20; 3];
    let mut coast = [7, 7, 7, 6, 6, 0, 7];
    let mut rows = Vec::new();
    let mut bytes = b"Moonveil Swim 2 30\n".to_vec();
    let mut poses = Vec::<Vec3>::new();
    for _ in 0..180_000 {
        let x = rand.range(-994., 994.);
        let z = rand.range(-994., 994.);
        let bed = super::super::rock_top(x, z);
        if !bed.is_finite() || bed > -4. {
            continue;
        }
        let height = if rand.chance(0.28) {
            rand.range(10., 29.)
        } else {
            rand.range(2.2, 8.)
        };
        let p = vec3(x, (bed + height).min(-rand.range(1.35, 2.9)), z);
        let biome = habitat::sample(p).dominant();
        let (remaining, band) = if p.y > -36. {
            (&mut coast[biome], "upper")
        } else if height >= 10. {
            (&mut banks[2], "column")
        } else if p.y > -64. {
            (&mut banks[0], "slope")
        } else {
            (&mut banks[1], "lower")
        };
        if *remaining == 0 || poses.iter().any(|q| q.distance_squared(p) < 32. * 32.) {
            continue;
        }
        let mut cam = spec.start(0);
        cam.eye = p;
        cam.float = false;
        cam.yaw = rand.range(0., TAU);
        cam.pitch = rand.range(-27., 13.).to_radians();
        cam.t = 122.06545;
        cam.fov = 60.5;
        weather::scene(&mut cam, spec, 0, 15.88121, 119.06542);
        track::write_frame(&mut bytes, cam).unwrap();
        rows.push(format!(
            "{},{x},{},{z},{},{},{biome},{bed},{band}",
            poses.len(),
            p.y,
            cam.yaw.to_degrees(),
            cam.pitch.to_degrees()
        ));
        *remaining -= 1;
        poses.push(p);
        if poses.len() == 100 {
            break;
        }
    }
    assert_eq!(poses.len(), 100, "{coast:?} {banks:?}");
    std::fs::write(dest.join("Fresh100.mvisland"), bytes).unwrap();
    let mut csv = std::fs::File::create(dest.join("Fresh100.csv")).unwrap();
    writeln!(csv, "id,x,y,z,yaw_deg,pitch_deg,habitat,bed,band").unwrap();
    for row in rows {
        writeln!(csv, "{row}").unwrap();
    }
    assert_eq!(
        track::load(&dest.join("Fresh100.mvisland")).unwrap().len(),
        100
    );
}

#[test]
#[ignore = "exports fresh cameras by habitat and slope, before landscape placement"]
fn interior_sample() {
    use crate::island::{habitat, track, weather, world};
    use std::io::Write;
    let dest = std::path::PathBuf::from(std::env::var_os("MOONVEIL_SAMPLE_DIR").unwrap());
    let spec = world::Spec {
        seed: std::env::var("MOONVEIL_SAMPLE_SEED")
            .unwrap()
            .parse()
            .unwrap(),
        ..world::DEFAULT
    };
    world::activate(spec);
    let mut rand = Rng::new(world::mix(spec.seed ^ 0x039e6373d419f2a7));
    let mut slopes = [8; 7];
    let mut other = [4; 7];
    let mut edge = 16;
    let mut rows = Vec::new();
    let mut bytes = b"Moonveil Swim 2 30\n".to_vec();
    let mut poses = Vec::<Vec3>::new();
    for _ in 0..180_000 {
        let x = rand.range(-994., 994.);
        let z = rand.range(-994., 994.);
        let bed = super::super::rock_top(x, z);
        if !bed.is_finite() || bed > -4. {
            continue;
        }
        let interior = x.abs().max(z.abs()) < 900.;
        let n = super::super::bed_contact(x, z).1;
        let inclined = n.y < 0.92;
        let height = if interior && inclined {
            rand.range(2.4, 7.5)
        } else {
            rand.range(2.4, 14.)
        };
        let p = vec3(x, (bed + height).min(-rand.range(1.35, 2.9)), z);
        let biome = habitat::sample(p).dominant();
        let (remaining, band) = if !interior {
            (&mut edge, "edge")
        } else if inclined {
            (&mut slopes[biome], "slope")
        } else {
            (&mut other[biome], "interior")
        };
        if *remaining == 0 || poses.iter().any(|q| q.distance_squared(p) < 32. * 32.) {
            continue;
        }
        let mut cam = spec.start(0);
        cam.eye = p;
        cam.float = false;
        cam.yaw = rand.range(0., TAU);
        cam.pitch = rand.range(-27., 13.).to_radians();
        cam.t = 122.06545;
        cam.fov = 60.5;
        weather::scene(&mut cam, spec, 0, 15.88121, 119.06542);
        track::write_frame(&mut bytes, cam).unwrap();
        rows.push(format!(
            "{},{x},{},{z},{},{},{biome},{bed},{band}",
            poses.len(),
            p.y,
            cam.yaw.to_degrees(),
            cam.pitch.to_degrees()
        ));
        *remaining -= 1;
        poses.push(p);
        if poses.len() == 100 {
            break;
        }
    }
    assert_eq!(poses.len(), 100, "{slopes:?} {other:?} {edge}");
    std::fs::write(dest.join("Fresh100.mvisland"), bytes).unwrap();
    let mut csv = std::fs::File::create(dest.join("Fresh100.csv")).unwrap();
    writeln!(csv, "id,x,y,z,yaw_deg,pitch_deg,habitat,bed,band").unwrap();
    for row in rows {
        writeln!(csv, "{row}").unwrap();
    }
    assert_eq!(
        track::load(&dest.join("Fresh100.mvisland")).unwrap().len(),
        100
    );
}

// An independent view-volume check for any saved CSV of cameras. Report
// the first terrain hit separately from animals and scenery. Test only.
#[test]
#[ignore = "needs a saved Fresh100.csv and exclusive access to the terrain"]
fn lens_survey() {
    use crate::island::{terrain, world};
    let dir = std::path::PathBuf::from(std::env::var_os("MOONVEIL_SAMPLE_DIR").unwrap());
    let saved = world::active();
    world::activate(world::Spec {
        seed: std::env::var("MOONVEIL_SAMPLE_SEED")
            .unwrap()
            .parse()
            .unwrap(),
        ..world::DEFAULT
    });
    let input = std::fs::read_to_string(dir.join("Fresh100.csv")).unwrap();
    let mut csv = String::from("id,depth,ny,center,under2m,under5m,over10m\n");
    for line in input.lines().skip(1) {
        let a: Vec<_> = line.split(',').collect();
        let num = |i: usize| a[i].parse::<f32>().unwrap();
        let p = vec3(num(1), num(2), num(3));
        let (sy, cy) = num(4).to_radians().sin_cos();
        let (sp, cp) = num(5).to_radians().sin_cos();
        let f = vec3(sy * cp, sp, -cy * cp);
        let across = vec3(cy, 0., sy);
        let up = across.cross(f);
        let (floor, n) = terrain::bed_contact(p.x, p.z);
        let mut counts = [0; 3];
        let mut center = 0.;
        for x in -8..=8 {
            for y in -4..=4 {
                let ray = f + (across * x as f32 + up * y as f32) * 0.126;
                let range = (1..=80)
                    .find_map(|k| {
                        let t = k as f32 * 0.15;
                        let q = p + ray * t;
                        (q.y <= terrain::rock_top(q.x, q.z)).then_some(t)
                    })
                    .unwrap_or(12.);
                if x == 0 && y == 0 {
                    center = range
                }
                counts[0] += usize::from(range <= 2.);
                counts[1] += usize::from(range <= 5.);
                counts[2] += usize::from(range > 10.);
            }
        }
        csv.push_str(&format!(
            "{},{:.2},{:.3},{:.2},{},{},{}\n",
            a[0],
            p.y - floor.y,
            n.y,
            center,
            counts[0],
            counts[1],
            counts[2]
        ));
    }
    std::fs::write(dir.join("Lens.csv"), csv).unwrap();
    world::activate(saved)
}
