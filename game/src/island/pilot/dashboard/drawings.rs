use super::*;
const KEYS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-.'!";
pub(in crate::island::pilot) struct Lettering {
    site: Option<harbor::Site>,
    value: String,
    focus: usize,
    notice: String,
    replace: bool,
}
impl Lettering {
    fn push(&mut self, c: char) {
        if !c.is_ascii_graphic() && c != ' ' {
            return;
        }
        if self.replace {
            self.value.clear();
            self.replace = false
        }
        if self.value.len() < 16 {
            self.value.push(c)
        }
        self.notice.clear()
    }
    pub(super) fn draw(&self, ui: &mut Controls, w: f32, h: f32, pad: bool) {
        let x = (w - 584.) / 2.;
        let y = (h - 430.) / 2.;
        ui.panel(x, y, 584., 430.);
        ui.label(
            x + 25.,
            y + 18.,
            22.,
            true,
            GOLD,
            if self.site.is_some() {
                "Write a sign"
            } else {
                "Rename blueprint"
            },
        );
        ui.label(
            x + 26.,
            y + 59.,
            25.,
            true,
            LIGHT,
            &format!("{}_", self.value),
        );
        ui.label(
            x + 465.,
            y + 64.,
            15.,
            false,
            MUTED,
            &format!("{} / 16", self.value.len()),
        );
        for i in 0..KEYS.len() {
            let t = (KEYS[i] as char).to_string();
            ui.button(
                x + 23. + 54. * (i % 10) as f32,
                y + 108. + 49. * (i / 10) as f32,
                50.,
                44.,
                &t,
                Action::Desk(Cmd::Letter(i)),
                i == self.focus,
            )
        }
        for (i, s) in ["Space", "Erase", "Cancel", "Save"].iter().enumerate() {
            ui.button(
                x + 23. + 135. * i as f32,
                y + 314.,
                131.,
                44.,
                s,
                Action::Desk(Cmd::Letter(40 + i)),
                false,
            );
        }
        let msg = if !self.notice.is_empty() {
            &self.notice
        } else if pad {
            "A   Type     X   Erase     Y   Space     Menu   Save     B   Cancel"
        } else {
            "Type to replace     Backspace   Edit     Enter   Save     Esc   Cancel"
        };
        ui.label(x + 24., y + 380., 15., true, GOLD, msg);
    }
}
impl Pilot {
    pub(in crate::island::pilot) fn start_lettering(
        &mut self,
        site: Option<harbor::Site>,
        value: String,
    ) {
        self.sheet(Some(Sheet::Pause));
        self.desk.lettering = Some(Lettering {
            site,
            value,
            focus: 0,
            notice: String::new(),
            replace: true,
        });
    }
    pub(in crate::island::pilot) fn letter_key(&mut self, k: K, text: Option<&str>) {
        match k {
            K::Enter | K::NumpadEnter => self.letter_action(43),
            K::Escape => self.letter_action(42),
            K::Backspace => self.letter_action(41),
            _ => {
                if let (Some(t), Some(e)) = (text, &mut self.desk.lettering) {
                    for c in t.chars() {
                        e.push(c)
                    }
                }
            }
        }
    }
    pub(in crate::island::pilot) fn letter_pad(
        &mut self,
        dx: i32,
        dy: i32,
        choose: bool,
        back: bool,
        erase: bool,
        space: bool,
        save: bool,
    ) {
        if let Some(e) = &mut self.desk.lettering {
            e.focus = (e.focus as i32 + dx + 10 * dy).rem_euclid(40) as usize;
            let i = e.focus;
            if back {
                self.letter_action(42)
            } else if save {
                self.letter_action(43)
            } else if erase {
                self.letter_action(41)
            } else if space {
                self.letter_action(40)
            } else if choose {
                self.letter_action(i)
            }
        }
    }
    pub(super) fn letter_action(&mut self, n: usize) {
        let Some(e) = &mut self.desk.lettering else {
            return;
        };
        match n {
            0..=39 => e.push(KEYS[n] as char),
            40 => e.push(' '),
            41 => {
                e.replace = false;
                e.value.pop();
            }
            42 | 43 => {
                let site = e.site;
                if n == 43 {
                    if e.value.trim().is_empty() {
                        e.notice = "Enter a name first".into();
                        return;
                    }
                    let v = e.value.trim();
                    let w = &mut self.workshop;
                    let result = match site {
                        Some(s) => furnish::act(s, Some(v), self.cam.eye),
                        None => w.bp_rename(w.plan_index, v),
                    };
                    match result {
                        Ok(msg) => {
                            w.rebuild = true;
                            w.save_at = Some(self.clock + 0.4);
                            self.tell(msg)
                        }
                        Err(err) => {
                            e.notice = err;
                            return;
                        }
                    }
                }
                if site.is_some() {
                    self.sheet(None)
                } else {
                    self.sheet(Some(Sheet::Plans));
                    self.desk.tab = BOOK_TAB;
                    self.desk.focus = 0
                }
            }
            _ => {}
        }
    }
    pub(super) fn drawing_action(&mut self, i: usize) -> bool {
        let w = &mut self.workshop;
        let len = w.bp_list().len();
        let ix = w.plan_index.min(len.saturating_sub(1));
        let desk = &mut self.desk;
        let confirmed = desk.confirm_action.take() == Some((i, ix));
        desk.draft_notice.clear();
        if let Some((slot, k)) = desk.variant {
            let slots = w.bp_variants(ix);
            if slot >= slots.len() {
                desk.variant = None;
                desk.focus = 0;
                return true;
            }
            match i {
                0 | 1 => {
                    let s = if i == 0 {
                        (slot + slots.len() - 1) % slots.len()
                    } else {
                        (slot + 1) % slots.len()
                    };
                    desk.variant = Some((s, slots[s].1));
                }
                2 | 3 => {
                    let opts = w.bp_options(ix, slot);
                    if !opts.is_empty() {
                        let j = opts.iter().position(|&v| v == k).unwrap_or(0);
                        let next = if i == 2 {
                            (j + opts.len() - 1) % opts.len()
                        } else {
                            (j + 1) % opts.len()
                        };
                        desk.variant = Some((slot, opts[next]));
                    }
                }
                4 => match w.bp_stage(ix, slot, k) {
                    Ok(note) => {
                        desk.draft_notice = note;
                        if let Some((_, first)) = w.bp_variants(ix).first() {
                            desk.variant = Some((0, *first));
                            desk.focus = 1;
                        }
                    }
                    Err(msg) => desk.draft_notice = msg,
                },
                5 => match w.bp_variant_save(ix, slot, k) {
                    Ok(note) => {
                        desk.draft_notice = note;
                        w.plan_index = w.bp_list().len().saturating_sub(1);
                        w.save_at = Some(self.clock + 0.3);
                        desk.variant = None;
                        desk.focus = 0
                    }
                    Err(msg) => desk.draft_notice = msg,
                },

                _ => {}
            }
            return true;
        }
        match i {
            0 if len == 0 => desk.draft_notice = "Capture a building first".into(),
            0 | 1 => {
                if let Some(n) = w.bp_active() {
                    if i == 1 || ix != n {
                        desk.draft_notice = "Finish or cancel the current site first".into();
                        return true;
                    }
                }
                return false;
            }
            2 | 3 if len > 0 => {
                w.plan_index = (ix + if i == 3 { 1 } else { len - 1 }) % len;
                desk.focus = 0;
            }
            4 if len > 0 => self.start_lettering(None, String::new()),
            6 if w.bp_active().is_none() => desk.draft_notice = "There is no marked site".into(),
            5 | 6 if !confirmed => {
                desk.confirm_action = Some((i, ix));
                desk.draft_notice = if i == 5 {
                    "Select Delete again to confirm"
                } else {
                    "Select Cancel again to recover deposits"
                }
                .into()
            }
            5 => {
                desk.draft_notice = w.bp_delete(ix).unwrap_or_else(|e| e);
                w.plan_index = w
                    .bp_active()
                    .unwrap_or(ix.min(w.bp_list().len().saturating_sub(1)));
                w.save_at = Some(self.clock + 0.3);
                desk.focus = 0
            }
            6 => {
                desk.draft_notice = w.bp_cancel();
                w.save_at = Some(self.clock + 0.3);
                desk.focus = 0;
            }
            7 if w.bp_active().is_some() => {
                desk.draft_notice = "Finish or cancel the marked site first".into()
            }
            7 => {
                w.bp_discard();
                if let Some((_, k)) = w.bp_variants(ix).first() {
                    desk.variant = Some((0, *k));
                    desk.focus = 0
                } else {
                    desk.draft_notice =
                        "No matching replacements. Try the cottage or gatehouse.".into()
                }
            }
            8..=9 => {
                desk.tab = [48, 56][i - 8];
                desk.focus = 0
            }
            _ => desk.draft_notice = "Select a saved plan first".into(),
        }
        true
    }
}
fn line(ui: &mut Controls, x: f32, y: f32, width: f32, size: f32, color: u32, text: &str) {
    let width_px = ui.p.measure(size * ui.s, true, text).max(1.);
    ui.label(
        x,
        y,
        size * (width * ui.s / width_px).min(1.),
        true,
        color,
        text,
    )
}
impl Desk {
    pub(super) fn drawings(
        &self,
        ui: &mut Controls,
        w: f32,
        h: f32,
        work: &workshop::Workshop,
        pad: bool,
    ) {
        let x = w - 424.;
        let y = (h - 570.) / 2.;
        ui.panel(x, y, 409., 570.);
        ui.button(
            x + 13.,
            y + 12.,
            53.,
            34.,
            if pad { "LB" } else { "Q" },
            Action::Desk(Cmd::Tab(BOOK_TAB - 1)),
            false,
        );
        ui.button(
            x + 343.,
            y + 12.,
            53.,
            34.,
            if pad { "RB" } else { "E" },
            Action::Desk(Cmd::Tab(0)),
            false,
        );
        ui.label(
            x + 140.,
            y + 15.,
            22.,
            true,
            GOLD,
            if self.variant.is_some() {
                "Edit design"
            } else {
                "Blueprints"
            },
        );
        let plans = work.bp_list();
        let active = work.bp_active();
        let ix = work.plan_index;
        line(
            ui,
            x + 18.,
            y + 57.,
            372.,
            19.,
            LIGHT,
            &format!(
                "{}/{}   {}",
                (ix + 1).min(plans.len()),
                plans.len(),
                work.selected_plan()
            ),
        );
        let bill = if self.variant.is_some() {
            work.hint.clone()
        } else if ix < plans.len() {
            work.bp_bill(ix)
        } else {
            String::new()
        };
        let hint = if self.variant.is_some() {
            "Preview"
        } else if active == Some(ix) {
            "Marked site   /   Remaining materials"
        } else {
            "Materials needed"
        };
        ui.label(x + 18., y + 88., 14., true, MUTED, hint);
        let mut row = String::new();
        let mut by = y + 108.;
        for token in bill.split_whitespace() {
            if ui.p.measure(14. * ui.s, true, &format!("{row} {token}")) > ui.s * 370.
                && by < y + 141.
            {
                ui.label(x + 18., by, 14., true, GOLD, &row);
                row.clear();
                by += 17.;
            }
            row.push_str(token);
            row.push(' ');
        }
        line(ui, x + 18., by, 372., 14., GOLD, row.trim());
        let buttons: &[&str] = if let Some((slot, k)) = self.variant {
            let slots = work.bp_variants(ix);
            if let Some((name, old)) = slots.get(slot) {
                let opts = work.bp_options(ix, slot);
                let cur = opts.iter().position(|&v| v == k).unwrap_or(0);
                line(
                    ui,
                    x + 18.,
                    y + 315.,
                    372.,
                    16.,
                    MUTED,
                    &format!("{}   /   {} groups", name, slots.len()),
                );
                line(
                    ui,
                    x + 18.,
                    y + 341.,
                    372.,
                    17.,
                    LIGHT,
                    &format!(
                        "Current    {}     •     {} edits",
                        workshop::name(*old),
                        work.bp_staged()
                    ),
                );
                line(
                    ui,
                    x + 18.,
                    y + 368.,
                    372.,
                    18.,
                    GOLD,
                    &format!("{}/{}    {}", cur + 1, opts.len(), workshop::name(k)),
                );
            }
            &[
                "Previous group",
                "Next group",
                "Previous piece",
                "Next piece",
                "Apply swap",
                "Save copy",
            ]
        } else {
            &workshop::ACTIONS
        };
        for (i, label) in buttons.iter().enumerate() {
            let a = x + 13. + 194. * (i % 2) as f32;
            let b = y + 166. + 48. * (i / 2) as f32;
            let caption = if i == 0 && active == Some(ix) {
                "Resume deposit"
            } else {
                label
            };
            ui.button(
                a,
                b,
                189.,
                43.,
                caption,
                Action::Desk(Cmd::Row(i)),
                i == self.focus,
            )
        }
        let mut y2 = y + 414.;
        let mut words = String::new();
        let help = if self.variant.is_some() {
            "Apply swaps to matching pieces, then save a copy. Back discards your edits. The original stays in the library."
        } else {
            workshop::DESCRIPTIONS[self.focus]
        };
        for word in help.split_whitespace() {
            if ui.p.measure(15. * ui.s, false, &format!("{words} {word}")) > ui.s * 370. {
                ui.label(x + 18., y2, 15., false, LIGHT, &words);
                words.clear();
                y2 += 20.;
            }
            words.push_str(word);
            words.push(' ');
        }
        ui.label(x + 18., y2, 15., false, LIGHT, &words);
        let text = if self.draft_notice.is_empty() && self.variant.is_some() {
            if pad {
                "LT / RT   Turn model"
            } else {
                "R   Turn model"
            }
        } else if self.draft_notice.is_empty() {
            &work.hint
        } else {
            &self.draft_notice
        };
        line(ui, x + 18., y + 479., 372., 15., GOLD, text);
        line(
            ui,
            x + 18.,
            y + 504.,
            372.,
            14.,
            MUTED,
            if pad {
                "D-pad   Choose      A   Select      B   Back"
            } else {
                "Arrows   Choose       Enter   Select       Esc   Back"
            },
        );
        let editing = self.variant.is_some();
        if !editing {
            ui.button(x + 210., y + 526., 184., 32., if pad { "Y   Hammer" } else { "0   Hammer" },
                Action::Build(Build::Tool(homestead::HAMMER)), work.held_tool() == homestead::HAMMER);
        }
        ui.button(
            x + 14.,
            y + 526.,
            if editing { 380. } else { 189. },
            32.,
            if self.variant.is_some() {
                "Discard edits"
            } else {
                "Back"
            },
            Action::Desk(Cmd::Back),
            false,
        );
    }
}
