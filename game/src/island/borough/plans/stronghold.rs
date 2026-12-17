use super::kit::{bridge, section, Section};
include!("towers.rs");

// The castle's four-metre structural grid maps onto the native 3.2 m tile.
// Retain socket spacing horizontally. Storey heights always follow our stairs.
const GRID: f32 = BAY / 4.;

// For tapered walls the crest is narrower than the footing. The crest
// sockets set the position of the upper posts and projecting eaves.
fn crest_half(section: &Section, axis: Vec3) -> f32 {
    let top = section.joins.iter().map(|p| p.y).fold(0., f32::max);
    section
        .joins
        .iter()
        .filter(|p| top - p.y < 0.05)
        .map(|p| p.dot(axis).abs())
        .fold(0., f32::max)
        * GRID
}

impl Plan {
    pub(super) fn fort_sections(&mut self) {
        self.fort_base();
        self.fort_profile();
    }

    fn fort_base(&mut self) {
        match self.role {
            11 | 12 => self.nave_crossing(),
            13 | 14 | 20 => self.guard_walk(),
            19 => self.gatehouse(),
            _ => unreachable!(),
        }
    }

    fn nave_crossing(&mut self) {
        // Each transverse span picks up both long beams over the aisle.
        // The crossing has a pair of half arches on each of four faces.
        let crossing = section("wall_interior_arch_crossing");
        let spacing = section("wall_interior_12_arch").depth * GRID;
        let pairs = crossing.count("blackmarble_arch") / 4;
        let grand = self.role == 12;
        let start = if grand { 0 } else { self.choose(103, &[0, 1]) };
        for i in start..(start + if grand { pairs } else { 1 }) {
            let z = (i as f32 - 0.5) * spacing - 0.24;
            self.add(if grand { 460 } else { 458 }, 0., 0., z, 0);
        }
    }

    fn guard_walk(&mut self) {
        let start = self.parts.len();
        let stair = self.role == 20;
        let gaol = self.role == 14;
        let wall = section("castlewall1");
        let full = if stair {
            // A stair replaces the whole run, including its back landing.
            section("castle_wall_staris")
        } else if gaol {
            section("wall_interior_open_wide_arch")
        } else {
            section("wall_demister_towwer")
        };
        // A rectangular wall mates directly with the gaol vaults. To
        // accept a splayed tower foot the keep needs a separate transition.
        let direct = stair || wall.mates(full);
        let transition = if !direct {
            bridge(wall.id, 'E', full.id, 'W')
        } else {
            None
        };
        // A two-bay shelter leaves an open lookout beside the stair.
        // Three bays enclose the entire run. The centre stays covered.
        let can_extend = direct || transition.is_some();
        let extend = can_extend && self.choose(104, &[0, 1]) == 1;
        let run = if extend { full } else { wall };
        let bays = run.bays().min(3) as i32;
        let first = if bays == 3 {
            -1
        } else {
            -(self.choose(105, &[0, 1]) as i32)
        };
        let end = first + bays;
        let deck = if self.role == 13 { 2. * STOREY } else { STOREY };
        let roof = self.choose(106, if stair { &[505, 507] } else { &[507, 517] });
        let beam = if gaol { 532 } else { 487 };
        let post = if stair { 475 } else { 482 };
        let limit = if stair { 4.44 } else { 3.98 };
        let inset = crest_half(if stair { wall } else { run }, Vec3::Z);
        let vault = extend && transition.is_some_and(|s| s.count("blackmarble_arch") >= 2);
        // Share each bent between adjacent bays. The gaol uses transverse
        // vaults on the solid strip between its two skylights.
        for j in first..=end {
            let x = ((j as f32 - 0.5) * BAY).clamp(-limit, limit);
            if gaol || (stair && x.abs() > BAY) {
                // The walk jogs inward beside the gate. An open span at
                // each end keeps both lines clear through the join.
                self.add(if gaol { 459 } else { 454 }, x, deck, 0., 1);
            } else {
                self.add(post, x, deck, inset, 0);
                if !stair && (!vault || x.abs() > BAY) {
                    self.add(post, x, deck, -inset, 0);
                }
            }
            self.add(beam, x, deck + EAVES, 0., 1);
        }
        if stair {
            // Both inner bents bear on the arch spanning the stair head.
            self.add(454, 0., deck, -1.33, 2);
        } else if vault {
            self.add(459, 0., deck, -inset, 2);
        }
        for j in first..end {
            self.ridge(
                roof,
                j as f32 * BAY,
                deck + EAVES + 0.24,
                0.,
                1,
                j + 1 == end,
                j == first,
            );
        }
        let turn = if gaol {
            self.choose(107, &[0, 1]) as u8
        } else {
            0
        };
        let front = if self.role == 13 { BAY } else { 0. };
        for a in &mut self.parts[start..] {
            a.p = rotate(a.p, turn) + Vec3::Z * front;
            a.r = (a.r + turn) % 4;
        }
    }

