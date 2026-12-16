//! The Live panel reads the same snapshots as the simulation. No counters on the draw thread.
use super::*;
use crate::{
    hud::View,
    sim::State,
    sys::{Snapshot, RESIDENT},
};
use std::collections::{HashMap, VecDeque};

const N: usize = 60;
const CYAN: u32 = 0x6ce5ff;
const GOLD: u32 = 0xffbe73;
const MINT: u32 = 0x79f6cd;
const PAPER: u32 = 0xe8f4ff;
const DIM: u32 = 0xa5bdd8;
const PURPLE: u32 = 0xb6a6ff;
type History = VecDeque<[Option<f32>; 2]>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Link {
    pub mode: u8,
    pub limit: u8,
}
impl Default for Link {
    fn default() -> Self {
        Self { mode: 3, limit: 30 }
    }
}
impl Link {
    pub fn parse(v: &str) -> Option<Self> {
        let (a, b) = v.split_once(',')?;
        let link = Self {
            mode: a.parse().ok()?,
            limit: b.parse().ok()?,
        };
        (link.mode <= 3 && link.limit <= 60 && link.limit % 5 == 0).then_some(link)
    }
    pub fn factor(&self, cpu: f32, gpu: Option<f32>) -> f32 {
        // A square-root curve keeps even a busy single core legible on a many-core PC.
        let c = if self.mode & 1 != 0 {
            (cpu / 100.).clamp(0., 1.)
        } else {
            0.
        };
        let g = if self.mode & 2 != 0 {
            (gpu.unwrap_or(0.) / 100.).clamp(0., 1.)
        } else {
            0.
        };
        1. + self.limit as f32 * 0.01 * (c + g).min(1.).sqrt()
    }
}

#[derive(Default)]
pub struct Live {
    pub open: bool,
    pub link: Link,
    pub pinned: bool,
    pub selected: String,
    system: History,
    apps: HashMap<String, History>,
    shortcuts: [String; 4],
}
fn push(h: &mut History, p: [Option<f32>; 2]) {
    if h.len() == N {
        h.pop_front();
    }
    h.push_back(p);
}
impl Live {
    pub fn reset(&mut self) {
        *self = Self {
            open: self.open,
            link: self.link,
            ..Default::default()
        };
    }
    pub fn record(&mut self, snapshot: &Snapshot) {
        let gpu = &snapshot.gpu;
        push(&mut self.system, [Some(snapshot.cpu_total), gpu.total]);
        let present: std::collections::HashSet<&str> =
            snapshot.entries.iter().map(|e| e.key.as_str()).collect();
        self.apps.retain(|k, _| present.contains(k.as_str()));
        let mut scores = [-1.; 4];
        for k in &mut self.shortcuts {
            k.clear()
        }
        for e in &snapshot.entries {
            let g = gpu.app(&e.key);
            let series = self
                .apps
                .entry(e.key.clone())
                .or_insert_with(|| VecDeque::with_capacity(N));
            push(series, [Some(e.cpu), g]);
            for (i, v) in [
                if e.key == RESIDENT { 1. } else { -1. },
                e.cpu,
                g.unwrap_or(-1.),
                e.mem_mb,
            ]
            .into_iter()
            .enumerate()
            {
                if v > scores[i] {
                    scores[i] = v;
                    self.shortcuts[i].clone_from(&e.key)
                }
            }
        }
        if !self.apps.contains_key(&self.selected) {
            self.pinned = false;
            self.selected.clone_from(if self.shortcuts[0].is_empty() {
                &self.shortcuts[3]
            } else {
                &self.shortcuts[0]
            });
        }
    }
    fn cursor_index(&self, pos: f32) -> Option<usize> {
        if !(0.0..=1.0).contains(&pos) || self.system.is_empty() {
            return None;
        }
        let n = N - 1 - ((pos * N as f32) as usize).min(N - 1);
        (n < self.system.len()).then_some(n)
    }
    pub fn follow(&mut self, key: &str) {
        if self.open && !self.pinned && self.selected != key {
            self.selected = key.to_owned()
        }
    }
    pub(super) fn press(&mut self, id: usize) -> bool {
        match id {
            505 => self.pinned = !self.pinned,
            506..=509 => {
                let key = &self.shortcuts[id - 506];
                if !key.is_empty() {
                    self.selected.clone_from(key);
                    self.pinned = true;
                }
            }
            510..=513 => self.link.mode = (id - 510) as u8,
            514 => self.link.limit = self.link.limit.saturating_sub(5),
            515 => self.link.limit = (self.link.limit + 5).min(60),
            516 => self.link = Link::default(),
            _ => {}
        }
        matches!(id, 510..=516)
    }
}

