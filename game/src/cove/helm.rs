//! Compact, pointer-accessible expedition controls. Hit regions are re-built
//! from the painted layout at each frame, including after changing monitors.
use super::*;
use crate::dive::STOPS;
use crate::gfx::ui::{rgba, Painter};
use crate::sim::{Fish, State, World};
use crate::tune::{DENSITY, FISH};
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Tour,
    Swim,
    Drift,
    Hold,
    Home,
    Reef,
    PreviousReef,
    Visit(usize),
    Stop(usize),
    Places,
    Setup,
    Studio,
    Graphs,
    Gpu,
    Dock,
    Photo,
    Glow,
    Light,
    Data,
    Pause,
    Hide,
    Full,
    Smaller,
    Larger,
    Fewer,
    More,
    Close,
    Backdrop,
    Feed,
    Disperse,
    Quit,
}
#[derive(Default)]
pub struct Helm {
    pub audio: crate::ambient::Ambient,
    pub(super) grip: dock::Grip,
    pub wall_session: bool,
    pub save_failed: bool,
    pub behind_icons: bool,
    pub taskbar: f32,
    pub touring: bool,
    pub readout: Option<u32>,
    pub panel: u8,
    pub hidden: bool,
    pub paused: bool,
    pub(super) feedback: Option<(&'static str, Instant)>,
    pub pointer: Option<(f32, f32)>,
    buttons: Vec<([f32; 4], Act)>,
}
const MINT: u32 = 0x91f6de;
const INK: u32 = 0x031826;
const SOFT: u32 = 0xc1d5e0;
const WHITE: u32 = 0xf6fffe;
struct Paint<'a> {
    p: &'a mut Painter,
    s: f32,
    helm: &'a mut Helm,
}
fn inside(r: [f32; 4], (x, y): (f32, f32)) -> bool {
    x >= r[0] && y >= r[1] && x < r[0] + r[2] && y < r[1] + r[3]
}

/// Use the same projected fish as feeding. Checking against the cove's
/// clear-water ray also rejects hits through the arch, wreck and seabed.
pub(super) fn pointed_fish<'w>(
    world: &'w World,
    camera: &scene::Camera,
    cursor: (f32, f32),
    size: (u32, u32),
    clear: impl FnOnce(Vec3, f32) -> bool,
) -> Option<&'w Fish> {
    let (x, y) = cursor;
    let (w, h) = (size.0 as f32, size.1 as f32);
    let id = world.pick(camera, x, y, w, h)?;
    let fish = world.fish_by_id(id)?;
    if fish.state == State::Leaving {
        return None;
    }
    let (eye, ray) = camera.ray(x, y, w, h);
    let length = fish.shown_len(world.fish_scale);
    let center = fish.pos - eye;
    // Ignore fish already faded out around the lens in fish.wgsl.
    let nearest = center - fish.fwd * center.dot(fish.fwd).clamp(-0.49 * length, 0.49 * length);
    if nearest.length() < 0.23 * length + 0.27 {
        return None;
    }
    let aim = (center.dot(ray) - 0.17 * length).max(0.85);
    clear(ray, aim).then_some(fish)
}

