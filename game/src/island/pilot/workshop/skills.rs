//! Per-world practice, diving and deep-water finds.
use super::*;
use std::collections::BTreeMap;
mod veins;

const CHOP: usize = 0;
const RUN: usize = 1;
const SWIM: usize = 2;
const DIVE: usize = 3;
const NAMES: [&str; 4] = ["Woodcutting", "Running", "Swimming", "Breath control"];
const CAP: u32 = 100;
const START_AIR: f32 = 44.;
#[cfg(test)]
mod tests;

// Store total practice so a fractional second survives a save or level change.
// The first rank takes eight connected cuts or twenty seconds of active movement.
fn threshold(rank: u32) -> f64 {
    let n = rank as f64;
    n * (7.5 + 0.5 * n)
}
fn rank(xp: f64) -> u32 {
    (((225. + 8. * xp).sqrt() - 15.) * 0.5)
        .floor()
        .clamp(0., CAP as f64) as u32
}
pub(in crate::island) struct Skills {
    pub prisms: u32,
    xp: [f64; 4],
    air: f32,
    spent: bool,
    drying: BTreeMap<[i32; 2], f32>,
    toast: Option<(usize, f32)>,
}

impl Default for Skills {
    fn default() -> Self {
        Self {
            prisms: 0,
            xp: [0.; 4],
            air: START_AIR,
            spent: false,
            drying: Default::default(),
            toast: None,
        }
    }
}

impl Skills {
    pub fn save(&self) -> Value {
        json!({"practice":self.xp,"air":self.air,"prisms":self.prisms,
            "veins":self.drying.iter().collect::<Vec<_>>()})
    }
    pub fn load(v: &Value) -> Self {
        let mut s = Self::default();
        for (i, xp) in s.xp.iter_mut().enumerate() {
            *xp = v["practice"][i]
                .as_f64()
                .unwrap_or_default()
                .clamp(0., threshold(CAP));
        }
        s.prisms = v["prisms"].as_u64().unwrap_or_default().min(1_000_000) as u32;
        s.air = (v["air"].as_f64().unwrap_or(s.capacity() as f64) as f32).clamp(0., s.capacity());
        for a in v["veins"].as_array().into_iter().flatten().take(4096) {
            if let Ok((key, left)) = serde_json::from_value::<([i32; 2], f32)>(a.clone()) {
                if left > 0. {
                    s.drying.insert(key, left.min(veins::REGROW));
                }
            }
        }
        s
    }
    fn bonus(&self, i: usize) -> f32 {
        (rank(self.xp[i]) as f32 / CAP as f32).sqrt()
    }
    fn practice(&mut self, i: usize, effort: f64, rested: bool) -> bool {
        let old = rank(self.xp[i]);
        self.xp[i] =
            (self.xp[i] + effort.max(0.) * if rested { 1.25 } else { 1. }).min(threshold(CAP));
        if old == rank(self.xp[i]) {
            return false;
        }
        self.toast = Some((i, 2.6));
        true
    }
    pub(super) fn chop(&mut self, rested: bool) {
        self.practice(CHOP, 1., rested);
    }
    pub(in crate::island::pilot) fn chop_cost(&self) -> f32 {
        1. - 0.40 * self.bonus(CHOP)
    }
    pub(in crate::island::pilot) fn refill_air(&mut self) {
        self.air = self.capacity();
    }
    pub(in crate::island::pilot) fn out_of_air(&self) -> bool {
        self.air <= 0.
    }
    fn capacity(&self) -> f32 {
        START_AIR + 48. * self.bonus(DIVE)
    }
    fn demand(depth: f32, brew: bool) -> f32 {
        let pressure = ((depth - 24.) / 96.).clamp(0., 0.5);
        (1. + pressure) * if brew { 0.5 } else { 1. }
    }
    fn breathe(&mut self, depth: f32, dt: f32, brew: bool) {
        self.air = if depth > 0.32 {
            (self.air - dt * Self::demand(depth, brew)).max(0.)
        } else {
            (self.air + dt * 12.).min(self.capacity())
        };
    }
    pub fn summary(&self) -> String {
        format!(
            "Air remaining    {:.0} of {:.0} seconds at the surface",
            self.air,
            self.capacity()
        )
    }
    pub fn progress(&self, row: usize) -> f32 {
        let xp = self.xp[row];
        let level = rank(xp);
        if level == CAP {
            1.
        } else {
            ((xp - threshold(level)) / (threshold(level + 1) - threshold(level))) as f32
        }
    }
    pub fn option(&self, row: usize) -> String {
        let Some(&xp) = self.xp.get(row) else {
            return String::new();
        };
        let level = rank(xp);
        if level == CAP {
            return format!("{}   100   Master", NAMES[row]);
        }
        let pct = ((xp - threshold(level)) / (threshold(level + 1) - threshold(level)) * 100.)
            .floor() as u32;
        format!("{}   {}   {}%", NAMES[row], level, pct)
    }
    pub fn help(&self, row: usize) -> String {
        match row {
            CHOP => format!(
                "Cut trunks and split logs. Axe swings cost {:.0}% less stamina.",
                40. * self.bonus(CHOP)
            ),
            RUN => format!(
                "Sprint on land. Speed +{:.0}%, sprint cost -{:.0}%.",
                18. * self.bonus(RUN),
                40. * self.bonus(RUN)
            ),
            SWIM => format!(
                "Swim under your own power. Speed +{:.0}%, fast strokes cost {:.0}% less.",
                20. * self.bonus(SWIM),
                40. * self.bonus(SWIM)
            ),
            DIVE => format!(
                "Dive below 2 m. {:.0}s air. Tide prisms below 24 m, richer at 48 m.",
                self.capacity()
            ),
            _ => String::new(),
        }
    }
    pub(in crate::island::pilot) fn clock(&mut self, dt: f32) {
        self.drying.retain(|_, t| {
            *t -= dt;
            *t > 0.
        });
        self.toast = self
            .toast
            .and_then(|(i, t)| (t > dt).then_some((i, t - dt)));
    }
    pub(in crate::island::pilot) fn speed(
        &mut self,
        base: f32,
        walking: bool,
        stamina: f32,
    ) -> f32 {
        // Separate stop and restart thresholds keep a held sprint from pulsing every frame.
        self.spent = stamina < 0.5 || self.spent && stamina < 36.;
        let cruise = if self.spent || (!walking && self.air <= 0.) {
            base.min(3.7)
        } else {
            base
        };
        if walking {
            if cruise > 5. {
                cruise * (1. + 0.18 * self.bonus(RUN))
            } else {
                cruise
            }
        } else {
            cruise * (1. + 0.20 * self.bonus(SWIM))
        }
    }

