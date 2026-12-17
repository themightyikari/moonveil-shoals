// A stage grows beneath a complete roof tile. Exposed edges carry the
// masonry, and a shared edge opens into the next bay. Heights are local
// to the existing eaves so stair landings never move.
#[derive(Clone, Copy)]
enum Stage {
    Lantern,
    Belfry,
    Battery,
    Gallery,
}

impl Stage {
    fn panel(self, district: usize, face: u8) -> usize {
        match self {
            Self::Lantern => {
                if face % 2 == 0 {
                    451
                } else {
                    450
                }
            }
            Self::Belfry => [460, 450, 458, 450][face as usize],
            Self::Battery => {
                if face % 2 == 1 {
                    467
                } else {
                    [469, 450, 453, 468][district]
                }
            }
            Self::Gallery if face % 2 == 1 => [447, 450, 453, 444][district],
            Self::Gallery => [454, 456, 459, 461][district],
        }
    }
}

impl Plan {
    fn fort_profile(&mut self) {
        let side = if self.choose(611, &[0, 1]) == 0 {
            -1.
        } else {
            1.
        };
        let style = self.district_style();
        let form = (self.choose(612, &[0, 1, 2, 3, 4, 5]) + style) % 6;
        match self.role {
            11 | 12 => {
                // A west belfry, a central lantern, an east transept, or
                // a raised choir. The low west aisle stays under its beams.
                let bell = if self.role == 11 { BAY } else { side * BAY };
                match form {
                    0 => self.raise_bays(&[(bell, BAY)], Stage::Belfry),
                    1 => self.raise_bays(&[(0., 0.)], Stage::Lantern),
                    2 => self.raise_bays(&[(0., -BAY), (BAY, -BAY)], Stage::Lantern),
                    3 => self.raise_bays(&[(0., BAY), (0., 0.)], Stage::Lantern),
                    4 => self.raise_bays(&[(0., 0.), (BAY, 0.), (0., -BAY)], Stage::Lantern),
                    _ => {
                        self.raise_bays(&[(bell, BAY)], Stage::Belfry);
                        self.raise_bays(&[(0., -BAY)], Stage::Lantern);
                    }
                }
            }
            13 => {
                // Select complete adjoining bays from the rear block. The
                // front parapet remains the limit of the audience gallery.
                let end = side * BAY;
                let corner = section("castlewall_corner_90");
                let tee = section("wall_interior_t");
                let mut seats = vec![(end, -BAY)];
                match form {
                    0 => (),
                    1 => seats.push((-end, -BAY)),
                    2 => seats.push((end, 0.)),
                    3 => {
                        // One return in each arm of the 90 degree corner.
                        if corner.fits('E', section("castle_wall_inside_90"), 'W') {
                            seats.extend([(end, 0.), (0., -BAY)]);
                        }
                    }
                    4 => {
                        seats.push((0., -BAY));
                        // The authored T is offset from its bearing. Locate
                        // the branch from the mating face and snap to tile.
                        if let Some((at, _)) =
                            tee.attach('E', section("wall_interior_arch_crossing"), 'N')
                        {
                            let arm = tee.seat.project(at, Vec3::ZERO, 0, GRID);
                            let row = (arm.z / BAY).round() * BAY;
                            seats.extend([(-end, -BAY), (0., row - BAY)]);
                        }
                    }
                    _ => seats.extend([(-end, -BAY), (end, 0.), (-end, 0.)]),
                }
                // The openings face the first landing. Keep the centre
                // bay free for a stair up to the rear lookout.
                let crossing = seats.contains(&(0., 0.));
                if crossing {
                    self.hall_archways();
                }
                self.raise_bays(&seats, Stage::Battery);
                if !seats.contains(&(0., -BAY)) || crossing {
                    self.raise_bays(&[(0., -BAY)], Stage::Gallery);
                }
                if !seats.contains(&(0., -BAY)) {
                    self.add(473, 0., 2. * STOREY, -3.96, 2);
                }
                if !crossing {
                    self.hall_archways();
                    self.raise_bays(&[(0., 0.)], Stage::Gallery);
                }
                self.climb(0., STOREY, -BAY * 0.5, false);
            }
            14 => {
                // Two diagonal corners are grates admitting daylight into
                // cells below. Only the other two can carry watch shelters.
                self.corner_shelter(side);
                if form % 2 == 0 {
                    self.corner_shelter(-side);
                }
                if form >= 2 {
                    self.raise_bays(
                        &[(0., 0.)],
                        if form < 4 {
                            Stage::Gallery
                        } else {
                            Stage::Battery
                        },
                    );
                }
            }
            19 => {
                // The upper gate is a pair of independent flanking towers.
                // Their supports sit on the side walls, outside the lift.
                if form != 0 {
                    self.gate_tower(
                        side,
                        if form == 2 {
                            Stage::Gallery
                        } else {
                            Stage::Battery
                        },
                    );
                }
                if form >= 3 {
                    self.gate_tower(-side, Stage::Battery);
                }
                if form == 5 {
                    self.raise_bays(&[(side * BAY, BAY * 0.5)], Stage::Gallery);
                }
            }
            20 => {
                // Turn the straight walk into the yard at either end,
                // leaving the middle bay reserved for the stair.
                if form != 0 {
                    self.wall_return(side);
                }
                if form == 4 {
                    self.wall_return(-side);
                }
                if form >= 3 {
                    self.raise_bays(
                        &[(0., 0.)],
                        if form == 5 {
                            Stage::Battery
                        } else {
                            Stage::Gallery
                        },
                    );
                }
            }
            _ => unreachable!(),
        }
    }

