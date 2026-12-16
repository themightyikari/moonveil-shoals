//! Repeatable headless census of the actual Cove. No desktop, processes or GPU.
//! Run only this test with --ignored --nocapture so the global canopy does not
//! affect unrelated tests that intentionally simulate an empty tank.
use super::{canopy, State, World};
use crate::{
    dive::{
        Dive, ABYSS_STOPS, COURT_STOPS, EMBER_STOPS, KELP_STOPS, LAGOON_STOPS, PACIFIC_STOPS, STOPS,
    },
    scene::{Camera, Reef},
    sys::demo::Demo,
    tune::creatures::Creatures,
};
use std::collections::HashMap;

const ASPECT: f32 = 16. / 9.;
const HZ: usize = 30;
const SEED: u64 = 20261208;
const FOREST: usize = STOPS.len() + COURT_STOPS.len();
const SHELF: usize = FOREST + KELP_STOPS.len();
const LAGOON: usize = SHELF + PACIFIC_STOPS.len();
const EMBER: usize = LAGOON + LAGOON_STOPS.len();
const ABYSS: usize = EMBER + EMBER_STOPS.len();
const VIEWS: usize = ABYSS + ABYSS_STOPS.len();

fn visit(dive: &mut Dive, view: usize) {
    let (reef, local) = if view >= ABYSS {
        (Reef::Abyss, view - ABYSS)
    } else if view >= EMBER {
        (Reef::Ember, view - EMBER)
    } else if view >= LAGOON {
        (Reef::Lagoon, view - LAGOON)
    } else if view >= SHELF {
        (Reef::Pacific, view - SHELF)
    } else if view >= FOREST {
        (Reef::Kelp, view - FOREST)
    } else if view >= STOPS.len() {
        (Reef::Ruins, view - STOPS.len())
    } else {
        (Reef::Moonveil, view)
    };
    dive.select_site(reef);
    dive.jump(local);
    dive.hold();
    assert_eq!(dive.reef(), reef);
}

fn observe(world: &mut World, camera: &Camera) {
    let old: Vec<_> = world.fish.iter().map(|f| (f.id, f.pos, f.goal)).collect();
    world.observe_cove(camera);
    // Moving the camera cannot relocate fish, even on a jump across the cove.
    assert!(old
        .into_iter()
        .eq(world.fish.iter().map(|f| (f.id, f.pos, f.goal))));
}

#[derive(Default, Copy, Clone)]
struct Sight {
    projected: usize,
    clear: usize,
    school: usize,
}

// Match the projected-center, near-lens and scenery checks used for hover.
// This is conservative near solid geometry and beyond the 28 m feeding ray.
// No credit for decorative fish, rear-facing views, or off-screen centers.
fn sight(world: &World, dive: &Dive) -> Sight {
    let c = dive.camera(ASPECT);
    let mut n = Sight::default();
    for f in world
        .fish
        .iter()
        .filter(|f| f.state != State::Leaving && f.visible(world.density))
    {
        let Some((pt, depth)) = c.project(f.pos, 2560., 1440.) else {
            continue;
        };
        if depth < 0.12 || !(0.0..2560.).contains(&pt.x) || !(0.0..1440.).contains(&pt.y) {
            continue;
        }
        n.projected += 1;
        let delta = f.pos - c.pos;
        let len = f.shown_len(world.fish_scale);
        let nearest = delta - f.fwd * delta.dot(f.fwd).clamp(-0.49 * len, 0.49 * len);
        if nearest.length() < 0.23 * len + 0.27 {
            continue;
        }
        let aim = (delta.length() - 0.17 * len).max(0.85);
        if dive
            .feed_spot(delta.normalize(), aim)
            .is_some_and(|p| p.distance(c.pos) + 0.65 >= aim)
        {
            n.clear += 1;
            n.school += usize::from(f.school);
        }
    }
    n
}

#[derive(Default)]
struct Counts {
    arrival: usize,
    clear: usize,
    early: usize,
    late: usize,
    other: usize,
    projected: usize,
    school: usize,
    empty: usize,
}