    // Feed only displacement that survived the collision step. A warp, a
    // blocked sprint and a camera drifting in wallpaper mode earn nothing.
    fn travel(
        &mut self,
        dt: f32,
        metres: f32,
        walking: bool,
        fast: bool,
        depth: f32,
        rested: bool,
    ) -> (f32, bool) {
        if dt <= 0. || metres <= dt * 0.24 || metres > dt * 14. + 0.08 || walking && !fast {
            return (0., false);
        }
        let seconds = (metres / if fast { 7. } else { 3. }).min(dt);
        let i = if walking { RUN } else { SWIM };
        let stamina = if fast {
            seconds * if walking { 8. } else { 9.5 } * (1. - 0.40 * self.bonus(i))
        } else {
            0.
        };
        let mut up = self.practice(i, seconds as f64 * 0.4, rested);
        if !walking && depth >= 2. && self.air > 0. {
            up |= self.practice(DIVE, seconds as f64 * 0.40, rested);
        }
        (stamina, up)
    }
}

impl Workshop {
    pub(in crate::island::pilot) fn practice_motion(
        &mut self,
        dt: f32,
        c: Camera,
        movement: Vec3,
        fast: bool,
        clock: f32,
    ) {
        let depth = if c.motion.foot || c.float || awakening::in_pod(c) {
            0.
        } else {
            (c.sea() - c.eye.y).max(0.)
        };
        self.skills.breathe(depth, dt, self.brew.breath());
        if self.controls.grip.active()
            || self.controls.rolling > 0.
            || self.controls.hurt > 0.
            || self.controls.attack > 0.
            || self.controls.lock.is_some()
            || self.bag.sitting.is_some()
        {
            return;
        }
        let distance = if c.motion.foot || c.float {
            movement.with_y(0.).length()
        } else {
            movement.length()
        };
        let (cost, raised) = self.skills.travel(
            dt,
            distance,
            c.motion.foot,
            fast,
            depth,
            self.progress.rested > 0.,
        );
        if cost > 0. {
            self.controls.stamina = (self.controls.stamina - cost * self.gem_stamina()).max(0.);
            self.controls.fatigue = self.controls.fatigue.max(0.44);
        }
        if raised && self.save_at.is_none() {
            self.save_at = Some(clock + 0.65)
        }
    }

    pub(in crate::island::pilot) fn skill_hud(&self, ui: &mut Controls, cam: Camera) {
        let depth = if cam.motion.foot || cam.float {
            0.
        } else {
            (cam.sea() - cam.eye.y).max(0.)
        };
        let mut y = if self.open && self.tool == 36 {
            207.
        } else if self.progress.rested > 0. {
            186.
        } else {
            122.
        };
        if depth > 0.32 || self.skills.air + 0.1 < self.skills.capacity() {
            let brew = self.brew.breath();
            let left = self.skills.air / Skills::demand(depth, brew);
            let low = depth > 0.32 && left < 5. + depth / 3.2;
            let hue = if low {
                0xff9e65
            } else if brew {
                0xcab0ff
            } else {
                0x93dff6
            };
            let s = ui.s;
            let tag = if low {
                "Surface now or drown"
            } else if depth < 0.32 {
                "Refilling"
            } else if brew {
                "Gills"
            } else {
                "Air"
            };
            ui.panel(14., y, 253., 41.);
            ui.label(
                27.,
                y + 5.,
                14.,
                true,
                hue,
                &format!("{tag}   {:.0}s     /     {:.1} m", left.floor(), depth),
            );
            ui.p.rect(
                28. * s,
                (y + 28.) * s,
                223. * s,
                4. * s,
                s,
                rgba(0x19110a, 1.),
            );
            ui.p.rect(
                28. * s,
                (y + 28.) * s,
                223. * s * self.skills.air / self.skills.capacity(),
                4. * s,
                s,
                rgba(hue, 1.),
            );
            y += 45.;
        }
        if let Some((i, _)) = self.skills.toast {
            let y = y.max(208.);
            ui.panel(14., y, 253., 31.);
            ui.label(
                27.,
                y + 5.,
                14.,
                true,
                0xffd589,
                &format!("{}   /   Level {}", NAMES[i], rank(self.skills.xp[i])),
            );
        }
    }
}