    fn hall_archways(&mut self) {
        for x in [-1.6, 1.6] {
            self.add(463, x, STOREY, 0., 1);
        }
    }

    fn gate_tower(&mut self, side: f32, stage: Stage) {
        let cap = section("castle_topper");
        let Some((span, _)) = cap.attach('E', cap, 'W') else {
            return;
        };
        let x = side * span.x * GRID;
        let sill = STOREY + EAVES;
        // Carry the new deck level with the original longitudinal ties.
        self.add(489, x, sill, 3.12, 0);
        self.add(489, side * EDGE, sill, BAY * 0.5, 1);
        self.add(489, x, sill, 0., 0);
        self.raise_bays(&[(x, BAY * 0.5)], stage);
    }

    fn wall_return(&mut self, side: f32) {
        let turn = section("castle_wall_inside_90");
        // The inside corner's connectors are one half-run apart in
        // both axes. The open side faces the companion stair.
        let x = side * turn.width * 0.5 * GRID;
        let z = -turn.depth * 0.5 * GRID;
        self.deck(500, x, 0., z);
        // Set the back arch just inside the return's end post.
        self.add(462, x - side * 0.04, 0., -EDGE, 2);
        self.add(456, side * EDGE, 0., z, if side > 0. { 1 } else { 3 });
        self.add(454, side * 1.6, 0., z, if side > 0. { 3 } else { 1 });
        self.add(
            if self.district_style() == 0 { 519 } else { 509 },
            x,
            EAVES,
            z,
            0,
        );
    }

    fn corner_shelter(&mut self, side: f32) {
        let x = side * BAY;
        let stack = section(if self.district_style() == 2 {
            "4_stack"
        } else {
            "4stack"
        });
        let Some((interval, _)) = stack.attach('E', section("4stack"), 'W') else {
            return;
        };
        let span = interval.x * 0.5 * GRID;
        let post = if stack.count("blackmarble_floor") > 0 {
            482
        } else {
            478
        };
        for z in [x - span, x + span] {
            for dx in [-span, span] {
                self.add(post, x + dx, STOREY, z, 0);
            }
            self.add(490, x, STOREY + EAVES, z, 0);
        }
        self.add(519, x, STOREY + EAVES + 0.24, x, 0);
    }

