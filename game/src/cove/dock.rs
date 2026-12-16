//! Connect the desktop and foreground helm to the same Studio dock.
//! The existing Core::build draws it at output resolution. A desktop tap
//! never forwards keyboard or mouse messages into another application.
use super::*;
use crate::sys::tray::TrayCmd;
use winit::event::KeyEvent;

#[derive(Default)]
pub(super) struct Grip {
    down: bool,
    started: Option<((f32, f32), Option<usize>, Instant)>,
}

fn bounds(ow: u32, oh: u32, taskbar: f32) -> ((i32, i32, i32, i32), f32) {
    let scale = Helm::scale(ow, oh);
    let y = (65. * scale).ceil() as i32;
    let h = ((oh as f32 - taskbar - 73. * scale).floor() as i32 - y).max(1);
    ((0, y, ow as i32, h), scale.min((h as f32) / 555.).max(0.1))
}

pub(super) fn prepare(core: &mut Core, helm: &mut Helm) {
    let open = helm.panel == 3 && !helm.hidden;
    let (w, h) = core.out_size();
    let (bounds, scale) = bounds(w, h, helm.taskbar);
    core.ui_scale = scale;
    core.hud_area = Some(bounds);
    core.hud.panel = open;
    core.dive.lens = core.hud.dock.camera;
    let cam = core.camera();
    let dock = &mut core.hud.dock;
    dock.cove = true;
    dock.cove_ruins = core.dive.ruins();
    dock.shore_reef = core.dive.reef();
    dock.cove_life = core.studio.life;
    dock.cove_labels = (core.hud.labels != crate::hud::Labels::Off).then_some(core.hud.labels);
    dock.cove_in_view.clear();
    let tags = dock.cove_labels.is_some() || core.hud.flag_hover.is_some();
    if !helm.hidden && (tags || dock.live.open) {
        for f in &core.world.fish {
            if !f.visible(core.world.density) || (!tags && f.info.key != dock.live.selected) {
                continue;
            }
            let Some((p, _)) = cam.project(f.pos, w as f32, h as f32) else {
                continue;
            };
            if p.x < 0.
                || p.x >= w as f32
                || p.y < bounds.1 as f32
                || p.y >= (bounds.1 + bounds.3) as f32
            {
                continue;
            }
            let delta = f.pos - cam.pos;
            let length = f.shown_len(core.world.fish_scale);
            let aim = (delta.length() - 0.17 * length).max(0.85);
            if delta.length() < 0.23 * length + 0.27
                || !core
                    .dive
                    .feed_spot(delta.normalize_or_zero(), aim)
                    .is_some_and(|q| q.distance(cam.pos) + 0.65 >= aim)
            {
                continue;
            }
            dock.cove_in_view.push(f.id);
        }
    }
    dock.launcher = false;
    dock.paused = helm.paused;
    helm.audio.set(dock.volume, helm.paused);
    dock.sound_error = helm.audio.unavailable();
    if !open {
        dock.release_pointer();
        dock.live.open = false;
        helm.grip.started = None;
        core.cursor = None;
    } else {
        core.cursor = helm.pointer;
    }
}

impl Session {
    pub(super) fn studio_action(&mut self, action: Act) {
        let dock = &mut self.core.hud.dock;
        match action {
            Act::Studio | Act::Graphs | Act::Gpu => {
                let same = self.helm.panel == 3
                    && match action {
                        Act::Graphs => dock.live.open,
                        Act::Gpu => {
                            !dock.live.open && dock.tab == 3 && dock.floating.layout.rows == 0
                        }
                        _ => true,
                    };
                self.helm.panel = if same { 0 } else { 3 };
                self.helm.hidden = false;
                self.core.hud.panel = !same;
                dock.release_pointer();
                dock.clear();
                dock.live.open = action == Act::Graphs && !same;
                if !same {
                    dock.cove_reset_tabs();
                    if action == Act::Gpu {
                        dock.tab = 3;
                        dock.change_rows(0);
                    }
                }
            }
            Act::Dock => {
                let Some(at) = self.helm.pointer else { return };
                if self.helm.panel == 3 && !dock.floating.begin(at) {
                    self.studio_press(at);
                }
            }
            Act::Photo => self.studio_photo(),
            _ => {}
        }
    }

