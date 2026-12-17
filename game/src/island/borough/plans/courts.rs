//! Small public gardens. The approach down the centre of +Z stays open
//! to the lane. A single raised bay catches the feet of the back furniture.
use super::*;

const EARTH: f32 = -0.18;
const STEP: f32 = -0.065;
const REAR: f32 = -1.42;

impl Plan {
    pub(super) fn seating_garden(&mut self, index: usize) {
        // Narrow spaces still have room for a shaded seat and a small
        // serving block, with the same unobstructed centre as a larger court.
        let hand = if index % 2 == 0 { 1. } else { -1. };
        self.group(
            EARTH,
            &[
                (356, 0., -1.19, 0),
                (self.choose(960, &[154, 155, 156]), -hand * 1.58, -1.52, 1),
                (self.choose(961, &[160, 161, 152]), hand * 1.58, -1.46, 3),
                (346, hand * 1.46, -0.04, 0),
                (157, hand * 1.53, 1.35, 2),
                (self.choose(962, &[158, 162, 159]), -hand * 1.48, 0.02, 0),
                (78, -hand * 1.46, 1.58, 0),
            ],
        );
        self.add(
            self.choose(963, &[412, 389, 373]),
            hand * 1.46,
            EARTH + 0.86,
            -0.04,
            0,
        );
    }

    pub(super) fn gathering_place(&mut self, index: usize) {
        let style = self.district_style();
        // Rotate the order within the town, so neighbouring gardens have
        // different uses even if only one or two gaps can accommodate them.
        let layout = (index + [6, 3, 1, 0][style]) % 7;
        let bed = [500, 501, 502, 499][style];
        self.deck(
            if matches!(layout, 0 | 6) { 503 } else { bed },
            0.,
            STEP,
            REAR,
        );
        match layout {
            0 => self.tea_house(),
            1 => self.fruit_market(),
            2 => self.public_workbench(),
            3 => self.reading_garden(),
            4 => self.orchard_bower(),
            5 => self.supper_table(),
            _ => self.water_house(),
        }
        // Group fruit trees towards the back and lower planting along
        // the walk. The view through to the stall or table stays clear.
        let tree = self.choose(940, &[154, 155, 156]);
        let leaf = self.choose(941, &[152, 159, 160, 161]);
        let fruit = self.choose(942, &[157, 158, 162]);
        let lamp = self.choose(943, &[74, 78]);
        self.group(
            EARTH,
            &[
                (tree, -2.47, -2.36, 1),
                (if layout == 4 { tree } else { leaf }, 2.46, -2.43, 3),
                (fruit, -2.54, 2.49, 1),
                (lamp, -1.39, 2.61, 0),
            ],
        );
        if layout != 1 {
            self.add(leaf, 2.44, EARTH, 2.54, 2);
            self.add(leaf, -2.52, EARTH, -1.02, 0);
            self.add(fruit, 2.51, EARTH, -1.06, 2);
        }
        if self.choose(944, &[0, 1]) == 0 {
            for a in &mut self.parts {
                a.p.x = -a.p.x;
                a.r = (4 - a.r) % 4;
            }
        }
    }

    fn shade(&mut self, open: bool) {
        let style = self.district_style();
        let post = [474, 480, 531, 475][style];
        let timber = [485, 489, 532, 487][style];
        let top = STEP + EAVES;
        for x in [-1.34, 1.34] {
            for z in [REAR - 1.31, REAR + 1.31] {
                self.add(post, x, STEP, z, 0);
            }
            self.add(timber, x, top - 0.24, REAR, 1);
        }
        if open {
            let slat = [485, 485, 488, 487][style];
            for j in -2..=2 {
                self.add(slat, 0., top, REAR + j as f32 * 0.68, 0);
            }
        } else if style == 1 || style == 2 {
            self.add(if style == 1 { 509 } else { 519 }, 0., top, REAR, 0);
        } else {
            self.ridge(
                if style == 0 { 515 } else { 506 },
                0.,
                top,
                REAR,
                0,
                true,
                true,
            );
        }
    }

    fn water_house(&mut self) {
        self.shade(false);
        // Set the glazed reservoir level on the mosaic. Keep pitchers on
        // the back shelf so the front tap and the walk between seats are clear.
        self.group(STEP, &[(165, 0., -1.18, 0), (345, 0., -2.45, 0)]);
        self.group(
            STEP + 0.93,
            &[
                (368, -0.55, -2.43, 0),
                (365, 0., -2.37, 0),
                (368, 0.56, -2.49, 2),
            ],
        );
        self.group(EARTH, &[(356, -2.43, 0.7, 1), (356, 2.43, 0.7, 3)]);
    }