    fn raise_bays(&mut self, centres: &[(f32, f32)], stage: Stage) {
        let style = self.district_style();
        let old = self.parts.len();
        for &(x, z) in centres {
            let panel = self.parts[..old]
                .iter()
                .position(|a| {
                    matches!(a.k,504..=509 | 514..=519)
                        && (a.p.x - x).abs() < 0.01
                        && (a.p.z - z).abs() < 0.01
                })
                .expect("tower seat needs an existing roof");
            let roof = self.parts[panel].clone();
            let y = roof.p.y;
            // The gate ties run above the original eaves. Higher stages
            // already land on the new ring and need no further packing.
            let ties = if self.role == 19 && y < 2. * STOREY {
                0.24
            } else {
                0.
            };
            let deck = y + ties + 0.16;
            let head = deck + EAVES;
            self.parts[panel].p.y = head;
            for a in &mut self.parts[..old] {
                if matches!(a.k, 513 | 523)
                    && (a.p.y - y).abs() < 0.01
                    && (a.p.x - x).abs() < 1.5
                    && (a.p.z - z).abs() < 1.5
                {
                    a.p.y = head;
                }
            }
            let floor = match stage {
                Stage::Lantern | Stage::Belfry => 525,
                Stage::Gallery => 496,
                Stage::Battery => {
                    if style == 2 {
                        502
                    } else {
                        500
                    }
                }
            };
            if self.role == 13 && x == 0. && z == 0. {
                // Two ties on the side lancets carry the ridge across the
                // open well. The terrace parapet already guards the front.
                for end in [-1.45, 1.45] {
                    self.add(489, 0., y + EAVES, end, 0);
                }
                for r in [1, 3] {
                    self.add(
                        stage.panel(style, r),
                        if r == 1 { 1.39 } else { -1.39 },
                        y,
                        0.,
                        r,
                    );
                }
                continue;
            }
            self.deck(floor, x, deck, z);
            for r in 0..4 {
                let dir = rotate(Vec3::Z, r);
                let neighbour = roof.p + dir * BAY;
                if centres
                    .iter()
                    .any(|&(u, v)| (u - neighbour.x).abs() < 0.01 && (v - neighbour.z).abs() < 0.01)
                {
                    continue;
                }
                let k = if self.role == 13
                    && x == 0.
                    && z == -BAY
                    && r == 0
                    && deck < 3. * STOREY - 0.1
                    && matches!(stage, Stage::Battery)
                {
                    463
                } else {
                    stage.panel(style, r)
                };
                let inset = if self.role == 13 && r == 0 && z == 0. {
                    // Keep the south face behind the existing merlons.
                    1.02
                } else {
                    BAY * 0.5 - furnish::spec(k).dims.z
                };
                let p = roof.p + dir * inset;
                // The east transept can meet the back of the original
                // belfry. Both rooms share that full-height lancet.
                let seam = (roof.p + dir * (BAY * 0.5)).with_y(deck);
                let shared = self.parts[..old].iter().any(|a| {
                    matches!(a.k, 434..=453) && a.r % 2 == r % 2 && (a.p - seam).length() < 0.02
                });
                if !shared {
                    self.add(k, p.x, deck, p.z, r);
                }
                if !matches!(roof.k, 509 | 519) && r % 2 == roof.r % 2 {
                    // A split ridge exposes a new triangle at the high end.
                    let end = roof.p + dir * 1.47;
                    if !self.parts[..old].iter().any(|a| {
                        matches!(a.k, 513 | 523) && (a.p - end.with_y(head)).length() < 0.01
                    }) {
                        self.add(if roof.k >= 514 { 523 } else { 513 }, end.x, head, end.z, r);
                    }
                }
            }
        }
    }
}
