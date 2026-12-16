//! Run alone. This test switches the shared geology and marine population.
//! cargo test --release clearance::checks::survey -- --ignored --nocapture --test-threads=1
use super::super::{botany, mantle, shoal, terrain};
use super::*;
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

// Follow the displacement in shore.wgsl, including radial flex on fish,
// vertical tail movement on orcas and different bob phases within a school.
fn swim(v: &Vertex, t: f32) -> Vec3 {
    if v.mat == 12. {
        let [offset, speed, height, swing] = v.motion;
        let phase = offset + t * speed;
        let a = v.aux;
        return Vec3::from(v.p)
            + vec3(
                swing * a * (0.82 * (phase * 2.25 - a * 4.2).sin() + 0.15 * (phase * 2.9).cos()),
                height * phase.sin(),
                swing * a * 0.56 * (phase * 2. - a * 4.).cos(),
            );
    }
    let [x, z, turn, size] = v.motion;
    let len = size.abs();
    let phase = len * 79. + turn * 124.;
    let [px, py, pz] = v.p;
    let (s, c) = (t * turn).sin_cos();
    let arm = vec3((px - x) * c - (pz - z) * s, 0., (px - x) * s + (pz - z) * c);
    let a = v.aux;
    let bend = len
        * (0.006 + 0.14 * a * a)
        * (t * (7. / len.sqrt()).clamp(2., 15.) + phase - a * 6.4).sin();
    let axis = if size < 0. {
        Vec3::Y
    } else {
        arm.with_y(0.001).normalize()
    };
    vec3(
        x,
        py + (t * 0.71 + phase).sin() * 0.18f32.min(len * 0.36),
        z,
    ) + arm
        + bend * axis
}

fn paths(mut test: impl FnMut(Vec3)) {
    let mut segment = |a: Vec3, b: Vec3| {
        let n = (a.distance(b) / 0.09).ceil().max(1.) as usize;
        for i in 0..=n {
            let p = a.lerp(b, i as f32 / n as f32);
            test(p);
            if p.y > 0. {
                test(p.with_y(-0.24));
            }
        }
    };
    routes(&mut segment);
    for eye in world::outer() {
        segment(eye, eye + vec3(0., -0.89, -3.9));
    }
}