#[test]
#[ignore = "full 3D census initializes the process-wide canopy"]
fn cove_census() {
    let scene = crate::scene::env::build(7);
    let mut dive = Dive::new(&scene);
    canopy::MAP.get_or_init(|| canopy::Canopy::bake(&scene, true));
    let mut world = World::new(SEED, ASPECT, scene.obstacles.clone(), scene.anemone);
    drop(scene);
    let half = std::env::var_os("COVE_HALF").is_some();
    world.fish_scale = if half { 0.51 } else { 0.48 };
    world.density = if half { 50 } else { 100 };
    world.enter_cove(&dive);
    world.show_lanterns(true);
    for k in 0..720 {
        for (i, fish) in world.lanterns.iter_mut().enumerate() {
            fish.update(k as f32 / 20., i, world.fish_scale, 0., true);
            assert!(
                dive.fish_clear(fish.center()),
                "lantern {i} at {:?}",
                fish.center()
            );
        }
    }
    let mut book = Creatures::default();
    let mut demo = Demo::new(SEED);
    let mut frame = 0;
    let mut advance = |world: &mut World, camera: &Camera, seconds: usize| {
        for _ in 0..HZ * seconds {
            observe(world, camera);
            world.set_hour(23.);
            world.apply_creatures(&mut book);
            if frame % 45 == 0 {
                world.apply_snapshot(demo.step(1.5));
            }
            // Core::tick uses 75% swim speed and two steering substeps here.
            for _ in 0..2 {
                world.update(0.75 / HZ as f32 / 2., &mut |_| 0);
            }
            frame += 1;
        }
    };
    advance(&mut world, &dive.camera(ASPECT), 5);
    let mut totals: [Counts; VIEWS] = std::array::from_fn(|_| Counts::default());
    let mut districts = [0usize; 13];
    let mut cells = HashMap::new();
    let mut occupied = 0;
    let mut peak = 0;
    let mut sampled = 0;
    let mut span = glam::Vec3::splat(f32::INFINITY);
    let mut failures = 0;
    let mut samples = 0;
    // Optional demo-only export of positions for the overhead and depth plots.
    let mut traces = std::env::var_os("COVE_TRACES")
        .map(|path| std::io::BufWriter::new(std::fs::File::create(path).unwrap()));
    for current in 0..VIEWS {
        visit(&mut dive, current);
        let camera = dive.camera(ASPECT);
        totals[current].arrival = sight(&world, &dive).clear;
        for elapsed in 1..=30 {
            advance(&mut world, &camera, 1);
            // Probe every sight line on the same simulation state. Only the
            // active camera above is ever passed into fish steering.
            for (site, count) in totals.iter_mut().enumerate() {
                visit(&mut dive, site);
                let n = sight(&world, &dive);
                if site != current {
                    count.other += n.clear;
                    continue;
                }
                count.clear += n.clear;
                if elapsed <= 5 {
                    count.early += n.clear;
                }
                if elapsed > 15 {
                    count.late += n.clear;
                }
                count.empty += usize::from(n.clear == 0);
                count.projected += n.projected;
                count.school += n.school;
            }
            assert!(world
                .fish
                .iter()
                .filter(|f| f.state == State::Leaving)
                .all(|f| dive.fish_clear(f.pos)));
            cells.clear();
            let mut low = glam::Vec3::splat(f32::INFINITY);
            let mut high = -low;
            for f in world
                .fish
                .iter()
                .filter(|f| f.state != State::Leaving && f.visible(world.density))
            {
                assert!(f.pos.is_finite() && f.fwd.is_finite() && f.speed.is_finite());
                let key = ((f.pos.x / 6.).floor() as i32, (f.pos.z / 6.).floor() as i32);
                *cells.entry(key).or_insert(0usize) += 1;
                let district = if f.pos.z < -372. {
                    12
                } else if f.pos.z < -339. {
                    11
                } else if f.pos.z < -294. {
                    10
                } else if f.pos.z < -264. {
                    9
                } else if f.pos.z < -219. {
                    8
                } else if f.pos.z < -192. {
                    7
                } else if f.pos.z < -150. {
                    6
                } else if f.pos.z < -130. {
                    5
                } else if f.pos.z < -96. {
                    4
                } else if f.pos.z < -78. {
                    3
                } else if f.pos.z < -42. {
                    2
                } else if f.pos.z < -32. {
                    1
                } else {
                    0
                };
                districts[district] += 1;
                failures += usize::from(!dive.fish_clear(f.pos));
                low = low.min(f.pos);
                high = high.max(f.pos);
                if let Some(out) = &mut traces {
                    use std::io::Write;
                    writeln!(
                        out,
                        "{samples},{},{:.2},{:.2},{:.2},{}",
                        f.id,
                        f.pos.x,
                        f.pos.y,
                        f.pos.z,
                        u8::from(f.school)
                    )
                    .unwrap();
                }
                sampled += 1;
            }
            span = span.min(high - low);
            occupied += cells.len();
            peak += cells.values().copied().max().unwrap_or_default();
            samples += 1;
        }
    }
    assert!(sampled > 0);
    eprintln!("CENSUS {samples} s at 1 Hz, density {}%. Clear counts projected centers passing the hover ray. Elsewhere is the same view while the diver is at another stop. School is a subset of clear.", world.density);
    let elsewhere = (samples - 30) as f32;
    for (site, n) in STOPS
        .iter()
        .chain(&COURT_STOPS)
        .chain(&KELP_STOPS)
        .chain(&PACIFIC_STOPS)
        .chain(&LAGOON_STOPS)
        .chain(&EMBER_STOPS)
        .chain(&ABYSS_STOPS)
        .zip(&totals)
    {
        eprintln!("CENSUS {site:14} jump={} first5={:.1} last15={:.1} clear={:.1} elsewhere={:.1} school={:.1} projected={:.1} empty={}/30", n.arrival,n.early as f32/5.,n.late as f32/15.,n.clear as f32/30.,n.other as f32/elsewhere,n.school as f32/30.,n.projected as f32/30.,n.empty);
    }
    eprintln!(
        "CENSUS mean visible processes in Cove, first crossing, Ruins, second crossing, Kelp, third crossing, Pacific, fourth crossing, Lagoon, fifth crossing, Ember, sixth crossing and Abyss: {:.1?}",
        districts.map(|count| count as f32 / samples as f32)
    );
    eprintln!("CENSUS mean fish={:.1} mean occupied 6m squares={:.1} share in densest square={:.1}% minimum XYZ span={span:.1?} water failures={failures}/{sampled}", sampled as f32/samples as f32,occupied as f32/samples as f32,100.*peak as f32/sampled as f32);
    assert_eq!(failures, 0);
    assert!(span.x > 15. && span.y > 3. && span.z > 68.);
    assert_eq!(districts.iter().sum::<usize>(), sampled);
    // Compare the original pair against its own population as before.
    // Verify that the extension and its crossing receive process fish too.
    let original = districts[..3].iter().sum::<usize>();
    assert!(districts[0] * 3 > original && districts[2] * 4 > original);
    assert!(districts[4] * 7 > districts[..5].iter().sum::<usize>());
    assert!(districts[6] * 8 > districts[..7].iter().sum::<usize>() && districts[5] > samples);
    assert!(districts[8] * 10 > districts[..9].iter().sum::<usize>() && districts[7] > samples);
    assert!(districts[10] * 11 > districts[..11].iter().sum::<usize>() && districts[9] > samples);
    assert!(districts[12] * 13 > sampled && districts[11] > samples);
    assert!(districts[1] > samples && districts[3] > samples);
    assert!(peak * 4 < sampled);
    for (i, c) in totals.iter().enumerate() {
        // Close inspections contain little open water between the diver
        // and their subject. The upward canopy shot also sees only a thin
        // slice of the fish volume. Look for crossings there.
        let detail = (STOPS.len()..STOPS.len() + 3).contains(&i)
            || i >= FOREST && matches!(i - FOREST, 1 | 2 | 5)
            || i >= SHELF && matches!(i - SHELF, 1 | 2 | 4 | 5)
            || i >= LAGOON && matches!(i - LAGOON, 1 | 2 | 4)
            || i >= EMBER && matches!(i - EMBER, 1 | 2 | 4 | 5)
            || i >= ABYSS && matches!(i - ABYSS, 1 | 2 | 4 | 5);
        if detail {
            assert!(c.clear > 0, "No process crossing at view {i}");
        } else {
            assert!(c.empty < 6, "Too many empty seconds at view {i}");
        }
    }
}
