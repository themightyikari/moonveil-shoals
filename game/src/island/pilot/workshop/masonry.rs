use super::*;
impl Workshop {
    fn stone_plan(&self, c: Camera) -> (routes::Site, Result<(), String>) {
        let (s, problem) = routes::plan(c, self.tool, self.turn, self.snap);
        let r = construction::cultivation::stonework::size(s.k);
        let clearance = r.x.min(r.z).max(0.2);
        let check = if let Some(problem) = problem {
            Err(problem.into())
        } else if self.bag.protects(s.p, clearance) || self.camp.protected(s.p, clearance) {
            Err("Leave the camp fittings clear".into())
        } else if garden::protects(s.p, clearance) {
            Err("Leave room beside the garden".into())
        } else {
            self.stone.afford(s.k, self.timber, self.bag.stone)
        };
        (s, check)
    }
    pub(super) fn start_masonry(&mut self, c: Camera) -> Result<String, String> {
        let (s, check) = self.stone_plan(c);
        check?;
        routes::place(s)?;
        if s.k == 248 && self.snap == 5 {
            self.snap = 0;
        }
        self.stone
            .transfer(s.k, &mut self.timber, &mut self.bag.stone, false);
        self.rebuild = true;
        self.sound = 7;
        self.bag.invalidate();
        Ok(format!(
            "Placed {}    /    {}",
            stone::name(s.k),
            stone::charge(s.k)
        ))
    }
    pub(super) fn dismantle_masonry(&mut self, s: routes::Site) -> Result<String, String> {
        routes::remove(s)?;
        self.stone
            .transfer(s.k, &mut self.timber, &mut self.bag.stone, true);
        self.sound = 8;
        self.rebuild = true;
        self.bag.invalidate();
        Ok(format!("Recovered {}", stone::charge(s.k)))
    }
    pub(super) fn stone_ghost(&mut self, c: Camera) -> String {
        let (s, valid) = self.stone_plan(c);
        s.draw(&mut self.ghost);
        camp::color(&mut self.ghost, valid.is_ok());
        match valid {
            Err(e) => e,
            Ok(()) if s.p.y < 0.0 => "Submerged    /    Ready".into(),
            Ok(()) if matches!(s.k, 245 | 246 | 247) => "Mark this route".into(),
            Ok(()) => "Ready to build".into(),
        }
    }
    pub(super) fn stone_use(&mut self, s: routes::Site, c: Camera) -> Result<String, &'static str> {
        match s.k {
            240 | 245 => {
                let open = routes::toggle(s, c.eye)?;
                self.rebuild = true;
                Ok(match (s.k, open) {
                    (245, true) => "Glowpot covered",
                    (245, false) => "Glowpot lit",
                    (_, true) => "Gate raised",
                    _ => "Gate lowered",
                }
                .into())
            }
            244 => {
                let max = if self.garden.large { 9 } else { 4 };
                if self.garden.flask >= max {
                    return Err("Water flask is full");
                }
                if s.p.y < 0. {
                    return Err("The collector is flooded");
                }
                self.garden.flask = max;
                Ok("Filled flask with spring water".into())
            }
            k => {
                let recipe = match k {
                    220 | 224..=227 => 0,
                    221 => 1,
                    222 | 223 | 228 => 2,
                    229..=234 => 3,
                    _ => return Err("Aim at a workshop station"),
                };
                self.stone.craft(recipe, &mut self.bag, c.eye)
            }
        }
    }
}
