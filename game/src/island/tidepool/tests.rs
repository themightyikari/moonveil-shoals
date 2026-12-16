use super::*;
#[test]
fn near_fish_reactions_have_a_soft_cutoff() {
    let mut a = [[0.; 4]; 3];
    let fish = [18., 8., 3., 49., 15., 0.5, 8.01];
    contacts(&mut a, Vec3::ZERO, fish.map(|x| (X * x, 0.5)).into_iter());
    assert_eq!(a.map(|p| p[0]), [0.5, 3., 8.]);
    assert!(a[2][3] < 0.01 && a[0][3] > 0.4);
    contacts(&mut a, Vec3::ZERO, std::iter::empty());
    assert_eq!(a, [[0.; 4]; 3]);
}
#[test]
fn hinged_pearls_stay_seated_and_old_beds_get_valves() {
    for has_pearl in [false, true] {
        let mut m = Mesh::default();
        let x = Mat3::from_rotation_z(0.48) * Mat3::from_rotation_y(-1.23);
        let p = vec3(-80., -18., 114.);
        let s = 0.85;
        Rig::new(&mut m, p, x, s, 385).clam(has_pearl);
        assert_eq!(m.vtx.iter().any(|v| v.mat == 74.), has_pearl);
        let mut count = 0;
        for v in m.vtx.iter().filter(|v| v.mat == 73.) {
            let q = Vec3::from(v.p);
            let arm = vec3(v.motion[0], v.motion[1], v.motion[2]);
            let tangent = ray(v.motion[3]) * (1. - v.aux * v.aux).sqrt() + Y * v.aux;
            assert!(tangent.dot(x.x_axis) > 0.9999);
            assert!((q - arm).distance(p + x * HINGE * s) < 0.00002);
            count += 1;
        }
        assert!(count > 1250);
    }
}

#[test]
fn reef_residents_fit_their_streamed_clearance() {
    for i in 0..18 {
        for k in [0, 2, 3, 4, 5, 6] {
            let mut m = Mesh::default();
            let mut rig = Rig::new(&mut m, Vec3::ZERO, Mat3::IDENTITY, 1., i as u64);
            match k {
                0 | 6 => rig.clam(k == 0),
                2 => rig.moray(i % 7),
                3 => rig.horse(i % 7),
                4 => rig.star(i % 7),
                _ => rig.snail(i % 7),
            }
            let (h, r, _) = SHAPE[k];
            assert!(m.idx.iter().all(|&v| v < m.vtx.len() as u32));
            for v in &m.vtx {
                let p = Vec3::from(v.p);
                let delta = match v.mat as usize {
                    70 => 0.028,
                    71 => 0.083,
                    77 => 0.176 * v.aux,
                    78 => 0.153 + v.aux * 0.086,
                    _ => 0.,
                };
                assert!(Vec3::from(v.n).is_normalized());
                assert!(p.distance(Y * h) + delta < r, "{k} origin {p:?}, guard {r}");
                if v.mat == 73. {
                    for j in 0..=8 {
                        let q = HINGE + Mat3::from_rotation_x(-1.075 * j as f32 / 8.) * (p - HINGE);
                        assert!(q.distance(Y * h) < r);
                    }
                }
            }
        }
    }
}

#[test]
fn independent_squid_arms_clear_the_entire_swept_corridor() {
    for seed in 0..28 {
        let mut m = Mesh::default();
        Rig::new(&mut m, Vec3::ZERO, Mat3::IDENTITY, 1., seed).squid();
        let mut phases = std::collections::BTreeSet::new();
        for v in &m.vtx {
            let p = Vec3::from(v.p);
            let w = v.aux;
            if v.mat == 76. {
                phases.insert(v.motion[3].to_bits());
            }
            let extra = if v.mat == 76. {
                vec3(0.319, 0.37, 0.105) * w * (0.43 + 0.57 * w)
            } else {
                Y * 0.138 * w
            };
            let displacement = extra + vec3(0., 0.133, 0.247);
            assert!(
                SQUID
                    .iter()
                    .any(|&(z, r)| ((p - Z * z).abs() + displacement).length() < r),
                "{seed} {p:?} {w}"
            );
        }
        assert_eq!(phases.len(), 10);
    }
}

#[test]
fn hunting_stars_stay_in_their_reserved_track_and_match_the_valve_clock() {
    for seed in 1..=64 {
        let mut m = Mesh::default();
        let f = Mat3::from_rotation_z(-0.68 + seed as f32 * 0.021)
            * Mat3::from_rotation_y(seed as f32 * 2.392);
        let clock = seed as f32;
        let mut star = Rig::new(&mut m, Vec3::ZERO, f, 1., seed);
        star.phase = -(clock + 0.5 + 0.49 * f.x_axis.y);
        star.star(seed as usize % 7);
        let v = m.vtx[0].motion;
        assert_eq!((-v[2]).floor(), clock);
        let tilt = ((-v[2]).fract() - 0.5) / 0.49;
        let dir = ray(v[0]) * (1. - tilt * tilt).sqrt() + Y * tilt;
        assert!(dir.distance(f.x_axis) < 0.0001);
        for point in &m.vtx {
            let p = Vec3::from(point.p);
            let lead = point.aux.powi(3) * point.motion[3].cos().max(0.);
            for u in [0., 1.] {
                let q = p + dir * ((0.164 + 0.028 * lead) * u - 0.026) + Y * lead * u * 0.064;
                assert!(q.distance(f.y_axis * 0.11) + 0.028 < 0.89);
            }
        }
        let yaw = f.x_axis.z.atan2(f.x_axis.x);
        let x = yaw + 8. * clock;
        let tick = (x / 8.).round();
        assert_eq!(tick, clock);
        assert!((x - 8. * tick - yaw).abs() < 0.0001);
    }
}
