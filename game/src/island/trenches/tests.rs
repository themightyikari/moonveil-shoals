use super::super::{botany, clearance, discoveries, driftbeds, hollows, mantle, tidepool, Camera};
use super::*;

#[test]
fn arches_keep_their_openings_and_their_solid_roofs() {
    let mut link = Link::new(vec3(344., -49., -111.), vec3(471., -57., -167.), 765);
    link.build_runs();
    let count = (link.length * 3.).ceil() as usize;
    for k in 0..=count {
        let p = link.point(k as f32 / count as f32 * link.length);
        assert!(contacts(&link, p, 0.70, false).is_none());
        assert!(link.carve(p, -6.) < p.y - 2.5);
    }
    assert_eq!(link.point(link.length), link.b);
    for run in &link.runs {
        let r = &run.rings[run.rings.len() / 2];
        let lower = r.at(link.side, WIDTH / 2, 0);
        let upper = r.at(link.side, WIDTH / 2, 1);
        let center = r.profile.center;
        let contact = |p| contacts(&link, p, 0.27, false);
        assert!(contact(lower).unwrap().1.y < 0.);
        assert!(contact(upper).unwrap().1.y > 0.);
        assert!(contact(lower.lerp(upper, 0.44)).is_some());
        assert!(contact(upper + Vec3::Y * 1.4).is_none());
        assert!(contacts(&link, center, 0.27, true).is_some());
        for d in [run.start - 1., run.end + 1.] {
            assert!(contacts(&link, link.point(d), 0.27, true).is_none());
        }
    }
}

#[test]
fn legacy_and_resident_floors_do_not_change() {
    for &(x, z) in &[(500., 602.), (-910., 837.), (-662., -512.)] {
        assert_eq!(elevation(405, 10, 0, x, z, -53.), -53.);
        assert_eq!(elevation(405, 11, 0, x, z, 2.), 2.);
    }
    assert_eq!(elevation(405, 11, 0, -255., 256., -50.), -50.);
}

struct Restore(world::Spec);
impl Drop for Restore {
    fn drop(&mut self) {
        world::activate(self.0);
    }
}

#[test]
#[ignore = "activates three worlds, run in isolation"]
fn offshore_cave_passages_on_three_seeds() {
    let _restore = Restore(world::active());
    let mut last = None;
    for seed in [405, 2036, 81] {
        world::activate(world::Spec {
            seed,
            ..world::DEFAULT
        });
        let all = routes();
        let joint = all
            .iter()
            .enumerate()
            .filter(|(i, a)| {
                all[..*i].iter().any(|b| {
                    [a[0], *a.last().unwrap()]
                        .iter()
                        .any(|p| *p == b[0] || *p == *b.last().unwrap())
                })
            })
            .count();
        let windows = with_plan(current(), |n| {
            n.links.iter().filter(|b| b.runs.len() > 1).count()
        });
        let length: f32 = all
            .iter()
            .flat_map(|a| a.windows(2))
            .map(|w| w[0].distance(w[1]))
            .sum();
        eprintln!(
            "trenches seed={seed} links={} joined={joint} skylights={windows} length={length:.0}m",
            all.len()
        );
        assert!(all.len() >= 8 && joint > 0);
        assert_ne!(last, Some(all[0][0]));
        last = Some(all[0][0]);
        assert_eq!(routes(), all);
        let mut taps = 0;
        let mut cam = Camera::new();
        cam.float = false;
        cam.motion = Default::default();
        // Generator 11 saves predate the new spans. A formerly valid pose
        // inside newly placed stone must be recovered close to the original.
        let stuck = with_plan(current(), |n| {
            let b = &n.links[0];
            let rings = &b.runs[0].rings;
            let ring = &rings[rings.len() / 2];
            ring.at(b.side, WIDTH / 2, 0)
                .lerp(ring.at(b.side, WIDTH / 2, 1), 0.52)
        });
        cam.eye = stuck;
        assert!(!world::can_swim(cam, &[]));
        assert!(world::recover(&mut cam, &[]));
        assert!(world::can_swim(cam, &[]) && cam.eye.distance(stuck) < 14.);
        eprintln!(
            "trenches seed={seed} recovered old pose within {:.1}m",
            cam.eye.distance(stuck)
        );
        for (i, path) in all.iter().enumerate() {
            if i < 2 {
                eprintln!(
                    "seed={seed} link={i} {:?} to {:?}",
                    path[0],
                    path.last().unwrap()
                );
            }
            for p in path
                .windows(2)
                .flat_map(|w| (0..5).map(|k| w[0].lerp(w[1], k as f32 / 5.)))
                .chain(path.last().copied())
            {
                taps += 1;
                cam.eye = p;
                assert!(
                    world::can_swim(cam, &[]) && terrain::chamber_clear(p, 0.44),
                    "seed={seed} link={i} blocked at {p:?} -> {:?}",
                    terrain::resolve(p, 0.44)
                );
            }
        }
        eprintln!("trenches seed={seed} checked {taps} positions");
    }
}

