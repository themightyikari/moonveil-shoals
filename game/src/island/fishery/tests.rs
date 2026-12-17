use super::*;
#[test]
fn fishery_mesh_envelopes() {
    for k in 290..=299 {
        for t in [0., 1.55, 3.65] {
            let mut m = Mesh::default();
            model(&mut m, k, Vec3::ZERO, Vec3::Z, t);
            assert!(m.vtx.len() > 100 && m.idx.len() > 250);
            assert!(m.idx.iter().all(|&i| (i as usize) < m.vtx.len()));
            let e = size(k) + Vec3::splat(0.021);
            for v in &m.vtx {
                let p = Vec3::from(v.p);
                assert!(p.is_finite() && Vec3::from(v.n).is_normalized());
                assert!(
                    p.x.abs() <= e.x && p.z.abs() <= e.z && p.y <= e.y && p.y >= -1.15,
                    "{k} {p} bounds {e}"
                );
            }
        }
    }
}
#[test]
fn patch_recovery_is_bounded_and_never_reset_by_a_second_trap() {
    let mut bank = Bank::default();
    assert_eq!(bank.take(5., 4, 3), 3);
    assert_eq!(bank.take(8., 4, 2), 1);
    assert_eq!(bank.take(88., 4, 3), 0);
    assert_eq!(bank.take(89., 4, 3), 1);
    bank.replenish(256.);
    assert_eq!(bank.debt, 3);
    bank.replenish(1000.);
    assert_eq!(bank.debt, 0);
    assert_eq!(bank.next, 0.);
    assert_ne!(cell(vec3(-0.1, 0., 0.)), cell(Vec3::ZERO));
    assert!(feeding(6.) > feeding(0.) && feeding(18.) > feeding(12.));
}
#[test]
fn trap_progress_roundtrips_without_duplication() {
    let old = COAST.with(|s| s.replace(Coast::default()));
    let mut stock = [0; 12];
    let mut tides = [0; 2];
    let mut gear = |k| COAST.with_borrow_mut(|s| s.gear(k, Vec3::ZERO, &mut stock, &mut tides));
    gear(295).unwrap();
    advance(63.);
    load(&save());
    gear(295).unwrap();
    assert!(gear(299).is_err());
    advance(1.);
    gear(295).unwrap();
    load(&save());
    gear(295).unwrap();
    gear(299).unwrap();
    assert_eq!(tides, [0, 1]);
    assert_eq!(save()["bait"], 3);
    COAST.with(|s| s.replace(old));
}

#[test]
fn mounted_rod_tracks_the_hull_and_baited_fish_are_paid_once() {
    let old = COAST.with(|s| s.replace(Coast::default()));
    let mut cam = Camera::new();
    cam.eye = vec3(1., 4., -9.);
    let pos = vec3(-2.25, 0., 4.);
    let seat = Vec3::ZERO;
    let mut stock = [0; 12];
    let rig = || {
        bow(seat, Vec3::Z);
        COAST.with_borrow_mut(|s| {
            let anchor = s.pending.take();
            s.cast(0, pos, seat, cam, anchor).unwrap();
        });
    };
    rig();
    tick(0.27, cam);
    COAST.with_borrow_mut(|s| s.reel(&mut stock)).unwrap();
    assert_eq!(stock[6], 0);
    COAST.with_borrow_mut(|s| s.bait = 1);
    rig();
    bow(seat + Vec3::X, Vec3::Z);
    let bite = COAST.with_borrow(|s| {
        let f = s.line.unwrap();
        assert_eq!(f.bow.unwrap().seat, Vec3::X);
        assert_eq!(s.bait, 0);
        f.bite
    });
    let mut m = Mesh::default();
    tick(bite + 0.25, cam);
    draw(&mut m, cam);
    assert!(m.vtx.len() > 250);
    COAST.with_borrow_mut(|s| s.reel(&mut stock)).unwrap();
    tick(0.42, cam);
    draw(&mut m, cam);
    assert!(m
        .vtx
        .iter()
        .all(|v| Vec3::from(v.p).is_finite() && Vec3::from(v.n).is_normalized()));
    assert!(COAST.with_borrow_mut(|s| s.reel(&mut stock)).is_err());
    assert_eq!(stock[6], 2);
    rig();
    tick(18., cam);
    assert!(!active());
    assert_eq!(stock[6], 2);
    COAST.with(|s| s.replace(old));
}
