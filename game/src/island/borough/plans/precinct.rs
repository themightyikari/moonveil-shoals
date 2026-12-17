//! Public buildings use the same material and construction family as the
//! adjoining shops. Preserve each old lot key and append new groups last.
use super::{
    kit::{section, Bearing},
    *,
};

impl Plan {
    pub(super) fn square_finish(&mut self, kind: usize, index: usize) {
        if kind != 1 || index != 1 {
            return;
        }
        // A covered public table. The open centre and the fishmonger's lane
        // on the opposite side stay clear even when the roof is enclosed.
        let style = self.district_style();
        let post = [474, 480, 531, 475][style];
        let beam = [485, 489, 532, 487][style];
        for x in [-1.22, 1.22] {
            for z in [-1.21, 1.21] {
                self.add(post, x, -0.18, z, 0);
            }
            self.add(beam, x, EAVES - 0.42, 0., 1);
        }
        if style == 0 || style == 3 {
            self.ridge(
                if style == 0 { 515 } else { 506 },
                0.,
                EAVES - 0.18,
                0.,
                0,
                true,
                true,
            );
        } else {
            self.add(if style == 1 { 509 } else { 519 }, 0., EAVES - 0.18, 0., 0);
        }
    }

    pub(super) fn precinct_finish(&mut self) {
        let style = self.district_style();
        match self.role {
            PLAYER => {
                // The player always enters in the east bay. The condo's
                // approach runs a metre beyond the threshold. Keep it clear
                // below and let the local tradition determine the roof above.
                let stair = section("condo");
                let approach =
                    stair
                        .seat
                        .project(stair.seat.pivot - Vec3::X, vec3(1.60, 0., 3.12), 0, 1.);
                let chest = section("build_box");
                debug_assert_eq!(chest.seat.on, Bearing::Floor);
                for a in &mut self.parts {
                    match a.k {
                        516 => a.k = [515, 507, 518, 506][style],
                        523 if style == 1 || style == 3 => a.k = 513,
                        436 => a.k = [436, 441, 437, 442][style],
                        447 => a.k = [447, 450, 446, 445][style],
                        474 => a.k = [474, 480, 476, 475][style],
                        485 => a.k = [485, 489, 488, 487][style],
                        361 => {
                            // Centre the box's access side on its previous
                            // floor socket with the front facing the room.
                            a.p = chest.seat.project(Vec3::ZERO, a.p, a.r, 1.);
                        }
                        _ => (),
                    }
                }
                if style == 2 || style == 1 {
                    let tie = if style == 2 { 488 } else { 489 };
                    // A matching return over the sign on the left.
                    self.add(if style == 2 { 476 } else { 480 }, -2.93, -0.18, 4.34, 0);
                    self.add(tie, -1.6, EAVES - 0.18, 4.34, 0);
                    self.add(512, -1.6, EAVES - 0.18, approach.z - 0.12, 3);
                }
            }
            16 => self.orchard(style),
            17 | 18 => self.remnants(style),
            _ => (),
        }
    }

    fn orchard(&mut self, style: usize) {
        // A long pergola, a single covered pavilion, or a short shaded run.
        // Current crops keep their positions for already planted saves.
        let n = if self.rich {
            [2, 3, 1, 2][style]
        } else {
            [1, 2, 1, 3][style]
        };
        let start = match n {
            3 => -1,
            2 => {
                if self.choose(803, &[0, 1]) == 0 {
                    -1
                } else {
                    0
                }
            }
            _ => 0,
        };
        let dark = style == 2;
        let col = if dark {
            section("4_stack")
        } else {
            section("4stack")
        };
        let run = col.attach('E', section("4stack"), 'W').unwrap().0.x;
        let shoulder = BAY * 0.5 - run * 0.14;
        let post = [474, 481, 482, 475][style];
        let ends = (start + n - 1) as f32 * BAY;
        for i in 0..=n {
            let z = (((start + i) as f32 - 0.5) * BAY).clamp(-4.28, 4.28);
            for x in [-shoulder, shoulder] {
                self.add(post, x, 0., z, 0);
            }
            self.add([485, 489, 490, 487][style], 0., EAVES - 0.24, z, 0);
        }
        for i in 0..n {
            let z = (start + i) as f32 * BAY;
            if n == 1 {
                self.add(if dark { 519 } else { 509 }, 0., EAVES, z, 0)
            } else if style == 3 {
                for h in [-1., 1.] {
                    self.add(487, h * shoulder, EAVES, z, 1)
                }
            } else {
                self.ridge(
                    [515, 507, 518, 505][style],
                    0.,
                    EAVES,
                    z,
                    0,
                    z == ends,
                    i == 0,
                )
            }
        }
    }

    fn remnants(&mut self, style: usize) {
        let sign = if self.choose(11, &[0, 1]) == 0 {
            -1.
        } else {
            1.
        };
        let stand = sign * BAY;
        let slab = section("big_stone_floor");
        let marble = section("black_marble_floor");
        let width = slab.attach('E', marble, 'W').unwrap().0.x;
        // Two surviving tile rows are half of an eight-metre paving panel.
        let step = width * 0.5 * (BAY / 4.);
        for a in &mut self.parts {
            if a.k == 500 && (a.p.x + stand).abs() < 0.03 && style == 2 {
                a.k = 502
            }
        }
        if self.role == 18 {
            // A second fragment of the upper floor with a view through the
            // torn gable. One bay bridges to the old grate over the workroom.
            self.deck([500, 501, 502, 499][style], 0., STOREY, -step * 0.5);
            // Reuse the broken arcade cap and clear both new deck seats.
            for p in &mut self.parts {
                if (p.p.z + 3.12).abs() > 0.01 {
                    continue;
                }
                if p.k == 490 && p.p.y == EAVES {
                    p.p.y -= 0.24;
                }
                if p.k == 466 && p.p.y > STOREY && p.p.x == 0. {
                    p.k = [464, 473, 466, 465][style];
                    p.p.y = STOREY;
                }
            }
            self.add(489, 0., EAVES - 0.24, 0., 0);
            if style == 1 || style == 2 {
                self.add(458, stand, STOREY, 0., 0);
                if let Some(p) = self
                    .parts
                    .iter_mut()
                    .find(|p| p.k == 466 && (p.p.x - stand).abs() < 0.01 && p.p.y == STOREY)
                {
                    p.k = 451
                }
                self.add(519, stand, STOREY + EAVES, -1.6, 0);
            }
        } else {
            // Recover the trail hearth from its base slab. The open side
            // looks down the lane. Three sides survive beneath the hood.
            let hearth = section("firepit_mt_trail");
            let centre = hearth
                .seat
                .project(Vec3::ZERO, vec3(-stand, 0., -step * 0.5), 0, 1.);
            if let Some(lamp) = self.parts.iter_mut().find(|a| a.k == 76) {
                lamp.p.x = centre.x + sign * 0.94;
                lamp.p.z = -2.29;
            }
            self.add(39, centre.x, centre.y, centre.z, 0);
            let back = self
                .parts
                .iter_mut()
                .find(|a| a.p == vec3(centre.x, 0., -3.12))
                .unwrap();
            back.k = if style == 1 { 441 } else { 440 };
            if style != 3 {
                self.add(462, centre.x, 0., 0., 0);
                self.add(
                    if style == 0 { 519 } else { 509 },
                    centre.x,
                    EAVES,
                    centre.z,
                    0,
                );
            }
        }
    }
}
