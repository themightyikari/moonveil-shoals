use super::*;

// A kill is emitted by the damage resolver, never inferred from translated text.
// Poison, splash and a direct hit can arrive during the same simulation step.
thread_local! {static DEFEATED: std::cell::RefCell<Vec<u64>>=const{std::cell::RefCell::new(Vec::new())};}
pub(in crate::island) fn defeated(id: u64) {
    DEFEATED.with_borrow_mut(|ids| ids.push(id))
}
pub(in crate::island) fn reset_events() {
    DEFEATED.with_borrow_mut(Vec::clear)
}
fn chance(hits: u16) -> u64 {
    match hits {
        0..=1 => 3,
        2 => 7,
        3..=4 => 13,
        5..=7 => 22,
        _ => 34,
    }
}
fn roll(seed: u64, id: u64, day: u32) -> u64 {
    let a = id ^ seed.rotate_left(25) ^ (day as u64).wrapping_mul(0x9e3779b97f4a7c15);
    let b = (a ^ (a >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    let c = (b ^ (b >> 27)).wrapping_mul(0x94d049bb133111eb);
    (c ^ (c >> 31)) % 100
}
impl Controls {
    pub(in crate::island::pilot) fn connect(&mut self) {
        self.chain = if self.chain_left > 0. {
            self.chain.saturating_add(1)
        } else {
            1
        };
        self.chain_left = 3.25;
    }
    pub(in crate::island::pilot) fn jump_again(&mut self, c: &mut Camera) -> bool {
        if !self.air_step
            || !c.motion.foot
            || c.motion.fall == 0.
            || self.stamina < 12.
            || self.stagger > 0.
            || self.rolling > 0.
            || self.grip.active()
        {
            return false;
        }
        // Re-pressing early must never lower the original launch velocity.
        let upward = c.motion.fall.max(0.);
        c.motion.fall = upward + (4.25 - 0.7 * upward).max(1.05);
        c.motion.jump_held = true;
        self.stamina -= 12.;
        self.fatigue = self.fatigue.max(0.42);
        self.air_step = false;
        self.jump_queue = 0.;
        true
    }
    pub(super) fn defend(&mut self, damage: u32, shield: u32, front: bool) -> Option<u32> {
        if !front
            || !self.guarding
            || self.stagger > 0.
            || self.rolling > 0.
            || self.attack > 0.
            || damage == 0
        {
            return None;
        }
        let cost = if shield > 0 {
            5. + damage as f32 * 0.43
        } else {
            6. + damage as f32 * 0.72
        };
        self.fatigue = 0.82;
        if self.stamina < cost {
            self.stamina = 0.;
            self.guarding = false;
            self.guard_break = 0.87;
            return None;
        }
        self.stamina -= cost;
        self.block_flash = 0.31;
        self.stop = 0.037;
        self.iframe = 0.18;
        self.parry = 0.;
        Some(if shield > 0 {
            damage.div_ceil(6).saturating_sub(shield)
        } else {
            (damage * 35).div_ceil(100)
        })
    }
    pub(in crate::island::pilot) fn ready_guard(&mut self, on: bool) {
        self.guarding = on
            && self.guard_break <= 0.
            && self.stagger <= 0.
            && self.rolling <= 0.
            && self.attack <= 0.
            && !self.grip.active()
            && self.stamina >= 1.;
    }
}
impl Workshop {
    pub(in crate::island::pilot) fn spoils(&mut self) -> u32 {
        let mut gems = 0;
        DEFEATED.with_borrow_mut(|ids| {
            for id in ids.drain(..) {
                if roll(world::active().seed as u64, id, self.bag.day as u32)
                    < chance(self.controls.chain)
                {
                    gems += 1
                }
            }
        });
        self.gems.rough = self.gems.rough.saturating_add(gems);
        gems
    }
    pub(in crate::island::pilot) fn duel_hud(
        &self,
        ui: &mut super::super::Controls,
        w: f32,
        h: f32,
        c: Camera,
    ) {
        let a = &self.controls;
        let s = ui.s;
        // The map begins at y=125. Stack the three transient readouts in
        // the free space above it even when an attack puts the weapon away.
        let mut plate = |y: f32, text: &str, ink: u32| {
            let len = ui.p.measure(s * 16., true, text) / s;
            let x = w - len - 36.;
            ui.p.rect(
                (x - 12.) * s,
                (y - 4.) * s,
                (len + 24.) * s,
                30. * s,
                4. * s,
                rgba(0x151416, 0.88),
            );
            ui.label(x, y, 16., true, ink, text);
        };
        if let Some(pack) = self.recovery.hint(c) {
            plate(19., &pack, 0xffda93)
        }
        if a.chain_left > 0. {
            plate(
                55.,
                &format!(
                    "{} {}    ·    {}% gem",
                    a.chain,
                    if a.chain == 1 { "hit" } else { "hits" },
                    chance(a.chain)
                ),
                0xffd27e,
            )
        }
        if a.guard_break > 0. {
            plate(91., "Guard broken", 0xff7556)
        } else if a.block_flash > 0. {
            plate(91., "Blocked", 0xffdfab)
        } else if a.guarding {
            plate(
                91.,
                if self.arms.reduction() > 0 {
                    "Shield raised"
                } else {
                    "Weapon guard"
                },
                0xb5dccd,
            )
        }
        if a.chain_left > 0. {
            ui.p.rect(
                (w - 174.) * s,
                (55. + 25.) * s,
                150. * s * (a.chain_left / 3.25),
                2. * s,
                0.,
                rgba(0xe8ae52, 0.95),
            );
        }
        if a.hurt > 0. {
            let pulse = ((a.hurt - 0.54) / 0.28).clamp(0., 1.);
            if pulse > 0. {
                ui.p.rect(0., 0., w * s, h * s, 0., rgba(0xa00c08, 0.22 * pulse));
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn guard_faces_damage_and_exhaustion_breaks_it() {
        let mut c = Controls::default();
        c.ready_guard(true);
        assert_eq!(c.defend(20, 0, false), None);
        assert_eq!(c.stamina, 100.);
        assert_eq!(c.defend(20, 0, true), Some(7));
        assert_eq!(c.defend(20, 3, true), Some(1));
        c.stamina = 3.;
        assert_eq!(c.defend(20, 0, true), None);
        c.ready_guard(true);
        assert!(!c.guarding && c.guard_break > 0.);
    }
    #[test]
    fn jump_consumes_one_airborne_edge() {
        let mut ctrl = Controls::default();
        let mut c = Camera::new();
        c.motion.foot = true;
        c.motion.fall = -1.;
        ctrl.air_step = true;
        assert!(ctrl.jump_again(&mut c));
        assert_eq!(c.motion.fall, 4.25);
        assert!(!ctrl.jump_again(&mut c));
        assert_eq!(ctrl.stamina, 88.);
        c.motion.fall = 6.25;
        ctrl.air_step = true;
        assert!(ctrl.jump_again(&mut c));
        assert!(c.motion.fall > 6.25 && c.motion.fall < 7.6);
        c.motion.foot = false;
        ctrl.air_step = true;
        assert!(!ctrl.jump_again(&mut c));
    }
    #[test]
    fn timed_combo_and_reward_curve() {
        let mut c = Controls::default();
        c.connect();
        c.advance(0.8);
        c.connect();
        assert_eq!(c.chain, 2);
        c.advance(3.3);
        c.connect();
        assert_eq!(c.chain, 1);
        let counts = [1, 2, 3, 5, 8].map(|n| {
            (0..10000)
                .filter(|i| roll(693417, *i, 2) < chance(n))
                .count()
        });
        eprintln!("10k distinct enemy IDs per chain {counts:?}");
        assert!(counts.windows(2).all(|n| n[1] > n[0]));
        assert!((3200..3600).contains(&counts[4]));
    }
}
