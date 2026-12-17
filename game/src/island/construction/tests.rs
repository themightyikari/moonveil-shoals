use super::*;

#[test]
#[ignore = "surveys generated dry vaults, run serially"]
fn workbench_deck_follows_the_vault_floor() {
    let old = world::active();
    world::activate(world::Spec { seed: 693417, ..world::DEFAULT });
    let mut columns = 0;
    'search: for z in (-256..=256).step_by(2) {
        for x in (-256..=256).step_by(2) {
            let (x, z) = (x as f32, z as f32);
            let Some(roof) = terrain::soffit(vec3(x, 0., z)) else { continue };
            let floor = terrain::floor(x, z);
            let top = terrain::height(x, z);
            if floor < 0.7 || roof < floor + 2.5 || top < roof { continue }
            let eye = vec3(x, floor + 1.62, z);
            assert!((deck_ground(eye, x, z) - floor).abs() < 0.01);
            assert!((ground_target(eye, -Vec3::Y).y - floor).abs() < 0.03);
            assert_eq!(deck_ground(vec3(x, top + 1.62, z), x, z), top);
            columns += 1;
            if columns >= 24 { break 'search }
        }
    }
    world::activate(old);
    assert!(columns > 0, "missing dry vault coverage");
}

fn tile() -> Piece {
    Piece {
        toggled: false,
        kind: FLOOR,
        p: vec3(1.125, 0.72, -2.375),
        r: 1,
        offset: Vec3::ZERO,
        legs: [1.08, 0.26, 0.68, 0.89],
    }
}

#[test]
fn bench_locations_follow_surviving_fittings_and_their_offsets() {
    let floor = tile();
    let mut desk = Piece { kind: 22, ..floor };
    desk.offset = desk.position(Vec3::X);
    assert_ne!(desk.offset, Vec3::ZERO);
    let expected = desk.p + desk.offset;
    let mut site = restore(&encode(&[floor, desk]));
    assert_eq!(local_benches(&site).collect::<Vec<_>>(), [expected]);
    site.pop();
    assert!(local_benches(&site).next().is_none());
    for kind in 94..=101 {
        let worktop = Piece { kind, ..floor };
        assert_eq!(local_benches(&[worktop]).next(), Some(floor.p));
    }
}

#[test]
fn aim_rotation_builds_a_walkable_shelter_then_reclaims_the_lumber() {
    let floor = tile();
    let eye = floor.p + Vec3::Y * 1.62;
    let sight = vec3(0., -1.62, 1.43);
    let mut site = vec![floor];
    let mut wood = 21;
    for (kind, turn) in [(DOOR, 0), (WALL, 1), (WALL, 2), (WALL, 3), (ROOF, 1)] {
        let p = plan(&site, eye, sight, kind, turn, wood).unwrap();
        assert_eq!(p.b.r, turn);
        commit(&mut site, p, &mut wood).unwrap();
    }
    assert_eq!(wood, 9);
    let duplicate = plan(&site, eye, sight, WALL, 0, wood).unwrap();
    assert!(commit(&mut site, duplicate, &mut wood).is_err());
    let blocked = plan(&site, eye, Vec3::NEG_Y, REMOVE, 0, wood).unwrap();
    assert!(commit(&mut site, blocked, &mut wood).is_err());
    assert_eq!(wood, 9);
    for z in 0..=44 {
        let p = eye + Vec3::Z * (z as f32 * 0.05);
        assert!(!site.iter().any(|b| b.obstructs(p, 1.62)));
    }
    for side in &SIDES[1..] {
        assert!(site.iter().any(|b| b.obstructs(eye + *side * 1.5, 1.62)));
    }
    // No invisible obstruction across the doorway, including the removal ray.
    assert!(ray_hit(site[1], eye, Vec3::Z).is_none());
    assert!(ray_hit(site[1], eye, vec3(0.72, 0., 1.).normalize()).is_some());
    for aim in [
        Vec3::Y,
        Vec3::X,
        Vec3::NEG_X,
        Vec3::NEG_Z,
        vec3(0.7, 0., 1.),
        Vec3::NEG_Y,
    ] {
        let p = plan(&site, eye, aim, REMOVE, 0, wood).unwrap();
        commit(&mut site, p, &mut wood).unwrap();
    }
    assert!(site.is_empty());
    assert_eq!(wood, 24);
}

