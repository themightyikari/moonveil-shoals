use super::*;

fn school(count: u32) -> Vec<ProcEntry> {
    (0..count)
        .map(|i| {
            let mut e = entry(&format!("host{i}"), Category::SystemHost, 18., 0.12);
            e.school = true;
            e
        })
        .collect()
}

#[test]
fn temperament_follows_app_identity_and_day_changes_gradually() {
    let mut w = World::new(11, 1.78, vec![], Vec3::new(4.4, -4., -3.4));
    let apps = vec![
        entry("alpha", Category::Chat, 50., 1.),
        entry("beta", Category::Core, 50., 0.),
    ];
    w.apply_snapshot(snapshot(apps.clone()));
    let temperament = w.fish[0].traits;
    assert_ne!(temperament, w.fish[1].traits);
    let mut swapped = apps;
    swapped.reverse();
    w.apply_snapshot(snapshot(swapped));
    assert_eq!(w.fish[0].traits, temperament);
    let clown = &w.fish[0];
    assert!(clown.territory(0.).0[1] < clown.territory(1.).0[1]);
    assert!(clown.pace(0.) < clown.pace(1.) && w.fish[1].pace(0.) > w.fish[1].pace(1.));
    run(&mut w, 1.);
    w.set_hour(23.);
    w.update(0.033, &mut |_| 0);
    assert!((0.96..1.).contains(&w.day));
    run(&mut w, 10.);
    assert!(w.day < 0.02);
    w.set_hour(12.);
    run(&mut w, 10.);
    assert!(w.day > 0.98);
}

#[test]
fn school_splits_around_a_visible_predator_and_rejoins_after_it_leaves() {
    let mut w = World::new(27, 1.78, vec![], Vec3::ZERO);
    let mut apps = school(25);
    apps.push(entry("defender", Category::Security, 70., 1.));
    w.apply_snapshot(snapshot(apps));
    let shark = w.fish.last_mut().unwrap();
    shark.fwd = Vec3::X;
    shark.pos = Vec3::new(-2.5, 2., -3.);
    for _ in 0..90 {
        w.sample_neighbors(1. / 60.);
    }
    let split = w.shoal.cohesion();
    assert!(split < 0.13, "cohesion during split {split}");
    let steering = w
        .fish
        .iter()
        .filter(|f| f.school)
        .map(|f| w.shoal.steer(f, w.school_goal).0)
        .collect::<Vec<_>>();
    assert!(steering.iter().any(|d| d.y > 0.6) && steering.iter().any(|d| d.y < -0.6));
    w.apply_snapshot(snapshot(school(25)));
    w.sample_neighbors(1. / 60.);
    assert!((split - w.shoal.cohesion()).abs() < 0.03);
    let mut max_cohesion = split;
    for _ in 0..1080 {
        w.sample_neighbors(1. / 60.);
        max_cohesion = max_cohesion.max(w.shoal.cohesion());
    }
    assert!(max_cohesion > 0.43 && (w.shoal.cohesion() - 0.36).abs() < 0.01);
    assert_eq!(w.neighbors.len(), 25);
    w.density = 0;
    w.sample_neighbors(1. / 60.);
    assert_eq!(w.shoal.count, 0);
    assert!(w.neighbors.is_empty());
}

#[test]
fn only_a_real_high_memory_app_can_make_a_whale_pass() {
    let mut w = World::new(13, 1.78, vec![], Vec3::ZERO);
    let mut apps = school(12);
    apps.push(entry("web", Category::Browser, 450., 0.));
    w.apply_snapshot(snapshot(apps.clone()));
    w.fish[12].pos = Vec3::new(-8., 0., -6.);
    w.fish[12].fwd = Vec3::X;
    w.sample_neighbors(1. / 30.);
    for n in 0..12 {
        w.fish[12].leg = n;
        assert_eq!(w.visit(12), None);
    }
    apps[12].mem_mb = WHALE_MB + 500.;
    w.apply_snapshot(snapshot(apps));
    w.sample_neighbors(1. / 30.);
    assert!(w.fish[12].species.giant());
    assert!((0..12).any(|n| {
        w.fish[12].leg = n;
        matches!(w.visit(12),Some((Visit::Pass,g,_)) if g.x>0.)
    }));
    assert_eq!(w.fish.len(), 13);
    w.density = 0;
    w.sample_neighbors(1. / 30.);
    assert_eq!(w.neighbors.len(), 1);
    assert_eq!(w.visit(12), None);
}

