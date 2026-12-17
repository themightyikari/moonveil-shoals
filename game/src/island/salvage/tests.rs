use super::*;

fn model(p: Vec3) -> Site {
    Site {
        id: WALKER | 19,
        p,
        size: 0.67,
        kind: Kind::Walker {
            up: Y,
            side: Vec3::X,
            species: 2,
        },
        body: 80..115,
        food: 345..362,
    }
}
#[test]
fn removing_swimmer_proxies_preserves_both_harvest_spans() {
    let mut s = model(Vec3::ZERO);
    let mut map = vec![u32::MAX; 362];
    for i in 80..115 {
        map[i] = (i - 80) as u32;
    }
    for i in 345..362 {
        map[i] = (i - 345 + 35) as u32;
    }
    s.remap_swimmers(&map);
    assert_eq!(s.body, 0..35);
    assert_eq!(s.food, 35..52);
    s.shift(153);
    assert_eq!(s.body, 153..188);
    assert_eq!(s.food, 188..205);
}
#[test]
fn world_keys_survive_lod_and_stream_offsets() {
    let p = vec3(214.55, -9.1, -63.97);
    let mut s = model(p);
    s.shift(162);
    assert_eq!(s.body, 242..277);
    assert_eq!(s.food, 507..524);
    assert_eq!(s.p, p);
    assert_eq!(s.id, WALKER | 19);
    let mut mesh = Mesh::default();
    mesh.v(p, Y, Y, 13., 0.);
    crab(&mut mesh, p, Mat3::IDENTITY, 0.53, 1, 0);
    let id = mesh.harvest[0].id;
    assert_eq!(id, key(p, WALKER));
    assert_ne!(id, key(p, TESTA));
    assert_ne!(id, key(p + Y * 0.1, WALKER));
    assert_eq!(id & WALKER, WALKER);
}
#[test]
fn reloading_a_prior_save_rechecks_terrain_without_retiring_it() {
    let mut b = Book::default();
    let s = model(vec3(0., -6., 3.));
    let old = s.id;
    b.tiles.insert(
        11,
        Tile {
            fine: true,
            reef: false,
            sites: vec![s],
            hidden: Default::default(),
        },
    );
    b.tiles.insert(7, Tile::default());
    b.harvest(11, old, None);
    b.decode(&b.encode());
    assert!(!b.intact(old));
    b.dirty.clear();
    b.decode(&Value::Null);
    assert!(b.dirty.contains(&11));
    assert!(b.tiles[&11].fine);
    assert!(b.intact(old));
}
#[test]
fn save_retains_uncollected_items_wounds_and_spent_sites_separately() {
    let mut b = Book::default();
    b.harvest(
        12,
        FROND | 31,
        Some(Drop {
            p: vec3(0.83, -38.4, 88.7),
            kelp: 3,
            shell: 0,
            meat: 0,
            age: 0.,
        }),
    );
    b.harvest(12, TESTA | 47, None);
    b.wounds.insert(WALKER | 73, 1);
    let data = b.encode();
    let mut other = Book::default();
    other.decode(&data);
    assert_eq!(other.wounds[&(WALKER | 73)], 1);
    assert_eq!(other.ledger[&(FROND | 31)].unwrap().kelp, 3);
    assert!(other.ledger[&(TESTA | 47)].is_none());
    assert_eq!(other.encode(), data);
    other.harvest(12, FROND | 31, None);
    other.decode(&other.encode());
    assert!(!other.intact(FROND | 31));
    assert!(other.ledger[&(FROND | 31)].is_none());
}
#[test]
fn both_pickups_and_warning_have_finite_geometry() {
    let c = Camera::new();
    for kelp in [0, 2] {
        let mut m = Mesh::default();
        let p = vec3(12., -6., -17.);
        art::parcel(
            &mut m,
            c,
            Drop {
                p,
                kelp,
                shell: 1,
                meat: 1,
                age: 0.16,
            },
            WALKER | 63,
        );
        art::warning(&mut m, p, Vec3::X, Y, 0.65, 0.6, p + Vec3::Z);
        assert!(m.vtx.len() > 300);
        assert_eq!(m.idx.len() % 3, 0);
        assert!(m.idx.iter().all(|i| (*i as usize) < m.vtx.len()));
        for tri in m.idx.chunks_exact(3) {
            assert!(tri
                .iter()
                .all(|&i| m.vtx[i as usize].mat == m.vtx[tri[0] as usize].mat));
        }
        for v in &m.vtx {
            assert!(Vec3::from(v.p).distance(p) < 1.);
            assert!(Vec3::from(v.col).is_finite());
            assert!(Vec3::from(v.n).is_normalized());
        }
    }
}

#[test]
fn old_world_spent_sites_restart_but_keep_existing_parcels() {
    let frond = FROND | 57;
    let dead = WALKER | 42;
    let shell = TESTA | 51;
    let old = json!({"version":1,"harvest":[[frond,[0.,-12.,-1.,2,0,0]],[dead],[shell]],"wounds":[[dead,1]]});
    let mut book = Book::default();
    book.decode(&old);
    assert_eq!(book.elapsed.len(), 2);
    assert_eq!(book.ledger[&frond].unwrap().kelp, 2);
    assert!(book.wounds.is_empty());
    let c = Camera::new();
    book.renew(30., c);
    let v2 = book.encode();
    book.decode(&v2);
    assert_eq!(book.elapsed[&frond], 30.);
    assert_eq!(book.encode(), v2);
    book.renew(151., c);
    assert!(book.intact(frond));
    assert!(!book.ledger.contains_key(&frond));
    assert!(!book.intact(dead));
    book.renew(150., c);
    assert!(book.intact(dead));
    assert!(!book.intact(shell));
    assert!(book.elapsed.is_empty());
}