    fn studio_press(&mut self, at: (f32, f32)) {
        let dock = &mut self.core.hud.dock;
        let Some(id) = dock.cove_target(at) else {
            return;
        };
        // Each shortcut picks a real, reachable site in this habitat.
        let jump = match id {
            600..=605 => Some(Act::Stop(id - 600)),
            606 => Some(Act::Tour),
            607 => Some(Act::Places),
            608..=610 => Some(Act::Stop([3, 4, 2][id - 608])),
            517 => Some(Act::Stop(
                if self.core.dive.reef() != scene::Reef::Moonveil {
                    2
                } else {
                    0
                },
            )),
            _ => None,
        };
        if let Some(act) = jump {
            self.action(act);
            return;
        }
        let lens = dock.camera;
        dock.press(at);
        let command = dock.action.take();
        let reset = dock.camera != lens || self.core.process_scene();
        if reset {
            self.core.dive.lens = self.core.hud.dock.camera;
            if let Some(rt) = &mut self.rt {
                rt.cut_scene();
            }
        }
        match command {
            Some(TrayCmd::Live | TrayCmd::ToggleLive) => self.studio_action(Act::Graphs),
            Some(TrayCmd::TogglePause) => self.action(Act::Pause),
            Some(TrayCmd::Screenshot) => self.studio_photo(),
            Some(TrayCmd::TimeOfDay) => self.action(Act::Light),
            Some(TrayCmd::Glow) => self.action(Act::Glow),
            Some(TrayCmd::Panel) => self.action(Act::Close),
            Some(TrayCmd::Labels) => {
                self.core.hud.cycle_labels();
                self.core.hud.dock.dirty = true;
            }
            Some(TrayCmd::Garden | TrayCmd::Life) => {
                if command == Some(TrayCmd::Life) {
                    self.core.studio.life ^= true;
                } else {
                    self.core.studio.garden ^= true;
                }
                self.core.hud.dock.dirty = true;
                if let Some(rt) = &mut self.rt {
                    rt.cut_scene();
                }
            }
            _ => {}
        }
    }
    // Core::tick uses this to drive Live's automatic selection. Reuse the
    // same line-of-sight check as the HUD so obscured fish don't steal focus.
    // The full pointer is restored in prepare() to keep chart hover active.
    pub(super) fn studio_cursor(&self) -> Option<(f32, f32)> {
        let p = self.helm.pointer?;
        if self.helm.panel != 3 || self.helm.hidden || self.helm.hit().is_some() {
            return None;
        }
        if !self.core.hud.dock.live.open {
            return Some(p);
        }
        let c = &self.core;
        let cam = c.camera();
        helm::pointed_fish(&c.world, &cam, p, c.out_size(), |ray, aim| {
            c.dive
                .feed_spot(ray, aim)
                .is_some_and(|q| q.distance(cam.pos) + 0.65 >= aim)
        })
        .map(|_| p)
    }
    pub(super) fn studio_motion(&mut self) {
        if self.helm.panel != 3 {
            return;
        }
        if let Some(at) = self.helm.pointer {
            self.core.hud.dock.floating.motion(at);
            self.core.hud.dock.slide(at.0);
        }
    }
    pub(super) fn studio_key(&mut self, e: &KeyEvent) -> bool {
        if self.helm.panel != 3 || self.core.hud.dock.live.open || e.state != ElementState::Pressed
        {
            return false;
        }
        if self
            .core
            .hud
            .dock
            .preset_key(e.logical_key.as_ref(), e.text.as_deref())
        {
            self.window.request_redraw();
            true
        } else {
            false
        }
    }
    // Desktop input comes from the shell's sampled pointer. Capture only
    // presses that started inside this panel. Buttons commit on release on
    // the same control, sliders and panel grips have independent capture.
    pub(super) fn studio_desktop(&mut self, down: bool) -> bool {
        let first = !std::mem::replace(&mut self.helm.grip.down, down) && down;
        if self.helm.panel != 3 || self.helm.hidden {
            self.helm.grip.started = None;
            return false;
        }
        let d = &mut self.core.hud.dock;
        let Some(at) = self.helm.pointer else {
            let had = self.helm.grip.started.take().is_some();
            d.release_pointer();
            return had;
        };
        if first && self.helm.hit() == Some(Act::Dock) {
            self.helm.grip.started = Some((at, d.cove_target(at), Instant::now()));
            if !d.floating.begin(at) && d.cove_slider(at) {
                d.press(at);
            }
            return true;
        }
        if let Some((p, id, start)) = self.helm.grip.started {
            let moving = d.drag.is_some() || d.floating.moving();
            if moving {
                d.floating.motion(at);
                d.slide(at.0);
            }
            if !down {
                d.release_pointer();
                self.helm.grip.started = None;
                if !moving
                    && id.is_some()
                    && id == d.cove_target(at)
                    && (p.0 - at.0).hypot(p.1 - at.1) <= 7.
                    && start.elapsed() < Duration::from_millis(750)
                {
                    self.studio_press(at);
                }
            }
            return true;
        }
        false
    }
    pub(super) fn studio_button(&mut self, id: usize) -> Result<(), String> {
        let at = self
            .core
            .hud
            .dock
            .cove_center(id)
            .ok_or_else(|| format!("Missing Studio control {id}"))?;
        self.helm.pointer = Some(at);
        self.studio_desktop(false);
        if !self.studio_desktop(true) || !self.studio_desktop(false) {
            return Err(format!("Studio press failed {id}"));
        }
        Ok(())
    }
    fn studio_photo(&mut self) {
        let (w, h, img) = if self.core.hud.dock.camera.clean() {
            self.core.photo()
        } else if let Some(shot) = self.rt.as_ref().and_then(|rt| rt.shot(&self.core)) {
            shot
        } else {
            let (w, h) = self.core.out_size();
            (w, h, capture(&mut self.core, &mut self.helm))
        };
        let t = sys::local_time();
        let name = format!(
            "Cove-{:04}{:02}{:02}-{:02}{:02}{:02}.png",
            t.0, t.1, t.2, t.3, t.4, t.5
        );
        let message = std::env::var_os("USERPROFILE")
            .map(|dir| {
                std::path::PathBuf::from(dir)
                    .join("Pictures")
                    .join("Moonveil Cove")
            })
            .ok_or_else(|| std::io::Error::other("Missing Pictures folder"))
            .and_then(|dir| {
                std::fs::create_dir_all(&dir)?;
                tune::camera::save_photo(&dir.join(name), w, h, &img)
            });
        self.core.hud.say(match message {
            Ok(_) => "Saved to Pictures  /  Moonveil Cove".into(),
            Err(e) => format!("Photo failed · {e}"),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cove_studio_hit_targets_reach_3d_sites_and_every_tuning_tab() {
        let mut painter = gfx::ui::Painter::new();
        for s in [0.7, 1., 1.5, 2.] {
            let mut dock = tune::Dock::default();
            dock.cove = true;
            dock.rtx = true;
            dock.wallpaper_rtx = true;
            dock.window = (2560, 1440);
            dock.tab = 1;
            let mut check = |d: &mut tune::Dock, picks: &[usize]| {
                painter.begin();
                d.clear();
                let panel = [18. * s, 15. * s, 278. * s, 545. * s];
                d.panel_bar(&mut painter, panel, s, None, true, true);
                d.reef_bar(&mut painter, panel, s, scene::Reef::Moonveil, None);
                d.draw(
                    &mut painter,
                    [panel[0], panel[1] + 125. * s, panel[2], 420. * s],
                    s,
                    None,
                    20,
                    30,
                    "Night",
                );
                for &id in picks {
                    let at = d
                        .cove_center(id)
                        .unwrap_or_else(|| panic!("missing control {id}"));
                    assert_eq!(d.cove_target(at), Some(id), "wrong target at {at:?}");
                }
            };
            check(
                &mut dock,
                &[
                    501,
                    607,
                    603,
                    606,
                    160,
                    161,
                    162,
                    127,
                    20,
                    21,
                    22,
                    23,
                    114,
                    80,
                    tune::FISH,
                ],
            );
            let mut click = |d: &mut tune::Dock, id, expected: &[usize]| {
                d.press(d.cove_center(id).unwrap());
                check(d, expected);
            };
            click(&mut dock, 23, &[40, 41, 42, 54, 46, 47, 48, 49, 53]);
            click(
                &mut dock,
                41,
                &[
                    43,
                    44,
                    45,
                    tune::PASSES,
                    tune::NR,
                    tune::STRUCTURE,
                    tune::TONE,
                ],
            );
            click(&mut dock, 42, &[50, tune::CAP]);
            click(
                &mut dock,
                54,
                &[
                    55,
                    tune::RT_SHADOW,
                    tune::RT_AO,
                    tune::RT_REFLECT,
                    tune::RT_SAMPLES,
                ],
            );
            click(&mut dock, 114, &[128, 129, 143, 146, 147, 150]);
            click(&mut dock, 128, &[517, 608, 609, 610, 134, 139, 142]);
            click(
                &mut dock,
                160,
                &[600, 601, 602, 603, 604, 605, 606, 170, 174, 178],
            );
            click(
                &mut dock,
                162,
                &[400, 401, 402, 403, 404, 406, 408, 412, 417],
            );
        }
    }

    #[test]
    fn cove_studio_panel_stays_between_both_bars() {
        for (w, h, taskbar) in [
            (760, 448, 0.),
            (1280, 720, 48.),
            (1920, 1080, 60.),
            (2560, 1440, 66.),
            (3440, 1440, 60.),
        ] {
            let ((_, y, _, height), s) = bounds(w, h, taskbar);
            let helm = Helm::scale(w, h);
            assert!(y as f32 >= 62. * helm);
            assert!(height as f32 >= 545. * s);
            assert!((y + height) as f32 <= h as f32 - taskbar - 68. * helm);
        }
    }
}
