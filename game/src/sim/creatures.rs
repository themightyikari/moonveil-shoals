//! Visual limits are applied after the existing process mapping and RAM
//! thresholds. A cap never creates a stand-in or alters the snapshot.
use super::*;
use crate::tune::creatures::{Count, Creatures, CLEANER, LANTERN};

impl World {
    // Auto follows global density. For an explicit count keep fish that
    // already pass density first. Fill any remaining slots from the
    // other genuine processes in stable spawn order.
    pub(super) fn refresh_caps(&mut self) -> [Count; ALL_SPECIES.len()] {
        let mut counts = [Count::default(); ALL_SPECIES.len()];
        let mut needs_fill = false;
        for f in &mut self.fish {
            let id = f.species.index();
            let look = self.process_styles[id];
            let count = &mut counts[id];
            count.total += 1;
            f.appearance = look;
            f.within_cap = f.passes_density(self.density)
                && (look.cap == u8::MAX || count.shown < u16::from(look.cap));
            if f.within_cap {
                count.shown += 1;
            } else if look.cap != u8::MAX {
                needs_fill = true;
            }
        }
        if needs_fill {
            for f in &mut self.fish {
                if f.within_cap || f.appearance.cap == u8::MAX {
                    continue;
                }
                let count = &mut counts[f.species.index()];
                if count.shown < u16::from(f.appearance.cap) {
                    count.shown += 1;
                    f.within_cap = true;
                    continue;
                }
                f.bite = None;
                f.hover = 0.;
                if self.hovered == Some(f.id) {
                    self.hovered = None;
                }
            }
        }
        counts
    }

    pub fn apply_creatures(&mut self, book: &mut Creatures) {
        self.process_styles
            .copy_from_slice(&book.looks[..ALL_SPECIES.len()]);
        book.counts[..ALL_SPECIES.len()].copy_from_slice(&self.refresh_caps());
        book.life = self.lanterns_on;
        let lantern = book.looks[LANTERN];
        if lantern != self.lantern_style {
            let count = lantern.cap as usize;
            self.bubbles
                .retain(|b| !matches!(b.kind,BubbleKind::Lantern(i) if i>=count));
            for (i, f) in self.lanterns.iter_mut().enumerate() {
                if i >= count {
                    f.end_meal();
                } else {
                    f.update(self.time, i, self.fish_scale * lantern.scale(), 0., self.routes.is_some());
                }
            }
            self.lantern_style = lantern;
        }
        self.cleaner_style = book.looks[CLEANER];
        if self.cleaner_style.cap == 0 {
            self.cleaner = None;
        }
        book.counts[LANTERN] = Count {
            shown: if self.lanterns_on {
                u16::from(lantern.cap)
            } else {
                0
            },
            total: lantern::COUNT as u16,
        };
        book.counts[CLEANER] = Count {
            shown: self.cleaner.is_some() as u16,
            total: 1,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::tests::{entry, snapshot};

    fn world() -> World {
        World::new(8, 1.778, vec![], Vec3::ZERO)
    }

    #[test]
    fn cap_preserves_process_identity_scale_and_snapshot() {
        let mut w = world();
        let mut book = Creatures::parse("255-100-0,2-70-4");
        let id = SpeciesId::Bream.index();
        let snap = || {
            snapshot(
                (0..40)
                    .map(|i| entry(&format!("office{i}"), Category::Office, 44., 1.))
                    .collect(),
            )
        };
        w.apply_snapshot(snap());
        w.density = 42;
        let eligible: Vec<_> = w
            .fish
            .iter()
            .filter(|f| f.visible(w.density))
            .map(|f| f.id)
            .collect();
        assert!(eligible.len() > 2);
        let first = w.fish_instances()[id][0];
        w.apply_creatures(&mut book);
        assert_eq!(
            book.counts[id],
            Count {
                shown: 2,
                total: 40
            }
        );
        assert_eq!(w.snapshot.entries.len(), 40);
        let scaled = w.fish_instances();
        let len = |i: &FishInstance| Vec3::new(i.m0[0], i.m1[0], i.m2[0]).length();
        assert!((len(&scaled[id][0]) / len(&first) - 0.7).abs() < 0.0001);
        assert!(scaled[id][0].tint[0] > first.tint[0]);
        w.apply_snapshot(snap());
        let ids: Vec<_> = w
            .fish
            .iter()
            .filter(|f| f.visible(w.density))
            .map(|f| f.id)
            .collect();
        assert_eq!(ids, eligible[..2]);
        book.looks[id].cap = 40;
        w.apply_creatures(&mut book);
        assert_eq!(w.fish_instances()[id].len(), 40);
        book.looks[id].cap = 0;
        w.apply_creatures(&mut book);
        assert!(w.fish_instances()[id].is_empty());
        w.apply_creatures(&mut Creatures::default());
        assert_eq!(w.fish_instances()[id].len(), eligible.len());
    }

    #[test]
    fn hiding_a_giant_preserves_its_only_ram_slot() {
        let mut w = world();
        let mut book = Creatures::default();
        w.giant_kind = 1;
        w.density = 0;
        let high = || {
            snapshot(vec![
                entry("tab", Category::Browser, 2400., 1.),
                entry("ide", Category::Dev, 2200., 1.),
            ])
        };
        w.apply_snapshot(high());
        let owner = w
            .fish
            .iter()
            .find(|f| f.species == SpeciesId::Orca)
            .unwrap()
            .id;
        book.looks[SpeciesId::Orca.index()].cap = 0;
        w.apply_creatures(&mut book);
        w.apply_snapshot(high());
        assert!(w.fish_instances().iter().all(Vec::is_empty));
        assert_eq!(w.fish.iter().filter(|f| f.species.giant()).count(), 1);
        w.apply_creatures(&mut Creatures::default());
        assert_eq!(w.fish.iter().find(|f| f.visible(0)).unwrap().id, owner);
        w.apply_snapshot(snapshot(vec![entry("tab", Category::Browser, 240., 0.)]));
        assert!(!w.fish.iter().any(|f| f.species.giant()));
    }

    #[test]
    fn ambient_cap_never_adds_a_process() {
        let mut w = world();
        let mut book = Creatures::default();
        w.show_lanterns(true);
        book.looks[LANTERN].cap = 3;
        w.apply_creatures(&mut book);
        assert_eq!(w.fish_instances()[0].len(), 3);
        book.looks[LANTERN].cap = 0;
        w.apply_creatures(&mut book);
        assert!(w.fish_instances()[0].is_empty());
        assert!(w.snapshot.entries.is_empty() && w.fish.is_empty());
    }
}