fn survey_one(seed: u64) -> usize {
    world::activate(world::Spec {
        seed,
        ..world::DEFAULT
    });
    reset();
    let mut base = Mesh::default();
    botany::build(&mut base);
    part_foliage(&mut base);
    let mut fish = Mesh::default();
    shoal::build(&mut fish, &base);
    let started = Instant::now();
    resident(&base, &fish);
    let baseline = started.elapsed();
    let base_bytes = SPACE.read().unwrap().base.as_ref().unwrap().scenery.bytes();
    drop((base, fish));

    let mut addresses = BTreeSet::new();
    // Include both sides of seams crossed by survey lanes, even where
    // flora grows across the boundary from its owning tile.
    paths(|p| {
        for dx in [-10., 10.] {
            for dz in [-10., 10.] {
                addresses.insert((
                    ((p.x + dx) / 64.).floor() as i32,
                    ((p.z + dz) / 64.).floor() as i32,
                ));
            }
        }
    });
    // Also probe steep edges, open water and signed world extremes.
    for x in [-16, -5, -4, 3, 4, 15] {
        for z in [-16, -1, 0, 15] {
            addresses.insert((x, z));
        }
    }
    // Off-axis pairs include one neighbour across each chosen seam.
    addresses.extend([
        (-13, 6),
        (-12, 6),
        (8, 12),
        (8, 13),
        (11, -8),
        (12, -8),
        (-9, -12),
        (-9, -11),
    ]);
    // Include both shoulders of the Pacific banks, especially a graveyard
    // split over a tile edge. Most are far outside the original chart routes.
    for d in super::super::ruins::districts(seed).into_iter().take(4) {
        for p in [d.court, d.monument, d.street, d.road(14.).0, d.road(58.).0] {
            addresses.insert(((p.x / 64.).floor() as i32, (p.z / 64.).floor() as i32));
        }
    }
    for f in super::super::ember::fields(seed).into_iter().take(4) {
        for p in [
            f.fissure,
            f.chimney,
            f.dormant,
            f.channel(-22.),
            f.channel(23.),
        ] {
            addresses.insert(((p.x / 64.).floor() as i32, (p.z / 64.).floor() as i32));
        }
    }
    let banks = super::super::pacific::banks(seed);
    for b in banks
        .iter()
        .filter(|b| b.large)
        .take(4)
        .chain(banks.iter().filter(|b| !b.large).take(1))
    {
        for p in [b.basin, b.tower, b.lip, b.lip + b.out * 22.] {
            for delta in [
                Vec3::ZERO,
                b.out * 12.,
                -b.out * 12.,
                Vec3::Y.cross(b.out) * 16.,
                b.out.cross(Vec3::Y) * 16.,
            ] {
                let q = p + delta;
                addresses.insert(((q.x / 64.).floor() as i32, (q.z / 64.).floor() as i32));
            }
        }
    }
    let mut samples = vec![];
    let mut swimmers = 0;
    let mut jellies = 0;
    let mut mantas = 0;
    let mut orcas = 0;
    let mut dolphins = 0;
    let mut sharks = 0;
    let mut lanterns = 0;
    let mut spheres = 0;
    let mut mantle_spheres = 0;
    let mut memory = 0;
    let mut elapsed = Duration::ZERO;
    let mut parts = vec![];
    for &(i, j) in &addresses {
        let mut flora = botany::tile(i, j, true);
        super::super::discoveries::populate(&mut flora, i, j);
        let mut detail = Mesh::default();
        mantle::fill(&mut detail, i, j, &flora);
        let begin = Instant::now();
        let mut shape = build(&flora);
        shape.add_blocks(&detail.blocks);
        shape.add_soft_blocks(&detail.soft);
        // Include the same final mooring and foraging pass as the live streamer.
        botany::benthic::settle(&mut detail, &mut shape, &flora, i, j);
        super::super::tidepool::settle(&mut detail, &mut shape, &flora, i, j);
        mantle_spheres += detail.blocks.len();
        elapsed += begin.elapsed();
        memory += shape.bytes();
        publish(i, j, shape);
        // Both ray wings and orca flukes use a negative motion length.
        // Count the underlying rigs to keep their totals distinct.
        for fish in &flora.swimmers {
            use crate::fish::species::SpeciesId;
            mantas += usize::from(fish.id == SpeciesId::Manta);
            orcas += usize::from(fish.id == SpeciesId::Orca && !fish.dolphin);
            dolphins += usize::from(fish.dolphin);
            sharks += usize::from(fish.id == SpeciesId::Shark);
            lanterns += usize::from(fish.lantern);
        }
        for animal in flora
            .vtx
            .chunk_by(|a, b| a.mat == b.mat && a.motion == b.motion)
        {
            if animal[0].mat == 12. {
                jellies += 1;
            } else if animal[0].mat != 10. {
                continue;
            }
            swimmers += 1;
            // Include a tip at maximum flex even on the smallest meshes.
            let tip = animal.iter().max_by(|a, b| a.aux.total_cmp(&b.aux));
            for v in animal.iter().step_by(109).chain(tip) {
                for t in [0., 4.2, 15.99, 120.] {
                    samples.push(swim(v, t));
                }
            }
        }
        let rings = orbits(&flora);
        let mut blockers = flora.blocks;
        blockers.append(&mut flora.soft);
        blockers.append(&mut detail.blocks);
        blockers.append(&mut detail.soft);
        spheres += blockers.len();
        parts.push((i, j, rings, blockers));
    }
    let mut guards = 0;
    for (i, j, paths, _) in &parts {
        for (x, z, _, blocks) in &parts {
            if (i - x).abs() > 1 || (j - z).abs() > 1 {
                continue;
            }
            for ring in paths {
                if let Some((p, r)) = blocks.iter().find(|&&(p, r)| ring.overlaps(p, r)) {
                    if guards < 3 {
                        println!("seed {seed} envelope owner ({i},{j}) near ({x},{z}) block {p:?} radius {r} centered {:?} radial {}..{} height {}..{}",ring.center,ring.inner,ring.outer,ring.bottom,ring.top);
                    }
                    guards += 1;
                }
            }
        }
    }
    let mut scenery = 0;
    let mut ground = 0;
    for &p in &samples {
        if !clear(p, 0.01) {
            if scenery < 3 {
                println!("seed {seed} fish near scenery {p:?}");
            }
            scenery += 1;
        }
        if terrain::resolve(p, 0.03).distance_squared(p) > 1e-5 {
            if ground < 3 {
                println!("seed {seed} fish near terrain {p:?}");
            }
            ground += 1;
        }
    }
    let mut path_count = 0;
    let mut blocked = 0;
    paths(|p| {
        path_count += 1;
        if !clear(p, 0.19) {
            if blocked < 3 {
                println!("seed {seed} route blocked at {p:?}");
            }
            blocked += 1;
        }
    });
    let dives = super::super::passage::check_banks(seed);
    assert!(dives > 0, "No bank dives on seed {seed}");
    let tiles = addresses.len();
    let probes = samples.len();
    let ns = elapsed / tiles as u32;
    println!("seed {seed} tiles {tiles} spheres {spheres} mantle_spheres {mantle_spheres} swimmers {swimmers} jellies {jellies} mantas {mantas} orcas {orcas} dolphins {dolphins} sharks {sharks} lanterns {lanterns} route_samples {path_count} blocked {blocked} swimmer_samples {probes} terrain {ground} scenery {scenery} envelope_flags {guards} resident_index {baseline:?} resident_bytes {base_bytes} index_per_tile {ns:?} index_bytes {memory}");
    assert!(mantle_spheres > 0, "missing seabed growth on seed {seed}");
    for &(i, j) in &addresses {
        assert!(retire(i, j).is_some());
    }
    assert!(SPACE.read().unwrap().tiles.is_empty());
    reset();
    blocked + scenery + ground + guards
}

