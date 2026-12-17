use super::*;
fn site(k: usize, id: u64, x: f32, z: f32) -> Plot {
    Plot::new(id, k, vec3(x, 1., z), 0, 1)
}
fn line() -> Garden {
    let mut g = Garden::default();
    g.beds = vec![
        site(163, 1, 0., 0.),
        site(167, 2, 0., 1.33),
        site(170, 3, 0., 3.03),
        site(171, 4, 0., 4.73),
        site(152, 5, 1.59, 4.73),
    ];
    g.beds[0].wet = 0.93;
    g
}
#[test]
fn gravity_feed_requires_connected_downhill_ports_and_an_open_valve() {
    let mut wet = line();
    let mut closed = wet.clone();
    closed.beds[2].open = false;
    let mut up = wet.clone();
    up.beds[2].p.y += 0.32;
    let mut backwards = wet.clone();
    backwards.beds[1].rot = 2;
    for g in [&mut wet, &mut closed, &mut up, &mut backwards] {
        g.advance(96., 0., 12.)
    }
    assert!(wet.beds[4].wet > 0.78);
    for g in [up, backwards, closed] {
        assert!(g.beds[4].wet < 0.52);
        assert!(g.beds[0].wet > 0.9);
    }
}
#[test]
fn a_split_divides_the_last_water_without_creating_more() {
    let mut g = Garden::default();
    g.beds = vec![
        site(163, 1, 0., 0.),
        site(169, 2, 0., 1.33),
        site(171, 3, 1.7, 1.33),
        site(171, 4, -1.7, 1.33),
        site(152, 5, 1.7, 3.),
        site(152, 6, -1.7, 3.),
    ];
    g.beds[2].rot = 1;
    g.beds[3].rot = 3;
    g.beds[0].wet = 0.006;
    let mut dry = g.clone();
    dry.beds[0].wet = 0.;
    g.advance(1., 0., 12.);
    dry.advance(1., 0., 12.);
    assert!(g.beds[0].wet < 1e-5);
    let gain = g.beds[4].wet - dry.beds[4].wet;
    assert!(gain > 0.0025 && gain < 0.003);
    assert_eq!(g.beds[4].wet, g.beds[5].wet)
}
#[test]
fn morning_shade_helps_ginger_but_not_sun_crops() {
    let mut g = Garden::default();
    g.beds = vec![
        site(161, 1, 0., 0.),
        site(161, 2, 4., 0.),
        site(179, 3, 0., 0.),
        site(157, 4, 0., 4.),
        site(157, 5, 4., 4.),
        site(179, 6, 0., 4.),
    ];
    g.advance(70., 0., 12.);
    assert!(g.beds[0].health > g.beds[1].health);
    assert!(g.beds[3].growth < g.beds[4].growth);
    assert!(g.beds[0].wet > g.beds[1].wet)
}
#[test]
fn elapsed_time_and_rain_survive_a_save_with_no_repeated_harvest() {
    let mut g = line();
    let mut baseline = g.clone();
    baseline.advance(70., 0.19, 12.);
    g.advance(20.5, 0.19, 11.01);
    let mut g = Garden::load(&g.save());
    g.advance(49.5, 0.19, 12.);
    assert_eq!(baseline.beds[4].growth, g.beds[4].growth);
    g.advance(420., 0.12, 19.);
    assert_eq!(g.beds[4].growth, 1.);
    let mut s = [0; 12];
    let mut kelp = 0;
    let mut st = 0.;
    let cam = Camera::new();
    g.tend(4, cam, 1, &mut s, &mut kelp, &mut st).unwrap();
    let pack = g.food;
    assert!(pack >= 1);
    let mut r = Garden::load(&g.save());
    let _ = r.tend(4, cam, 1, &mut s, &mut kelp, &mut st);
    assert_eq!(r.food, pack);
    assert_eq!(r.beds[4].picked, 1);
    assert_eq!(r.seeds, 9);
}
#[test]
fn a_raid_resets_only_the_bitten_crop_and_closing_a_gate_blocks_a_route() {
    let mut g = Garden::default();
    for id in 1..=2 {
        let mut b = site(151, id, 3. * id as f32, 0.);
        b.growth = 1.;
        g.beds.push(b)
    }
    g.beds.push(site(177, 3, 0., 0.));
    g.sync();
    assert_eq!(g.crops.len(), 2);
    assert_eq!(g.fences.len(), 1);
    g.raid(2);
    assert_eq!(g.crops.len(), 1);
    assert_eq!(g.beds[0].growth, 1.);
    assert!(g.beds[1].growth < 0.2);
    g.beds[2].open = true;
    g.sync();
    assert!(g.fences.is_empty());
    g.beds.push(site(178, 4, 3., 0.));
    g.sync();
    assert!(g.crops.is_empty())
}
#[test]
fn crafting_conserves_supplies_and_guard_is_unique() {
    let mut g = Garden::default();
    let mut s = [0; 12];
    s[7] = 2;
    s[10] = 6;
    g.food = 2;
    for k in [185, 190, 191, 195] {
        g.beds.push(site(k, k as u64, 0., 0.))
    }
    let mut kelp = 0;
    let mut st = 0.;
    for i in 0..4 {
        g.tend(i, Camera::new(), 1, &mut s, &mut kelp, &mut st)
            .unwrap();
    }
    assert!(g.guard);
    assert_eq!(
        (s[7], s[10], g.cloth, g.leather, g.food, g.jars),
        (1, 3, 0, 0, 0, 1)
    );
    assert!(g
        .tend(2, Camera::new(), 1, &mut s, &mut kelp, &mut st)
        .is_err());
    let mut hp = 40;
    g.use_item(2, &mut hp, &mut st, &mut s[2]);
    assert_eq!((hp, st, g.jars), (65, 40., 0));
}
#[test]
fn all_stage_three_art_has_finite_indexed_geometry() {
    for k in 151..=204 {
        let mut m = Mesh::default();
        let mut b = site(k, 1, 0., 0.);
        b.growth = 1.;
        b.render(&mut m);
        assert!(
            m.idx.len() > 96 && m.idx.iter().all(|&i| (i as usize) < m.vtx.len()),
            "mesh {k}"
        );
        assert!(m.vtx.iter().all(|v| Vec3::from(v.p).is_finite()));
    }
}
