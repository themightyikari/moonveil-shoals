use super::*;
use placement::{can_remove, snap_to, supported};
fn unit(k: usize, p: Vec3, rot: u8) -> Site {
    Site {
        k,
        p,
        rot,
        open: false,
    }
}
fn entry(site: Site, grounded: bool) -> Entry {
    Entry {
        site,
        grounded,
        feet: [0.; 4],
    }
}

#[test]
fn snap_step_and_rejoin_across_a_flooded_drop_in_every_direction() {
    for rot in 0..4 {
        for k in [249, 252] {
            let base = unit(248, vec3(-175.25, 2.14, 47.625), rot);
            let dir = base.side();
            let stair = unit(k, Vec3::ZERO, rot).join(dir, base).unwrap();
            let grate = unit(250, Vec3::ZERO, rot).join(dir, stair).unwrap();
            assert!((stair.p.y - base.top()).abs() < 0.001);
            assert!((stair.top() - grate.top()).abs() < 0.001);
            let list = [entry(base, true), entry(stair, false), entry(grate, false)];
            assert_eq!(supported(&list), vec![true; 3]);
            assert!(!can_remove(&list, 0));
            assert!(!can_remove(&list, 1));
            assert!(can_remove(&list, 2));
            for backwards in [false, true] {
                let (start, end) = if backwards {
                    (grate, base)
                } else {
                    (base, grate)
                };
                let mut foot = start.top();
                for i in 0..=320 {
                    let p = start.p.lerp(end.p, i as f32 / 320.);
                    let eye = p.with_y(foot + walking::EYE);
                    let y = standing(&list, eye, -8.);
                    assert!((y - foot).abs() <= 0.201, "{k} step {i}: {y}/{foot}");
                    assert!(
                        !list
                            .iter()
                            .any(|b| b.blocks(p.with_y(y + walking::EYE), walking::EYE)),
                        "{k} blocked step {i}"
                    );
                    foot = y;
                }
                assert!((foot - end.top()).abs() < 0.001);
            }
        }
    }
}
#[test]
fn cantilevers_need_a_bearing_and_cannot_hold_one_another() {
    let mut a = [entry(unit(250, Vec3::ZERO, 0), false); 5];
    for (i, b) in a.iter_mut().enumerate() {
        b.site.p.z = i as f32 * 3.2;
    }
    assert_eq!(supported(&a), vec![false; 5]);
    a[0].grounded = true;
    assert_eq!(supported(&a), vec![true, true, true, false, false]);
    a[4].grounded = true;
    assert_eq!(supported(&a), vec![true; 5]);
    assert!(can_remove(&a, 2));
    a[1].site.p.x = 3.2;
    assert_eq!(supported(&a), vec![true, false, true, true, true]);
}
#[test]
fn course_bears_a_column_and_column_bears_a_capital() {
    let f = unit(215, Vec3::ZERO, 1);
    let post = unit(214, UP * f.top(), 1);
    let cap = unit(216, UP * post.top(), 1);
    let a = [entry(f, true), entry(post, false), entry(cap, false)];
    assert!(!can_remove(&a, 0));
    assert!(!can_remove(&a, 1));
    assert!(can_remove(&a, 2));
    assert!(!f.overlaps(post));
    assert!(f.overlaps(Site {
        p: post.p - UP * 0.20,
        ..post
    }));
}
#[test]
fn arched_openings_do_not_snag_the_player_or_hide_the_next_target() {
    let eye = UP * walking::EYE;
    for k in [219, 240, 242] {
        let mut s = unit(k, Vec3::ZERO, 0);
        if k == 240 {
            assert!(s.blocks(eye, walking::EYE));
            assert!(s.trace(eye - Vec3::Z, Vec3::Z).is_some());
            s.open = true;
        }
        assert!(!s.blocks(eye, walking::EYE));
        assert!(s.trace(eye - Vec3::Z, Vec3::Z).is_none());
        assert!(s.blocks(eye + 1.23 * Vec3::X, walking::EYE));
        assert!(s.blocks(eye + UP, walking::EYE));
        assert!(s.trace(eye + UP - Vec3::Z, Vec3::Z).is_some());
    }
}
#[test]
fn measured_piles_have_swimmer_collision_but_no_phantom_solid_under_a_span() {
    let s = unit(248, UP * 1.2, 0);
    let a = Entry {
        site: s,
        feet: [2., 2., 0., 0.],
        grounded: true,
    };
    assert!(!a.blocks(Vec3::ZERO, 0.22));
    assert!(a.blocks(s.posts()[0] - UP, 0.22));
    assert!(!a.blocks(s.posts()[2] - UP, 0.22));
    assert!(!a.blocks(s.posts()[0] - UP * 2.5, 0.22));
}
#[test]
fn stair_side_socket_refuses_impossible_joins() {
    let a = unit(248, Vec3::ZERO, 0);
    let v = unit(252, Vec3::ZERO, 0);
    let c = Camera::new();
    assert!(snap_to(c, v, 2, a, Vec3::ZERO).is_none());
    let down = snap_to(c, v, 3, a, Vec3::ZERO).unwrap();
    assert!((a.top() - down.top()).abs() < 0.002);
    assert!(snap_to(c, v, 5, a, Vec3::ZERO).is_none());
}
#[test]
fn glowpot_light_tracks_rotation_and_extinguishes_below_sea_level() {
    for r in 0..4 {
        let s = unit(245, vec3(1., -4., 5.), r);
        assert_eq!(s.lamp(), Some(s.p + UP * 1.29 + s.side() * 0.17));
        assert_eq!(Site { open: true, ..s }.lamp(), None);
    }
}
#[test]
fn stacked_waterways_require_head_clearance() {
    let a = unit(248, Vec3::ZERO, 0);
    let b = unit(250, UP * 1.68, 2);
    assert!(placement::blocked_passage(a, b));
    assert!(!placement::blocked_passage(a, Site { p: UP * 2.4, ..b }));
}

#[test]
fn iron_hardware_binds_to_an_upright_and_the_flue_to_the_kiln() {
    for r in 0..4 {
        let column = unit(214, Vec3::ZERO, r);
        let p = column.p + column.side() * size(column.k).z + UP * 1.5;
        let strap = snap_to(Camera::new(), unit(235, Vec3::ZERO, 0), 0, column, p).unwrap();
        assert_eq!(strap.side(), column.side());
        assert!(!strap.overlaps(column));
        assert!(!can_remove(&[entry(column, true), entry(strap, false)], 0));
    }
    let kiln = unit(222, Vec3::ZERO, 0);
    let flue = unit(241, UP * kiln.top(), 0);
    assert!(!can_remove(&[entry(kiln, true), entry(flue, false)], 0));
}

#[test]
fn grating_join_is_bit_exact_across_preview_pitches() {
    for height in [2.0603368, 2.048368, 2.0920887, -12.416, 33.7125] {
        let base = unit(248, vec3(82.125, height, -160.375), 2);
        let stair = unit(252, Vec3::ZERO, 2).join(base.side(), base).unwrap();
        let canonical = unit(250, Vec3::ZERO, 2).join(stair.side(), stair).unwrap();
        for pitch in [-0.8f32, 0.0, 0.1, 0.3, 1.4] {
            let focus = base.p + UP * (1.82 + pitch.sin() * 3.5);
            assert_eq!(
                unit(250, focus, 2).join(stair.side(), stair),
                Some(canonical)
            );
        }
    }
}