fn label(p: &mut Painter, x: f32, y: f32, s: f32, size: f32, color: u32, bold: bool, t: &str) {
    p.text(x, y, size * s, bold, rgba(color, 1.), t);
}
fn value(v: Option<f32>, suffix: &str) -> String {
    v.map_or_else(|| "—".into(), |n| format!("{n:.1}{suffix}"))
}
fn graph(
    p: &mut Painter,
    r: [f32; 4],
    s: f32,
    history: &History,
    index: usize,
    selected: Option<&History>,
    color: u32,
) {
    let [x, y, w, h] = r;
    p.rect(x, y, w, h, 5. * s, rgba(0x041426, 1.));
    for frac in [0.25, 0.5, 0.75] {
        p.rect(x, y + h * frac, w, 0.65 * s, 0., rgba(0x497099, 0.32))
    }
    let step = w / N as f32;
    for (i, entry) in history.iter().rev().enumerate() {
        let left = x + w - step * (i + 1) as f32;
        for (v, alpha) in [
            (entry[index], 0.4),
            (
                selected
                    .and_then(|a| a.iter().rev().nth(i))
                    .and_then(|a| a[index]),
                1.,
            ),
        ] {
            if let Some(n) = v {
                let bar = (n.clamp(0., 100.) * h / 100.).max(0.8 * s);
                p.rect(left, y + h - bar, step * 0.88, bar, 0., rgba(color, alpha));
            }
        }
    }
}

