use super::*;

// The lot origin sits just above the town terrace. Sink feet slightly so
// slender legs and sacks make contact even at the bottom of the paving relief.
const SOIL: f32 = -0.18;

impl Plan {
    pub(super) fn courtyard(&mut self, index: usize) {
        // Castle streets are narrow. Keep even the largest base within a metre.
        match index % 8 {
            0 | 3 | 6 => self.add(
                self.choose(60 + (index % 8) as u64, &[158, 162]),
                0.,
                SOIL,
                0.,
                0,
            ),
            1 | 5 => self.add(78, 0., SOIL, 0., (index % 4) as u8),
            2 | 7 => {
                self.add(346, 0., SOIL, 0., 0);
                self.add(
                    if index % 8 == 2 { 412 } else { 393 },
                    0.,
                    SOIL + 0.86,
                    0.,
                    0,
                );
            }
            _ => {
                self.add(481, 0., SOIL, 0., 0);
                self.add(75, 0., SOIL + EAVES, 0., 0);
            }
        }
    }

    pub(super) fn market(&mut self, index: usize) {
        // Each corner has its own display. Leave the cross streets clear.
        match index % 4 {
            0 => {
                self.group(
                    SOIL,
                    &[
                        (414, 0., -0.42, 0),
                        (387, 0.36, 0.94, 0),
                        (158, 0.88, 0.82, 0),
                    ],
                );
                self.parts.push(Part::sign(
                    423,
                    -0.66,
                    SOIL,
                    0.96,
                    0,
                    if self.choose(61, &[0, 1]) == 0 {
                        "Spice Market"
                    } else {
                        "Spices and Oils"
                    },
                ));
            }
            1 => {
                self.group(
                    SOIL,
                    &[
                        (356, 0., -1.08, 0),
                        (344, 0., -0.09, 0),
                        (355, -0.70, 0.93, 2),
                        (355, 0.66, 0.98, 2),
                    ],
                );
                let meal = self.choose(62, &[396, 398, 401]);
                self.group(
                    SOIL + 0.82,
                    &[
                        (meal, -0.67, -0.12, 0),
                        (368, -0.06, -0.19, 0),
                        (372, 0.62, -0.03, 2),
                        (370, 0.04, 0.18, 0),
                    ],
                );
            }
            2 => {
                // A working fish counter. The weighing table faces the other
                // street so there is something to see from either approach.
                self.group(
                    SOIL,
                    &[
                        (417, -0.47, -0.90, 2),
                        (48, 0.99, -0.87, 2),
                        (345, -0.52, 0.94, 0),
                        (158, 0.86, 0.77, 1),
                    ],
                );
                self.group(SOIL + 0.93, &[(418, -0.84, 0.94, 0), (396, 0.01, 0.95, 0)]);
            }
            _ => {
                let shade = self.choose(63, &[154, 155, 156]);
                self.group(
                    SOIL,
                    &[
                        (shade, 0., -0.16, 0),
                        (158, -1.09, -0.94, 3),
                        (162, 0.98, -1.02, 1),
                        (356, 0., 1.01, 0),
                    ],
                );
            }
        }
    }

