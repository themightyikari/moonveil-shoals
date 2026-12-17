use super::*;

impl Plan {
    pub(super) fn counter(&mut self, k: usize, x: f32, z: f32, a: usize, b: usize) {
        let (y, off) = match k {
            344 => (0.82, 0.495),
            345 => (0.93, 0.383),
            362 => (0.80, 0.392),
            _ => unreachable!(),
        };
        self.add(k, x, 0., z, 0);
        self.group(y, &[(a, x - off, z, 0), (b, x + off, z, 0)]);
    }
    pub(super) fn station(&mut self) {
        // All shopkeepers walk to the west side of their own equipment.
        // Horizontal objects on the worktop turn with the counter.
        self.add(WORK[self.role], 3.43, 0., 1.15, 3);
        match self.role {
            1 => self.group(1.22, &[(393, 3.43, 0.8, 3), (377, 3.43, 1.41, 3)]),
            3 => self.group(
                1.09,
                &[
                    (367, 3.43, 0.31, 3),
                    (386, 3.46, 0.94, 3),
                    (397, 3.44, 1.73, 3),
                ],
            ),
            8 => self.group(
                0.8,
                &[
                    (409, 3.45, 0.59, 3),
                    (410, 3.45, 1.12, 3),
                    (406, 3.44, 1.68, 3),
                ],
            ),
            11 | 12 => {
                let centre = if self.role == 11 { 411 } else { 412 };
                self.group(
                    0.82,
                    &[
                        (centre, 3.43, 1.15, 3),
                        (405, 3.42, 0.47, 3),
                        (370, 3.41, 1.88, 3),
                    ],
                );
            }
            13 => self.group(0.8, &[(404, 3.43, 0.83, 3), (407, 3.43, 1.55, 3)]),
            14 => self.group(0.8, &[(406, 3.43, 0.75, 3), (409, 3.43, 1.42, 3)]),
            _ => {}
        }
    }
    pub(super) fn storeroom(&mut self) {
        // Each household keeps its own stock on the floor or on an actual
        // table. An empty strip alongside the bed connects to the entrance.
        match self.role {
            0 => {
                self.group(0., &[(48, 2.39, -2.19, 0), (60, 3.78, -1.35, 3)]);
                self.counter(345, 2.29, -0.65, 396, 368);
            }
            1 => {
                self.group(0., &[(348, 3.27, -2.47, 0), (419, 4.08, -1.1, 3)]);
                self.counter(345, 2.65, -0.72, 382, 384);
            }
            2 => {
                self.group(
                    0.,
                    &[
                        (45, 3.83, -2.19, 0),
                        (46, 2.49, -2.54, 0),
                        (43, 3.7, -0.67, 3),
                        (49, 2.1, -0.62, 0),
                    ],
                );
            }
            3 => {
                self.group(0., &[(416, 3.82, -2.24, 3), (349, 2.45, -2.47, 0)]);
                self.counter(344, 2.99, -0.8, 395, 398)
            }
            4 => {
                self.group(
                    0.,
                    &[
                        (44, 3.82, -0.61, 3),
                        (47, 2.32, -0.78, 3),
                        (387, 4.14, -2.6, 0),
                    ],
                );
                self.counter(344, 2.78, -2.19, 390, 389)
            }
            5 => {
                self.group(
                    0.,
                    &[
                        (46, 2.41, -2.52, 0),
                        (49, 3.82, -1.88, 3),
                        (45, 2.14, -0.77, 0),
                    ],
                );
            }
            6 => {
                self.group(
                    0.,
                    &[
                        (352, 2.43, -2.36, 0),
                        (351, 3.97, -1.93, 3),
                        (387, 4.08, -0.73, 0),
                    ],
                );
                self.counter(344, 2.67, -0.68, 394, 379);
            }
            7 => {
                self.group(0., &[(419, 4.05, -1.28, 3), (360, 2.48, -2.46, 0)]);
                self.counter(362, 2.68, -0.64, 410, 405);
            }
            8 => {
                self.group(0., &[(363, 2.52, -2.43, 0), (416, 3.82, -2.13, 3)]);
                self.counter(345, 2.65, -0.72, 373, 385);
            }
            9 => {
                self.group(
                    0.,
                    &[
                        (47, 3.77, -0.94, 3),
                        (42, 2.76, -2.34, 0),
                        (387, 2.04, -0.56, 0),
                        (387, 2.52, -0.56, 0),
                    ],
                );
            }
            10 => {
                self.group(0., &[(44, 3.93, -1.06, 3), (48, 2.33, -0.8, 0)]);
                self.counter(344, 3.08, -2.21, 418, 388);
            }
            15 => {
                self.counter(362, 2.94, -2.38, 407, 408);
                self.group(0., &[(354, 2.86, -1.42, 2), (49, 3.82, -1.16, 3)]);
            }
            _ => unreachable!(),
        }
    }
    pub(super) fn kitchen(&mut self) {
        if self.role == 2 {
            self.group(0., &[(26, -3.2, -2.21, 0), (42, -2.94, -0.83, 0)]);
        } else if matches!(self.role, 0 | 3 | 6 | 9) {
            // Spit, grate and tripod stand directly over their campfire.
            let fitting = match self.role {
                0 => 54,
                3 => 53,
                _ => 52,
            };
            self.group(0., &[(39, -3.11, -1.72, 0), (fitting, -3.11, -1.72, 0)]);
        } else {
            self.group(
                0.,
                &[
                    (352, -3.2, -2.33, 0),
                    (383, -4.035, -1.16, 0),
                    (387, -2.28, -1.02, 0),
                ],
            );
        }
    }
    pub(super) fn common_room(&mut self) {
        match self.role {
            1 | 4 | 10 => {
                self.counter(
                    344,
                    -3.12,
                    2.12,
                    if self.role == 1 { 382 } else { 389 },
                    392,
                );
                self.group(0., &[(355, -2.96, 1.15, 2), (47, -3.81, 0.81, 1)])
            }
            9 => {
                self.group(
                    0.,
                    &[
                        (42, -3.44, 2.18, 0),
                        (47, -2.4, 1.13, 0),
                        (387, -4., 0.76, 0),
                    ],
                );
            }
            6 => {
                self.counter(344, -3.12, 1.84, 399, 403);
                self.add(355, -2.69, 0., 0.88, 0)
            }
            2 => self.group(
                0.,
                &[
                    (46, -3.08, 2.54, 2),
                    (43, -3.79, 1.36, 1),
                    (45, -2.38, 1.6, 3),
                ],
            ),
            _ => {
                let meal = self.choose(33, &[400, 372, 401, 372]);
                let drink = self.choose(34, &[368, 367, 370]);
                self.counter(344, -3.12, 1.51, meal, drink);
                self.group(0., &[(354, -3.42, 0.628, 0), (355, -3.07, 2.382, 2)])
            }
        }
    }
}
