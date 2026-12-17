//! Grow upper rooms from a reserved landing. A cell is one player deck.
//! The original bed, stall and doorway keep their positions and indices.
//! Parts in a moved room keep their original indices for salvage and claims.
use super::{homes::Style, kit::section, *};

#[derive(Clone, Copy, Debug)]
pub(super) struct Loft {
    // Last occupied column east of the stair, in 3.2 m bays.
    east: i8,
    tower: bool,
    wide: bool,
    veranda: bool,
    glass: bool,
    steep: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Room {
    Well,
    Landing,
    Hall,
    Table,
    Store,
    Gallery,
}
#[derive(Clone, Copy)]
struct Cell {
    x: i8,
    front: bool,
    room: Room,
}
impl Cell {
    fn at(self) -> Vec3 {
        vec3(
            self.x as f32 * BAY,
            STOREY,
            if self.front { 1.6 } else { -1.6 },
        )
    }
}

// Join one room at a time from a reachable parent. A stair opening may
// never act as a floor. The rear hall always connects the east and west ends.
impl Loft {
    fn grow(self) -> Vec<Cell> {
        let mut cells = vec![
            Cell {
                x: -1,
                front: !self.tower,
                room: Room::Well,
            },
            Cell {
                x: -1,
                front: self.tower,
                room: Room::Landing,
            },
        ];
        for x in 0..=self.east {
            let entry = x == 0 && self.tower;
            cells.push(Cell {
                x,
                front: entry,
                room: if x == 0 { Room::Hall } else { Room::Store },
            });
            cells.push(Cell {
                x,
                front: !entry,
                room: if x == 0 {
                    Room::Table
                } else if self.veranda {
                    Room::Gallery
                } else {
                    Room::Hall
                },
            });
        }
        cells
    }
    fn rail(self) -> usize {
        if self.glass {
            533
        } else {
            536
        }
    }
    fn arcade(self) -> usize {
        if self.glass {
            455
        } else {
            454
        }
    }
}

impl Plan {
    pub(super) fn loft(&self) -> Option<Loft> {
        if self.role > 10 {
            return None;
        }
        let (tower, wide, _, rear, _) = self.footprint();
        // A single-bay porch has no supported landing. Keep its open yard.
        if wide && !rear {
            return None;
        }
        let weight = if tower || self.role == 6 {
            4
        } else if self.rich {
            3
        } else {
            2
        };
        if self.choose(311, &[0, 1, 2, 3]) >= weight {
            return None;
        }
        // A transverse ridge is indivisible. End a new storey at the
        // centre bay only where the return has its own closed gable.
        let crosswise = !tower && self.choose(5, &[0, 1]) == 0;
        let east = if crosswise || self.choose(312, &[0, 1, 1]) != 0 {
            1
        } else {
            0
        };
        Some(Loft {
            east,
            tower,
            wide,
            veranda: self.choose(313, &[0, 1]) == 1,
            glass: self.rich && !matches!(self.role, 2 | 5 | 9),
            steep: self.choose(314, &[0, 1, 1]) == 1,
        })
    }

    pub(super) fn sections(&mut self) {
        match self.role {
            PLAYER => self.entry_hood(1.6, 474, 485),
            16 => self.garden_gate(),
            17 | 18 => self.broken_arcade(),
            _ => {
                let s = self.style();
                let loft = self.loft();
                if let Some(loft) = loft {
                    self.build_loft(loft, s)
                } else {
                    // The low houses retain their sill heights. Choose a
                    // compatible pair of solid and glazed side panels.
                    let run = kit::row(self, 319, "wall1", &["wall1", "window1", "window2"], 2);
                    for a in &mut self.parts {
                        if a.p.x == EDGE && a.p.y == 0. && (434..454).contains(&a.k) {
                            let sec = run[usize::from(a.p.z > 0.)];
                            a.k = if sec.role == "wall" {
                                s.wall
                            } else if sec.count("wood_wall_log") > 0 {
                                s.window
                            } else {
                                447
                            };
                        }
                    }
                }
                self.shop_sections(s, loft.is_some(), loft.is_some_and(|l| l.east == 1));
            }
        }
    }