    pub(super) fn roadside(&mut self, index: usize) {
        // Compose along the long axis before turning the whole display to
        // face the lane. Gaps between the beds lead to the cottage doors.
        match index % 8 {
            0 => {
                let tree = self.choose(71, &[154, 155, 156]);
                self.group(
                    SOIL,
                    &[
                        (tree, 0., -0.10, 2),
                        (151, -1.49, 0.21, 0),
                        (157, 1.48, -0.15, 3),
                        (387, -0.65, 0.77, 0),
                    ],
                );
            }
            1 => self.group(
                SOIL,
                &[
                    (414, 0., -0.02, 0),
                    (158, -1.76, 0.20, 3),
                    (355, 1.74, 0.31, 1),
                ],
            ),
            2 => {
                self.group(
                    SOIL,
                    &[
                        (344, 0., 0.04, 0),
                        (387, 1.44, -0.21, 0),
                        (387, 1.65, 0.26, 1),
                        (158, -1.73, -0.13, 2),
                    ],
                );
                self.group(
                    SOIL + 0.82,
                    &[
                        (394, -0.71, 0.08, 0),
                        (399, -0.06, -0.05, 2),
                        (self.choose(73, &[388, 392, 395]), 0.58, 0.10, 0),
                    ],
                );
            }
            3 => self.group(
                SOIL,
                &[
                    (356, 0., -0.12, 0),
                    (162, -1.61, 0.17, 0),
                    (158, 1.61, -0.10, 2),
                ],
            ),
            4 => {
                let herb = self.choose(74, &[160, 161, 152]);
                self.group(
                    SOIL,
                    &[
                        (153, -0.13, 0.19, 1),
                        (herb, 1.42, -0.17, 2),
                        (159, -1.51, -0.29, 0),
                        (393, 0.89, 0.62, 0),
                    ],
                );
            }
            5 => {
                self.group(
                    SOIL,
                    &[
                        (480, 0., -0.1, 0),
                        (161, -1.44, -0.24, 0),
                        (161, 1.44, -0.24, 2),
                        (355, -0.70, 0.55, 1),
                        (355, 0.70, 0.55, 3),
                    ],
                );
                self.add(75, 0., SOIL + EAVES, -0.1, 0);
            }
            6 => {
                self.group(
                    SOIL,
                    &[
                        (345, 0., 0., 0),
                        (158, -1.52, 0.18, 2),
                        (162, 1.53, -0.10, 0),
                    ],
                );
                self.group(
                    SOIL + 0.93,
                    &[
                        (382, -0.51, 0., 0),
                        (393, 0.05, 0., 0),
                        (384, 0.59, 0.04, 0),
                    ],
                );
            }
            _ => self.group(
                SOIL,
                &[
                    (417, -0.04, -0.05, 0),
                    (47, -1.52, 0.25, 0),
                    (158, 1.57, -0.16, 3),
                    (387, 1.08, 0.57, 1),
                ],
            ),
        }
        let turn = if index % 2 == 0 { 1 } else { 3 };
        for a in &mut self.parts {
            a.p = rotate(a.p, turn);
            a.r = (a.r + turn) % 4;
        }
    }
}

#[cfg(test)]
mod checks {
    use super::*;
    #[test]
    fn dressed_verges_keep_to_their_street_reservations() {
        for (kind, (count, width, depth)) in
            [(10, 0.50f32, 0.50f32), (4, 1.54, 1.54), (8, 1.25, 2.20)]
                .into_iter()
                .enumerate()
        {
            for index in 0..count {
                for seed in [0, 1, 512, u64::MAX] {
                    let pieces = square(kind, index, seed);
                    assert!(!pieces.is_empty());
                    for p in &pieces {
                        assert!(p.text.len() <= 16 && p.r < 4);
                        let (w, d) = match p.k {
                            47 => (0.39, 0.39),
                            48 => (0.525, 0.427),
                            75 => (0.26, 0.264),
                            78 => (0.37, 0.46),
                            158 => (0.35, 0.35),
                            162 => (0.49, 0.49),
                            151..=161 => (0.64, 0.64),
                            _ => {
                                let s = furnish::spec(p.k).dims;
                                (s.x, s.z)
                            }
                        };
                        let (x, z) = if p.r % 2 == 0 { (w, d) } else { (d, w) };
                        // Only the roof and tie beams project six centimetres beyond the stall.
                        let eave = if kind == 1 && index == 1 && p.p.y > 2. {
                            1.60f32
                        } else {
                            0.
                        };
                        assert!(
                            p.p.x.abs() + x <= width.max(eave) + 0.001
                                && p.p.z.abs() + z <= depth.max(eave) + 0.001,
                            "{kind} {index}: {p:?}"
                        );
                    }
                }
            }
        }
    }
}