#[test]
fn snaps_across_tile_seam_and_hides_steps() {
    let floor = tile();
    let mut site = vec![floor];
    let eye = floor.p + vec3(0., 1.62, 0.);
    let q = eye + vec3(0., -1.62, 2.35);
    let centre = socket(&site, eye, (q - eye).normalize(), q, floor, 0)
        .unwrap()
        .0;
    assert_eq!(centre, floor.p + Vec3::Z * SPAN);
    let next = Piece {
        kind: PIER,
        p: centre,
        ..floor
    };
    assert!(!floor.conflicts(next));
    assert!(exposed(&site, floor, Vec3::Z));
    site.push(next);
    assert!(!exposed(&site, floor, Vec3::Z));
    for step in 0..63 {
        let p = eye + Vec3::Z * (step as f32 * 0.05);
        assert_eq!(standing(&site, p, -1.5), floor.p.y);
    }
    // A swimmer below the pier can pass underneath without snapping to its top.
    assert_eq!(standing(&site, centre - Vec3::Y * 0.62, -1.9), -1.9);
    assert!(!next.obstructs(centre - Vec3::Y * 0.62, 0.22));
    assert!(next.obstructs(centre + POSTS[0] - Vec3::Y * 0.62, 0.22));
}

#[test]
fn snapshot_is_lossless_and_skips_orphan_attachments() {
    let deck = tile();
    let door = Piece {
        kind: DOOR,
        r: 2,
        ..deck
    };
    let roof = Piece {
        kind: ROOF,
        r: 3,
        ..deck
    };
    let data = encode(&[deck, door, roof]);
    let restored = restore(&serde_json::from_str(&data.to_string()).unwrap());
    assert_eq!(restored.len(), 3);
    assert_eq!(data, encode(&restored));
    assert!(restore(&encode(&[door, roof])).is_empty());
    assert_eq!(restore(&encode(&[deck, door, door, roof])).len(), 3);
    let mut bad = data.clone();
    bad[0][1][0] = json!(f32::NAN.to_bits());
    assert!(restore(&bad).is_empty());
    let mut wood = 0;
    let mut site = vec![deck];
    let p = plan(&site, deck.p + Vec3::Y * 1.62, Vec3::NEG_Y, ROOF, 0, wood).unwrap();
    assert!(commit(&mut site, p, &mut wood).is_err());
    assert_eq!(wood, 0);
    assert_eq!(site.len(), 1);
}

#[test]
fn stock_has_outward_normals_in_every_orientation() {
    let mut m = Mesh::default();
    for kind in (0..NAMES.len()).filter(|&k| k != REMOVE) {
        for r in 0..4 {
            let b = Piece { kind, r, ..tile() };
            timber::piece(&mut m, b, &[b]);
            timber::outline(&mut m, b, Vec3::ONE);
        }
    }
    for face in m.idx.chunks_exact(3) {
        let verts = [face[0], face[1], face[2]].map(|i| m.vtx[i as usize]);
        let [a, b, c] = verts.map(|v| Vec3::from_array(v.p));
        let n = Vec3::from_array(verts[0].n);
        assert!(
            (b - a).cross(c - a).dot(n) > 0.0,
            "bad triangle {a:?} {b:?} {c:?}"
        );
    }
}

#[test]
fn plans_survive_round_trip_and_removal() {
    let floor = tile();
    let eye = floor.p + vec3(0., 1.62, -3.7);
    for kind in 6..30 {
        for turn in 0..4 {
            let mut site = vec![floor];
            let mut wood = 32;
            let p = plan(&site, eye, floor.p + Vec3::Z * 0.7 - eye, kind, turn, wood).unwrap();
            assert!(p.issue.is_none(), "{} {:?}", kind, p.issue);
            let b = p.b;
            commit(&mut site, p, &mut wood).unwrap();
            assert_eq!(wood, 32 - COST[kind]);
            assert_eq!(encode(&restore(&encode(&site))), encode(&site));
            assert!(b.conflicts(b));
            let dest = if b.stair() {
                b.edge() + b.side() * 0.12 - Vec3::Y * 0.17
            } else if b.wall() {
                b.edge()
                    + Vec3::Y
                        * (if b.kind == 29 {
                            2.41
                        } else if b.opening() > 0. {
                            2.28
                        } else {
                            0.42
                        })
            } else if b.roof() {
                b.p + Vec3::Y * 2.5
            } else {
                b.p + b.offset + Vec3::Y * 0.26
            };
            let origin = if b.stair() {
                dest + Vec3::Y * 1.2
            } else if b.wall() {
                dest - b.side() * 1.1
            } else {
                b.p + b.offset + Vec3::Y * 1.63
            };
            let refund = plan(&site, origin, dest - origin, REMOVE, 0, wood).unwrap();
            assert_eq!(refund.b.kind, kind, "picked wrong piece {}", kind);
            commit(&mut site, refund, &mut wood).unwrap();
            assert_eq!(wood, 32);
        }
    }
}
#[test]
fn stair_contact_and_gate_opening() {
    let base = tile();
    for kind in [24, 25] {
        let b = Piece { kind, ..base };
        for i in 1..=8 {
            let at =
                b.edge() + b.side() * (i as f32 * 0.24 - 0.01) + Vec3::Y * (1.62 - 0.17 * i as f32);
            assert!((standing(&[base, b], at, -5.) - (at.y - 1.62)).abs() < 0.02)
        }
    }
    let b = Piece { kind: 26, ..base };
    let at = b.edge() + Vec3::Y * 1.62;
    assert!(b.obstructs(at, 1.62));
    assert!(!(Piece { kind: 30, ..b }).obstructs(at, 1.62));
}

