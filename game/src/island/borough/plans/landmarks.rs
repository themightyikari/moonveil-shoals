use super::*;
include!("stronghold.rs");
impl Plan {
    pub(super) fn landmark(&mut self) {
        let sacred = self.role < 13;
        let cathedral = self.role == 12;
        let keep = self.role == 13;
        let gaol = self.role == 14;
        let wall = if cathedral {
            441
        } else if sacred {
            439
        } else if keep {
            440
        } else {
            443
        };
        let window = if cathedral {
            450
        } else if sacred {
            447
        } else if keep {
            451
        } else {
            453
        };
        let floor = if cathedral {
            501
        } else if keep {
            496
        } else if gaol {
            502
        } else {
            500
        };
        for x in [-BAY, 0., BAY] {
            for z in [-BAY, 0., BAY] {
                let aisle = sacred && x == 0. && (z <= 0. || cathedral);
                self.deck(if aisle { 503 } else { floor }, x, 0., z);
            }
            let back = if x == BAY && !gaol { -4.62 } else { -EDGE };
            self.add(if x == 0. && sacred { 451 } else { wall }, x, 0., back, 2);
        }
        for d in [-1., 1.] {
            let side = if d < 0. { 3 } else { 1 };
            self.group(
                0.,
                &[
                    (wall, d * EDGE, -BAY, side),
                    (window, d * EDGE, 0., side),
                    (if gaol { 469 } else { window }, d * EDGE, BAY, side),
                    (window, d * BAY, if d > 0. { 4.10 } else { EDGE }, 0),
                ],
            );
        }
        self.add(
            match self.role {
                11 => 429,
                12 | 13 => 432,
                _ => 530,
            },
            0.,
            0.,
            EDGE,
            2,
        );
        self.bed(-BAY, -3.16);
        self.station();
        // The notice board stands in a recess beside the entrance. Keep
        // the lettering on the street side of the window and its tracery.
        self.sign(if sacred { 420 } else { 421 }, 3.16, 4.56);
        self.add(78, -0.94, 0., 2.65, 0);
        self.add(78, 0.94, 0., 2.65, 0);
        self.add(
            if gaol {
                526
            } else {
                if sacred {
                    441
                } else {
                    437
                }
            },
            -BAY,
            0.,
            1.6,
            0,
        );
        self.add(
            if gaol {
                530
            } else if sacred {
                458
            } else {
                459
            },
            -1.6,
            0.,
            BAY,
            if gaol { 3 } else { 1 },
        );
        if !gaol {
            self.add(if sacred { 458 } else { 459 }, 1.6, 0., BAY, 3);
        }
        // Door into the resident's chamber is offset from the street so the
        // altar or interrogation table stays at the far end of the aisle.
        self.add(if sacred { 458 } else { 454 }, -1.60, 0., -1.73, 1);
        self.group(0., &[(360, -3.88, -0.4, 1), (361, -2.98, 0.94, 2)]);
        if gaol {
            self.prison();
        } else {
            // Leave the stair well open above the southeast corner. The
            // upper walk doubles as a choir loft or the keep's audience hall.
            self.climb(BAY, 0., -1.6, true);
            if sacred {
                self.sanctuary(cathedral)
            } else {
                self.keep()
            }
        }
        self.add(if sacred { 481 } else { 478 }, 1.60, 0., 4.31, 0);
    }
    fn sanctuary(&mut self, grand: bool) {
        let bronze = if grand { 491 } else { 489 };
        self.counter(344, 0., -3.78, 370, 405);
        for x in [-1.43, 1.43] {
            self.add(75, x, 0., -3.58, 0);
        }
        self.group(
            0.,
            &[
                (356, -3.26, 2.30, 0),
                (419, -3.94, 3.53, 1),
                (356, 2.95, 2.96, 0),
            ],
        );
        // Build the choir loft across the entrance. The nave stays open from
        // the flagstones up to the roof, including both rows of high windows.
        for x in [-BAY, 0., BAY] {
            self.deck(501, x, STOREY, BAY);
            self.add(if x == 0. { 451 } else { 450 }, x, STOREY, EDGE, 0);
            if x != BAY {
                self.add(473, x, STOREY, 1.6, 2)
            }
        }
        self.deck(501, BAY, STOREY, 0.);
        self.add(473, 1.60, STOREY, 0., 3);
        self.add(450, EDGE, STOREY, 0., 1);
        self.add(441, EDGE, STOREY, -BAY, 1);
        self.add(450, BAY, STOREY, -EDGE, 2);
        self.add(419, 0., STOREY, 3.925, 2);
        for s in [-1., 1.] {
            self.add(450, s * EDGE, STOREY, BAY, if s > 0. { 1 } else { 3 });
            self.add(bronze, s * 1.6, EAVES, 0., 1);
            self.add(bronze, s * 1.6, EAVES, -BAY, 1);
            self.add(450, s * 1.6, STOREY, -BAY, if s > 0. { 1 } else { 3 });
            if s < 0. {
                self.add(450, -1.6, STOREY, 0., 3)
            }
        }
        self.add(bronze, 0., EAVES, -EDGE, 0);
        self.add(451, 0., STOREY, -EDGE, 2);
        let cap = if grand {
            518
        } else {
            self.choose(8, &[516, 515])
        };
        for z in [-BAY, 0., BAY] {
            self.ridge(cap, 0., STOREY + EAVES, z, 0, z == BAY, z == -BAY);
        }
        for x in [-BAY, BAY] {
            let y = if x < 0. { EAVES } else { STOREY + EAVES };
            let aisle_cap = if grand { 507 } else { 506 };
            self.ridge(aisle_cap, x, y, 0., 0, true, false);
            self.ridge(aisle_cap, x, y, -BAY, 0, false, true);
            // One belfry for a village chapel. Paired taller spires in a city.
            let mut upper = STOREY + EAVES;
            if x < 0. {
                self.add(450, x, STOREY, 1.6, 2)
            }
            if grand || x < 0. {
                self.deck(501, x, STOREY * 2., BAY);
                let mut bells = STOREY * 2.;
                if grand {
                    // The extra stage puts the open belfries above the high
                    // copper ridge and lines a stained window up beneath each.
                    self.group(
                        bells,
                        &[
                            (451, x, EDGE, 0),
                            (450, x, 1.6, 2),
                            (450, x - 1.34, BAY, 3),
                            (450, x + 1.34, BAY, 1),
                        ],
                    );
                    bells += STOREY;
                    upper += STOREY;
                    self.deck(501, x, bells, BAY);
                }
                self.group(
                    bells,
                    &[
                        (460, x, EDGE, 0),
                        (458, x, 1.6, 2),
                        (458, x - 1.34, BAY, 3),
                        (458, x + 1.34, BAY, 1),
                        (78, x, BAY, 0),
                    ],
                );
                upper += STOREY;
            }
            self.add(519, x, upper, BAY, 0);
        }
    }
    fn keep(&mut self) {
        self.group(
            0.,
            &[
                (356, 0., -3.80, 0),
                (482, -1.41, -3.98, 0),
                (482, 1.41, -3.98, 0),
                (416, 3.36, 2.78, 3),
                (419, -3.1, 3.98, 2),
            ],
        );
        self.counter(344, -3.2, 2.49, 372, 398);
        for x in [-BAY, 0., BAY] {
            for z in [-BAY, 0., BAY] {
                if !(x > 0. && z < 0.) {
                    self.deck(if x == 0. { 503 } else { 500 }, x, STOREY, z)
                }
            }
            self.add(if x == 0. { 451 } else { 467 }, x, STOREY, -EDGE, 2);
            self.add(if x == 0. { 460 } else { 469 }, x, STOREY, EDGE, 0);
        }
        for x in [-EDGE, EDGE] {
            let r = if x > 0. { 1 } else { 3 };
            for z in [-BAY, 0., BAY] {
                self.add(if z == 0. { 450 } else { 468 }, x, STOREY, z, r)
            }
        }
        self.add(473, 0., STOREY, 4.04, 0);
        self.group(
            STOREY,
            &[
                (356, -3.20, -3.79, 0),
                (419, -3.94, -0.82, 1),
                (344, -3.19, -2.46, 0),
                (361, 3.68, 3.53, 3),
                (78, -2.61, 3.57, 0),
            ],
        );
        self.group(
            STOREY + 0.82,
            &[
                (385, -3.78, -2.41, 0),
                (398, -3.31, -2.46, 0),
                (370, -2.66, -2.41, 0),
            ],
        );
        for x in [-BAY, 0., BAY] {
            self.ridge(517, x, STOREY + EAVES, -BAY, 0, false, true);
            self.ridge(517, x, STOREY + EAVES, 0., 0, true, false);
            self.deck(500, x, 2. * STOREY, BAY);
            self.add(466, x, 2. * STOREY, EDGE, 0);
            self.add(464, x, 2. * STOREY, 1.60, 2);
        }
        // Bed the returns into the deck. Their coping then sits just below
        // the end caps on the adjoining parapets.
        self.add(466, EDGE, 2. * STOREY - 0.012, BAY, 1);
        self.add(466, -EDGE, 2. * STOREY - 0.012, BAY, 3);
    }
    fn prison(&mut self) {
        // Prisoners have separated cells and a covered inspection walk.
        self.group(
            0.,
            &[
                (530, 1.60, -BAY, 1),
                (526, BAY, -1.60, 0),
                (62, -3.56, BAY, 0),
                (49, 3.71, 2.89, 3),
                (354, 0., -2.96, 2),
                (79, 0.86, -3.29, 0),
            ],
        );
        self.counter(362, 0., -3.882, 404, 386);
        // Empty stocks in the barred rear room. Two banded work blocks
        // support oak rails. The four crosspieces leave three open slots.
        // The double gate folds against the walls, clear of the frame.
        self.group(
            0.,
            &[
                (346, 2.65, -2.76, 0),
                (346, 3.83, -2.76, 0),
                (355, 3.24, -3.76, 0),
                (79, 3.98, -3.82, 0),
                (365, 2.35, -3.6, 0),
            ],
        );
        self.add(484, 3.24, 0.86, -2.53, 0);
        for dx in [-0.655, -0.23, 0.23, 0.655] {
            self.add(484, 3.24 + dx, 1.10, -3.16, 1);
        }
        self.add(484, 3.24, 1.34, -2.53, 0);
        for x in [-BAY, 0., BAY] {
            for z in [-BAY, 0., BAY] {
                self.deck(
                    if (x < 0. && z > 0.) || (x > 0. && z < 0.) {
                        524
                    } else {
                        502
                    },
                    x,
                    STOREY,
                    z,
                );
            }
            for d in [-1., 1.] {
                self.add(
                    if x == 0. { 464 } else { 466 },
                    x,
                    STOREY,
                    d * EDGE,
                    if d > 0. { 0 } else { 2 },
                );
                self.add(527, d * EDGE, STOREY, x, if d > 0. { 1 } else { 3 });
            }
        }
    }
}