    fn gatehouse(&mut self) {
        let gate = section("castle_gate_lrg");
        // The head-on connectors flank the road. Reserve this entire
        // width for the portcullis and carry the high ridge on its walls.
        let jamb = gate
            .joins
            .iter()
            .filter(|p| (p.z - gate.depth * 0.5).abs() < 0.05)
            .map(|p| p.x.abs())
            .fold(0., f32::max)
            * GRID;
        let head = STOREY + EAVES;
        let ridge = self.choose(108, &[517, 518]);
        let shoulder = self.choose(109, &[505, 507, 509]);
        let transition = section("wall_transition");
        let rear = -BAY + crest_half(transition, Vec3::Z);
        for s in [-1., 1.] {
            let x = s * jamb;
            self.add(475, x, STOREY, rear, 0);
            self.add(487, x, head, -jamb, 1);
            self.add(486, x, head, jamb * 0.5, 1);
            if shoulder == 509 {
                self.add(shoulder, s * BAY, head, -jamb, 0);
            } else {
                self.ridge(shoulder, s * BAY, head, -jamb, 1, true, true);
            }
        }
        self.add(487, 0., head, rear, 0);
        // The grille lifts 2.26 m. Seat the upper arch on the inner
        // lip of the jamb so the bars can rise in front of it.
        let reveal = 2.74;
        // Use separate corbels on the door head. A full-width crossbeam
        // would enter the side walls above the gate's stair header.
        for x in [-1.3, 1.3] {
            self.add(492, x, EAVES, 2.24, 1);
        }
        self.add(463, 0., EAVES + 0.24, reveal, 0);
        self.add(487, 0., 2. * EAVES + 0.24, reveal, 0);
        for z in [-jamb, jamb] {
            self.ridge(ridge, 0., head + 0.24, z, 0, z > 0., z < 0.);
        }
        // The marble gate narrows from six metres to two at the head.
        // Its top socket pair supplies the depth of the projecting porch.
        let portal = section("large_gate");
        if !transition.fits('E', portal, 'N') {
            return;
        }
        let half = crest_half(portal, Vec3::X);
        let arch = self.choose(110, &[454, 459]);
        let edge = BAY + 1.5 * half;
        self.add(arch, 0., -0.18, edge, 0);
        self.add(
            if arch == 459 { 490 } else { 485 },
            0.,
            EAVES - 0.18,
            edge,
            0,
        );
        self.add(487, 0., EAVES - 0.18 + 0.24, edge, 0);
        self.add(512, 0., EAVES, BAY + half, 3);
    }
}

#[cfg(test)]
mod fort_tests {
    use super::*;

