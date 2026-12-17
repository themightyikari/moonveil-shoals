use super::*;
use crate::island::borough::{plans, rotate};

pub(super) fn house(role: usize, turn: u8, rich: bool) -> Home {
    let parts = plans::layout(if role == 16 { 24 } else { role }, rich, 97);
    let bed = parts
        .iter()
        .find(|b| b.k == 357)
        .expect("Each household needs a bed");
    let stock = equipment(role)
        .iter()
        .all(|&k| parts.iter().any(|part| part.k == k));
    Home {
        id: 0,
        role,
        bed: rotate(bed.p, turn),
        bed_turn: (bed.r + turn) % 4,
        face: rotate(Vec3::Z, turn),
        counter: rotate(vec3(0., 0., 1.15), turn),
        door: rotate(vec3(0., -0.16, 5.38), turn),
        stock,
        housed: true,
        street_open: true,
    }
}

#[test]
fn each_trade_has_its_workshop_bed_and_accessible_threshold() {
    for role in 0..TRADERS.len() {
        for rich in [false, true] {
            for turn in 0..4 {
                let h = house(role, turn, rich);
                assert!(h.stock, "missing equipment for {}", TRADERS[role]);
                let eye = h.door + Y * crate::island::walking::EYE;
                let day = Clock {
                    hour: 10.,
                    t: 11.,
                    ..Default::default()
                };
                assert_eq!(
                    closest(eye, std::slice::from_ref(&h), day).map(|t| t.role),
                    Some(role)
                );
                let worker = pose(&h, day);
                assert_eq!(worker.work, 1.);
                let expected = h.counter + Y.cross(h.face) * 2.17;
                assert!(worker.p.distance(expected) < 0.01);
                let night = Clock {
                    hour: 23.,
                    t: 11.,
                    ..Default::default()
                };
                assert!(closest(eye, std::slice::from_ref(&h), night).is_none());
                let sleeper = pose(&h, night);
                assert_eq!(sleeper.sleep, 1.);
                let head = sleeper.p - bed_face(&h) * 1.42;
                assert!(head.distance(h.bed + Y * 0.786 - h.face * 0.675) < 0.01);
                let disrupted = Home { housed: false, ..h };
                assert_eq!(pose(&disrupted, night).sleep, 0.);
                assert_eq!(pose(&disrupted, day).work, 0.);
            }
        }
    }
}

#[test]
fn a_resident_reaches_a_side_room_by_its_aisle() {
    let h = house(12, 0, true);
    let mut last = h.counter;
    for sec in 0..=960 {
        let hour = 22. - (960 - sec) as f32 / 3600.;
        let actor = pose(
            &h,
            Clock {
                hour,
                t: 0.,
                ..Default::default()
            },
        );
        assert!(actor.p.distance(last) < 0.025);
        assert!(actor.p.x.abs() < 0.01 || actor.p.z <= -1.72);
        last = actor.p;
    }
    assert_eq!(
        pose(
            &h,
            Clock {
                hour: 22.,
                t: 0.,
                ..Default::default()
            }
        )
        .sleep,
        1.
    );
    assert!(asleep(22.) && asleep(2.));
    assert!(!asleep(6.) && !asleep(21.));
}

#[test]
fn residents_use_real_meshes_and_move_at_the_workbench() {
    let mut c = Camera::new();
    let mut m = Mesh::default();
    for role in 0..TRADERS.len() {
        let h = house(role, 0, true);
        let mut wrist = None;
        for (hour, t) in [(10., 7.0), (10., 7.4), (10., 7.9), (10., 25.), (23., 7.)] {
            c.sky.hour = hour;
            c.t = t;
            let actor = pose(
                &h,
                Clock {
                    hour,
                    t,
                    ..Default::default()
                },
            );
            c.eye = actor.p + Y + Vec3::Z * 2.5;
            m.vtx.clear();
            m.idx.clear();
            people::draw(&mut m, c, &h, actor);
            assert!(m.vtx.len() > 1000);
            assert!(m.idx.iter().all(|&i| (i as usize) < m.vtx.len()));
            assert!(m
                .vtx
                .iter()
                .all(|v| Vec3::from(v.p).is_finite() && Vec3::from(v.n).is_finite()));
            if hour < 12. {
                let positions: Vec<_> = m
                    .vtx
                    .iter()
                    .filter(|v| v.mat == 113.)
                    .map(|v| v.p)
                    .collect();
                if let Some(prior) = wrist {
                    assert!(positions != prior);
                }
                wrist = Some(positions);
            }
        }
    }
}

#[test]
fn innkeeper_hands_follow_the_shoulder_and_remove_splayed_bind_pose() {
    let mut m = Mesh::default();
    for layer in 0..6 {
        m.vtx.clear();
        m.idx.clear();
        people::portrait(&mut m, layer, 1.);
        assert!(m.vtx.len() > 9000 && m.idx.len() > 28_000);
        assert!(m.idx.iter().all(|&i| (i as usize) < m.vtx.len()));
        // Boots extend laterally beyond the sleeve cut on some actors.
        // No vertex near a foot should be collapsed into a shoulder.
        for tri in m.idx.chunks_exact(3) {
            let y = |i: usize| m.vtx[tri[i] as usize].p[1];
            assert!(y(0).max(y(1)).max(y(2)) - y(0).min(y(1)).min(y(2)) < 0.2);
        }
        assert!(m.vtx.iter().all(|v| v.mat == 112.
            && v.motion[2] == layer as f32
            && v.motion[..2].iter().all(|c| (0.0..=1.0).contains(c))
            && v.p[0].abs() < 0.26));
    }
    let mut rig = limbs::Rig {
        action: Default::default(),
        id: 47,
        role: 6,
        origin: Vec3::ZERO,
        frame: Mat3::IDENTITY,
        height: 1.68,
        lean: Mat3::IDENTITY,
        idle: 0.,
        greeting: 0.,
        stride: 0.,
        sleep: 0.,
        work: 0.,
        stroke: 0.,
        breath: 0.,
        cloth: Vec3::ONE,
        near: true,
    };
    let resting = rig.draw(&mut m, 1.);
    rig.greeting = 1.;
    let gesture = rig.draw(&mut m, 1.);
    assert!(gesture.y > resting.y + 0.12 && gesture.z > resting.z + 0.09);
    rig.greeting = 0.;
    rig.work = 1.;
    let a = rig.draw(&mut m, -1.);
    let b = rig.draw(&mut m, 1.);
    assert!((a.x + b.x).abs() < 0.01);
    assert!(a.x < -0.12 && b.x > 0.12 && (a.y - b.y).abs() < 0.01);
}