#[test]
fn two_seats_share_a_tile_without_overlap() {
    let tile = tile();
    let eye = tile.p + Vec3::Y * 1.62;
    let mut site = vec![tile];
    let mut wood = 3;
    for sign in [-1., 1.] {
        let p = plan(&site, eye, tile.p + Vec3::X * sign - eye, 23, 0, wood).unwrap();
        assert!(p.issue.is_none());
        commit(&mut site, p, &mut wood).unwrap();
    }
    assert_eq!(restore(&encode(&site)).len(), 3);
    assert!(plan(&site, eye, tile.p + Vec3::X - eye, 23, 0, wood)
        .unwrap()
        .issue
        .is_some());
    let mut old = encode(&[tile]);
    old[0].as_array_mut().unwrap().pop();
    assert_eq!(restore(&old).len(), 1);
}

#[test]
fn fitted_bays_and_offsets() {
    let a = tile();
    let eye = a.p + Vec3::Y * 1.62;
    for kind in [31, 32, 85] {
        for r in 0..4 {
            let mut b = Piece { kind, r, ..a };
            for (i, v) in SIDES.into_iter().enumerate() {
                let q = a.p + v * 2.6 + Vec3::Y.cross(v) * 0.6;
                b.p = socket(&[a], eye, (q - eye).normalize(), q, b, i as u8 + 1)
                    .unwrap()
                    .0;
                assert!(!a.conflicts(b));
                assert!(b.conflicts(b));
                assert!(((b.p - a.p).dot(v) - HALF - v.abs().dot(b.half())).abs() < 0.003);
                assert_eq!(restore(&encode(&[a, b])).len(), 2);
            }
        }
    }
    for kind in 31..=101 {
        let b = Piece { kind, ..a };
        assert!(b.tile() || b.roof() || b.wall() || b.fit().is_some());
        let mut site = if b.tile() { vec![] } else { vec![a] };
        let mut wood = 20;
        commit(
            &mut site,
            Plan {
                b,
                issue: None,
                remove: None,
            },
            &mut wood,
        )
        .unwrap();
        let mut restored = restore(&encode(&site));
        assert_eq!(restored.len(), site.len(), "{kind}");
        let ix = restored.len() - 1;
        commit(
            &mut restored,
            Plan {
                b,
                issue: None,
                remove: Some(ix),
            },
            &mut wood,
        )
        .unwrap();
        assert_eq!(wood, 20);
    }
}

#[test]
fn doors_hatches_and_stairs_preserve_clearance() {
    let a = tile();
    for kind in [55, 56, 57, 61, 93] {
        let mut b = Piece { kind, ..a };
        let eye = b.edge() + Vec3::Y * 1.62;
        for toggled in [false, true] {
            b.toggled = toggled;
            assert_eq!(
                b.obstructs(eye, 1.62),
                match kind {
                    93 => !toggled,
                    55 | 61 => toggled,
                    _ => true,
                }
            );
            assert_eq!(restore(&encode(&[a, b]))[1].toggled, toggled);
            let mut m = Mesh::default();
            timber::piece(&mut m, b, &[a, b]);
            assert!(m
                .vtx
                .iter()
                .all(|v| Vec3::from(v.n).is_finite() && Vec3::from(v.p).is_finite()))
        }
    }
    for kind in [82, 83, 84, 86, 87, 88] {
        let b = Piece { kind, ..a };
        for (p, ..) in b.treads() {
            let eye = a.p + p.x * b.right() + p.z * b.side() + Vec3::Y * (1.62 + p.y);
            assert!(
                (standing(&[a, b], eye, -20.) - a.p.y - p.y).abs() < 0.025,
                "{kind} {p:?}"
            );
        }
    }
}