#[test]
fn habitat_visits_reach_the_actual_reef_and_do_not_consume_food() {
    let scene = crate::scene::env::build(7);
    for scale in [0.45, 0.75, 1., 1.25] {
        for (species, visit) in [
            (SpeciesId::Clown, Visit::Anemone),
            (SpeciesId::Bream, Visit::Sift),
            (SpeciesId::Grouper, Visit::Shelter),
            (SpeciesId::YellowTang, Visit::Graze),
            (SpeciesId::Idol, Visit::Clean),
        ] {
            let mut w = World::new(18, 1.78, scene.obstacles.clone(), scene.anemone);
            w.fish_scale = scale;
            w.show_lanterns(true);
            w.apply_snapshot(snapshot(vec![entry("test", Category::Office, 45., 0.9)]));
            let f = &mut w.fish[0];
            f.species = species;
            f.len = 1.;
            f.target_len = 1.;
            f.fwd = Vec3::new(-0.93, -0.29, -0.25).normalize();
            f.pos = match visit {
                Visit::Sift => Vec3::new(2.4, -4.2, -2.),
                Visit::Anemone => scene.anemone + Vec3::new(2.7, 1.4, 0.),
                _ => Vec3::new(-4., -3.4, -3.7),
            };
            let mut goal = None;
            for n in 0..16 {
                w.fish[0].leg = n;
                if let Some((v, g, _)) = w.visit(0) {
                    assert_eq!(v, visit);
                    goal = Some(g);
                    break;
                }
            }
            let g = goal.unwrap_or_else(|| panic!("missing {visit:?}"));
            if visit == Visit::Clean {
                assert!(scene
                    .obstacles
                    .iter()
                    .any(|o| o.coral && (o.pos.distance(g) - o.r).abs() < 0.64));
            }
            let f = &mut w.fish[0];
            f.visit = visit;
            f.goal = g;
            f.goal_timer = 19.;
            let mut near = 0.0_f32;
            let mut jaw = 0.0_f32;
            let mut wrasse = false;
            for _ in 0..(18 * 30) {
                w.update(1. / 30., &mut |_| 0);
                let f = &w.fish[0];
                if f.visit != visit {
                    break;
                }
                near = near.max(f.contact);
                jaw = jaw.max(f.peck());
                wrasse |= w.cleaner.is_some();
                assert!(f.pos.y > floor_height(f.pos.x, f.pos.z) - 0.03);
                assert!(f.bite.is_none());
            }
            assert!(
                near > 0.51,
                "{visit:?} failed to arrive, scale={scale}, contact={near} target={g:?} at {:?}",
                w.fish[0].pos
            );
            if visit.pecks() {
                assert!(jaw > 0.45, "{visit:?} did not trigger a jaw movement");
            }
            if visit == Visit::Clean {
                assert!(wrasse, "no wrasse at fish scale {scale}");
                assert_eq!(jaw, 0.);
            }
            assert_eq!(w.fish.len(), 1);
        }
    }
}