    #[test]
    fn additions_preserve_existing_parts_and_clear_the_walks() {
        for role in [11, 12, 13, 14, 19, 20] {
            for seed in 0..32 {
                let rich = seed % 2 == 0;
                let mut p = Plan {
                    parts: Vec::new(),
                    role,
                    rich,
                    seed,
                    district: (seed % 4) as usize,
                };
                match role {
                    19 => p.gate(),
                    20 => p.curtain(),
                    _ => p.landmark(),
                }
                p.stair_headers();
                let parts = layout(role, rich, seed);
                assert!(parts.len() > p.parts.len());
                let old = p.parts.len();
                p.fort_base();
                assert!(parts.len() >= p.parts.len());
                for (a, b) in p.parts.iter().zip(&parts) {
                    assert_eq!(
                        (a.k, a.p.x, a.p.z, a.r, &a.text),
                        (b.k, b.p.x, b.p.z, b.r, &b.text)
                    );
                    if (504..=523).contains(&a.k) {
                        assert!(b.p.y >= a.p.y);
                    } else {
                        assert_eq!(a.p.y, b.p.y);
                    }
                }
                for (i, a) in parts.iter().enumerate().skip(old) {
                    for b in parts[..i].iter().filter(|b| b.k >= 344) {
                        assert!(
                            !furnish::overlaps(a.site(), b.site()),
                            "role {role} seed {seed} {a:?} conflicts with {b:?}"
                        );
                    }
                    for step in -48..=48 {
                        let u = step as f32 / 10.;
                        let feet = match role {
                            11 | 12 => vec3(0., 0., u),
                            13 => vec3(u, 2. * STOREY, BAY),
                            14 => vec3(u, STOREY, 0.),
                            19 => vec3(u, STOREY, -0.78),
                            // A gate can adjoin either end of this curtain.
                            20 if u.abs() > 4.1 => vec3(u, STOREY, -0.78),
                            _ => vec3(u, STOREY, 0.),
                        };
                        assert!(
                            !furnish::site_blocks(a.site(), true, feet + Vec3::Y * 1.62, 1.62),
                            "role {role} seed {seed} {a:?} blocks {feet:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn keep_stairs_connect_the_ground_floor_to_the_lookout_and_back() {
        for seed in 0..24 {
            let mut parts = layout(13, true, seed);
            let turn = (seed % 4) as u8;
            for a in &mut parts {
                a.p = rotate(a.p, turn);
                a.r = (a.r + turn) % 4;
            }
            let structure: Vec<_> = parts.iter().filter(|a| a.k >= 344).collect();
            let points = [
                vec3(BAY, 0., -4.22),
                vec3(BAY, STOREY, 0.),
                vec3(0.8, STOREY, 0.),
                vec3(0.8, STOREY, 1.4),
                vec3(0., STOREY, 1.4),
                vec3(0., 2. * STOREY, -BAY),
            ];
            let mut y = 0.;
            for (&from, &to) in points
                .iter()
                .zip(points.iter().skip(1))
                .chain(points.iter().rev().zip(points.iter().rev().skip(1)))
            {
                let steps = (from.distance(to) / 0.05).ceil() as i32;
                for i in 0..=steps {
                    let p = rotate(from.lerp(to, i as f32 / steps as f32), turn);
                    let eye = p.with_y(y + 1.62);
                    let next = structure
                        .iter()
                        .filter_map(|a| furnish::footing(a.site(), eye))
                        .reduce(f32::max)
                        .expect("keep route must have a floor or tread");
                    assert!(
                        (y - next).abs() < 0.2,
                        "seed {seed} discontinuity at {eye:?}"
                    );
                    y = next;
                    for a in &structure {
                        assert!(
                            !furnish::site_blocks(a.site(), true, p.with_y(y + 1.62), 1.62),
                            "seed {seed} at {p:?} hit {a:?}"
                        );
                    }
                }
                assert!(
                    (y - to.y).abs() < 0.01,
                    "seed {seed} missed {to:?} at height {y}"
                );
            }
        }
    }

    #[test]
    fn every_style_changes_roof_shape_without_moving_the_lane() {
        for role in [11, 12, 13, 14, 19, 20] {
            for district in 0..4 {
                let mut shapes = BTreeSet::new();
                for seed in 0..32 {
                    let parts = house_plan(role, true, seed, district);
                    let mut shape = Vec::new();
                    for a in parts.iter().filter(|a| matches!(a.k,504..=509|514..=519)) {
                        let mm = |v: f32| (v * 1000.).round() as i32;
                        shape.push((mm(a.p.x), mm(a.p.y), mm(a.p.z)));
                    }
                    shape.sort();
                    shapes.insert(shape);
                }
                assert!(
                    shapes.len() >= 4,
                    "{role} district {district} has only {} roof shapes",
                    shapes.len()
                );
            }
        }
    }

    #[test]
    fn the_yard_and_guard_passage_admit_a_tall_player_in_every_turn() {
        let height = 1.86;
        for role in [19, 20] {
            for turn in 0..4 {
                for seed in 0..16 {
                    let mut parts = layout(role, true, seed);
                    for a in &mut parts {
                        a.p = rotate(a.p, turn);
                        a.r = (a.r + turn) % 4;
                    }
                    let check = |foot: Vec3| {
                        let eye = rotate(foot, turn) + Vec3::Y * height;
                        for a in parts.iter().filter(|a| a.k >= 344) {
                            assert!(
                                !furnish::site_blocks(a.site(), true, eye, height),
                                "{role} turn {turn} seed {seed} at {foot:?} hit {a:?}"
                            );
                        }
                    };
                    for i in -47..=47 {
                        let t = i as f32 * 0.1;
                        check(vec3(
                            t,
                            STOREY,
                            if role == 19 || t.abs() > 4.1 {
                                -0.78
                            } else {
                                0.
                            },
                        ));
                        if role == 19 {
                            check(vec3(0., 0., t));
                        } else if t <= 0. {
                            for x in [-BAY, BAY] {
                                check(vec3(x, 0., t));
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn wall_shelters_vary_but_always_cover_the_stair() {
        let mut spans = BTreeSet::new();
        for seed in 0..32 {
            let wall = layout(20, true, seed);
            let roof: Vec<_> = wall.iter().filter(|a| matches!(a.k, 505 | 507)).collect();
            assert!(roof
                .iter()
                .any(|a| furnish::covers(a.site(), vec3(0., STOREY + 1.62, -1.5))));
            spans.insert(roof.len());
        }
        assert_eq!(spans, BTreeSet::from([2, 3]));
    }

    #[test]
    fn tower_profile_adds_a_vault_and_the_gate_keeps_its_lift_pocket() {
        let mut variants = BTreeSet::new();
        for seed in 0..16 {
            let keep = layout(13, true, seed);
            let terrace = keep.iter().filter(|a| a.p.y >= 2. * STOREY && a.p.z >= 1.6);
            let bays = terrace.clone().filter(|a| matches!(a.k, 507 | 517)).count();
            let vault = terrace.filter(|a| a.k == 459).count();
            variants.insert((bays, vault));

            let gate = layout(19, true, seed);
            assert!(gate.iter().any(|a| a.k == 512 && a.p.z > BAY));
            let grille = gate.iter().find(|a| a.k == 433).unwrap();
            for a in gate.iter().filter(|a| a.k >= 344 && a.p.y >= EAVES) {
                let d = rotate(furnish::spec(a.k).dims, a.r).abs();
                let delta = (a.p - grille.p).abs();
                assert!(
                    delta.x >= d.x + 1.2 || delta.z >= d.z + 0.07 || delta.y >= 4.5,
                    "upper gate piece obstructs raised grille {a:?}"
                );
            }
        }
        assert_eq!(variants, BTreeSet::from([(2, 0), (3, 1)]));
    }
}