impl Paint<'_> {
    fn boxx(&mut self, r: [f32; 4], rad: f32, c: u32, alpha: f32) {
        let [x, y, w, h] = r.map(|x| x * self.s);
        self.p.rect(x, y, w, h, self.s * rad, rgba(c, alpha))
    }
    fn panel(&mut self, r: [f32; 4]) {
        self.boxx(r, 14., 0x91cfe4, 0.25);
        self.boxx(
            [r[0] + 1., r[1] + 1., r[2] - 2., r[3] - 2.],
            13.,
            0x031420,
            0.94,
        )
    }
    fn text(&mut self, x: f32, y: f32, size: f32, bold: bool, c: u32, label: &str) {
        self.p.text(
            x * self.s,
            y * self.s,
            size * self.s,
            bold,
            rgba(c, 1.),
            label,
        );
    }
    fn process_card(&mut self, x: f32, y: f32, fish: &Fish, gpu: Option<f32>) {
        let e = &fish.info;
        self.panel([x, y, 276., 90.]);
        self.boxx([x + 14., y + 19., 7., 7.], 3.5, MINT, 1.);
        let title = e.title();
        if self.p.measure(15. * self.s, true, title) <= 232. * self.s {
            self.text(x + 29., y + 12., 15., true, WHITE, title);
        } else {
            let mut cut = String::new();
            for ch in title.chars() {
                cut.push(ch);
                if self.p.measure(15. * self.s, true, &cut) > 215. * self.s {
                    cut.pop();
                    break;
                }
            }
            cut.push('…');
            self.text(x + 29., y + 12., 15., true, WHITE, &cut);
        }
        let memory = if e.mem_mb >= 1024. {
            format!("{:.2} GiB", e.mem_mb / 1024.)
        } else {
            format!("{:.1} MiB", e.mem_mb)
        };
        let cpu = format!("{:.1}%", e.cpu);
        let gpu = gpu.map_or_else(|| "N/A".to_owned(), |g| format!("{g:.1}%"));
        for (dx, label, value, color) in [
            (14., "RAM", memory, MINT),
            (119., "CPU", cpu, 0x88d9ff),
            (197., "GPU", gpu, 0xd4b5ff),
        ] {
            self.text(x + dx, y + 39., 11., true, SOFT, label);
            self.text(x + dx, y + 55., 14., true, color, &value);
        }
    }
    fn button(&mut self, r: [f32; 4], name: &str, act: Act, active: bool) {
        let hit = r.map(|q| q * self.s);
        let hover = self.helm.pointer.is_some_and(|p| inside(hit, p));
        self.helm.buttons.push((hit, act));
        let bg = if active {
            if hover {
                0xcbfff5
            } else {
                MINT
            }
        } else if hover {
            0x27516b
        } else {
            0x122f43
        };
        self.boxx(r, 8., bg, 1.);
        let (x, y) = (r[0] + r[2] * 0.5, r[1] + r[3] * 0.5);
        let fs = 13.0;
        let tw = self.p.measure(fs * self.s, true, name) / self.s;
        self.text(
            x - tw * 0.5,
            y - 8.5,
            fs,
            true,
            if active { INK } else { WHITE },
            name,
        );
    }
}
impl Helm {
    pub(super) fn center(&self, act: Act) -> Option<(f32, f32)> {
        self.buttons
            .iter()
            .rev()
            .find(|(_, item)| *item == act)
            .map(|([x, y, w, h], _)| (x + w * 0.5, y + h * 0.5))
    }
    pub fn hit(&self) -> Option<Act> {
        let p = self.pointer?;
        self.buttons
            .iter()
            .rev()
            .find(|(r, _)| inside(*r, p))
            .map(|(_, k)| *k)
    }
    // The charts can stay open while a school gathers alongside them.
    // In all modes release over any painted control cancels a water tap.
    pub(super) fn water_pointer(&self) -> Option<(f32, f32)> {
        if self.paused || self.hit().is_some() {
            return None;
        }
        self.pointer
    }
    pub(super) fn tap_action(&self) -> Option<Act> {
        self.hit()
            .or_else(|| self.water_pointer().map(|_| Act::Feed))
    }
    pub(super) fn scale(ow: u32, oh: u32) -> f32 {
        (ow as f32 / 1390.)
            .min(oh as f32 / 760.)
            .clamp(0.92, 2.3)
            .min(ow as f32 / 775.)
            .min(oh as f32 / 454.)
    }
    pub fn draw(&mut self, core: &mut Core, full: bool) {
        self.buttons.clear();
        self.readout = None;
        if self.hidden && !self.paused {
            // The Studio painter also owns notices, tags and the camera grid.
            core.painter.begin();
            if !self.behind_icons {
                return;
            }
        }
        let (ow, oh) = core.out_size();
        let s = Self::scale(ow, oh);
        let (w, h) = (ow as f32 / s, (oh as f32 - self.taskbar) / s);
        let wall = self.wall_session;
        let save_failed = self.save_failed;
        let desktop = self.behind_icons;
        let minimal = self.hidden && !self.paused;
        let (panel, paused) = (self.panel, self.paused);
        let live = !core.is_demo();
        let camera = core.camera();
        let depth = crate::scene::SURFACE_Y - camera.pos.y;
        let status = if self.touring {
            "Tour"
        } else {
            core.dive.status()
        };
        let t = core.hud.dock.tune;
        let hour = core.hour();
        let mut d = Paint {
            p: &mut core.painter,
            s,
            helm: self,
        };
        if minimal {
            d.button(
                [w * 0.5 - 46., h - 46., 92., 31.],
                "Show dock",
                Act::Hide,
                false,
            );
            return;
        }
        // Register the empty spaces inside the bars before their buttons.
        // Process cards deliberately stay transparent to hits on the fish.
        let bar = [19., 18., 356., 44.];
        d.helm.buttons.push((bar.map(|q| q * s), Act::Backdrop));
        d.panel(bar);
        d.boxx([34., 36., 9., 9.], 4.5, MINT, 1.);
        let abyss = core.dive.reef() == crate::scene::Reef::Abyss;
        let ember = core.dive.reef() == crate::scene::Reef::Ember;
        let lagoon = core.dive.reef() == crate::scene::Reef::Lagoon;
        let pacific = core.dive.reef() == crate::scene::Reef::Pacific;
        let ruins = core.dive.ruins();
        let forest = core.dive.reef() == crate::scene::Reef::Kelp;
        d.text(
            54.,
            32.,
            13.,
            true,
            MINT,
            if abyss {
                "ABYSS"
            } else if ember {
                "EMBER"
            } else if lagoon {
                "LAGOON"
            } else if pacific {
                "PACIFIC"
            } else if forest {
                "KELP"
            } else if ruins {
                "RUINS"
            } else {
                "MOONVEIL"
            },
        );
        d.text(
            139.,
            32.,
            13.,
            false,
            WHITE,
            if paused { "Paused" } else { status },
        );
        d.text(217., 32., 13., false, SOFT, &format!("{depth:.1} m"));
        d.button(
            [278., 24., 90., 32.],
            if live {
                "PC fish  ·  L"
            } else {
                "Demo  ·  L"
            },
            Act::Data,
            live,
        );
        // The activity charts and render pipeline are one click away in
        // either desktop or Swim. Keep the same controls on small displays.
        let studio = panel == 3;
        let live_graphs = studio && core.hud.dock.live.open;
        let gpu = studio && !live_graphs && core.hud.dock.tab == 3;
        let extra = if w >= 855. { 64. } else { 0. };
        let tools = [w - 394. - extra, 18., 375. + extra, 44.];
        d.helm.buttons.push((tools.map(|q| q * s), Act::Backdrop));
        d.panel(tools);
        d.button(
            [w - 388. - extra, 24., 59., 32.],
            if studio { "Close" } else { "Studio" },
            Act::Studio,
            studio && !live_graphs && !gpu,
        );
        d.button([w - 325. - extra, 24., 42., 32.], "GPU", Act::Gpu, gpu);
        d.button(
            [w - 279. - extra, 24., 39. + extra, 32.],
            if extra > 0. { "CPU + GPU" } else { "Live" },
            Act::Graphs,
            live_graphs,
        );

        d.button(
            [w - 236., 24., 76., 32.],
            "Controls",
            Act::Setup,
            panel == 2,
        );
        d.button(
            [w - 154., 24., 67., 32.],
            if paused { "Play" } else { "Pause" },
            Act::Pause,
            paused,
        );
        d.button([w - 81., 24., 56., 32.], "Hide", Act::Hide, false);
        let y = h - 68.;
        let half = ((w - 24.) * 0.5).min(610.);
        let x = w * 0.5 - half;
        let strip = [x, y, 2. * half, 49.];
        d.helm.buttons.push((strip.map(|q| q * s), Act::Backdrop));
        d.panel(strip);
        d.button(
            [x + 7., y + 7., 95., 35.],
            "Places   1–6",
            Act::Places,
            panel == 1,
        );
        d.button([x + 108., y + 7., 67., 35.], "Home", Act::Home, false);
        // All destinations stay visible. Preserve the hint when space permits.
        let run = (2. * half - 392.).clamp(359., 536.);
        let slot = run / 6.;
        for (index, (step, act)) in [
            (6, Act::PreviousReef),
            (5, Act::Visit(5)),
            (4, Act::Visit(4)),
            (3, Act::Visit(3)),
            (2, Act::Visit(2)),
            (1, Act::Reef),
        ]
        .into_iter()
        .enumerate()
        {
            let name = core.dive.neighbour(step).name();
            let title = match (step, slot >= 86.) {
                (6, true) => format!("‹  {name}"),
                (1, true) => format!("{name}  ›"),
                _ => name.to_owned(),
            };
            d.button(
                [x + 181. + slot * index as f32, y + 7., slot - 5., 35.],
                &title,
                act,
                false,
            );
        }
        let hint = if paused {
            "Paused     ·     P to play"
        } else if let Some((message, _)) = d
            .helm
            .feedback
            .filter(|(_, time)| time.elapsed() < Duration::from_secs(3))
        {
            message
        } else if desktop && save_failed {
            "View kept this session only"
        } else if desktop && status == "Held" {
            if w > 986. {
                "View saved   ·   Click to feed   ·   Middle click to scatter   ·   Home to drift"
            } else {
                "Click to feed   ·   Middle click to scatter"
            }
        } else if desktop && status != "Returning" {
            if w > 986. {
                "Click to feed   ·   Middle click to scatter   ·   Hover for app stats"
            } else {
                "Click to feed   ·   Middle click to scatter"
            }
        } else if wall && status == "Swim" && !core.dive.blocked() {
            if w > 986. {
                "WASD to swim   ·   Drag to look   ·   Click to feed   ·   Middle click to scatter"
            } else {
                "Drag to look   ·   Click to feed   ·   Esc to keep"
            }
        } else if status == "Tour" {
            "Guided tour   ·   Move to take over"
        } else if core.dive.blocked() && status == "Swim" {
            "Reef edge   ·   Turn or rise with Space"
        } else if status == "Returning" {
            "Returning home   ·   Move to take over"
        } else if live && status == "Drift" && w > 986. {
            "Hover over a PC fish for RAM, CPU and GPU     ·     Drag to swim"
        } else if w < 986. {
            "WASD    ·    Drag to look    ·    Space / C"
        } else if status == "Swim" {
            "WASD   Move      Drag   Look      Space / C   Rise / Dive      Shift   Fast"
        } else {
            "Swim with WASD or drag to look around     ·     H hides controls"
        };
        let hint_width = 2. * half - run - 397.;
        let hint = if hint_width < 92. {
            ""
        } else if hint_width < 240. && hint.chars().count() > 25 {
            if status == "Swim" {
                "WASD  ·  Drag to look"
            } else {
                "Click to feed"
            }
        } else {
            hint
        };
        let size =
            13. * ((hint_width.max(1.)) * s / d.p.measure(13. * s, false, hint).max(1.)).min(1.);
        let tw = d.p.measure(size * s, false, hint) / s;
        d.text(
            x + 186. + (run + (2. * half - 397.) - tw) * 0.5,
            y + 16.,
            size,
            false,
            SOFT,
            hint,
        );
        let r = w - x;
        d.button(
            [r - 201., y + 7., 82., 35.],
            if wall {
                if abyss {
                    "Whale Fall"
                } else if ember {
                    "Submarine"
                } else if lagoon {
                    "Outrigger"
                } else if pacific {
                    "Flying boat"
                } else if forest {
                    "Steam tug"
                } else if ruins {
                    "Galley"
                } else {
                    "Wreck"
                }
            } else if full {
                "Window"
            } else {
                "Full screen"
            },
            if wall { Act::Stop(3) } else { Act::Full },
            false,
        );
        let swimming = wall && !desktop || status == "Swim" || status == "Tour";
        d.button(
            [r - 113., y + 7., 106., 35.],
            if swimming && wall {
                "Keep  ·  Esc"
            } else if swimming {
                "Drift   Esc"
            } else {
                "Swim"
            },
            if swimming && wall {
                Act::Hold
            } else if swimming {
                Act::Drift
            } else {
                Act::Swim
            },
            true,
        );
        if panel == 3 {
            if let Some(rect) = core.hud.panel_rect {
                d.helm.buttons.push((rect, Act::Dock));
            }
        } else if panel == 1 {
            let yy = y - 173.;
            d.panel([x, yy, 448., 165.]);
            d.helm
                .buttons
                .push(([x, yy, 448., 165.].map(|n| n * s), Act::Backdrop));
            d.text(
                x + 18.,
                yy + 17.,
                17.,
                true,
                WHITE,
                if abyss {
                    "Abyss"
                } else if ember {
                    "Ember Reef"
                } else if lagoon {
                    "Lagoon"
                } else if pacific {
                    "Mid-Pacific"
                } else if forest {
                    "Explore Kelp"
                } else if ruins {
                    "Explore Ruins"
                } else {
                    "Explore Moonveil"
                },
            );
            d.button(
                [x + 247., yy + 11., 119., 30.],
                "Guided tour   G",
                Act::Tour,
                true,
            );
            d.button([x + 373., yy + 11., 62., 30.], "Close", Act::Close, false);
            if ember || lagoon || pacific || forest || ruins {
                d.button(
                    [x + 143., yy + 11., 98., 30.],
                    if ember {
                        "To Abyss   7"
                    } else if lagoon {
                        "To Ember   7"
                    } else if pacific {
                        "To Lagoon   7"
                    } else if forest {
                        "To Pacific   7"
                    } else {
                        "To Cove   7"
                    },
                    Act::Stop(6),
                    false,
                );
            }
            let places = if abyss {
                crate::dive::ABYSS_STOPS
            } else if ember {
                crate::dive::EMBER_STOPS
            } else if lagoon {
                crate::dive::LAGOON_STOPS
            } else if pacific {
                crate::dive::PACIFIC_STOPS
            } else if forest {
                crate::dive::KELP_STOPS
            } else if ruins {
                crate::dive::COURT_STOPS
            } else {
                STOPS
            };
            for (i, name) in places.iter().enumerate() {
                let (a, b) = ((i % 3) as f32, (i / 3) as f32);
                d.button(
                    [x + 14. + a * 142., yy + 52. + b * 42., 136., 36.],
                    &format!("{}   {}", i + 1, name),
                    Act::Stop(i),
                    false,
                );
            }
            d.text(
                x + 18.,
                yy + 137.,
                12.,
                false,
                SOFT,
                if abyss {
                    "Hold W at Ember Gate to swim back under the arch."
                } else if ember {
                    "Hold W at To Abyss to cross, or at Lagoon Pass to return."
                } else if lagoon {
                    "Hold W after To Ember to cross, or at Pacific Pass to return."
                } else if pacific {
                    "Hold W after To Lagoon to cross, or at Kelp Channel for Kelp."
                } else if forest {
                    "Hold W after To Pacific to head out, or at Lantern Run for Ruins."
                } else if ruins {
                    "Hold W at Jade Passage for Kelp, or after To Cove for Moonveil."
                } else {
                    "Swim through Moon Arch and keep going to find Ruins."
                },
            );
        } else if panel == 2 {
            let x = w - 374.;
            let y = 70.;
            d.panel([x, y, 355., 353.]);
            d.helm
                .buttons
                .push(([x, y, 355., 353.].map(|n| n * s), Act::Backdrop));
            d.text(x + 17., y + 17., 17., true, WHITE, "Cove controls");
            d.button([x + 276., y + 12., 64., 29.], "Close", Act::Close, false);
            d.button(
                [x + 15., y + 51., 101., 33.],
                if core.studio.glow {
                    "Glow on"
                } else {
                    "Glow off"
                },
                Act::Glow,
                core.studio.glow,
            );
            d.button(
                [x + 122., y + 51., 101., 33.],
                if hour < 7. || hour > 19. {
                    "Moonlight"
                } else if hour > 16. {
                    "Sunset"
                } else {
                    "Daylight"
                },
                Act::Light,
                false,
            );
            d.button(
                [x + 229., y + 51., 111., 33.],
                if live { "PC fish" } else { "Demo fish" },
                Act::Data,
                live,
            );
            for (row, (title, val, minus, plus)) in [
                ("Fish size", t.0[FISH], Act::Smaller, Act::Larger),
                ("Visible fish", t.0[DENSITY], Act::Fewer, Act::More),
            ]
            .into_iter()
            .enumerate()
            {
                let yy = y + 94. + row as f32 * 39.;
                d.text(x + 18., yy + 6., 14., false, WHITE, title);
                d.button([x + 185., yy, 38., 30.], "−", minus, false);
                d.text(x + 244., yy + 7., 13., true, MINT, &format!("{val}%"));
                d.button([x + 302., yy, 38., 30.], "+", plus, false);
            }
            for (i, line) in [
                "WASD   Swim     Drag   Look     B   Glow     T   Light",
                "Space / C   Rise / dive      Shift   Faster",
                "Left click   Feed      Middle click   Scatter",
                if wall {
                    "Esc   Keep this view     Home   Resume drift"
                } else {
                    "Esc   Drift      H   Hide / show      F11   Full screen"
                },
            ]
            .iter()
            .enumerate()
            {
                d.text(x + 18., y + 179. + i as f32 * 21., 13., false, SOFT, line)
            }
            d.button(
                [x + 15., y + 265., 96., 31.],
                "Full Studio",
                Act::Studio,
                false,
            );
            d.button(
                [x + 116., y + 265., 112., 31.],
                "CPU + GPU",
                Act::Graphs,
                true,
            );
            d.button(
                [x + 233., y + 265., 107., 31.],
                "GPU settings",
                Act::Gpu,
                false,
            );
            d.button(
                [x + 15., y + 306., 137., 31.],
                "Exit cove",
                Act::Quit,
                false,
            );
            d.text(
                x + 167.,
                y + 313.,
                12.,
                true,
                MINT,
                if live {
                    "Using your PC activity"
                } else {
                    "Simulated activity"
                },
            );
        } else if live && !paused && !d.helm.hidden && !core.hud.dock.live.selected.is_empty() {
            // Live::reset clears the selection on every source switch. Wait
            // for record() before showing any details from the new sample.
            let Some(pointer) = d.helm.pointer else {
                return;
            };
            let (px, py) = (pointer.0 / s, pointer.1 / s);
            if [[19., 18., 356., 44.], tools, [x, y, 2. * half, 49.]]
                .iter()
                .any(|r| inside(*r, (px, py)))
            {
                return;
            }
            if let Some(fish) = pointed_fish(&core.world, &camera, pointer, (ow, oh), |ray, aim| {
                core.dive
                    .feed_spot(ray, aim)
                    .is_some_and(|p| p.distance(camera.pos) + 0.65 >= aim)
            }) {
                let left = if px + 310. <= w { px + 20. } else { px - 296. };
                let top = (py + 18.).clamp(70., h - 167.);
                d.helm.readout = Some(fish.id);
                d.process_card(left, top, fish, core.world.snapshot.gpu.app(&fish.info.key));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fish::species::SpeciesId;
    use crate::sys::{Category, ProcEntry, Snapshot};

    #[test]
    fn cove_hover_tracks_one_app_evolving_while_out_of_view() {
        // Exercise the same data path as live sampling with a deterministic
        // single-app snapshot. The test never reads the host process list.
        let sample = |ram, gpu| {
            let mut snap = Snapshot::default();
            snap.entries.push(ProcEntry {
                key: "editor".into(),
                name: "editor.exe".into(),
                detail: "Editor".into(),
                category: Category::Dev,
                school: false,
                mem_mb: ram,
                cpu: 9.,
                procs: 2,
                pid: 77,
                conns: 0,
                countries: vec![],
                fresh: vec![],
            });
            snap.gpu.apps.insert("editor".into(), gpu);
            snap
        };
        let mut world = World::new(19, 16. / 9., vec![], Vec3::ZERO);
        world.apply_snapshot(sample(90., 5.));
        let camera = |p: Vec3, forward: f32| {
            let eye = p + Vec3::Z * 15.;
            scene::Camera::framed(16. / 9., eye, eye - Vec3::Z * forward, 1.)
        };
        let probe = |world: &World, cam: &scene::Camera, clear| {
            pointed_fish(world, cam, (640., 360.), (1280, 720), |_, _| clear).map(|f| f.id)
        };
        let first = &world.fish[0];
        let id = first.id;
        let small = first.len;
        assert_eq!(probe(&world, &camera(first.pos, 1.), true), Some(id));
        assert_eq!(probe(&world, &camera(first.pos, 1.), false), None);
        let away = camera(first.pos, -1.);
        world.observer = Some(away.pos);
        world.apply_snapshot(sample(2450., 22.));
        for _ in 0..45 {
            world.update(1. / 30., &mut |_| 0);
        }
        assert_eq!(probe(&world, &away, true), None);
        let grown = world.fish_by_id(id).unwrap();
        assert!(grown.species.whale_class() && grown.len > small);
        assert_eq!(grown.info.mem_mb, 2450.);
        assert_eq!(world.snapshot.gpu.app(&grown.info.key), Some(22.));
        assert_eq!(probe(&world, &camera(grown.pos, 1.), true), Some(id));
        world.apply_snapshot(sample(125., 0.));
        let back = world.fish_by_id(id).unwrap();
        assert_eq!(back.species, SpeciesId::Bonito);
        assert_eq!(back.info.title(), "Editor");
        assert_eq!(back.info.mem_mb, 125.);
        let returning = camera(back.pos, 1.);
        world.apply_snapshot(Snapshot::default());
        assert_eq!(probe(&world, &returning, true), None);
    }
}