#[test]
fn curiosity_and_play_require_real_stimuli() {
    let mut w = World::new(23, 1.78, vec![], Vec3::ZERO);
    let fish = entry("one", Category::Dev, 30., 0.1);
    w.apply_snapshot(snapshot(vec![fish.clone(), entry("two", Category::Dev, 30., 0.1)]));
    w.fish[0].pos = Vec3::ZERO;
    w.fish[1].pos = Vec3::X * 2.;
    w.sample_neighbors(1. / 60.);
    let partner = w.fish[1].id;
    assert!((0..80).any(|n| {
        w.fish[0].leg = n;
        matches!(w.visit(0),Some((Visit::Play(id),_,_)) if id==partner)
    }));
    w.apply_snapshot(snapshot(vec![fish]));
    w.sample_neighbors(1. / 60.);
    assert!(w.visit(0).is_none());
    w.fish[0].traits.curiosity = 1.;
    w.plain_bubble(Vec3::X, 0.06);
    assert!((0..16).any(|n| {
        w.fish[0].leg = n;
        matches!(w.visit(0), Some((Visit::Investigate, _, _)))
    }));
    w.fish[0].burst = 1.;
    assert!(w.visit(0).is_none());
}

#[test]
fn a_dense_school_stays_finite_through_shape_and_density_changes() {
    let scene = crate::scene::env::build(7);
    let mut w = World::new(10, 1.78, scene.obstacles, scene.anemone);
    let mut apps = school(90);
    for i in 0..48 {
        apps.push(entry(
            &format!("app{i}"),
            if i == 0 { Category::Security } else { Category::Other },
            28. + (i % 5) as f32 * 10.,
            0.8,
        ));
    }
    w.apply_snapshot(snapshot(apps));
    for step in 0..(60 * 30) {
        if step == 360 {
            w.density = 45;
        }
        if step == 750 {
            w.density = 100;
        }
        w.update(1. / 30., &mut |_| 0);
        for f in &w.fish {
            assert!(f.pos.is_finite() && f.fwd.is_normalized() && f.roll.abs() <= 0.561 && f.speed >= 0.);
            assert!(
                f.pos.y < SURFACE_Y + 0.1 && f.pos.y > floor_height(f.pos.x, f.pos.z) - 0.4,
                "{} {:?}",
                f.info.key,
                f.pos
            );
        }
    }
    assert_eq!(w.shoal.count, 90);
    assert_eq!(w.neighbors.len(), 138);
    assert_eq!(w.fish.len(), 138);
}

#[test]
#[ignore = "release-mode CPU timing probe, run with --ignored --nocapture"]
fn profile_process_behavior() {
    use std::time::Instant;
    let scene = crate::scene::env::build(7);
    for density in [45, 100] {
        let mut apps = school(90);
        for i in 0..48 {
            let cat = match i {
                0 => Category::Security,
                1 => Category::Browser,
                2 => Category::Core,
                _ => Category::Other,
            };
            apps.push(entry(&format!("app{i}"), cat, if i == 1 { 2800. } else { 50. }, 0.5));
        }
        let mut w = World::new(29, 1.78, scene.obstacles.clone(), scene.anemone);
        w.apply_snapshot(snapshot(apps));
        w.density = density;
        w.fish_scale = 0.56;
        w.show_lanterns(true);
        let mut visits = std::collections::BTreeMap::<String, (usize, usize)>::new();
        let mut times = Vec::<f64>::new();
        let mut draw = vec![];
        for step in 0..7200 {
            let start = Instant::now();
            w.update(1. / 60., &mut |_| 0);
            w.fill_fish(&mut draw);
            if step >= 240 {
                times.push(start.elapsed().as_secs_f64() * 1e6);
            }
            for f in &w.fish {
                if !f.visible(density) || f.visit == Visit::Cruise {
                    continue;
                }
                let activity = match f.visit {
                    Visit::Play(_) => Visit::Play(0),
                    _ => f.visit,
                };
                let v = visits.entry(format!("{activity:?}")).or_default();
                v.0 += 1;
                if f.contact > 0.48 {
                    v.1 += 1
                }
            }
        }
        times.sort_by(f64::total_cmp);
        eprintln!("138 fish, {density}% visible, update + fill (us) p50 {:.1} p99 {:.1} p99.9 {:.1} | action frames (total, contact) {visits:?}",times[times.len()/2],times[times.len()*99/100],times[times.len()*999/1000]);
    }
}
