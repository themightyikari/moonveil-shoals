//! A slot edits every instance of a matching plan ID. Keep the source
//! immutable until a separate copy is explicitly saved to the library.
use super::*;
use furnish::{spec, Mode};
use std::cell::Ref;

struct Slot {
    count: usize,
    options: Vec<usize>,
}
pub(super) struct Catalog {
    index: usize,
    slots: Vec<Slot>,
    preview: Option<(usize, usize, Design)>,
}

pub(super) struct Draft {
    index: usize,
    count: usize,
    plan: Design,
}

// Matching bounds alone would allow a roof valley to replace a hip, a solid
// wall to close a passage, or a tall portcullis to lift through an upper floor.
fn family(k: usize) -> Option<usize> {
    Some(match k {
        344..=346 | 350 | 359 | 361 | 362 | 415 => 344,
        347 | 348 => 347,
        349 | 351 | 353 | 360 | 363 | 419 => 349,
        354 | 355 => 354,
        364..=373 => 364,
        374..=383 => 374,
        384..=393 => 384,
        394..=403 => 394,
        404..=413 => 404,
        420..=423 => 420,
        424..=428 | 431 => 424,
        429 | 430 | 432 | 530 => 429,
        434..=443 | 526 | 529 => 434,
        444..=453 => 444,
        454..=463 => 454,
        464..=466 => 464,
        467..=469 => 467,
        474..=483 | 531 => 474,
        484 | 486 | 492 => 484,
        485 | 487..=491 | 493 | 532 => 485,
        494..=503 | 524 | 525 => 494,
        504..=508 => 504,
        514..=518 => 514,
        527 | 528 => 527,
        534..=543 => 534,
        _ => return None,
    })
}

fn fitting(part: &Part) -> bool {
    (furnish::FIRST..furnish::END).contains(&part.k)
}
fn site(part: &Part) -> harbor::Site {
    harbor::Site {
        k: part.k,
        p: part.p,
        rot: part.turn,
    }
}
fn dimensions(part: &Part) -> Vec3 {
    rotate(spec(part.k).dims, part.turn).abs()
}

// Worktops can have different heights. Carry all attached dishes and tools
// with their support, rejecting swaps that would overhang or hit a neighbour.
fn substitute(design: &Design, old: usize, new: usize) -> Option<Design> {
    if family(old)? != family(new)? || spec(old).mode != spec(new).mode {
        return None;
    }
    let mut copy = design.clone();
    if old == new {
        return Some(copy);
    }
    for part in copy.parts.iter_mut().filter(|p| p.k == old) {
        part.k = new;
    }
    if spec(old).dims == spec(new).dims && spec(old).mode != Mode::Furniture {
        return Some(copy);
    }
    if matches!(spec(old).mode, Mode::Furniture | Mode::Prop) {
        for (a, base) in design
            .parts
            .iter()
            .enumerate()
            .filter(|(_, b)| family(b.k) == Some(344))
        {
            let surface = base.p.y + spec(base.k).top;
            let table = dimensions(base);
            for (b, item) in design.parts.iter().enumerate() {
                if (base.k != old && item.k != old)
                    || !fitting(item)
                    || spec(item.k).mode != Mode::Prop
                {
                    continue;
                }
                let delta = (item.p - base.p).abs();
                if (item.p.y - surface).abs() > 0.045 || delta.x > table.x || delta.z > table.z {
                    continue;
                }
                let target = dimensions(&copy.parts[a]);
                let reach = delta + dimensions(&copy.parts[b]);
                if reach.x > target.x + 0.001 || reach.z > target.z + 0.001 {
                    return None;
                }
                copy.parts[b].p.y = base.p.y + spec(copy.parts[a].k).top;
            }
        }
    }
    for (a, part) in copy.parts.iter().enumerate() {
        if *part == design.parts[a] {
            continue;
        }
        for (b, other) in copy.parts.iter().enumerate() {
            if a != b && fitting(other) && furnish::overlaps(site(part), site(other)) {
                return None;
            }
        }
    }
    Some(copy)
}