    fn build_loft(&mut self, l: Loft, s: Style) {
        let cells = l.grow();
        let (panel, cap) = kit::slope_pair(l.steep);
        let roof = panel + (s.roof - 504) % 10;
        let y = STOREY;
        let stair_x = -3.57;
        let stairs = section("stairs");
        let enclosed = self.rich && self.choose(316, &[0, 1]) == 1;
        for a in &mut self.parts {
            if l.tower && a.p.y == y && a.p.x < -1.9 && matches!(a.k, 46 | 416 | 419) {
                // The former east wall is now a doorway. Keep the cask or
                // bookcase against the front parapet, clear of the landing.
                a.p.x = -2.79;
                a.p.z = 2.22;
                a.r = 2;
            }
            // Lift complete runs, including the triangular closures. Leave
            // an adjacent lower roof intact to form a stepped silhouette.
            if (504..=523).contains(&a.k) && (l.east == 1 || a.p.x < 1.55) {
                a.p.y = y + EAVES;
                if matches!(a.k, 513 | 523) {
                    a.k = cap
                } else if a.k % 10 != 9 {
                    a.k = panel + (a.k - 504) % 10
                } else {
                    a.k = if l.steep { 519 } else { 509 }
                }
            }
            if l.tower && a.p.x == -1.6 && a.p.z == 1.6 && a.p.y == y {
                // Open the existing tower's landing into the next section.
                a.k = l.arcade();
            }
            if !l.tower && l.wide && a.p == vec3(-BAY, 0., 0.) && matches!(a.k, 454 | 455) {
                // The former kitchen divider becomes the doorway upstairs.
                // No beam is allowed through the head of the new stair.
                a.p = vec3(-1.6, y, -1.6);
                a.r = 1;
            }
        }
        if !l.tower {
            if !l.wide {
                // The narrow cottage can accept an outside stair gallery.
                for front in [false, true] {
                    let z = if front { 1.6 } else { -1.6 };
                    self.deck(500, -BAY, 0., z);
                    self.add(461, -EDGE, 0., z, 3);
                    self.ridge(roof, -BAY, y + EAVES, z, 0, front, !front);
                }
                self.add(461, -BAY, 0., 3.12, 0);
                self.add(s.wall, -BAY, 0., -3.12, 2);
                self.add(l.arcade(), -1.6, y, -1.6, 1);
            }
            self.climb(stair_x, 0., 0., false);
            self.deck(s.floor, -BAY, y, -1.6);
            self.add(if self.rich { 487 } else { 485 }, -BAY, y - 0.24, 3.12, 0);
            for x in [-EDGE, -1.6] {
                self.add(485, x, y - 0.234, 1.6, 1)
            }
            self.add(l.rail(), -1.6, y, 1.6, 1);
            for z in [-1.6, 1.6] {
                self.add(if z < 0. { s.wall } else { s.window }, -EDGE, y, z, 3)
            }
            self.add(s.window, -BAY, y, -3.12, 2);
            self.add(if l.glass { 450 } else { 447 }, -BAY, y, 3.12, 0);
        }
        // Every load path has a deck except the reserved stairwell.
        // A connected pair of upper bays gets one internal shared edge.
        let span = (l.east + 1) as usize;
        let facade = if l.glass {
            kit::row(self, 330, "nice_wall", &["nice_wall", "nice_door"], span)
        } else {
            kit::row(self, 330, "wall1", &["window2", "window1", "wall1"], span)
        };
        let rear = kit::row(self, 336, "wall1", &["window1", "wall1"], span);
        for c in cells.iter().filter(|c| c.x >= 0) {
            let v = c.at();
            self.deck(
                if c.room == Room::Gallery {
                    496
                } else {
                    s.floor
                },
                v.x,
                y,
                v.z,
            );
            let sec = if c.front {
                facade[c.x as usize]
            } else {
                rear[c.x as usize]
            };
            let face = if c.front { 0 } else { 2 };
            let edge = if c.front { 3.12 } else { -3.12 };
            let gallery = c.room == Room::Gallery || (c.front && sec.role == "door");
            if gallery {
                self.add(l.arcade(), v.x, y, edge, face);
                self.add(l.rail(), v.x, y, edge.signum() * 2.70, face);
            } else {
                let k = if sec.count("crystal_wall_1x1") > 0 {
                    446
                } else if sec.role == "wall" {
                    s.wall
                } else if sec.count("wood_wall_log") == 0 {
                    447
                } else {
                    s.window
                };
                self.add(k, v.x, y, edge, face);
            }
            if c.x == l.east {
                let r = if c.x == 0 { 1.52 } else { EDGE };
                self.add(if c.front { s.window } else { s.wall }, r, y, v.z, 1);
            }
            if c.x == 1 {
                if c.front || enclosed {
                    self.add(if c.front { l.arcade() } else { 456 }, 1.6, y, v.z, 1);
                } else {
                    self.add(485, 1.6, y + EAVES - 0.24, v.z, 1);
                }
            }
            match c.room {
                Room::Store => {
                    // The condo stores a table, a bed and chests as one
                    // domestic group. The resident's bed remains below.
                    let rack = if matches!(self.role, 1 | 7 | 8) {
                        419
                    } else {
                        416
                    };
                    let side = if self.choose(617, &[0, 1]) == 0 {
                        -1.
                    } else {
                        1.
                    };
                    // Mirror the complete pair along the rear wall. Allow
                    // for the east window reveal and the arch to the west.
                    let middle = (1.6 + 0.26 + EDGE - 0.21) * 0.5;
                    let socket = vec3(
                        middle + side * (furnish::spec(rack).dims.x + 0.04),
                        y,
                        -2.39,
                    );
                    let box_plan = section("build_box");
                    let chest = box_plan.seat.project(Vec3::ZERO, socket, 2, BAY / 4.);
                    if section("condo").count("piece_chest_wood") > 0 {
                        self.add(359, chest.x, y, chest.z, 2);
                    }
                    self.add(411, chest.x, y + 0.68, chest.z, 2);
                    self.add(rack, middle - side * 0.4, y, -2.42, 0);
                }
                Room::Table if l.tower || !l.wide => {
                    let (a, b) = match self.role {
                        5 => (406, 404),
                        7 | 8 => (410, 405),
                        _ => (367, 394),
                    };
                    let z = if l.tower { -2.15 } else { 1.96 };
                    self.add(344, 0., y, z, 0);
                    self.group(y + 0.82, &[(a, -0.46, z, 0), (b, 0.46, z, 1)]);
                    self.add(
                        355,
                        0.,
                        y,
                        z - z.signum() * 0.81,
                        if l.tower { 2 } else { 0 },
                    );
                }
                _ => (),
            }
        }
        // A full flight has shared level snaps. Double-height arches are
        // carried by the landing edge, never by the opening itself.
        if stairs.layers() >= 2 && l.east == 1 {
            self.add(
                if l.glass { 487 } else { 485 },
                BAY,
                y + EAVES - 0.24,
                0.,
                0,
            );
        }
    }

