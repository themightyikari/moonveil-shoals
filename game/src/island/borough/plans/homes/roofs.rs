//! Roof and street sections share the same 3.2 m bays as the rooms below.
use super::{
    kit::{section, slope_pair},
    *,
};

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Stepped,
    Crossing,
    Lantern,
    LongHall,
}

impl Plan {
    fn shape(&self, split: bool) -> Shape {
        // A ridge can turn the corner only when both wings have a common
        // spring line. Staggered lofts instead get an independent high bay.
        let district = self.district_style();
        let variation = self.choose(611, &[0, 0, 0, 1, 2, 3]);
        match (district + variation) % 4 {
            0 => Shape::Stepped,
            1 if !split => Shape::Crossing,
            2 | 1 => Shape::Lantern,
            _ if split => Shape::Stepped,
            _ => Shape::LongHall,
        }
    }

    // The original core reserves one slot per covering and, for pitched
    // roofs, one immediately following it for the end treatment. The small
    // pavilion on a tower has no end slots. Add those after the furnishings.
    fn cover_bay(&mut self, roof: Part, end: Part) {
        let i = self
            .parts
            .iter()
            .position(|a| (504..=523).contains(&a.k) && a.p.x == roof.p.x && a.p.z == roof.p.z)
            .expect("roof above a core bay");
        self.parts[i] = roof;
        if matches!(self.parts.get(i + 1).map(|a| a.k), Some(513 | 523)) {
            self.parts[i + 1] = end;
        } else {
            self.parts.push(end);
        }
    }

    pub(in super::super) fn shop_sections(&mut self, s: Style, loft: bool, east: bool) {
        let y = if loft { STOREY + EAVES } else { EAVES };
        let shop = if east { STOREY + EAVES } else { EAVES };
        let district = self.district_style();
        let shape = self.shape(loft && !east);
        let steep = match shape {
            Shape::Stepped => true,
            Shape::LongHall => false,
            _ => self.choose(612, &[0, 1, usize::from(district == 0)]) != 0,
        };
        let (base, cap) = slope_pair(steep);
        let tone = if self.role == 6 {
            2 // the bakery's fired clay
        } else if matches!(self.role, 2 | 5 | 15) {
            3
        } else if self.choose(613, &[0, 1, 1]) == 0 {
            (s.roof - 504) % 10
        } else {
            [1, 3, 4, 2][district]
        };
        let tile = base + tone;
        let bay = Part::new;
        let hip = base + 5;
        let window = match district {
            0 => 447,
            1 => 450,
            2 => 446,
            _ => 445,
        };
        match shape {
            Shape::Crossing => {
                // The condo's return has a valley where the side ridge
                // meets the entrance. The opposite corner drains to a hip.
                let side = if self.choose(614, &[0, 1]) == 0 {
                    1.
                } else {
                    -1.
                };
                let x = if side > 0. { 0. } else { BAY };
                let other = BAY - x;
                let turn = if side > 0. { 1 } else { 3 };
                self.cover_bay(bay(base + 6, x, y, 1.6, 0), bay(cap, x, y, 3.07, 0));
                self.cover_bay(bay(tile, x, y, -1.6, 0), bay(cap, x, y, -3.07, 2));
                self.cover_bay(
                    bay(tile, other, y, 1.6, 1),
                    bay(cap, other + side * 1.47, y, 1.6, turn),
                );
                self.cover_bay(
                    bay(hip, other, y, -1.6, 0),
                    bay(cap, x - side * 1.47, y, 1.6, 4 - turn),
                );
            }
            Shape::Stepped => {
                // Lift one entire run on half walls. The low return keeps
                // its own closed ridge even when it has no second storey.
                let low = [534, 541, 537, 536][district];
                for sign in [-1., 1.] {
                    let z = sign * 1.6;
                    let turn = if sign > 0. { 0 } else { 2 };
                    self.cover_bay(
                        bay(tile, 0., y + 1.25, z, 0),
                        bay(cap, 0., y + 1.25, sign * 3.07, turn),
                    );
                    self.cover_bay(
                        bay(504 + tone, BAY, shop, z, 0),
                        bay(513, BAY, shop, sign * 3.07, turn),
                    );
                    self.add(low, 0., y, sign * 3.12, turn);
                    for x in [-1.52, 1.52] {
                        self.add(low, x, y, z, if x < 0. { 3 } else { 1 });
                    }
                }
            }
            Shape::Lantern => {
                // A high glazed bay opens directly into the room below.
                // The side walls sit over the header, with no false floor.
                for sign in [-1., 1.] {
                    self.cover_bay(
                        bay(tile, 0., y, sign * 1.6, 0),
                        bay(cap, 0., y, sign * 3.07, if sign > 0. { 0 } else { 2 }),
                    );
                }
                self.cover_bay(
                    bay(519, BAY, shop + EAVES, 1.6, 0),
                    bay(window, BAY, shop, 3.12, 0),
                );
                self.cover_bay(
                    bay(509, BAY, shop, -1.6, 0),
                    bay(s.wall, BAY, shop, 0.08, 2),
                );
                self.add(window, EDGE, shop, 1.6, 1);
                self.add(s.wall, 1.69, shop, 1.6, 3);
                if !east {
                    self.add(485, BAY, shop - 0.24, 0., 0);
                    self.add(485, 1.65, shop - 0.234, 1.6, 1);
                }
            }
            Shape::LongHall => {
                for z in [-1.6, 1.6] {
                    self.cover_bay(bay(tile, 0., y, z, 1), bay(cap, -1.47, y, z, 3));
                    self.cover_bay(bay(tile, BAY, y, z, 1), bay(cap, BAY + 1.47, y, z, 1));
                }
            }
        }
        if self.role == 6 {
            // Carry the range flue through the back pitch, clear of the landing.
            self.add(479, 2.43, shop - 0.12, -2.36, 0);
        }
        self.shop_front(east, window);
    }

