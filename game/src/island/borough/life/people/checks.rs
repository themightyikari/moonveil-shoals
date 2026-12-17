use super::super::tests::house;
use super::*;

fn sample(role: usize, distance: f32, set: impl FnOnce(&mut Pose)) -> Mesh {
    let home = house(role, 0, false);
    let mut actor = Pose {
        face: Vec3::Z,
        phase: 11.,
        ..Default::default()
    };
    set(&mut actor);
    let mut c = Camera::new();
    c.sky.hour = 10.;
    c.eye = actor.p + Y + Vec3::Z * distance;
    let mut m = Mesh::default();
    draw(&mut m, c, &home, actor);
    assert!(m.idx.iter().all(|&i| (i as usize) < m.vtx.len()));
    assert!(m
        .vtx
        .iter()
        .all(|v| Vec3::from(v.p).is_finite() && Vec3::from(v.n).is_finite()));
    m
}

fn sole(m: &Mesh, side: f32) -> (usize, Vec3) {
    let (i, v) = m
        .vtx
        .iter()
        .enumerate()
        .filter(|(_, v)| v.p[0] * side > 0.01)
        .min_by(|(_, a), (_, b)| a.p[1].total_cmp(&b.p[1]))
        .unwrap();
    (i, Vec3::from(v.p))
}

#[test]
fn legacy_stalls_keep_both_feet_fixed_while_the_merchant_greets_a_customer() {
    for role in 0..6 {
        let at = |x| {
            let mut m = Mesh::default();
            let mut c = Camera::new();
            c.sky.hour = 23.;
            c.t = 2.;
            c.eye = vec3(x, 1.6, 1.1);
            legacy_merchant(&mut m, c, role, Vec3::ZERO, Vec3::Z);
            m
        };
        let a = at(-0.85);
        let b = at(0.85);
        for s in [-1., 1.] {
            let (i, foot) = sole(&a, s);
            assert!(foot.distance(Vec3::from(b.vtx[i].p)) < 0.001);
        }
        assert!(a
            .vtx
            .iter()
            .zip(&b.vtx)
            .any(|(a, b)| { a.mat == 113. && Vec3::from(a.p).distance(Vec3::from(b.p)) > 0.058 }));
        assert!(a.vtx.iter().any(|v| v.mat == 110. && v.p[1] > 1.65));
    }
}

#[test]
fn sleeping_residents_lie_on_the_mattress_in_all_bed_orientations() {
    for role in 0..6 {
        for turn in 0..4 {
            let h = house(role, turn, false);
            let mut c = Camera::new();
            c.sky.hour = 23.;
            c.eye = h.bed + Y * 2. + h.face * 3.;
            let actor = pose(
                &h,
                Clock {
                    hour: 23.,
                    t: 11.,
                    ..Default::default()
                },
            );
            let mut m = Mesh::default();
            draw(&mut m, c, &h, actor);
            let mut top = f32::NEG_INFINITY;
            for v in m.vtx.iter().filter(|v| v.mat == 112.) {
                let d = Vec3::from(v.p) - h.bed;
                assert!((0.68..1.29).contains(&d.y));
                assert!(d.dot(h.face).abs() < 1.08);
                top = top.max(d.y);
            }
            assert!(top > 0.84 && m.vtx.iter().all(|v| v.mat != 110.));
        }
    }
}

#[test]
fn all_residents_plant_one_boot_and_swing_the_opposite_arm_at_both_lods() {
    for role in 0..TRADERS.len() {
        let h = STYLE[LOOK[role]].1;
        let period = gait::period(h);
        for distance in [3., 28.] {
            // Keep the clock frozen. The changing path distance alone must
            // animate feet and arms, even on the small distant models.
            let at = |phase: f32| {
                sample(role, distance, |a| {
                    a.walk = 1.;
                    a.stride = phase * period;
                    a.p = Vec3::Z * a.stride;
                })
            };
            for (side, phase) in [(1., 0.), (-1., 0.5)] {
                let first = at(phase + 0.12);
                let mid = at(phase + 0.28);
                let (i, boot) = sole(&first, side);
                assert!(boot.y.abs() < 0.001, "{role} at {distance} m");
                assert!(Vec3::from(mid.vtx[i].p).distance(boot) < 0.001);
                assert!(sole(&mid, -side).1.y > 0.08, "{role} at {distance} m");
            }
            let wrist = |phase| {
                let m = at(phase);
                let mut sum = 0.;
                let mut count = 0;
                for v in &m.vtx {
                    if v.mat == 113. && v.p[1] < h * 0.58 && v.p[0] > 0.12 {
                        sum += v.p[2] - period * phase;
                        count += 1;
                    }
                }
                assert!(count > 0);
                sum / count as f32
            };
            assert!(wrist(0.53) > wrist(0.03) + 0.13, "{role} at {distance} m");
        }
    }
}