#[test]
fn a_defeated_animal_waits_for_a_quiet_burrow_and_returns_once() {
    let p = vec3(23., -17., -8.);
    let mut c = Camera::new();
    let s = model(p);
    let id = s.id;
    let mut b = Book::default();
    b.tiles.insert(
        9,
        Tile {
            fine: true,
            sites: vec![s],
            ..Default::default()
        },
    );
    c.look(p + Vec3::Z, p);
    b.wounds.insert(id, 2);
    b.harvest(
        9,
        id,
        Some(Drop {
            p,
            kelp: 0,
            shell: 1,
            meat: 1,
            age: 0.,
        }),
    );
    b.dirty.clear();
    b.renew(301., c);
    assert!(!b.intact(id));
    assert!(b.ledger[&id].is_some());
    assert!(b.dirty.is_empty());
    b.decode(&b.encode());
    c.look(p + Vec3::Z * 11., p);
    b.renew(5., c);
    assert!(!b.intact(id));
    c.look(p + Vec3::Z * 11., p + Vec3::Z * 20.);
    b.dirty.clear();
    b.renew(1., c);
    assert!(b.intact(id));
    assert!(b.wounds.is_empty());
    assert!(b.ledger.is_empty());
    assert_eq!(b.dirty, BTreeSet::from([9]));
    b.dirty.clear();
    b.renew(500., c);
    assert!(b.dirty.is_empty());
}

#[test]
fn visible_young_plant_can_be_recut_even_while_watching() {
    let p = vec3(23., -17., -8.);
    let mut c = Camera::new();
    let id = FROND | 23;
    let mut b = Book::default();
    let stem = Site {
        id,
        p,
        kind: Kind::Kelp {
            guide: [p + Y * 5., p + Y * 10.],
        },
        size: 1.,
        body: 0..55,
        food: 0..0,
    };
    b.tiles.insert(
        9,
        Tile {
            fine: true,
            sites: vec![stem],
            ..Default::default()
        },
    );
    c.look(p + Vec3::Z * 4. + Y * 6., p + Y * 5.);
    b.harvest(
        9,
        id,
        Some(Drop {
            p,
            kelp: 3,
            shell: 0,
            meat: 0,
            age: 0.,
        }),
    );
    let saved = b.encode();
    b.renew(0., c);
    b.renew(-1., c);
    b.renew(f32::NAN, c);
    assert_eq!(b.encode(), saved);
    b.renew(renewal::delay(id) - 1., c);
    assert!(!b.intact(id));
    b.renew(1., c);
    assert!(b.intact(id));
    assert!(b.ready_to_cut(id));
    assert!(b.ledger[&id].is_none());
    b.decode(&b.encode());
    assert!(b.intact(id));
    b.harvest(
        9,
        id,
        Some(Drop {
            p,
            kelp: 1,
            shell: 0,
            meat: 0,
            age: 0.,
        }),
    );
    assert!(!b.intact(id));
    assert_eq!(b.ledger.len(), 1);
    assert_eq!(b.ledger[&id].unwrap().kelp, 1);
    assert_eq!(b.elapsed[&id], 0.);
}

#[test]
fn snap_trails_stay_finite_and_aimed_on_a_sloping_bank() {
    let up = vec3(0.36, 1., 0.15).normalize();
    let side = up.cross(Vec3::Z).normalize();
    for t in [0., 0.02, 0.34, 0.7, 0.98, 1.] {
        let mut m = Mesh::default();
        for eye in [up, side, Vec3::ZERO, Vec3::Z, side.cross(up)] {
            art::warning(&mut m, Vec3::ZERO, side, up, 0.68, t, eye);
        }
        art::wake(&mut m, Vec3::ZERO, side, up, 0.68, t);
        assert!(!m.vtx.is_empty());
        assert!(m
            .vtx
            .iter()
            .all(|v| Vec3::from(v.n).is_normalized() && Vec3::from(v.p).is_finite()));
        assert_eq!(m.idx.len() % 3, 0);
        assert!(m.idx.iter().all(|k| (*k as usize) < m.vtx.len()));
    }
}

#[test]
fn a_diver_at_claw_height_still_sees_both_arcs() {
    for eye in [Vec3::Z, Vec3::X, -Vec3::Z, Vec3::Y] {
        let mut m = Mesh::default();
        art::warning(&mut m, Vec3::ZERO, Vec3::X, Vec3::Y, 0.65, 0.6, eye);
        let area: f32 = m
            .idx
            .chunks_exact(3)
            .map(|s| {
                let point = |i: usize| Vec3::from(m.vtx[s[i] as usize].p);
                (point(1) - point(0))
                    .cross(point(2) - point(0))
                    .dot(eye)
                    .abs()
                    * 0.5
            })
            .sum();
        assert!(area > 0.012, "Warning seen edge-on from {eye:?}");
        for v in &m.vtx {
            let ray = Vec3::from(v.p) - eye;
            let depth = -ray.dot(eye);
            assert!(depth > 0.0 && ray.cross(eye).length() < depth * 0.55);
        }
    }
}
