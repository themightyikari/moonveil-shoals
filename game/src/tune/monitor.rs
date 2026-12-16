//! Timestamp samples describe this application's GPU queue span, not
//! adapter-wide utilisation. Keep transient quality choices out of presets.
use super::*;
use std::collections::VecDeque;

#[derive(Default)]
pub struct Monitor {
    pub(super) cpu: VecDeque<f32>,
    pub(super) gpu: VecDeque<f32>,
    history: Vec<f32>,
    pub cpu_start: Option<std::time::Instant>,
    pub effective_samples: u32,
    pub ceiling: u32,
    pub reduction: u32,
    keys: [u32; 13],
    overload: u32,
    spare: u32,
    throttle: u32,
    calibration: bool,
    calibrated: bool,
    pub wall: bool,
}
impl Monitor {
    pub fn times(&self) -> (f32, f32) {
        (
            self.cpu.back().copied().unwrap_or(0.),
            self.gpu.back().copied().unwrap_or(0.),
        )
    }
    pub fn cpu_sample(&mut self) {
        if let Some(t) = self.cpu_start.take() {
            Self::push(&mut self.cpu, t.elapsed().as_secs_f32() * 1000.);
        }
    }
    fn push(v: &mut VecDeque<f32>, ms: f32) {
        if v.len() == 80 {
            v.pop_front();
        }
        v.push_back(ms);
    }
    pub fn cap(&self, t: Tune) -> u32 {
        let max = if self.wall && t.0[POWER] == 2 {
            20
        } else {
            t.0[CAP]
        };
        match self.throttle {
            2 => max.min(20),
            1 => max.min(30),
            _ => max,
        }
    }
    fn settings(&mut self, t: Tune) {
        let keys = [
            SCALE, RENDER, OUTPUT, RT_SAMPLES, RT_ON, BUDGET, POWER, ADAPT, DYNAMIC, CAP, PASSES,
            STAGE, ENABLE,
        ]
        .map(|i| t.0[i]);
        self.ceiling = t.0[RT_SAMPLES];
        if keys != self.keys {
            self.keys = keys;
            self.reduction = 0;
            self.throttle = 0;
            self.effective_samples = self.ceiling;
            self.overload = 0;
            self.spare = 0;
            self.history.clear();
            self.calibrated = false;
        }
    }
    pub fn scene(&self, t: Tune, target: (u32, u32)) -> (u32, u32) {
        let mut display = t;
        if self.reduction > 0 {
            let percent = (t.fraction(target) * 100.).floor() as u32;
            display.0[SCALE] = percent.saturating_sub(self.reduction).max(50).min(percent);
            display.0[RENDER] = 0;
            // The provider stays at its requested post-SR extent. Only raster dimensions vary.
            display.0[ENABLE]=0;
        }
        display.scene(target)
    }
    pub fn adapt(&mut self, t: Tune, target: (u32, u32), gpu: Option<f32>, wall: bool) -> Tune {
        if self.wall != wall {
            self.keys = [0; 13];
        }
        self.wall = wall;
        if !wall || t.0[DYNAMIC] == 0 {
            self.calibration = false;
        }
        self.settings(t);
        if let Some(ms) = gpu.filter(|x| x.is_finite() && *x > 0. && *x < 500.) {
            Self::push(&mut self.gpu, ms);
            if self.wall
                && t.0[DYNAMIC] != 0
                && (t.0[ADAPT] != 0 || t.0[BUDGET] < 100 || self.calibration)
            {
                self.history.push(ms);
                if self.history.len() >= if self.calibration { 60 } else { 30 } {
                    self.history.sort_unstable_by(f32::total_cmp);
                    let cost = self.history[self.history.len() * 9 / 10];
                    self.history.clear();
                    let cap = self.cap(t);
                    let frame = 1000. / 60. * (60u32.div_ceil(cap.max(1)).clamp(1, 3) as f32);
                    let budget = frame * t.factor(BUDGET);
                    // Resolution transitions can be expensive for a neural
                    // provider. Demand a sustained excess beyond normal jitter.
                    let pressure = cost > budget * if self.calibration { 1. } else { 1.06 };
                    self.overload = if pressure { self.overload + 1 } else { 0 };
                    self.spare = if cost < budget * 0.66 {
                        self.spare + 1
                    } else {
                        0
                    };
                    let max_reduction =
                        ((t.fraction(target) * 100.).floor() as u32).saturating_sub(50);
                    let changing_resolution = t.0[ADAPT] & 2 != 0
                        && self.reduction < max_reduction
                        && (t.0[ADAPT] & 1 == 0 || t.0[RT_ON] == 0 || self.effective_samples <= 1);
                    if self.overload >= if changing_resolution { 4 } else { 2 }
                        || (pressure && self.calibration)
                    {
                        self.overload = 0;
                        if t.0[ADAPT] & 1 != 0 && t.0[RT_ON] != 0 && self.effective_samples > 1 {
                            self.effective_samples -= 1;
                        } else if t.0[ADAPT] & 2 != 0 && self.reduction < max_reduction {
                            let step = if self.calibration {
                                (100. * (1. - (budget / cost).sqrt())).ceil() as u32
                            } else {
                                5
                            };
                            self.reduction =
                                (self.reduction + step.clamp(5, 20)).min(max_reduction);
                        } else if cap >= 30 {
                            self.throttle = if cap >= 60 { 1 } else { 2 };
                        }
                    } else if self.spare >= 5 {
                        self.spare = 0;
                        if self.throttle != 0 {
                            let step = if self.throttle == 2 && t.0[CAP] >= 60 {
                                1
                            } else {
                                0
                            };
                            let next = if step == 1 { 30 } else { t.0[CAP] };
                            let next_budget =
                                1000. / 60. * 60u32.div_ceil(next.max(1)) as f32 * t.factor(BUDGET);
                            if cost < next_budget * 0.86 {
                                self.throttle = step;
                            }
                        } else if self.reduction > 0 {
                            self.reduction = self.reduction.saturating_sub(5);
                        } else if self.effective_samples < self.ceiling {
                            self.effective_samples += 1;
                        }
                    }
                    if self.calibration {
                        self.calibrated = true;
                        self.calibration = false;
                    }
                }
            }
        }
        let mut display = t;
        display.0[RT_SAMPLES] = self.effective_samples;
        display
    }
}
fn low_label(v: f32) -> String {
    if v > 0. {
        format!("{v:.1}")
    } else {
        "—".into()
    }
}
impl Dock {
    pub(super) fn ocean_press(&mut self, id: usize) {
        let t = &mut self.tune.0;
        match id {
            128 | 129 => {
                self.ocean_page = id == 128;
                self.clear();
                return;
            }
            130..=133 => t[WRECK] = (id - 130) as u32,
            134..=141 => {
                t[VISITORS] = (id - 134) as u32;
                if id == 141 {
                    t[PREHISTORY] = 1;
                }
            }
            142 => {
                t[PREHISTORY] ^= 1;
                if t[PREHISTORY] == 0 && t[VISITORS] == 7 {
                    t[VISITORS] = 1;
                }
            }
            143..=145 => {
                let choice = id - 143;
                t[POWER] = choice as u32;
                t[BUDGET] = [100, 70, 45][choice];
                t[ADAPT] = [0, 3, 3][choice];
                self.monitor.calibration = false;
            }
            146 => t[ADAPT] ^= 1,
            147 => t[ADAPT] ^= 2,
            148 => {
                t[ADAPT] = 3;
                self.monitor.calibration = true;
                self.monitor.history.clear();
            }
            149 | 150 => {
                t[BUDGET] = if id == 149 {
                    t[BUDGET].saturating_sub(5).max(40)
                } else {
                    (t[BUDGET] + 5).min(100)
                };
            }
            _ => return,
        }
        self.dirty = true;
    }
    pub(super) fn draw_ocean(
        &mut self,
        p: &mut Painter,
        [x, y, w, _]: [f32; 4],
        s: f32,
        mouse: Option<(f32, f32)>,
    ) {
        let l = x + 16. * s;
        let width = w - 32. * s;
        let tint = rgba(0x9cc4d8, 1.);
        let aqua = rgba(0x8af6dc, 1.);
        let group = |d: &mut Dock,
                     p: &mut Painter,
                     row: f32,
                     labels: &[&str],
                     start: usize,
                     selection: usize| {
            let step = (width + 4. * s) / labels.len() as f32;
            for (k, label) in labels.iter().enumerate() {
                d.button(
                    p,
                    [l + step * k as f32, y + row * s, step - 4. * s, 24. * s],
                    s,
                    label,
                    start + k,
                    selection == start + k,
                    mouse,
                );
            }
        };
        let t = self.tune.0;
        group(
            self,
            p,
            74.,
            &["Ocean", "Performance"],
            128,
            if self.ocean_page { 128 } else { 129 },
        );
        if self.ocean_page {
            if self.cove {
                p.text(l, y + 108.*s, 12.*s, true, aqua, "Drowned Crescent   /   Swim to view");
                let local=if self.shore_reef==crate::scene::Reef::Abyss {["Whale Fall","Choir","Tuft"]} else if self.shore_reef==crate::scene::Reef::Ember {["Research Sub","Firelace","Cinder"]} else if self.shore_reef==crate::scene::Reef::Lagoon {["Outrigger","Sunburst","Poppy"]} else if self.shore_reef==crate::scene::Reef::Pacific {["Flying boat","Clam Garden","Skipper"]} else if self.shore_reef==crate::scene::Reef::Kelp {["Steam tug","Needle Arch","Moss"]} else if self.cove_ruins {["Galley","Jade Passage","Regent"]} else {["Wreck", "Far side", "Arch"]};
                group(self,p,128.,&local,608,usize::MAX);
            } else {
            p.text(l, y + 108. * s, 12. * s, true, aqua, "Distant wreck");
            group(
                self,
                p,
                128.,
                &["Reef default", "Left", "Right", "Off"],
                130,
                130 + t[WRECK] as usize,
            );
            }
            p.text(l, y + 166. * s, 12. * s, true, aqua, if self.cove {"Visitors   /   Preview from Home"} else {"Wildlife visitors"});
            let pick = 134 + t[VISITORS] as usize;
            group(
                self,
                p,
                187.,
                &["Off", "Roaming", "Sea turtle", "Giant squid"],
                134,
                pick,
            );
            group(
                self,
                p,
                216.,
                &["Octopus", "Hammerhead", "Whale shark", "Plesiosaur"],
                138,
                pick,
            );
            self.toggle(
                p,
                [l, y + 252. * s, width, 26. * s],
                s,
                "Prehistoric encounters",
                142,
                t[PREHISTORY] != 0,
                mouse,
            );
            let (name,species)=crate::scene::env::residents::NAMES[self.shore_reef as usize];
            let thumb=[l,y+288.*s,91.*s,52.*s];
            p.preview_hour=Some((self.scenes.hour,self.glows));
            p.shore_preview=true;
            p.preview(thumb,7);
            self.hit(thumb,517);
            let left=l+99.*s;
            p.text(left,y+284.*s,12.*s,true,aqua,name);
            p.text(left,y+300.*s,10.2*s,false,tint,species);
            self.button(p,[left,y+318.*s,width-99.*s,22.*s],s,
              if self.cove {"Swim to resident"} else if self.shore_camera {"Back to reef"}else{"Resident close-up"},517,self.shore_camera,mouse);
        } else {
            group(
                self,
                p,
                105.,
                &["Full detail", "Balanced", "Eco"],
                143,
                143 + t[POWER] as usize,
            );
            let m = &self.monitor;
            for (k, (name, samples, c)) in [("CPU", &m.cpu, 0x79dfed), ("GPU", &m.gpu, 0xffc47d)]
                .iter()
                .enumerate()
            {
                let a = l + (width + 6. * s) * 0.5 * k as f32;
                let b = y + 138. * s;
                let gw = (width - 6. * s) * 0.5;
                p.rect(a, b, gw, 63. * s, 6. * s, rgba(0x041426, 0.92));
                let label = samples
                    .back()
                    .map_or_else(|| format!("{name}   —"), |v| format!("{name}   {v:.2} ms"));
                p.text(a + 6. * s, b + 4. * s, 11. * s, true, rgba(*c, 1.), &label);
                let dx = (gw - 10. * s) / 80.;
                p.rect(
                    a + 5. * s,
                    b + 40. * s,
                    gw - 10. * s,
                    s,
                    0.,
                    rgba(0x466185, 0.7),
                );
                for (i, &ms) in samples.iter().rev().enumerate() {
                    let h = (ms * 1.10).clamp(1., 37.) * s;
                    p.rect(
                        a + gw - 5. * s - (i + 1) as f32 * dx,
                        b + 58. * s - h,
                        dx.max(1.),
                        h,
                        0.,
                        rgba(*c, 0.90),
                    );
                }
            }
            let active = self.wallpaper_rtx && t[DYNAMIC] != 0;
            let status = if !active {
                "Adaptation needs wallpaper + dynamic FG".into()
            } else if m.calibration {
                format!("Calibrating   {} / 60", m.history.len())
            } else {
                format!(
                    "{}×{}    RT ×{}    {} base cap{}",
                    self.rendered.0,
                    self.rendered.1,
                    if t[RT_ON] > 0 { m.effective_samples } else { 0 },
                    m.cap(self.tune),
                    if m.calibrated { "  ✓" } else { "" }
                )
            };
            p.text(l, y + 207. * s, 11. * s, true, aqua, &status);
            self.toggle(
                p,
                [l, y + 227. * s, width, 25. * s],
                s,
                "Adaptive ray samples",
                146,
                t[ADAPT] & 1 != 0,
                mouse,
            );
            self.toggle(
                p,
                [l, y + 256. * s, width, 25. * s],
                s,
                "Dynamic resolution",
                147,
                t[ADAPT] & 2 != 0,
                mouse,
            );
            self.button(
                p,
                [l, y + 289. * s, 31. * s, 23. * s],
                s,
                "−",
                149,
                false,
                mouse,
            );
            self.button(
                p,
                [l + width - 31. * s, y + 289. * s, 31. * s, 23. * s],
                s,
                "+",
                150,
                false,
                mouse,
            );
            p.text(
                l + 44. * s,
                y + 292. * s,
                12. * s,
                true,
                aqua,
                &format!("GPU time budget    {}%", t[BUDGET]),
            );
            p.text(
                l,
                y + 318. * s,
                10.8 * s,
                false,
                tint,
                "Soft target per base frame · 33 ms graphs",
            );
            let (a, b) = self.output_lows;
            p.text(
                l,
                y + 343. * s,
                11.5 * s,
                true,
                aqua,
                &format!(
                    "Lows     1%   {}      0.1%   {}",
                    low_label(a),
                    low_label(b)
                ),
            );
            if active {
                self.button(
                    p,
                    [l, y + 382. * s, width - 81. * s, 25. * s],
                    s,
                    "Auto calibrate",
                    148,
                    self.monitor.calibration,
                    mouse,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sustained_cost_changes_transient_values_only() {
        let mut t = Tune::default();
        t.0[ADAPT] = 3;
        t.0[DYNAMIC] = 1;
        t.0[BUDGET] = 60;
        t.0[SCALE] = 85;
        t.0[RT_SAMPLES] = 2;
        let target = (1920, 1080);
        let mut m = Monitor::default();
        for _ in 0..59 {
            m.adapt(t, target, Some(27.), true);
        }
        assert_eq!(m.effective_samples, 2);
        for _ in 0..121 {
            m.adapt(t, target, Some(27.), true);
        }
        assert_eq!((m.effective_samples, m.reduction), (1, 5));
        assert!(m.scene(t, target).0 < t.scene(target).0);
        for _ in 0..300 {
            m.adapt(t, target, Some(4.), true);
        }
        assert_eq!((m.effective_samples, m.reduction), (2, 0));
        assert_eq!(t.0[RT_SAMPLES], 2);
    }
    #[test]
    fn adaptation_releases_on_disable_or_switch() {
        let mut t = Tune::default();
        t.0[ADAPT] = 3;
        t.0[DYNAMIC] = 1;
        t.0[BUDGET] = 40;
        t.0[SCALE] = 80;
        let mut m = Monitor::default();
        for _ in 0..240 {
            m.adapt(t, (1920, 1080), Some(28.), true);
        }
        assert!(m.reduction > 0);
        t.0[DYNAMIC] = 0;
        m.adapt(t, (1920, 1080), None, true);
        assert_eq!((m.reduction, m.effective_samples), (0, t.0[RT_SAMPLES]));
        t.0[DYNAMIC] = 1;
        for _ in 0..240 {
            m.adapt(t, (1920, 1080), Some(28.), true);
        }
        assert!(m.reduction > 0);
        m.adapt(t, (1920, 1080), None, false);
        assert_eq!(m.reduction, 0);
    }
    #[test]
    fn fixed_default_does_not_drop_detail() {
        let t = Tune::default();
        let mut m = Monitor::default();
        for _ in 0..800 {
            m.adapt(t, (1920, 1080), Some(55.), true);
        }
        assert_eq!(m.reduction, 0);
        assert_eq!(m.effective_samples, t.0[RT_SAMPLES]);
    }
    #[test]
    fn optional_ancient_encounters_and_presets() {
        let mut d = Dock::default();
        d.ocean_press(141);
        assert_eq!(d.tune.0[PREHISTORY], 1);
        d.ocean_press(142);
        assert_eq!(d.tune.0[VISITORS], 1);
        d.ocean_press(145);
        assert_eq!(d.tune.0[ADAPT], 3);
        assert_eq!(Tune::parse(&d.tune.save()), d.tune);
    }
}