    fn shop_front(&mut self, east: bool, window: usize) {
        let district = self.district_style();
        let arcade = [454, 456, 455, 461][district];
        let rail = [536, 541, 533, 534][district];
        let open = self.choose(615, &[0, 1, 1, usize::from(district == 3)]) == 1;
        if east {
            // Use an existing rail where the plan already has a gallery.
            let guarded = self.parts.iter().any(|a| a.p == vec3(BAY, STOREY, 2.70));
            if let Some(front) = self
                .parts
                .iter_mut()
                .find(|a| a.p == vec3(BAY, STOREY, 3.12))
            {
                front.k = if guarded || open { arcade } else { window };
                if open && !guarded {
                    self.add(rail, BAY, STOREY, 2.70, 0);
                } else if district == 1 && !open && !guarded {
                    // Follow the stone window's west socket for a pair of
                    // lancets. Keep any existing open gallery intact.
                    let light = section("stone_window");
                    if let Some((offset, turn)) = light.attach('W', light, 'E') {
                        let next = vec3(BAY, STOREY, 3.12) + offset * (BAY / light.width);
                        if let Some(panel) = self
                            .parts
                            .iter_mut()
                            .find(|a| (434..=453).contains(&a.k) && a.p.distance(next) < 0.01)
                        {
                            panel.k = window;
                            panel.r = turn;
                        }
                    }
                }
            }
        }
        // The existing projecting joists are already carried by two posts.
        // Keep the high side below the loft sill. Without an upper wall
        // there is no place to fasten it, so leave the open portico.
        let hood = self.role == 6 || self.choose(616, &[0, 1, 1]) == 1;
        if east && hood {
            if let Some(tie) = self
                .parts
                .iter_mut()
                .find(|a| a.p.x == BAY && a.p.z == 4.375 && (484..=493).contains(&a.k))
            {
                tie.p.z = 4.63;
                self.add(512, BAY, 2.63, 4., 3);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn covering(parts: &[Part], x: f32, z: f32) -> &Part {
        let mut tiles = parts
            .iter()
            .filter(|a| matches!(a.k,504..=511 | 514..=521) && a.p.x == x && a.p.z == z);
        let roof = tiles.next().expect("missing tile over a core bay");
        assert!(tiles.next().is_none(), "overlapping roofs at {x}, {z}");
        roof
    }

    #[test]
    fn shop_silhouettes_vary_without_renumbering_the_household() {
        for role in [0, 1, 2, 3, 4, 6, 8, 9, 10, 24] {
            let mut forms = [0u8; 4];
            for seed in 0..16 {
                let mut keys = None;
                for district in 0..4 {
                    let parts = house_plan(role, seed % 2 == 0, seed, district);
                    let work = if role == 24 {
                        furnish::LAPIDARY
                    } else {
                        WORK[role]
                    };
                    let index = |k| parts.iter().position(|a| a.k == k).unwrap();
                    let stable = (
                        index(357),
                        index(work),
                        parts.iter().position(|a| !a.text.is_empty()).unwrap(),
                        parts.iter().position(|a| a.k == furnish::LADDER),
                    );
                    assert_eq!(stable, *keys.get_or_insert(stable));
                    let front = covering(&parts, 0., 1.6);
                    let store = covering(&parts, BAY, 1.6);
                    let back = covering(&parts, BAY, -1.6);
                    // Count structures, ignoring materials and pitch.
                    let profile = if store.p.y > back.p.y {
                        Shape::Lantern
                    } else if front.p.y > store.p.y {
                        Shape::Stepped
                    } else if matches!(front.k, 510 | 520) || matches!(store.k, 510 | 520) {
                        Shape::Crossing
                    } else {
                        assert_eq!((front.r, store.r), (1, 1));
                        Shape::LongHall
                    };
                    forms[district] |= 1 << profile as u8;
                }
            }
            // Changing the island seed alone must change the silhouette,
            // even when all the sites share the same local palette.
            assert!(
                forms.iter().all(|n| n.count_ones() >= 3),
                "role {role} produced {forms:?}"
            );
            assert_eq!(
                forms.into_iter().reduce(|a, b| a | b).unwrap().count_ones(),
                4
            );
        }
    }

    #[test]
    fn pitched_roof_ends_meet_a_matching_ridge_or_gable() {
        for role in [0, 3, 5, 6, 7, 10, 15] {
            for seed in 0..12 {
                for district in 0..4 {
                    let parts = house_plan(role, seed % 2 == 0, seed, district);
                    for x in [0., BAY] {
                        for z in [-1.6, 1.6] {
                            let a = covering(&parts, x, z);
                            if matches!(a.k, 509 | 519) {
                                continue;
                            }
                            let cap = if a.k < 514 { 513 } else { 523 };
                            for dir in [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z] {
                                if !matches!(a.k, 510 | 520) && a.site().side().dot(dir) == 0. {
                                    continue;
                                }
                                let closed = parts.iter().any(|b| {
                                    if b.k == cap {
                                        b.site().side() == dir
                                            && b.p.distance(a.p + dir * 1.47) < 0.01
                                    } else {
                                        matches!(b.k,504..=508 | 510 | 514..=518 | 520)
                                            && (a.k < 514) == (b.k < 514)
                                            && b.p.distance(a.p + dir * BAY) < 0.01
                                            && (matches!(b.k, 510 | 520)
                                                || b.site().side().dot(dir) != 0.)
                                    }
                                });
                                assert!(closed,"open roof end {a:?} {dir:?} role {role} seed {seed} district {district}");
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn bakery_counter_and_bed_remain_accessible_under_every_shopfront() {
        for seed in 0..16 {
            for district in 0..4 {
                let parts = house_plan(6, seed % 2 == 0, seed, district);
                let eye = 1.62;
                let aisle = vec3(0., eye, 1.15);
                let bed = parts.iter().find(|a| a.k == 357).unwrap().p;
                for target in [
                    vec3(0., eye, 4.85),
                    vec3(2.17, eye, 1.15),
                    bed + vec3(0., eye, 1.43),
                ] {
                    for t in 0..=16 {
                        let at = aisle.lerp(target, t as f32 / 16.);
                        assert!(
                            !parts
                                .iter()
                                .filter(|a| a.k >= 344)
                                .any(|a| furnish::site_blocks(a.site(), true, at, eye)),
                            "blocked at {at:?} seed {seed} district {district}"
                        );
                        assert!(
                            parts
                                .iter()
                                .filter(|a| a.k >= 504 && a.k <= 523)
                                .any(|a| furnish::covers(a.site(), at))
                                || at.z > 3.2
                        );
                    }
                }
            }
        }
    }
}
