use super::*;
#[test]
fn movement_awards_active_seconds_at_different_frame_rates() {
    for hz in [20, 60, 144] {
        let dt = 1. / hz as f32;
        let mut s = Skills::default();
        for _ in 0..hz * 21 {
            s.travel(dt, dt * 10., true, true, 0., false);
            s.travel(dt, dt * 3.7, false, false, 8., false);
            s.travel(dt, dt * 0.033, false, true, 30., false); // camera drift
            s.travel(dt, 0., true, true, 0., false); // blocked
            s.travel(dt, dt * 3.7, true, false, 0., false); // walking
            s.travel(dt, 4., true, true, 0., false); // warp
        }
        assert_eq!(s.xp[CHOP], 0.);
        for i in [RUN, SWIM, DIVE] {
            assert!((s.xp[i] - 8.4).abs() < 1e-4);
            assert_eq!(rank(s.xp[i]), 1);
        }
        assert!(s.speed(10., true, 75.) > 10.);
        assert!(s.speed(3.7, false, 75.) > 3.7);
    }
}
#[test]
fn rank_and_air_progress_survive_old_and_new_saves() {
    let mut s = Skills::load(&Value::Null);
    assert_eq!(s.air, START_AIR);
    for _ in 0..7 {
        s.chop(false);
    }
    assert_eq!(s.chop_cost(), 1.);
    s.chop(false);
    assert!(s.chop_cost() < 1.);
    s.practice(DIVE, 8., false);
    s.breathe(0., 3., false);
    assert!(s.air > START_AIR);
    let mut next = Skills::load(&s.save());
    assert_eq!(s.xp, next.xp);
    assert_eq!(s.air, next.air);
    next.practice(CHOP, 100_000., true);
    assert_eq!(next.xp[CHOP], threshold(100));
    assert!(next.option(CHOP).contains("Master"));
    for i in 0..=CAP {
        assert_eq!(rank(threshold(i)), i)
    }
}
#[test]
fn pressure_brew_recovery_and_exhaustion() {
    let mut s = Skills::default();
    s.breathe(24., 8., false);
    s.breathe(24., 8., true);
    assert_eq!(s.air, START_AIR - 12.);
    s.breathe(72., 2., false);
    assert_eq!(s.air, START_AIR - 15.);
    s.breathe(50., 90., false);
    assert_eq!(s.air, 0.);
    assert_eq!(s.speed(10., false, 100.), 3.7);
    s.breathe(0., 5., false);
    assert_eq!(s.speed(10., false, 100.), 10.);
    assert_eq!(s.speed(10., true, 0.), 3.7);
    assert_eq!(s.speed(10., true, 12.), 3.7);
    assert_eq!(s.speed(10., true, 36.), 10.);
}