#[test]
fn turning_at_a_counter_alternates_the_pivot_foot() {
    for distance in [3., 28.] {
        let at = |fraction: f32| {
            sample(2, distance, |a| {
                a.face = Mat3::from_rotation_y(fraction * std::f32::consts::FRAC_PI_2) * Vec3::Z;
            })
        };
        let start = at(0.);
        let first = at(0.25);
        let second = at(0.75);
        let end = at(1.);
        for (side, planted, turning) in [(1., &start, &first), (-1., &end, &second)] {
            let shoe = sole(&start, side).0;
            let other = sole(&start, -side).0;
            assert!(
                Vec3::from(planted.vtx[shoe].p).distance(Vec3::from(turning.vtx[shoe].p)) < 0.002
            );
            assert!(turning.vtx[other].p[1] > 0.04);
        }
    }
}

#[test]
fn hammer_hits_the_billet_before_sparks_and_clears_it_on_the_next_lift() {
    let at = |t| {
        sample(2, 4., |a| {
            a.work_t = t;
            a.work = 1.;
        })
    };
    let contact = vec3(0.112, station::ANVIL + 0.042, 0.633);
    let strikes = |m: &Mesh| {
        m.vtx
            .iter()
            .any(|v| v.mat == 106. && Vec3::from(v.p).distance(contact) < 0.003)
    };
    let sparks = |m: &Mesh| m.vtx.iter().any(|v| v.mat == 110. && v.col[0] > 3.45);
    let high = at(0.63);
    assert!(high.vtx.iter().any(|v| v.mat == 106. && v.p[1] > 1.84));
    assert!(!strikes(&high) && !sparks(&high));
    assert!(strikes(&at(0.88)));
    assert!(sparks(&at(0.95)));
    assert!(!sparks(&at(1.45)));
}

fn loaf_bounds(m: &Mesh, baked: bool) -> Option<(Vec3, Vec3)> {
    let ratio = if baked { 0.74 / 0.318 } else { 0.93 / 0.78 };
    let mut low = Vec3::splat(f32::INFINITY);
    let mut high = -low;
    for v in &m.vtx {
        if v.mat == 113. && (v.col[0] / v.col[1] - ratio).abs() < 0.00001 {
            low = low.min(Vec3::from(v.p));
            high = high.max(Vec3::from(v.p));
        }
    }
    low.is_finite().then_some((low, high))
}

#[test]
fn dough_compresses_enters_the_oven_and_returns_as_a_browned_loaf() {
    for distance in [3., 28.] {
        let at = |time, baked| {
            let m = sample(6, distance, |a| {
                a.work_t = time;
                a.work = 1.;
            });
            loaf_bounds(&m, baked).unwrap()
        };
        let pressed = at(1.5, false);
        let folded = at(2., false);
        assert!(pressed.1.y + 0.035 < folded.1.y);
        assert!(at(6.2, true).0.z > station::MOUTH);
        let finished = at(8.3, true);
        assert!(finished.1.z < station::MOUTH && finished.0.y > station::BOARD + 0.15);
        let both = at(17.79, true);
        assert!(both.0.x < -0.3 && both.1.x > 0.3);
    }
}

#[test]
fn only_one_party_holds_each_item_and_the_handoff_is_continuous() {
    for role in 0..6 {
        let pair = |time: f32| {
            [true, false].map(|buying| {
                sample(if buying { role } else { 6 }, 3., |a| {
                    a.trade = 1.;
                    a.trade_bread = true;
                    a.trade_t = time;
                    a.buying = buying;
                    if !buying {
                        a.p = Vec3::Z * market::REACH;
                        a.face = -Vec3::Z;
                    }
                })
            })
        };
        let centres = |time| {
            let [buyer, seller] = pair(time);
            let coin = |m: &Mesh| {
                let mut low = Vec3::splat(f32::INFINITY);
                let mut high = -low;
                for v in m.vtx.iter().filter(|v| v.mat == 106. && v.col[0] > 1.2) {
                    low = low.min(Vec3::from(v.p));
                    high = high.max(Vec3::from(v.p));
                }
                low.is_finite().then_some((high + low) * 0.5)
            };
            let (a, b) = (coin(&buyer), coin(&seller));
            assert_ne!(a.is_some(), b.is_some());
            assert_eq!(a.is_some(), time < 1.65);
            let (c, d) = (loaf_bounds(&buyer, true), loaf_bounds(&seller, true));
            assert_ne!(c.is_some(), d.is_some());
            assert_eq!(c.is_some(), time >= market::HANDOFF);
            let (min, max) = c.or(d).unwrap();
            (a.or(b).unwrap(), (min + max) * 0.5)
        };
        assert!(centres(1.64).0.distance(centres(1.66).0) < 0.012);
        assert!(
            centres(market::HANDOFF - 0.01)
                .1
                .distance(centres(market::HANDOFF + 0.01).1)
                < 0.012
        );
    }
}

