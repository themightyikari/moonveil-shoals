use super::*;

const RANGE: f32 = 16.;

pub(super) fn uses_hammer(k: usize) -> bool {
    k <= BOOK && !homestead::hand(k)
}

// A full deck supports a workbench. Keep recovery and a fire available even
// if the last station is gone. Blueprint projects always need a real bench.
fn needs_bench(k: usize) -> bool {
    !matches!(k, 4 | 5 | 9 | 26 | homestead::FIRE)
}

fn bench_reach(distance: Option<f32>) -> Result<Option<f32>, String> {
    match distance {
        Some(d) if d <= RANGE => Ok(Some(d)),
        Some(d) => Err(format!(
            "Workbench {d:.1} m away   /   Move within {RANGE} m"
        )),
        None => Err(format!(
            "Need a workbench within {RANGE} m   /   Place a floor then open First camp"
        )),
    }
}

impl Workshop {
    pub(in crate::island::pilot) fn held_tool(&self) -> usize {
        if self.hammer && !homestead::hand(self.tool) {
            homestead::HAMMER
        } else {
            homestead::equipment_for(self.tool)
        }
    }

    pub(super) fn equip_hammer(&mut self, c: Camera) {
        self.open = true;
        self.hammer = true;
        if !uses_hammer(self.tool) {
            let turn = self.turn;
            self.choose(self.last_plan, c);
            self.turn = turn;
        }
    }

    pub(super) fn build_check(&self, k: usize, eye: Vec3) -> Result<Option<f32>, String> {
        if !uses_hammer(k) {
            return Ok(None);
        }
        if !self.open || !self.hammer {
            return Err("Equip the hammer   /   0 or Inventory > Gear".into());
        }
        if !needs_bench(k) {
            return Ok(None);
        }
        bench_reach(construction::bench_distance(eye, 2. * RANGE))
    }

    pub(super) fn hammer_preview(&mut self, eye: Vec3) {
        if !uses_hammer(self.tool) {
            return;
        }
        match self.build_check(self.tool, eye) {
            Err(msg) => {
                camp::color(&mut self.ghost, false);
                self.hint = msg;
            }
            Ok(Some(d)) => {
                self.hint = format!("Hammer   /   Bench {d:.1} of {RANGE} m   /   {}", self.hint)
            }
            Ok(None) => {
                let note = match self.tool {
                    4 | 5 if construction::bench_distance(eye, RANGE).is_none() => {
                        "Hammer   /   Next, First camp > Workbench"
                    }
                    26 => "Hammer   /   Build radius 16 m",
                    _ => "Hammer",
                };
                self.hint = format!("{note}   /   {}", self.hint);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fieldwork_holds_an_implement_and_preserves_the_previous_structure() {
        let mut w = Workshop::default();
        let c = Camera::new();
        w.open = true;
        w.equip_hammer(c);
        w.choose(26,c);
        for (action, expected) in [
            (1,1), (2,35), (3,35), (35,35),
            (garden::PATH,35), (garden::GRADE,35),
            (garden::TILL,37), (152,37), (162,37), (37,37), (38,38),
        ] {
            w.choose(action,c);
            assert_eq!(w.tool,action);
            assert_eq!(w.held_tool(),expected);
            assert_eq!(w.build_check(action,c.eye),Ok(None));
            assert!(!w.hammer);
        }
        w.equip_hammer(c);
        assert_eq!(w.held_tool(),homestead::HAMMER);
        assert_eq!(w.tool,26);
    }

    #[test]
    fn picking_a_recipe_never_equips_the_hammer() {
        let mut w = Workshop::default();
        let c = Camera::new();
        w.open = true;
        for k in [
            4,
            5,
            9,
            26,
            39,
            40,
            60,
            120,
            163,
            205,
            261,
            furnish::FIRST,
            BOOK,
        ] {
            w.choose(k, c);
            w.hammer_preview(c.eye);
            let error = w.use_at(c).unwrap_err();
            assert!(error.contains("hammer"), "{k}: {error}");
            assert_eq!(w.hint, error);
            assert_eq!(w.timber, START);
        }
        assert!(w.bp_active().is_none());
    }

    #[test]
    fn switching_equipment_preserves_the_plan_but_requires_the_hammer_again() {
        let mut w = Workshop::default();
        let c = Camera::new();
        w.choose(homestead::HAMMER, c);
        assert_eq!(w.tool, 5);
        w.choose(26, c);
        w.turn = 3;
        w.choose(homestead::HAMMER, c);
        assert_eq!(w.turn, 3);
        assert_eq!(w.held_tool(), homestead::HAMMER);
        w.open = false;
        assert!(w.use_at(c).is_err());
        w.open = true;
        w.choose(36, c);
        assert_eq!(w.held_tool(), 36);
        assert!(w.build_check(9, c.eye).is_err());
        w.choose(homestead::HAMMER, c);
        assert_eq!(w.tool, 26);
        assert_eq!(w.build_check(26, c.eye), Ok(None));
    }

    #[test]
    fn starter_floor_and_workbench_are_affordable_without_a_station() {
        let c = Camera::new();
        let mut w = Workshop::default();
        w.choose(homestead::HAMMER, c);
        for k in [4, 5, 9, 26, homestead::FIRE] {
            assert_eq!(w.build_check(k, c.eye), Ok(None));
        }
        assert!(homestead::cost(5).0 + homestead::cost(26).0 <= w.timber);
        for k in [6, 8, 11, 40, 42, 80, 163, 205, 261, furnish::FIRST, BOOK] {
            assert!(uses_hammer(k) && needs_bench(k));
        }
        for k in [0, 1, 2, 3, 34, 35, 36, 37, 38, 41, 151, 162, garden::TILL, garden::PATH, garden::GRADE, CAPTURE] {
            assert!(!uses_hammer(k));
        }
        assert!(bench_reach(None).is_err());
        assert!(bench_reach(Some(RANGE + 0.1)).is_err());
        assert_eq!(bench_reach(Some(RANGE)), Ok(Some(RANGE)));
    }
}