// Include adjacent cells around both mouths. An obstacle owned by a
// different tile still participates in collision as we cross a border.
#[test]
#[ignore = "builds detailed scenery in three worlds, run in isolation"]
fn offshore_decorated_route() {
    let _restore = Restore(world::active());
    for seed in [405, 2036, 81] {
        world::activate(world::Spec {
            seed,
            ..world::DEFAULT
        });
        let all = routes();
        let path = &all[0];
        let mut cells = std::collections::BTreeSet::new();
        for p in path {
            for x in [-8., 8.] {
                for z in [-8., 8.] {
                    cells.insert((
                        ((p.x + x) / 64.).floor() as i32,
                        ((p.z + z) / 64.).floor() as i32,
                    ));
                }
            }
        }
        let mut triangles = 0;
        let mut distant = 0;
        for &(i, j) in &cells {
            let mut flora = botany::tile(i, j, true);
            discoveries::populate(&mut flora, i, j);
            hollows::populate(&mut flora, i, j, seed);
            driftbeds::populate(&mut flora, i, j, seed);
            let mut shape = clearance::build(&flora);
            let mut colonies = Mesh::default();
            mantle::fill(&mut colonies, i, j, &flora);
            shape.add_blocks(&colonies.blocks);
            shape.add_soft_blocks(&colonies.soft);
            hollows::foragers(&mut shape, &flora);
            botany::benthic::settle(&mut colonies, &mut shape, &flora, i, j);
            tidepool::settle(&mut colonies, &mut shape, &flora, i, j);
            let mut roof = Mesh::default();
            let blocks = dress(&mut roof, i, j);
            shape.add_blocks(&blocks);
            assert!(roof
                .vtx
                .iter()
                .all(|v| Vec3::from(v.p).is_finite() && Vec3::from(v.n).is_finite()));
            assert!(roof.idx.iter().all(|&v| (v as usize) < roof.vtx.len()));
            triangles += roof.idx.len() / 3;
            let mut far = Mesh::default();
            horizon(&mut far, i, j);
            distant += far.idx.len() / 3;
            // The low-poly shell retains actual samples from the close-up
            // mesh in precisely the same tile and coordinate system.
            let points: std::collections::HashSet<_> = roof
                .vtx
                .iter()
                .filter(|v| v.mat == 1.)
                .map(|v| v.p.map(f32::to_bits))
                .collect();
            assert!(far
                .vtx
                .iter()
                .all(|v| points.contains(&v.p.map(f32::to_bits))));
            for p in path
                .windows(2)
                .flat_map(|w| (0..=4).map(|k| w[0].lerp(w[1], k as f32 / 4.)))
            {
                assert!(
                    shape.passable(p, 0.27),
                    "seed={seed} tile={i},{j} obstruction {p:?}"
                );
            }
        }
        assert!(distant > 0 && distant < triangles);
        eprintln!(
            "decorated crossing seed={seed} tested {} owners, {triangles} detailed, {distant} horizon triangles",
            cells.len()
        );
    }
}