    fn entry_hood(&mut self, mid: f32, post: usize, tie: usize) {
        // A projecting covered entry like covered_portal. The lower edge
        // faces the street. Keep both posts clear of the doorway swing.
        let width = section("covered_portal").width;
        let arm = (BAY * 0.5 - BAY / width * 0.28).min(1.32);
        for x in [mid - arm, mid + arm] {
            self.add(post, x, -0.18, 4.34, 0)
        }
        self.add(tie, mid, EAVES - 0.18, 4.34, 0);
        self.add(512, mid, EAVES - 0.18, 4., 3);
    }

    fn garden_gate(&mut self) {
        let high = section("lox_wall_gate_small");
        let wall = section("lox_wall");
        if high.layers() == wall.layers() && high.mates(wall) {
            // The side beds have a continuous rail. Keep the market-facing
            // span open for entry and put the lintel over the existing arch.
            self.add(487, 0., EAVES, EDGE, 0);
            for x in [-1.58, 1.58] {
                self.add(475, x, 0., 4.40, 0)
            }
        }
    }

    fn broken_arcade(&mut self) {
        let side = if self.choose(11, &[0, 1]) == 0 {
            -1.
        } else {
            1.
        };
        let stone = section("wall_interior_open_wide_arch");
        let count = stone.bays().min(2);
        for i in 0..count {
            let x = if i == 0 { 0. } else { side * BAY };
            self.add(if self.role == 18 { 490 } else { 489 }, x, EAVES, -3.12, 0);
        }
        // Remnant atop a standing wall, leaving the existing breach open.
        self.add(
            if self.role == 18 { 466 } else { 473 },
            0.,
            EAVES + 0.24,
            -3.12,
            0,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn landing_reaches_an_upstairs_room_without_cutting_through_the_stairwell() {
        let mut types = BTreeSet::new();
        for role in 0..=10 {
            for seed in 0..36 {
                let rich = seed % 2 == 0;
                let p = Plan {
                    seed,
                    role,
                    rich,
                    district: (seed % 4) as usize,
                    parts: vec![],
                };
                let Some(l) = p.loft() else { continue };
                types.insert((l.wide, l.tower, l.east, l.steep, l.veranda));
                let parts = layout(role, rich, seed);
                let steps = parts
                    .iter()
                    .filter(|v| v.k == furnish::LADDER)
                    .collect::<Vec<_>>();
                assert_eq!(steps.len(), 1);
                let y = STOREY;
                let dx = steps[0].p.x;
                let dir = if l.tower { 1. } else { -1. };
                let clear = |feet: Vec3| {
                    let eye = feet + Vec3::Y * 1.62;
                    let mut under = false;
                    let mut covered = false;
                    for v in parts.iter().filter(|v| v.k >= 344) {
                        assert!(
                            !furnish::site_blocks(v.site(), true, eye, 1.62),
                            "role {role} seed {seed} at {feet:?} hit {v:?}"
                        );
                        if furnish::spec(v.k).mode == furnish::Mode::Floor
                            && furnish::footing(v.site(), eye).is_some_and(|h| (h - y).abs() < 0.02)
                        {
                            under = true
                        }
                        covered |= furnish::covers(v.site(), eye);
                    }
                    assert!(
                        under && covered,
                        "role {role} seed {seed} missing floor or roof at {feet:?}"
                    );
                };
                let line = |a: Vec3, b: Vec3| {
                    for i in 0..=20 {
                        clear(a.lerp(b, i as f32 / 20.))
                    }
                };
                line(vec3(dx, y, 0.18 * dir), vec3(dx, y, 1.34 * dir));
                line(vec3(dx, y, 1.34 * dir), vec3(0., y, 1.34 * dir));
                if l.east > 0 {
                    line(vec3(0., y, 1.34 * dir), vec3(BAY, y, 1.34 * dir));
                }
            }
        }
        assert!(types.len() >= 12);
    }
}
