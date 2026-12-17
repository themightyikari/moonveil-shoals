use super::*;
mod roofs;

#[derive(Copy, Clone)]
pub(super) struct Style {
    pub(super) floor: usize,
    pub(super) wall: usize,
    pub(super) window: usize,
    door: usize,
    shop: usize,
    pub(super) roof: usize,
}
impl Plan {
    pub(super) fn style(&self) -> Style {
        // Keep materials in families. A richer variant may change the joinery
        // and roof while staying recognisably the same local trade.
        let (floor, wall, window, door, shop, roofs) = match self.role {
            0 => (494, 434, 445, 426, 461, [504, 505, 514]),
            1 => (495, 439, 444, 425, 455, [515, 505, 514]),
            2 => (500, 440, 452, 427, 462, [507, 517, 517]),
            3 => (496, 436, 447, 429, 454, [516, 506, 515]),
            4 => (494, 438, 448, 424, 461, [504, 514, 505]),
            5 => (500, 440, 467, 430, 462, [507, 515, 517]),
            6 => (499, 442, 452, 425, 449, [506, 516, 506]),
            7 => (497, 437, 446, 428, 460, [508, 518, 517]),
            8 => (495, 435, 446, 426, 455, [505, 515, 508]),
            9 => (494, 434, 444, 430, 454, [505, 514, 515]),
            10 => (496, 436, 447, 425, 461, [504, 506, 515]),
            15 => (502, 443, 469, 432, 459, [507, 517, 507]),
            _ => unreachable!(),
        };
        let mut s = Style {
            floor,
            wall,
            window,
            door,
            shop,
            roof: self.choose(1, &roofs),
        };
        if self.rich {
            match self.role {
                0 | 1 | 4 | 8 | 9 | 10 => {
                    s.wall = if self.role == 4 { 436 } else { 435 };
                    s.floor = 495;
                }
                2 | 5 | 15 => {
                    s.wall = 441;
                    s.floor = 502;
                }
                3 | 6 => {
                    s.wall = 442;
                    s.window = 452;
                    s.floor = 496;
                }
                7 => {
                    s.wall = 441;
                    s.floor = 501;
                    s.window = 451;
                }
                _ => {}
            }
        }
        // Keep the shop's trade visible at street level. The surrounding
        // joinery picks up the local materials, with some older houses left.
        if self.choose(610, &[0, 1, 1, 1]) != 0 && !matches!(self.role, 5 | 7 | 15) {
            let (wall, window, shop) = match self.district_style() {
                0 => (436, 447, 454),
                1 => (441, 450, 456),
                2 => (437, 446, 455),
                _ => (434, 444, 461),
            };
            if !matches!(self.role, 2 | 6) {
                s.wall = wall;
            }
            s.window = window;
            if self.role != 6 {
                s.shop = shop;
            }
        }
        s
    }
    pub(super) fn footprint(&self) -> (bool, bool, bool, bool, bool) {
        let tower = matches!(self.role, 5 | 7 | 15) || self.rich && self.role == 3;
        let wide = tower
            || self.rich
            || matches!(self.role, 2 | 3 | 9 | 10)
            || self.choose(2, &[0, 1, 1]) != 0;
        let garden = matches!(self.role, 1 | 4 | 9 | 10);
        let rear = wide && (tower || !garden || self.choose(3, &[0, 1]) == 1);
        let porch = wide && !tower && (garden || self.choose(4, &[0, 1]) == 0);
        (tower, wide, garden, rear, porch)
    }
    pub(super) fn house(&mut self) {
        let s = self.style();
        // A two-bay domestic core with an optional west wing. Returning the
        // street frontage, opening a work yard or adding a gallery changes
        // the footprint without moving the daytime station or the bed.
        let (tower, wide, garden, rear, porch) = self.footprint();
        for x in [0., BAY] {
            for z in [-1.6, 1.6] {
                let inlay = self.rich && matches!(self.role, 3 | 7 | 8 | 10) && x == 0. && z > 0.;
                self.deck(if inlay { 503 } else { s.floor }, x, 0., z)
            }
        }
        self.group(
            0.,
            &[
                (s.door, 0., 3.12, if self.role == 15 { 2 } else { 0 }),
                (s.shop, BAY, 3.12, 0),
                (s.wall, 0., -3.12, 2),
                (s.window, BAY, -3.12, 2),
                (s.wall, EDGE, -1.6, 1),
                (s.window, EDGE, 1.6, 1),
                (if rear && !tower { 454 } else { s.window }, -1.52, -1.6, 3),
                (
                    if wide {
                        if tower {
                            456
                        } else {
                            454
                        }
                    } else {
                        s.window
                    },
                    -1.52,
                    1.6,
                    3,
                ),
            ],
        );
        self.bed(0., -1.56);
        self.station();
        self.storeroom();
        if wide {
            self.deck(s.floor, -BAY, 0., 1.6);
            if rear {
                self.deck(if tower { 500 } else { s.floor }, -BAY, 0., -1.6)
            }
            if tower {
                self.watch(s);
            } else {
                let rail = if garden { 538 } else { 533 };
                let west = if porch { 461 } else { s.window };
                self.add(west, -EDGE, 0., 1.6, 3);
                self.add(if porch { rail } else { s.window }, -BAY, 0., 3.12, 0);
                if rear {
                    self.add(s.wall, -EDGE, 0., -1.6, 3);
                    self.add(s.window, -BAY, 0., -3.12, 2);
                    self.add(if garden { 454 } else { 455 }, -BAY, 0., 0., 0);
                    self.ridge(s.roof, -BAY, EAVES, -1.6, 0, false, true);
                    self.ridge(s.roof, -BAY, EAVES, 1.6, 0, true, false);
                    self.kitchen();
                } else {
                    self.add(rail, -BAY, 0., 0.08, 2);
                    self.add(509, -BAY, EAVES, 1.6, 0);
                }
                let begin = self.parts.len();
                self.common_room();
                // This table group is a single transferable room. Keep the
                // items in order, including all objects resting on the table.
                if self.loft().is_some() {
                    for part in &mut self.parts[begin..] {
                        part.p += vec3(BAY, STOREY, 0.);
                    }
                }
            }
        }
        // Either a continuous street-facing eave or two front gables. The
        // high west tower, where present, closes the end of the lower roof.
        if self.choose(5, &[0, 1]) == 0 && !tower {
            for z in [-1.6, 1.6] {
                self.ridge(s.roof, 0., EAVES, z, 1, false, true);
                self.ridge(s.roof, BAY, EAVES, z, 1, true, false)
            }
        } else {
            self.ridge(s.roof, 0., EAVES, -1.6, 0, false, true);
            self.ridge(s.roof, 0., EAVES, 1.6, 0, true, false);
            if tower && self.role != 5 && self.role != 15 {
                self.add(509, BAY, EAVES, 1.6, 0);
                self.add(509, BAY, EAVES, -1.6, 0);
            } else {
                self.ridge(s.roof, BAY, EAVES, -1.6, 0, false, true);
                self.ridge(s.roof, BAY, EAVES, 1.6, 0, true, false);
            }
        }
        self.frontage(wide);
    }
    fn frontage(&mut self, wide: bool) {
        // Street furniture belongs on the soil beside the raised shop floor.
        // Leave enough space between the lantern and the first post for both
        // leaves of the widest yard gate to swing out into the street.
        let grade = -0.18;
        let (post, tie, spar) = match self.role {
            2 | 5 | 15 => (478, 490, 492),
            7 | 8 => (480, 491, 492),
            0 | 1 | 3 | 10 => (475, 487, 486),
            _ => (474, 485, 484),
        };
        let sig = match self.role {
            0 => 420,
            3 | 5 | 7 | 8 | 15 => 421,
            4 | 9 => 422,
            _ => 423,
        };
        self.parts
            .push(Part::sign(sig, BAY, grade, 3.82, 0, NAMES[self.role]));
        self.add(
            78,
            -1.77,
            grade,
            if self.role == 15 { 3.83 } else { 4.05 },
            0,
        );
        if self.rich || matches!(self.role, 0 | 3 | 6 | 7 | 10) {
            // A projecting pair of joists ties the shopfront into the lintel.
            for x in [1.95, 4.45] {
                self.add(post, x, grade, 4.375, 0);
                self.add(spar, x, grade + EAVES, 4., 1);
            }
            self.add(tie, BAY, grade + EAVES + 0.24, 4.375, 0);
        }
        if !wide {
            return;
        }
        let x = -3.45;
        let z = 4.082;
        match self.role {
            2 | 5 | 15 => self.group(grade, &[(43, -3.96, z, 0), (45, -2.715, z, 0)]),
            3 => self.add(356, x, grade, z, 0),
            9 => self.add(42, x, grade, z, 0),
            _ => {
                let (left, right) = match self.role {
                    0 => (396, 368),
                    1 => (382, 384),
                    4 => (390, 389),
                    6 => (394, 381),
                    7 | 8 => (410, 405),
                    _ => (389, 392),
                };
                self.add(345, x, grade, z, 0);
                self.group(
                    grade + 0.93,
                    &[(left, x - 0.4, z, 0), (right, x + 0.4, z, 0)],
                );
            }
        }
    }
    fn watch(&mut self, s: Style) {
        let mage = self.role == 7;
        let tavern = self.role == 3;
        let hall = self.role == 5;
        let stone = if mage {
            441
        } else if hall {
            436
        } else {
            s.wall
        };
        let window = if mage {
            451
        } else if tavern || hall {
            447
        } else {
            467
        };
        self.group(
            0.,
            &[
                (stone, -EDGE, -1.6, 3),
                (window, -EDGE, 1.6, 3),
                (window, -BAY, -3.12, 2),
                (s.window, -BAY, 3.12, 0),
            ],
        );
        // Stair well in the back half of the tower. Both floors have a
        // clear access path beside the rungs from the east arch.
        self.climb(-3.72, 0., 0., true);
        self.deck(s.floor, -BAY, STOREY, 1.6);
        let front = if mage {
            460
        } else if tavern {
            455
        } else if hall {
            454
        } else {
            469
        };
        self.group(
            STOREY,
            &[
                (window, -EDGE, 1.6, 3),
                (front, -BAY, 3.12, 0),
                (if mage { 450 } else { window }, -1.6, 1.6, 1),
                (stone, -EDGE, -1.6, 3),
                (window, -BAY, -3.12, 2),
                (stone, -1.6, -1.6, 1),
            ],
        );
        self.add(79, -4.036, STOREY, 2.25, 0);
        if mage || tavern || hall {
            let roof = if hall { 516 } else { s.roof };
            self.ridge(roof, -BAY, STOREY + EAVES, 1.6, 0, true, false);
            self.ridge(roof, -BAY, STOREY + EAVES, -1.6, 0, false, true);
            if hall {
                self.add(533, -BAY, STOREY, 2.73, 0);
                self.add(46, -2.28, STOREY, 1.35, 3);
            } else if tavern {
                self.add(416, -2.48, STOREY, 1.52, 3);
            } else {
                self.add(419, -2.27, STOREY, 1.73, 3);
            }
        } else {
            self.deck(500, -BAY, STOREY * 2., -1.6);
            self.climb(-2.44, STOREY, 0., false);
            for (z, turn) in [(-1.6, 2), (1.6, 0)] {
                self.add(464, -EDGE, 2. * STOREY - 0.012, z, 3);
                self.add(464, -1.6, 2. * STOREY - 0.012, z, 1);
                self.add(
                    466,
                    -BAY,
                    2. * STOREY,
                    if z < 0. { -3.12 } else { 3.12 },
                    turn,
                );
            }
            // Header over the well carries the front parapet. Keep the tile
            // above the ladder open for a full 2.66 m of headroom.
            self.add(490, -BAY, STOREY * 2. - 0.24, 3.12, 0);
            for x in [-EDGE, -1.6] {
                self.add(490, x, STOREY * 2. - 0.234, 1.6, 1)
            }
        }
    }
}