#[test]
#[ignore = "builds real worlds and replaces the shared active seed"]
fn survey() {
    let saved = world::active();
    let seeds = std::env::var("MOONVEIL_SAMPLE_SEED")
        .map(|s| vec![s.parse().expect("seed number")])
        .unwrap_or_else(|_| world::SEEDS.to_vec());
    let failures: usize = seeds.into_iter().map(survey_one).sum();
    world::activate(saved);
    assert_eq!(failures, 0);
}

#[test]
#[ignore = "inspect overlapping obstacles on the historical camera set in isolation"]
fn old_starts() {
    let old = world::active();
    world::activate(world::DEFAULT);
    reset();
    let mut base = Mesh::default();
    botany::build(&mut base);
    part_foliage(&mut base);
    let mut fish = Mesh::default();
    shoal::build(&mut fish, &base);
    resident(&base, &fish);
    let describe = |name: &str, m: &Mesh, p: Vec3| {
        let ball = m
            .blocks
            .iter()
            .map(|&(q, r)| (q.distance(p) - r, q, r))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let vertex = m
            .vtx
            .iter()
            .filter(|v| v.mat >= 1. && v.mat < 10. && v.mat != 7.)
            .map(|v| (Vec3::from(v.p).distance(p), v.mat, Vec3::from(v.p)))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if ball.is_some_and(|a| a.0 < 0.5) || vertex.is_some_and(|a| a.0 < 0.7) {
            println!("{name} nearest solid {ball:?} vertex {vertex:?}");
        }
    };
    let row = |s: &str, n| {
        let mut it = s.split(',').skip(n).map(|x| x.parse::<f32>().unwrap());
        vec3(it.next().unwrap(), it.next().unwrap(), it.next().unwrap())
    };
    let views = include_str!("../review/habitat.csv");
    let kelp = include_str!("../review/headings.csv");
    for id in [47, 81, 109, 118, 140] {
        let p = if id == 140 {
            row(kelp.lines().nth(120).unwrap(), 2)
        } else {
            row(views.lines().nth(id).unwrap(), 0)
        };
        println!(
            "Checking {id} {p:?} safe={} floor={}",
            terrain::safe(p),
            terrain::rock_top(p.x, p.z)
        );
        describe("resident", &base, p);
        let lo = ((p - 13.) / 64.).floor().as_ivec3();
        let hi = ((p + 13.) / 64.).floor().as_ivec3();
        for i in lo.x..=hi.x {
            for j in lo.z..=hi.z {
                let mut flora = botany::tile(i, j, true);
                super::super::discoveries::populate(&mut flora, i, j);
                let mut detail = Mesh::default();
                mantle::fill(&mut detail, i, j, &flora);
                describe("vegetation", &flora, p);
                describe("mantle", &detail, p);
                let mut tile = build(&flora);
                tile.add_blocks(&detail.blocks);
                tile.add_soft_blocks(&detail.soft);
                publish(i, j, tile);
            }
        }
        println!(
            "Camera {id} passable {} corrected by {:.4}m",
            swimmable(p, 0.17),
            p.distance(resolve(p, 0.19))
        );
        assert!(
            terrain::safe(p) && swimmable(p, 0.17),
            "An overlapping growth returned at pose {id}"
        );
        assert!(
            swimmable(resolve(p, 0.19), 0.17),
            "Unable to move from pose {id}"
        );
    }
    reset();
    world::activate(old);
}