#[test]
fn distant_residents_keep_their_headwear_shoulders_and_pose_space() {
    for (role, &layer) in LOOK.iter().enumerate() {
        let bounds = |m: &Mesh| {
            let mut lo = Vec3::splat(f32::INFINITY);
            let mut hi = -lo;
            for v in &m.vtx {
                lo = lo.min(Vec3::from(v.p));
                hi = hi.max(Vec3::from(v.p));
            }
            (lo, hi)
        };
        let near = body(layer, true);
        let far = body(layer, false);
        assert!(far.vtx.len() <= 1024 && far.idx.len() < near.idx.len() / 3);
        for b in [near, far] {
            if layer == 4 {
                // The braid falls beside a flat vest. No raised roll
                // should extend beyond it above the sleeve opening.
                assert!(b
                    .vtx
                    .iter()
                    .filter(|v| v.p[1] > 0.765)
                    .all(|v| (v.p[0] - 0.005).abs() < 0.150));
            }
            assert!(b
                .vtx
                .iter()
                .all(|v| v.p[2].abs() < 0.19 && v.p[0].abs() < 0.26));
        }
        let (lo, hi) = bounds(near);
        let (low, high) = bounds(far);
        assert!(
            lo.distance(low) < 0.015 && hi.distance(high) < 0.015,
            "{role}"
        );
        for detailed in [true, false] {
            let gear = fittings(role, detailed);
            assert!(!gear.vtx.is_empty());
            assert!(gear.idx.iter().all(|&i| (i as usize) < gear.vtx.len()));
            assert!(gear.vtx.iter().all(|v| Vec3::from(v.n).is_normalized()));
        }
        let (lo, hi) = bounds(fittings(role, true));
        let (low, high) = bounds(fittings(role, false));
        assert!(
            lo.distance(low) < 0.02 && hi.distance(high) < 0.02,
            "{role}"
        );
    }
}

#[test]
fn elf_beard_clears_the_lips_and_moves_with_the_chin() {
    for role in [5, 13, 15] {
        for detailed in [true, false] {
            let face = body(LOOK[role], detailed);
            let beard = fittings(role, detailed);
            // The lips sit above the projecting chin, slightly right of
            // the boot centre. Leave the skin visible around the mouth.
            let chin = vec3(0.0104, 0.855, 0.054);
            let mut left = f32::INFINITY;
            let mut right = -left;
            for v in &beard.vtx {
                let p = Vec3::from(v.p);
                left = left.min(p.x);
                right = right.max(p.x);
                if (p.x - chin.x).abs() < 0.016 && p.z > 0.050 {
                    assert!(p.y < 0.873, "covered lip for {role}");
                }
            }
            assert!(((left + right) * 0.5 - chin.x).abs() < 0.002);
            let closest = |m: &Mesh| {
                m.vtx
                    .iter()
                    .enumerate()
                    .min_by(|(_, a), (_, b)| {
                        Vec3::from(a.p)
                            .distance_squared(chin)
                            .total_cmp(&Vec3::from(b.p).distance_squared(chin))
                    })
                    .unwrap()
                    .0
            };
            let jaw = closest(face);
            let root = closest(beard);
            let [a, b] = [Vec3::from(face.vtx[jaw].p), Vec3::from(beard.vtx[root].p)];
            assert!(a.distance(b) < 0.012);
            let mut c = Camera::new();
            let h = house(role, 0, false);
            for (turn, sleep) in [(-1., 0.), (1., 0.), (0., 1.)] {
                let actor = Pose {
                    face: Vec3::Z,
                    phase: 1.6,
                    sleep,
                    ..Default::default()
                };
                c.eye = vec3(turn * 1.4, 1.6, if detailed { 0.65 } else { 18. });
                let mut m = Mesh::default();
                draw(&mut m, c, &h, actor);
                let gap =
                    Vec3::from(m.vtx[jaw].p).distance(Vec3::from(m.vtx[face.vtx.len() + root].p));
                let expected = a.distance(b) * STYLE[LOOK[role]].1;
                assert!(gap <= expected + 0.0005);
                if sleep == 0. {
                    assert!((gap - expected).abs() < 0.0005);
                }
            }
        }
    }
}
