//! Town collision is derived from surviving recipe placements. The layout and
//! the journal remain authoritative when a door moves or a part is salvaged.
use super::*;
use furnish::Mode;

impl County {
    fn at_parts(&self, p: Vec3, r: f32, mut test: impl FnMut(&Lot, usize, &Part) -> bool) -> bool {
        self.lots.iter().filter(|l| l.near(p, r)).any(|l| {
            l.parts.iter().enumerate().any(|(j, part)| {
                (self.log.gone.is_empty() || self.intact(l, j)) && test(l, j, part)
            })
        })
    }

    pub(super) fn blocked(&self, eye: Vec3, h: f32) -> bool {
        self.at_parts(eye, 0., |lot, j, a| {
            let d = eye - a.p;
            if d.x.abs().max(d.z.abs()) > 1.82 || d.y < 0.05 || d.y > h + 2.66 {
                return false;
            }
            if a.k >= furnish::FIRST {
                // The folding board projects from the bakery trough. Removing
                // that part also removes both the worktop and this obstacle.
                if lot.role == 6 && a.k == 347 && d.y - h < 0.968 {
                    let q = local(d, a.r);
                    if q.x.abs() < 0.642 && (0.30..1.185).contains(&q.z) {
                        return true;
                    }
                }
                return furnish::site_blocks(a.site(), self.open(lot, j), eye, h);
            }
            // Crops and floor lamps leave the aisle passable.
            if matches!(a.k, 72..=79 | 151..=162) {
                return false;
            }
            let half = footprint(a);
            d.y - h < half.y && d.x.abs() < half.x + 0.17 && d.z.abs() < half.z + 0.17
        })
    }

    fn footing(&self, eye: Vec3, mut bed: f32) -> f32 {
        self.at_parts(eye, 0., |_, _, a| {
            if a.k >= furnish::BUILD {
                if let Some(y) = furnish::footing(a.site(), eye) {
                    bed = bed.max(y);
                }
            }
            false
        });
        bed
    }
}

fn query<T>(fallback: T, f: impl FnOnce(&County) -> T) -> T {
    let spec = world::active();
    if spec.generator < 12 {
        return fallback;
    }
    if COUNTY.with_borrow(|c| c.spec != Some(spec)) {
        ensure();
    }
    COUNTY.with_borrow(f)
}

// Half width and depth in world axes, full height from the base.
fn footprint(a: &Part) -> Vec3 {
    let d = match a.k {
        26 => vec3(1.06, 1.35, 0.52),
        39 => vec3(0.63, 0.43, 0.63),
        40 => vec3(0.79, 1.42, 0.76),
        42..=79 => {
            let r = campart::radius(a.k - 42) * 0.68;
            vec3(r, 1.12, r * 0.8)
        }
        165 => construction::cultivation::size(165),
        151..=162 => vec3(0.51, 0.62, 0.51),
        _ => return furnish::extent(a.site()),
    };
    rotate(d, a.r).abs()
}

pub(in crate::island) fn room(eye: Vec3, h: f32) -> bool {
    query(true, |c| !c.blocked(eye, h))
}

pub(in crate::island) fn support(eye: Vec3, bed: f32) -> f32 {
    query(bed, |c| c.footing(eye, bed))
}

pub(in crate::island) fn roof_at(p: Vec3) -> bool {
    query(false, |c| {
        c.at_parts(p, 0., |_, _, a| {
            a.k >= furnish::BUILD && furnish::covers(a.site(), p)
        })
    })
}

pub(in crate::island) fn near(k: usize, p: Vec3, r: f32) -> bool {
    query(false, |c| {
        c.at_parts(p, r, |_, _, a| a.k == k && a.p.distance_squared(p) < r * r)
    })
}

pub(in crate::island) fn nearest_bench(p: Vec3, r: f32) -> Option<Vec3> {
    query(None, |c| {
        let mut nearest = r * r;
        let mut target = None;
        c.at_parts(p, r, |_, _, part| {
            if part.k == 26 && part.p.distance_squared(p) <= nearest {
                nearest = part.p.distance_squared(p);
                target = Some(part.p);
            }
            false
        });
        target
    })
}