#[test]
#[ignore = "measure solid contact in any saved sample using MOONVEIL_SAMPLE_DIR"]
fn survey_foreground() {
    let old = world::active();
    let seed = std::env::var("MOONVEIL_SAMPLE_SEED")
        .unwrap()
        .parse()
        .unwrap();
    world::activate(world::Spec {
        seed,
        ..world::DEFAULT
    });
    reset();
    let mut base = Mesh::default();
    botany::build(&mut base);
    part_foliage(&mut base);
    let mut fish = Mesh::default();
    shoal::build(&mut fish, &base);
    resident(&base, &fish);
    let describe = |name: &str, m: &Mesh, p: Vec3| {
        let ball = m
            .blocks
            .iter()
            .map(|&(q, r)| (q.distance(p) - r, q, r))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let vertex = m
            .vtx
            .iter()
            .filter(|v| v.mat >= 1. && v.mat < 10. && v.mat != 7.)
            .map(|v| {
                (
                    Vec3::from(v.p).distance(p),
                    v.mat,
                    v.motion,
                    Vec3::from(v.p),
                )
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if ball.is_some_and(|a| a.0 < 2.) || vertex.is_some_and(|a| a.0 < 3.) {
            println!("{name} nearest solid {ball:?} vertex {vertex:?}");
        }
    };

    let dir = std::path::PathBuf::from(std::env::var_os("MOONVEIL_SAMPLE_DIR").unwrap());
    let subset = std::env::var("MOONVEIL_PROBES").unwrap_or_default();
    let mut tested = 0;
    for row in std::fs::read_to_string(dir.join("Fresh100.csv"))
        .unwrap()
        .lines()
        .skip(1)
    {
        let mut f = row.split(',');
        let id = f.next().unwrap();
        if !subset.is_empty() && !subset.split(',').any(|s| s == id) {
            continue;
        }
        let mut number = || f.next().unwrap().parse::<f32>().unwrap();
        let p = vec3(number(), number(), number());
        println!("View {id} at {p:?}");
        describe("base", &base, p);
        let lo = ((p - 2.) / 64.).floor().as_ivec3();
        let hi = ((p + 2.) / 64.).floor().as_ivec3();
        for i in lo.x..=hi.x {
            for j in lo.z..=hi.z {
                let mut flora = botany::tile(i, j, true);
                super::super::discoveries::populate(&mut flora, i, j);
                let mut detail = Mesh::default();
                mantle::fill(&mut detail, i, j, &flora);
                describe("vegetation", &flora, p);
                describe("mantle", &detail, p);
                let mut tile = build(&flora);
                tile.add_blocks(&detail.blocks);
                tile.add_soft_blocks(&detail.soft);
                botany::benthic::settle(&mut detail, &mut tile, &flora, i, j);
                if let Some(soft) = tile.flexible.as_ref() {
                    for b in soft
                        .samples
                        .near(p, 0.01)
                        .filter(|b| b.p.distance(p) < b.r + 0.01)
                        .take(2)
                    {
                        println!(
                            "moving contact at {:?} radius {:.3}, separation {:.3}",
                            b.p,
                            b.r,
                            b.p.distance(p)
                        );
                    }
                }
                if let Some(v) = flora.vtx.iter().filter(|v| v.mat == 7.).min_by(|a, b| {
                    Vec3::from(a.p)
                        .distance_squared(p)
                        .total_cmp(&Vec3::from(b.p).distance_squared(p))
                }) {
                    println!(
                        "nearest blade {:?} origin {:?}, distance {:.3}",
                        v.p,
                        v.motion,
                        Vec3::from(v.p).distance(p)
                    );
                }
                publish(i, j, tile);
            }
        }
        let q = resolve(p, 0.19);
        println!("wildlife clearance {}", clear(p, 0.01));
        println!(
            "passable {}, recovery {:.3}m",
            swimmable(p, 0.17),
            q.distance(p)
        );
        assert!(q.is_finite());
        tested += 1;
    }
    assert!(tested > 0);
    reset();
    world::activate(old);
}