impl Dock {
    pub fn draw_live(&mut self, p: &mut Painter, v: &View) -> [f32; 4] {
        let mut area = v.area;
        if v.wallpaper {
            area[3] -= 48. * v.scale
        }
        let s = v
            .scale
            .min((area[2] - area[0]) / 404.)
            .min((area[3] - area[1]) / 526.)
            .max(0.1);
        let rect = self.floating.place(area, 394. * s, 514. * s, s);
        let [x, y, w, h] = rect;
        let at = |a: f32, b: f32| (x + a * s, y + b * s);
        let box_at = |a: f32, b: f32, c: f32, d: f32| [x + a * s, y + b * s, c * s, d * s];
        let text = |p: &mut Painter, a, b, size, color, bold, t: &str| {
            let (x, y) = at(a, b);
            label(p, x, y, s, size, color, bold, t);
        };
        let button = |d: &mut Dock, p: &mut Painter, a, b, c, t: &str, id, on| {
            d.button(p, box_at(a, b, c, 24.), s, t, id, on, v.cursor)
        };
        let world = v.world;
        let snap = &world.snapshot;
        let fish = world
            .fish
            .iter()
            .find(|f| f.state != State::Leaving && f.info.key == self.live.selected);
        let inspect = v.cursor.and_then(|(mx, my)| {
            let dx = (mx - x) / s;
            if !(155.0..208.0).contains(&((my - y) / s)) {
                return None;
            }
            self.live
                .cursor_index((dx - 20.) / 166.)
                .or_else(|| self.live.cursor_index((dx - 208.) / 166.))
        });
        let cpu = fish.map(|f| f.info.cpu);
        let gpu = snap.gpu.app(&self.live.selected);

        // Follow one real fish even when the normal label layer is off.
        if let Some(f) = fish.filter(|f| f.visible(world.density) && (!self.cove || self.cove_in_view.contains(&f.id))) {
            if let Some((a, _)) = v.cam.project(f.pos, v.w, v.h) {
                let short: String = f.info.title().chars().take(20).collect();
                let tw = p.measure(11.5 * s, true, &short) + 20. * s;
                let top = a.y + 19. * s;
                if a.x > 0.
                    && a.x < v.w
                    && top > 0.
                    && top + 21. * s < v.h
                    && world.hovered != Some(f.id)
                {
                    p.rect(a.x - s, a.y + 5. * s, 2. * s, 16. * s, s, rgba(MINT, 0.96));
                    p.rect(
                        a.x - tw / 2.,
                        top,
                        tw,
                        21. * s,
                        9. * s,
                        rgba(0x052731, 0.96),
                    );
                    label(
                        p,
                        a.x - tw / 2. + 10. * s,
                        top + 3. * s,
                        s,
                        11.5,
                        MINT,
                        true,
                        &short,
                    );
                }
            }
        }
        p.rect(x, y, w, h, 13. * s, rgba(0x051123, 0.97));
        p.rect(
            x + s,
            y + s,
            w - 2. * s,
            h - 2. * s,
            12. * s,
            rgba(0x0a1d33, 0.97),
        );
        self.floating.set_live_grip(box_at(0., 0., 173., 40.));
        for i in 0..2 {
            for j in 0..3 {
                p.rect(
                    x + (12. + 5. * i as f32) * s,
                    y + (13. + 5. * j as f32) * s,
                    2.6 * s,
                    2.6 * s,
                    s,
                    rgba(DIM, 1.),
                )
            }
        }
        text(
            p,
            31.,
            10.,
            14.,
            MINT,
            true,
            if v.demo {
                "LIVE   /   DEMO"
            } else {
                "LIVE   /   PC + FISH"
            },
        );
        button(
            self,
            p,
            182.,
            8.,
            61.,
            if self.paused { "Resume" } else { "Pause" },
            500,
            self.paused,
        );
        button(self, p, 248., 8., 65., "Tuning", 502, false);
        button(self, p, 318., 8., 64., "Dock", 503, false);
        p.rect(
            x + 12. * s,
            y + 40. * s,
            w - 24. * s,
            s,
            0.,
            rgba(0x29455d, 1.),
        );
        let title = fish.map_or("Waiting for fish", |f| f.info.title());
        let mut name = title.to_string();
        while p.measure(18. * s, true, &name) > 204. * s && name.chars().count() > 1 {
            name.pop();
        }
        if name != title {
            name.push('…')
        }
        text(p, 14., 48., 18., PAPER, true, &name);
        let detail = if let Some(f) = fish {
            let visibility = if !f.visible(world.density) {
                " · hidden"
            } else if self.cove && !self.cove_in_view.contains(&f.id) {
                " · out of view"
            } else {
                ""
            };
            format!(
                "{}  ·  {:.0} MB  ·  {} PID{}{}",
                crate::lang::in_lang(f.species.name(), crate::lang::current()),
                f.info.mem_mb,
                f.info.procs,
                if f.info.procs == 1 { "" } else { "s" },
                visibility
            )
        } else {
            "Waiting for the next sample".to_owned()
        };
        let font = 11.5 * ((357. * s) / p.measure(11.5 * s, false, &detail).max(1.)).min(1.);
        text(p, 14., 74., font, DIM, false, &detail);
        button(
            self,
            p,
            237.,
            50.,
            63.,
            "Orca",
            506,
            self.live.selected == RESIDENT,
        );
        button(
            self,
            p,
            305.,
            50.,
            77.,
            if self.live.pinned {
                "Unpin"
            } else {
                "Pin fish"
            },
            505,
            self.live.pinned,
        );
        text(
            p,
            14.,
            99.,
            11.5,
            MINT,
            true,
            if self.live.pinned {
                "Pinned · Unpin to follow"
            } else {
                "Hover a fish to follow"
            },
        );
        for (i, t) in ["Top CPU", "Top GPU", "Top RAM"].into_iter().enumerate() {
            button(self, p, 172. + 71. * i as f32, 94., 67., t, 507 + i, false)
        }
        for (i, (title, color, sys, one)) in [
            ("CPU", CYAN, Some(snap.cpu_total), cpu),
            ("GPU", GOLD, snap.gpu.total, gpu),
        ]
        .into_iter()
        .enumerate()
        {
            let a = 12. + 188. * i as f32;
            p.rect(
                x + a * s,
                y + 126. * s,
                182. * s,
                115. * s,
                7. * s,
                rgba(0x102a42, 1.),
            );
            text(p, a + 8., 132., 12., color, true, title);
            if i == 1 {
                text(p, a + 120., 134., 9., DIM, true, "BUSIEST");
            }
            let one = if let Some(n) = inspect {
                self.live
                    .apps
                    .get(&self.live.selected)
                    .and_then(|history| history.iter().rev().nth(n))
                    .and_then(|sample| sample[i])
            } else {
                one
            };
            let reading = if let Some(n) = inspect {
                self.live
                    .system
                    .iter()
                    .rev()
                    .nth(n)
                    .and_then(|sample| sample[i])
            } else if self.live.system.is_empty() {
                None
            } else {
                sys
            };
            text(
                p,
                a + 49.,
                132.,
                12.,
                PAPER,
                true,
                &format!("PC  {}", value(reading, "%")),
            );
            graph(
                p,
                box_at(a + 8., 155., 166., 53.),
                s,
                &self.live.system,
                i,
                self.live.apps.get(&self.live.selected),
                color,
            );
            if let Some(n) = inspect {
                let px = a + 8. + 166. * (1. - (n as f32 + 0.5) / N as f32);
                p.rect(
                    x + px * s,
                    y + 155. * s,
                    1.3 * s,
                    53. * s,
                    0.,
                    rgba(PAPER, 1.),
                );
            }
            text(
                p,
                a + 115.,
                214.,
                10.5,
                DIM,
                false,
                if inspect.is_some() { "REVIEW" } else { "LIVE" },
            );
            text(
                p,
                a + 8.,
                214.,
                13.,
                color,
                true,
                &format!("Fish   {}", value(one, "%")),
            );
        }
        text(
            p,
            14.,
            246.,
            11.,
            DIM,
            false,
            &if let Some(n) = inspect {
                format!("History   ·   {} samples back   ·   Both graphs aligned", n)
            } else {
                "Dim = PC   ·   Bright = fish   ·   Hover a bar for history".to_owned()
            },
        );
        text(p, 14., 270., 12., MINT, true, "FISH SIZE");
        let boost = fish.map_or(0., |f| (f.load_scale - 1.) * 100.);
        text(
            p,
            96.,
            270.,
            12.,
            PAPER,
            true,
            &format!("RAM base  +{boost:.1}% now"),
        );
        button(self, p, 314., 265., 68., "Reset", 516, false);
        for (i, title) in ["RAM only", "+ CPU", "+ GPU", "+ Both"]
            .into_iter()
            .enumerate()
        {
            button(
                self,
                p,
                12. + 94. * i as f32,
                294.,
                88.,
                title,
                510 + i,
                self.live.link.mode == i as u8,
            );
        }
        text(
            p,
            14.,
            327.,
            11.8,
            DIM,
            false,
            "Max boost  ·  all process fish",
        );
        button(self, p, 230., 323., 38., "−", 514, false);
        text(
            p,
            284.,
            327.,
            12.,
            PAPER,
            true,
            &format!("{}%", self.live.link.limit),
        );
        button(self, p, 344., 323., 38., "+", 515, false);
        p.rect(
            x + 12. * s,
            y + 355. * s,
            w - 24. * s,
            s,
            0.,
            rgba(0x29455d, 1.),
        );
        text(p, 14., 363., 12., MINT, true, "MOONVEIL   /   FRAME COST");
        let resolution = format!("{} × {}", self.rendered.0, self.rendered.1);
        text(p, 281., 363., 11.5, DIM, false, &resolution);
        for (i, (title, color, data)) in [
            ("CPU", CYAN, &self.monitor.cpu),
            ("GPU", GOLD, &self.monitor.gpu),
        ]
        .into_iter()
        .enumerate()
        {
            let a = 12. + 188. * i as f32;
            p.rect(
                x + a * s,
                y + 384. * s,
                182. * s,
                62. * s,
                7. * s,
                rgba(0x041426, 1.),
            );
            text(
                p,
                a + 7.,
                387.,
                11.5,
                color,
                true,
                &format!("{title}   {}", value(data.back().copied(), " ms")),
            );
            if let Some(peak) = data.iter().copied().reduce(f32::max) {
                text(
                    p,
                    a + 110.,
                    388.,
                    10.,
                    DIM,
                    false,
                    &format!("↑ {peak:.1} ms"),
                );
            }
            for (j, t) in data.iter().rev().enumerate() {
                let h = t.clamp(0.75, 33.33) * s;
                p.rect(
                    x + (a + 173. - 2.1 * j as f32) * s,
                    y + 440. * s - h,
                    1.8 * s,
                    h,
                    0.,
                    rgba(if *t > 33.33 { 0xff7373 } else { color }, 0.88),
                );
            }
            p.rect(
                x + (a + 7.) * s,
                y + 423.33 * s,
                168. * s,
                0.8 * s,
                0.,
                rgba(PURPLE, 0.85),
            )
        }
        for (pos, t) in [
            (14., "FPS"),
            (107., "Now"),
            (185., "1% low"),
            (279., "0.1% low"),
        ] {
            text(p, pos, 449., 10.8, DIM, true, t)
        }
        let rate = |f: f32| {
            if f > 0. {
                format!("{f:.1}")
            } else {
                "—".into()
            }
        };
        for (i, (name, fps, lows, color)) in [
            ("Base", self.fps, self.lows, PAPER),
            (
                if self.interpolating {
                    match self.actual {
                        2 => "Output 2×",
                        3 => "Output 3×",
                        _ => "Output",
                    }
                } else {
                    "Output"
                },
                self.measured,
                self.output_lows,
                MINT,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let b = 466. + 20. * i as f32;
            text(p, 14., b, 12., color, true, name);
            for (pos, f) in [(107., fps), (185., lows.0), (279., lows.1)] {
                text(p, pos, b, 12., color, true, &rate(f))
            }
        }
        rect
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn link_is_bounded_and_independent_of_memory() {
        let mut l = Link::default();
        assert_eq!(l.factor(0., None), 1.);
        assert_eq!(l.factor(0., Some(25.)), 1.15);
        assert_eq!(l.factor(25., None), 1.15);
        assert_eq!(l.factor(90., Some(60.)), 1.30);
        l.mode = 0;
        assert_eq!(l.factor(80., Some(80.)), 1.);
        l.mode = 2;
        assert_eq!(l.factor(80., None), 1.);
        l.mode = 1;
        assert_eq!(l.factor(0., Some(90.)), 1.);
        for invalid in ["3,61", "4,30", "0,-1", "1,17"] {
            assert!(Link::parse(invalid).is_none())
        }
    }
    #[test]
    fn follows_and_pins_without_mixing_programs() {
        let mut l = Live {
            open: true,
            ..Default::default()
        };
        let mut demo = crate::sys::demo::Demo::new(4);
        let mut snap = demo.step(1.5);
        for _ in 0..100 {
            l.record(&snap)
        }
        assert_eq!(l.system.len(), 60);
        assert_eq!(l.cursor_index(0.), Some(59));
        assert_eq!(l.cursor_index(1.), Some(0));
        assert_eq!(l.cursor_index(-0.1), None);
        assert_eq!(l.selected, RESIDENT);
        let other = snap
            .entries
            .iter()
            .find(|e| e.key != RESIDENT)
            .unwrap()
            .key
            .clone();
        l.follow(&other);
        assert_eq!(l.selected, other);
        l.press(505);
        l.follow(RESIDENT);
        assert_eq!(l.selected, other);
        snap.entries.retain(|e| e.key != other);
        l.record(&snap);
        assert_eq!(l.selected, RESIDENT);
        assert!(!l.pinned);
        assert!(!l.apps.contains_key(&other));
        l.press(508);
        assert!(l.pinned);
        assert_eq!(
            snap.gpu.app(&l.selected),
            snap.gpu.apps.values().copied().reduce(f32::max)
        );
        l.reset();
        assert!(l.system.is_empty() && l.apps.is_empty());
    }
    #[test]
    fn dock_shortcuts_and_sizing_save_without_changing_gpu_tuning() {
        let mut d = Dock::default();
        let mut p = Painter::new();
        let t = d.tune;
        for rows in 0..=2 {
            d.change_rows(rows);
            p.begin();
            d.panel_bar(&mut p, [0., 0., 278., 64.], 1., None, true, true);
            d.press((105., 14.));
            assert_eq!(d.action.take(), Some(TrayCmd::Live));
        }
        for id in [512, 515] {
            d.clear();
            d.hit([1., 1., 32., 24.], id);
            d.press((10., 10.));
        }
        assert!(d.dirty);
        assert_eq!(d.live.link, Link { mode: 2, limit: 35 });
        let mut extras = studio::Extras::default();
        for line in d.extras().save().lines() {
            let (k, v) = line.split_once('=').unwrap();
            extras.read(k, v);
        }
        assert_eq!(extras.link, d.live.link);
        assert_eq!(d.tune, t);
    }
}