impl Plan {
    pub(super) fn player_house(&mut self) {
        // A two-bay house overlooking the court. Join both rooms without a
        // partition so the bed, chest and stand are visible from the entry.
        for x in [-1.6, 1.6] {
            for z in [-1.6, 1.6] {
                self.deck(495, x, 0., z);
                self.add(
                    if z > 0. { 447 } else { 436 },
                    x.signum() * 3.12,
                    0.,
                    z,
                    if x > 0. { 1 } else { 3 },
                );
            }
            self.add(if x < 0. { 436 } else { 446 }, x, 0., -3.12, 2);
            self.add(if x < 0. { 447 } else { 429 }, x, 0., 3.12, 0);
            self.ridge(516, x, EAVES, -1.6, 0, false, true);
            self.ridge(516, x, EAVES, 1.6, 0, true, false);
        }
        self.group(
            0.,
            &[
                (357, -1.78, -1.61, 0),
                (359, -0.42, -2.36, 0),
                (361, 1.39, -2.42, 0),
                (furnish::ARMOUR_STAND, 2.50, -0.97, 3),
                (360, 2.44, 0.64, 3),
                (356, -2.42, 1.42, 1),
                (344, -1.12, 1.43, 1),
                (355, -0.19, 1.73, 3),
            ],
        );
        self.add(411, -0.42, 0.68, -2.36, 0);
        self.group(
            0.82,
            &[
                (404, -1.07, 0.84, 1),
                (412, -1.23, 2.17, 1),
                (367, -0.88, 1.58, 0),
                (405, -1.35, 1.39, 1),
            ],
        );
        self.parts
            .push(Part::sign(421, -1.37, -0.18, 3.68, 0, "Your home"));
        self.add(78, -2.73, -0.18, 3.72, 0);
    }
}
