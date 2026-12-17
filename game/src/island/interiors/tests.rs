use super::*;
#[test]
fn complete_catalog_fits_placement_envelopes() {
    let mut failures = Vec::new();
    let mut names = std::collections::BTreeSet::new();
    for k in START..START + COUNT {
        let item = spec(k);
        assert!(names.insert(item.name));
        assert!(item.cost.iter().any(|&q| q > 0));
        assert!(!item.help.is_empty());
        let mut m = Mesh::default();
        draw(&mut m, Site { k, p: O, rot: 0 }, "The Sandpiper 12");
        assert!(!m.vtx.is_empty() && !m.idx.is_empty());
        assert_eq!(m.idx.len() % 3, 0);
        let mut max = O;
        let mut foot = f32::INFINITY;
        for vert in &m.vtx {
            let p = Vec3::from_array(vert.p);
            assert!(
                p.is_finite() && Vec3::from_array(vert.n).is_normalized(),
                "{} invalid vertex {p:?}",
                item.name
            );
            assert!(vert.col.iter().chain(&vert.motion).all(|x| x.is_finite()));
            max = max.max(p.abs());
            foot = foot.min(p.y);
        }
        if !max.cmple(item.dims + Vec3::splat(0.0001)).all()
            || foot.abs() > 0.005
            || (item.top > 0. && (item.top - max.y).abs() > 0.0001)
        {
            failures.push(format!(
                "{} {k}: footprint {max:0.4?}, spec {:?}, foot {:0.4}",
                item.name, item.dims, foot
            ));
        }
        for tri in m.idx.chunks_exact(3) {
            let p = |i: usize| Vec3::from_array(m.vtx[tri[i] as usize].p);
            if (p(1) - p(0)).cross(p(2) - p(0)).length_squared() < 1e-18 {
                failures.push(format!(
                    "{} {k} collapsed triangle at {:?}",
                    item.name,
                    p(0)
                ));
                break;
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
#[test]
fn labels_do_not_leak_between_rotated_signs() {
    for k in 420..=423 {
        let mut m = Mesh::default();
        let site = Site { k, p: O, rot: 0 };
        draw(&mut m, site, "W");
        let first = m.vtx.len();
        let pos = v(3., 2., -1.);
        let idx = m.idx.len();
        draw(
            &mut m,
            Site {
                p: pos,
                rot: 1,
                ..site
            },
            "ABCDEFGHIJKLMNO1",
        );
        assert!(m.vtx.len() > first * 2);
        assert!(m.idx[idx..].iter().all(|&i| i as usize >= first));
        let dims = spec(k).dims;
        let ink = m.vtx[first..]
            .iter()
            .filter(|vert| vert.mat == 110.)
            .collect::<Vec<_>>();
        assert!(ink.len() > 100);
        for vert in ink {
            let delta = (Vec3::from_array(vert.p) - pos).abs();
            assert!(delta.x < dims.z && delta.y < dims.y && delta.z < dims.x);
        }
        let second = m.vtx.len();
        draw(&mut m, site, "W");
        assert_eq!(m.vtx.len() - second, first);
    }
}
