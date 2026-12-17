use super::*;

pub(in crate::island::pilot) const BOOK: usize = furnish::END;
pub(in crate::island::pilot) const CAPTURE: usize = BOOK + 1;
pub(in crate::island::pilot) const ACTIONS: [&str; 10] = [
    "Place blueprint",
    "Capture building",
    "Previous plan",
    "Next plan",
    "Rename",
    "Delete plan",
    "Cancel site",
    "Edit design",
    "Interiors",
    "Architecture",
];
pub(in crate::island::pilot) const DESCRIPTIONS:[&str;10]=[
    "Aim at land and rotate. Place once to mark the site. Use again to deposit materials until complete.",
    "Aim at your building. Rotate to resize the selection. Use to save a copy without moving the original.",
    "Browse earlier designs in your library.",
    "Browse later designs in your library.",
    "Name the selected design. Saved plans are shared across worlds.",
    "Select twice to permanently remove the selected design. Existing buildings remain in the world.",
    "Select twice to clear the marked site and recover materials already deposited.",
    "Swap matching parts, preview the result and save a new design. The original stays in your library.",
    "Browse kitchen furniture, tableware, food and shop signs.",
    "Browse doors, stonework, roofs and timber frames.",
];
impl Workshop {
    pub(in crate::island::pilot) fn radius(&self) -> f32 {
        [3.5, 6., 10., 16., 24.][self.survey_size as usize % 5]
    }
    pub(in crate::island::pilot) fn selected_plan(&self) -> String {
        self.bp_list()
            .get(self.plan_index)
            .cloned()
            .unwrap_or_else(|| "No design selected".into())
    }
    pub(super) fn draft_preview(&mut self, c: Camera) -> String {
        if self.tool == CAPTURE {
            let r = self.radius();
            return format!("{r} m    /    {}", self.bp_select_preview(c, r));
        }
        if self.tool != BOOK {
            return DESCRIPTIONS[self.tool - BOOK].to_string();
        }
        let idx = self.bp_active().unwrap_or(self.plan_index);
        let heading = self.bp_list().get(idx).cloned().unwrap_or_default();
        let hint = self.bp_preview(c, idx, self.turn);
        format!("{heading}    /    {hint}")
    }
    pub(super) fn use_draft(&mut self, c: Camera) -> Result<String, String> {
        if self.tool == CAPTURE {
            let name = format!("House {}", self.bp_list().len() + 1);
            let note = self.bp_capture(c, self.radius(), &name)?;
            self.plan_index = self.bp_list().len().saturating_sub(1);
            self.tool = BOOK;
            self.turn = 0;
            return Ok(note);
        }
        let idx = self.bp_active().unwrap_or(self.plan_index);
        let result = self.bp_deposit(c, idx, self.turn)?;
        if self.bp_active().is_none() {
            self.sound = 7;
            self.open = false;
            self.bag.invalidate();
        }
        Ok(result)
    }
    fn furnishing_check(&self, b: &furnish::Item, err: Option<&str>) -> Result<(), String> {
        if let Some(e) = err {
            return Err(e.into());
        }
        let spec = furnish::spec(b.s.k);
        let r = spec.dims.x.min(spec.dims.z).min(0.34);
        if self.camp.protected(b.s.p, r)
            || self.bag.protects(b.s.p, r)
            || garden::protects(b.s.p, r)
            || routes::protects(b.s.p, r)
        {
            return Err("Leave space around the existing fixture".into());
        }
        self.payable(spec.cost)
    }
    pub(super) fn furnishing_preview(&mut self, c: Camera) -> String {
        let (b, err) = furnish::plan(c, self.tool, self.turn, self.snap);
        let ok = self.furnishing_check(&b, err);
        furnish::draw(&mut self.ghost, &b);
        camp::color(&mut self.ghost, ok.is_ok());
        ok.err().unwrap_or_else(|| {
            match furnish::spec(self.tool).mode {
                furnish::Mode::Sign => "Place, then interact to write",
                furnish::Mode::Prop => "Place on a counter or floor",
                _ => "Place",
            }
            .into()
        })
    }
    pub(super) fn use_furnishing(&mut self, c: Camera) -> Result<String, String> {
        let (b, err) = furnish::plan(c, self.tool, self.turn, self.snap);
        self.furnishing_check(&b, err)?;
        furnish::append(&[b])?;
        self.pay_marine(furnish::spec(self.tool).cost, false);
        self.bag.invalidate();
        self.rebuild = true;
        self.sound = 7;
        Ok(format!("Placed {}", name(self.tool)))
    }
}
