//! A slow camera rig and a live preview for composing stills.
//! Only the controls are persisted. Motion history belongs to one dock.
mod photo;
use super::{rgba, Dock, Painter, TrayCmd};
use crate::scene::{Camera, CAM_Z};
use glam::Vec3;
pub use photo::save_photo;
use std::cell::Cell;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CameraSettings {
    mode: u8,
    zoom: i16,
    pan: i16,
    tilt: i16,
    pace: i16,
    capture: u8,
    grid: bool,
}

impl Default for CameraSettings {
    fn default() -> Self {
        Self {
            mode: 0,
            zoom: 100,
            pan: 0,
            tilt: 0,
            pace: 100,
            capture: 0,
            grid: false,
        }
    }
}

impl CameraSettings {
    pub fn demo() -> Self {
        Self {
            mode: 2,
            zoom: 110,
            ..Self::default()
        }
    }

    pub fn parse(raw: &str) -> Self {
        let mut parts = raw.split(',');
        let mut read = |d: i16, lo: i16, hi: i16| {
            parts
                .next()
                .and_then(|s| s.trim().parse::<i16>().ok())
                .unwrap_or(d)
                .clamp(lo, hi)
        };
        Self {
            mode: read(0, 0, 3) as u8,
            zoom: read(100, 80, 200),
            pan: read(0, -100, 100),
            tilt: read(0, -100, 100),
            pace: read(100, 25, 175),
            capture: read(0, 0, 2) as u8,
            grid: read(0, 0, 1) != 0,
        }
    }

    pub fn save(self) -> String {
        format!(
            "{},{},{},{},{},{},{}",
            self.mode, self.zoom, self.pan, self.tilt, self.pace, self.capture, self.grid as u8
        )
    }

    pub(crate) fn cove(self) -> (u8, f32, f32, f32, f32) {
        (self.mode, self.zoom as f32 * 0.01, self.pan as f32 * 0.0045,
         self.tilt as f32 * 0.003, self.pace as f32 * 0.01)
    }

    pub fn clean(self) -> bool {
        self.capture != 0
    }

    /// Draw into the UI pass. A clean photo never includes these lines.
    pub fn guides(self, p: &mut Painter, w: u32, h: u32) {
        if !self.grid {
            return;
        }
        let w = w as f32;
        let h = h as f32;
        let s = (h / 1080.).round().clamp(1., 3.);
        for i in [1., 2.] {
            let x = (i * w / 3.).round();
            let y = (i * h / 3.).round();
            p.rect(x - s, 0., 3. * s, h, 0., rgba(0x07182b, 0.25));
            p.rect(0., y - s, w, 3. * s, 0., rgba(0x07182b, 0.25));
            p.rect(x, 0., s, h, 0., rgba(0xebfff9, 0.52));
            p.rect(0., y, w, s, 0., rgba(0xebfff9, 0.52));
        }
    }
}

/// Blend the contributions of moving paths instead of interpolating
/// matrices. The ends retain their velocity at both sides of a cut.
#[derive(Clone, Copy, PartialEq)]
struct Framing {
    rails: [f32; 4],
    zoom: f32,
    pan: f32,
    tilt: f32,
    pace: f32,
}
impl From<CameraSettings> for Framing {
    fn from(c: CameraSettings) -> Self {
        let mut rails = [0.; 4];
        rails[c.mode as usize] = 1.;
        Self {
            rails,
            zoom: c.zoom as f32 * 0.01,
            pan: c.pan as f32 * 0.01,
            tilt: c.tilt as f32 * 0.01,
            pace: if matches!(c.mode, 1 | 2) {
                c.pace as f32 * 0.01
            } else {
                1.
            },
        }
    }
}
impl Framing {
    fn mix(self, to: Self, t: f32) -> Self {
        if t >= 1. {
            return to;
        }
        let k = t * t * t * (10. + t * (-15. + 6. * t));
        let blend = |a, b| a + (b - a) * k;
        Self {
            rails: std::array::from_fn(|i| blend(self.rails[i], to.rails[i])),
            zoom: blend(self.zoom, to.zoom),
            pan: blend(self.pan, to.pan),
            tilt: blend(self.tilt, to.tilt),
            pace: blend(self.pace, to.pace),
        }
    }

