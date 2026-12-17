use super::*;
impl Plan {
    pub(super) fn garden(&mut self) {
        // The side beds are bare soil. Crops are real garden sites with a
        // central walk and a cross path between the four planted plots.
        for z in [-BAY, 0., BAY] {
            self.deck(if self.rich { 499 } else { 500 }, 0., 0., z);
            self.add(528, -EDGE, 0., z, 3);
            self.add(538, EDGE, 0., z, 1);
        }
        for x in [-BAY, BAY] {
            self.add(538, x, 0., -EDGE, 2);
            self.add(528, x, 0., EDGE, 0);
        }
        self.add(455, 0., 0., EDGE, 0);
        self.add(538, 0., 0., -EDGE, 2);
        self.sign(422, 0., -3.94);
        self.group(0., &[(44, 2.73, 0., 3), (47, -3.1, 0., 1)]);
        let herbs = [157, 158, 160, 161, 162];
        let food = [151, 152, 153, 157, 159];
        for s in [-1., 1.] {
            for i in 0..4 {
                let z = [-3.53, -1.94, 1.92, 3.52][i];
                let root = self.choose(41 + i as u64, &food);
                let herb = self.choose(51 + i as u64, &herbs);
                self.add(
                    if i == 0 {
                        if s < 0. {
                            151
                        } else {
                            152
                        }
                    } else {
                        root
                    },
                    s * 2.42,
                    0.,
                    z,
                    0,
                );
                self.add(
                    if i == 0 && self.rich {
                        if s < 0. {
                            154
                        } else {
                            155
                        }
                    } else {
                        herb
                    },
                    s * 3.88,
                    0.,
                    z,
                    0,
                );
            }
        }
    }
    pub(super) fn ruin(&mut self) {
        let arms = self.role == 18;
        let sign = if self.choose(11, &[0, 1]) == 0 {
            -1.
        } else {
            1.
        };
        let stand = sign * BAY;
        let opening = if sign > 0. { 1 } else { 3 };
        let side = (opening + 2) % 4;
        let (floor, wall, cap, remnant) = if arms {
            (502, 443, 466, 543)
        } else {
            (500, 440, 464, 540)
        };
        // One surviving room and the trace of a second one. The breach
        // continues from the missing roof into the outer wall and garden.
        for x in [0., stand] {
            for z in [-1.6, 1.6] {
                self.deck(floor, x, 0., z)
            }
        }
        self.deck(500, -stand, 0., -1.6);
        self.group(
            0.,
            &[
                (if arms { 459 } else { 462 }, 0., 3.12, 0),
                (wall, 0., -3.12, 2),
                (wall, stand, -3.12, 2),
                (if arms { 469 } else { 444 }, EDGE * sign, -1.6, opening),
                (remnant, EDGE * sign, 1.6, opening),
                (cap, stand, 3.12, 0),
                (remnant, -stand, -3.12, 2),
                (cap, -sign * EDGE, -1.6, side),
                (remnant, -1.52 * sign, 1.6, side),
                (462, stand, 0., 0),
                (49, stand, -2.27, 0),
                (75, stand * 0.68, -1.12, 0),
                (159, -stand, 1.16, 0),
                (161, -stand * 1.22, 2.24, 0),
            ],
        );
        if arms {
            self.group(
                0.,
                &[
                    (46, sign * 3.95, 1.52, side),
                    (26, sign * 2.17, 1.58, opening),
                    (45, -stand, -1.24, 0),
                    (481, -sign * 1.58, -2.59, 0),
                ],
            );
            self.deck(525, stand, STOREY, -1.6);
            self.add(466, stand, STOREY, -3.12, 2);
        } else {
            self.add(509, stand, EAVES, -1.6, 0);
            self.group(
                0.,
                &[
                    (361, stand, 2.36, 2),
                    (76, -stand, -1.42, 0),
                    (474, sign * 1.6, -2.59, 0),
                ],
            );
        }
    }
    pub(super) fn gate(&mut self) {
        for x in [-BAY, 0., BAY] {
            for z in [-1.6, 1.6] {
                self.deck(if x == 0. { 503 } else { 500 }, x, 0., z)
            }
            self.deck(500, x, STOREY, -1.6);
            self.add(464, x, STOREY, -3.12, 2);
        }
        // The front grille has an open pocket to lift into. The bridge crosses
        // behind it and carries the wall walk between the two flanking towers.
        self.group(
            0.,
            &[
                (433, 0., 3.12, 0),
                (460, 0., 0., 0),
                (456, 0., -3.12, 2),
                (469, -BAY, 3.12, 0),
                (469, BAY, 3.12, 0),
                (432, -BAY, -3.12, 2),
                (459, BAY, -3.12, 2),
                (441, -1.6, 1.6, 1),
                (456, 1.6, 1.6, 3),
                (458, -1.6, -1.6, 1),
                (443, 1.6, -1.6, 3),
            ],
        );
        for s in [-1., 1.] {
            let r = if s < 0. { 3 } else { 1 };
            self.add(443, s * EDGE, 0., 1.6, r);
            self.add(456, s * EDGE, 0., -1.6, r);
            self.group(
                STOREY,
                &[
                    (468, s * BAY, 3.12, 0),
                    (467, s * EDGE, 1.6, r),
                    (441, s * 1.6, 1.6, (r + 2) % 4),
                    (456, s * BAY, 0., 0),
                    // Continue the wall walk through both sides of the gate.
                    (463, s * EDGE, -1.6, r),
                ],
            );
            self.add(
                if self.rich { 519 } else { 509 },
                s * BAY,
                STOREY + EAVES,
                1.6,
                0,
            );
        }
        self.climb(3.68, 0., 0., false);
        self.deck(500, -BAY, STOREY, 1.6);
        self.add(466, 0., STOREY, 0., 0);
        self.add(78, -4.02, STOREY, 1.48, 1);
        self.add(78, 0., STOREY, -2.62, 1);
        self.group(
            0.,
            &[
                (46, -4., 1.6, 1),
                (49, -2.88, 2.34, 2),
                (79, -2.18, 0.86, 0),
            ],
        );
        self.sign(422, -2.84, 0.13);
    }
    pub(super) fn curtain(&mut self) {
        // A covered guard passage through the depth of the wall, with a
        // continuous parapet above and the end bays open to adjacent towers.
        let wall = if self.rich { 441 } else { 440 };
        let loop_hole = self.choose(12, &[467, 468, 469]);
        for x in [-BAY, 0., BAY] {
            self.deck(500, x, 0., 0.);
            self.deck(500, x, STOREY, 0.);
            self.add(if x == 0. { loop_hole } else { wall }, x, 0., 1.42, 0);
            if x != 0. {
                self.add(462, x, 0., -1.42, 2)
            }
            self.add(if x == 0. { 466 } else { 464 }, x, STOREY, 1.42, 0);
            if x != 0. {
                self.add(540, x, STOREY, -1.42, 2)
            }
        }
        self.add(456, -EDGE, 0., 0., 3);
        self.add(456, EDGE, 0., 0., 1);
        // Hang the lamps along the parapet. Keep even the brackets out of the walking line.
        self.add(78, -BAY, STOREY, 1.02, 1);
        self.add(78, BAY, STOREY, 1.02, 3);
        // Exterior ladder accessible from the enclosed side of the wall.
        self.climb(0., 0., -1.60, true);
    }
}
