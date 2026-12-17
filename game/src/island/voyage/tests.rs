use super::*;

#[test]
fn loadout_round_trip_protects_valid_hulls_without_duplicating_holds() {
    let mut f = Fleet::default();
    for k in 261..=265 {
        let mut b = Boat::new(k, vec3((k - 261) as f32 * 9.2, 0., 71.47), -2.96);
        b.id = k as u64;
        b.tool = Some(34);
        b.cargo[11] = b.capacity() - 1;
        b.moor = Some(if k % 2 == 0 {
            b.p.with_y(ANCHOR)
        } else {
            b.p + vec3(3.2, 0.44, 0.)
        });
        assert!(b.valid());
        f.boats.push(b);
    }
    f.next = 265;
    f.helm = Some(264);
    let record = f.save();
    let copy = Fleet::load(&record);
    assert_eq!(copy.save(), record);
    assert_eq!(copy.boats, f.boats);
    let mut malformed = record;
    malformed["hulls"][3]["cargo"][0] = json!(u32::MAX);
    malformed["hulls"][2]["at"][1] = json!(f32::NAN.to_bits());
    let dup = malformed["hulls"][0].clone();
    malformed["hulls"].as_array_mut().unwrap().push(dup);
    let valid = Fleet::load(&malformed);
    assert_eq!(valid.helm, None);
    assert_eq!(valid.boats.len(), 3);
    assert_eq!(valid.next, 265);
    assert!(Fleet::load(&Value::Null).boats.is_empty());
}

#[test]
fn each_hull_renders_both_distances_with_finite_normals_and_live_rigging() {
    for k in 261..=265 {
        let mut c = Camera::new();
        let mut b = Boat::new(k, c.eye, -1.73);
        b.cargo[2] = b.capacity();
        b.speed = 6.;
        b.rudder = 0.9;
        let draw = |c: Camera, player| {
            let mut m = Mesh::default();
            art::paint(b, &mut m, c, player);
            assert!(m.vtx.len() > 1000);
            assert!(m.idx.iter().all(|i| (*i as usize) < m.vtx.len()));
            for v in &m.vtx {
                assert!(Vec3::from_array(v.p).is_finite());
                assert!((Vec3::from_array(v.n).length_squared() - 1.).abs() < 0.001);
            }
            m
        };
        let first = draw(c, true);
        c.t += 0.78;
        let next = draw(c, true);
        assert_ne!(first.vtx[0].p, next.vtx[0].p);
        c.eye.x += 80.;
        let remote = draw(c, false);
        assert!(remote.vtx.len() < first.vtx.len());
    }
}

#[test]
fn wind_and_displacement_change_speed_without_trapping_the_boat_in_irons() {
    let mut c = Camera::new();
    c.sky.wind = 0.85;
    for k in 261..=265 {
        let empty = Boat::new(k, Vec3::ZERO, yaw(wind(c)));
        let mut full = empty;
        full.cargo[0] = empty.capacity();
        assert!(full.draft() > empty.draft());
        let headwind = Boat::new(k, empty.p, empty.yaw + PI);
        let sail = |mut b: Boat, t: f32| {
            for _ in 0..480 {
                helm::steer(&mut b, c, 1. / 60., t, 0., false)
            }
            b.speed
        };
        assert!(sail(empty, 1.) > sail(full, 1.));
        assert!(sail(empty, -1.) < -2.);
        assert!(sail(headwind, 1.) > 2.);
        if rig(k).mast == 0. {
            assert_eq!(sail(headwind, 1.), sail(empty, 1.))
        } else {
            assert!(sail(headwind, 1.) < sail(empty, 1.) * 0.7)
        }
    }
}