pub(in crate::island) fn each_surface(eye: Vec3, mut visit: impl FnMut(Vec3, Vec3, bool)) {
    query((), |c| {
        c.at_parts(eye, 8., |_, _, a| {
            if a.k >= furnish::FIRST {
                let t = furnish::spec(a.k);
                let table = t.mode == Mode::Furniture && t.top > 0.;
                if table || t.mode == Mode::Floor {
                    let h = if table { t.top } else { t.dims.y };
                    visit(a.p + Vec3::Y * h, footprint(a).with_y(0.), table);
                }
            }
            false
        });
    })
}

pub(in crate::island) fn frame_near(p: Vec3) -> bool {
    query(false, |c| {
        c.at_parts(p, 1.65, |_, _, a| {
            let d = (a.p - p).abs();
            if a.k < furnish::BUILD || d.y > 0.06 || d.x.max(d.z) > 1.65 {
                return false;
            }
            let spec = furnish::spec(a.k);
            matches!(
                spec.mode,
                Mode::Wall | Mode::Door | Mode::Arch | Mode::Column
            ) && (spec.dims.y - 2.5).abs() < 0.04
        })
    })
}

// Building rights follow the floor underneath the proposed piece. A public
// workbench can be used without the right to wall off its doorway.
fn private_floor(c: &County, l: &Lot, a: &Part, p: Vec3) -> bool {
    let q = p - a.p;
    a.k >= furnish::BUILD
        && (0.0..=2.7).contains(&q.y)
        && q.x.abs().max(q.z.abs()) <= 1.601
        && furnish::spec(a.k).mode == Mode::Floor
        && !c.owned(l)
}

pub(in crate::island) fn overlap(s: Site) -> bool {
    placement_issue(s).is_some()
}

pub(in crate::island) fn placement_issue(s: Site) -> Option<&'static str> {
    query(None, |c| check_placement(c, s))
}

fn check_placement(c: &County, s: Site) -> Option<&'static str> {
    let d = furnish::extent(s);
    let mut reason = "Another piece is in the way";
    c.at_parts(s.p, d.x.max(d.z), |l, _, a| {
        if private_floor(c, l, a, s.p) {
            reason = "Claim this property before building here";
            return true;
        }
        if a.k >= furnish::FIRST {
            return furnish::overlaps(s, a.site());
        }
        let e = footprint(a);
        let q = s.p - a.p;
        q.x.abs() < d.x + e.x && q.z.abs() < d.z + e.z && q.y + d.y > 0.025 && q.y < e.y - 0.025
    })
    .then_some(reason)
}

// Legacy pieces use a footprint radius. Foundations reserve the whole
// column. Fittings can sit flush on a retained floor or counter.
fn intersects(p: Vec3, r: f32, foundation: bool) -> bool {
    query(false, |c| {
        c.at_parts(p, r, |l, _, a| {
            let q = p - a.p;
            let d = footprint(a);
            if q.x.abs() >= d.x + r - 0.012 || q.z.abs() >= d.z + r - 0.012 {
                return false;
            }
            if foundation {
                return q.y < d.y + 0.24 && q.y > -2.7;
            }
            private_floor(c, l, a, p) || (q.y < d.y - 0.025 && q.y > -1.6)
        })
    })
}

pub(in crate::island) fn plot(p: Vec3, r: f32) -> bool {
    intersects(p, r, true)
}