    fn view(self, base: Camera, clock: f64) -> Camera {
        // Long running installations keep time in double precision.
        let wave = |rate: f64, phase: f64| (clock * rate + phase).sin() as f32;
        let narrow = base.aspect.clamp(0.35, 1.);
        let [normal, dolly, arc, tripod] = self.rails;
        let mut eye = base.pos * normal + Vec3::new(0., 0.55, CAM_Z) * tripod;
        let mut aim = base.target * normal + Vec3::new(0., -0.95, 0.) * tripod;
        if dolly > 0. {
            // A travelling crane shot: rise as the camera moves out and
            // approach the reef at an oblique angle on the return leg.
            let sweep = wave(0.071, -0.79);
            let approach = wave(0.096, 0.7);
            let from = Vec3::new(
                3.8 * sweep * narrow,
                0.29 - 1.32 * approach,
                15.22 - 1.96 * approach,
            );
            let to = Vec3::new(
                2.36 * wave(0.071, -0.28) * narrow,
                -1.04 + 0.59 * wave(0.063, 2.94),
                -2.2,
            );
            eye += from * dolly;
            aim += to * dolly;
        }
        if arc > 0. {
            // An orbit preserves focus distance as nearby fish cross the
            // distant background. Stay in front of even the closest swimmers.
            let theta = 0.34 * wave(0.083, 0.56) * narrow;
            let (s, c) = theta.sin_cos();
            let to = Vec3::new(
                0.75 * wave(0.047, -1.28) * narrow,
                -0.90 + 0.38 * wave(0.064, 0.8),
                -2.,
            );
            eye += (to + Vec3::new(s * 17.13, 1.06 + 1.21 * wave(0.051, -0.9), c * 17.13)) * arc;
            aim += to * arc;
        }
        // Manual composition is relative to the lens rather than world X/Y.
        let forward = aim - eye;
        let right = forward.cross(Vec3::Y).normalize();
        let up = right.cross(forward).normalize();
        let fov = 2. * ((base.fov_y * 0.5).tan() / self.zoom).atan();
        let half = forward.length() * (base.fov_y * 0.5).tan();
        aim += right * self.pan * (half * base.aspect * 0.61).min(6.5);
        aim += up * self.tilt * (half * 0.61).min(3.75);
        Camera::framed(base.aspect, eye, aim, fov)
    }
}

#[derive(Clone, Copy)]
struct Rail {
    from: Framing,
    to: Framing,
    start: f64,
    duration: f64,
    clock: f64,
    last: f64,
}

#[derive(Default)]
pub struct Director {
    rail: Cell<Option<Rail>>,
    last_normal: Cell<Option<f64>>,
}
impl Director {
    /// Camera queries during picking, simulation and rendering are idempotent
    /// within the same tick. No timers, allocations or background work.
    pub fn view(&self, settings: CameraSettings, aspect: f32, t: f64) -> Camera {
        let base = Camera::new(aspect, t);
        let wanted = Framing::from(settings);
        let untouched = wanted == Framing::from(CameraSettings::default());
        let previous = self.rail.get();
        // Keep the stock camera exact and cheap when inactive.
        if untouched && previous.is_none() {
            self.last_normal.set(Some(t));
            return base;
        }
        let mut rail = previous.filter(|v| t >= v.last).unwrap_or_else(|| {
            let switching =
                self.last_normal.get().is_some_and(|last| t >= last) && previous.is_none();
            let initial = if switching {
                Framing::from(CameraSettings::default())
            } else {
                wanted
            };
            Rail {
                from: initial,
                to: initial,
                start: t,
                duration: 1.,
                clock: t * initial.pace as f64,
                last: t,
            }
        });
        let sample = |time: f64| {
            rail.from.mix(
                rail.to,
                ((time - rail.start) / rail.duration).clamp(0., 1.) as f32,
            )
        };
        let active = sample(t);
        rail.clock += (t - rail.last) * (active.pace + sample(rail.last).pace) as f64 * 0.5;
        rail.last = t;
        if rail.to != wanted {
            rail.from = active;
            rail.duration = if rail.to.rails != wanted.rails {
                2.25
            } else if active.rails != wanted.rails {
                // A framing adjustment partway through an orbit transition
                // must not accelerate the rest of the move into half a second.
                (rail.start + rail.duration - t).max(0.46)
            } else {
                0.46
            };
            rail.start = t;
            rail.to = wanted;
        }
        if untouched && active == wanted {
            self.last_normal.set(Some(t));
            self.rail.set(None);
            return base;
        }
        self.rail.set(Some(rail));
        active.view(base, rail.clock)
    }
}