impl Catalog {
    fn collect(index: usize, plan: &Design) -> Self {
        let mut counts = std::collections::BTreeMap::new();
        for part in &plan.parts {
            if family(part.k).is_some() {
                *counts.entry(part.k).or_insert(0usize) += 1;
            }
        }
        let mut slots = Vec::new();
        for (old, count) in counts {
            let mut options = vec![old];
            for new in furnish::FIRST..furnish::END {
                if old != new && family(new) == family(old) && substitute(plan, old, new).is_some()
                {
                    options.push(new);
                }
            }
            if options.len() > 1 {
                slots.push(Slot { count, options });
            }
        }
        // Start with the largest changes to the building's appearance.
        slots.sort_by_key(|s| match spec(s.options[0]).mode {
            Mode::Roof => 0,
            Mode::Wall | Mode::Arch | Mode::Door => 1,
            Mode::Floor | Mode::Column | Mode::Beam => 2,
            _ => 3,
        });
        Self {
            index,
            slots,
            preview: None,
        }
    }
}
impl Library {
    fn working_plan(&self, i: usize) -> Option<&Design> {
        if let Some(d) = self.draft.as_ref().filter(|d| d.index == i) {
            return Some(&d.plan);
        }
        self.plans.get(i)
    }
    fn set_draft(&mut self, draft: Option<Draft>) {
        self.draft = draft;
        self.cache.take();
        self.variants.take();
    }
    fn slots(&self, i: usize) -> Option<Ref<'_, Vec<Slot>>> {
        let plan = self.working_plan(i)?;
        if self.local == Some(i) {
            return None;
        }
        if self.variants.borrow().as_ref().map(|s| s.index) != Some(i) {
            self.variants.replace(Some(Catalog::collect(i, plan)));
        }
        Some(Ref::map(self.variants.borrow(), |v| {
            &v.as_ref().unwrap().slots
        }))
    }
    fn variant(&self, i: usize, slot: usize, k: usize) -> Option<Ref<'_, (usize, usize, Design)>> {
        let slots = self.slots(i)?;
        let choices = &slots.get(slot)?.options;
        if !choices.contains(&k) {
            return None;
        }
        let old = choices[0];
        drop(slots);
        let mut catalog = self.variants.borrow_mut();
        let cache = &mut catalog.as_mut()?.preview;
        if cache.as_ref().map(|(a, b, _)| (*a, *b)) != Some((old, k)) {
            *cache = Some((old, k, substitute(self.working_plan(i)?, old, k)?));
        }
        drop(catalog);
        Ref::filter_map(self.variants.borrow(), |v| v.as_ref()?.preview.as_ref()).ok()
    }
}
impl Workshop {
    pub(in crate::island) fn bp_staged(&self) -> usize {
        self.blueprints.draft.as_ref().map_or(0, |d| d.count)
    }

    pub(in crate::island) fn bp_discard(&mut self) {
        self.blueprints.set_draft(None);
    }

    pub(in crate::island) fn bp_stage(
        &mut self,
        i: usize,
        slot: usize,
        k: usize,
    ) -> Result<String, String> {
        if self.blueprints.draft.as_ref().is_some_and(|d| d.index != i) {
            return Err("Save or discard the current draft first".into());
        }
        let variant = self
            .blueprints
            .variant(i, slot, k)
            .ok_or("Choose a compatible piece")?;
        if variant.0 == k {
            return Err("Choose a different piece first".into());
        }
        let plan = variant.2.clone();
        drop(variant);
        let count = self.bp_staged() + 1;
        self.blueprints.set_draft(Some(Draft {
            index: i,
            count,
            plan,
        }));
        Ok(format!("Staged {}", spec(k).name))
    }

    pub(in crate::island) fn bp_variants(&self, i: usize) -> Vec<(String, usize)> {
        let Some(slots) = self.blueprints.slots(i) else {
            return vec![];
        };
        slots
            .iter()
            .enumerate()
            .map(|(n, s)| {
                let k = s.options[0];
                let suffix = if s.count == 1 { "" } else { "s" };
                (
                    format!("{}. {} · {} piece{}", n + 1, spec(k).name, s.count, suffix),
                    k,
                )
            })
            .collect()
    }