    fn tea_house(&mut self) {
        self.shade(false);
        self.group(STEP, &[(356, 0., -2.36, 0), (344, 0., -1.29, 0)]);
        self.group(
            STEP + 0.82,
            &[
                (373, -0.63, -1.32, 0),
                (self.choose(951, &[399, 403, 395]), 0.13, -1.24, 0),
                (412, 0.81, -1.38, 0),
            ],
        );
        self.group(
            EARTH,
            &[
                (356, 2.5, 0.71, 3),
                (355, -2.35, 0.22, 1),
                (355, -2.46, 1.22, 1),
            ],
        );
    }

    fn fruit_market(&mut self) {
        self.add(414, 0., STEP, REAR, 0);
        self.group(
            EARTH,
            &[
                (345, 2.4, -0.42, 3),
                (387, 2.32, 0.86, 2),
                (387, 2.69, 1.27, 3),
                (356, -2.47, 0.70, 1),
                (157, -2.42, -1.01, 1),
            ],
        );
        self.group(EARTH + 0.93, &[(418, 2.41, -0.68, 3), (389, 2.4, 0.15, 3)]);
        self.parts
            .push(Part::sign(423, 1.78, EARTH, 2.38, 0, "Orchard Fruit"));
    }

    fn public_workbench(&mut self) {
        self.shade(false);
        self.add(26, 0., STEP, -1.83, 0);
        self.group(
            EARTH,
            &[
                (48, -2.49, 0.29, 1),
                (47, -2.54, 1.37, 1),
                (356, 2.47, 0.69, 3),
            ],
        );
    }

    fn reading_garden(&mut self) {
        self.shade(true);
        self.group(STEP, &[(419, 0., -2.44, 0), (362, 0., -1.15, 0)]);
        self.group(
            STEP + 0.80,
            &[
                (406, -0.59, -1.17, 0),
                (405, 0., -1.15, 2),
                (411, 0.61, -1.23, 0),
            ],
        );
        self.group(EARTH, &[(356, -2.45, 0.7, 1), (356, 2.45, 0.7, 3)]);
    }

    fn orchard_bower(&mut self) {
        self.shade(true);
        self.group(STEP, &[(356, 0., -2.22, 0), (345, 0., -1.17, 0)]);
        self.group(
            STEP + 0.93,
            &[
                (368, -0.55, -1.24, 0),
                (389, 0., -1.11, 0),
                (366, 0.59, -1.17, 0),
            ],
        );
        self.group(
            EARTH,
            &[
                (153, -2.48, 0.4, 1),
                (356, 2.46, 0.71, 3),
                (157, -1.4, 1.42, 0),
            ],
        );
    }

    fn supper_table(&mut self) {
        self.group(STEP, &[(356, 0., -2.45, 0), (344, 0., -1.35, 0)]);
        self.group(
            STEP + 0.82,
            &[
                (372, -0.69, -1.35, 0),
                (self.choose(952, &[396, 398, 401]), 0., -1.31, 0),
                (372, 0.69, -1.35, 2),
            ],
        );
        self.group(
            EARTH,
            &[
                (416, -2.43, 0.33, 1),
                (355, -2.26, 1.42, 1),
                (356, 2.48, 0.72, 3),
            ],
        );
    }
}

#[cfg(test)]
#[test]
fn courts_have_a_clear_approach_and_supported_displays() {
    for style in 0..4 {
        for i in 0..7 {
            for seed in [0, 405, 693417, u64::MAX] {
                for compact in [false, true] {
                    let parts = court(i, seed, style, compact);
                    assert!(parts.iter().any(|p| p.k == 356));
                    assert!(parts.iter().any(|p| matches!(p.k, 154..=156)));
                    for a in &parts {
                        let extent = match a.k {
                            26 => vec3(1.06, 1.35, 0.52),
                            42..=79 => Vec3::splat(campart::radius(a.k - 42)),
                            151..=165 => construction::cultivation::size(a.k),
                            _ => furnish::spec(a.k).dims,
                        };
                        let e = rotate(extent, a.r).abs();
                        let bounds = a.p.abs() + e;
                        assert!(
                            bounds.x.max(bounds.z) <= if compact { 2.25 } else { 3.35 },
                            "{i} {a:?}"
                        );
                        if a.p.y < 1.7 && !matches!(a.k, 494..=503) {
                            assert!(
                                a.p.x.abs() - e.x >= 0.72 || a.p.z + e.z < -0.29,
                                "{i} {a:?}"
                            );
                        }
                        if (364..=413).contains(&a.k) && a.p.y > STEP || a.k == 418 {
                            assert!(
                                parts
                                    .iter()
                                    .filter(|b| matches!(b.k, 344 | 345 | 346 | 362))
                                    .any(|b| {
                                        let surface = furnish::spec(b.k).dims;
                                        let q = local(a.p - b.p, b.r);
                                        let size = local(e, b.r).abs();
                                        (q.y - surface.y).abs() < 0.001
                                            && q.x.abs() + size.x <= surface.x
                                            && q.z.abs() + size.z <= surface.z
                                    }),
                                "unsupported display {i} {a:?}"
                            );
                        }
                    }
                }
            }
        }
    }
}
