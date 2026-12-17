use super::*;

#[test]
fn lots_are_stable_and_stay_within_their_boundaries() {
    for role in (0..=20).chain([24]) {
        for rich in [false, true] {
            for seed in [0, 1, 17, 512, 0x12_ef_aa, u64::MAX] {
                let parts = layout(role, rich, seed);
                assert!(!parts.is_empty());
                let again = layout(role, rich, seed);
                assert_eq!(parts.len(), again.len());
                for (a, b) in parts.iter().zip(&again) {
                    assert_eq!((a.k, a.r, a.p, &a.text), (b.k, b.r, b.p, &b.text));
                    assert!(a.r < 4 && a.p.is_finite());
                    assert!(a.text.is_ascii() && a.text.len() <= 16);
                    assert!(
                        matches!(a.k,26|39|40|42..=79|151..=162|344..=544|furnish::ENCHANT|furnish::BREW|furnish::LAPIDARY)
                    );
                    if a.k >= 344 {
                        let d = furnish::spec(a.k).dims;
                        let (w, l) = if a.r % 2 == 0 { (d.x, d.z) } else { (d.z, d.x) };
                        assert!(
                            a.p.x.abs() + w <= 4.801 && a.p.z.abs() + l <= 4.801,
                            "{role}: {a:?}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn occupied_plans_have_a_bed_stock_and_a_front_door() {
    for role in 0..16 {
        for seed in 0..12 {
            let parts = layout(role, seed % 2 == 0, seed);
            let bed = parts.iter().find(|a| a.k == 357).unwrap();
            assert_eq!(bed.r, 0);
            assert_eq!(bed.p.x, if (11..=14).contains(&role) { -BAY } else { 0. });
            assert!(parts
                .iter()
                .any(|a| a.k == WORK[role] && a.p == vec3(3.43, 0., 1.15)));
            for &k in super::super::life::equipment(role) {
                assert!(parts.iter().any(|a| a.k == k), "missing {k} in {role}");
            }
            assert!(parts
                .iter()
                .any(|a| a.p.z > 3. && a.p.x == 0. && matches!(a.k, 424..=433 | 530)));
            assert!(parts.iter().any(|a| !a.text.is_empty()));
        }
    }
}

#[test]
fn unoccupied_plans_have_their_functional_parts() {
    let garden = layout(16, false, 42);
    assert_eq!(
        garden.iter().filter(|a| matches!(a.k, 151..=162)).count(),
        16
    );
    let gate = layout(19, true, 42);
    assert!(gate.iter().any(|a| a.k == 433));
    let wall = layout(20, true, 42);
    assert!(wall.iter().any(|a| a.k == 544));
    assert!(layout(21, false, 0).is_empty());
}

// Exercise the same openings and stair heights as a walking player. Check
// the routes in both versions of each lot, including the high west chambers.
#[test]
fn routes_to_work_beds_and_upper_floors_have_headroom() {
    let eye = 1.62;
    for role in (0..=20).chain([24]) {
        for seed in 0..4 {
            let parts = layout(role, seed % 2 == 0, seed);
            let clear = |p: Vec3| {
                for a in parts.iter().filter(|a| a.k >= 344) {
                    assert!(
                        !furnish::site_blocks(a.site(), true, p + Vec3::Y * eye, eye),
                        "role {role}, seed {seed}: {a:?} obstructs {p:?}"
                    );
                }
            };
            let path = |a: Vec3, b: Vec3| {
                for j in 0..=48 {
                    clear(a.lerp(b, j as f32 / 48.))
                }
            };
            if role < 16 || role == 24 {
                let counter = vec3(0., 0., 1.15);
                let bed = parts.iter().find(|a| a.k == 357).unwrap().p;
                let foot = bed + Vec3::Z * 1.43;
                path(vec3(0., 0., 4.85), counter);
                path(counter, counter + Vec3::X * 2.17);
                path(counter, foot.with_x(0.));
                path(foot.with_x(0.), foot);
            } else if role == 19 {
                path(Vec3::Z * 4., -Vec3::Z * 4.);
            }
            for step in parts.iter().filter(|a| a.k == 544) {
                let mut y = step.p.y;
                for n in 0..=40 {
                    let s = step.site();
                    let p = s.p + s.side() * (1.2 - 0.06 * n as f32);
                    y = furnish::footing(s, p.with_y(y + eye)).expect("stair continuity");
                    clear(p.with_y(y));
                }
                assert!((y - step.p.y - STOREY).abs() < 0.01);
                let top = step.p - step.site().side() * 1.48;
                clear(top.with_y(y));
                assert!(parts.iter().any(|d| d.k >= 494
                    && d.k <= 503
                    && furnish::footing(d.site(), top.with_y(y + eye))
                        .is_some_and(|h| (h - y).abs() < 0.01)));
            }
        }
    }
}