pub(in crate::island) fn occupied(p: Vec3, r: f32) -> bool {
    intersects(p, r, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn county(role: usize, turn: u8) -> County {
        let mut parts = plans::layout(role, turn % 2 == 0, 904);
        for a in &mut parts {
            a.p = rotate(a.p, turn);
            a.r = (a.r + turn) % 4;
        }
        let lot = Lot {
            id: 100,
            role,
            district: 1,
            anchor: Vec3::ZERO,
            turn,
            parts,
            tenant: role < 16 || role == 24,
        };
        County {
            lots: vec![lot],
            ..County::default()
        }
    }

    #[test]
    fn first_room_keeps_rain_out_until_the_roof_is_salvaged() {
        for turn in 0..4 {
            let mut c = county(PLAYER, turn);
            let spawn = c.player_home().unwrap().spawn + Vec3::Y * 1.62;
            let covered = |c: &County, eye: Vec3| {
                c.at_parts(eye, 0., |_, _, a| {
                    a.k >= furnish::BUILD && furnish::covers(a.site(), eye)
                })
            };
            assert!(covered(&c, spawn));
            assert!(covered(&c, Vec3::Y * 1.62), "seam over centre aisle");
            assert!(!covered(&c, rotate(vec3(1.6, 1.62, 4.9), turn)));
            assert!(!covered(&c, spawn + Vec3::Y * 7.));
            for (i, a) in c.lots[0].parts.iter().enumerate() {
                if matches!(a.k, 504..=523) {
                    c.log.gone.insert(c.lots[0].key(i));
                }
            }
            assert!(!covered(&c, spawn));
        }
    }

    #[test]
    fn public_aisles_are_walkable_from_the_street_in_all_rotations() {
        for role in (0..16).chain([24]) {
            for turn in 0..4 {
                let c = county(role, turn);
                let mut floor = -0.157;
                for step in 0..=84 {
                    let eye = rotate(vec3(0., floor + 1.62, 5.35 - step as f32 * 0.05), turn);
                    let y = c.footing(eye, -0.157);
                    assert!((y - floor).abs() < 0.18);
                    assert!(
                        !c.blocked(eye.with_y(y + 1.62), 1.62),
                        "role {role}, eye {eye}"
                    );
                    floor = y;
                }
                assert!(floor.abs() < 0.01, "role {role}");
            }
        }
    }

    #[test]
    fn door_and_floor_follow_the_journal() {
        let mut c = county(4, 1);
        let l = &c.lots[0];
        let (door, part) = l
            .parts
            .iter()
            .enumerate()
            .find(|(_, a)| a.k >= furnish::BUILD && furnish::spec(a.k).mode == Mode::Door)
            .unwrap();
        let door_key = l.key(door);
        let eye = part.p + Vec3::Y * 1.62;
        let tile = l.key(
            l.parts
                .iter()
                .position(|a| a.k >= furnish::BUILD && furnish::footing(a.site(), eye).is_some())
                .unwrap(),
        );
        assert!(!c.blocked(eye, 1.62));
        c.log.flipped.insert(door_key);
        assert!(c.blocked(eye, 1.62) && c.blocked(eye, 0.22));
        c.log.gone.insert(door_key);
        assert!(!c.blocked(eye, 1.62));
        assert!(c.footing(eye, -0.157).abs() < 0.01);
        c.log.gone.insert(tile);
        assert_eq!(c.footing(eye, -0.157), -0.157);
    }

    #[test]
    fn claiming_allows_fitting_the_floor_but_does_not_remove_its_walls() {
        let mut c = county(4, 0);
        let chair = Site {
            k: 354,
            p: vec3(0., 0., 1.1),
            rot: 0,
        };
        assert!(check_placement(&c, chair).is_some());
        c.log.deeds.insert(c.lots[0].id);
        assert!(check_placement(&c, chair).is_none());
        let doorway = Site {
            p: vec3(0., 0., 3.12),
            ..chair
        };
        assert!(check_placement(&c, doorway).is_some());
    }

    #[test]
    fn town_ladders_meet_the_upper_floor_without_stopping_on_the_lip() {
        for role in [5, 7, 11, 12, 13, 15, 19, 20] {
            let c = county(role, 0);
            for a in c.lots[0].parts.iter().filter(|a| a.k == furnish::LADDER) {
                let mut floor = a.p.y;
                for step in 0..=56 {
                    let mut eye = a.at(vec3(0., 0., 1.36 - step as f32 * 0.05));
                    eye.y = floor + 1.62;
                    let y = c.footing(eye, -0.157);
                    assert!((y - floor).abs() < 0.32, "role {role}, eye {eye}, y {y}");
                    assert!(
                        !c.blocked(eye.with_y(y + 1.62), 1.62),
                        "role {role}, eye {eye}"
                    );
                    floor = y;
                }
                assert!((floor - a.p.y - 2.66).abs() < 0.01, "role {role}");
                for step in (0..=56).rev() {
                    let mut eye = a.at(vec3(0., 0., 1.36 - step as f32 * 0.05));
                    eye.y = floor + 1.62;
                    let y = c.footing(eye, -0.157);
                    // Exterior ladders step down from their last tread to the street.
                    if step >= 2 {
                        assert!((y - floor).abs() < 0.18, "role {role}, eye {eye}, y {y}");
                    }
                    assert!(
                        !c.blocked(eye.with_y(y + 1.62), 1.62),
                        "role {role}, eye {eye}"
                    );
                    floor = y;
                }
            }
        }
    }
}

#[cfg(test)]
mod districts {
    use super::*;
    const HEIGHT: f32 = 1.62;
    #[test]
    fn watch_house_landings_stay_level_on_long_slopes() {
        for seed in 0..16 {
            let (w, d) = streets::shape(seed, 0).walls;
            for bias in [-12., 12.] {
                let s = terrain::test_fort_survey(9., |_, i| 9. + bias + i as f32 * 0.5);
                for face in 1..=3 {
                    let n = if face == 2 { 2 * w } else { d };
                    for j in [1, n - 1] {
                        let (_, level) = fort_bay(seed, &s, face, j);
                        assert_eq!(level, 0.);
                    }
                }
            }
        }
    }

    #[test]
    fn ramparts_support_a_walk_through_each_turn_and_step() {
        use glam::Vec2;
        for seed in [405, 408, 409, 693417] {
            let shape = streets::shape(seed, 0);
            let survey = terrain::test_fort_survey(10., |face, i| {
                10. + 7. * (face as f32 + i as f32 * 0.91).sin()
            });
            let d = terrain::District {
                p: vec3(0., 10., 0.),
                rx: 65.,
                rz: 65.,
                turn: (seed % 4) as u8,
                kind: 0,
                island: 0,
            };
            let mut c = County {
                lots: land::district_lots(seed, &[d]),
                ..County::default()
            };
            for b in c.lots.iter_mut().filter(|l| l.role == 20) {
                let face = (b.turn + 4 - d.turn) % 4;
                let old = super::super::local(b.anchor - d.p, d.turn);
                if face != 0 {
                    curtain::fit(b, d, seed, &survey, Vec2::new(old.x, old.z), face);
                }
            }
            for tower in c.lots.iter().filter(|l| l.role == 15) {
                let p = tower.approach() + Vec3::Y * HEIGHT;
                assert!(!c.blocked(p, HEIGHT), "watch house door {seed} at {p:?}");
            }
            for face in 1..=3 {
                let n = if face == 2 {
                    shape.walls.0 * 2
                } else {
                    shape.walls.1
                };
                let along = if face == 2 { Vec2::X } else { Vec2::Y };
                let normal = [Vec2::Y, Vec2::X, -Vec2::Y, -Vec2::X][face as usize];
                let sample = |x, y, z| d.p + rotate(vec3(x, 0.157 + y, z), d.turn);
                let mut route = Vec::new();
                for i in 1..n {
                    let (q, y) = fort_bay(seed, &survey, face, i);
                    for j in [-1, 0, 1] {
                        let p = q + along * (j as f32 * 3.2);
                        let (v, _) = fort_bay(seed, &survey, face, i + j);
                        let k = p - normal * 3.2;
                        let bend = (q - v).dot(normal) > 1.;
                        if j < 0 && bend {
                            route.push(sample(k.x, y, k.y));
                        }
                        route.push(sample(p.x, y, p.y));
                        if j > 0 && bend {
                            route.push(sample(k.x, y, k.y));
                        }
                    }
                }
                for deck in [0., 2.66] {
                    for points in route.windows(2) {
                        let mut y = points[0].y + deck;
                        for i in 0..=32 {
                            let eye = points[0].lerp(points[1], i as f32 / 32.).with_y(y + HEIGHT);
                            y = c.footing(eye, -100.);
                            assert!((y+HEIGHT-eye.y).abs() < 0.31 && !c.blocked(eye.with_y(y+HEIGHT),HEIGHT),
                                "seed {seed}, face {face} deck {deck} at {eye:?} on {y}, blocked by {:?}", c.lots.iter().flat_map(|b|&b.parts).filter(|a|a.k >= furnish::FIRST && furnish::site_blocks(a.site(),false,eye.with_y(y+HEIGHT),HEIGHT)).collect::<Vec<_>>());
                        }
                    }
                }
            }
        }
    }

    fn survey(seed: u64, d: terrain::District, c: &County) {
        let local: Vec<_> = c.lots.iter().filter(|l| l.district == d.kind).collect();
        if d.rx.max(d.rz) > [34., 19., 21.][d.kind] {
            assert_eq!(local.len(), streets::plan(seed, d.kind).sites.len());
        } else {
            assert_eq!(local.len(), [49, 12, 16][d.kind]);
        }
        for (i, l) in local.iter().enumerate() {
            let check = |p| {
                assert!(
                    !c.blocked(p + Vec3::Y * HEIGHT, HEIGHT),
                    "seed {seed}, lot {i} role {} blocked at {p:?}",
                    l.role
                )
            };
            if l.tenant {
                let h = c.housing(l).unwrap();
                assert!(h.stock && h.housed);
                for step in 0..=40 {
                    check(h.door.lerp(h.counter, step as f32 / 40.));
                }
            }
            for a in &l.parts {
                let e = footprint(a);
                for corner in [a.p - e, a.p + e] {
                    assert!(
                        (corner.x - d.p.x).abs() <= d.rx + 0.02
                            && (corner.z - d.p.z).abs() <= d.rz + 0.02,
                        "seed {seed} terrace {i} {} {a:?}",
                        l.role
                    );
                }
                if a.k == furnish::LADDER {
                    for step in 0..=45 {
                        let z = 1.35 - step as f32 * 0.06;
                        check(a.at(vec3(0., furnish::stair_height(z).clamp(0., 2.66), z)));
                    }
                }
                if matches!(a.k, 494..=503) {
                    for b in &local[i + 1..] {
                        for f in b.parts.iter().filter(|b| matches!(b.k, 494..=503)) {
                            let q = (f.p - a.p).abs();
                            assert!(
                                q.y > 0.1 || q.x.max(q.z) > 3.1998,
                                "seed {seed} overlapping floors {} {} {:?} {:?}",
                                l.role,
                                b.role,
                                a.p,
                                f.p
                            );
                        }
                    }
                }
            }
            if l.role == 19 {
                for n in -230..=230 {
                    let x = n as f32 * 0.1;
                    let z = if x.abs() < 5.5 { -0.78 } else { 0. };
                    let p = l.at(vec3(x, 2.66, z));
                    check(p);
                    assert!((c.footing(p + Vec3::Y * HEIGHT, d.p.y) - p.y).abs() < 0.01);
                }
            }
            if l.role == PLAYER {
                let h = c.player_home().unwrap();
                assert!(c.owned(l));
                assert!(c.footing(h.spawn + Vec3::Y * HEIGHT, -10.) - h.spawn.y > -0.01);
                let turn = l.at(vec3(1.43, 0., 0.));
                for step in 0..=32 {
                    let t = step as f32 / 32.;
                    check(h.spawn.lerp(turn, t));
                    check(turn.lerp(l.at(vec3(1.43, 0., 5.38)), t));
                }
            }
        }
        eprintln!(
            "seed={seed} {} {} lots, clear entrances and stair landings",
            TOWNS[d.kind],
            local.len()
        );
    }

    #[test]
    fn irregular_streets_keep_doors_stairs_and_farm_plots_clear() {
        let mut shapes = BTreeSet::new();
        for seed in (0..16).chain([41, 405, 408, 409, 693417, u64::MAX]) {
            for kind in 0..3 {
                let shape = streets::shape(seed, kind);
                shapes.insert((kind, shape.form));
                let (mut rx, mut rz) = (shape.extent.x, shape.extent.y);
                let turn = ((seed % 4) as u8 + kind as u8) % 4;
                if turn % 2 == 1 {
                    std::mem::swap(&mut rx, &mut rz);
                }
                let d = terrain::District {
                    p: vec3(38., 9., -121.),
                    rx,
                    rz,
                    turn,
                    kind,
                    island: 0,
                };
                let c = County {
                    lots: land::district_lots(seed, &[d]),
                    ..County::default()
                };
                survey(seed, d, &c);
                let keys = c.lots.iter().map(|l| l.id).collect::<BTreeSet<_>>();
                assert_eq!(keys.len(), c.lots.len());
                assert_eq!(c.lots.iter().filter(|l| l.tenant).count(), [18, 8, 5][kind]);
                if kind == 0 {
                    let gate = c.lots.iter().find(|l| l.role == 19).unwrap();
                    let beyond = |role| {
                        c.lots.iter().any(|l| {
                            l.role == role
                                && super::super::local(l.anchor - gate.anchor, d.turn).z > 10.
                        })
                    };
                    assert!(beyond(9) && beyond(16) && beyond(4) && beyond(10));
                }
            }
        }
        assert_eq!(shapes.len(), 12);
    }

    #[test]
    fn every_district_theme_leaves_stairs_and_shops_accessible() {
        let mut traditions = BTreeSet::new();
        for seed in [0, 1, 2, 3, 19, 41, 405, 408, 409, 693417, u64::MAX] {
            for kind in 0..3 {
                let (mut rx, mut rz) = [(33.7, 33.7), (19., 19.), (17., 21.)][kind];
                let turn = ((seed % 4) as u8 + kind as u8) % 4;
                if turn % 2 == 1 {
                    std::mem::swap(&mut rx, &mut rz);
                }
                let d = terrain::District {
                    p: vec3(-72., 11., 110.),
                    rx,
                    rz,
                    turn,
                    kind,
                    island: 0,
                };
                let c = County {
                    lots: land::layout(seed, &[d]),
                    ..County::default()
                };
                survey(seed, d, &c);
                traditions.insert((kind, land::tradition(seed, kind)));
            }
        }
        assert_eq!(traditions.len(), 12);
    }

    #[test]
    fn three_town_layouts() {
        for (kind, seed) in [693417, 405, 408].into_iter().enumerate() {
            let (rx, rz) = [(33.7, 33.7), (19., 19.), (17., 21.)][kind];
            let d = terrain::District {
                p: vec3(86., 10., -148.),
                rx,
                rz,
                turn: kind as u8,
                kind,
                island: 0,
            };
            let c = County {
                lots: land::layout(seed, &[d]),
                ..County::default()
            };
            survey(seed, d, &c);
            if kind == 0 {
                let mut c = c;
                let h = c.player_home().unwrap();
                assert!(h.face.is_normalized());
                c.log.gone.insert(h.bed_key);
                assert!(c.player_home().is_none());
            }
        }
    }

    #[test]
    #[ignore = "regenerates three islands and changes the active world"]
    fn town_terraces_three_seeds() {
        let old = world::active();
        for (kind, seed) in [693417, 405, 408].into_iter().enumerate() {
            world::activate(world::Spec {
                seed,
                ..world::DEFAULT
            });
            load(&Value::Null);
            assert_eq!(census().0, expected_total(seed));
            assert_eq!(homes().len(), 31);
            let home = player_home().unwrap();
            assert!(claim_bed(home.bed).is_ok());
            assert!(roof_at(home.spawn));
            let d = terrain::districts()
                .into_iter()
                .find(|d| d.kind == kind)
                .unwrap();
            COUNTY.with_borrow(|c| survey(seed, d, c));
        }
        world::activate(old);
        load(&Value::Null);
    }
}