    pub(in crate::island) fn bp_options(&self, i: usize, slot: usize) -> Vec<usize> {
        self.blueprints
            .slots(i)
            .and_then(|slots| slots.get(slot).map(|s| s.options.clone()))
            .unwrap_or_default()
    }

    pub(in crate::island) fn bp_variant_preview(
        &mut self,
        c: Camera,
        i: usize,
        slot: usize,
        k: usize,
        r: u8,
    ) -> String {
        self.blueprints.selection = None;
        let Some(variant) = self.blueprints.variant(i, slot, k) else {
            return "Choose a compatible piece".into();
        };
        let (old, _, plan) = &*variant;
        let pose = Pose {
            pos: Vec3::ZERO,
            turn: r % 4,
        };
        let mut cache = self.blueprints.cache.take();
        let ghost = layout::cached(self, &mut cache, c, i, pose, false, Some((plan, *old, k)));
        ghost.draw(&mut self.ghost);
        let status = ghost
            .problem
            .clone()
            .unwrap_or_else(|| plan.cost().describe());
        self.blueprints.cache.replace(cache);
        status
    }

    pub(in crate::island) fn bp_variant_save(
        &mut self,
        i: usize,
        slot: usize,
        k: usize,
    ) -> Result<String, String> {
        if self.blueprints.plans.len() >= MAX_PLANS {
            return Err("Delete an unused plan first".into());
        }
        let variant = self
            .blueprints
            .variant(i, slot, k)
            .ok_or("Choose a compatible piece")?;
        if variant.0 == k && !self.blueprints.draft.as_ref().is_some_and(|d| d.index == i) {
            return Err("Choose a different piece first".into());
        }
        let mut copy = variant.2.clone();
        drop(variant);
        let base = copy.name.chars().take(27).collect::<String>();
        copy.name = (2..=MAX_PLANS + 2)
            .map(|n| format!("{} #{}", base.trim_end(), n))
            .find(|candidate| !self.blueprints.plans.iter().any(|p| p.name == *candidate))
            .ok_or("Choose another name")?;
        let message = format!("Saved {}", copy.name);
        self.blueprints.edit(|plans| plans.push(copy))?;
        Ok(message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slot(w: &Workshop, k: usize) -> usize {
        w.bp_variants(1)
            .iter()
            .position(|(_, id)| *id == k)
            .unwrap()
    }

    #[test]
    fn staged_edits_merge_and_publish_once_without_spending() {
        let mut w = Workshop::default();
        let original = w.blueprints.plans.clone();
        let wallet = w.timber;
        w.bp_stage(1, slot(&w, 505), 507).unwrap();
        assert_eq!(w.bp_staged(), 1);
        let second = slot(&w, 506);
        assert!(w.bp_stage(1, second, 514).is_err());
        assert_eq!(w.bp_staged(), 1);
        w.bp_stage(1, second, 507).unwrap();
        assert_eq!(w.bp_staged(), 2);
        assert!(w.blueprints.plans == original);
        let merged = slot(&w, 507);
        assert_eq!(w.bp_options(1, merged)[0], 507);
        w.bp_variant_save(1, merged, 507).unwrap();
        assert_eq!(w.bp_staged(), 0);
        assert_eq!(w.timber, wallet);
        assert_eq!(w.blueprints.plans.len(), original.len() + 1);
        assert!(w.blueprints.plans[..original.len()] == original[..]);
        let copy = w.blueprints.plans.last().unwrap();
        for (a, b) in original[1].parts.iter().zip(&copy.parts) {
            assert_eq!(b.k, if matches!(a.k, 505 | 506) { 507 } else { a.k });
        }
    }

    #[test]
    fn discarded_or_reloaded_drafts_leave_saved_plans_unchanged() {
        let mut w = Workshop::default();
        let cottage = w.bp_variants(1);
        let gatehouse = w.bp_variants(2);
        w.bp_stage(1, slot(&w, 505), 507).unwrap();
        assert_ne!(w.bp_variants(1), cottage);
        assert_eq!(w.bp_variants(2), gatehouse);
        assert!(w.bp_stage(2, 0, gatehouse[0].1).is_err());
        let before = w.blueprints.save();
        w.bp_discard();
        assert_eq!(w.bp_staged(), 0);
        assert_eq!(w.bp_variants(1), cottage);
        w.bp_stage(1, slot(&w, 505), 508).unwrap();
        w.blueprints = Library::load(&before);
        assert_eq!(w.bp_staged(), 0);
        assert_eq!(w.bp_variants(1), cottage);
    }

    #[test]
    fn cottage_copy_keeps_the_source_and_changes_only_quoted_roof_tiles() {
        let mut w = Workshop::default();
        let originals = w.blueprints.plans.clone();
        let count = originals[1].parts.iter().filter(|p| p.k == 505).count() as u32;
        let slot = w
            .bp_variants(1)
            .iter()
            .position(|(_, k)| *k == 505)
            .unwrap();
        let choices = w.bp_options(1, slot);
        assert_eq!(choices[0], 505);
        assert!(choices.contains(&507));
        for forbidden in [505, 515, 509, 344, usize::MAX] {
            assert!(w.bp_variant_save(1, slot, forbidden).is_err());
        }
        assert!(w.bp_variants(0).is_empty());
        assert!(w.bp_options(usize::MAX, slot).is_empty());
        assert!(w.bp_variant_save(1, usize::MAX, 507).is_err());
        assert!(w.blueprints.plans == originals);
        w.bp_variant_save(1, slot, 507).unwrap();
        let loaded = Library::load(&w.blueprints.save());
        assert!(loaded.plans[..originals.len()] == originals[..]);
        let copy = &loaded.plans[originals.len()];
        assert_ne!(copy.name, originals[1].name);
        assert_eq!(copy.parts.len(), originals[1].parts.len());
        assert_eq!(copy.cost().0[1], originals[1].cost().0[1] + 4 * count);
        for (before, after) in originals[1].parts.iter().zip(&copy.parts) {
            let mut expected = before.clone();
            if expected.k == 505 {
                expected.k = 507;
            }
            assert!(expected == *after);
        }
    }

    #[test]
    fn replacement_carries_props_with_rotated_tables_and_checks_all_clearances() {
        let mut d = Design {
            name: "Desk".into(),
            parts: vec![
                Part::new(344, Vec3::ZERO, 1),
                Part::new(364, vec3(0., 0.82, 0.5), 0),
            ],
        };
        let copy = substitute(&d, 344, 345).unwrap();
        assert_eq!(copy.parts[1].p.y, spec(345).top);
        assert_eq!(d.parts[1].p.y, spec(344).top);
        assert!(substitute(&d, 344, 346).is_none());
        d.parts.push(Part::new(365, vec3(0., 0.82, 0.1), 0));
        assert!(substitute(&d, 364, 373).is_none());
        d.parts.push(Part::new(485, vec3(0., 0.905, 0.5), 0));
        assert!(substitute(&d, 344, 345).is_none());
    }

    #[test]
    fn gatehouse_and_sign_replacements_preserve_passages_and_text() {
        let w = Workshop::default();
        let slots = w.bp_variants(2);
        assert!(slots.iter().any(|(_, k)| spec(*k).mode == Mode::Arch));
        for (slot, (_, k)) in slots.iter().enumerate() {
            let options = w.bp_options(2, slot);
            assert!(options.len() > 1 && options[0] == *k);
            assert!(options.iter().all(|q| spec(*q).mode == spec(*k).mode));
        }
        let d = Design {
            name: "Sign".into(),
            parts: vec![Part {
                text: "FRESH FISH".into(),
                ..Part::new(423, Vec3::ZERO, 0)
            }],
        };
        assert_eq!(
            substitute(&d, 423, 420).unwrap().parts[0].text,
            "FRESH FISH"
        );
    }
}