impl Dock {
    pub(super) fn camera_press(&mut self, id: usize) {
        let c = &mut self.camera;
        let before = *c;
        let delta = if id % 2 == 0 { -1 } else { 1 };
        match id {
            400..=403 => c.mode = (id - 400) as u8,
            404..=405 => c.zoom = (c.zoom + delta * 5).clamp(80, 200),
            406..=407 => c.pan = (c.pan + delta * 10).clamp(-100, 100),
            408..=409 => c.tilt = (c.tilt + delta * 10).clamp(-100, 100),
            410..=411 if matches!(c.mode, 1 | 2) => c.pace = (c.pace + delta * 25).clamp(25, 175),
            412 => c.grid = !c.grid,
            413..=415 => c.capture = (id - 413) as u8,
            416 => {
                *c = CameraSettings {
                    capture: c.capture,
                    ..CameraSettings::default()
                }
            }
            417 => self.action = Some(TrayCmd::Screenshot),
            418 => c.zoom = 100,
            419 => c.pan = 0,
            420 => c.tilt = 0,
            421 => c.pace = 100,
            _ => {}
        }
        self.dirty |= before != *c;
    }

    pub(super) fn draw_camera(
        &mut self,
        p: &mut Painter,
        [x, y, w, _]: [f32; 4],
        s: f32,
        mouse: Option<(f32, f32)>,
    ) {
        let c = self.camera;
        let left = x + 16. * s;
        let width = w - 32. * s;
        let right = left + width;
        let title = rgba(0x8af6dc, 1.);
        let label = rgba(0xd0e3f2, 1.);
        let note = rgba(0x9cc4d8, 1.);
        let group =
            |dock: &mut Dock, p: &mut Painter, row: f32, labels: &[&str], base: usize, pick: u8| {
                let step = (width + 4. * s) / labels.len() as f32;
                for (i, name) in labels.iter().enumerate() {
                    dock.button(
                        p,
                        [left + i as f32 * step, y + row * s, step - 4. * s, 24. * s],
                        s,
                        name,
                        base + i,
                        i == pick as usize,
                        mouse,
                    );
                }
            };
        p.text(left, y + 76. * s, 13. * s, true, title, if self.cove { "Home drift + lens" } else { "Cinematic camera" });
        self.button(
            p,
            [right - 78. * s, y + 72. * s, 78. * s, 23. * s],
            s,
            "Reset view",
            416,
            false,
            mouse,
        );
        group(
            self,
            p,
            100.,
            &["Normal", "Dolly", "Arc", "Tripod"],
            400,
            c.mode,
        );
        let signed = |n: i16, lo: &str, hi: &str| {
            if n == 0 {
                "Center".to_owned()
            } else {
                format!("{} {}", if n < 0 { lo } else { hi }, n.abs())
            }
        };
        for (j, (name, value)) in [
            ("Zoom", format!("{}%", c.zoom)),
            ("Pan", signed(c.pan, "L", "R")),
            ("Tilt", signed(c.tilt, "Down", "Up")),
            ("Travel speed", format!("{}%", c.pace)),
        ]
        .into_iter()
        .enumerate()
        {
            let top = y + (131. + 28. * j as f32) * s;
            p.text(left, top + 4. * s, 12. * s, true, label, name);
            if j == 3 && !matches!(c.mode, 1 | 2) {
                let text = "Choose Dolly or Arc";
                let len = p.measure(11.5 * s, false, text);
                p.text(right - len, top + 4. * s, 11.5 * s, false, note, text);
                continue;
            }
            self.button(
                p,
                [right - 133. * s, top, 29. * s, 23. * s],
                s,
                "-",
                404 + 2 * j,
                false,
                mouse,
            );
            self.button(
                p,
                [right - 100. * s, top, 67. * s, 23. * s],
                s,
                &value,
                418 + j,
                false,
                mouse,
            );
            self.button(
                p,
                [right - 29. * s, top, 29. * s, 23. * s],
                s,
                "+",
                405 + 2 * j,
                false,
                mouse,
            );
        }
        self.toggle(
            p,
            [left, y + 245. * s, width, 26. * s],
            s,
            "Rule of thirds",
            412,
            c.grid,
            mouse,
        );
        p.text(left, y + 280. * s, 13. * s, true, title, "Photo capture");
        let hint = "F12  /  PNG";
        let len = p.measure(11. * s, true, hint);
        p.text(right - len, y + 282. * s, 11. * s, true, note, hint);
        group(
            self,
            p,
            303.,
            &["Screen", "Clean", "Clean 4K"],
            413,
            c.capture,
        );
        let (first, second) = if c.clean() {
            let (w, h) = c.photo_size(self.window);
            (
                format!("{w} x {h}   /   Full-resolution raster"),
                "No panels, guides or flags",
            )
        } else {
            (
                "Includes controls and any guides".to_owned(),
                "Uses the live display effects",
            )
        };
        p.text(left, y + 335. * s, 11.6 * s, false, note, &first);
        p.text(left, y + 352. * s, 11.6 * s, false, note, second);
        self.button(
            p,
            [left, y + 377. * s, width, 28. * s],
            s,
            "Save photo to Pictures",
            417,
            true,
            mouse,
        );
    }
}

#[cfg(test)]
mod tests;
